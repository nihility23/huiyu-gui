//! Html 组件网页嵌入示例（Html + 系统 WebView 叠加）
//!
//! 从启动中心（`ac/launcher`）卡片进入的独立演示页（`ac/html`）。演示 DSL `Html` 组件：
//! 组件在布局里占据一块矩形，真实网页由各平台 backend（桌面/iOS 用 wry、Web 用 iframe）
//! 把原生 webview/iframe 叠加到该矩形的物理像素区域。页面打开时（建树后 `sync_html_for_view`）
//! 即按内联 `html:` 幂等 upsert 出叠加层；窗口 resize/DPI 变化会经同一 sync 跟随校正边界。
//!
//! 本页四个按钮经 [`huiyu_gui::core::platform`] 的便捷入口按**句柄**（= DSL 的 `id`）驱动叠加层：
//! - 「改背景 / 改标题」→ [`platform::html_evaluate`]：在 webview 内执行 JS 改写页面；
//! - 「隐藏 / 显示」→ [`platform::html_set_visible`]：显隐原生叠加层。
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
#[view("ac/html.ui")]
pub struct HtmlView {
    /// 底部状态文本（`{{status_label}}` 绑定）
    pub status_label: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl HtmlView {
    /// 视图创建：提示叠加模型与当前后端可用性。
    async fn on_create(&mut self) {
        debug!("[HtmlView] View created");
        self.status_label = if platform::webview_available() {
            "webview 已就绪：内联 HTML 叠加于上方矩形".to_string()
        } else {
            "未开启 sys-webview / 平台无 webview：仅显示占位底色".to_string()
        };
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

    /// 返回首页：导航离开本页时，框架经 `unregister_view → close_html_for_view` 销毁句柄，防泄漏。
    #[callback]
    async fn back_to_launcher(&mut self) {
        debug!("[HtmlView] back to launcher");
        global_api::get_instance().navigate_to_view_in_place("ac/launcher");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn html_view_is_registered_and_window_root() {
        let v = global_api::create_view("ac/html")
            .expect("view 'ac/html' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "html empty content");
        // 根为 Window，可经 navigate_to_view_in_place 原地进入
        assert!(global_api::check_ui_is_window_root("ac/html"));
        // Html 句柄与交互回调齐备
        assert!(ui.contains("demo_web"), "missing demo_web handle");
        assert!(ui.contains("eval_bg"), "missing eval_bg callback");
        assert!(ui.contains("hide_web"), "missing hide_web callback");
        assert!(ui.contains("show_web"), "missing show_web callback");
    }
}
