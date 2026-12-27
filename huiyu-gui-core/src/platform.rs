//! 平台能力槽（platform-capability slots）
//!
//! 把「剪贴板读写」「文件选择」这类平台强相关能力收敛为可注入的 trait 对象槽，
//! 替代此前散落在组件内的 `#[cfg(feature)] + arboard/rfd` 直调：
//! - **桌面**：内建默认实现（`sys-clipboard` → arboard，`sys-filedialog` → rfd），
//!   行为与改造前一致（零回归），无需任何注入。
//! - **Web**：`huiyu-gui-platform-web` 在启动时注入 web-sys 实现
//!   （`navigator.clipboard` / File System Access API + `<input type=file>` 回退）。
//! - **Android**：`huiyu-gui-platform-android` 在 `run()` 时注入 JNI 实现
//!   （ClipboardManager / SAF `ACTION_OPEN_DOCUMENT`，结果经壳工程 Java Activity 回投）。
//!
//! Web/Android 上 arboard/rfd 均无对应后端，故这两个平台的构建不开 `sys-*` feature，
//! 能力完全经槽注入；`textarea.rs` / `upload.rs` / `file_dialog.rs` 的调用点统一走本模块。
//!
//! 异步回投：Web 的剪贴板读取（`ClipboardItem` Promise）与两端文件选择均无法在
//! 组件的同步 `handle_key/handle_mouse_click` 上下文内等待，故提供
//! [`request_paste`] / [`request_file_pick`]：spawn 异步任务取结果，经
//! [`UiMessage::PasteResult`] / [`UiMessage::FilePicked`] 回投主循环，由
//! `WidgetRegistry` 按 token 送达发起组件（组件以 `paste_pending` / `pick_token` 认领）。

use crate::app::app::Application;
use crate::component::widget::common::MessageType;
use crate::component::widget::camera::CameraDevice;
use crate::component::widget::microphone::{MicrophoneDevice, MicrophoneOptions, PermissionState};
use crate::component::widget::network::{
    NetworkChangeListener, NetworkConnectionType, NetworkInterfaceInfo,
};
use crate::component::widget::usb::UsbDeviceInfo;
use crate::event::UiMessage;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
// 运行期权限轮询（仅原生端使用；wasm 无阻塞线程，不参编译）。
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::AtomicBool;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

// wasm 下本模块的 `tokio::` 路径重定向到 `tokio_with_wasm`（spawn 直连 JS 事件循环，
// 与 `app` 模块同款约定）；原生目标下为真实 tokio（多线程 Runtime 上下文内 spawn）。
#[cfg(target_arch = "wasm32")]
use tokio_with_wasm as tokio;

/// 平台槽内异步 future 的盒类型。原生要求 `Send`（多线程 Runtime spawn）；
/// wasm 单线程世界无此约束（web-sys 对象 !Send，去掉 bound 才能通过）。
#[cfg(not(target_arch = "wasm32"))]
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;
#[cfg(target_arch = "wasm32")]
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + 'static>>;

/// 剪贴板操作抽象（文本通道）。
pub trait ClipboardOps: Send + Sync {
    /// 同步读取剪贴板文本；不支持/失败返回 `None`。
    /// Web 端浏览器无法同步读（`readText` 返回 Promise），此方法恒 `None`，
    /// 粘贴请走 [`ClipboardOps::paste_async`]。
    fn get_text(&self) -> Option<String>;

    /// 同步写入剪贴板文本（Web 端内部 spawn 异步写，fire-and-forget）。
    fn put_text(&self, text: &str);

    /// 异步读取剪贴板文本。默认实现立即以 `get_text()` 完成（原生零开销直通）。
    fn paste_async(&self) -> BoxFuture<Option<String>> {
        let t = self.get_text();
        Box::pin(async move { t })
    }
}

/// 文件选择抽象（打开 / 保存 / 目录三种模式，支持扩展名过滤与多选）。
///
/// 四端均经本槽走同一条通路：桌面由 `rfd_backend` 内建提供（无需注入），
/// Web/Android/iOS 由各自 platform 成员注入实现。
///
/// `filters` 为 `(显示名, [扩展名...])`，扩展名**不带点**（如 `("图片", &["png","jpg"])`）。
/// 三端均使其**真正生效**（Web 组 `types`/`accept`、Android 组 `EXTRA_MIME_TYPES`、
/// iOS 组 UTType 数组）；面板本身不支持过滤的后端可退化为不过滤，但不得静默丢弃语义。
pub trait FilePickerOps: Send + Sync {
    /// 弹出文件选择面板。`multiple` 为真时允许多选（后端不支持则退化为单选）。
    /// 返回选中项的**路径**：桌面为真实绝对路径；Web/Android/iOS 为已把文件字节注册进
    /// 动态资源表后的虚拟路径（`picked://...`）。用户取消返回空表。
    fn pick_open(&self, title: &str, filters: &[(&str, &[&str])], multiple: bool) -> BoxFuture<Vec<String>>;

    /// **同步发起**版 [`FilePickerOps::pick_open`]：在调用线程立即触发原生选择面板
    /// （Web 端即同步调用 `showOpenFilePicker()`/`<input>.click()`），返回仅「等待结果」的 future。
    ///
    /// 用途：浏览器 transient user activation 约束要求面板的**发起动作**落在用户手势的同步调用栈内，
    /// 故 [`request_file_pick`] 在**调用它的当前栈**先经本方法同步发起、再 spawn 仅 await 返回的 future。
    /// 桌面 rfd 无手势约束，默认实现直接转发 [`pick_open`]（行为不变）；Web 端覆写把触发前移到同步段。
    fn begin_pick_open(&self, title: &str, filters: &[(&str, &[&str])], multiple: bool) -> BoxFuture<Vec<String>> {
        self.pick_open(title, filters, multiple)
    }

    /// 弹出**目录**选择面板，返回选中的目录路径；后端不支持或用户取消返回 `None`。
    fn pick_directory(&self, _title: &str) -> BoxFuture<Option<String>> {
        Box::pin(async { None })
    }

