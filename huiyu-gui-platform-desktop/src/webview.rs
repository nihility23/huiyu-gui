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

use std::collections::{HashMap, HashSet};
#[cfg(windows)]
use std::time::{Duration, Instant};
use std::sync::{Arc, Mutex};

use winit::event_loop::EventLoopProxy;
use winit::window::Window as WinitWindow;

use huiyu_gui_core::app::app::{Application, HtmlCommand, HtmlEventKind, HtmlEventMsg, UserEvent};
use huiyu_gui_core::platform::{HtmlContent, WebviewOps};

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

/// Windows 下从 Git Bash / MSYS 启动时规整进程环境，避免 WebView2 渲染子进程起不来。
///
/// 现象：从 Git Bash 启动示例时，`PATH` 被注入约 40 条 `/c/...` 形式的 POSIX 路径，同时带
/// `HOME=/c/Users/...`、`MSYSTEM`、`BASH_ENV`、`MSYS`、`BASH_FUNC_*` 等 MSYS 专用变量；
/// WebView2 的 browser 进程虽能启动，但继承该环境后创建的 renderer 子进程静默失败（进程树里
/// 根本没有 renderer），导致 wry 等待初始化脚本回调永不完成、页面空白且主线程卡死。
/// 从原生 PowerShell / IDE / cmd 启动时环境干净，百度首页正常显示。
///
/// 处理：删掉 MSYS/Git Bash 专用变量；把 `PATH` 中 `/c/foo`、`/d/foo` 转为 `C:\foo`、`D:\foo`，
/// 丢弃 `/usr/bin` 等非盘符 POSIX 段，保留原有 Windows 段。仅在 `run()` 最早期（进程尚未 spawn
/// 任何线程）调用，修改环境变量不存在数据竞争。
#[cfg(windows)]
pub fn sanitize_msys_env() {
    const MSYS_VARS: &[&str] = &[
        "MSYS", "MSYSTEM", "BASH_ENV", "EXEPATH", "PLINK_PROTOCOL", "SHLVL", "PWD", "HOME",
    ];
    for key in MSYS_VARS {
        // HOME 在纯 Windows 终端下可能是用户的合法设置（如 C:\Users\lxy），仅清理 POSIX 形式。
        if *key == "HOME" {
            let is_posix = std::env::var_os("HOME")
                .map(|v| v.to_string_lossy().starts_with('/'))
                .unwrap_or(false);
            if !is_posix {
                continue;
            }
        }
        if std::env::var_os(key).is_some() {
            unsafe { std::env::remove_var(key) };
        }
    }
    // Git Bash 会把 bash 函数导出为 BASH_FUNC_xxx%% 形式的变量（含 `%`，Windows 路径非法字符）。
    let bash_funcs: Vec<String> = std::env::vars_os()
        .map(|(k, _)| k.to_string_lossy().into_owned())
        .filter(|k| k.starts_with("BASH_FUNC_"))
        .collect();
    for key in bash_funcs {
        unsafe { std::env::remove_var(key) };
    }

    let Some(path) = std::env::var_os("PATH") else { return };
    let mut kept: Vec<String> = Vec::new();
    for entry in std::env::split_paths(&path) {
        let s = entry.to_string_lossy();
        // Git Bash 的 POSIX 盘符路径：/c/foo/bar → C:\foo\bar。
        if let Some(rest) = s.strip_prefix('/')
            && let Some((drive, tail)) = rest.split_once('/')
            && drive.len() == 1
            && drive.as_bytes()[0].is_ascii_alphabetic()
        {
            kept.push(format!(
                "{}:\\{}",
                drive.to_ascii_uppercase(),
                tail.replace('/', "\\")
            ));
        } else if !s.starts_with('/') && !s.is_empty() {
            kept.push(s.into_owned());
        }
    }
    if let Ok(joined) = std::env::join_paths(kept.iter().map(String::as_str)) {
        unsafe { std::env::set_var("PATH", joined) };
    }
}

/// WebView 创建看门狗时限（毫秒）。正常机器上创建约需百余毫秒到数秒；超过时限仍未返回，即视为
/// WebView2 在当前环境不可用（例如受限进程树里 Chromium 拉不起 renderer 子进程），中止创建以保住 UI 线程。
const CREATE_TIMEOUT_MS: u64 = 10_000;

/// 看门狗共享状态 `(done, fired)`：`done` ＝ 创建调用已返回；`fired` ＝ 看门狗已投递 `WM_QUIT`。
/// 两项同受一把锁保护，使「是否已完成」与「是否已投递」的判定原子化——不会出现看门狗已投递、
/// 主线程却以为未投递，从而把 `WM_QUIT` 漏给 winit 事件循环当成退出请求。
type WatchState = (bool, bool);

