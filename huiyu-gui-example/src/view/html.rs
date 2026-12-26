//! Html 组件网页嵌入示例（Html + 系统 WebView 叠加）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/html`）。演示 DSL `Html` 组件：
//! 组件在布局里占据一块矩形，真实网页由各平台 backend（桌面/iOS 用 wry、Web 用 iframe）
//! 把原生 webview/iframe 叠加到该矩形的物理像素区域。页面打开时（建树后 `sync_html_for_view`）
//! 即按内联 `html:` 幂等 upsert 出叠加层；窗口 resize/DPI 变化会经同一 sync 跟随校正边界。
//!
//! 本页按钮经 [`huiyu_gui::core::platform`] 的便捷入口按**句柄**（= DSL 的 `id`）驱动叠加层：
//! - 「改背景 / 改标题 / JS→Rust 消息」→ [`platform::html_evaluate`]：在 webview 内执行 JS；
//! - 「取回标题」→ [`platform::html_evaluate_result`]：执行 JS 并把结果经 @evalresult 异步回投；
//! - 「后退 / 前进 / 重载」→ [`platform::html_go_back`] / `html_go_forward` / `html_reload`：导航历史；
//! - 「查询历史」→ [`platform::html_query_history`]：查询 can_go_back/can_go_forward 状态经 @historystate 回投；
//! - 「隐藏 / 显示」→ [`platform::html_set_visible`]：显隐原生叠加层。
//!
//! 同时演示「原生侧→DSL 回调」事件回路：Html 组件上 `@load`/`@navigate`/`@titlechange`/`@message`/
//! `@evalresult` 绑定回调，由 webview 捕获后经事件循环回投主线程、按句柄命中，回显于 `{{event_log}}`。
//!
//! 未开启 `sys-webview` feature 时 `webview_available()` 为 false，上述入口全部安全 no-op，
//! Html 仅露出占位底色；Android 注入 no-op 桩同样如此。状态文本经 `{{status_label}}` 绑定回显。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::platform;
use huiyu_gui::huiyu_gui_macros::view;

/// Html 组件的 webview 句柄（与 html.ui 中 `Html { id: "demo_web" }` 一致）。
const HANDLE: &str = "demo_web";

