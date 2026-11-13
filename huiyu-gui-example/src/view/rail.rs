//! 常驻导航层（Rail）演示视图 —— `ui/rail`（`assets/ui/rail.ui`）。
//!
//! 由框架独占（见 lib.rs configure 的 `global_api::set_persistent_layer("ui/rail", Dock::Left(48.0))`
//! 与 `WidgetFactory::ensure_persistent_layer`）：首次有真实窗口尺寸时惰性构建，跨 `navigate_to_view`
//! 不销毁。本 crate 用 `retain_persistent_on(&["ui/ac/rail_overlay_demo"])` 把它**门控**到演示页——
//! 其余示例页一律排除（不叠加 / 不内缩 / 不收事件），故那些页面外观逐帧零回归。
//!
//! 本视图存在的唯一目的：给 M38·R1「rail 与内容 overlay 覆盖顺序（overlay 压 rail）」提供实机对照载体
//! ——演示页根里的模态 Dialog 会画一张覆盖整窗（含 rail 条带）的半透明遮罩，截图脚本据此采样 rail
//! 底色是否被遮罩压暗（详见 scripts/verify_rail_overlay.ps1）。
//! 当前项高亮由内建 `:active` 状态驱动，导航时框架经 `sync_persistent_active(内容 ui_name)` 点亮，
//! 本视图模型无需任何底色字段。

use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 常驻导航层视图模型。rail.ui 各按钮用静态底色 + `:active` 高亮，无 `{{占位符}}`，故无字段。
#[view("ui/rail.ui")]
pub struct RailView {}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl RailView {
    /// 「首」：原地切回启动中心（离开演示页后 rail 被门控排除，条带随之消失）。
    #[callback]
    async fn nav_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }
    /// 「演」：原地进入 rail+overlay 合成演示页（本条带在此页被门控保留并高亮本项）。
    #[callback]
    async fn nav_demo(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/rail_overlay_demo");
    }
    /// 「设」：原地进入布局口径对比页做对照（离开演示页后 rail 同样被门控排除）。
    #[callback]
    async fn nav_settings(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/layout_parity");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn rail_view_is_registered_and_not_window_root() {
        let v = global_api::create_view("ui/rail").expect("view 'rail' not registered");
        assert!(!v.get_ui_content().trim().is_empty(), "rail.ui empty content");
        // rail 是常驻层内容，根为 VLayout（非 Window），由框架内缩挂载。
        assert!(!global_api::check_ui_is_window_root("ui/rail"));
    }

    #[test]
    fn rail_uses_nav_active_group_and_demo_value() {
        let v = global_api::create_view("ui/rail").expect("view 'rail' not registered");
        let ui = v.get_ui_content();
        // 与 configure 的 register_rail_active_key("ui/ac/rail_overlay_demo" → "demo") 对齐：需有 active-value: "demo"
        assert!(ui.contains("active-group: \"nav\""), "rail missing nav active group");
        assert!(ui.contains("active-value: \"demo\""), "rail missing demo active-value");
        assert!(ui.contains("nav_demo"), "rail missing nav_demo callback");
    }
}
