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
//! - hidden 子件：不占位、不占 gap（级联）。

use huiyu_gui_ui::tree::locate::{get_padding, is_hidden_component};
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

    /// gap 只在可见子件之间插入：hidden 既不占位也不占 gap。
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
