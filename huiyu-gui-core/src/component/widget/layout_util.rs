//! 自绘容器的模板布局公共口径。
//!
//! List / Tree / Table / Tab / ScrollView / Dialog / Drawer / FloatLayout / Splitter
//! 的子件由宿主自行创建并落位，不经过 `huiyu-gui-ui` 的主布局引擎
//! （`locate.rs::calculate_children_layout`）。历史上这些容器各写一份累加逻辑，
//! `padding` 只认简写、`space` 按含 hidden 的子件数算，导致同一份 .ui 声明在顶层
//! 容器里生效、在行模板/页模板里静默失效。此处收敛为单一实现：
//!
//! - 内边距：`padding-left/top/right/bottom` 优先，回落 `padding` 简写（与主引擎同源）；
//! - 间距：只在**相邻可见**子件之间插入，共 `n - 1` 个 gap；
//! - hidden 子件：不占位、不占 gap（级联）；
//! - 尺寸：显式像素 > `wrap_content` 内容测量（[`size_or`]，与主引擎 `get_dimension` 同源）
//!   > 宿主兜底，三者不可混为一谈；
//! - 对齐：交叉轴 `h-align`/`v-align`/`gravity` 与主轴 `justify-content` **转调主引擎同一出口**
//!   （[`h_shift`] / [`v_shift`] / [`justify`]，M29·G1b）——本模块不建第二份方位词表。

use huiyu_gui_ui::tree::locate::{
    child_h_align, child_v_align, content_size_with_width, effective_h_align, get_padding,
    h_align_shift, is_hidden_component, justify_lead_gap, justify_mode, v_align_shift,
};
use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

/// 读取像素属性：`px` / `dp` / `pt` / `hx` 换算与各容器原 `get_attr_px` 一致。
pub(crate) fn attr_px(c: &Component, key: &str) -> Option<f32> {
    c.attributes.get(key).and_then(|v| match v {
        AttrValue::Number(n, unit) => Some(match unit.as_deref() {
            Some("hx") => *n,
            Some("dp") => n * 96.0 / 160.0,
            Some("pt") => n * 96.0 / 72.0,
            Some("px") => *n,
            _ => *n,
        }),
        _ => None,
    })
}

/// 子件落位尺寸：显式像素 > `wrap_content` 的内容自然尺寸 > 调用方兜底值。
///
/// 自绘容器不经过主布局引擎，历史上写成 `attr_px(c, "width").unwrap_or(80.0)`：那会把
/// `width: wrap_content` 当成「没写宽度」落到魔法缺省，于是文字类组件（Label / Button /
/// 内联文字 Switch …）在 ScrollView、Tab、Table 等容器内被压成 80×40，胶囊与文字被截断、
/// 兄弟件叠在一起。本函数只接管**显式声明的** `wrap_content`（口径与主引擎 `get_dimension`
/// 同源），未写属性时仍沿用各容器原有兜底，行为零回归。
pub(crate) fn size_or(c: &Component, key: &str, fallback: f32) -> f32 {
    attr_px(c, key).or_else(|| wrap_size(c, key)).unwrap_or(fallback)
}

/// 显式声明了 `wrap_content` 时的内容自然尺寸；其它取值（像素 / match_parent / 未写）返回 `None`。
///
/// 无可用宽度上下文的版本（多行 Label 高度会因取不到宽度回退单行）——仅在调用方本就无从得知
/// 落位宽度时使用。若手头有子件的实际落位宽度，应改调 [`wrap_size_w`] 传入，以免滚动容器内的
/// `width: match_parent` 多行 Label 被按单行测量、渲染时软换行溢出。
pub(crate) fn wrap_size(c: &Component, key: &str) -> Option<f32> {
    wrap_size_w(c, key, 0.0)
}

/// [`wrap_size`] 的带宽度上下文版本：`available_width` 为子件在容器内的实际落位宽度，
/// 用于多行 Label 按宽度估算行数（与主布局 `get_dimension` 传 available_width 同源）。
pub(crate) fn wrap_size_w(c: &Component, key: &str, available_width: f32) -> Option<f32> {
    if matches!(c.attributes.get(key), Some(AttrValue::WrapContent)) {
        Some(content_size_with_width(c, if key == "height" { "height" } else { "width" }, available_width))
    } else {
        None
    }
}

