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
//! 本页同样示范 advice §5.2 的 `fn on_init(&mut self)`：在 `#[view]` 生成的 `new()` 里
//! `Self::default()` 之后同步播种首屏读数 `{{self_clicks_text}}`，与主页
//! [`super::m107_bootstrap_guarded`]、m106 的「on_init 播种 / on_create 只记日志」口径对齐——
//! 业务不再把初始化散落到异步 `on_create` 首行。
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
    /// 展示行绑定 `{{self_clicks_text}}`：由 `on_init` 播种首屏读数（§5.2），
    /// 与主页 [`super::m107_bootstrap_guarded`] 及 m106 保持「on_init 播种 / on_create 只记日志」的一致形态。
    pub self_clicks_text: String,
}

/// advice §5.2 同步生命周期钩子：`#[view]` 生成的 `new()` 里 `Self::default()` 之后自动调一次。
/// 这里用它把首屏读数播种好——一进窗就见到「本窗计数 = 0」，无须等异步 `on_create` 落地，
/// 与 m106 / m107 主页的 on_init 播种口径对齐。
impl M107BootstrapGuard {
    fn on_init(&mut self) {
        self.self_clicks_text = format!("本窗计数 = {}（子窗自身不被挡）", self.self_clicks);
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl M107BootstrapGuard {
    async fn on_create(&mut self) {
        debug!("[M107Guard] modal child created (父窗输入应已被拦截、本窗照常); self_clicks_text seeded by on_init");
        // `self_clicks_text` 已由 `on_init` 播种；这里只复读一次日志，不再改写。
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

    /// 视图模型能装配：`Default::default()` 后 `self_clicks == 0`、`self_clicks_text` 仍为空串——
    /// 因为 §5.2 的 `on_init` 只在 `#[view]` 生成的 `new()` 里调，`default()` 路径不触发它，
    /// 正好反证「首屏读数来自 on_init 而非 Default」。
    #[test]
    fn default_state_starts_clean() {
        let g = M107BootstrapGuard::default();
        assert_eq!(g.self_clicks, 0);
        assert!(g.self_clicks_text.is_empty(), "default() 不经 on_init，不应有预设读数");
    }

    /// advice §5.2 `fn on_init` 端到端：`new()` 里 `Default::default()` 之后自动调 `on_init`，
    /// 首屏 `self_clicks_text` 已播种成「本窗计数 = 0」——与 m106 / m107 主页的播种口径对齐。
    #[test]
    fn on_init_seeds_self_clicks_text() {
        let g = M107BootstrapGuard::new();
        assert!(
            g.self_clicks_text.contains("本窗计数 = 0"),
            "on_init 应播种首屏读数，实得: {:?}",
            g.self_clicks_text
        );
    }
}
