//! 桌面 Html 组件后端：基于 [wry](https://docs.rs/wry) 的系统 WebView 叠加层。
//!
//! 仅在 feature `sys-webview` 下编译。core 只定义 [`WebviewOps`] 抽象槽，本模块提供桌面注入体，
//! 结构与 [`huiyu_gui_platform_ios::webview`] 逐行同构（共用同一 wry 版本与 core 事件协议）：
//!
//! - [`DesktopWebview`]：注入 core 能力槽的 `WebviewOps` 实现。**本身不含 WebView**，只把每次调用
//!   打包成 owned [`HtmlCommand`] 经 `event_loop_proxy` 投递回**主线程**（`DesktopApp::user_event`）执行。
//!   原因：`wry::WebView` 是 `!Send`；Windows 的 WebView2 更硬性要求 controller 创建须与父窗口
//!   同一 UI 线程，跨线程 `build_as_child` 会得到空白子窗。`DesktopWebview` 仅持 `EventLoopProxy`
//!   （`Send + Sync`），满足槽的 trait 约束。
//! - [`apply_html_command`]：主线程回调里据命令对真实 `WebView`(WebView2) 增删改查，`WebView` 存于
//!   `DesktopApp::webviews`（以 `(window_id, handle)` 为键），随窗口关闭而 drop 销毁，防泄漏。
//!   parent 直接使用 winit `Window`——winit 0.30 的 `Window` 自身 `impl HasWindowHandle`，同线程
//!   同父，WebView2 合法。
//!
//! ## 关于「重入泵」的历史顾虑
//!
//! 上一版本曾在 `WebViewBuilder::build_as_child` 内部 `wait_with_pump`（嵌套泵 Win32 消息）与
//! 不可重入 winit 循环之间"互锁"的推测下，把 WebView 搬到独立 worker 线程。**该推测错误**：
//! 真机「整窗卡死」的实际根因是 `.ui` 词法器对空注释行 panic 打死了 UI 线程，与 wry 无关；
//! worker 线程方案反而因跨线程 parent 让 WebView2 得到空白子窗。故本版本回退为主线程模型，
//! 与 iOS 后端保持一致。若后续真机在主线程 build 中观察到重入挂死，再迁 tao（可重入事件循环）。
//!
//! 叠加模型：webview 恒在最上层，不参与软件画布的裁剪/滚动/z-order，只按 Html 组件矩形整块叠加。
//! 逻辑像素坐标经窗口 `scale_factor` 换算成物理像素喂给 `WebView::set_bounds`。

#[cfg(not(windows))]
use std::cell::RefCell;
#[cfg(not(windows))]
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use winit::event_loop::EventLoopProxy;
use winit::window::Window as WinitWindow;

use huiyu_gui_core::app::app::{Application, HtmlCommand, UserEvent};
#[cfg(not(windows))]
use huiyu_gui_core::app::app::{HtmlEventKind, HtmlEventMsg};
use huiyu_gui_core::platform::{HtmlContent, WebviewOps};

/// Windows 侧由独立 STA 线程建立 WebView2 并重挂到 winit 窗口，彻底隔离 wry 嵌套消息泵。
#[cfg(windows)]
#[path = "webview_win.rs"]
pub mod win_worker;
#[cfg(windows)]
pub use win_worker::{close_window_webviews, handle_command};

#[cfg(not(windows))]
struct WebViewState {
    webviews: HashMap<(u64, String), (wry::WebView, HtmlContent)>,
}

#[cfg(not(windows))]
thread_local! {
    static STATE: RefCell<WebViewState> = RefCell::new(WebViewState {
        webviews: HashMap::new(),
    });
}

#[cfg(not(windows))]
pub fn is_creating() -> bool { false }

#[cfg(not(windows))]
pub fn close_window_webviews(window_id: u64) {
    STATE.with(|s| s.borrow_mut().webviews.retain(|(wid, _), _| *wid != window_id));
}

#[cfg(not(windows))]
pub fn apply_html_command(app: &Application, cmd: HtmlCommand) {
    STATE.with(|slot| {
        let mut st = slot.borrow_mut();
        let webviews = &mut st.webviews;
        apply_html_command_inner(app, webviews, cmd);
    });
}