/// 读取权重（`weight: N`）；`width: 0px weight: 1` 的写法走这里。
pub(crate) fn attr_weight(c: &Component, key: &str) -> Option<f32> {
    c.attributes.get(key).and_then(|v| match v {
        AttrValue::Weight(n) => Some(*n as f32),
        _ => None,
    })
}

/// `width: match_parent` / `height: match_parent` 判定。
pub(crate) fn is_match_parent(c: &Component, key: &str) -> bool {
    matches!(c.attributes.get(key), Some(AttrValue::MatchParent))
}

/// hidden 子件（含级联）判定：与主布局引擎同源。
pub(crate) fn is_hidden(c: &Component) -> bool {
    is_hidden_component(c)
}

/// 四边内边距 `(left, top, right, bottom)`，与主引擎 `locate.rs::get_padding` 同源。
pub(crate) fn padding(c: &Component) -> (f32, f32, f32, f32) {
    get_padding(c)
}

/// 可见子件（hidden 级联跳过），保持原有相对顺序。
pub(crate) fn visible_children(c: &Component) -> Vec<&Component> {
    visible_slice(&c.children)
}

/// 同上，接受已取出的子件切片（宿主把子件另存为 `&[Component]` 时用，如 Dialog/Drawer）。
pub(crate) fn visible_slice(kids: &[Component]) -> Vec<&Component> {
    kids.iter().filter(|ch| !is_hidden_component(ch)).collect()
}

/// 相邻可见子件之间的间距合计：`space * (n - 1)`，`n <= 1` 时为 0。
///
/// 必须一次预留、不能逐个子件累加：后者会把弹性（weight / match_parent）子件两侧的
/// gap 也算进可分配空间，行内容比容器宽出一截。
pub(crate) fn gap_total(space: f32, visible_count: usize) -> f32 {
    if visible_count > 1 {
        space * (visible_count as f32 - 1.0)
    } else {
        0.0
    }
}

// ========== 交叉轴对齐与主轴分布（M29·G1b） ==========
//
// 这一族的**词表、回落链与算式全在 `huiyu-gui-ui` 的 `locate.rs`**（`gravity_pair` /
// `effective_h_align` / `effective_v_align` / `h_align_shift` / `v_align_shift` /
// `justify_lead_gap`）。本模块只做**参数形态适配**的薄转发：自绘容器历史上各写一份
// `attributes.get("h-align")`，正是 M29·G0 立门禁要堵的「登记了但没人读 / 各读各的」形态。
// 新增容器需要对齐时调这里，**不要**再解析一次属性值。

/// 子件在**容器交叉轴（水平）**上的有效落点位移：`(可用宽, 子件宽)` 折成偏移量。
///
/// 回落链「子件显式 `h-align` > 子件 `gravity`/`align` 简写 > 容器显式 > 容器简写 >
/// `fallback`」由 [`child_h_align`] 定死；`fallback` 传 `"left"` 即与主引擎缺省一致。
/// 子件不比可用宽窄时恒返 `0.0` ⇒ 未写对齐属性的既有页面逐位不变。
pub(crate) fn h_shift(child: &Component, container: &Component, fallback: &str, area_width: f32, child_width: f32) -> f32 {
    h_align_shift(&child_h_align(child, container, fallback), area_width - child_width)
}

/// [`h_shift`] 的垂直轴版本（末侧关键字 `bottom`，`fallback` 通常传 `"top"`）。
pub(crate) fn v_shift(child: &Component, container: &Component, fallback: &str, area_height: f32, child_height: f32) -> f32 {
    v_align_shift(&child_v_align(child, container, fallback), area_height - child_height)
}

/// 叶子件**自身**声明的水平文本对齐取值（子件显式 `h-align` > 子件简写 > `fallback`）。
///
/// 与 [`h_shift`] 的差别是**刻意**的：容器的对齐决定「件落在盒子的哪一侧」，不该顺带决定
/// 「件内的字怎么排」——`Label` / `Button` 一类叶子的文字对齐只看自己的声明，缺省 `left`
/// （与 `create_widget` 里 Label 工厂臂的既有口径一致）。
pub(crate) fn self_h_align(component: &Component, fallback: &str) -> String {
    effective_h_align(component, fallback)
}

