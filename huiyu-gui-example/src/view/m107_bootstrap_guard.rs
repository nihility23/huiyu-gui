//! §5.1 起窗引导模态（bootstrap-modal）实机演示页 —— **引导子窗**侧。
//!
//! 根为 `Window { modal: true }`：DSL 声明形态即建立模态归属（`decide_modal` 的 API 意图优先级
//! 之上还有 DSL 意图分支，见 `window/modal.rs` L98 附近）；`configure` 把它登记为 `pending_bootstrap_modal`
//! 后，[`Application::fire_bootstrap_modal_if_pending`] 会在主窗落地时自动以主窗为父 `open_modal_view_from`
//! 起本窗——业务无须手动串接。
//!
//! ## 三条出口（对应主页三档计数）
//! | 按钮 | 后端 API | 结果串 | 主页分档 |
//! |------|----------|--------|----------|
//! | 同意 · 引导结束 | [`global_api::close_modal_view_with_result`] | `"accepted"` | `accept_count` +1 |
//! | 拒绝 · 引导结束 | [`global_api::close_modal_view_with_result`] | `"rejected"` | `reject_count` +1 |
//! | ✕ / 取消 · 只关窗 | [`Application::close_current_window`] | `""` | `cancel_count` +1 |
//!
//! 主页侧见 [`super::m107_bootstrap_guarded`]；完整口径与边界见 `documents/zh/application.md` §2.3。

use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;
use tracing::debug;

/// §5.1 引导子窗（模态）。三档出口都在此页；父视图通过 `on_modal_result` 收结果串。
#[view("ui/ac/m107_bootstrap_guard.ui")]
pub struct M107BootstrapGuard {
    /// 简单计数：证明「子窗自己不被挡」（模态拦截只命中父窗，本页按钮照常响应）。
    pub self_clicks: usize,
    /// 展示行绑定 `{{self_clicks_text}}`。
    pub self_clicks_text: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M107BootstrapGuard {
    async fn on_create(&mut self) {
        debug!("[M107Guard] modal child created (父窗输入应已被拦截、本窗照常)");
        self.self_clicks_text = format!("本窗计数 = {}（子窗自身不被挡）", self.self_clicks);
    }

    /// 「本窗计数 +1」：证明拦截不误伤子窗自身——若本回调不响应，说明 modal 语义漏挡成应用级模态。
    #[callback]
    async fn on_self_incr(&mut self) {
        self.self_clicks += 1;
        self.self_clicks_text = format!("本窗计数 = {}（子窗自身不被挡）", self.self_clicks);
        debug!("[M107Guard] self incr -> {}", self.self_clicks);
    }

    /// 「同意 · 引导结束」：自报 `"accepted"` 并关窗，父视图 `on_modal_result` 收到非空串。
    #[callback]
    async fn on_accept(&mut self) {
        let hit = global_api::close_modal_view_with_result("accepted");
        debug!("[M107Guard] close_modal_view_with_result('accepted') -> {hit}");
    }

    /// 「拒绝 · 引导结束」：自报 `"rejected"` 并关窗。演示「非空但为否」的另一档语义。
    #[callback]
    async fn on_reject(&mut self) {
        let hit = global_api::close_modal_view_with_result("rejected");
        debug!("[M107Guard] close_modal_view_with_result('rejected') -> {hit}");
    }

    /// 「取消 · 只关窗」：与标题栏 ✕ 汇流于 `CloseRequested`，父视图收到**空串**——
    /// 主页据此把 `cancel_count` +1；演示「✕/取消」与「未知结果」的分档必须老实。
    #[callback]
    async fn on_cancel(&mut self) {
        debug!("[M107Guard] cancel: close window without result (父视图将收到空串)");
        Application::close_current_window();
    }
}

#[cfg(test)]
mod tests {
    use super::M107BootstrapGuard;
    use huiyu_gui::core::common::global_api;

    /// 门禁：子窗根必须为 `Window` + DSL 显式声明 `modal: true` + 三出口 + 自计按钮齐备；
    /// `persistent-layer: none` 保证弹层窗不叠常驻导航条（与 rail_overlay_demo 的其它 modal 页对齐）。
    #[test]
    fn m107_guard_is_modal_window_with_three_exits() {
        let v = global_api::create_view("ui/ac/m107_bootstrap_guard")
            .expect("view 'ui/ac/m107_bootstrap_guard' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty());
        assert!(global_api::check_ui_is_window_root("ui/ac/m107_bootstrap_guard"), "引导窗根必须是 Window");
        assert!(ui.contains("modal: true"), "必须以 DSL 形态声明 modal: true");
        assert!(ui.contains("persistent-layer: none"), "弹层窗不得叠常驻导航条");
        for cb in ["on_accept", "on_reject", "on_cancel", "on_self_incr"] {
            assert!(ui.contains(cb), "missing callback {cb}");
        }
        assert!(ui.contains("{{self_clicks_text}}"), "自计按钮的读数须绑定");
    }

    /// 视图模型能装配：`Default::default()` 后 `self_clicks == 0`；`self_clicks_text` 由 Default 兜底为空串
    /// （本页**不**用 `#[default]`，与主页形成对照：普通 `usize` / `String` 字段走标准 `Default::default()`）。
    #[test]
    fn default_state_starts_clean() {
        let g = M107BootstrapGuard::default();
        assert_eq!(g.self_clicks, 0);
        assert!(g.self_clicks_text.is_empty(), "未 on_create 前不应有预设读数");
    }
}
