//! `StackLayout` 叠放（仅渲染当前页）演示页（M29·G4，五处同步的 ⑤）
//!
//! 补齐 [`container.md`] 里 **G4 StackLayout** 的实机语义：`current: {{page}}` 指定当前页下标，
//! **只布局并只渲染该页**——非当前页不建控件、不占布局空间、不进渲染（懒渲染）。
//! 实现复用 `BoxLayout` 主体：构建期由 `WidgetFactory::fold_stack_layouts` 把非当前页折叠成
//! `hidden`，命中语义交给运行期既有 `hidden` 通道（布局绑定 → `eval_binding_expr` 解析 → 重排 →
//! `is_hidden_component` 截断），**不新写布局、不新增第二套显隐链路**。
//!
//! 两个演示分区：
//! 1. **绑定档** `current: {{page}}`：随 `page` 字段切换，走反应式通道；页内控件切走即销毁、
//!    切回才重建（懒渲染，代价是输入态等瞬时状态丢失，见文档 caveat）。
//! 2. **静态档** `current: 1`：固定显示第 1 页，非当前页首建即截断、无绑定开销。
//!
//! 懒渲染判据（N 页、非当前页不建控件、不进 render）由 `huiyu-gui-core` 的
//! `stack_layout_tests::judged_lazy_render_only_current_page_builds_widget` 端到端钉住；本页只做
//! **覆盖面**校验（`current` 绑定与两档真的落进 `.ui`、控制回调齐备、根为 VLayout 原地进入/返回）。
//!
//! [`container.md`]: ../../huiyu-gui/documents/container.md

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// StackLayout 演示视图模型
#[view("ui/ac/stack_layout.ui")]
pub struct StackLayoutDemo {
    /// ① 绑定档当前页下标：驱动 StackLayout 的 `current: {{page}}`
    pub page: i32,
    /// 底部状态回显
    pub status: String,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl StackLayoutDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：给初值（默认第 0 页）
    async fn on_create(&mut self) {
        debug!("[StackLayoutDemo] View created");
        self.page = 0;
        self.status = "（当前页 0：只渲染第 0 页，其余页不建控件）".to_string();
    }

    /// 下一页（0→1→2→0 循环），演示 `current` 反应式切页
    #[callback]
    async fn next_page(&mut self) {
        self.page = (self.page + 1).rem_euclid(3);
        self.status = format!("① current = {} → 只渲染第 {} 页（其余页不进布局、不建控件）", self.page, self.page);
    }

    /// 上一页（0→2→1→0 循环）
    #[callback]
    async fn prev_page(&mut self) {
        self.page = (self.page - 1).rem_euclid(3);
        self.status = format!("① current = {} → 只渲染第 {} 页（其余页不进布局、不建控件）", self.page, self.page);
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    const PAGE: &str = "ui/ac/stack_layout";

    /// 门禁侧钉子：本页必须真的把 `current` 绑定与静态两档写进 `.ui`，控制回调齐备；
    /// 根为 VLayout（原地进入/返回）。
    #[test]
    fn stack_layout_view_is_registered_and_layout_root() {
        let v = global_api::create_view(PAGE).expect("view 'ac/stack_layout' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "stack_layout empty content");
        assert!(!global_api::check_ui_is_window_root(PAGE), "StackLayout 演示根应为 VLayout（原地导航）");
    }

    /// **覆盖面**判据：绑定档 / 静态档两语义与三个叠放页都真的落进页面 DSL；回调齐备。
    #[test]
    fn g4_page_declares_both_current_modes() {
        let v = global_api::create_view(PAGE).unwrap();
        let ui = v.get_ui_content();
        // 绑定档 current: {{page}} 与静态档 current: 1 都要出现
        assert!(ui.contains("current: {{page}}"), "缺少绑定档 current: {{page}} 演示");
        assert!(ui.contains("current: 1"), "缺少静态档 current: 1 演示");
        // 绑定档 StackLayout 应有三枚叠放页
        assert_eq!(ui.matches("叠放页").count(), 3, "绑定档应声明三枚叠放页");
        // 控制回调都在页面里有落点
        for h in ["next_page", "prev_page", "goto_examples_home"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }

    /// 入口是 launcher **卡片网格**里的一张卡；且不得改动品牌栏那几个写死坐标的入口按钮。
    #[test]
    fn g4_entry_is_a_card_in_the_launcher_grid() {
        let v = global_api::create_view("ui/ac/launcher").expect("view 'ac/launcher' not registered");
        let ui = v.get_ui_content();
        assert_eq!(ui.matches("@click: \"goto_stack_layout\"").count(), 1, "StackLayout 页需要网格卡片入口一处");
        // 品牌栏既有固定入口不得被这次加卡片顶掉坐标
        for pinned in ["goto_layout_parity", "goto_layout_justify", "goto_rail_overlay"] {
            assert!(ui.contains(&format!("@click: \"{pinned}\"")), "品牌栏入口丢失: {pinned}");
        }
    }
}