    /// 弹出**保存**面板，`default_name` 为建议文件名。返回可写目标路径（形状同
    /// [`FilePickerOps::pick_open`]，Web 为注册了写句柄的 `save://...`），调用方随后经
    /// [`FilePickerOps::write_file`] 落字节。后端不支持或取消返回 `None`。
    fn pick_save(&self, _title: &str, _default_name: &str, _filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>> {
        Box::pin(async { None })
    }

    /// 把字节写入 [`FilePickerOps::pick_save`] 返回的目标。
    ///
    /// ****：返回类型由 `bool` 改为 `Result<(), String>`。旧的 `bool` 把
    /// `io::Error` 的原因整个丢掉，业务只能回一句「请确认目标位置可写」；而「无权限 / 路径不存在 /
    /// 磁盘满 / 被其它程序占用」的处置完全不同。失败串由 `describe_io_error` 统一成型（含类别 +
    /// 路径 + OS 原文），调用方可直接上屏。
    fn write_file(&self, _target: &str, _bytes: Vec<u8>) -> BoxFuture<Result<(), String>> {
        Box::pin(async { Err("当前平台不支持写入文件".to_string()) })
    }

    /// 读取 `path` 指向文件的**字节**（与 [`write_file`] 对称）。
    ///
    /// 动机：`pick_open` 只能拿到**路径**，读内容必须业务自己 `std::fs` —— 而 `std::fs` 在 wasm
    /// 不存在，业务被迫自己 `#[cfg(target_arch = "wasm32")]` 分叉。有了本槽，读文件与写文件一样平台无关。
    ///
    /// 默认实现覆盖四端共有的「虚拟路径」形态：Web/Android/iOS 的 `pick_open` 会把选中文件的字节
    /// 注册进动态资源表并返回 `picked://...`，故默认直接查该表；查不到即如实报错（绝不假装读空）。
    /// 桌面覆写为「先读真实文件系统，失败再回落动态表」，因为桌面拿到的是真实绝对路径。
    fn read_file(&self, path: &str) -> BoxFuture<Result<Vec<u8>, String>> {
        let path = path.to_string();
        Box::pin(async move { read_dynamic_asset(&path) })
    }
}

/// 从动态资源表取字节（`pick_open` 在 Web/Android/iOS 回投的 `picked://...` 虚拟路径即存在这里）。
///
/// 表里没有即说明该路径不是虚拟键、或本平台根本没有可读的字节来源，返回带平台语义的错误串，
/// 让调用方知道「不是文件为空」而是「读不了」。
pub(crate) fn read_dynamic_asset(path: &str) -> Result<Vec<u8>, String> {
    huiyu_gui_common::asset::dynamic_asset(path)
        .ok_or_else(|| format!("当前平台不支持读取该路径的本地文件，或其内容句柄已失效：{path}"))
}

/// 把 `io::Error` 翻成一句**用户可处置**的中文。
///
/// 按 [`std::io::ErrorKind`] 给类别、再附原始 `Error` 文本（Windows/macOS 会带上 OS 的错误描述）：
/// 前者给人看、后者给排障看。未单列的 kind 走兜底分支，绝不塌成「失败了」三个字。
///
/// `allow(dead_code)`：唯一调用点在 `rfd_backend`（门控于 `sys-file-dialog`）内，关掉该特性时本函数
/// 无人引用；但上面的 trait 文档链接要求它始终可见，故不能一并 `#[cfg]` 掉。
#[allow(dead_code)]
pub(crate) fn describe_io_error(action: &str, path: &str, e: &std::io::Error) -> String {
    let category = match e.kind() {
        std::io::ErrorKind::NotFound => "路径不存在（或已被移动/改名）",
        std::io::ErrorKind::PermissionDenied => "权限不足（只读属性、被其它程序占用或被安全软件拦截）",
        std::io::ErrorKind::StorageFull => "磁盘或存储配额已满",
        std::io::ErrorKind::InvalidData => "内容不是合法的 UTF-8 文本（Excel 在中文 Windows 上「另存为 CSV」默认存 GBK）",
        std::io::ErrorKind::AlreadyExists => "同名条目已存在",
        std::io::ErrorKind::IsADirectory => "目标是目录而非文件",
        std::io::ErrorKind::NotADirectory => "路径中间有一段不是目录",
        std::io::ErrorKind::Interrupted => "操作被中断，请重试",
        kind => return format!("{action}文件失败（{path}）：{kind:?}：{e}"),
    };
    format!("{action}文件失败：{category}（{path}）：{e}")
}

/// Html 组件要展示的内容：外链 URL 或内联 HTML 字符串。
#[derive(Clone, Debug, PartialEq)]
pub enum HtmlContent {
    /// 加载远程/本地 URL。
    Url(String),
    /// 直接渲染内联 HTML 片段。
    Html(String),
}

/// 系统 WebView 抽象（Html 组件后端）。
///
/// 与剪贴板/文件选择同款：core 只定义 trait 与调用入口，真实实现由各平台 backend 注入。
/// 方法均为**同步、发射后不管**：桌面 `WebView` 是 `!Send`、只能在持有消息泵的主线程创建/操作，
/// 故桌面实现把这些调用经 `event_loop_proxy` 投递回主线程执行；web 直接操作 DOM（单线程）。
/// `bounds`（`x/y/w/h`）为**窗口客户区逻辑像素**，实现内部按窗口 `scale_factor` 换算物理像素。
pub trait WebviewOps: Send + Sync {
    /// 幂等：句柄不存在则创建 child webview，已存在则更新内容与位置尺寸。
    /// `new_window`：`target="_blank"`/`window.open` 策略（`same`/`deny`）；`hosts`：逗号分隔导航白名单（空=不限）。
    #[allow(clippy::too_many_arguments)] // 平台能力槽 trait 签名，多后端一致实现
    fn upsert(&self, handle: &str, window_id: u64, content: &HtmlContent, x: f32, y: f32, w: f32, h: f32, new_window: &str, hosts: &str);
    /// 仅更新既有 webview 的位置尺寸（widget/窗口/DPI 变化时）。
    fn set_bounds(&self, handle: &str, window_id: u64, x: f32, y: f32, w: f32, h: f32);
    /// 显示/隐藏 webview（widget 不可见时隐藏，避免叠加层残留）。
    fn set_visible(&self, handle: &str, window_id: u64, visible: bool);
    /// 在 webview 内执行一段 JS。
    fn evaluate(&self, handle: &str, window_id: u64, js: &str);
    /// 在 webview 内执行 JS 并把结果经 `@evalresult` 事件回传（与 `evaluate` 的火后不管相对）。
    fn evaluate_result(&self, handle: &str, window_id: u64, js: &str);
    /// 后退一条历史。
    fn go_back(&self, handle: &str, window_id: u64);
    /// 前进一条历史。
    fn go_forward(&self, handle: &str, window_id: u64);
    /// 重新加载当前页。
    fn reload(&self, handle: &str, window_id: u64);
    /// 查询导航历史状态，结果经 `@historystate` 事件回传。
    fn query_history(&self, handle: &str, window_id: u64);
    /// 销毁 webview（视图移除/窗口关闭时调用，防原生子窗口泄漏）。
    fn close(&self, handle: &str, window_id: u64);
}

/// 视频播放能力抽象（Video 组件在 wasm 下的原生 `<video>` 叠加层后端）。
///
/// wasm32-unknown-unknown 单线程世界无法 `std::thread::spawn`/`sleep`，纯 Rust
/// `VideoEngine`（依赖解码线程）无法运行，故 Web 端把视频**委托给浏览器原生
/// `<video>` 元素**（GPU 解码/合成），由 `huiyu-gui-platform-web` 注入本 trait 实现。
/// 与 [`WebviewOps`] 同款：方法**同步、发射后不管**，`bounds`（`x/y/w/h`）为窗口客户区
/// 逻辑像素；`src_path` 为 `.ui` 里的资源路径，实现内部经 `global_provider().load` 取
/// 内嵌字节转 Blob/objectURL 交给 `<video>`。桌面/Android 不注入本槽（走内建 `VideoEngine`），
/// 故这些门面函数在这两端为安全 no-op。
pub trait VideoOps: Send + Sync {
    /// 幂等：句柄不存在则创建 `<video>` 叠加层并载入 `src_path` 字节，已存在则仅更新位置尺寸。
    /// `autoplay`/`r#loop`/`volume` 在创建时应用为元素属性；后续状态变更走专门方法。
    #[allow(clippy::too_many_arguments)] // 平台能力槽 trait 签名，多后端一致实现
    fn upsert(&self, handle: &str, window_id: u64, src_path: &str, x: f32, y: f32, w: f32, h: f32, autoplay: bool, r#loop: bool, volume: f32);
    /// 仅更新既有 `<video>` 的位置尺寸（widget/窗口/DPI 变化时）。
    fn set_bounds(&self, handle: &str, window_id: u64, x: f32, y: f32, w: f32, h: f32);
    /// 显示/隐藏叠加层（widget 不可见时隐藏，避免叠加层残留）。
    fn set_visible(&self, handle: &str, window_id: u64, visible: bool);
    /// 播放。
    fn play(&self, handle: &str, window_id: u64);
    /// 暂停。
    fn pause(&self, handle: &str, window_id: u64);
    /// 停止（暂停并回到起点）。
    fn stop(&self, handle: &str, window_id: u64);
    /// 跳转到指定秒。
    fn seek(&self, handle: &str, window_id: u64, secs: f64);
    /// 设置音量 0.0~1.0。
    fn set_volume(&self, handle: &str, window_id: u64, volume: f32);
    /// 设置循环。
    fn set_loop(&self, handle: &str, window_id: u64, r#loop: bool);
    /// 销毁叠加层（视图移除/窗口关闭时调用，防 objectURL/DOM 泄漏）。
    fn close(&self, handle: &str, window_id: u64);
}

/// 外部浏览器打开抽象（Link 组件 href 跳转后端）。
///
/// 与剪贴板/WebView 同款能力槽：core 只定义 trait 与调用入口 [`open_url`]，
/// 真实实现由各平台 backend 注入：
/// - **Web**：`huiyu-gui-platform-web` 注入 web-sys 实现，按 `target` 语义决定
///   当前页跳转（空/`_self`）还是开新标签页（`_blank`/具名 target）。
/// - **桌面**：无需注入，[`open_url`] 回退内建实现（cmd start / open / xdg-open）
///   调起系统默认浏览器打开 URL。
/// - **Android / iOS**：不注入且无内建回退，[`open_url`] 安全 no-op。
pub trait BrowserOps: Send + Sync {
    /// 按 `target` 语义打开 `url`：`""`/`"_self"` 当前页跳转；`"_blank"`/具名 开新标签页。
    fn open(&self, url: &str, target: &str);
}

/// 顶层窗口打开策略抽象（`navigate_to_view` 命中 `Window` 根视图时的行为后端）。
///
/// 框架的默认语义是「目标界面根为 `Window` → 新建一个**系统顶层窗口**承载」，这依赖 OS
/// 窗口能力。Web 页内并没有「同一页面里的第二个顶层窗口」：再 `append` 一个 `<canvas>`
/// 只会与原来的满屏画布重叠（两者由 index.html 的 CSS 铺满视口），以【一个浏览器标签页
/// 当作一个窗口】才是对应语义，故由 `huiyu-gui-platform-web` 注入本槽实现。
///
/// 与 [`BrowserOps`] 同款：方法**同步、发射后不管**。未注入（桌面/Android/iOS）时
/// [`open_view_window`] 恒返回 `false`，即保持原有的平台内建建窗路径，零回归。
/// Android 例外：单窗口平台，`Window` 根导航已按 [`supports_multi_window`] 在
/// [`Application::navigate_to_view`](crate::app::app::Application::navigate_to_view) 降为原地替换，不会走到系统建窗。
pub trait WindowOps: Send + Sync {
    /// 请求以「本平台的一个独立顶层窗口」承载 `ui_name`（Web = 另开一个标签页，让其首帧即渲染该视图）。
    ///
    /// 返回 `true` 表示已由本后端接管，调用方**不得**再投递内建建窗消息
    /// （[`UiMessage::CreateWindowForView`]）；
    /// 返回 `false` 表示无法处理（如无 DOM 环境、弹窗被拦且导航也失败），调用方按原生路径继续。
    fn open_view_window(&self, ui_name: &str) -> bool;
}

/// 摄像头采集能力抽象（`Camera` 门面在非桌面平台的后端）。
///
/// 桌面（Windows/macOS/Linux）由 core 内建的 nokhwa 采集线程承担，**不注入**本槽；其余三端各自注入：
/// - **Web**：`navigator.mediaDevices.getUserMedia` 拿流，离屏 `<canvas>` 每帧 `drawImage`+`getImageData` 取 RGBA；
/// - **Android**：NDK `ACameraManager` + `AImageReader`（YUV_420_888）在专用线程采集；
/// - **iOS**：`AVCaptureSession` + `AVCaptureVideoDataOutput`（32BGRA）样本回调取帧。
///
/// ⚠ **打开是异步的**：`open` 只表示「请求已受理」——Web/iOS 还要弹系统授权框、Android 还要申请运行时
/// 权限，都不可能在本次调用内完成。真正的终态由实现方在回调里回报
/// [`Camera::report_opened`](crate::component::widget::camera::Camera::report_opened) /
/// [`Camera::report_error`](crate::component::widget::camera::Camera::report_error)，帧经
/// [`Camera::publish`](crate::component::widget::camera::Camera::publish) 写进 core 的共享注册表。
/// 因此 UI 侧的预览上屏 / 截帧 / 帧号逻辑完全平台无关，不必感知后端是谁。
pub trait CameraOps: Send + Sync {
    /// 受理一次打开请求。返回 `false` 表示连请求都发不出去（平台 API 不可用、无权限入口、参数非法），
    /// core 据此立即把该实例标记为失败；返回 `true` 表示已发起，终态稍后经 report_* 回报。
    fn open(&self, id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool;

    /// 停止采集并释放设备。**绝不得阻塞**调用线程——它通常是唯一的 UI 消息循环线程
    /// （Web 是浏览器主线程），一阻塞整条事件循环就停摆（同 `Camera::close` 不 join 的理由）。
    fn close(&self, id: &str);

    /// 枚举系统上的摄像头设备。同样**不得长时阻塞**调用线程：原生端（Android/iOS）的设备清单
    /// 只是一次轻量的系统查询，当场返回即可；Web 的 `enumerateDevices` 只能异步，故实现侧采取
    /// 「返回上次缓存 + 后台发起一次刷新」，首次调用返回为空是正常的。
    /// 无能力或枚举失败时返回空表。
    fn list_devices(&self) -> Vec<CameraDevice>;
}

/// 麦克风采集能力抽象（`Microphone` 门面在 Web 端的后端）。
///
/// 桌面/Android/iOS 由 core 内建的 cpal 采集线程承担（`sys-microphone` 门控），**不注入**本槽；
/// Web 端没有可阻塞线程也没有 cpal 输入后端，由 `huiyu-gui-platform-web` 注入：
/// `getUserMedia` 取流 → `AudioContext` + `MediaStreamAudioSourceNode` + `ScriptProcessor` 在
/// 音频回调里把单声道 PCM 交给 [`Microphone::publish_pcm`](crate::component::widget::microphone::Microphone::publish_pcm)。
///
/// ⚠ **打开同样是异步受理**：`open` 返回 `true` 只表示请求已发出（浏览器还要弹授权框），
/// 终态由实现方回报 [`Microphone::report_opened`](crate::component::widget::microphone::Microphone::report_opened) /
/// [`Microphone::report_error`](crate::component::widget::microphone::Microphone::report_error)。
/// 故 UI 侧的电平/PCM/录音逻辑平台无关，不必感知后端是谁。
pub trait MicrophoneOps: Send + Sync {
    /// 受理一次打开请求。返回 `false` 表示连请求都发不出去（无 mediaDevices、非安全上下文、
    /// 参数非法），core 据此立即把该实例标记为失败；返回 `true` 表示已发起，终态稍后经 report_* 回报。
    fn open(
        &self,
        id: &str,
        index: usize,
        sample_rate: u32,
        options: &MicrophoneOptions,
    ) -> bool;

    /// 停止采集并释放设备。**绝不得阻塞**调用线程（Web 即浏览器主线程）。
    fn close(&self, id: &str);

    /// 枚举麦克风设备。Web 的 `enumerateDevices` 只能异步，故实现侧「返回上次缓存 + 后台刷新」，
    /// 首次调用返回空表是正常的。
    fn list_devices(&self) -> Vec<MicrophoneDevice>;

    /// 把一段 WAV 字节交给平台保存（Web 触发浏览器下载）。原生端由 core 直接写文件，
    /// 不会调到本方法，故默认实现返回 `false`。
    fn save_recording(&self, _name: &str, _bytes: &[u8]) -> bool {
        false
    }

    /// 麦克风授权状态的预查询（[`Microphone::permission`](crate::component::widget::microphone::Microphone::permission)）。
    /// 默认 `Unknown`；Web 端实现按最近一次 `getUserMedia` 的结果缓存。
    fn permission_state(&self) -> PermissionState {
        PermissionState::Unknown
    }
}

/// 网卡（网络接口）枚举能力抽象（`Network` 门面在 Web 端的后端）。
///
/// 桌面/Android/iOS 由 core 内建的 if-addrs 承担（`sys-network` 门控）；浏览器沙箱**不暴露**
/// 网卡清单，故 Web 注入的实现只能返回“浏览器视角”的虚拟接口（在线状态 + 连接类型）。
pub trait NetworkOps: Send + Sync {
    /// 枚举本机网络接口。同样不得长时阻塞调用线程；无能力/失败返回空表。
    fn list_interfaces(&self) -> Vec<NetworkInterfaceInfo>;

    /// 当前是否联网（Web = `navigator.onLine`；原生不使用本槽）。
    fn is_online(&self) -> bool;

    /// 当前连接类型（Web = `navigator.connection.type`；不可用时回退 `Unknown`）。
    fn connection_type(&self) -> NetworkConnectionType;

    /// 是否计费网络（`None` = 无法判定）。默认 `None`；Web 端按 `connection.type` 推断。
    fn is_metered(&self) -> Option<bool> {
        None
    }

    /// 是否开启省流量模式（`None` = 无法判定）。默认 `None`；Web 端读 `connection.saveData`。
    fn save_data(&self) -> Option<bool> {
        None
    }

    /// 注册/取消网络变化监听。默认不支持（`false`）；Web 端监听
    /// `window` 的 `online`/`offline` 与 `navigator.connection` 的 `change` 事件。
    fn set_change_listener(&self, listener: Option<NetworkChangeListener>) -> bool {
        let _ = listener;
        false
    }
}

/// USB 设备接入能力抽象（`Usb` 门面在非桌面平台的扩展点）。
///
/// **v1 桌面（Windows/macOS/Linux）由 core 内建 nusb 后端，不注入本槽**；
/// Web/Android/iOS 当前都没有注入实现（`Usb::supported()` 恒 false），保留本槽是为了让
/// 后续接 WebUSB / `UsbManager` 时只加一个 backend、core 与业务代码零改动：
/// - **Web**：WebUSB 只能由用户手势 `requestDevice()` 选设备，`list_devices()` 只能返回已授权设备；
/// - **Android**：`UsbManager` 枚举 + `ACTION_USB_PERMISSION` 授权 Intent + `openDevice` 后走
///   `ParcelFileDescriptor` 传输（与相机权限同一套壳 Activity 静态桥形式）；
/// - **iOS**：无通用 USB 主机 API（仅 MFi / ExternalAccessory 特定硬件），预期永不注入。
///
/// 错误一律用 `Err(String)`（人类可读原因）表达，由 `Usb` 门面统一记账并供 `Usb::error` 读取，
/// 因此实现方无需自己维护错误表。
pub trait UsbOps: Send + Sync {
    /// 枚举设备（只读描述符，不得打开设备或触发授权）；无能力/失败返回空表。
    fn list_devices(&self) -> Vec<UsbDeviceInfo>;

    /// 打开设备并占用指定接口。成功 `Ok(())`，失败 `Err(原因)`。
    fn open(&self, id: &str, interface: u8) -> Result<(), String>;

    /// 关闭句柄并释放接口。返回是否确实关闭了一个已打开句柄。
    fn close(&self, id: &str) -> bool;

    /// 句柄是否处于打开状态。
    fn is_open(&self, id: &str) -> bool;

    /// 从 IN 端点读一次（超时视为合法空结果 `Ok(Vec::new())`，真错误才 `Err`）。
    fn read(
        &self,
        id: &str,
        endpoint: u8,
        max_len: usize,
        timeout_ms: u32,
    ) -> Result<Vec<u8>, String>;

    /// 向 OUT 端点写一次（应阻塞到完成或报错）。
    fn write(&self, id: &str, endpoint: u8, data: &[u8]) -> Result<(), String>;
}

/// 运行期权限申请能力抽象（**仅 Android 注入**）。
///
/// Android 的 `CAMERA` / `RECORD_AUDIO` 等 dangerous 权限必须在运行期弹框授予，查询与弹框
/// 都要经 JNI 回到 Java 侧（见 `huiyu-gui-platform-android` 的 permissions 模块）。桌面/iOS/Web
/// 不注入本槽：[`ensure_permission`] 在无槽时直接视为「无需运行期权限」返回 `Ok`——这些平台的
/// 权限由安装包声明或浏览器授权框承担，不走本接口。
pub trait PermissionOps: Send + Sync {
    /// 查询某项系统权限是否已授予（Android = `Context.checkSelfPermission`，线程安全）。
    fn is_granted(&self, permission: &str) -> bool;

    /// 发起系统授权弹窗。**不得阻塞**（Android 内部经壳 Activity 的 `runOnUiThread` 投递）；
    /// 结果不由返回值表达，由调用方轮询 [`PermissionOps::is_granted`] 确认。
    fn request(&self, permission: &str) -> Result<(), String>;
}

/// UI 任务执行抽象（Phase 2 · D1/D2「回调不阻塞渲染」的平台接缝）。
///
/// core 的回调并发调度（`crate::app::callback_pump`）需要「起一个后台任务、但该任务**必须
/// 仍在 UI 消息泵线程上执行**」的能力。这个保证只有持有 Runtime 的平台 backend 能给：
/// - **原生三端**：UI Runtime 已换 `Builder::new_current_thread()` 且只由 `huiyu-ui-loop`
///   线程 `block_on` 驱动，该 Runtime 上 `spawn` 的任务不会迁移线程，`thread_local!` 视图态
///   契约由「注释里的约定」升级为运行时保证（见各平台 backend 的 `executor.rs`）；
/// - **Web**：JS 单线程，`spawn_local` 天然同线程；
/// - **未注入**（core 单测 / headless 无平台）：[`spawn_ui`] 返回 `false`，调用方必须退化为
///   「就地 await」，即保持改造前的串行语义——测试无需真实平台即可跑通。
///
/// 载荷用 [`BoxFuture`]（native 带 `Send`、wasm 不带），故四端可用同一段 core 代码。
pub trait TaskOps: Send + Sync {
    /// 在 UI 线程所属 Runtime 上后台起一个任务（发射后不管，句柄由实现内部丢弃）。
    fn spawn_ui(&self, fut: BoxFuture<()>);
}

// ---------------------------------------------------------------------------
// M36 · 系统托盘与通知能力槽（纯 Rust，不引 FFI）
// ---------------------------------------------------------------------------

/// 平台能力档位：对齐 M36 验收的「可用 / 降级 / 不适用」三态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapabilityTier {
    /// 原生 OS 实现（真托盘图标 / OS Toast）。当前四端均未达到，留作后续接入点。
    Native,
    /// 应用内降级：语义成立但不落 OS 外壳（四端统一：内存态托盘 + 应用内通知浮层）。
    Degraded,
    /// 未注入：门面 no-op + 一次性 `warn!`（core 单测 / headless 保底态）。
    Unavailable,
}

/// 托盘菜单条目（纯 Rust 内存态模型，不绑定任何原生菜单对象）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayMenu {
    /// 菜单显示文本。
    pub label: String,
    /// 点击时回投给上层的 action id（`TrayOps::click` 的入参）。
    pub action: String,
    /// 是否可选（false 仅展示不派发）。
    pub enabled: bool,
    /// 是否勾选中（供上层画勾，内存态只记账）。
    pub checked: bool,
}

impl TrayMenu {
    /// 构造一条普通可点菜单项。
    pub fn new(action: impl Into<String>, label: impl Into<String>) -> Self {
        Self { label: label.into(), action: action.into(), enabled: true, checked: false }
    }
}

/// 系统托盘能力抽象（M36）。
///
/// 与剪贴板/WebView 同款：core 只定义 trait 与调用入口，真实实现由各平台 backend 注入。
/// - **四端统一**：注入 [`DegradedTray`] / [`DegradedNotification`] 纯 Rust 降级实现
///   （内存态图标/tooltip/菜单 + 点击回调；不引 OS 外壳/FFI），[`CapabilityTier::Degraded`]；
/// - 未注入（core 单测 / headless）：门面 no-op + 一次性 `warn!`，[`CapabilityTier::Unavailable`]。
///
/// 点击回调是 `Fn(&str) + Send + Sync`：抽屉式菜单在 UI 线程以外也可能被触发，故不要求主线程。
/// 托盘菜单点击回调。
pub type TrayMenuClickHandler = Arc<dyn Fn(&str) + Send + Sync>;
pub trait TrayOps: Send + Sync {
    /// 本后端能力档位（降级/原生，由实现方如实上报，门面不猜测）。
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Degraded
    }
    /// 设置托盘图标（降级实现只记账路径，不做 OS 图标加载）。
    fn set_icon(&self, icon_path: &str, tooltip: &str);
    /// 替换整份菜单（降级实现存内存，供 `click` 命中校验）。
    fn set_menu(&self, items: Vec<TrayMenu>);
    /// 当前菜单快照（新 Vec，调用方可自由改）。
    fn menu(&self) -> Vec<TrayMenu>;
    /// 当前 tooltip 快照。
    fn tooltip(&self) -> String;
    /// 当前图标路径快照。
    fn icon(&self) -> String;
    /// 注册/取消菜单点击回调（一个后端只挂一个，重复注册覆盖）。
    fn set_click_handler(&self, handler: Option<TrayMenuClickHandler>);
    /// 派发一次菜单点击：命中且 `enabled` 的 action 才回调，返回是否真正派发。
    fn click(&self, action: &str) -> bool;
}

/// OS 通知能力抽象（M36）。
///
/// - **四端统一**：降级实现转发到已有应用内 `Notification` 浮层（`global_api::notification`），
///   不弹 OS Toast，[`CapabilityTier::Degraded`]；
/// - 未注入（core 单测 / headless）：门面 no-op + 一次性 `warn!`。
pub trait NotificationOps: Send + Sync {
    /// 本后端能力档位。
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Degraded
    }
    /// 显示一条通知；返回是否已被后端接受（降级实现恒 true —— 已投递到应用内浮层）。
    fn show(&self, title: &str, message: &str, message_type: MessageType, duration_ms: u64) -> bool;
}

