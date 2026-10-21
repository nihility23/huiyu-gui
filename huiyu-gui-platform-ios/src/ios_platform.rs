//! iOS 平台能力实现（core::platform 槽的后端）。
//!
//! - [`IosClipboard`]：`UIPasteboard.generalPasteboard`（读写字符串）。Apple 文档要求
//!   `UIPasteboard` 在主线程使用；调用点（组件剪贴板操作）处于 winit 主事件循环线程，满足前提。
//! - [`IosPicker`]：`UIDocumentPickerViewController`（打开模式）。`pick_open` 在 tokio worker
//!   线程被调用，而 UIKit 的呈现必须在主线程，故经 GCD `dispatch_async(dispatch_get_main_queue, ^{})`
//!   把「构建+呈现面板」跳到主线程；结果由动态注册的 `UIDocumentPickerDelegate` 子类经全局
//!   oneshot 通道回投 await 中的 future；选中文件字节注册进 common 动态资源表，返回虚拟路径
//!   （`picked://名称`），与 web/android 契约一致。
//! - 摄像头：能力槽后端在兄弟成员 [`ios_camera`](crate::ios_camera)（AVFoundation 推帧），
//!   同样在此注入——它的授权弹窗由系统负责，不需要像文件选择那样跳主线程。
//!
//! ⚠ 运行期正确性（安全作用域资源、主线程时序、delegate 持有）无法在 Windows 侧验证；本文件
//!   仅保证 `cargo check --target aarch64-apple-ios` 通过，真机联调由 Mac 侧负责。

use huiyu_gui_core::platform::{BoxFuture, ClipboardOps, FilePickerOps};
use std::sync::{Arc, Mutex, OnceLock};

/// iOS 剪贴板（`UIPasteboard` 文本通道）。
pub struct IosClipboard;

impl ClipboardOps for IosClipboard {
    fn get_text(&self) -> Option<String> {
        use objc2_ui_kit::UIPasteboard;
        let pb = UIPasteboard::generalPasteboard();
        // SAFETY: UIPasteboard 的文本读写要求在主线程调用；调用点（组件剪贴板操作）
        // 处于 winit 主事件循环线程，满足该前提。
        unsafe { pb.string() }.map(|s| s.to_string())
    }

    fn put_text(&self, text: &str) {
        use objc2_foundation::NSString;
        use objc2_ui_kit::UIPasteboard;
        let pb = UIPasteboard::generalPasteboard();
        let s = NSString::from_str(text);
        // SAFETY: 同 get_text，主线程调用。
        unsafe { pb.setString(Some(&s)) };
    }
}

/// iOS 文件选择（`UIDocumentPickerViewController`，打开模式）。
pub struct IosPicker;

impl FilePickerOps for IosPicker {
    fn pick_open(&self, _title: &str, _filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>> {
        // 先挂回投通道再拉起面板（delegate 回调可能在 await 恢复前于主线程到达）。
        let (tx, rx) = tokio::sync::oneshot::channel::<PickPayload>();
        *pick_slot().lock().expect("ios pick slot poisoned") = Some(tx);

        // 呈现必须主线程：把 present_picker 经 GCD 派发到主队列。block 为非捕获闭包（static）。
        let block = RcBlock::new(|| present_picker());
        // SAFETY: dispatch_async 会对 block 做 Block_copy（+retain 一份），故本函数返回、
        //   `block` 局部 RcBlock 被 drop 后主队列仍持有效副本；RcBlock::as_ptr 返回的裸指针
        //   指向与 RcBlock 相同 ABI 的 Objective-C block 对象，可作 dispatch_block_t 传入。
        unsafe {
            dispatch_async(dispatch_get_main_queue(), RcBlock::as_ptr(&block) as *mut c_void);
        }

        // future 体内不持有任何 objc 对象（BoxFuture 需 Send）；仅 await 回投的 owned 数据。
        Box::pin(async move {
            let (name, bytes) = rx.await.ok().flatten()?;
            if bytes.is_empty() {
                return None;
            }
            Some(huiyu_gui_common::asset::register_dynamic_asset(
                &format!("picked://{}", name),
                bytes,
            ))
        })
    }
}

use std::ffi::c_void;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{class, msg_send, sel, MainThreadMarker};
use objc2::declare::ClassBuilder;
use objc2_foundation::{NSArray, NSData, NSString, NSURL};
// `UIDocumentPickerMode` 在本版本已 deprecated，import 就近置于 present_picker 内（受
// `#[allow(deprecated)]` 覆盖），避免模块顶层触发弃用告警。
use objc2_ui_kit::{UIApplication, UIDocumentPickerViewController, UIViewController};

// GCD：主队列 + 异步派发（libSystem 恒可用；objc2 未导出，本地声明）。
unsafe extern "C" {
    fn dispatch_get_main_queue() -> *mut c_void;
    fn dispatch_async(queue: *mut c_void, block: *mut c_void);
}

/// 回投通道负载：`(显示名, 字节)`；取消/失败为 None。
type PickPayload = Option<(String, Vec<u8>)>;

/// 在途文件选择回投通道（同一时刻仅一个面板；后发起者覆盖前者认领）。
fn pick_slot() -> &'static Mutex<Option<tokio::sync::oneshot::Sender<PickPayload>>> {
    static SLOT: OnceLock<Mutex<Option<tokio::sync::oneshot::Sender<PickPayload>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

/// 把结果经全局 oneshot 送达 await 中的 future（取走并释放 sender）。
fn deliver(payload: PickPayload) {
    if let Some(tx) = pick_slot().lock().expect("ios pick slot poisoned").take() {
        let _ = tx.send(payload);
    }
}

/// 读取一个安全作用域 URL 的字节 + 显示名；失败返回 None。
fn read_url(url: &NSURL) -> Option<(String, Vec<u8>)> {
    // SAFETY: 安全作用域资源须显式声明访问；Import 模式已拷贝到沙盒，仍按约定 start（此处不
    // stop，进程存活期内读取即时完成即可，泄漏一次作用域句柄影响可忽略）。
    let _ = unsafe { url.startAccessingSecurityScopedResource() };
    let name = url
        .lastPathComponent()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "file".to_string());
    let data = NSData::dataWithContentsOfURL(url)?;
    let len: usize = data.length();
    // SAFETY: -bytes 返回指向 data 内部缓冲的指针，长度 length；data 由 Retained 持有、本作用域内存活。
    let bytes: *const u8 = unsafe { msg_send![&*data, bytes] };
    if bytes.is_null() || len == 0 {
        return None;
    }
    let v = unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec();
    if v.is_empty() {
        None
    } else {
        Some((name, v))
    }
}