/// 注入 core 能力槽的桌面 `WebviewOps` 实现：发射后不管地把指令投递回主线程。
pub struct DesktopWebview {
    proxy: Arc<EventLoopProxy<UserEvent>>,
}

impl DesktopWebview {
    pub fn new(proxy: Arc<EventLoopProxy<UserEvent>>) -> Self {
        Self { proxy }
    }

    fn send(&self, cmd: HtmlCommand) {
        // 消息泵已运行时投递成功；极端早期（泵尚未就绪）失败则静默丢弃——随后建树/resize 的
        // `sync_html_for_view` 会重新幂等 upsert 补上，不丢最终状态。
        let _ = self.proxy.send_event(UserEvent::HtmlOp(cmd));
    }
}

impl WebviewOps for DesktopWebview {
    fn upsert(&self, handle: &str, window_id: u64, content: &HtmlContent, x: f32, y: f32, w: f32, h: f32, new_window: &str, hosts: &str) {
        self.send(HtmlCommand::Upsert {
            handle: handle.to_string(),
            window_id,
            content: content.clone(),
            x,
            y,
            w,
            h,
            new_window: new_window.to_string(),
            hosts: hosts.to_string(),
        });
    }

    fn set_bounds(&self, handle: &str, window_id: u64, x: f32, y: f32, w: f32, h: f32) {
        self.send(HtmlCommand::SetBounds {
            handle: handle.to_string(),
            window_id,
            x,
            y,
            w,
            h,
        });
    }

    fn set_visible(&self, handle: &str, window_id: u64, visible: bool) {
        self.send(HtmlCommand::SetVisible {
            handle: handle.to_string(),
            window_id,
            visible,
        });
    }

    fn evaluate(&self, handle: &str, window_id: u64, js: &str) {
        self.send(HtmlCommand::Evaluate {
            handle: handle.to_string(),
            window_id,
            js: js.to_string(),
        });
    }

    fn evaluate_result(&self, handle: &str, window_id: u64, js: &str) {
        self.send(HtmlCommand::EvaluateResult {
            handle: handle.to_string(),
            window_id,
            js: js.to_string(),
        });
    }

    fn go_back(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::GoBack { handle: handle.to_string(), window_id });
    }

    fn go_forward(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::GoForward { handle: handle.to_string(), window_id });
    }

    fn reload(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::Reload { handle: handle.to_string(), window_id });
    }

    fn query_history(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::QueryHistory { handle: handle.to_string(), window_id });
    }

    fn close(&self, handle: &str, window_id: u64) {
        self.send(HtmlCommand::Close {
            handle: handle.to_string(),
            window_id,
        });
    }
}

/// 逻辑像素矩形 → wry 物理像素 [`wry::Rect`]（按窗口 `scale_factor` 换算，负/零尺寸钳到 0）。
fn to_rect(x: f32, y: f32, w: f32, h: f32, scale: f32) -> wry::Rect {
    let px = (x * scale).round() as i32;
    let py = (y * scale).round() as i32;
    let pw = (w * scale).round().max(0.0) as u32;
    let ph = (h * scale).round().max(0.0) as u32;
    wry::Rect {
        position: wry::dpi::PhysicalPosition::new(px, py).into(),
        size: wry::dpi::PhysicalSize::new(pw, ph).into(),
    }
}

/// 把 Html 内容地址规整成 wry/WebView2 可直接加载的 URL：
/// - 已带协议（`scheme://`、`data:`、`about:`、`blob:`）→ 原样返回；
/// - 否则视为**本地 html 文件路径**（相对或绝对）：解析为绝对磁盘路径并转 `file:///` URL，
///   使页面内相对资源（css/js/图片）以该文件所在目录为基址正常解析。
///
/// 相对路径查找复用 core 的 `FsAssetProvider` 同款策略：从可执行文件目录逐级上溯，命中第一个
/// 存在的候选即止（兼容双击产物 / IDE 运行等不同工作目录）。
fn to_wry_url(raw: &str) -> String {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if trimmed.contains("://")
        || lower.starts_with("data:")
        || lower.starts_with("about:")
        || lower.starts_with("blob:")
    {
        return trimmed.to_string();
    }
    // 本地文件路径 → 绝对磁盘路径（相对则从 exe 目录上溯查找，兜底拼当前工作目录）。
    let p = std::path::Path::new(trimmed);
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        search_from_exe_dir(p)
            .or_else(|| std::env::current_dir().ok().map(|d| d.join(p)))
            .unwrap_or_else(|| p.to_path_buf())
    };
    path_to_file_url(&abs)
}

