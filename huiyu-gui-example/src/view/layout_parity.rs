//! 布局口径对比页（layout parity）
//!
//! `assets/ui/ac/layout_parity.ui` 用一份顶层 `Component { name: "ParityPane" }` 模板，
//! 在 ① Tab 页模板、② Dialog 内容区、③ Drawer 内容区、④ Splitter 面板四处各实例化一次，
//! 用来现场核对 [`container.md`] 里「自绘容器统一布局口径」的四处落位是否一致：
//!
//! - `space: 12px` → A/B 两行之间恒隔 12px（中间那条 `hidden: true` 不建件、不占位、不占 gap）；
//! - `padding-left/top/right/bottom: 16/12/4/8` → 内容框左侧留白是右侧的 4 倍；
//! - `weight: 1` → 绿色行吃掉（可用高 − 固定高 − gap 总数）的余量，底边贴住 8px 下边距。
//!
//! 四处宿主各自的落点差异（Tab 页模板自带 8px 内缩、Dialog/Drawer 单子容器铺满内容区、
//! Splitter 面板受 `min-width` 约束）不影响上面的相对几何——这正是要对比的东西。
//!
//! 浮层（Dialog / Drawer）声明在 shell 根部、脱离会局部重建的插槽，显隐经
//! `global_api::show_dialog_by_ui_name` / `show_drawer_by_ui_name`——底层遍历视图注册表
//! 取首个同类型浮层，故本页 Dialog / Drawer 各只声明一个。
//!
//! [`container.md`]: ../../huiyu-gui/documents/container.md

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 布局口径对比视图模型（字段全部走 DSL 静态值，无需绑定）
#[view("ui/ac/layout_parity.ui")]
pub struct LayoutParity;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LayoutParity {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 「② 打开 Dialog」：显示 shell 根的 Dialog（内容区是 ParityPane 的第 3 个实例）
    #[callback]
    async fn open_dialog(&mut self) {
        debug!("[LayoutParity] open dialog");
        global_api::show_dialog_by_ui_name("ui/ac/layout_parity");
    }

    /// 「③ 打开 Drawer」：显示 shell 根的 Drawer（内容区是 ParityPane 的第 4 个实例）
    #[callback]
    async fn open_drawer(&mut self) {
        debug!("[LayoutParity] open drawer");
        global_api::show_drawer_by_ui_name("ui/ac/layout_parity");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn layout_parity_view_is_registered_and_layout_root() {
        let v = global_api::create_view("ui/ac/layout_parity")
            .expect("view 'ac/layout_parity' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "layout_parity empty content");
        assert!(!global_api::check_ui_is_window_root("ui/ac/layout_parity"));
    }

    #[test]
    fn parity_pane_is_one_template_used_by_four_hosts() {
        let v = global_api::create_view("ui/ac/layout_parity")
            .expect("view 'ac/layout_parity' not registered");
        let ui = v.get_ui_content();
        // 一份模板定义
        assert!(ui.contains("name: \"ParityPane\""), "missing ParityPane definition");
        // 四个宿主各实例化一次：TabPage / Dialog / Drawer / SplitterPanel
        assert_eq!(
            ui.matches("ParityPane {").count(),
            4,
            "expected 4 ParityPane usages (Tab page, Dialog, Drawer, Splitter panel)"
        );
        // 四条统一口径在模板里各出现一次：四边 padding-*、space、hidden、weight
        for attr in ["padding-left: 16px", "padding-top: 12px", "padding-right: 4px", "padding-bottom: 8px", "space: 12px"] {
            assert!(ui.contains(attr), "missing layout attr: {attr}");
        }
        assert!(ui.contains("hidden: true"), "missing hidden row");
        assert!(ui.contains("weight: 1"), "missing weight row");
        // 两个浮层入口回调齐备
        assert!(ui.contains("open_dialog"), "missing open_dialog callback");
        assert!(ui.contains("open_drawer"), "missing open_drawer callback");
        assert!(ui.contains("goto_examples_home"), "missing back callback");
    }
}