/// 主轴剩余空间分布：返回 `(首件前置余量, 相邻件之间追加的余量)`，第 k 件位移 = `lead + gap×k`。
///
/// `has_weight` 是**互斥开关**：主引擎 G1 定下「主轴方向存在 `weight` 子件时不再分布」（余量
/// 已被权重吃满，再分布等于双重分配）。把这条判据收进参数而不是让八个容器各自记得，
/// 是为了让「漏了互斥」变成编译不过，而不是又一场静默错乱。
/// `justify-content` 未声明或为 `start` ⇒ `(0, 0)` ⇒ 既有落位逐位不变。
pub(crate) fn justify(container: &Component, slack: f32, flow_count: usize, has_weight: bool) -> (f32, f32) {
    if has_weight {
        return (0.0, 0.0);
    }
    justify_lead_gap(&justify_mode(container), slack, flow_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn comp(tag: &str) -> Component {
        Component::new(tag.to_string())
    }

    fn num(c: &mut Component, key: &str, v: f32) {
        c.attributes.insert(key.to_string(), AttrValue::Number(v, Some("px".to_string())));
    }

    /// 四边声明的优先级高于简写；只声明简写时四边同值。
    #[test]
    fn padding_prefers_sides_over_shorthand() {
        let mut c = comp("VLayout");
        num(&mut c, "padding-left", 16.0);
        num(&mut c, "padding-right", 4.0);
        assert_eq!(padding(&c), (16.0, 0.0, 4.0, 0.0), "四边声明优先，未声明的边为 0");

        let mut shorthand = comp("VLayout");
        num(&mut shorthand, "padding", 12.0);
        assert_eq!(padding(&shorthand), (12.0, 12.0, 12.0, 12.0));
    }

    /// dp 单位按 96/160 折算，与各容器原 `get_attr_px` 一致。
    #[test]
    fn attr_px_converts_units() {
        let mut c = comp("Label");
        c.attributes.insert("width".to_string(), AttrValue::Number(16.0, Some("dp".to_string())));
        c.attributes.insert("height".to_string(), AttrValue::Weight(1));
        assert_eq!(attr_px(&c, "width"), Some(9.6));
        assert_eq!(attr_px(&c, "height"), None, "Weight 不是像素值");
        assert_eq!(attr_weight(&c, "height"), Some(1.0));
    }

    /// 容器内的 `wrap_content` 必须由内容测量接管（内联文字 Switch 的胶囊盒按文字撑开），
    /// 而「未写该属性」仍落到调用方兜底值——否则所有历史声明的落位几何都会被改写。
    #[test]
    fn size_or_measures_wrap_content_but_keeps_legacy_fallback_when_absent() {
        let mut c = comp("Switch");
        c.attributes.insert("inline-text".to_string(), AttrValue::Bool(true));
        c.attributes.insert("active-text".to_string(), AttrValue::String("完整展示多个内容".to_string()));
        c.attributes.insert("width".to_string(), AttrValue::WrapContent);
        c.attributes.insert("height".to_string(), AttrValue::WrapContent);
        assert!(size_or(&c, "width", 80.0) > 150.0, "wrap_content 必须按文字撑开, got {}", size_or(&c, "width", 80.0));
        assert!((size_or(&c, "height", 40.0) - 22.0).abs() < 0.5, "盒高应为胶囊高 14+8");

        // 未写该属性：保持调用方兜底，不被内容测量接管（零回归）。
        let bare = comp("Switch");
        assert_eq!(size_or(&bare, "width", 80.0), 80.0);
        // 显式像素优先于一切。
        let mut fixed = comp("Switch");
        num(&mut fixed, "width", 76.0);
        assert_eq!(size_or(&fixed, "width", 80.0), 76.0);
    }

    /// gap 只在可见子件之间插入：hidden 子件不占位也不占 gap。
    #[test]
    fn gap_and_visible_children_skip_hidden() {
        let mut c = comp("VLayout");
        num(&mut c, "space", 10.0);

        let mut a = comp("Label");
        a.attributes.insert("hidden".to_string(), AttrValue::Bool(true));
        c.children.push(a);
        c.children.push(comp("Label"));
        c.children.push(comp("Label"));

        assert_eq!(visible_children(&c).len(), 2, "hidden 子件不参与布局");
        assert_eq!(gap_total(10.0, visible_children(&c).len()), 10.0, "两个可见子件 = 1 个 gap");
        assert_eq!(gap_total(10.0, 0), 0.0);
        assert_eq!(gap_total(10.0, 1), 0.0);
    }
}