/// 纯 Rust 降级托盘后端（四端通用，不引 FFI、不接 OS 外壳）。
///
/// 内存态记账图标路径 / tooltip / 菜单 / 点击回调；语义完整、可测、可被上层驱动。
/// 真 OS 托盘图标日后接入 = 换注入另一个 `TrayOps`，core 与业务零改动。
#[derive(Default)]
struct TrayState {
    icon: String,
    tooltip: String,
    menu: Vec<TrayMenu>,
    handler: Option<TrayMenuClickHandler>,
}

pub struct DegradedTray {
    state: Mutex<TrayState>,
}

impl DegradedTray {
    pub fn new() -> Self {
        Self { state: Mutex::new(TrayState::default()) }
    }
}

impl Default for DegradedTray {
    fn default() -> Self {
        Self::new()
    }
}

impl TrayOps for DegradedTray {
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Degraded
    }

    fn set_icon(&self, icon_path: &str, tooltip: &str) {
        let mut state = self.state.lock().expect("degraded tray lock poisoned");
        state.icon = icon_path.to_string();
        state.tooltip = tooltip.to_string();
    }

    fn set_menu(&self, items: Vec<TrayMenu>) {
        self.state.lock().expect("degraded tray lock poisoned").menu = items;
    }

    fn menu(&self) -> Vec<TrayMenu> {
        self.state.lock().expect("degraded tray lock poisoned").menu.clone()
    }

    fn tooltip(&self) -> String {
        self.state.lock().expect("degraded tray lock poisoned").tooltip.clone()
    }

    fn icon(&self) -> String {
        self.state.lock().expect("degraded tray lock poisoned").icon.clone()
    }

    fn set_click_handler(&self, handler: Option<Arc<dyn Fn(&str) + Send + Sync>>) {
        self.state.lock().expect("degraded tray lock poisoned").handler = handler;
    }

    fn click(&self, action: &str) -> bool {
        // 先取出勾选的 handler 与命中判定，再**释放锁**后回调：
        // 回调里若再次 set_menu/tray_click，不会因持锁重入而死锁。
        let (handler, hit) = {
            let state = self.state.lock().expect("degraded tray lock poisoned");
            let hit = state.menu.iter().any(|item| item.action == action && item.enabled);
            (state.handler.clone(), hit)
        };
        if hit
            && let Some(handler) = handler {
                handler(action);
            }
        hit
    }
}

/// 纯 Rust 降级通知后端（四端通用）：转发到已有应用内 `Notification` 浮层，不弹 OS Toast。
pub struct DegradedNotification;

impl NotificationOps for DegradedNotification {
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Degraded
    }

    fn show(&self, title: &str, message: &str, message_type: MessageType, duration_ms: u64) -> bool {
        // 转发既有应用内浮层通路；UiMessage::ShowNotification 已被 app 主循环消费，
        // 这里只是把「OS 通知」语义接到应用内实现，零新增 FFI/依赖。
        crate::common::global_api::notification(title, message, message_type, duration_ms);
        true
    }
}

#[cfg(test)]
mod degraded_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn tray_reports_degraded_tier() {
        assert_eq!(DegradedTray::new().tier(), CapabilityTier::Degraded);
        assert_eq!(DegradedNotification.tier(), CapabilityTier::Degraded);
    }

    #[test]
    fn tray_stores_icon_tooltip_and_menu() {
        let tray = DegradedTray::new();
        tray.set_icon("tray.png", "健康助手");
        tray.set_menu(vec![TrayMenu::new("open", "打开"), TrayMenu::new("quit", "退出")]);
        assert_eq!(tray.icon(), "tray.png");
        assert_eq!(tray.tooltip(), "健康助手");
        let menu = tray.menu();
        assert_eq!(menu.len(), 2);
        assert_eq!(menu[0].action, "open");
        assert_eq!(menu[1].label, "退出");
    }

    #[test]
    fn tray_click_dispatches_only_enabled_actions() {
        let tray = DegradedTray::new();
        let hits = Arc::new(AtomicUsize::new(0));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let hits_c = hits.clone();
        let seen_c = seen.clone();
        tray.set_click_handler(Some(Arc::new(move |action: &str| {
            hits_c.fetch_add(1, Ordering::SeqCst);
            seen_c.lock().unwrap().push(action.to_string());
        })));
        let mut disabled = TrayMenu::new("off", "禁用项");
        disabled.enabled = false;
        tray.set_menu(vec![TrayMenu::new("on", "启用项"), disabled]);

        assert!(tray.click("on"));
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert!(!tray.click("off"), "禁用项不得派发");
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert!(!tray.click("missing"), "未知 action 不得派发");
        assert_eq!(hits.load(Ordering::SeqCst), 1);
        assert_eq!(seen.lock().unwrap().as_slice(), &["on".to_string()]);
    }

    #[test]
    fn tray_click_without_handler_still_reports_hit() {
        let tray = DegradedTray::new();
        tray.set_menu(vec![TrayMenu::new("open", "打开")]);
        assert!(tray.click("open"), "命中即 true，与是否注册回调无关");
    }
}

/// 双槽容器（各自独立 Mutex 与否等价，统一一个锁简化访问）。
struct Slots {
    clipboard: Option<Arc<dyn ClipboardOps>>,
    picker: Option<Arc<dyn FilePickerOps>>,
    webview: Option<Arc<dyn WebviewOps>>,
    video: Option<Arc<dyn VideoOps>>,
    browser: Option<Arc<dyn BrowserOps>>,
    window: Option<Arc<dyn WindowOps>>,
    camera: Option<Arc<dyn CameraOps>>,
    microphone: Option<Arc<dyn MicrophoneOps>>,
    network: Option<Arc<dyn NetworkOps>>,
    usb: Option<Arc<dyn UsbOps>>,
    permission: Option<Arc<dyn PermissionOps>>,
    task: Option<Arc<dyn TaskOps>>,
    tray: Option<Arc<dyn TrayOps>>,
    notification: Option<Arc<dyn NotificationOps>>,
    web_kv: Option<Arc<dyn WebKvOps>>,
}

static SLOTS: OnceLock<Mutex<Slots>> = OnceLock::new();