/// 相对路径：以「可执行文件所在目录及其各级祖先」为基目录依次拼接查找，返回首个存在的候选。
fn search_from_exe_dir(rel: &std::path::Path) -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.ancestors().map(|base| base.join(rel)).find(|cand| cand.exists())
}

/// 绝对磁盘路径 → `file:///` URL：统一正斜杠、去 Windows verbatim 前缀、按 URL 规则逐段百分号编码。
fn path_to_file_url(path: &std::path::Path) -> String {
    // canonicalize 归一化（去 `..`、解析符号链接）；失败退回原路径。
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut s: String = abs.to_string_lossy().into_owned();
    // 去 Windows 扩展长度(verbatim)前缀：\\?\UNC\server\share → \\server\share；\\?\C:\ → C:\。
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\\") {
        s = format!(r"\\{rest}");
    } else if let Some(rest) = s.strip_prefix(r"\\?\\") {
        s = rest.to_string();
    }
    let s = s.replace('\\', "/");
    // 逐段百分号编码：保留分隔符 `/`（及段内 `:`），其余非未保留字符（空格/中文等）转 %XX。
    let encoded = s
        .split('/')
        .map(percent_encode_segment)
        .collect::<Vec<_>>()
        .join("/");
    if encoded.starts_with("//") {
        // UNC：\\server\share → file://server/share
        format!("file:{encoded}")
    } else if encoded.starts_with('/') {
        // Unix 绝对路径已以 / 开头：file:// + /home/... = file:///home/...
        format!("file://{encoded}")
    } else {
        // Windows 以盘符开头（E:/...）：补三斜杠 → file:///E:/...
        format!("file:///{encoded}")
    }
}

