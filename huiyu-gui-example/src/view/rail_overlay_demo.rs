//! rail + 弹层合成演示页（实机对照载体）
//!
//! `assets/ui/ac/rail_overlay_demo.ui` 根为 VLayout（非 Window），经 `navigate_to_view_in_place` 原地进入；
//! 本 crate 用 `retain_persistent_on(&["ui/ac/rail_overlay_demo"])` 把常驻 rail **门控**到本页——进入本页时
//! 框架叠加左侧 48px rail 条带并把内容内缩让位，离开时 rail 被排除（不叠加/不内缩/不收事件），其余示例页外观不变。
//!
//! 本页存在的意义：给 「rail 与内容 overlay 覆盖顺序」提供可实机采样的同屏场景——页根声明一个模态
//! Dialog，`open_dialog` 显示它后，Dialog 会画一张覆盖整窗（含 rail 条带）的半透明遮罩；正确合成下 rail 恒在
//! 遮罩之下（蓝条被压暗），旧增量帧 bug 会让 rail 翻到遮罩之上。三条帧路径（全量 / overlay_just_changed /
//! overlay_dirty）的对照截图由 `scripts/verify_rail_overlay.ps1` 采集。
//!
//! 浮层显隐经 `global_api::show_dialog_by_ui_name`：底层遍历视图注册表取首个同类型浮层，故本页只声明一个 Dialog。

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// rail+overlay 合成演示视图模型（字段全部走 DSL 静态值，无需绑定）
#[view("ui/ac/rail_overlay_demo.ui")]
pub struct RailOverlayDemo;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl RailOverlayDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（离开后 rail 被门控排除）。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    #[callback]
    async fn open_second_window(&mut self) {
        global_api::get_instance().navigate_to_view("ui/ac/rail_overlay_window");
    }

    /// 「打开模态对话框」：显示 shell 根的模态 Dialog（遮罩覆盖整窗、压住 rail）。
    #[callback]
    async fn open_dialog(&mut self) {
        debug!("[RailOverlayDemo] open modal dialog (overlay over rail)");
        global_api::show_dialog_by_ui_name("ui/ac/rail_overlay_demo");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn rail_overlay_demo_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/rail_overlay_demo")
            .expect("view 'ac/rail_overlay_demo' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "rail_overlay_demo empty content");
        // 根为 VLayout（非 Window）→ 原地导航进入，配合 rail 门控保留。
        assert!(!global_api::check_ui_is_window_root("ui/ac/rail_overlay_demo"));
    }

    #[test]
    fn demo_page_declares_modal_dialog_and_open_callback() {
        let v = global_api::create_view("ui/ac/rail_overlay_demo")
            .expect("view 'ac/rail_overlay_demo' not registered");
        let ui = v.get_ui_content();
        // 有一个模态 Dialog（其全窗遮罩即压 rail 的 overlay）
        assert!(ui.contains("Dialog {"), "demo page missing Dialog overlay");
        assert!(ui.contains("modal: true"), "demo Dialog must be modal (full-window scrim)");
        assert!(ui.contains("visible: false"), "demo Dialog should start hidden");
        // 打开回调 + 返回回调齐备
        assert!(ui.contains("open_dialog"), "missing open_dialog callback");
        assert!(ui.contains("goto_examples_home"), "missing back callback");
    }
}
