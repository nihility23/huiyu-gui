//! 通用透明度 `opacity` 实机演示页（五处同步的 ⑤）。
//!
//! `opacity` **不是控件字段**，而是**渲染层作用域**：声明值折成一个 0..255 的系数，写进进程级唯一
//! 真源（[`widget_trait`] 的 `ALPHA_OWN` 表，键 = DSL 节点 id），后端在 `draw_shape` 里把它**烘焙进
//! 图元色标**。控件对象上不存在 `alpha` 字段，`set_attr("opacity", …)` 对任何组件都是空操作 —— 刻意
//! 如此：控件侧若再接一遍，就会与渲染层的系数**相乘两次**（双暗）。
//!
//! 六个分区对着用户拍板的「**全量覆盖（含内层件独立生效）**」逐条走：
//! 1. **取值形态**：`0.5` / `50%` / `"50%"` / `"0.35"` / `128` / `300`（钳位）/ `-1` / `"abc"`（不可
//!    解析折 255）一把尺排开，同底色块按系数深浅排列即尺正确。
//! 2. **级联**：父 `0.8` 套子 `0.5` ⇒ 子生效 `0.4`；父不写（255）套子 `0.5` ⇒ 与直接 `0.5` 逐位同值
//!    （`blend_alpha` 的 255 双向恒等短路）。
//! 3. **绑定档** `opacity: {{dim}}`：Slider 拖动直接驱动。`opacity` 已在 `is_layout_attr` 表内 ⇒ 终值
//!    经 `substitute_layout_attrs` 烘回组件树；这件在 ScrollView 内 ⇒ 走的是**穿透口**
//!    `set_inner_attr_penetrating`，宿主自己的系数不受影响。
//! 4. **状态机腿**：`VisualState { opacity: 0.25 }` + `VisualStateTransition { property: "opacity" }`
//!    起 400ms 补间。宿主刻意放在 ScrollView **之外** —— 与 ③ 的内层件互为「顶层 vs 内层」对照。
//! 5. **宿主内层件独立生效**：`Tab` 页 / `Badge` 包裹件 / `Splitter` 面板里的内层件各吃**自己的**声明
//!    值，再与宿主已压入的系数相乘（`render_child_in_alpha`）。不存在「只有顶层能隐」的半截语义。
//! 6. **与 `hidden` 的根本区别**：`opacity: 0` 仍占布局、仍可交互（命中测试与焦点判定都不看系数）；
//!    `hidden: true` 不建件、不占位。
//!
//! 系数作用域与四条写入腿的硬判据由**三批金标**常驻钉住 —— 换算尺在 `huiyu-gui-ui/src/tree/locate.rs`、
//! 渲染层作用域在 `huiyu-gui-graphics/src/render.rs`、四条腿在 [`widget_trait`]（名单见文档逐条点名）；
//! 本页只做**覆盖面**校验（各形态真的落进 `.ui`、宿主内层件三类现场都在、回调齐备、根为 VLayout
//! 原地进入/返回）。
//!
//! 文档：[`container.md`] 的「opacity（通用透明度 ·）」一节。
//!
//! [`widget_trait`]: ../../../huiyu-gui-core/src/component/widget/widget_trait.rs
//! [`container.md`]: ../../huiyu-gui/documents/container.md

use tracing::debug;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// opacity 演示视图模型
#[view("ui/ac/opacity.ui")]
pub struct OpacityDemo {
    /// ③ 绑定档系数（0..255 字节档）：驱动 `opacity: {{dim}}`
    pub dim: i32,
    /// ③ 换算尺分档的回显说明（0 / 1 / 字节档 / 255 四种口径）
    pub dim_hint: String,
    /// ④ VisualState 的 `when` 开关：true ⇒ 命中 `dim` 命名态（覆盖 opacity 0.25）
    pub dim_on: bool,
    /// ⑥ `opacity: 0` 那块按钮的实际命中次数（证明透明件仍可交互）
    pub hit_count: i32,
    /// 底部状态回显
    pub status: String,
}

