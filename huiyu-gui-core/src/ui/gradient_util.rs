//! 渐变解析共享模块
//!
//! 把 CSS 风格 `linear-gradient(...)` 字符串解析为「几何无关」的方向 + 色标描述，
//! 并进一步转成后端可用的 [`ColorStyle::Gradient`]。端点由渲染后端按图形包围盒计算
//! （见 `huiyu-gui-render-tiny-skia` 的 `paint_for`/`gradient_shader`），故这里只需给出
//! 方向向量与已排序色标，无需各组件自算坐标。
//!
//! DSL 约束：`linear-gradient(...)` 在 `.ui` 中**必须整体加双引号**，因词法器把 `,`/`;`
//! 视为分隔符且不识别括号；加引号后作为单个字符串值传入本模块解析。

use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::gradient::Gradient;

use crate::ui::builder::parse_color;

/// 单个色标：颜色及其在渐变轴上的位置（0.0~1.0）。
#[derive(Clone, Debug)]
pub struct GradientStop {
    pub color: Color,
    pub pos: f32,
}

/// 线性渐变描述：方向向量（图像坐标，x 右 / y 下）+ 已按位置升序的色标。
#[derive(Clone, Debug)]
pub struct GradientDescriptor {
    pub dir: (f32, f32),
    pub stops: Vec<GradientStop>,
}

/// 判断字符串是否为渐变（不区分大小写，允许两端空白）。
pub fn is_gradient_str(s: &str) -> bool {
    s.trim().to_lowercase().starts_with("linear-gradient(")
}

/// 把方向描述转成图像坐标单位向量；无法识别返回 None。
/// 支持 `to <side>`（8 向）与 CSS 角度（`0deg` 指向正上、顺时针增大）。
fn dir_to_vector(desc: &str) -> Option<(f32, f32)> {
    let t = desc.trim().to_lowercase();
    if let Some(rest) = t.strip_suffix("deg") {
        if let Ok(d) = rest.trim().parse::<f32>() {
            let r = d.to_radians();
            return Some((r.sin(), -r.cos()));
        }
        return None;
    }
    match t.as_str() {
        "to right" => Some((1.0, 0.0)),
        "to left" => Some((-1.0, 0.0)),
        "to bottom" => Some((0.0, 1.0)),
        "to top" => Some((0.0, -1.0)),
        "to bottom right" | "to right bottom" => Some((1.0, 1.0)),
        "to top right" | "to right top" => Some((1.0, -1.0)),
        "to bottom left" | "to left bottom" => Some((-1.0, 1.0)),
        "to top left" | "to left top" => Some((-1.0, -1.0)),
        _ => None,
    }
}

/// 解析 `linear-gradient(dir, colorA [pos], colorB [pos], ...)`。
/// 约定：颜色只支持 `#rrggbb`/`#rrggbbaa`/命名色（不含逗号），故可安全按 `,` 分割。
/// 首段若能被识别为颜色 → 视为缺省方向（默认 `to bottom`）；否则作为方向描述消费掉。
/// 少于两个色标无法构成渐变，返回 None。
pub fn parse_linear_gradient(s: &str) -> Option<GradientDescriptor> {
    let inner = s.trim();
    let low = inner.to_lowercase();
    if !low.starts_with("linear-gradient(") || !inner.ends_with(')') {
        return None;
    }
    let body = &inner["linear-gradient(".len()..inner.len() - 1];
    let parts: Vec<&str> = body.split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }

    // 判定首段是方向还是颜色
    let (dir, stop_parts): ((f32, f32), &[&str]) = if parse_color(parts[0]).is_some() {
        ((0.0, 1.0), &parts[..])
    } else {
        let dv = dir_to_vector(parts[0]).unwrap_or((0.0, 1.0));
        (dv, &parts[1..])
    };

    if stop_parts.len() < 2 {
        // 少于两个色标无法构成渐变
        return None;
    }

    let n = stop_parts.len();
    let mut stops: Vec<GradientStop> = Vec::with_capacity(n);
    for (i, sp) in stop_parts.iter().enumerate() {
        // sp 形如 "#409EFF" 或 "#409EFF 20%"
        let (colstr, explicit_pos) = if let Some(space_idx) = sp.find(' ') {
            let (a, b) = sp.split_at(space_idx);
            let pt = b.trim().trim_end_matches('%');
            let pos = pt.parse::<f32>().ok().map(|p| p / 100.0);
            (a.trim(), pos)
        } else {
            (*sp, None)
        };
        let color = parse_color(colstr)?;
        let pos = explicit_pos.unwrap_or(if n == 1 { 0.0 } else { i as f32 / (n as f32 - 1.0) });
        stops.push(GradientStop { color, pos });
    }
    stops.sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap_or(std::cmp::Ordering::Equal));

    Some(GradientDescriptor { dir, stops })
}