fn slots() -> &'static Mutex<Slots> {
    SLOTS.get_or_init(|| Mutex::new(Slots { clipboard: None, picker: None, webview: None, video: None, browser: None, window: None, camera: None, microphone: None, network: None, usb: None, permission: None, task: None, tray: None, notification: None, web_kv: None }))
}

/// 注入 UI 任务执行实现（平台 backend 在启动、UI 消息循环线程拉起**之前**调用）。
///
/// 顺序是硬要求：槽位晚于第一条消息到达的话，回调调度会因 [`spawn_ui`] 返回 `false`
/// 而退化为串行 inline await——功能不错但白跑一遍并发改造，故各端均在 `run()` 建表处注入。
pub fn set_task_ops(ops: Arc<dyn TaskOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.task = Some(ops);
}

fn task_ops() -> Option<Arc<dyn TaskOps>> {
    slots().lock().expect("platform slots lock poisoned").task.clone()
}

/// 起一个「保证跑在 UI 线程」的并发任务；返回是否真的交到了平台 Runtime 上。
///
/// `false` = 未注入槽位（core 单测 / headless），调用方**必须**自行就地 await 该 future
/// 的等价逻辑，否则任务连队列都没有、会静默丢失（这是 [`crate::common::task::spawn`]
/// 在 wasm 上踩过的坑，见其模块头）。
///
/// 需要先判断再决定是否构造 future 的调用方请改用 [`has_task_ops`]（本函数在 `false` 时
/// 已消费掉载荷，无法退回）。
pub fn spawn_ui(fut: BoxFuture<()>) -> bool {
    match task_ops() {
        Some(ops) => {
            ops.spawn_ui(fut);
            true
        }
        None => false,
    }
}

/// 平台是否已注入 [`TaskOps`] 槽（即「本进程有没有能把回调起成并发任务的地方」）。
///
/// 与 [`spawn_ui`] 分开提供，是为了让调用方能在**构造 future 之前**分支：未注入时不排队、
/// 不记账，直接 inline await 原有逻辑（改造前语义），从而不必把 already-boxed 的载荷
/// 从失败分支里取回来。
pub fn has_task_ops() -> bool {
    task_ops().is_some()
}

// ---------------------------------------------------------------------------
// M36 · 托盘 / 通知统一门面（槽缺失 → no-op + 一次性 warn，绝不静默）
// ---------------------------------------------------------------------------

/// 按「操作名」去重的一次性告警登记：同一能力点只 warn 一次，避免高频点击刷屏。
static M36_WARNED: OnceLock<Mutex<std::collections::HashSet<&'static str>>> = OnceLock::new();

/// 未注入后端时调用：一次性 `warn!`，明确告知「待实现」而非静默 no-op。
fn warn_unimplemented(op: &'static str) {
    let mut set = M36_WARNED
        .get_or_init(|| Mutex::new(std::collections::HashSet::new()))
        .lock()
        .expect("platform slots lock poisoned");
    if set.insert(op) {
        tracing::warn!(
            "[M36] 平台尚未注入 {op}（托盘/通知能力当前四端均以纯 Rust 降级实现；未注入仅见于 core 单测/headless）"
        );
    }
}

/// 仅供单测重置一次性告警登记，避免测试间互相污染。
#[cfg(test)]
pub(crate) fn reset_m36_warns() {
    if let Some(set) = M36_WARNED.get() {
        set.lock().expect("platform slots lock poisoned").clear();
    }
}

/// 注入托盘实现（四端 backend 启动时调用；重复调用以最后一次为准）。
pub fn set_tray_ops(ops: Arc<dyn TrayOps>) {
    slots().lock().expect("platform slots lock poisoned").tray = Some(ops);
}

/// 注入通知实现（四端 backend 启动时调用；重复调用以最后一次为准）。
pub fn set_notification_ops(ops: Arc<dyn NotificationOps>) {
    slots().lock().expect("platform slots lock poisoned").notification = Some(ops);
}

/// 仅供单测清空 M36 两槽，避免并行测试间互相污染。
#[cfg(test)]
pub(crate) fn clear_m36_ops() {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.tray = None;
    guard.notification = None;
}

fn tray_ops() -> Option<Arc<dyn TrayOps>> {
    slots().lock().expect("platform slots lock poisoned").tray.clone()
}

fn notification_ops() -> Option<Arc<dyn NotificationOps>> {
    slots().lock().expect("platform slots lock poisoned").notification.clone()
}

/// 本平台托盘能力档位：未注入 = [`CapabilityTier::Unavailable`]。
pub fn tray_tier() -> CapabilityTier {
    match tray_ops() {
        Some(ops) => ops.tier(),
        None => CapabilityTier::Unavailable,
    }
}

/// 本平台通知能力档位：未注入 = [`CapabilityTier::Unavailable`]。
pub fn notification_tier() -> CapabilityTier {
    match notification_ops() {
        Some(ops) => ops.tier(),
        None => CapabilityTier::Unavailable,
    }
}

/// 设置托盘图标与 tooltip。未注入时 no-op + 一次性 warn。
pub fn tray_set_icon(icon_path: &str, tooltip: &str) {
    match tray_ops() {
        Some(ops) => ops.set_icon(icon_path, tooltip),
        None => warn_unimplemented("tray.set_icon"),
    }
}

/// 替换整份托盘菜单。未注入时 no-op + 一次性 warn。
pub fn tray_set_menu(items: Vec<TrayMenu>) {
    match tray_ops() {
        Some(ops) => ops.set_menu(items),
        None => warn_unimplemented("tray.set_menu"),
    }
}

/// 当前托盘菜单快照；未注入返回空表（并一次性 warn）。
pub fn tray_menu() -> Vec<TrayMenu> {
    if let Some(ops) = tray_ops() { ops.menu() } else {
        warn_unimplemented("tray.menu");
        Vec::new()
    }
}

/// 当前托盘 tooltip；未注入返回空串（并一次性 warn）。
pub fn tray_tooltip() -> String {
    if let Some(ops) = tray_ops() { ops.tooltip() } else {
        warn_unimplemented("tray.tooltip");
        String::new()
    }
}

/// 当前托盘图标路径；未注入返回空串（并一次性 warn）。
pub fn tray_icon() -> String {
    if let Some(ops) = tray_ops() { ops.icon() } else {
        warn_unimplemented("tray.icon");
        String::new()
    }
}

/// 注册/取消托盘菜单点击回调。未注入时 no-op + 一次性 warn。
pub fn tray_set_click_handler(handler: Option<TrayMenuClickHandler>) {
    match tray_ops() {
        Some(ops) => ops.set_click_handler(handler),
        None => warn_unimplemented("tray.set_click_handler"),
    }
}

/// 派发一次托盘菜单点击，返回是否命中并回调。未注入返回 false + 一次性 warn。
pub fn tray_click(action: &str) -> bool {
    if let Some(ops) = tray_ops() { ops.click(action) } else {
        warn_unimplemented("tray.click");
        false
    }
}

/// 显示一条通知。未注入时 no-op + 一次性 warn，返回 false（未被接受）。
pub fn notification_show(
    title: &str,
    message: &str,
    message_type: MessageType,
    duration_ms: u64,
) -> bool {
    if let Some(ops) = notification_ops() { ops.show(title, message, message_type, duration_ms) } else {
        warn_unimplemented("notification.show");
        false
    }
}

// ---------------------------------------------------------------------------
// Web 专属 KV 存储门面（localStorage / sessionStorage）
// ---------------------------------------------------------------------------

/// 浏览器端 KV 存储域：对应 `window.localStorage` 与 `window.sessionStorage`。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WebKvScope {
    /// 持久域（`localStorage`）：同源跨会话保留，直到显式清除或浏览器清理站点数据。
    LocalStorage,
    /// 会话域（`sessionStorage`）：仅当前标签页会话有效，关闭标签页即失效。
    SessionStore,
}

/// Web 端 KV 存储能力抽象。
///
/// **只有 Web(WASM) 后端注入本槽**：`huiyu-gui-platform-web` 在 `install()` 中绑定
/// `web_sys::Storage` 实现；桌面 / Android / iOS 不注入，门面一律 no-op + 一次性 `warn!`，
/// 并用 [`web_kv_tier()`] / [`web_kv_available()`] 如实上报不可用态。
///
/// 业务跨平台写法：`#[cfg(target_arch = "wasm32")]` 分支内调用，或先用 `web_kv_available()`
/// 判定再读写（桌面端可继续沿用各自的配置文件持久化）。
pub trait WebKvOps: Send + Sync {
    /// 本后端能力档位（浏览器原生 Storage 为 [`CapabilityTier::Native`]）。
    fn tier(&self) -> CapabilityTier {
        CapabilityTier::Native
    }
    /// 读取 key；不存在或存储不可用时返回 `None`。
    fn get(&self, scope: WebKvScope, key: &str) -> Option<String>;
    /// 写入 key；失败（配额超限 / 隐私模式禁用 / 无 `window`）时返回错误原因。
    fn set(&self, scope: WebKvScope, key: &str, value: &str) -> Result<(), String>;
    /// 删除 key。
    fn remove(&self, scope: WebKvScope, key: &str);
    /// 清空该域全部 key。
    fn clear(&self, scope: WebKvScope);
    /// 枚举该域全部 key（按浏览器返回顺序）。
    fn keys(&self, scope: WebKvScope) -> Vec<String>;
}

/// 按「操作名」去重的一次性告警：非 Web 平台调用 KV API 时仅 warn 一次，不刷屏。
static WEB_KV_WARNED: OnceLock<Mutex<std::collections::HashSet<&'static str>>> = OnceLock::new();

fn warn_web_kv_unavailable(op: &'static str) {
    let mut set = WEB_KV_WARNED
        .get_or_init(|| Mutex::new(std::collections::HashSet::new()))
        .lock()
        .expect("platform slots lock poisoned");
    if set.insert(op) {
        tracing::warn!("[web-kv] {op} 仅在 Web(WASM) 端可用；当前平台未注入 WebKvOps，操作已跳过");
    }
}

/// 注入 Web KV 实现（仅 `huiyu-gui-platform-web::install()` 调用；重复注入以最后一次为准）。
pub fn set_web_kv_ops(ops: Arc<dyn WebKvOps>) {
    slots().lock().expect("platform slots lock poisoned").web_kv = Some(ops);
}

/// 仅供单测清空 Web KV 槽与告警登记，避免并行测试间互相污染。
#[cfg(test)]
pub(crate) fn clear_web_kv_ops() {
    slots().lock().expect("platform slots lock poisoned").web_kv = None;
    if let Some(set) = WEB_KV_WARNED.get() {
        set.lock().expect("platform slots lock poisoned").clear();
    }
}

fn web_kv_ops() -> Option<Arc<dyn WebKvOps>> {
    slots().lock().expect("platform slots lock poisoned").web_kv.clone()
}

/// 本平台 Web KV 能力档位：未注入（非 Web 端）= [`CapabilityTier::Unavailable`]。
pub fn web_kv_tier() -> CapabilityTier {
    match web_kv_ops() {
        Some(ops) => ops.tier(),
        None => CapabilityTier::Unavailable,
    }
}

/// 本平台是否可读写浏览器 `localStorage` / `sessionStorage`（仅 Web 端为 true）。
pub fn web_kv_available() -> bool {
    web_kv_ops().is_some()
}

/// 按存储域读取 KV。未注入时返回 `None` + 一次性 warn。
pub fn web_kv_get(scope: WebKvScope, key: &str) -> Option<String> {
    if let Some(ops) = web_kv_ops() { ops.get(scope, key) } else {
        warn_web_kv_unavailable("web_kv.get");
        None
    }
}

/// 按存储域写入 KV。未注入时返回 `Err` + 一次性 warn。
pub fn web_kv_set(scope: WebKvScope, key: &str, value: &str) -> Result<(), String> {
    if let Some(ops) = web_kv_ops() { ops.set(scope, key, value) } else {
        warn_web_kv_unavailable("web_kv.set");
        Err("Web KV 仅在 Web(WASM) 端可用：当前平台未注入 WebKvOps".to_string())
    }
}

/// 按存储域删除 KV。未注入时 no-op + 一次性 warn。
pub fn web_kv_remove(scope: WebKvScope, key: &str) {
    match web_kv_ops() {
        Some(ops) => ops.remove(scope, key),
        None => warn_web_kv_unavailable("web_kv.remove"),
    }
}

/// 按存储域清空 KV。未注入时 no-op + 一次性 warn。
pub fn web_kv_clear(scope: WebKvScope) {
    match web_kv_ops() {
        Some(ops) => ops.clear(scope),
        None => warn_web_kv_unavailable("web_kv.clear"),
    }
}

/// 按存储域枚举 key。未注入时返回空表 + 一次性 warn。
pub fn web_kv_keys(scope: WebKvScope) -> Vec<String> {
    if let Some(ops) = web_kv_ops() { ops.keys(scope) } else {
        warn_web_kv_unavailable("web_kv.keys");
        Vec::new()
    }
}

/// 读 `localStorage[key]`（仅 Web 端有效）。
pub fn local_storage_get(key: &str) -> Option<String> {
    web_kv_get(WebKvScope::LocalStorage, key)
}