/// 按换算尺口径给 `dim` 一句人话分档说明：`≤ 1` 走分数档、`> 1` 走字节档、越界钳位。
///
/// 这不是页面装饰 —— 它把「`dim` 拖到 1 时为什么反而不透明」这件容易被误读成 bug 的事，
/// 当场写成 `normalize_alpha` 的既定分界（`0.4` 与 `40%` 与 `102` 都是同一个尺）。
fn dim_hint_of(dim: i32) -> String {
    match dim {
        0 => "0 ⇒ 全透明（仍占布局、仍可点）".to_string(),
        1 => "1 ⇒ 落进分数档 ⇒ 等价不透明（换算尺的既定分界，不是抖动）".to_string(),
        255 => "255 ⇒ 不透明（默认态，不登记进表）".to_string(),
        n => format!("字节档：{n}/255 ≈ {:.2}（> 1 一律按 0..255 字节理解）", n as f32 / 255.0),
    }
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl OpacityDemo {
    /// 「← 返回首页」：本页根为 VLayout（非 Window），原地替换回启动中心（不新开窗口）
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 视图创建：给初值（③ 系数 128、④ 基态、⑥ 计数清零）
    async fn on_create(&mut self) {
        debug!("[OpacityDemo] View created");
        self.dim = 128;
        self.dim_hint = dim_hint_of(self.dim);
        self.dim_on = false;
        self.hit_count = 0;
        self.status = "六分区就绪：① 换算尺 ② 级联 ③ 绑定（内层件走穿透口）④ 状态机（顶层件）⑤ 三类宿主内层件 ⑥ opacity:0 仍可点".to_string();
    }

    /// ③ Slider `@input`：逐帧拖动即回写 `dim` ⇒ 收尾重放绑定，走 `set_inner_attr_penetrating` 的
    /// `opacity` 拦截臂。目标件是 ScrollView 内容子树里的**内层件**，故宿主（ScrollView 自身）系数不动。
    #[callback]
    async fn on_dim_input(&mut self, event: &Event) {
        let v = event.value.as_ref().and_then(|x| x.as_f32()).unwrap_or(0.0);
        self.dim = v.round() as i32;
        self.dim = self.dim.clamp(0, 255);
        self.dim_hint = dim_hint_of(self.dim);
        self.status = format!("③ 绑定档 ⇒ opacity: {{{{dim}}}} = {}（{}）；目标在内层，走穿透口、不动宿主", self.dim, self.dim_hint);
    }

    /// ④ 翻转 `dim_on` ⇒ `reconcile_states` 跃变到命名态 `dim`，覆盖块的 opacity 落到同一张表；
    /// 同一条 `VisualStateTransition` 给它起 400ms 补间 ⇒ 淡出连续、不是跳档。
    #[callback]
    async fn toggle_state(&mut self) {
        self.dim_on = !self.dim_on;
        self.status = if self.dim_on {
            "④ 跃变到 VisualState「dim」⇒ 覆盖 opacity: 0.25 + 背景转红，400ms 补间（整条连背景一起淡）".to_string()
        } else {
            "④ 回基态 ⇒ 系数复位为不透明（255 不登记进表），表里不留残账".to_string()
        };
    }

    /// ⑥ 点到那块 `opacity: 0` 的按钮：肉眼看不见，但命中测试不看系数 ⇒ 计数照常涨。
    #[callback]
    async fn click_zero(&mut self) {
        self.hit_count += 1;
        self.status = format!(
            "⑥ opacity: 0 的按钮第 {} 次命中 ⇒ 仍占布局、仍可交互（与 hidden 的根本区别）",
            self.hit_count
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "ui/ac/opacity";

    /// 门禁侧钉子：本页必须真的把各形态 `opacity` 落进 `.ui`、回调齐备；根为 VLayout（原地进入/返回）。
    #[test]
    fn opacity_view_is_registered_and_layout_root() {
        let v = global_api::create_view(PAGE).expect("view 'ac/opacity' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "opacity empty content");
        assert!(!global_api::check_ui_is_window_root(PAGE), "opacity 演示根应为 VLayout（原地导航）");
    }

    /// **覆盖面**判据（对着「全量覆盖（含内层件独立生效）」的拍板逐条数）：
    /// 一把换算尺的每种写法、级联两档、绑定档、状态机腿、三类宿主内层件、以及 `opacity: 0` 与
    /// `hidden` 的对照，都必须逐字出现在页面 DSL 里；四个控制回调都有落点。
    #[test]
    fn g_page_declares_every_opacity_mode() {
        let v = global_api::create_view(PAGE).unwrap();
        let ui = v.get_ui_content();
        // ① 换算尺：分数 / 百分号（裸写与字符串）/ 字符串分数 / 字节 / 越界钳位 / 负数 / 不可解析
        for form in [
            "opacity: 0.5",
            "opacity: 50%",
            "opacity: \"50%\"",
            "opacity: \"0.35\"",
            "opacity: 128",
            "opacity: 300",
            "opacity: -1",
            "opacity: \"abc\"",
        ] {
            assert!(ui.contains(form), "① 缺少取值形态 {form}");
        }
        // ② 级联两档：父 0.8 × 子 0.5，以及父不写套子 0.5
        assert!(ui.contains("opacity: 0.8"), "② 缺少父级 0.8 的级联演示");
        // ③ 绑定档（内层件 ⇒ 穿透口）
        assert!(ui.contains("opacity: {{dim}}"), "③ 缺少绑定档 opacity: {{dim}} 演示");
        // ④ 状态机腿：覆盖块里的 opacity + 给 opacity 起补间的过渡
        assert!(ui.contains("opacity: 0.25"), "④ 缺少 VisualState 覆盖块里的 opacity");
        assert!(
            ui.contains("VisualStateTransition { property: \"opacity\""),
            "④ 缺少针对 opacity 的 VisualStateTransition"
        );
        // ⑤ 三类宿主内层件现场：Tab 页 / Badge 包裹件 / Splitter 面板，各自的件都声明了系数
        assert_eq!(ui.matches("TabPage {").count(), 2, "⑤ 需要两枚 TabPage 现场");
        assert_eq!(ui.matches("Badge {").count(), 2, "⑤ 需要两枚 Badge 包裹件对照");
        assert!(ui.contains("SplitterPanel {"), "⑤ 缺少 Splitter 面板现场");
        for inner in ["opacity: 0.3", "opacity: 0.35", "opacity: 0.4"] {
            assert!(ui.contains(inner), "⑤ 缺少宿主内层件声明 {inner}");
        }
        // ⑥ opacity: 0（仍可点）与 hidden: true（不建件）同页对照
        assert!(ui.contains("opacity: 0 width:"), "⑥ 缺少 opacity: 0 的演示");
        assert!(ui.contains("hidden: true"), "⑥ 缺少 hidden: true 的对照");
        // 控制回调都在页面里有落点
        for h in ["toggle_state", "on_dim_input", "click_zero", "goto_examples_home"] {
            assert!(ui.contains(h), "missing callback {h}");
        }
    }

    /// **真解析**判据：字符串层面 `contains` 只能证明字写了，证明不了词法吃下了它。
    /// 这里把整页喂给框架自己的 `parse_layout`，逐档核对 `opacity` 的**值形态**：
    /// 裸写 `50%` 必须是带 `%` 单位的 Number（不是字符串）、`{{dim}}` 必须是 Interpolation、
    /// `"abc"` 必须是 String —— 这三条一旦与 `component_alpha` 的分支分叉，透明度就会静默不生效。
    /// 同时钉住「声明 `opacity` 的节点数」：注释与文案里的 `opacity:` 不会变成属性，
    /// 所以这个数就是页面里真实生效的透明件数（顶层 1 + VisualState 覆盖 1 + ① 8 + ② 3 + ③ 1 + ⑤ 3 + ⑥ 1）。
    #[test]
    fn g_page_actually_parses_with_every_opacity_attr() {
        use huiyu_gui::huiyu_gui_ui::tree::tokenizer::{parse_layout, AttrValue};

        let v = global_api::create_view(PAGE).unwrap();
        let tree = parse_layout(v.get_ui_content());
        assert_eq!(tree.len(), 1, "页面应有唯一根节点");
        assert_eq!(tree[0].tag, "VLayout", "根应为 VLayout（原地导航，不开新窗）");

        /// 深度优先收集所有声明了 `opacity` 的节点属性值（注释与文案里的 `opacity:` 进不了这里）。
        fn walk(c: &huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component, out: &mut Vec<AttrValue>) {
            if let Some(v) = c.attributes.get("opacity") {
                out.push(v.clone());
            }
            for child in &c.children {
                walk(child, out);
            }
        }
        let mut declared = Vec::new();
        walk(&tree[0], &mut declared);
        assert_eq!(declared.len(), 18, "页面应有 18 处真实生效的 opacity 声明");

        // 三种值形态各就各位（与 locate::component_alpha 的分支一一对应）
        assert!(
            declared.iter().any(|x| matches!(x, AttrValue::Number(_, Some(u)) if u == "%")),
            "裸写 `50%` 应收成带 % 单位的 Number"
        );
        assert!(
            declared.iter().any(|x| matches!(x, AttrValue::Interpolation(f) if f == "dim")),
            "③ 绑定档应收成 Interpolation(\"dim\")"
        );
        assert!(
            declared.iter().any(|x| matches!(x, AttrValue::String(s) if s == "abc")),
            "① 不可解析档应收成字符串、交给换算尺折 255"
        );
    }

    /// 入口是 launcher **GridLayout + Repeater 卡片网格**数据源中的一张卡（统一 @click: "goto_card"）。
    #[test]
    fn opacity_entry_is_a_card_in_the_launcher_grid() {
        let v = global_api::create_view("ui/ac/launcher").expect("view 'ac/launcher' not registered");
        let ui = v.get_ui_content();
        assert!(ui.contains("GridLayout {") && ui.contains("model: {{cards}}"), "启动中心应为 GridLayout + Repeater 网格");
        assert!(ui.contains("@click: \"goto_card\""), "卡片应走统一导航回调");
        assert!(
            crate::view::launcher::CARD_SEEDS.iter().any(|c| c.4 == "ui/ac/opacity"),
            "opacity 页需要网格卡片入口一项"
        );
    }
}
