//! 画笔（纯色 / 线性渐变）构造。
//!
//! 与 tiny-skia 后端的 `paint_for` / `build_linear_stops` / `linear_endpoints` 逐条对齐：
//! 色标位置的口径、渐变端点的几何、退化方向与空色标的处理全部照搬，保证同一份 UI 在两个
//! 后端得到同一张图。
//!
//! 关键空间约定：vello 的渐变端点定义在**画笔空间**——渲染时由
//! `effective_paint_transform` 的逆变换把它折回路径空间。本后端始终把
//! `paint_transform` 保持为单位阵（图像除外），故这里传入的 `bounds` 就是路径自身的
//! 逻辑坐标包围盒，与 tiny-skia 的「shader 不加额外变换、由 fill_path 统一施加」同义。

use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::gradient::Gradient;
use vello_cpu::kurbo::{Point, Rect as KurboRect};
use vello_cpu::peniko::color::DynamicColor;
use vello_cpu::peniko::{Color as VelloColor, ColorStop, Gradient as VelloGradient};
use vello_cpu::PaintType;

/// 框架颜色（0-255 非预乘）→ vello 的 `AlphaColor<Srgb>`（0.0-1.0 非预乘）。
pub(crate) fn to_vello_color(color: &Color) -> VelloColor {
    VelloColor::new([
        color.red as f32 / 255.0,
        color.green as f32 / 255.0,
        color.blue as f32 / 255.0,
        color.alpha as f32 / 255.0,
    ])
}

/// 纯色画笔。文本、图像着色等只需要纯色的路径用它，省掉一次 `ColorStyle` 匹配。
pub(crate) fn solid_paint(color: &Color) -> PaintType {
    PaintType::Solid(to_vello_color(color))
}

/// 按颜色样式与路径包围盒构造画笔；`None` 表示渐变退化到无法绘制（无有效色标），
/// 调用方应跳过绘制而非回退黑色。
pub(crate) fn paint_for(color_style: &ColorStyle, bounds: KurboRect) -> Option<PaintType> {
    match color_style {
        ColorStyle::Color(color) => Some(solid_paint(color)),
        // 与 tiny-skia 的 `Paint::default()` 对齐：无色样式落成不透明黑，而不是「什么都不画」。
        ColorStyle::None => Some(PaintType::Solid(VelloColor::new([0.0, 0.0, 0.0, 1.0]))),
        ColorStyle::Gradient(gradient) => linear_gradient(gradient, bounds).map(PaintType::Gradient),
    }
}

/// 构造线性渐变的色标数组。
///
/// `rates` 缺省或长度与颜色数不符时按 0..1 均匀分布兜底；单色时位置记 0；
/// 位置逐项 clamp 到 `[0, 1]` 后按升序排列（vello 的编码器要求色标单调不减）。
pub(crate) fn build_stops(gradient: &Gradient) -> Vec<ColorStop> {
    let n = gradient.colors.len();
    if n == 0 {
        return Vec::new();
    }
    let has_rates = gradient.rates.len() == n;
    let mut stops: Vec<ColorStop> = gradient
        .colors
        .iter()
        .enumerate()
        .map(|(i, color)| {
            let offset = if has_rates {
                gradient.rates[i].clamp(0.0, 1.0)
            } else if n == 1 {
                0.0
            } else {
                i as f32 / (n as f32 - 1.0)
            };
            ColorStop {
                offset,
                color: DynamicColor::from_alpha_color(to_vello_color(color)),
            }
        })
        .collect();
    stops.sort_by(|a, b| a.offset.partial_cmp(&b.offset).unwrap_or(std::cmp::Ordering::Equal));
    stops
}

/// 沿 `dir` 过包围盒中心求渐变起止点（图像坐标：x 右、y 下）。
///
/// 半程长取方向在各轴上的投影跨度，保证渐变覆盖整个包围盒；方向退化（零向量 / 非有限）
/// 时回退自上而下——与 tiny-skia 后端同式。
pub(crate) fn linear_endpoints(dir: (f32, f32), bounds: KurboRect) -> (Point, Point) {
    let w = bounds.width() as f32;
    let h = bounds.height() as f32;
    let cx = bounds.x0 as f32 + w / 2.0;
    let cy = bounds.y0 as f32 + h / 2.0;
    let (mut dx, mut dy) = dir;
    let len = (dx * dx + dy * dy).sqrt();
    if !len.is_finite() || len < 1e-6 {
        dx = 0.0;
        dy = 1.0;
    } else {
        dx /= len;
        dy /= len;
    }
    let half = (dx.abs() * w + dy.abs() * h) / 2.0;
    (
        Point::new((cx - dx * half) as f64, (cy - dy * half) as f64),
        Point::new((cx + dx * half) as f64, (cy + dy * half) as f64),
    )
}

/// 按包围盒构造线性渐变；无有效色标时返回 `None`（调用方跳过绘制）。
///
/// `extend` 取 peniko 默认值 `Pad`，与 tiny-skia 的 `SpreadMode::Pad` 一致。
pub(crate) fn linear_gradient(gradient: &Gradient, bounds: KurboRect) -> Option<VelloGradient> {
    let stops = build_stops(gradient);
    if stops.is_empty() {
        return None;
    }
    let (start, end) = linear_endpoints(gradient.dir, bounds);
    Some(VelloGradient::new_linear(start, end).with_stops(stops.as_slice()))
}
