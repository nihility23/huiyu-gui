//! Android 平台能力实现（core::platform 槽的 JNI 后端）
//!
//! `run()` 启动时注入到 [`huiyu_gui_core::platform`] 能力槽：
//! - [`AndroidClipboard`]：`ClipboardManager`（getSystemService("clipboard")），
//!   读写均为同步 JNI 调用，Android 端无需异步回投；
//! - [`AndroidPicker`]：SAF（`ACTION_OPEN_DOCUMENT`）。winit 独占 ActivityCallbacks，
//!   `on_result` 回调到不了 Rust，故由壳工程自定义 Activity（`HuiyuActivity`）接管：
//!   Rust 经 JNI 调其静态 `openDocument(Activity)`（内部 runOnUiThread 发
//!   startActivityForResult），Activity 在 `onActivityResult` 用 ContentResolver
//!   读字节后调 `static native nDeliver` 回投——本模块导出该 JNI 符号，
//!   经全局 oneshot 通道唤醒 await 中的 `pick_open` future；
//!   文件字节注册进 common 动态资源表，返回虚拟路径（`picked://名称`）；
//! - `android_camera::AndroidCamera`：NDK Camera2（`ACameraManager` +
//!   `AImageReader`）真采集，在独立采集线程里跑，经 `Camera::publish` 交 core 上屏。
//!
//! ⚠ `nDeliver` 的 JNI 符号名与壳工程包名/类名严格对应：
//! `com.huiyu.gui.example.HuiyuActivity` → `Java_com_huiyu_gui_example_HuiyuActivity_nDeliver`。

use std::sync::{Arc, Mutex, OnceLock};

use huiyu_gui_core::platform::{BoxFuture, ClipboardOps, FilePickerOps};
// 以下两项仅 no-op 桩（未开 sys-webview）使用；真嵌路径的导入在 webview.rs 内。
#[cfg(not(feature = "sys-webview"))]
use huiyu_gui_core::platform::{HtmlContent, WebviewOps};
use jni::objects::{JByteArray, JClass, JObject, JString, JValue};
use jni::JNIEnv;

/// 回投通道负载：`nDeliver` 产出的 (显示名, 字节)；取消为 None。
type PickPayload = Option<(String, Vec<u8>)>;

/// 在途文件选择回投通道（同一时刻仅一个 SAF 面板；后发起者覆盖前者认领）。
fn pick_slot() -> &'static Mutex<Option<tokio::sync::oneshot::Sender<PickPayload>>> {
    static SLOT: OnceLock<Mutex<Option<tokio::sync::oneshot::Sender<PickPayload>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

/// 取 (JavaVM, 当前 Activity JObject)（ndk-context 在 NativeActivity 启动后恒可用）。
pub(crate) fn android_context() -> Option<(jni::JavaVM, JObject<'static>)> {
    let ctx = ndk_context::android_context();
    unsafe {
        let vm = jni::JavaVM::from_raw(ctx.vm().cast()).ok()?;
        let activity = JObject::from_raw(ctx.context() as jni::sys::jobject);
        if activity.is_null() {
            return None;
        }
        Some((vm, activity))
    }
}

/// 取 ClipboardManager（context.getSystemService("clipboard")）。
fn clipboard_manager<'e>(env: &mut JNIEnv<'e>, activity: &JObject<'_>) -> Option<JObject<'e>> {
    let name = env.new_string("clipboard").ok()?;
    env.call_method(
        activity,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&name).into()],
    )
    .ok()?
    .l()
    .ok()
    .filter(|o| !o.is_null())
}

/// Android 剪贴板（文本通道，同步可用）。
pub struct AndroidClipboard;

impl ClipboardOps for AndroidClipboard {
    fn get_text(&self) -> Option<String> {
        let (vm, activity) = android_context()?;
        let mut env = vm.attach_current_thread().ok()?;
        let cm = clipboard_manager(&mut env, &activity)?;
        let clip = env
            .call_method(&cm, "getPrimaryClip", "()Landroid/content/ClipData;", &[])
            .ok()?
            .l()
            .ok()?;
        if clip.is_null() {
            return None;
        }
        let item = env
            .call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[JValue::Int(0).into()])
            .ok()?
            .l()
            .ok()?;
        if item.is_null() {
            return None;
        }
        // item.coerceToText(context) → CharSequence → String
        let cs = env
            .call_method(
                &item,
                "coerceToText",
                "(Landroid/content/Context;)Ljava/lang/CharSequence;",
                &[JValue::Object(&activity).into()],
            )
            .ok()?
            .l()
            .ok()?;
        let s = env.call_method(&cs, "toString", "()Ljava/lang/String;", &[]).ok()?.l().ok()?;
        let jstr: JString = s.into();
        Some(env.get_string(&jstr).ok()?.into())
    }

    fn put_text(&self, text: &str) {
        let Some((vm, activity)) = android_context() else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let Some(cm) = clipboard_manager(&mut env, &activity) else { return };
        let Ok(jtxt) = env.new_string(text) else { return };
        // ClipData.newText(CharSequence) → cm.setPrimaryClip(data)
        let data = match env.call_static_method(
            "android/content/ClipData",
            "newText",
            "(Ljava/lang/CharSequence;)Landroid/content/ClipData;",
            &[JValue::Object(&jtxt).into()],
        ) {
            Ok(v) => match v.l() {
                Ok(o) => o,
                Err(_) => return,
            },
            Err(_) => return,
        };
        let _ = env.call_method(
            &cm,
            "setPrimaryClip",
            "(Landroid/content/ClipData;)V",
            &[JValue::Object(&data).into()],
        );
    }
}

