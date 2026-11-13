//! 主轴分布与 `gravity` 简写演示页（M29·G1c，五处同步的 ⑤）
//!
//! 补齐的是 [`container.md`] 里两组**此前只有无头金标、页面上一个都看不见**的语义：
//! - `justify-content` 六档（G1）——上半区；
//! - `gravity`（≡ `align`）双轴复合简写与它的逐轴回落链（G0）——下半区。
//!
//! **这页刻意做成一把固定的尺子**：上半区每行容器 400px、三枚子件各 100px、无 `space`
//! ⇒ 主轴余量恒为 100px，与 `locate.rs` 的常驻金标
//! [`justify_content_distributes_main_axis_free_space`]（200×400 容器 + 三个 200×100 子件，
//! 余量同样是 100）是**同一道算题**。因此本页的落位数字可以、也必须与那条测试逐位相等——
//! 下面的 `g1c_page_*` 用例就是直接把页面 DSL 喂给 `locate` 来钉这一点，不靠肉眼截图，
//! 也不靠把金标数字抄第二遍（抄来的数字会随页面改版漂掉）。
//!
//! 实机侧有两只分工不同的读数手段（2026-11-11 均实测通过，数字与上面的金标逐位相等）：
//! - `scripts/m29_g1c_log.ps1`：取 `Label::render` 打的**布局盒**，小数位精确，六档 lead/gap 全序可钉；
//! - `scripts/m29_g1c_census.ps1`：像素普查，负责日志里根本没有的**宿主绝对框**——框架只有
//!   `Label::render` / `Button::render` 两类日志，BoxLayout 不打日志，所以 gravity 的 dy 只能靠普查
//!   （实测宿主 200×40 在 x=266、y=335/381/427/473/519/565，六个偏移恰为下表六对数字）。
//!   普查坐标带 1 **logical** px 截断（`label.rs:355` 把绘制矩形按 `self.x as i32` 取整后才乘 DPI），
//!   故 space-around 行普查读到 134.0/133.0 而非 133.333——判布局一律以日志为准。
//!
//! 入口在 launcher **品牌栏**（固定位，中心 logical 774,44），不是卡片网格里那张同名卡片：网格在
//! ScrollView 内，第 4 行默认视口外根本不渲染，脚本点它会落到别的页面（实测踩过）。
//!
//! 下半区六个用例逐个对应文档表格的一行：组合值裸写 `left|bottom`（M29·G7 起生效）、单轴值
//! 只钉一轴、两轴都定的 `center`、连字符写法 `center-horizontal`、容器简写作默认被子件简写覆盖、
//! 子件显式 `h-align` 压过简写而另一轴仍走简写。`|` 组合值的**裸写与引号写等价**（两者都真把两轴钉到位、
//! 逐位一致），由常驻 `composite_gravity_value_bare_form_takes_effect` 钉住；本页首个用例即用**裸写**
//! 形态（G7 前那会是不生效的误导示范，现已放开）。
//!
//! [`container.md`]: ../../huiyu-gui/documents/container.md
//! [`justify_content_distributes_main_axis_free_space`]: ../../huiyu-gui-ui/src/tree/locate.rs

use huiyu_gui::core::common::global_api;
use huiyu_gui::huiyu_gui_macros::view;

