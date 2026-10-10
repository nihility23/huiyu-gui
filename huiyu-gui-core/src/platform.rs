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
use crate::event::UiMessage;
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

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

/// 文件选择抽象（打开模式）。保存/目录模式仅桌面原生对话框支持，
/// Web/Android 不实现（`open_native` 在这两端对非 Open 模式返回 `None`）。
pub trait FilePickerOps: Send + Sync {
    /// 弹出选择面板，返回选中的**路径**：桌面为真实绝对路径；Web/Android 为
    /// 已把文件字节注册进动态资源表后的虚拟路径（`picked://...`），用户取消返回 `None`。
    fn pick_open(&self, title: &str, filters: &[(&str, &[&str])]) -> BoxFuture<Option<String>>;
}

/// 双槽容器（各自独立 Mutex 与否等价，统一一个锁简化访问）。
struct Slots {
    clipboard: Option<Arc<dyn ClipboardOps>>,
    picker: Option<Arc<dyn FilePickerOps>>,
}

static SLOTS: OnceLock<Mutex<Slots>> = OnceLock::new();

fn slots() -> &'static Mutex<Slots> {
    SLOTS.get_or_init(|| Mutex::new(Slots { clipboard: None, picker: None }))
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

fn clipboard_ops() -> Option<Arc<dyn ClipboardOps>> {
    slots().lock().expect("platform slots lock poisoned").clipboard.clone()
}

fn picker_ops() -> Option<Arc<dyn FilePickerOps>> {
    slots().lock().expect("platform slots lock poisoned").picker.clone()
}

// ---------------------------------------------------------------------------
// 剪贴板统一入口
// ---------------------------------------------------------------------------

/// 桌面内建 arboard 后端（仅非 wasm/android 且启用 `sys-clipboard` 时编译）。
#[cfg(all(
    feature = "sys-clipboard",
    not(target_arch = "wasm32"),
    not(target_os = "android")
))]
mod arboard_backend {
    thread_local! {
        /// 剪贴板句柄（arboard::Clipboard 非 Send，按线程惰性持有）
        static CLIPBOARD: std::cell::RefCell<Option<arboard::Clipboard>> =
            std::cell::RefCell::new(None);
    }

    fn with_clipboard<R>(f: impl FnOnce(&mut arboard::Clipboard) -> R) -> Option<R> {
        CLIPBOARD.with(|c| {
            let mut borrow = c.borrow_mut();
            if borrow.is_none() {
                *borrow = arboard::Clipboard::new().ok();
            }
            borrow.as_mut().map(|cb| f(cb))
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

/// 读取剪贴板文本。优先槽实现；桌面未注入时回退内建 arboard；均无则 `None`。
pub fn clipboard_get() -> Option<String> {
    if let Some(ops) = clipboard_ops() {
        return ops.get_text();
    }
    #[cfg(all(
        feature = "sys-clipboard",
        not(target_arch = "wasm32"),
        not(target_os = "android")
    ))]
    {
        arboard_backend::get_text()
    }
    #[cfg(not(all(
        feature = "sys-clipboard",
        not(target_arch = "wasm32"),
        not(target_os = "android")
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
        not(target_arch = "wasm32"),
        not(target_os = "android")
    ))]
    {
        arboard_backend::put_text(text);
    }
    #[cfg(not(all(
        feature = "sys-clipboard",
        not(target_arch = "wasm32"),
        not(target_os = "android")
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

/// 是否存在可用的文件选择后端（槽已注入）。
pub fn has_file_picker() -> bool {
    picker_ops().is_some()
}

/// 直接 await 的选择路径（视图回调等 async 上下文使用；桌面 rfd 分支在
/// `file_dialog::open_native` 内保持 cfg 直调，不经此函数）。
pub async fn pick_open(title: &str, filters: &[(&str, &[&str])]) -> Option<String> {
    let ops = picker_ops()?;
    ops.pick_open(title, filters).await
}

/// 发起异步文件选择：spawn picker future，结果经 [`UiMessage::FilePicked`]
/// 按 `token` 回投主循环（由 registry 送达 `pick_token` 匹配的组件）。
pub fn request_file_pick(token: u64, title: &str, filters: &[(&str, &[&str])]) -> bool {
    let Some(ops) = picker_ops() else { return false };
    let Some(sender) = Application::get_instance().ui_sender.clone() else { return false };
    let title = title.to_string();
    // 调用点的 filters 多为字面量借用，未必能 'static 跨 spawn；拷成 owned
    // 移入任务，在任务内再重组为 &[(&str, &[&str])] 传给槽。
    let names: Vec<String> = filters.iter().map(|(n, _)| n.to_string()).collect();
    let exts: Vec<Vec<String>> = filters
        .iter()
        .map(|(_, e)| e.iter().map(|s| s.to_string()).collect())
        .collect();
    tokio::spawn(async move {
        // 需 &[&str] 形状：任务内先把 Vec<String> 降为 Vec<&str> 再取切片
        let ext_refs: Vec<Vec<&str>> = exts
            .iter()
            .map(|e| e.iter().map(|s| s.as_str()).collect())
            .collect();
        let refs: Vec<(&str, &[&str])> = names
            .iter()
            .zip(ext_refs.iter())
            .map(|(n, e)| (n.as_str(), e.as_slice()))
            .collect();
        let path = ops.pick_open(&title, &refs).await;
        let _ = sender.send(UiMessage::FilePicked { token, path });
    });
    true
}