/// 拉起 SAF 选择面板（同步 JNI，不返回非 Send 对象；失败以 Err 表达）。
///
/// 先挂好回投 sender 再调用；面板结果（含取消）经壳 Activity 的 `nDeliver` 回投。
fn launch_saf_panel() -> Result<(), ()> {
    let (vm, activity) = android_context().ok_or(())?;
    let mut env = vm.attach_current_thread().map_err(|_| ())?;
    // 壳 Activity 的静态桥方法：内部 runOnUiThread + startActivityForResult
    env.call_static_method(
        "com/huiyu/gui/example/HuiyuActivity",
        "openDocument",
        "(Landroid/app/Activity;)V",
        &[JValue::Object(&activity).into()],
    )
    .map(|_| ())
    .map_err(|_| ())
}

/// Android 文件选择（SAF，打开模式）。
pub struct AndroidPicker;

impl FilePickerOps for AndroidPicker {
    fn pick_open(&self, _title: &str, _filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>> {
        // 先挂回投通道再拉起面板（onResult 可能在 await 恢复前到达）
        let (tx, rx) = tokio::sync::oneshot::channel::<PickPayload>();
        *pick_slot().lock().expect("android pick slot poisoned") = Some(tx);
        if launch_saf_panel().is_err() {
            // 拉起失败：无人回投，直接以取消结束（sender 留槽中自然废弃）
            return Box::pin(async move { None });
        }
        // future 体内不再持有 JNIEnv/JObject（原生 BoxFuture 需 Send）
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

/// 壳 Activity `nDeliver` 的 JNI 导出：选图结果回投（取消/失败传 null）。
///
/// # Safety
/// JNI 约定：由 VM 在 Activity UI 线程调用，env/name/data 为 VM 提供的合法引用。
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_com_huiyu_gui_example_HuiyuActivity_nDeliver(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    name: JString<'_>,
    data: JByteArray<'_>,
) {
    let payload: PickPayload = if name.is_null() || data.is_null() {
        None
    } else {
        let name: String = match env.get_string(&name) {
            Ok(s) => s.into(),
            Err(_) => return,
        };
        let bytes = match env.convert_byte_array(&data) {
            Ok(b) => b,
            Err(_) => return,
        };
        Some((name, bytes))
    };
    if let Some(tx) = pick_slot().lock().expect("android pick slot poisoned").take() {
        let _ = tx.send(payload);
    }
}

/// 构造 Android 剪贴板/选择器并注入 core 能力槽（`run()` 调用一次）。
pub fn install() {
    huiyu_gui_core::platform::set_clipboard_ops(Arc::new(AndroidClipboard));
    huiyu_gui_core::platform::set_file_picker_ops(Arc::new(AndroidPicker));
    // Camera 组件：NDK Camera2 采集后端（纯 FFI，无 Java 桥类）；open 只受理请求并在采集
    // 线程里等权限/建会话，终态与帧回报走 Camera::report_opened / report_error / publish。
    huiyu_gui_core::platform::set_camera_ops(Arc::new(crate::android_camera::AndroidCamera));
    // Html 组件 WebView：feature `sys-webview` 开时注入 JNI 真嵌实现（见 [`crate::webview`]，
    // 把 android.webkit.WebView 叠加到 NativeActivity 窗口）；关时注入 no-op 桩——
    // Html 组件退化为占位色块（既有默认行为，零回归）。
    #[cfg(feature = "sys-webview")]
    {
        // proxy 已由 run() 在 install() 之前设入 Application；缺泵（理论不可达）则不注入，
        // webview_available()=false，Html 仅占位——比塞一个静默无效的桩更诚实。
        if let Some(proxy) = huiyu_gui_core::common::global_api::get_instance().event_loop_proxy.clone() {
            crate::webview::install(proxy);
        }
    }
    #[cfg(not(feature = "sys-webview"))]
    huiyu_gui_core::platform::set_webview_ops(Arc::new(AndroidWebview));
}

/// Android WebView no-op 桩（见 [`install`]）：各方法空实现，使 `webview_available()` 为真但
/// 不做任何叠加，Html 组件仅按自身 `render` 画占位底色。无需 wry 依赖。
/// 仅在未开 `sys-webview` 时存在；开启后由 [`crate::webview`] 提供真嵌实现。
#[cfg(not(feature = "sys-webview"))]
pub struct AndroidWebview;

#[cfg(not(feature = "sys-webview"))]
impl WebviewOps for AndroidWebview {
    fn upsert(&self, _handle: &str, _window_id: u64, _content: &HtmlContent, _x: f32, _y: f32, _w: f32, _h: f32, _new_window: &str, _hosts: &str) {}
    fn set_bounds(&self, _handle: &str, _window_id: u64, _x: f32, _y: f32, _w: f32, _h: f32) {}
    fn set_visible(&self, _handle: &str, _window_id: u64, _visible: bool) {}
    fn evaluate(&self, _handle: &str, _window_id: u64, _js: &str) {}
    fn evaluate_result(&self, _handle: &str, _window_id: u64, _js: &str) {}
    fn go_back(&self, _handle: &str, _window_id: u64) {}
    fn go_forward(&self, _handle: &str, _window_id: u64) {}
    fn reload(&self, _handle: &str, _window_id: u64) {}
    fn query_history(&self, _handle: &str, _window_id: u64) {}
    fn close(&self, _handle: &str, _window_id: u64) {}
}
