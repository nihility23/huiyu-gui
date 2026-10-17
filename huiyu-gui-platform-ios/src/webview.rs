//! iOS Html 组件后端：基于 [wry](https://docs.rs/wry) 的 WKWebView 叠加层。
//!
//! 仅在 feature `sys-webview` 下编译。core 只定义 [`WebviewOps`] 抽象槽，本模块提供 iOS 注入体，
//! 结构与桌面 [`huiyu_gui_platform_desktop::webview`] 逐行同构（共用同一 wry 版本与 core 事件协议）：
//!
//! - [`IosWebview`]：注入 core 能力槽的 `WebviewOps` 实现。**本身不含 WebView**，只把每次调用
//!   打包成 owned [`HtmlCommand`] 经 `event_loop_proxy` 投递回**主线程**（`IosApp::user_event`）执行。
//!   原因：`wry::WebView` 是 `!Send`、且 UIKit 强制主线程；而 UI 逻辑跑在独立的 `huiyu-ui-loop` 线程。
//!   `IosWebview` 仅持 `EventLoopProxy`（`Send + Sync`），满足槽的 trait 约束。
//! - [`apply_html_command`]：主线程回调里据命令对真实 `WebView`(WKWebView) 增删改查，`WebView` 存于
//!   `IosApp::webviews`（以 `(window_id, handle)` 为键），随窗口关闭而 drop 销毁，防泄漏。
//!
//! 叠加模型：webview 恒在最上层，不参与软件画布的裁剪/滚动/z-order，只按 Html 组件矩形整块叠加。
//! 逻辑像素坐标经窗口 `scale_factor` 换算成物理像素喂给 `WebView::set_bounds`。
//!
//! ⚠ iOS 上 wry 的原生子窗口/边界能力弱于桌面：真机若 `build_as_child` 不被支持，会记录 warn 并
//!   退化为占位色块（Html 组件的 `render` 仍画底色），不 panic。完整 iOS 嵌入留待后续里程碑验证。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use winit::event_loop::EventLoopProxy;
use winit::window::Window as WinitWindow;

use huiyu_gui_core::app::app::{Application, HtmlCommand, HtmlEventKind, HtmlEventMsg, UserEvent};
use huiyu_gui_core::platform::{HtmlContent, WebviewOps};

/// 注入 core 能力槽的 iOS `WebviewOps` 实现：发射后不管地把指令投递回主线程。
pub struct IosWebview {
    proxy: Arc<EventLoopProxy<UserEvent>>,
}

impl IosWebview {
    pub fn new(proxy: Arc<EventLoopProxy<UserEvent>>) -> Self {
        Self { proxy }
    }

    fn send(&self, cmd: HtmlCommand) {
        // 消息泵已运行时投递成功；极端早期（泵尚未就绪）失败则静默丢弃——随后建树/resize 的
        // `sync_html_for_view` 会重新幂等 upsert 补上，不丢最终状态。
        let _ = self.proxy.send_event(UserEvent::HtmlOp(cmd));
    }
}

impl WebviewOps for IosWebview {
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
/// `webviews` 表由 `IosApp` 持有（键 `(window_id, handle)`，值 `(WebView, 上次已加载内容)`）。表项存
/// 上次加载的 [`HtmlContent`]，供 Upsert 比对以跳过「内容未变的重复导航」（resize/局部刷新重载问题）。
/// `creating` 为创建重入守卫集（#10）。与桌面后端逐行同构。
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
            let arc_win = match snapshot_window(app, window_id) {
                Some(win) => win,
                None => {
                    tracing::debug!("HtmlOp::Upsert: window {} 不存在，跳过 handle {}", window_id, handle);
                    return;
                }
            };
            let scale = arc_win.scale_factor() as f32;
            let rect = to_rect(x, y, w, h, scale);
            if let Some((webview, last)) = webviews.get_mut(&key) {
                // 已存在：内容未变则跳过重新导航、仅校正边界（避免 resize/局部刷新整树 re-sync 时网页重载）。
                if *last != content {
                    match &content {
                        HtmlContent::Url(u) => {
                            let _ = webview.load_url(u);
                        }
                        HtmlContent::Html(s) => {
                            let _ = webview.load_html(s);
                        }
                    }
                    *last = content;
                }
                let _ = webview.set_bounds(rect);
            } else {
                // 不存在：作为 parent 的子窗口创建。重入守卫（#10）：build_as_child 内部泵消息可能
                // 重入同 key 的 Upsert；若已在创建中则直接返回，避免重复创建。
                if !creating.insert(key.clone()) {
                    return;
                }
                let mut builder = wry::WebViewBuilder::new().with_bounds(rect);
                builder = match &content {
                    HtmlContent::Url(u) => builder.with_url(u.clone()),
                    HtmlContent::Html(s) => builder.with_html(s.clone()),
                };
                // 各事件回调：仅当持有 event_loop_proxy 时注册（与桌面后端同构，共用 core 事件协议）。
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
                            "external" => {
                                // iOS 上无法直接启动外部浏览器，记录日志即可。真机接入可走 UIApplication.openURL。
                                tracing::info!("Html new-window external: {}", url);
                            }
                            "deny" => {}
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
                creating.remove(&key);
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
            if webviews.contains_key(&(window_id, handle.clone())) {
                if let Some(arc_win) = snapshot_window(app, window_id) {
                    let scale = arc_win.scale_factor() as f32;
                    if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                        let _ = webview.set_bounds(to_rect(x, y, w, h, scale));
                    }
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
            // 页面内 target=_blank 链接拦截后转此：在当前 webview 内导航。
            if let Some((webview, _)) = webviews.get(&(window_id, handle)) {
                let _ = webview.load_url(&url);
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
            if let Some((webview, _)) = webviews.get(&(window_id, handle.clone())) {
                if let Some(proxy) = app.event_loop_proxy.as_ref() {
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