/// 写 `localStorage[key]`（仅 Web 端有效）。
pub fn local_storage_set(key: &str, value: &str) -> Result<(), String> {
    web_kv_set(WebKvScope::LocalStorage, key, value)
}

/// 删 `localStorage[key]`（仅 Web 端有效）。
pub fn local_storage_remove(key: &str) {
    web_kv_remove(WebKvScope::LocalStorage, key)
}

/// 清空 `localStorage`（仅 Web 端有效）。
pub fn local_storage_clear() {
    web_kv_clear(WebKvScope::LocalStorage)
}

/// 枚举 `localStorage` 全部 key（仅 Web 端有效）。
pub fn local_storage_keys() -> Vec<String> {
    web_kv_keys(WebKvScope::LocalStorage)
}

/// 读 `sessionStorage[key]`（仅 Web 端有效）。
pub fn session_store_get(key: &str) -> Option<String> {
    web_kv_get(WebKvScope::SessionStore, key)
}

/// 写 `sessionStorage[key]`（仅 Web 端有效）。
pub fn session_store_set(key: &str, value: &str) -> Result<(), String> {
    web_kv_set(WebKvScope::SessionStore, key, value)
}

/// 删 `sessionStorage[key]`（仅 Web 端有效）。
pub fn session_store_remove(key: &str) {
    web_kv_remove(WebKvScope::SessionStore, key)
}

/// 清空 `sessionStorage`（仅 Web 端有效）。
pub fn session_store_clear() {
    web_kv_clear(WebKvScope::SessionStore)
}

/// 枚举 `sessionStorage` 全部 key（仅 Web 端有效）。
pub fn session_store_keys() -> Vec<String> {
    web_kv_keys(WebKvScope::SessionStore)
}

/// 注入剪贴板实现（平台 backend 启动时调用；重复调用以最后一次为准）。
pub fn set_clipboard_ops(ops: Arc<dyn ClipboardOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.clipboard = Some(ops);
}

/// 注入文件选择实现（平台 backend 启动时调用）。
pub fn set_file_picker_ops(ops: Arc<dyn FilePickerOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.picker = Some(ops);
}

/// 注入 WebView 实现（平台 backend 启动时调用）。
pub fn set_webview_ops(ops: Arc<dyn WebviewOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.webview = Some(ops);
}

/// 注入视频播放实现（Web backend 启动时调用；桌面/Android 走内建 VideoEngine，不注入）。
pub fn set_video_ops(ops: Arc<dyn VideoOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.video = Some(ops);
}

/// 注入外部浏览器实现（平台 backend 启动时调用；桌面无需，走内建回退）。
pub fn set_browser_ops(ops: Arc<dyn BrowserOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.browser = Some(ops);
}

/// 注入顶层窗口打开策略（仅 Web backend 调用；桌面/Android/iOS 不注入，走各自内建建窗）。
pub fn set_window_ops(ops: Arc<dyn WindowOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.window = Some(ops);
}

fn window_ops() -> Option<Arc<dyn WindowOps>> {
    slots().lock().expect("platform slots lock poisoned").window.clone()
}

/// 尝试把 `ui_name`（已确定为 `Window` 根）交给平台后端的「独立顶层窗口」承载。
///
/// 返回是否已被接管：Web 注入后为真（已开新标签页），原生三端未注入恒为假，
/// 调用方据此回退到原有的 `CreateWindowForView` 系统建窗路径。见
/// [`Application::navigate_to_view`](crate::app::app::Application::navigate_to_view)。
pub fn open_view_window(ui_name: &str) -> bool {
    match window_ops() {
        Some(ops) => ops.open_view_window(ui_name),
        None => false,
    }
}

/// 本平台是否支持「由框架再开一个系统顶层窗口」。
///
/// [`Application::navigate_to_view`](crate::app::app::Application::navigate_to_view) 命中
/// `Window` 根视图时据此决定「新开窗口」还是「原地替换」：
/// - 桌面 / Web / iOS：支持（Web 经 [`WindowOps`] 另开浏览器标签页，语义等价）；
/// - **Android：否**——Activity 只提供一个 NativeWindow，winit 的 Android 后端不支持第二次
///   `create_window`。故 `Window` 根视图与普通视图一样在当前界面原地显示，
///   「根是不是 `Window`」对 Android 没有区别。
pub fn supports_multi_window() -> bool {
    !cfg!(target_os = "android")
}

fn camera_ops() -> Option<Arc<dyn CameraOps>> {
    slots().lock().expect("platform slots lock poisoned").camera.clone()
}

/// 注入摄像头采集实现（Web/Android/iOS backend 启动时调用；桌面走内建 nokhwa，不注入）。
pub fn set_camera_ops(ops: Arc<dyn CameraOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.camera = Some(ops);
}

/// 是否存在可注入的摄像头后端（非桌面平台据此区分「有后端」与「真不支持」）。
pub fn camera_ops_available() -> bool {
    camera_ops().is_some()
}

/// 把一次打开请求转交平台后端；未注入时返回 `false`（调用方按「本平台不支持」处置）。
pub fn open_camera_view(id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool {
    match camera_ops() {
        Some(ops) => ops.open(id, index, width, height, fps),
        None => false,
    }
}

/// 把一次关闭请求转交平台后端；未注入时为安全 no-op。
pub fn close_camera_view(id: &str) {
    if let Some(ops) = camera_ops() {
        ops.close(id);
    }
}

/// 把一次设备列表枚举请求转交平台后端；未注入时返回空表。
pub fn list_camera_devices() -> Vec<CameraDevice> {
    match camera_ops() {
        Some(ops) => ops.list_devices(),
        None => Vec::new(),
    }
}

fn microphone_ops() -> Option<Arc<dyn MicrophoneOps>> {
    slots().lock().expect("platform slots lock poisoned").microphone.clone()
}

/// 注入麦克风采集实现（仅 Web backend 调用；桌面/Android/iOS 走 core 内建 cpal，不注入）。
pub fn set_microphone_ops(ops: Arc<dyn MicrophoneOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.microphone = Some(ops);
}

/// 是否存在已注入的麦克风后端（用于区分「有后端但没权限」与「本平台真不支持」）。
pub fn microphone_ops_available() -> bool {
    microphone_ops().is_some()
}

/// 把一次麦克风打开请求转交平台后端；未注入时返回 `false`（调用方按「不支持」处置）。
pub fn open_microphone_view(
    id: &str,
    index: usize,
    sample_rate: u32,
    options: &MicrophoneOptions,
) -> bool {
    match microphone_ops() {
        Some(ops) => ops.open(id, index, sample_rate, options),
        None => false,
    }
}

/// 把一次麦克风关闭请求转交平台后端；未注入时为安全 no-op。
pub fn close_microphone_view(id: &str) {
    if let Some(ops) = microphone_ops() {
        ops.close(id);
    }
}

/// 把一次麦克风设备枚举请求转交平台后端；未注入时返回空表。
pub fn list_microphone_devices() -> Vec<MicrophoneDevice> {
    match microphone_ops() {
        Some(ops) => ops.list_devices(),
        None => Vec::new(),
    }
}

/// 把录音 WAV 字节交给平台保存（Web 下载）；未注入或后端不支持时返回 `false`。
pub fn save_microphone_recording(name: &str, bytes: &[u8]) -> bool {
    match microphone_ops() {
        Some(ops) => ops.save_recording(name, bytes),
        None => false,
    }
}

/// 麦克风权限是否已授予（仅 Android 等注入了权限桥的平台返回 `Some`）。
#[cfg(not(target_arch = "wasm32"))]
pub fn microphone_permission_granted() -> Option<bool> {
    permission_ops().map(|ops| ops.is_granted("android.permission.RECORD_AUDIO"))
}

/// 麦克风权限是否已授予（wasm 无运行期权限桥，恒 `None`）。
#[cfg(target_arch = "wasm32")]
pub fn microphone_permission_granted() -> Option<bool> {
    None
}

/// 平台后端缓存的麦克风授权状态（Web）；未注入时 `Unknown`。
pub fn microphone_permission_state() -> PermissionState {
    match microphone_ops() {
        Some(ops) => ops.permission_state(),
        None => PermissionState::Unknown,
    }
}

fn network_ops() -> Option<Arc<dyn NetworkOps>> {
    slots().lock().expect("platform slots lock poisoned").network.clone()
}

/// 注入网卡枚举实现（仅 Web backend 调用；桌面/Android/iOS 走 core 内建 if-addrs，不注入）。
pub fn set_network_ops(ops: Arc<dyn NetworkOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.network = Some(ops);
}

/// 是否存在已注入的网卡后端。
pub fn network_ops_available() -> bool {
    network_ops().is_some()
}

/// 把一次网卡枚举请求转交平台后端；未注入时返回空表。
pub fn list_network_interfaces() -> Vec<NetworkInterfaceInfo> {
    match network_ops() {
        Some(ops) => ops.list_interfaces(),
        None => Vec::new(),
    }
}

/// 当前是否联网（Web 槽）；未注入时返回 `false`（原生侧直接看接口状态，不走此路径）。
pub fn network_is_online() -> bool {
    match network_ops() {
        Some(ops) => ops.is_online(),
        None => false,
    }
}

/// 当前连接类型（Web 槽）；未注入时返回 [`NetworkConnectionType::Unknown`]。
pub fn network_connection_type() -> NetworkConnectionType {
    match network_ops() {
        Some(ops) => ops.connection_type(),
        None => NetworkConnectionType::Unknown,
    }
}

/// 是否计费网络（Web 槽）；未注入或后端不确定时 `None`。
pub fn network_is_metered() -> Option<bool> {
    match network_ops() {
        Some(ops) => ops.is_metered(),
        None => None,
    }
}

/// 是否开启省流量模式（Web 槽）；未注入或后端不确定时 `None`。
pub fn network_save_data() -> Option<bool> {
    match network_ops() {
        Some(ops) => ops.save_data(),
        None => None,
    }
}

/// 注册网络变化监听（Web 槽：`online` / `offline` / `connection.change` 事件）；
/// 未注入或后端不支持时返回 `false`。
pub fn network_set_change_listener(listener: Option<NetworkChangeListener>) -> bool {
    match network_ops() {
        Some(ops) => ops.set_change_listener(listener),
        None => false,
    }
}

fn usb_ops() -> Option<Arc<dyn UsbOps>> {
    slots().lock().expect("platform slots lock poisoned").usb.clone()
}

/// 注入 USB 后端（Web/Android 将来接入时调用；桌面走 core 内建 nusb，不注入）。
pub fn set_usb_ops(ops: Arc<dyn UsbOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.usb = Some(ops);
}

/// 是否存在已注入的 USB 后端（`Usb::supported()` 据此判断非桌面平台能否用）。
pub fn usb_ops_available() -> bool {
    usb_ops().is_some()
}

/// 把一次 USB 设备枚举请求转交平台后端；未注入时返回空表。
pub fn usb_list_devices() -> Vec<UsbDeviceInfo> {
    match usb_ops() {
        Some(ops) => ops.list_devices(),
        None => Vec::new(),
    }
}

/// 把一次 USB 打开请求转交平台后端；未注入时返回可读错误（而非静默失败）。
pub fn usb_open(id: &str, interface: u8) -> Result<(), String> {
    match usb_ops() {
        Some(ops) => ops.open(id, interface),
        None => Err(
            "当前平台没有 USB 后端（v1 仅桌面 Windows/macOS/Linux 内建 nusb；Web/Android/iOS 未接入）"
                .to_string(),
        ),
    }
}

/// 把一次 USB 关闭请求转交平台后端；未注入或未打开时返回 `false`。
pub fn usb_close(id: &str) -> bool {
    match usb_ops() {
        Some(ops) => ops.close(id),
        None => false,
    }
}

/// 询问平台后端某句柄是否打开；未注入时恒 `false`。
pub fn usb_is_open(id: &str) -> bool {
    match usb_ops() {
        Some(ops) => ops.is_open(id),
        None => false,
    }
}

/// 把一次 USB IN 端点读取转交平台后端；未注入时返回可读错误。
pub fn usb_read(
    id: &str,
    endpoint: u8,
    max_len: usize,
    timeout_ms: u32,
) -> Result<Vec<u8>, String> {
    match usb_ops() {
        Some(ops) => ops.read(id, endpoint, max_len, timeout_ms),
        None => Err("当前平台没有 USB 后端".to_string()),
    }
}

/// 把一次 USB OUT 端点写入转交平台后端；未注入时返回可读错误。
pub fn usb_write(id: &str, endpoint: u8, data: &[u8]) -> Result<(), String> {
    match usb_ops() {
        Some(ops) => ops.write(id, endpoint, data),
        None => Err("当前平台没有 USB 后端".to_string()),
    }
}

// 权限桥在原生目标与 wasm 上都可查询（wasm 只是没有注入者，恒为不可用），
// 故不再按目标门控；`ensure_permission` 仍只编译到原生目标。
fn permission_ops() -> Option<Arc<dyn PermissionOps>> {
    slots().lock().expect("platform slots lock poisoned").permission.clone()
}

/// 注入运行期权限桥（仅 Android backend 调用；其余平台无需运行期权限，不注入）。
pub fn set_permission_ops(ops: Arc<dyn PermissionOps>) {
    let mut guard = slots().lock().expect("platform slots lock poisoned");
    guard.permission = Some(ops);
}

/// 当前平台是否具备运行期权限桥。
///
/// 仅 Android 注入（`CAMERA` / `RECORD_AUDIO` 等 dangerous 权限必须运行期弹框）；
/// 桌面/iOS/Web 无此概念，恒 `false`。页面据此区分「无需运行期授权」与「未授予」：
/// 前者应展示平台差异说明，而不是把查询结果当成「权限被拒」。
pub fn permission_available() -> bool {
    permission_ops().is_some()
}

/// 查询某项运行期权限是否已授予；权限名用平台原生写法（Android：`android.permission.CAMERA`）。
///
/// 未注入权限桥的平台恒 `false`（`INTERNET` 这类普通权限也查不到），先看
/// [`permission_available`] 再解释结果。Android 上普通权限（如 `INTERNET`）安装即授予，
/// 查询同样返回 `true`，但**不会**也无法弹框。
pub fn permission_is_granted(permission: &str) -> bool {
    match permission_ops() {
        Some(ops) => ops.is_granted(permission),
        None => false,
    }
}

/// 发起系统授权弹窗（**不阻塞**，结果由调用方轮询 [`permission_is_granted`] 确认）。
///
/// 与 [`ensure_permission`] 的区别：本函数立即返回、不在调用线程里等用户点授权框，
/// 可在 UI 回调里直接调（Android 实现内部经壳 Activity 的 `runOnUiThread` 投递）；
/// 需要「申请并等结果」的采集线程应改用 [`ensure_permission`]。
/// 未注入权限桥的平台返回 `Err`（没有运行期权限可申请）。
pub fn permission_request(permission: &str) -> Result<(), String> {
    match permission_ops() {
        Some(ops) => ops.request(permission),
        None => Err("当前平台没有运行期权限桥（仅 Android 需要）".to_string()),
    }
}

/// 确保某项运行期权限已授予：已授予立即返回；否则弹框并轮询等待（上限 30s）。
///
/// `stop` 置位立即放弃（用户已关闭/离开页面），此时返回 `Err((_, true))`；真失败返回
/// `Err((原因, false))`。未注入权限桥的平台（桌面/iOS/Web）直接 `Ok(())`。
///
/// ⚠ 只可在**采集专用线程**调用：内部会 `sleep` 轮询最多 30s（等待用户点授权框），
/// 放到 UI 消息循环线程会直接冻结整个界面。Android 的麦克风/摄像头开流前各调一次。
#[cfg(not(target_arch = "wasm32"))]
pub fn ensure_permission(permission: &str, stop: &AtomicBool) -> Result<(), (String, bool)> {
    let Some(ops) = permission_ops() else { return Ok(()) };
    if ops.is_granted(permission) {
        return Ok(());
    }
    ops.request(permission).map_err(|e| (e, false))?;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
        if stop.load(Ordering::SeqCst) {
            return Err(("已取消".to_string(), true));
        }
        if ops.is_granted(permission) {
            tracing::debug!("[Permission] '{permission}' 已授予");
            return Ok(());
        }
    }
    Err((format!("权限 {permission} 未授予（授权框超时或被拒）"), false))
}