/// Html 网页嵌入视图模型
#[view("ui/ac/html.ui")]
pub struct HtmlView {
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
    /// 事件回投日志（`{{event_log}}` 绑定）：展示 @load/@navigate/@titlechange/@message/@evalresult。
    pub event_log: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl HtmlView {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：提示叠加模型与当前后端可用性。
    async fn on_create(&mut self) {
        debug!("[HtmlView] View created");
        self.status_label = if platform::webview_available() {
            "webview 已就绪：内联 HTML 叠加于上方矩形".to_string()
        } else {
            "未开启 sys-webview / 平台无 webview：仅显示占位底色".to_string()
        };
        self.event_log = "（等待网页事件回投：@load/@navigate/@titlechange/@message/@evalresult）".to_string();
    }

    /// 「改背景」：在 webview 内执行 JS 改 body 背景色。
    #[callback]
    async fn eval_bg(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_evaluate(HANDLE, wid, "document.body.style.background='#ffe9a8';");
                self.status_label = "已执行 JS：把网页背景改为浅黄色".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「改标题」：在 webview 内执行 JS 改写 `#title` 文本。
    #[callback]
    async fn eval_title(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_evaluate(
                    HANDLE,
                    wid,
                    "document.getElementById('title').textContent='已被 Rust 改写！';",
                );
                self.status_label = "已执行 JS：改写网页标题文本".to_string()
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「隐藏网页」：隐藏原生叠加层（露出下方软件画布占位底色）。
    #[callback]
    async fn hide_web(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_set_visible(HANDLE, wid, false);
                self.status_label = "已隐藏 webview 叠加层".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「显示网页」：恢复显示原生叠加层。
    #[callback]
    async fn show_web(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_set_visible(HANDLE, wid, true);
                self.status_label = "已恢复显示 webview 叠加层".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    // ===================== 导航历史（#6）：经 platform 命令驱动 =====================

    /// 「后退」：webview 历史回退一步（platform::html_go_back）。
    #[callback]
    async fn nav_back(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_go_back(HANDLE, wid);
                self.status_label = "已触发：历史后退".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「前进」：webview 历史前进一步（platform::html_go_forward）。
    #[callback]
    async fn nav_forward(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_go_forward(HANDLE, wid);
                self.status_label = "已触发：历史前进".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「重载」：重新加载当前页（platform::html_reload）。
    #[callback]
    async fn reload_web(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_reload(HANDLE, wid);
                self.status_label = "已触发：重新加载当前页".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「查询历史」（#6）：发起导航历史状态查询，结果经 @historystate 事件异步回投到 on_history_state。
    #[callback]
    async fn query_history(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_query_history(HANDLE, wid);
                self.status_label = "已发起查询导航历史，等待 @historystate 回投…".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「取回标题」（#4）：执行 JS 求 `document.title`，结果经 @evalresult 事件异步回投到 on_eval_result。
    #[callback]
    async fn fetch_title(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_evaluate_result(HANDLE, wid, "document.title");
                self.status_label = "已发起取回标题，等待 @evalresult 回投…".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    /// 「JS→Rust 消息」（#5）：在页内执行 `window.ipc.postMessage`，触发 @message 回投到 on_web_message。
    #[callback]
    async fn send_ipc(&mut self) {
        match global_api::get_current_window_id() {
            Some(wid) => {
                platform::html_evaluate(
                    HANDLE,
                    wid,
                    "window.ipc && window.ipc.postMessage && window.ipc.postMessage('你好，来自网页 JS 的 IPC 消息');",
                );
                self.status_label = "已发起 JS→Rust IPC，等待 @message 回投…".to_string();
            }
            None => self.status_label = "未找到当前窗口，无法定位 webview".to_string(),
        }
    }

    // ===================== 原生侧→DSL 事件回投（@load/@navigate/@titlechange/@message/@evalresult） =====================

    /// @load：页面加载状态回投（参数 = "started"/"finished"/"error"，取自事件 item_data）。
    #[callback]
    async fn on_web_load(&mut self, state: String) {
        debug!("[HtmlView] @load state={}", state);
        if state == "error" {
            // 创建失败/超时：界面保持可用，给出可读提示（网页区域维持占位底色）。
            self.status_label = "网页加载失败：WebView 创建超时或系统 WebView 不可用".to_string();
        }
        self.event_log = format!("@load：页面加载 {}", state);
    }

    /// @navigate：导航事件回投（参数 = 即将导航到的 URL）。
    #[callback]
    async fn on_navigate(&mut self, url: String) {
        debug!("[HtmlView] @navigate url={}", url);
        self.event_log = format!("@navigate → {}", url);
    }

    /// @titlechange：文档标题变化回投（参数 = 新标题）。
    #[callback]
    async fn on_title_change(&mut self, title: String) {
        debug!("[HtmlView] @titlechange title={}", title);
        self.event_log = format!("@titlechange → {}", title);
    }

    /// @message：网页经 `window.ipc.postMessage` 发来的消息（参数 = 字符串载荷）。
    #[callback]
    async fn on_web_message(&mut self, msg: String) {
        debug!("[HtmlView] @message msg={}", msg);
        self.event_log = format!("@message（JS→Rust）→ {}", msg);
    }

    /// @evalresult：`evaluate_script_with_callback` 取回的 JS 求值结果（参数 = JSON 字符串）。
    #[callback]
    async fn on_eval_result(&mut self, result: String) {
        debug!("[HtmlView] @evalresult result={}", result);
        self.event_log = format!("@evalresult 取回 → {}", result);
    }

    /// @historystate：导航历史状态查询结果（参数 = "can_back=true,can_forward=false"）。
    #[callback]
    async fn on_history_state(&mut self, state: String) {
        debug!("[HtmlView] @historystate state={}", state);
        self.event_log = format!("@historystate → {}", state);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn html_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/html")
            .expect("view 'ac/html' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "html empty content");
        // 根为 VLayout（非 Window），原地导航进入/返回
        assert!(!global_api::check_ui_is_window_root("ui/ac/html"));
        // Html 句柄与交互回调齐备
        assert!(ui.contains("demo_web"), "missing demo_web handle");
        assert!(ui.contains("eval_bg"), "missing eval_bg callback");
        assert!(ui.contains("hide_web"), "missing hide_web callback");
        assert!(ui.contains("show_web"), "missing show_web callback");
        // 导航历史 / JS 往返 / 事件回投回调与属性齐备（#2/#4/#5/#6/#7/#11）
        assert!(ui.contains("new-window"), "missing new-window policy attr");
        assert!(ui.contains("@load"), "missing @load event binding");
        assert!(ui.contains("@message"), "missing @message event binding");
        assert!(ui.contains("@evalresult"), "missing @evalresult event binding");
        assert!(ui.contains("@historystate"), "missing @historystate event binding");
        assert!(ui.contains("fetch_title"), "missing fetch_title callback");
        assert!(ui.contains("send_ipc"), "missing send_ipc callback");
        assert!(ui.contains("nav_back"), "missing nav_back callback");
        assert!(ui.contains("query_history"), "missing query_history callback");
        assert!(ui.contains("event_log"), "missing event_log binding");
    }
}