/// 把颜色/渐变串解析为 [`ColorStyle`]：
/// - 渐变串（`linear-gradient(...)`）→ `ColorStyle::Gradient`；
/// - 纯色串 → `ColorStyle::Color`；
/// - 无法识别 → `None`（由调用方自行兜底，便于工厂区分「未设置」与「已设置」）。
pub fn parse_color_style(s: &str) -> Option<ColorStyle> {
    if is_gradient_str(s) {
        if let Some(desc) = parse_linear_gradient(s) {
            let stops: Vec<(Color, f32)> = desc.stops.iter().map(|st| (st.color, st.pos)).collect();
            return Some(ColorStyle::Gradient(Gradient::linear(desc.dir, &stops)));
        }
    }
    if let Some(c) = parse_color(s) {
        return Some(ColorStyle::Color(c));
    }
    None
}

/// 把可选的颜色字符串解析成后端可用的 [`ColorStyle`]：
/// - 渐变串（`linear-gradient(...)`）→ `ColorStyle::Gradient`，携带方向 + 色标；
/// - 纯色串 → `ColorStyle::Color`；
/// - `None` 或无法解析 → 回退到 `fallback` 纯色。
///
/// 各组件的 `background-color`/`border-color` 统一走此入口，从而同时支持纯色与渐变。
pub fn resolve_paint(s: Option<&String>, fallback: Color) -> ColorStyle {
    if let Some(s) = s {
        if let Some(cs) = parse_color_style(s) {
            return cs;
        }
    }
    ColorStyle::Color(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gradient_to_right_two_stops() {
        let g = parse_linear_gradient("linear-gradient(to right, #ff0000, #0000ff)").unwrap();
        assert_eq!(g.dir, (1.0, 0.0));
        assert_eq!(g.stops.len(), 2);
        assert_eq!(g.stops[0].pos, 0.0);
        assert_eq!(g.stops[1].pos, 1.0);
        assert_eq!(g.stops[0].color, Color::rgb(255, 0, 0));
        assert_eq!(g.stops[1].color, Color::rgb(0, 0, 255));
    }

    #[test]
    fn parse_gradient_default_direction_when_first_is_color() {
        let g = parse_linear_gradient("linear-gradient(#ff0000, #00ff00, #0000ff)").unwrap();
        // 首段为颜色 → 缺省方向 to bottom
        assert_eq!(g.dir, (0.0, 1.0));
        assert_eq!(g.stops.len(), 3);
        // 均分位置 0 / 0.5 / 1
        assert!((g.stops[1].pos - 0.5).abs() < 1e-6);
    }

    #[test]
    fn parse_gradient_explicit_positions_sorted() {
        let g = parse_linear_gradient("linear-gradient(to top, #ff0000 70%, #0000ff 10%)").unwrap();
        assert_eq!(g.dir, (0.0, -1.0));
        // 应按 pos 升序排列
        assert!(g.stops[0].pos < g.stops[1].pos);
        assert!((g.stops[0].pos - 0.1).abs() < 1e-6);
        assert!((g.stops[1].pos - 0.7).abs() < 1e-6);
    }

    #[test]
    fn parse_gradient_angle() {
        let g = parse_linear_gradient("linear-gradient(135deg, #30cfd0, #330867)").unwrap();
        // 135deg 方向向量应在右下象限（x>0, y>0）
        assert!(g.dir.0 > 0.0);
        assert!(g.dir.1 > 0.0);
    }

    #[test]
    fn parse_gradient_rejects_single_stop() {
        assert!(parse_linear_gradient("linear-gradient(to right, #ff0000)").is_none());
    }

    #[test]
    fn is_gradient_str_detects_case_and_spaces() {
        assert!(is_gradient_str("  linear-gradient(to right, #fff, #000) "));
        assert!(is_gradient_str("LINEAR-GRADIENT(to bottom, #fff, #000)"));
        assert!(!is_gradient_str("#409EFF"));
    }

    #[test]
    fn resolve_paint_gradient_yields_color_style_gradient() {
        let s = Some("linear-gradient(to right, #ff0000, #0000ff)".to_string());
        match resolve_paint(s.as_ref(), Color::rgb(1, 2, 3)) {
            ColorStyle::Gradient(g) => {
                assert_eq!(g.dir, (1.0, 0.0));
                assert_eq!(g.colors.len(), 2);
                assert_eq!(g.colors[0], Color::rgb(255, 0, 0));
            }
            other => panic!("expected Gradient, got {:?}", other),
        }
    }

    #[test]
    fn resolve_paint_solid_and_fallback() {
        let solid = Some("#ff0000".to_string());
        match resolve_paint(solid.as_ref(), Color::rgb(9, 9, 9)) {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(255, 0, 0)),
            other => panic!("expected Color, got {:?}", other),
        }
        // None → fallback 纯色
        match resolve_paint(None, Color::rgb(10, 20, 30)) {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(10, 20, 30)),
            other => panic!("expected Color fallback, got {:?}", other),
        }
        // 非法渐变串（单色标）→ 按纯色解析失败 → fallback
        let bad = Some("linear-gradient(to right, #ff0000)".to_string());
        match resolve_paint(bad.as_ref(), Color::rgb(7, 7, 7)) {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(7, 7, 7)),
            other => panic!("expected Color fallback, got {:?}", other),
        }
    }
}
