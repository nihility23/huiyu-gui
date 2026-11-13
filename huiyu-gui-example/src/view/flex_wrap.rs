//! `flex-wrap` 换行演示页（M29·G2，五处同步的 ⑤）
//!
//! 补齐 [`container.md`] 里 **G2 换行**此前只存在于无头金标、页面上看不见的语义：
//! - `flex-wrap: true` 让 `HLayout` / `VLayout` 主轴放不下时**另起一行**（`VLayout` 里是「另起一列」）；
//! - `line-spacing`（行间缝，未写回落 `space`/`gap`）与逐行 `justify-content`；
//! - 四条退化（未写 / 件数<2 / 主轴无界 / 子件含 weight 或 match_parent）都**静默退回单行**。
//!
//! **刻意做成固定尺子**：换行块 A 与 `locate.rs` 的金标
//! [`flex_wrap_rows_line_offsets_and_wrap_content_height_agree`] 是**同一道算题**
//! —— 400 宽容器 + 5 枚 100×40 子件 + `space: 10` ⇒ 2 行、行高 40、第二行 y=50、
//! 容器 `wrap_content` 高 = 40+10+40 = **90**。下面的 `g2_page_reproduces_the_headless_wrap_gold_numbers`
//! 直接把页面 DSL 喂给 `locate`、按**相对容器起点**逐件核对，不抄金标绝对数字（抄来的会随改版漂掉）。
//! 退化块 B 用另一档子件尺寸（100×38）钉「未写 `flex-wrap` 时逐位保持单行」—— 与金标
//! [`flex_wrap_degrades_to_single_row_on_every_conflict`] 的「没写该属性」那一档同口径。
//!
//! 每档 demo 用**互不相同的子件尺寸**（A 100×40 / B 100×38 / D 100×36 / E 90×40），
//! 使页测能靠几何唯一筛出目标块，不依赖树上下标。
//!
//! [`container.md`]: ../../huiyu-gui/documents/container.md
//! [`flex_wrap_rows_line_offsets_and_wrap_content_height_agree`]: ../../huiyu-gui-ui/src/tree/locate.rs
//! [`flex_wrap_degrades_to_single_row_on_every_conflict`]: ../../huiyu-gui-ui/src/tree/locate.rs

use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 换行 flex-wrap 演示视图模型（全部走 DSL 静态值，无需绑定字段）
#[view("ui/ac/flex_wrap.ui")]
pub struct FlexWrap;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl FlexWrap {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;
    use huiyu_gui::huiyu_gui_ui::tree::locate::{locate, LayoutResult};
    use huiyu_gui::huiyu_gui_ui::tree::tokenizer::parse_layout;

    const PAGE: &str = "ui/ac/flex_wrap";

    /// 取页面 DSL，包一层与启动中心同尺寸的 Window 后跑真实布局管线，返回根布局结果。
    fn laid_out() -> LayoutResult {
        let v = global_api::create_view(PAGE).expect("view 'ac/flex_wrap' not registered");
        let ui = v.get_ui_content();
        let dsl = format!("Window {{ width: 1080 height: 720 {ui} }}");
        let comps = parse_layout(&dsl);
        let mut roots = locate(&comps);
        assert_eq!(roots.len(), 1, "合成 Window 根应只有一个布局结果");
        roots.remove(0)
    }