/// 启动创建看门狗（Windows）。
///
/// 背景：wry 0.57 在 Windows 上 `build_as_child` 内部有三处同步等待（创建环境、创建 controller、
/// 注册初始化脚本），全部经 `webview2_com::wait_with_pump`——一个**无超时**的 `GetMessageA` 循环，
/// 期间 winit 事件循环得不到控制权（窗口不重绘、不响应），若回调迟迟不来即整窗卡死。
/// 该循环唯一的退出路径是取到 `WM_QUIT`（返回 `TaskCanceled`）。故此处另起线程：到时限仍未完成就向
/// UI 线程投递一条 `WM_QUIT`，让等待中断、`build_as_child` 返回错误，由调用方按创建失败处理。
///
/// 该 `WM_QUIT` 会被等待循环自己取走（`GetMessage` 会移除消息），不会传入 winit；万一竞态下有残留，
/// 由 [`disarm_create_watchdog`] 清除。非 Windows 平台 wry 无此阻塞模型，返回 `None`。
#[cfg(windows)]
fn arm_create_watchdog() -> Option<Arc<Mutex<WatchState>>> {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};

    let state = Arc::new(Mutex::new((false, false)));
    let shared = Arc::clone(&state);
    // 目标线程即当前线程（本函数只在 UI 线程的创建分支里调用）。
    let thread_id = unsafe { GetCurrentThreadId() };
    std::thread::Builder::new()
        .name("huiyu-webview-watchdog".into())
        .spawn(move || {
            let deadline = Instant::now() + Duration::from_millis(CREATE_TIMEOUT_MS);
            // 分段轮询：创建提前完成则立刻退出，不空等到时限。
            while Instant::now() < deadline {
                if lock_watch(&shared).0 {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let mut guard = lock_watch(&shared);
            if !guard.0 {
                guard.1 = true;
                unsafe {
                    let _ = PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0));
                }
            }
        })
        .ok()?;
    Some(state)
}

/// 创建调用返回后调用：标记完成；返回看门狗是否投递过 `WM_QUIT`（＝本次创建已超时）。
/// 若投递过，清掉消息队列中可能残留的那一条，避免被 winit 事件循环当成退出请求而关闭应用。
#[cfg(windows)]
fn disarm_create_watchdog(watch: Option<Arc<Mutex<WatchState>>>) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{PeekMessageW, MSG, PM_REMOVE, WM_QUIT};

    let Some(watch) = watch else { return false };
    let fired = {
        let mut guard = lock_watch(&watch);
        guard.0 = true;
        guard.1
    };
    if fired {
        let mut msg = MSG::default();
        unsafe {
            let _ = PeekMessageW(&mut msg, None, WM_QUIT, WM_QUIT, PM_REMOVE);
        }
    }
    fired
}

/// 取看门狗状态锁；锁中毒（持锁期间 panic，实际不会发生）时仍取出内部值，避免创建路径二次 panic。
#[cfg(windows)]
fn lock_watch(watch: &Mutex<WatchState>) -> std::sync::MutexGuard<'_, WatchState> {
    watch.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(not(windows))]
fn arm_create_watchdog() -> Option<Arc<Mutex<WatchState>>> {
    None
}

#[cfg(not(windows))]
fn disarm_create_watchdog(_watch: Option<Arc<Mutex<WatchState>>>) -> bool {
    false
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
/// 重入 `DesktopApp::user_event` 的 HtmlOp 分支（同 key 的重复 Upsert），故以 `creating` 集合做重入守卫。
/// 该等待没有超时：WebView2 回调不来（如 renderer 子进程被环境拦截）时 UI 线程会永久卡死——真机已复现。
/// 现由 [`arm_create_watchdog`] 兜底：超过 [`CREATE_TIMEOUT_MS`] 即中止创建并回投 `@load("error")`。
/// 超时的句柄**保留在 `creating` 中作熔断**：后续整树 re-sync 的重复 Upsert 直接跳过，不会每次再卡一个时限；
/// 句柄被关闭或窗口销毁时清除，重新进入页面即重新尝试。
pub fn apply_html_command(
    app: &Application,
    webviews: &mut HashMap<(u64, String), (wry::WebView, HtmlContent)>,
    creating: &mut HashSet<(u64, String)>,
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
                // 重入守卫（#10）：build_as_child 内部泵 Win32 消息时可能重入 DesktopApp::user_event
                // 的同 key Upsert；若已在创建中则直接返回，避免重复创建。
                if !creating.insert(key.clone()) {
                    return;
                }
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
                // 看门狗兜底：build_as_child 内部等待无超时，到时限由看门狗投递 WM_QUIT 中止。
                let watchdog = arm_create_watchdog();
                let built = builder.build_as_child(&*arc_win);
                let timed_out = disarm_create_watchdog(watchdog);
                match built {
                    Ok(webview) => {
                        webviews.insert(key.clone(), (webview, content));
                        creating.remove(&key);
                    }
                    Err(e) => {
                        // #9：创建失败除日志外，回投 @load("error") 供业务侧感知（占位底色仍作为默认提示）。
                        if timed_out {
                            tracing::warn!(
                                "wry build_as_child 超过 {} ms 未完成，已中止（handle={}）：{}",
                                CREATE_TIMEOUT_MS,
                                handle,
                                e
                            );
                        } else {
                            tracing::warn!("wry build_as_child 失败（handle={}）：{}", handle, e);
                            creating.remove(&key);
                        }
                        if let Some(proxy) = app.event_loop_proxy.as_ref() {
                            let _ = proxy.send_event(UserEvent::HtmlEvent(HtmlEventMsg {
                                window_id,
                                handle: handle.clone(),
                                kind: HtmlEventKind::Load("error".to_string()),
                            }));
                        }
                        // 超时分支不从 creating 移除：见函数文档的熔断说明。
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
            webviews.remove(&(window_id, handle.clone()));
            // 同时解除该句柄的重入守卫/超时熔断，使其后可重新创建。
            creating.remove(&(window_id, handle));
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