/// 对 URL 路径的单个分段做百分号编码：保留 RFC3986 unreserved（A-Za-z0-9-_.~）与 `:`
/// （盘符 `C:` 安全），其余字节（含多字节 UTF-8）转 %XX。
fn percent_encode_segment(seg: &str) -> String {
    let mut out = String::with_capacity(seg.len());
    for b in seg.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b':' => {
                out.push(*b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// 取指定窗口 id 对应的 winit 窗口句柄快照（Arc clone 后即释放 windows/窗口锁）。
///
/// 主线程回调为同步上下文，用 `blocking_read` 桥接 tokio 异步 `RwLock`（与 handler 的
/// Occluded/Focused 分支同款）；UI 线程从不在此刻反向等待主线程，故不会构成死锁。
fn snapshot_window(app: &Application, window_id: u64) -> Option<Arc<WinitWindow>> {
    let windows = app.windows.blocking_read();
    let win = windows.get(&window_id)?.lock().unwrap().winit_window.clone();
    Some(win)
}

/// 主线程：据 [`HtmlCommand`] 创建/更新/显隐/执行 JS/销毁真实 `WebView`。
///
/// `webviews` 表由 `DesktopApp` 持有（键 `(window_id, handle)`，值 `(WebView, 上次已加载内容)`）。表项存
/// 上次加载的 [`HtmlContent`]，供 Upsert 比对以跳过「内容未变的重复导航」（resize/局部刷新重载问题）。
/// 除显隐/执行 JS/改边界为只读借用外， Upsert（创建/更新 last）与 Close（销毁）需可变访问表本身。
///
/// ⚠ Upsert 的创建分支会调用 `build_as_child`，其内部 `wait_with_pump` 在本线程泵消息时**可能**
/// 重入 `DesktopApp::user_event` 的 HtmlOp 分支（同 key 的重复 Upsert）。历史上未观察到实际挂死
/// （上一版本的卡死被证实为 tokenizer panic 所致），故暂不加重入锁；若真机复现，再引入
/// `HashSet<(u64,String)>` 的 `creating` 集合，配合 `WEBVIEWS.with` 只瞬时借用即可。
#[cfg(not(windows))]
fn apply_html_command_inner(
    app: &Application,
    webviews: &mut HashMap<(u64, String), (wry::WebView, HtmlContent)>,
    cmd: HtmlCommand,
) {
    match cmd {
        HtmlCommand::Upsert {
            handle,
            window_id,
            content,
            x,
            y,
            w,
            h,
            new_window,
            hosts,
        } => {
            let key = (window_id, handle.clone());
            let arc_win = if let Some(win) = snapshot_window(app, window_id) { win } else {
                tracing::debug!("HtmlOp::Upsert: window {} 不存在，跳过 handle {}", window_id, handle);
                return;
            };
            let scale = arc_win.scale_factor() as f32;
            let rect = to_rect(x, y, w, h, scale);
            if let Some((webview, last)) = webviews.get_mut(&key) {
                // 已存在：内容未变则跳过重新导航、仅校正边界——否则每次 resize / DPI 重建 /
                // 局部刷新引发的整树 re-sync 都会 load_url/load_html 使网页重新加载，丢失滚动位置与表单状态。
                if *last != content {
                    match &content {
                        HtmlContent::Url(u) => {
                            let _ = webview.load_url(&to_wry_url(u));
                        }
                        HtmlContent::Html(s) => {
                            let _ = webview.load_html(s);
                        }
                    }
                    *last = content;
                }
                let _ = webview.set_bounds(rect);
            } else {
                // 不存在：作为 winit 窗口的子窗口创建（同线程 parent，WebView2 合法）。
                let mut builder = wry::WebViewBuilder::new().with_bounds(rect);
                builder = match &content {
                    HtmlContent::Url(u) => builder.with_url(to_wry_url(u)),
                    HtmlContent::Html(s) => builder.with_html(s.clone()),
                };
                // 各事件回调：仅当持有 event_loop_proxy 时注册。闭包捕获 proxy+handle+window_id 的自有副本；
                // wry 经其内部 dispatch_handler 在消息循环线程调度，handler 内 send_event 仅入队、不重入。
                if let Some(proxy) = app.event_loop_proxy.as_ref() {
                    // 加载态 @load（#3）
                    let (p, h, wid) = (proxy.clone(), handle.clone(), window_id);
                    builder = builder.with_on_page_load_handler(move |ev, _url| {
                        let state = match ev {
                            wry::PageLoadEvent::Started => "started",
                            wry::PageLoadEvent::Finished => "finished",
                        };
                        let _ = p.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                            window_id: wid,
                            handle: h.clone(),
                            kind: HtmlEventKind::Load(state.to_string()),
                        }));
                    });
                    // 标题变化 @titlechange（#7）
                    let (p, h, wid) = (proxy.clone(), handle.clone(), window_id);
                    builder = builder.with_document_title_changed_handler(move |title| {
                        let _ = p.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                            window_id: wid,
                            handle: h.clone(),
                            kind: HtmlEventKind::TitleChange(title),
                        }));
                    });
                    // ipc 消息 @message（#5，网页 window.ipc.postMessage）
                    let (p, h, wid) = (proxy.clone(), handle.clone(), window_id);
                    builder = builder.with_ipc_handler(move |req| {
                        let payload = req.into_body();
                        let _ = p.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                            window_id: wid,
                            handle: h.clone(),
                            kind: HtmlEventKind::Message(payload),
                        }));
                    });
                    // 导航 @navigate + hosts 白名单拦截（#6）
                    let (p, h, wid) = (proxy.clone(), handle.clone(), window_id);
                    let allow: Vec<String> = hosts
                        .split(',')
                        .map(|s| s.trim().to_lowercase())
                        .filter(|s| !s.is_empty())
                        .collect();
                    builder = builder.with_navigation_handler(move |url| {
                        let _ = p.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                            window_id: wid,
                            handle: h.clone(),
                            kind: HtmlEventKind::Navigate(url.clone()),
                        }));
                        allow.is_empty() || allow.iter().any(|dom| url.to_lowercase().contains(dom.as_str()))
                    });
                    // 新窗口策略 same|deny|external（#2）
                    let (p, h, wid) = (proxy.clone(), handle.clone(), window_id);
                    let policy = new_window.to_ascii_lowercase();
                    builder = builder.with_new_window_req_handler(move |url, _features| {
                        match policy.as_str() {
                            // external：转系统默认浏览器打开，不占用内嵌 webview。
                            "external" => {
                                open_external_browser(&url);
                            }
                            // deny：吞掉请求，不做任何导航。
                            "deny" => {}
                            // same（默认）：在当前 webview 内导航。
                            _ => {
                                let _ = p.send_event(UserEvent::HtmlOp(HtmlCommand::Navigate {
                                    handle: h.clone(),
                                    window_id: wid,
                                    url,
                                }));
                            }
                        }
                        wry::NewWindowResponse::Deny
                    });
                }
                match builder.build_as_child(&*arc_win) {
                    Ok(webview) => {
                        webviews.insert(key.clone(), (webview, content));
                    }
                    Err(e) => {
                        // #9：创建失败除日志外，回投 @load("error") 供业务侧感知（占位底色仍作为默认提示）。
                        tracing::warn!("wry build_as_child 失败（handle={}）：{}", handle, e);
                        if let Some(proxy) = app.event_loop_proxy.as_ref() {
                            let _ = proxy.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                                window_id,
                                handle: handle.clone(),
                                kind: HtmlEventKind::Load("error".to_string()),
                            }));
                        }
                    }
                }
            }
        }
        HtmlCommand::SetBounds {
            handle,
            window_id,
            x,
            y,
            w,
            h,
        } => {
            if webviews.contains_key(&(window_id, handle.clone()))
                && let Some(arc_win) = snapshot_window(app, window_id) {
                    let scale = arc_win.scale_factor() as f32;
                    if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                        let _ = webview.set_bounds(to_rect(x, y, w, h, scale));
                    }
                }
        }
        HtmlCommand::SetVisible {
            handle,
            window_id,
            visible,
        } => {
            if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                let _ = webview.set_visible(visible);
            }
        }
        HtmlCommand::Evaluate {
            handle,
            window_id,
            js,
        } => {
            if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                let _ = webview.evaluate_script(&js);
            }
        }
        HtmlCommand::Close { handle, window_id } => {
            // remove → drop WebView → 原生子窗口随之销毁，防泄漏。
            webviews.remove(&(window_id, handle));
        }
        HtmlCommand::Navigate { handle, window_id, url } => {
            // 页面内 target=_blank 链接被 new_window_req_handler 拦下后转此：在当前 webview 内导航（不动矩形）。
            if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                let _ = webview.load_url(&to_wry_url(&url));
            }
        }
        HtmlCommand::GoBack { handle, window_id } => {
            if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                let _ = webview.go_back();
            }
        }
        HtmlCommand::GoForward { handle, window_id } => {
            if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                let _ = webview.go_forward();
            }
        }
        HtmlCommand::Reload { handle, window_id } => {
            if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                let _ = webview.reload();
            }
        }
        HtmlCommand::EvaluateResult { handle, window_id, js } => {
            // #4：执行 JS 并把结果经 @evalresult 回传。evaluate_script_with_callback 的回调需 Send。
            if let Some((webview, _)) = webviews.get(&(window_id, handle.clone()))
                && let Some(proxy) = app.event_loop_proxy.as_ref() {
                    let p = proxy.clone();
                    let h = handle.clone();
                    let _ = webview.evaluate_script_with_callback(&js, move |result| {
                        let _ = p.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                            window_id,
                            handle: h.clone(),
                            kind: HtmlEventKind::EvalResult(result),
                        }));
                    });
                }
        }
        HtmlCommand::QueryHistory { handle, window_id } => {
            // #6：查询导航历史状态，结果经 @historystate 事件回传。
            if let Some((webview, _)) = webviews.get(&(window_id, handle.clone())) {
                let can_back = webview.can_go_back().unwrap_or(false);
                let can_forward = webview.can_go_forward().unwrap_or(false);
                let payload = format!("can_back={},can_forward={}", can_back, can_forward);
                if let Some(proxy) = app.event_loop_proxy.as_ref() {
                    let _ = proxy.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                        window_id,
                        handle,
                        kind: HtmlEventKind::HistoryState(payload),
                    }));
                }
            }
        }
    }
}

/// 跨平台打开系统默认浏览器（用于 `new-window: external` 策略）。
fn open_external_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
    #[cfg(target_os = "android")]
    {
        // Android 不走此分支（无 sys-webview），兆底。
        let _ = url;
    }
}