/// 主轴分布与 gravity 简写视图模型（全部走 DSL 静态值，无需绑定字段）
#[view("ui/ac/layout_justify.ui")]
pub struct LayoutJustify;

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl LayoutJustify {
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

    /// 页面尺寸与启动中心声明的窗口一致（1080×720 logical），使无头落位可直接与实机读数对照。
    const PAGE: &str = "ui/ac/layout_justify";

    /// 取页面 DSL，包一层 Window 后跑真实布局管线，返回根布局结果。
    fn laid_out() -> LayoutResult {
        let v = global_api::create_view(PAGE).expect("view 'ac/layout_justify' not registered");
        let ui = v.get_ui_content();
        let dsl = format!("Window {{ width: 1080 height: 720 {ui} }}");
        let comps = parse_layout(&dsl);
        let mut roots = locate(&comps);
        assert_eq!(roots.len(), 1, "合成 Window 根应只有一个布局结果");
        roots.remove(0)
    }

    /// 深度优先收集子树（含自身）——页面上元素很多，按尺寸筛比按树上标量下标稳。
    fn flatten<'a>(node: &'a LayoutResult, out: &mut Vec<&'a LayoutResult>) {
        out.push(node);
        for c in &node.children {
            flatten(c, out);
        }
    }

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.05
    }

    #[test]
    fn layout_justify_view_is_registered_and_layout_root() {
        let v = global_api::create_view(PAGE).expect("view 'ac/layout_justify' not registered");
        assert!(!v.get_ui_content().trim().is_empty(), "layout_justify empty content");
        // 根为 VLayout ⇒ 非 Window 根，原地导航（与 layout_parity 同口径）
        assert!(!global_api::check_ui_is_window_root(PAGE));
    }

    /// 五处同步 ⑤ 的**覆盖面**判据：六档分布 + 六例简写必须逐个真的出现在页面里，
    /// 少一档就是「演示页只演示了一半」。取值形态也钉住（`end`/`center` 裸写、
    /// 连字符裸写、`|` 组合值裸写与引号写各示范一处），因为语法形态正是这页要自证的东西。
    #[test]
    fn g1c_page_declares_every_delivered_semantics() {
        let v = global_api::create_view(PAGE).unwrap();
        let ui = v.get_ui_content();
        for form in [
            "justify-content: end",
            "justify-content: center",
            "justify-content: \"space-between\"",
            "justify-content: \"space-around\"",
            "justify-content: \"space-evenly\"",
            "gravity: right|bottom",
            "gravity: bottom",
            "gravity: center",
            "gravity: center-horizontal",
            "gravity: \"left|top\"",
            "h-align: left",
        ] {
            assert!(ui.contains(form), "页面缺少声明: {form}");
        }
        // 尺子本身：容器 400 + 三枚 100 的子件 ⇒ 余量恒 100，与无头金标同一道算题
        assert!(ui.contains("width: 400px height: 30px space: 0px"), "缺少 400px 尺子容器");
        assert_eq!(ui.matches("width: 100px height: 30px").count(), 18, "六行 × 三枚 100px 子件");
        assert_eq!(ui.matches("width: 60px height: 24px").count(), 6, "六例 gravity 子件");
    }

    /// 读数脚本的入口必须是**固定位**（品牌栏），不能只靠网格里那张同名卡片：卡片在 ScrollView
    /// 第 4 行，默认视口外根本不渲染（实测品牌栏下方只出 3 行 × 5 列 Button::render），
    /// 脚本按「最后一行」点它会静默点到别的页面——这正是本版先踩过的坑。
    /// 故这里钉死：品牌栏 + 网格各一个入口，且品牌栏那个声明在 ScrollView **之外**。
    #[test]
    fn g1c_entry_is_pinned_in_the_non_scrolling_brand_bar() {
        let v = global_api::create_view("ui/ac/launcher").expect("view 'ac/launcher' not registered");
        let ui = v.get_ui_content();
        assert_eq!(
            ui.matches("@click: \"goto_layout_justify\"").count(),
            2,
            "G1c 页需要品牌栏固定入口与网格卡片入口各一处"
        );
        let grid = ui.find("ScrollView {").expect("launcher card grid must live in a ScrollView");
        let entry = ui.find("@click: \"goto_layout_justify\"").expect("missing goto_layout_justify entry");
        assert!(entry < grid, "品牌栏入口必须声明在 ScrollView 之前，否则它自己也跟着滚动，固定位不成立");
        // 「布局口径对比」入口必须仍在最右（右缘贴 padding-right ⇒ 中心 956,44），
        // 因为 scripts/verify_layout_parity.ps1 写死了那个点。插在它前面才不动它。
        let parity = ui.find("@click: \"goto_layout_parity\"").expect("missing goto_layout_parity entry");
        assert!(entry < parity, "G1c 入口必须插在 parity 入口之前，否则 parity 的固定坐标会漂移");
    }

    /// **金标数字逐位对齐**（判据 2 的实机镜像）：六行的相邻间距与首件前置余量。
    ///
    /// 行序按 y 递增即 DSL 声明序：start / end / center / space-between / space-around /
    /// space-evenly。容器左缘取「第一行的首件 x」（六行容器几何完全相同），
    /// 因此这里比的是纯相对量，不含任何页面绝对坐标假设。
    #[test]
    fn g1c_page_reproduces_the_headless_justify_gold_numbers() {
        let root = laid_out();
        let mut all = Vec::new();
        flatten(&root, &mut all);

        let mut cells: Vec<(&LayoutResult, &LayoutResult)> = all
            .iter()
            .filter(|n| approx(n.width, 100.0) && approx(n.height, 30.0))
            .map(|n| (*n, *n))
            .collect();
        assert_eq!(cells.len(), 18, "应普查到 6 行 × 3 枚尺子子件");
        cells.sort_by(|a, b| a.0.y.partial_cmp(&b.0.y).unwrap().then(a.1.x.partial_cmp(&b.1.x).unwrap()));

        // 分组：每 3 枚一行（同行 y 相同），行内按 x 排序
        let mut rows: Vec<Vec<f32>> = Vec::new();
        let mut i = 0usize;
        while i < cells.len() {
            let y = cells[i].0.y;
            let mut row: Vec<f32> = Vec::new();
            while i < cells.len() && approx(cells[i].0.y, y) {
                row.push(cells[i].1.x);
                i += 1;
            }
            row.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert_eq!(row.len(), 3, "每行应有三枚子件，实际 {row:?}");
            rows.push(row);
        }
        assert_eq!(rows.len(), 6, "应恰好分成六行: {rows:?}");

        let origin = rows[0][0]; // start 行不位移 ⇒ 其首件 x 即容器左缘
        let leads: Vec<f32> = rows.iter().map(|r| r[0] - origin).collect();
        let gaps: Vec<f32> = rows.iter().map(|r| r[1] - r[0]).collect();

        // 前置余量：start 0 / end 100 / center 50 / between 0 / around 100/3/2 / evenly 25
        for (name, got, want) in [
            ("start", leads[0], 0.0),
            ("end", leads[1], 100.0),
            ("center", leads[2], 50.0),
            ("space-between", leads[3], 0.0),
            ("space-around", leads[4], 100.0 / 3.0 / 2.0),
            ("space-evenly", leads[5], 25.0),
        ] {
            assert!(approx(got, want), "{name} 首件前置余量应 {want}, got {got}（全部 {leads:?}）");
        }
        // 相邻间距：前三档维持既有顺序流 100，后三档按缝宽 50 / 33.33 / 25 追加
        for (name, got, want) in [
            ("start", gaps[0], 100.0),
            ("end", gaps[1], 100.0),
            ("center", gaps[2], 100.0),
            ("space-between", gaps[3], 150.0),
            ("space-around", gaps[4], 100.0 + 100.0 / 3.0),
            ("space-evenly", gaps[5], 125.0),
        ] {
            assert!(approx(got, want), "{name} 相邻间距应 {want}, got {got}（全部 {gaps:?}）");
        }
        // 末件右缘：space-between 必须贴容器右缘（首末贴边是这个档的唯一签名）
        let right_edge = origin + 400.0;
        assert!(approx(rows[3][2] + 100.0, right_edge),
            "space-between 末件应贴容器右缘: got {} want {}", rows[3][2] + 100.0, right_edge);
    }

    /// **回落链逐位对齐**（判据 2 的 gravity 镜像）：每个 BoxLayout 宿主给出子件相对落位。
    ///
    /// 宿主框 200×40、子件 60×24 ⇒
    ///   ① `"right|bottom"` → (140, 16) 组合值两轴各定其一
    ///   ② `bottom`         → (0, 16)   只钉垂直轴，水平轴回落容器默认 left
    ///   ③ `center`         → (70, 8)   两轴都定
    ///   ④ `center-horizontal` → (70, 0) 连字符 ≡ center_horizontal，垂直轴回落 top
    ///   ⑤ 宿主 `"right|center"` + 子件 `"left|top"` → (0, 0) 子件简写压过容器简写
    ///   ⑥ 宿主 `center` + 子件 `"right|bottom" h-align: left` → (0, 16) 显式只管一轴
    /// 宿主按 y 升序即 DSL 声明序，故下表顺序与页面自上而下一一对应。
    #[test]
    fn g1c_page_places_gravity_cells_per_the_fallback_chain() {
        let root = laid_out();
        let mut all = Vec::new();
        flatten(&root, &mut all);

        let mut hosts: Vec<&&LayoutResult> = all
            .iter()
            .filter(|n| approx(n.width, 200.0) && approx(n.height, 40.0))
            .collect();
        assert_eq!(hosts.len(), 6, "应普查到六个 gravity 宿主框");
        hosts.sort_by(|a, b| a.y.partial_cmp(&b.y).unwrap());

        let expected: [(f32, f32); 6] = [
            (140.0, 16.0),
            (0.0, 16.0),
            (70.0, 8.0),
            (70.0, 0.0),
            (0.0, 0.0),
            (0.0, 16.0),
        ];
        let names = ["\"right|bottom\"", "bottom", "center", "center-horizontal", "子件简写覆盖容器", "显式 h-align 压一轴"];

        for ((host, want), name) in hosts.iter().zip(expected).zip(names) {
            assert_eq!(host.children.len(), 1, "{name} 宿主应只含一枚子件");
            let cell = &host.children[0];
            assert!(approx(cell.width, 60.0) && approx(cell.height, 24.0),
                "{name} 子件尺子应为 60x24, got {}x{}", cell.width, cell.height);
            let (dx, dy) = (cell.x - host.x, cell.y - host.y);
            assert!(approx(dx, want.0) && approx(dy, want.1),
                "{name} 落位应 ({}, {}), got ({dx}, {dy})", want.0, want.1);
        }
    }
}