/// delegate 子类 `documentPicker:didPickDocumentsAtURLs:` 实现（主线程回调）。
unsafe extern "C" fn did_pick(
    _this: &AnyObject,
    _cmd: Sel,
    _controller: &AnyObject,
    urls: &NSArray<NSURL>,
) {
    let payload = urls.firstObject().and_then(|url| read_url(&url));
    deliver(payload);
}

/// delegate 子类 `documentPickerWasCancelled:` 实现（主线程回调）。
unsafe extern "C" fn did_cancel(_this: &AnyObject, _cmd: Sel, _controller: &AnyObject) {
    deliver(None);
}

/// 惰性注册 delegate 子类（NSObject 的子类，动态添加两个协议选择器方法）。
fn delegate_class() -> &'static AnyClass {
    static CELL: OnceLock<&'static AnyClass> = OnceLock::new();
    *CELL.get_or_init(|| {
        let mut builder =
            ClassBuilder::new(c"HuiyuDocumentPickerDelegate", class!(NSObject))
                .expect("ios: 分配 delegate 类失败");
        // SAFETY: 方法签名的 receiver/参数编码与 UIKit 对这两个 selector 的预期一致
        //   （self=@, _cmd=:, controller=@, urls=@；均指针宽度）。NSObject 未定义这两个 selector，
        //   debug 编码校验不会与父类冲突。
        unsafe {
            // 用 `fn(_, _, …)` 推断占位（而非写 `&AnyObject`/`&NSArray<NSURL>`）把函数项强制
            // 为具名单一生命期的 fn 指针，以匹配 `MethodImplementation` 的非高阶实现。
            let pick: unsafe extern "C" fn(_, _, _, _) = did_pick;
            builder.add_method(sel!(documentPicker:didPickDocumentsAtURLs:), pick);
            let cancel: unsafe extern "C" fn(_, _, _) = did_cancel;
            builder.add_method(sel!(documentPickerWasCancelled:), cancel);
        }
        builder.register()
    })
}

/// 主线程执行：构建并呈现文档选择面板；无可用 rootViewController 时直接以取消回投。
#[allow(deprecated)]
fn present_picker() {
    use objc2_ui_kit::UIDocumentPickerMode;
    let Some(mtm) = MainThreadMarker::new() else {
        deliver(None);
        return;
    };
    let app = UIApplication::sharedApplication(mtm);
    let root: Option<Retained<UIViewController>> = app
        .windows()
        .firstObject()
        .and_then(|w| w.rootViewController());
    let Some(root) = root else {
        deliver(None);
        return;
    };

    // delegate 实例（动态子类）。UIKit 的 delegate 属性是 weak，故泄漏一份 retain 使其在整个
    // 选择期间存活（每次选择泄漏一个极小对象，可接受）。
    let delegate: Retained<AnyObject> = unsafe { msg_send![delegate_class(), new] };
    let delegate_ptr: *const AnyObject = &*delegate;
    std::mem::forget(delegate);

    // 允许类型：用泛化 UTI "public.content"（忽略 filters，与 android 一致）。
    let ut = NSString::from_str("public.content");
    let types = NSArray::arrayWithObject(&*ut);
    let controller = UIDocumentPickerViewController::initWithDocumentTypes_inMode(
        mtm.alloc::<UIDocumentPickerViewController>(),
        &types,
        UIDocumentPickerMode::Import,
    );

    // delegate 是 weak 属性；用 msg_send 绕过类型化 setter 对 ProtocolObject 的要求（delegate
    // 对象已实现两个 selector，respondsToSelector 即生效）。
    // SAFETY: delegate_ptr 指向已泄漏 retain、存活期覆盖整个面板的 delegate 对象。
    let _: () = unsafe { msg_send![&*controller, setDelegate: delegate_ptr] };

    // 呈现（无完成回调）。
    // SAFETY: root/controller 均为存活的主线程对象；completion 传空指针合法。
    unsafe {
        let _: () = msg_send![
            &*root,
            presentViewController: &*controller,
            animated: true,
            completion: std::ptr::null::<AnyObject>()
        ];
    }
}

/// 构造 iOS 剪贴板+选择器并注入 core 能力槽（`run()` 调用一次）。
pub fn install() {
    huiyu_gui_core::platform::set_clipboard_ops(Arc::new(IosClipboard));
    huiyu_gui_core::platform::set_file_picker_ops(Arc::new(IosPicker));
    // 摄像头采集：open 是异步受理语义（起线程即返回，终态由采集线程回报），故无需在此前备授权。
    huiyu_gui_core::platform::set_camera_ops(Arc::new(super::ios_camera::IosCamera));
}