fn browser_ops() -> Option<Arc<dyn BrowserOps>> {
    slots().lock().expect("platform slots lock poisoned").browser.clone()
}

/// 桌面内建默认浏览器回退（仅原生桌面目标编译；Android/iOS/wasm 天然排除）。
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn desktop_open_url(url: &str) {
    use std::process::{Command, Stdio};
    // Windows 用 explorer 而非 cmd start：explorer 是 GUI 程序，不会像 cmd 那样
    // 闪一个新控制台窗口（GUI 子系统应用 spawn 控制台程序会分配新控制台）。
    #[cfg(windows)]
    let mut cmd = { let mut c = Command::new("explorer"); c.arg(url); c };
    #[cfg(target_os = "macos")]
    let mut cmd = { let mut c = Command::new("open"); c.arg(url); c };
    #[cfg(target_os = "linux")]
    let mut cmd = { let mut c = Command::new("xdg-open"); c.arg(url); c };
    let _ = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    // spawn 后立即丢弃句柄：子进程存续与 GUI 应用无关，不等待退出避免阻塞点击回调。
}

/// 用系统浏览器打开 URL 的统一入口（Link 组件 href 点击经此分发）。
/// 优先槽实现（Web 按 target 语义跳转/开新标签）；桌面未注入时回退内建
/// 默认浏览器打开；Android/iOS 两端既无注入也无内建实现，安全 no-op。
pub fn open_url(url: &str, target: &str) {
    if url.is_empty() {
        return;
    }
    if let Some(ops) = browser_ops() {
        ops.open(url, target);
        return;
    }
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    desktop_open_url(url);
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (url, target);
    }
}

fn webview_ops() -> Option<Arc<dyn WebviewOps>> {
    slots().lock().expect("platform slots lock poisoned").webview.clone()
}

/// 是否存在可用的 WebView 后端（决定 Html 组件走真实叠加还是仅占位渲染）。
pub fn webview_available() -> bool {
    webview_ops().is_some()
}

/// 幂等创建/更新一个 Html 叠加层。未注入后端时为安全 no-op。
#[allow(clippy::too_many_arguments)]
pub fn html_upsert(handle: &str, window_id: u64, content: &HtmlContent, x: f32, y: f32, w: f32, h: f32, new_window: &str, hosts: &str) {
    if let Some(ops) = webview_ops() {
        ops.upsert(handle, window_id, content, x, y, w, h, new_window, hosts);
    }
}

/// 更新既有 Html 叠加层的位置尺寸。未注入后端时 no-op。
pub fn html_set_bounds(handle: &str, window_id: u64, x: f32, y: f32, w: f32, h: f32) {
    if let Some(ops) = webview_ops() {
        ops.set_bounds(handle, window_id, x, y, w, h);
    }
}

/// 显示/隐藏 Html 叠加层。未注入后端时 no-op。
pub fn html_set_visible(handle: &str, window_id: u64, visible: bool) {
    if let Some(ops) = webview_ops() {
        ops.set_visible(handle, window_id, visible);
    }
}

/// 在 Html 叠加层内执行 JS。未注入后端时 no-op。
pub fn html_evaluate(handle: &str, window_id: u64, js: &str) {
    if let Some(ops) = webview_ops() {
        ops.evaluate(handle, window_id, js);
    }
}

/// 在 Html 叠加层内执行 JS 并将结果经 `@evalresult` 事件回传。未注入后端时 no-op。
pub fn html_evaluate_result(handle: &str, window_id: u64, js: &str) {
    if let Some(ops) = webview_ops() {
        ops.evaluate_result(handle, window_id, js);
    }
}

/// 后退一条导航历史。未注入后端时 no-op。
pub fn html_go_back(handle: &str, window_id: u64) {
    if let Some(ops) = webview_ops() {
        ops.go_back(handle, window_id);
    }
}

/// 前进一条导航历史。未注入后端时 no-op。
pub fn html_go_forward(handle: &str, window_id: u64) {
    if let Some(ops) = webview_ops() {
        ops.go_forward(handle, window_id);
    }
}

/// 重新加载当前页。未注入后端时 no-op。
pub fn html_reload(handle: &str, window_id: u64) {
    if let Some(ops) = webview_ops() {
        ops.reload(handle, window_id);
    }
}

/// 查询导航历史状态，结果经 `@historystate` 事件回传。未注入后端时 no-op。
pub fn html_query_history(handle: &str, window_id: u64) {
    if let Some(ops) = webview_ops() {
        ops.query_history(handle, window_id);
    }
}

/// 销毁 Html 叠加层。未注入后端时 no-op。
pub fn html_close(handle: &str, window_id: u64) {
    if let Some(ops) = webview_ops() {
        ops.close(handle, window_id);
    }
}

// ---------------------------------------------------------------------------
// 视频播放统一入口（Web 原生 <video> 叠加；桌面/Android 未注入→no-op）
// ---------------------------------------------------------------------------

fn video_ops() -> Option<Arc<dyn VideoOps>> {
    slots().lock().expect("platform slots lock poisoned").video.clone()
}

/// 是否存在可用的视频后端（决定 Video 组件走原生叠加层还是内建引擎/占位）。
pub fn video_available() -> bool {
    video_ops().is_some()
}

/// 幂等创建/更新一个 `<video>` 叠加层。未注入后端时为安全 no-op。
#[allow(clippy::too_many_arguments)]
pub fn video_upsert(handle: &str, window_id: u64, src_path: &str, x: f32, y: f32, w: f32, h: f32, autoplay: bool, r#loop: bool, volume: f32) {
    if let Some(ops) = video_ops() {
        ops.upsert(handle, window_id, src_path, x, y, w, h, autoplay, r#loop, volume);
    }
}

/// 更新既有 `<video>` 叠加层的位置尺寸。未注入后端时 no-op。
pub fn video_set_bounds(handle: &str, window_id: u64, x: f32, y: f32, w: f32, h: f32) {
    if let Some(ops) = video_ops() {
        ops.set_bounds(handle, window_id, x, y, w, h);
    }
}

/// 显示/隐藏 `<video>` 叠加层。未注入后端时 no-op。
pub fn video_set_visible(handle: &str, window_id: u64, visible: bool) {
    if let Some(ops) = video_ops() {
        ops.set_visible(handle, window_id, visible);
    }
}

/// 播放。未注入后端时 no-op。
pub fn video_play(handle: &str, window_id: u64) {
    if let Some(ops) = video_ops() {
        ops.play(handle, window_id);
    }
}

/// 暂停。未注入后端时 no-op。
pub fn video_pause(handle: &str, window_id: u64) {
    if let Some(ops) = video_ops() {
        ops.pause(handle, window_id);
    }
}

/// 停止。未注入后端时 no-op。
pub fn video_stop(handle: &str, window_id: u64) {
    if let Some(ops) = video_ops() {
        ops.stop(handle, window_id);
    }
}

/// 跳转秒数。未注入后端时 no-op。
pub fn video_seek(handle: &str, window_id: u64, secs: f64) {
    if let Some(ops) = video_ops() {
        ops.seek(handle, window_id, secs);
    }
}

/// 设置音量。未注入后端时 no-op。
pub fn video_set_volume(handle: &str, window_id: u64, volume: f32) {
    if let Some(ops) = video_ops() {
        ops.set_volume(handle, window_id, volume);
    }
}

/// 设置循环。未注入后端时 no-op。
pub fn video_set_loop(handle: &str, window_id: u64, r#loop: bool) {
    if let Some(ops) = video_ops() {
        ops.set_loop(handle, window_id, r#loop);
    }
}

/// 销毁 `<video>` 叠加层。未注入后端时 no-op。
pub fn video_close(handle: &str, window_id: u64) {
    if let Some(ops) = video_ops() {
        ops.close(handle, window_id);
    }
}

fn clipboard_ops() -> Option<Arc<dyn ClipboardOps>> {
    slots().lock().expect("platform slots lock poisoned").clipboard.clone()
}

fn picker_ops() -> Option<Arc<dyn FilePickerOps>> {
    let injected = slots().lock().expect("platform slots lock poisoned").picker.clone();
    if injected.is_some() {
        return injected;
    }
    // 桌面未注入时回退内建 rfd 后端（与剪贴板回退 arboard 同款）。收进槽而非留在组件里，
    // 是为了让 open_native / Upload / global_api 的调用点在四端走同一条通路。
    // cfg 与依赖的桌面 target 门控（rfd 仅 any(windows,macos,linux) 引入）严格对齐，
    // 保证「编译本分支 ⟺ rfd 在依赖图内」，非桌面 target 走下方 `None` 降级分支。
    #[cfg(all(
        feature = "sys-filedialog",
        any(windows, target_os = "macos", target_os = "linux")
    ))]
    {
        static BUILTIN: OnceLock<Arc<dyn FilePickerOps>> = OnceLock::new();
        Some(BUILTIN.get_or_init(|| Arc::new(rfd_backend::RfdPicker)).clone())
    }
    #[cfg(not(all(
        feature = "sys-filedialog",
        any(windows, target_os = "macos", target_os = "linux")
    )))]
    {
        None
    }
}

// ---------------------------------------------------------------------------
// 剪贴板统一入口
// ---------------------------------------------------------------------------

/// 桌面内建 arboard 后端（仅桌面三端且启用 `sys-clipboard` 时编译，与依赖的桌面 target 门控一致）。
#[cfg(all(
    feature = "sys-clipboard",
    any(windows, target_os = "macos", target_os = "linux")
))]
mod arboard_backend {
    // 【Phase 2 并发化的安全依据（审计结论）】本句柄缓存是「同步栈内 RAII」：
    // `with_clipboard` 收 `FnOnce(&mut Clipboard) -> R`，借用在同一次同步调用里
    // 取得并归还，闭包不可能是 async（`R` 同步产出），故 `RefMut` 永不跨 `.await`，
    // 也就不存在「别的回调任务插进来看到半截借用」或 `already borrowed` 的窗口。
    // `clipboard_get`/`clipboard_put` 本身也是同步 fn，被 async 回调调用时同样在
    // 一个不可分割的同步段内完成。
    thread_local! {
        /// 剪贴板句柄（arboard::Clipboard 非 Send，按线程惰性持有）
        static CLIPBOARD: std::cell::RefCell<Option<arboard::Clipboard>> =
            const { std::cell::RefCell::new(None) };
    }