    /// 深度优先收集子树（含自身）——页面上件多，按尺寸筛比按树上标量下标稳。
    fn flatten<'a>(node: &'a LayoutResult, out: &mut Vec<&'a LayoutResult>) {
        out.push(node);
        for c in &node.children {
            flatten(c, out);
        }
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.1
    }

    /// 找到一个「400 宽 + 恰含 `count` 枚 (cell_w×cell_h) 子件」的尺子容器。
    ///
    /// 按**子件几何签名**筛而非容器高：未换行的单行流容器会被引擎抬到 ~50 的最小高，
    /// 与子件声明高无关（块 B/C 单行都是 400×50）⇒ 高度不足以区分，子件尺寸才是稳定钥匙。
    fn find_block<'a>(all: &[&'a LayoutResult], cell_w: f32, cell_h: f32, count: usize) -> &'a LayoutResult {
        let hits: Vec<&&LayoutResult> = all
            .iter()
            .filter(|n| {
                approx(n.width, 400.0)
                    && n.children.len() == count
                    && n.children.iter().all(|c| approx(c.width, cell_w) && approx(c.height, cell_h))
            })
            .collect();
        assert_eq!(
            hits.len(), 1,
            "应恰有一个 400 宽、{count} 枚 {cell_w}x{cell_h} 子件的尺子容器，实得 {}", hits.len());
        hits[0]
    }

    #[test]
    fn flex_wrap_view_is_registered_and_layout_root() {
        let v = global_api::create_view(PAGE).expect("view 'ac/flex_wrap' not registered");
        assert!(!v.get_ui_content().trim().is_empty(), "flex_wrap empty content");
        // 根为 VLayout ⇒ 非 Window 根，原地导航（与 layout_justify / layout_parity 同口径）
        assert!(!global_api::check_ui_is_window_root(PAGE));
    }

    /// 五处同步 ⑤ 的**覆盖面**判据：换行 / line-spacing / 逐行分布 / 四条退化 / VLayout 分列
    /// 这些语义必须真的出现在页面里；各档子件尺子尺寸互异也一并钉住（页测据此按几何筛块）。
    #[test]
    fn g2_page_declares_every_delivered_semantics() {
        let v = global_api::create_view(PAGE).unwrap();
        let ui = v.get_ui_content();
        assert!(ui.matches("flex-wrap: true").count() >= 3, "换行/分列/逐行三处都应声明 flex-wrap");
        assert!(ui.contains("line-spacing: 20px"), "缺少 line-spacing 演示");
        assert!(ui.contains("justify-content: \"space-between\""), "缺少逐行 justify-content 演示");
        // VLayout 分列演示：纵向流上写 flex-wrap
        assert!(ui.contains("width: wrap_content height: 200px flex-wrap: true"), "缺少 VLayout 分列演示");
        // 四档尺子的子件尺寸互不相同（页测据此几何筛块，杜绝下标脆弱）
        assert_eq!(ui.matches("width: 100px height: 40px").count(), 5, "换行块 A 应恰有 5 枚 100x40");
        assert_eq!(ui.matches("width: 100px height: 38px").count(), 5, "退化块 B 应恰有 5 枚 100x38");
        assert_eq!(ui.matches("width: 100px height: 36px").count(), 5, "line-spacing 块 D 应恰有 5 枚 100x36");
        assert_eq!(ui.matches("width: 90px height: 40px").count(), 5, "分列块 E 应恰有 5 枚 90x40");
    }

    /// **金标数字逐位对齐**（判据 3 的实机镜像）：行数、每行 y、`wrap_content` 盒高三者联合成立。
    /// 块 A：400 宽 + 5 枚 100×40 + `space: 10` ⇒ 2 行，行首相对容器 (0,0)(110,0)(220,0)(0,50)(110,50)，
    /// 盒高 90，末行底边 == 盒高（估算与摆放同源的直接证据）。比的是**相对量**，不含页面绝对坐标假设。
    #[test]
    fn g2_page_reproduces_the_headless_wrap_gold_numbers() {
        let root = laid_out();
        let mut all = Vec::new();
        flatten(&root, &mut all);

        let box_a = find_block(&all, 100.0, 40.0, 5); // 换行块：5 枚 100x40
        assert_eq!(box_a.children.len(), 5, "块 A 应有 5 枚子件");
        let want = [(0.0f32, 0.0f32), (110.0, 0.0), (220.0, 0.0), (0.0, 50.0), (110.0, 50.0)];
        for (i, cell) in box_a.children.iter().enumerate() {
            assert!(approx(cell.width, 100.0) && approx(cell.height, 40.0),
                "块 A 第 {i} 件尺子应为 100x40, got {}x{}", cell.width, cell.height);
            let (dx, dy) = (cell.x - box_a.x, cell.y - box_a.y);
            assert!(approx(dx, want[i].0) && approx(dy, want[i].1),
                "块 A 第 {i} 件相对落位应 ({},{}) , got ({dx},{dy})", want[i].0, want[i].1);
        }
        // 盒高按两行展开（单行口径只会给 ~40），末行底边 == 盒高 ⇒ 两侧共用同一份 flow_wrap_plan
        assert!(approx(box_a.height, 90.0), "块 A wrap_content 盒高应 90, got {}", box_a.height);
        let last_bottom = box_a.children[4].y + box_a.children[4].height - box_a.y;
        assert!(approx(last_bottom, box_a.height),
            "末行底边必须等于盒高（估算与摆放同源）: 底边={} 盒高={}", last_bottom, box_a.height);
    }

    /// **退化诚实性**（金标 `flex_wrap_degrades_to_single_row_on_every_conflict` 的页面镜像）：
    /// 块 B 与块 A 声明几乎相同，只是**没写 `flex-wrap`** ⇒ 5 枚子件必须全部落在同一行（y 相同），
    /// 盒高是单行的 ~38（未随内容展开）。这条钉死「缺省行为与改造前逐位一致」在演示页上也成立。
    #[test]
    fn g2_page_degrades_to_single_row_when_wrap_absent() {
        let root = laid_out();
        let mut all = Vec::new();
        flatten(&root, &mut all);

        let box_b = find_block(&all, 100.0, 38.0, 5); // 退化块：5 枚 100x38、未写 flex-wrap
        assert_eq!(box_b.children.len(), 5, "块 B 应有 5 枚子件");
        let first_y = box_b.children[0].y;
        assert!(box_b.children.iter().all(|c| approx(c.y, first_y)),
            "未写 flex-wrap 时 5 件应全在同一行, got y={:?}",
            box_b.children.iter().map(|c| c.y).collect::<Vec<_>>());
        // 单行⇒盒高远低于两行（块 A 两行为 90）：证明 flex-wrap 缺省时内容未撑成多行
        assert!(box_b.height < 70.0, "块 B 不应换行展开, 盒高 {}", box_b.height);
    }

    /// 入口是 launcher **卡片网格**里的一张卡（G2 无脚本定点，不需要品牌栏固定按钮）；
    /// 且不得改动品牌栏那几个写死坐标的入口按钮。
    #[test]
    fn g2_entry_is_a_card_in_the_launcher_grid() {
        let v = global_api::create_view("ui/ac/launcher").expect("view 'ac/launcher' not registered");
        let ui = v.get_ui_content();
        assert_eq!(ui.matches("@click: \"goto_flex_wrap\"").count(), 1, "换行页需要网格卡片入口一处");
        // 品牌栏既有固定入口不得被这次加卡片顶掉坐标
        for pinned in ["goto_layout_parity", "goto_layout_justify", "goto_rail_overlay"] {
            assert!(ui.contains(&format!("@click: \"{pinned}\"")), "品牌栏入口丢失: {pinned}");
        }
    }
}
