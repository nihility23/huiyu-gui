//! 自绘容器对齐演示页（M29·G1b，五处同步的 ⑤）
//!
//! 补齐 [`container.md`]「自绘容器统一布局口径」里 **G1b** 那一档：`gravity`（交叉轴）与
//! `justify-content`（主轴）此前只在顶层 `BoxLayout`/`HLayout` 上生效，写进自绘容器
//! （List / Tree / Table / Tab / Dialog / Drawer / Splitter / ScrollView / FloatLayout）的
//! 行模板 / 隐式流里**静默不响**。G1b 让这些宿主复用主引擎同一出口（`layout_util::v_shift` /
//! `justify`）后逐轴生效。本页用 **List 行模板**把两组语义现场画出来。
//!
//! **为什么页面侧金标不能走 G1c 那套「喂 DSL 给 `locate`」**：自绘容器的落位出自宿主的
//! 绘制循环（`calc_hlayout_child_positions` + `child_y_in_row`），`locate` 根本拿不到。故这里
//! 改走「**构造组件 → 用 public `get_clicked_child` 读回子件落位**」——绘制与命中共用同一套
//! 位置法（`list.rs` 明写「绘制与命中共用本方法」），读到命中的矩形即读到绘制矩形。
//! 两把尺子都固定 List 宽 400px，落位数字与 core 里的无头金标
//! [`row_gravity_shorthand_shifts_child_cross_axis`] /
//! [`row_justify_content_distributes_main_axis_slack`] **逐位相等**：
//! - ① 交叉轴：40px 行 + 28px 子件 + 模板 `gravity: center` ⇒ 子件偏 6px（`child_y = 6`）；
//! - ② 主轴：400px 行 + 三枚 100px 子件 + `space-between` ⇒ `x = 0 / 150 / 300`。
//!
//! [`container.md`]: ../../huiyu-gui/documents/container.md
//! [`row_gravity_shorthand_shifts_child_cross_axis`]: ../../huiyu-gui-core/src/component/widget/list.rs
//! [`row_justify_content_distributes_main_axis_slack`]: ../../huiyu-gui-core/src/component/widget/list.rs

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 自绘容器对齐演示视图模型（全部走 DSL 静态值，无需绑定字段）
#[view("ui/ac/layout_selfdraw.ui")]
pub struct LayoutSelfDraw;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LayoutSelfDraw {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 行模板内子件的点击探针（演示页交互占位；页面侧金标只借 `@click` 让子件可被
    /// `get_clicked_child` 读回落位，不依赖本回调真的被触发）。
    #[callback]
    async fn sd_probe(&mut self) {
        debug!("[LayoutSelfDraw] row child probe");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;
    use huiyu_gui::core::component::widget::list::List;
    use huiyu_gui::huiyu_gui_ui::tree::locate::locate;
    use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, Component};

    const PAGE: &str = "ui/ac/layout_selfdraw";

    /// 深度优先收集页面里所有 `List` 节点（克隆出来，便于单独 `locate` + 建控件）。
    fn collect_lists(nodes: &[Component], out: &mut Vec<Component>) {
        for n in nodes {
            if n.tag == "List" {
                out.push(n.clone());
            }
            collect_lists(&n.children, out);
        }
    }

    /// 从 `ListItemLayout` 首子件（工厂交给 `set_item_layout_template` 的那个 `HLayout`）
    /// 读回其声明的取值口，用于按 `gravity` / `justify-content` 认领对应尺子。
    fn row_template(list: &Component) -> Option<&Component> {
        let layout = list.children.iter().find(|c| c.tag == "ListItemLayout")?;
        Some(layout.children.first().unwrap_or(layout))
    }