    fn with_clipboard<R>(f: impl FnOnce(&mut arboard::Clipboard) -> R) -> Option<R> {
        CLIPBOARD.with(|c| {
            let mut borrow = c.borrow_mut();
            if borrow.is_none() {
                *borrow = arboard::Clipboard::new().ok();
            }
            borrow.as_mut().map(f)
        })
    }

    pub fn get_text() -> Option<String> {
        with_clipboard(|cb| cb.get_text().ok()).flatten()
    }

    pub fn put_text(text: &str) {
        let text = text.to_string();
        let _ = with_clipboard(move |cb| {
            let _ = cb.set_text(text);
        });
    }
}

/// 桌面内建 rfd 后端（仅桌面三端且启用 `sys-filedialog` 时编译，与依赖的桌面 target 门控一致）。
///
/// 用 [`rfd::AsyncFileDialog`]：它在独立线程内跑原生对话框的事件循环并以 oneshot 回传
/// 结果，`.await` 期间挂起当前异步任务而不阻塞 tokio 工作线程、也不占 UI 线程，
/// 故可安全地在视图回调（`async fn`）与组件点击分发内直接调用。
#[cfg(all(
    feature = "sys-filedialog",
    any(windows, target_os = "macos", target_os = "linux")
))]
mod rfd_backend {
    use super::{BoxFuture, FilePickerOps};

    /// 把裸 HWND 包成 `HasWindowHandle`，供 rfd 设父窗口。
    ///
    /// rfd 不设 parent 时：Win32 `IFileDialog::Show(NULL)` 没有 owner，对话框会被系统放到
    /// **主屏左上角 (0,0)**、且不置顶——多屏环境下用户盯着扩展屏，就表现为「点了按钮却不弹文件框」
    /// （实测：主屏 200%、应用窗口在扩展屏最大化时，对话框开在主屏 (0,0) 1794×807）。
    /// 设了 owner 后由系统居中到父窗口所在屏，并随父窗口置顶。
    #[cfg(target_os = "windows")]
    struct RawHwnd(isize);

    #[cfg(target_os = "windows")]
    impl raw_window_handle::HasWindowHandle for RawHwnd {
        fn window_handle(
            &self,
        ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
            use raw_window_handle::{HandleError, RawWindowHandle, Win32WindowHandle, WindowHandle};
            let hwnd = std::num::NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
            let handle = Win32WindowHandle::new(hwnd);
            // SAFETY: Win32WindowHandle 仅借用本结构体持有的 HWND 数值，窗口由框架持有且不会在
            // 对话框存活期间销毁（调用点就在视图回调内、窗口必然存活）。
            Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
        }
    }

    #[cfg(target_os = "windows")]
    impl raw_window_handle::HasDisplayHandle for RawHwnd {
        fn display_handle(
            &self,
        ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
            use raw_window_handle::{DisplayHandle, RawDisplayHandle, WindowsDisplayHandle};
            // SAFETY: Windows 显示句柄无状态，rfd 在 Windows 上也只用窗口句柄做 owner。
            Ok(unsafe {
                DisplayHandle::borrow_raw(RawDisplayHandle::Windows(WindowsDisplayHandle::new()))
            })
        }
    }

    /// 当前应用窗口的 HWND（**仅当**前台窗口属于本进程时返回，避免把对话框挂到别的程序上）。
    #[cfg(target_os = "windows")]
    fn owner_hwnd() -> Option<RawHwnd> {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn GetForegroundWindow() -> isize;
            fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcessId() -> u32;
        }
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd == 0 {
            return None;
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        if pid == unsafe { GetCurrentProcessId() } {
            Some(RawHwnd(hwnd))
        } else {
            None
        }
    }

    /// 组装对话框：标题 + 过滤器（扩展名不带点，与 trait 同约定）+ 父窗口（Windows）。
    fn dialog(title: &str, filters: &[(&str, &[&str])]) -> rfd::AsyncFileDialog {
        let mut d = rfd::AsyncFileDialog::new();
        if !title.is_empty() {
            d = d.set_title(title);
        }
        for (name, exts) in filters {
            if !exts.is_empty() {
                d = d.add_filter(*name, exts);
            }
        }
        #[cfg(target_os = "windows")]
        if let Some(owner) = owner_hwnd() {
            d = d.set_parent(&owner);
        }
        d
    }

    pub struct RfdPicker;

    impl FilePickerOps for RfdPicker {
        fn pick_open(&self, title: &str, filters: &[(&str, &[&str])], multiple: bool) -> BoxFuture<Vec<String>> {
            let d = dialog(title, filters);
            Box::pin(async move {
                // 原生模态对话框的时长完全由用户决定：登记外部等待租约，避免被
                // callback.stall / callback.deadlock 当成卡死并取消在途回调。
                let _wait = crate::app::callback_pump::begin_external_wait();
                if multiple {
                    d.pick_files()
                        .await
                        .map(|hs| hs.iter().map(|h| h.path().display().to_string()).collect())
                        .unwrap_or_default()
                } else {
                    d.pick_file()
                        .await
                        .map(|h| vec![h.path().display().to_string()])
                        .unwrap_or_default()
                }
            })
        }

        fn pick_directory(&self, title: &str) -> BoxFuture<Option<String>> {
            let d = dialog(title, &[]);
            Box::pin(async move {
                let _wait = crate::app::callback_pump::begin_external_wait();
                d.pick_folder().await.map(|h| h.path().display().to_string())
            })
        }

        fn pick_save(&self, title: &str, default_name: &str, filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>> {
            let mut d = dialog(title, filters);
            if !default_name.is_empty() {
                d = d.set_file_name(default_name);
            }
            // rfd 的 save_file 返回的 FileHandle.path() 即真实路径，后续可直接 fs::write，
            // 无需像 Web 那样把可写句柄另存表里。
            Box::pin(async move {
                let _wait = crate::app::callback_pump::begin_external_wait();
                d.save_file().await.map(|h| h.path().display().to_string())
            })
        }

        fn write_file(&self, target: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), String>> {
            let target = target.to_string();
            Box::pin(async move {
                std::fs::write(&target, &bytes).map_err(|e| super::describe_io_error("写入", &target, &e))
            })
        }

        /// 桌面读真实文件系统；读不到再回落动态资源表（调用方也可能把别处拿到的 `picked://...` 递进来）。
        fn read_file(&self, path: &str) -> BoxFuture<Result<Vec<u8>, String>> {
            let path = path.to_string();
            Box::pin(async move {
                match std::fs::read(&path) {
                    Ok(bytes) => Ok(bytes),
                    Err(e) => match super::read_dynamic_asset(&path) {
                        Ok(bytes) => Ok(bytes),
                        Err(_) => Err(super::describe_io_error("读取", &path, &e)),
                    },
                }
            })
        }
    }
}

/// 读取剪贴板文本。优先槽实现；桌面未注入时回退内建 arboard；均无则 `None`。
pub fn clipboard_get() -> Option<String> {
    if let Some(ops) = clipboard_ops() {
        return ops.get_text();
    }
    #[cfg(all(
        feature = "sys-clipboard",
        any(windows, target_os = "macos", target_os = "linux")
    ))]
    {
        arboard_backend::get_text()
    }
    #[cfg(not(all(
        feature = "sys-clipboard",
        any(windows, target_os = "macos", target_os = "linux")
    )))]
    {
        None
    }
}

/// 写入剪贴板文本。优先槽实现；桌面未注入时回退内建 arboard；均无则无操作。
pub fn clipboard_put(text: &str) {
    if let Some(ops) = clipboard_ops() {
        ops.put_text(text);
        return;
    }
    #[cfg(all(
        feature = "sys-clipboard",
        any(windows, target_os = "macos", target_os = "linux")
    ))]
    {
        arboard_backend::put_text(text);
    }
    #[cfg(not(all(
        feature = "sys-clipboard",
        any(windows, target_os = "macos", target_os = "linux")
    )))]
    {
        let _ = text;
    }
}

/// 当前是否需要「异步粘贴回投」路径：Web 端剪贴板读取只能是 Promise，
/// 组件（textarea）据此在粘贴快捷键处转异步。
pub fn clipboard_needs_async_paste() -> bool {
    // wasm32 且已注入 Web 剪贴板实现时为真；其余平台同步 get 可用，恒假。
    #[cfg(target_arch = "wasm32")]
    {
        clipboard_ops().is_some()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// 发起异步粘贴读取：spawn 槽实现的 `paste_async`，结果经
/// [`UiMessage::PasteResult`] 回投主循环（由 registry 送达 `paste_pending` 组件）。
pub fn request_paste() {
    let Some(ops) = clipboard_ops() else { return };
    let sender = match &Application::get_instance().ui_sender {
        Some(s) => s.clone(),
        None => return,
    };
    tokio::spawn(async move {
        let text = ops.paste_async().await;
        let _ = sender.send(UiMessage::PasteResult(text));
    });
}

// ---------------------------------------------------------------------------
// 文件选择统一入口
// ---------------------------------------------------------------------------

/// 文件选择/粘贴回投请求的 token 计数器（组件记录、回投匹配用）。
static PICK_TOKEN: AtomicU64 = AtomicU64::new(1);

/// 取下一个请求 token。
pub fn next_pick_token() -> u64 {
    PICK_TOKEN.fetch_add(1, Ordering::Relaxed)
}

/// 是否存在可用的文件选择后端（槽已注入或桌面内建 rfd 可用）。
pub fn has_file_picker() -> bool {
    picker_ops().is_some()
}

/// 单选「打开文件」：返回首个选中项的路径，取消/不支持返回 `None`。
pub async fn pick_open(title: &str, filters: &[(&str, &[&str])]) -> Option<String> {
    let mut paths = pick_open_multi(title, filters, false).await;
    if paths.is_empty() {
        None
    } else {
        Some(paths.remove(0))
    }
}

/// 打开文件（`multiple` 可控）。返回选中的路径表（取消为空）。
pub async fn pick_open_multi(title: &str, filters: &[(&str, &[&str])], multiple: bool) -> Vec<String> {
    let Some(ops) = picker_ops() else { return Vec::new() };
    ops.pick_open(title, filters, multiple).await
}

/// 选择目录。返回取消/不支持时为 `None`。
pub async fn pick_directory(title: &str) -> Option<String> {
    let ops = picker_ops()?;
    ops.pick_directory(title).await
}

/// 选择保存目标（`default_name` 为建议文件名）。返回的路径需交给 [`write_file`] 落字节。
pub async fn pick_save(title: &str, default_name: &str, filters: &[(&str, &[&str])]) -> Option<String> {
    let ops = picker_ops()?;
    ops.pick_save(title, default_name, filters).await
}

/// 把字节写到 [`pick_save`] 返回的目标。
///
/// ****：`Result<(), String>` 而非 `bool` —— 失败串自带可处置的原因
/// （权限 / 不存在 / 满盘 / 非 UTF-8），业务侧无需再自己拼一句通用文案。无后端时同样是 `Err`。
pub async fn write_file(target: &str, bytes: Vec<u8>) -> Result<(), String> {
    let Some(ops) = picker_ops() else {
        return Err(format!("当前平台没有可用的文件写入后端：{target}"));
    };
    ops.write_file(target, bytes).await
}

/// 读取 `path` 的字节（与 [`write_file`] 对称）。
///
/// `path` 可以是 [`pick_open`] 回投的虚拟路径（`picked://...`，四端均可读），也可以是桌面
/// 的真实绝对路径。Web/Android/iOS 上读任意真实路径**不可能**（浏览器沙箱），故返回 `Err`
/// 并给出一句能说清「为什么不行」的文案 —— 业务据此提示，不必再按 `#[cfg]` 分叉。
pub async fn read_file(path: &str) -> Result<Vec<u8>, String> {
    if let Some(ops) = picker_ops() {
        return ops.read_file(path).await;
    }
    // 未注入选择器后端的平台（如 iOS 未接、纯 headless 测试）仍能读动态表里的字节。
    read_dynamic_asset(path)
}

/// 读取 `path` 并按 UTF-8 解码为文本（CSV / JSON 这类文本导入的常用入口）。
///
/// 解码失败给的是**带处置建议**的错误串（见 `describe_io_error`），而不是 `InvalidData` 那种
/// 没头没尾的「无效参数」：Excel 在中文 Windows 上「另存为 CSV」默认存 GBK，是本接口最高频的失败。
pub async fn read_text(path: &str) -> Result<String, String> {
    let bytes = read_file(path).await?;
    String::from_utf8(bytes).map_err(|_| {
        format!(
            "读取文件失败：内容不是合法的 UTF-8 文本（{path}）：Excel 在中文 Windows 上「另存为 CSV」默认存 GBK，请在另存时选「CSV UTF-8」"
        )
    })
}

/// 发起异步文件选择：spawn picker future，结果经 [`UiMessage::FilePicked`]
/// 按 `token` 回投主循环（由 registry 送达 `pick_token` 匹配的组件）。
///
/// 同步发起、异步回投：组件的 `handle_mouse_click` 是同步上下文，拿不到 await 机会。
/// 四端同走本通路（桌面经内建 rfd 槽），不再有「同步模态 rfd」与「异步回投」的分叉。
pub fn request_file_pick(token: u64, title: &str, filters: &[(&str, &[&str])], multiple: bool) -> bool {
    let Some(ops) = picker_ops() else { return false };
    let Some(sender) = Application::get_instance().ui_sender.clone() else { return false };
    let title = title.to_string();
    // 调用点的 filters 多为字面量借用，未必能 'static 跨 spawn；先在本栈拷成 owned
    // 并重组为 &[(&str, &[&str])] 形状，供下面同步发起时传入。
    let names: Vec<String> = filters.iter().map(|(n, _)| n.to_string()).collect();
    let exts: Vec<Vec<String>> = filters
        .iter()
        .map(|(_, e)| e.iter().map(|s| s.to_string()).collect())
        .collect();
    // 需 &[&str] 形状：先把 Vec<String> 降为 Vec<&str> 再取切片。
    let ext_refs: Vec<Vec<&str>> = exts
        .iter()
        .map(|e| e.iter().map(|s| s.as_str()).collect())
        .collect();
    let refs: Vec<(&str, &[&str])> = names
        .iter()
        .zip(ext_refs.iter())
        .map(|(n, e)| (n.as_str(), e.as_slice()))
        .collect();
    // **同步发起**：在调用它的当前栈（手势派发链）立即触发面板。Web 端 begin_pick_open 覆写后，
    // `showOpenFilePicker()`/`input.click()` 在此刻（激活态有效时）就发起；返回的 future 已 owned
    // 全部入参、只等结果，故下面的 spawn 仅 await 它并回投，不再引入脱离手势的触发跳。
    let fut = ops.begin_pick_open(&title, &refs, multiple);
    drop(refs);
    drop(ext_refs);
    drop(exts);
    drop(names);
    tokio::spawn(async move {
        let paths = fut.await;
        let _ = sender.send(UiMessage::FilePicked { token, paths });
    });
    true
}

/// 常驻门禁：文件读写的**错误串质量**。
///
/// 本条缺口的实质不是「能不能读写」，而是「失败时业务拿得到什么」——旧 `write_file -> bool` 把所有
/// 原因塌成一个布尔值，门禁只能断言布尔。故下面三条断言都盯着**文案内容**（类别词必须出现），
/// 一旦后续重构把 `describe_io_error` 改回 `is_ok()` 式丢弃原因，本模子立即报错。
///
/// 只在桌面（`sys-filedialog` 内建 rfd 后端）跑：Web/Android 上 `write_file` 需要真实浏览器/系统
/// 会话，无法在无头单测里成立（那两端的读路径走 `read_dynamic_asset`，由 `pick_*` 真机取证覆盖）。
#[cfg(all(test, feature = "sys-filedialog", not(target_arch = "wasm32")))]
mod file_io_tests {
    use super::{read_file, read_text, write_file};
    use std::sync::atomic::{AtomicU64, Ordering};

    /// 进程内唯一临时路径（并行测试不互撞）。
    fn temp_path(tag: &str) -> std::path::PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let n = SEQ.fetch_add(1, Ordering::Relaxed);
        let mut p = std::env::temp_dir();
        p.push(format!("huiyu_gui_file_io_{}_{tag}_{n}.tmp", std::process::id()));
        p
    }

    /// 写→读闭环：字节与文本两个入口都得原样取回。
    #[tokio::test]
    async fn write_then_read_roundtrip() {
        let path = temp_path("roundtrip");
        let text = "你好，huiyu-gui\r\nname,value\r\nacg,1\r\n";
        write_file(path.to_str().unwrap(), text.as_bytes().to_vec())
            .await
            .expect("write_file 应成功；失败串必须带可处置的原因");

        let bytes = read_file(path.to_str().unwrap()).await.expect("read_file 应读回刚写的字节");
        assert_eq!(bytes, text.as_bytes());
        assert_eq!(read_text(path.to_str().unwrap()).await.unwrap(), text);

        let _ = std::fs::remove_file(&path);
    }

    /// 路径不存在时，错误串要说出**类别**（而不是一个布尔或一句「失败」）。
    #[tokio::test]
    async fn missing_file_error_names_the_category() {
        let path = temp_path("missing");
        let _ = std::fs::remove_file(&path);
        let err = read_file(path.to_str().unwrap()).await.expect_err("不存在的路径必须 Err");
        assert!(
            err.contains("不存在") || err.contains("不支持"),
            "错误串应给出可处置的类别（路径不存在 / 本平台读不了），实得：{err}"
        );
        assert!(err.contains(path.to_str().unwrap()), "错误串应带上出问题的路径，实得：{err}");
    }

    /// 非 UTF-8 内容（Excel 中文 Windows「另存为 CSV」默认 GBK）必须报出编码原因与处置建议。
    #[tokio::test]
    async fn read_text_explains_non_utf8() {
        let path = temp_path("gbk");
        // 「心电」的 GBK 编码：对 UTF-8 而言是非法序列
        std::fs::write(&path, [0xD0, 0xC4, 0xB5, 0xE7]).expect("测试夹具写盘失败");
        let err = read_text(path.to_str().unwrap()).await.expect_err("非 UTF-8 必须 Err");
        assert!(err.contains("UTF-8"), "应点明编码问题，实得：{err}");
        assert!(err.contains("GBK"), "应给出 GBK/另存为 CSV UTF-8 的处置建议，实得：{err}");
        let _ = std::fs::remove_file(&path);
    }
}

/// M36 门面单测：三态档位 + 未注入 no-op（不 panic）+ 注入后转发正确。
/// 全局槽在单测进程内共享，故本测试串行跑完并在末尾清空，避免污染其它测试。
#[cfg(test)]
mod m36_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct MockTray {
        clicks: AtomicUsize,
        menu: Vec<TrayMenu>,
    }
    impl TrayOps for MockTray {
        fn tier(&self) -> CapabilityTier { CapabilityTier::Degraded }
        fn set_icon(&self, _: &str, _: &str) {}
        fn set_menu(&self, _items: Vec<TrayMenu>) {}
        fn menu(&self) -> Vec<TrayMenu> { self.menu.clone() }
        fn tooltip(&self) -> String { "mock".to_string() }
        fn icon(&self) -> String { "mock.png".to_string() }
        fn set_click_handler(&self, _: Option<Arc<dyn Fn(&str) + Send + Sync>>) {}
        fn click(&self, _: &str) -> bool { self.clicks.fetch_add(1, Ordering::SeqCst); true }
    }

    struct MockNotification {
        calls: AtomicUsize,
    }
    impl NotificationOps for MockNotification {
        fn tier(&self) -> CapabilityTier { CapabilityTier::Native }
        fn show(&self, _: &str, _: &str, _: MessageType, _: u64) -> bool {
            self.calls.fetch_add(1, Ordering::SeqCst);
            true
        }
    }

    /// 全局槽在测试进程内共享，故意合为**一个**测试串行执行，避免并行互相污染。
    #[test]
    fn facade_tier_noop_and_forwarding() {
        // —— 第一程：未注入 → Unavailable + no-op ——
        clear_m36_ops();
        reset_m36_warns();
        assert_eq!(tray_tier(), CapabilityTier::Unavailable);
        assert_eq!(notification_tier(), CapabilityTier::Unavailable);

        tray_set_icon("x.png", "tip");
        tray_set_menu(vec![TrayMenu::new("a", "A")]);
        assert!(tray_menu().is_empty());
        assert!(tray_tooltip().is_empty());
        assert!(tray_icon().is_empty());
        assert!(!tray_click("a"));
        assert!(!notification_show("t", "m", MessageType::Info, 1000));

        // 一次性 warn：去重表按**操作名**去重（上面 7 种操作各登记一次），
        // 同一操作重复调用不新增登记 → 不刷屏。
        let before = M36_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0);
        assert_eq!(before, 7, "7 种未实现操作应各登记一次，实得 {before}");
        tray_click("a");
        let after = M36_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0);
        assert_eq!(after, before, "tray.click 重复调用不得新增告警登记");

        // —— 第二程：注入 mock → 档位与转发正确 ——
        clear_m36_ops();
        let tray = Arc::new(MockTray { clicks: AtomicUsize::new(0), menu: vec![TrayMenu::new("ok", "OK")] });
        let notif = Arc::new(MockNotification { calls: AtomicUsize::new(0) });
        set_tray_ops(tray.clone());
        set_notification_ops(notif.clone());

        assert_eq!(tray_tier(), CapabilityTier::Degraded);
        assert_eq!(notification_tier(), CapabilityTier::Native);
        assert_eq!(tray_menu().len(), 1);
        assert_eq!(tray_tooltip(), "mock");
        assert!(tray_click("ok"));
        assert_eq!(tray.clicks.load(Ordering::SeqCst), 1);
        assert!(notification_show("标题", "内容", MessageType::Warning, 500));
        assert_eq!(notif.calls.load(Ordering::SeqCst), 1);

        clear_m36_ops();
    }
}

#[cfg(test)]
mod web_kv_tests {
    use super::*;
    use std::collections::HashMap;

    struct MockWebKv {
        local: Mutex<HashMap<String, String>>,
        session: Mutex<HashMap<String, String>>,
    }

    impl MockWebKv {
        fn new() -> Self {
            Self { local: Mutex::new(HashMap::new()), session: Mutex::new(HashMap::new()) }
        }
        fn map(&self, scope: WebKvScope) -> &Mutex<HashMap<String, String>> {
            match scope {
                WebKvScope::LocalStorage => &self.local,
                WebKvScope::SessionStore => &self.session,
            }
        }
    }

    impl WebKvOps for MockWebKv {
        fn get(&self, scope: WebKvScope, key: &str) -> Option<String> {
            self.map(scope).lock().unwrap().get(key).cloned()
        }
        fn set(&self, scope: WebKvScope, key: &str, value: &str) -> Result<(), String> {
            self.map(scope).lock().unwrap().insert(key.to_string(), value.to_string());
            Ok(())
        }
        fn remove(&self, scope: WebKvScope, key: &str) {
            self.map(scope).lock().unwrap().remove(key);
        }
        fn clear(&self, scope: WebKvScope) {
            self.map(scope).lock().unwrap().clear();
        }
        fn keys(&self, scope: WebKvScope) -> Vec<String> {
            let mut keys: Vec<String> = self.map(scope).lock().unwrap().keys().cloned().collect();
            keys.sort();
            keys
        }
    }

    /// 全局槽共享，故意合为**一个**测试串行执行，避免并行互相污染。
    #[test]
    fn web_kv_facade_only_web_slot() {
        // —— 第一程：未注入（桌面/移动端）→ Unavailable + no-op + Err ——
        clear_web_kv_ops();
        assert_eq!(web_kv_tier(), CapabilityTier::Unavailable);
        assert!(!web_kv_available());
        assert_eq!(local_storage_get("skin"), None);
        assert!(local_storage_set("skin", "blue").is_err());
        assert_eq!(session_store_get("skin"), None);
        assert!(session_store_set("skin", "blue").is_err());
        local_storage_remove("skin");
        local_storage_clear();
        session_store_remove("skin");
        session_store_clear();
        assert!(local_storage_keys().is_empty());
        assert!(session_store_keys().is_empty());

        let warned = WEB_KV_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0);
        assert_eq!(warned, 5, "5 种未实现操作应各登记一次，实得 {warned}");
        local_storage_get("skin");
        assert_eq!(
            WEB_KV_WARNED.get().map(|s| s.lock().unwrap().len()).unwrap_or(0),
            warned,
            "重复调用不得新增告警登记"
        );

        // —— 第二程：注入 Web 实现 → 两域隔离且 CRUD 正确 ——
        let mock = Arc::new(MockWebKv::new());
        set_web_kv_ops(mock);
        assert_eq!(web_kv_tier(), CapabilityTier::Native);
        assert!(web_kv_available());

        local_storage_set("skin", "green").unwrap();
        session_store_set("skin", "purple").unwrap();
        assert_eq!(local_storage_get("skin").as_deref(), Some("green"));
        assert_eq!(session_store_get("skin").as_deref(), Some("purple"));
        assert_eq!(local_storage_keys(), vec!["skin".to_string()]);
        assert_eq!(session_store_keys(), vec!["skin".to_string()]);

        local_storage_remove("skin");
        assert_eq!(local_storage_get("skin"), None);
        assert_eq!(session_store_get("skin").as_deref(), Some("purple"));

        session_store_clear();
        assert!(session_store_keys().is_empty());
        assert_eq!(web_kv_get(WebKvScope::LocalStorage, "skin"), None);

        clear_web_kv_ops();
        assert_eq!(web_kv_tier(), CapabilityTier::Unavailable);
    }
}