    #[test]
    fn layout_selfdraw_view_is_registered_and_layout_root() {
        let v = global_api::create_view(PAGE).expect("view 'ac/layout_selfdraw' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "layout_selfdraw empty content");
        // 根为 VLayout（非 Window）⇒ 原地进入/返回
        assert!(!global_api::check_ui_is_window_root(PAGE));
    }

    /// **覆盖面**判据（五处同步 ⑤）：gravity / justify-content 两语义必须真的写进 List 的
    /// 行模板（`ListItemLayout { HLayout { ... } }`）里——这正是 G1b「此前静默不响」的位置；
    /// 且行内子件带 `@click`（页面侧金标据此读回落位）。
    #[test]
    fn g1b_page_declares_gravity_and_justify_inside_list_rows() {
        let v = global_api::create_view(PAGE).unwrap();
        let ui = v.get_ui_content();
        // 行模板里各出现一次
        assert!(ui.contains("gravity: center"), "行模板缺少 gravity 演示");
        assert!(ui.contains("justify-content: \"space-between\""), "行模板缺少 justify-content 演示");
        // 两把尺子都固定 List 宽 400px（与无头金标同一道算题的前提）
        assert_eq!(ui.matches("width: 400px").count(), 2, "应有两处 400px 尺子 List");
        assert_eq!(ui.matches("@click: \"sd_probe\"").count(), 4, "gravity 一枚 + justify 三枚可读回的子件");
        // 回调齐备
        for h in ["goto_examples_home", "sd_probe"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }

    /// **页面侧金标 · 交叉轴**：从页面抽出带 `gravity: center` 行模板的 List → 建控件 →
    /// `get_clicked_child` 读回子件矩形：28px 子件落在 40px 行内偏移 6px（`child_y = 6`），
    /// 与无头金标 [`row_gravity_shorthand_shifts_child_cross_axis`]（`106 - 100 = 6`）逐位相等；
    /// 行顶/行底各 6px 空白不再可点（证明子件真的被子件下移、而非停在行顶）。
    ///
    /// [`row_gravity_shorthand_shifts_child_cross_axis`]: ../../huiyu-gui-core/src/component/widget/list.rs
    #[test]
    fn g1b_page_side_gold_gravity_center_shifts_child_cross_axis() {
        let v = global_api::create_view(PAGE).unwrap();
        let comps = parse_layout(&v.get_ui_content());
        let mut lists = Vec::new();
        collect_lists(&comps, &mut lists);

        let gravity = lists
            .iter()
            .find(|l| row_template(l).map_or(false, |t| t.attributes.contains_key("gravity")))
            .expect("页面应有一个行模板写 gravity 的 List");

        let mut holder = vec![gravity.clone()];
        let layouts = locate(&holder);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&holder[0], &layouts[0], 1.0)
            .expect("List 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        w.set_position(0.0, 0.0);
        w.set_size(400.0, 130.0);
        let list = w.as_any_mut().downcast_mut::<List>().expect("downcast 回 List");

        // 命中子件中部（行内 y=20，落在居中后的 [6,34]）⇒ 读回 child_y = 6
        let (_, _x, y, cw, ch) = list
            .get_clicked_child(30.0, 20.0, 0)
            .expect("子件已居中，其自身矩形内应命中");
        assert!((y - 6.0).abs() < 0.01, "gravity: center 应把 28px 子件在 40px 行内偏 6px，实测 child_y={y}");
        assert!((ch - 28.0).abs() < 0.01, "子件高应取自 width/height 声明的 28px，实测 {ch}");
        assert!(cw > 0.0, "子件宽应为正值");

        // 行顶 6px 空白（y=2）与行底 6px 空白（y=38）都不可点 ⇒ 子件确被下移居中、非贴顶
        assert!(
            list.get_clicked_child(30.0, 2.0, 0).is_none(),
            "gravity 居中后行顶 6px 应不可点（子件已从行顶下移）"
        );
        assert!(
            list.get_clicked_child(30.0, 38.0, 0).is_none(),
            "gravity 居中后行底 6px 应不可点"
        );
    }

    /// **页面侧金标 · 主轴**：从页面抽出带 `justify-content: space-between` 行模板的 List →
    /// 建控件 → 逐个命中三枚 100px 子件读回 `child_x` ⇒ `[0, 150, 300]`，与无头金标
    /// [`row_justify_content_distributes_main_axis_slack`]（400px 行 + 三枚 100px、space-between
    /// 断言 `[0, 150, 300]`）**逐位相等**——自绘宿主的主轴分布 = 主引擎的分布。
    ///
    /// [`row_justify_content_distributes_main_axis_slack`]: ../../huiyu-gui-core/src/component/widget/list.rs
    #[test]
    fn g1b_page_side_gold_justify_space_between_matches_headless() {
        let v = global_api::create_view(PAGE).unwrap();
        let comps = parse_layout(&v.get_ui_content());
        let mut lists = Vec::new();
        collect_lists(&comps, &mut lists);

        let justified = lists
            .iter()
            .find(|l| row_template(l).map_or(false, |t| t.attributes.contains_key("justify-content")))
            .expect("页面应有一个行模板写 justify-content 的 List");

        let mut holder = vec![justified.clone()];
        let layouts = locate(&holder);
        let ptr = huiyu_gui::core::component::widget::widget_trait::create_widget(&holder[0], &layouts[0], 1.0)
            .expect("List 应被工厂创建");
        let mut w = ptr.lock().unwrap();
        w.set_position(0.0, 0.0);
        w.set_size(400.0, 130.0);
        let list = w.as_any_mut().downcast_mut::<List>().expect("downcast 回 List");

        // 每枚子件宽 100、贴两端、缝 50 ⇒ 取各自中点命中即读回左缘 x
        let mut xs = Vec::new();
        for probe in [50.0f32, 200.0, 350.0] {
            let (_, x, _y, _cw, _ch) = list
                .get_clicked_child(probe, 14.0, 0)
                .unwrap_or_else(|| panic!("x={probe} 处应命中一枚子件"));
            xs.push(x);
        }
        assert_eq!(xs, vec![0.0, 150.0, 300.0], "space-between 三枚 100px 子件落位应与无头金标 [0,150,300] 逐位相等");
    }

    /// 入口是 launcher **卡片网格**里的一张卡；且不得改动品牌栏那几个写死坐标的入口按钮。
    #[test]
    fn g1b_entry_is_a_card_in_the_launcher_grid() {
        let v = global_api::create_view("ui/ac/launcher").expect("view 'ac/launcher' not registered");
        let ui = v.get_ui_content();
        assert_eq!(
            ui.matches("@click: \"goto_layout_selfdraw\"").count(),
            1,
            "自绘容器对齐页需要网格卡片入口一处"
        );
        // 品牌栏既有固定入口不得被这次加卡片顶掉坐标
        for pinned in ["goto_layout_parity", "goto_layout_justify", "goto_rail_overlay"] {
            assert!(ui.contains(&format!("@click: \"{pinned}\"")), "品牌栏入口丢失: {pinned}");
        }
    }
}
