//! 渲染工具函数模块
//! 
//! 提供基于 tiny-skia 的通用绘图辅助函数，
//! 包括路径绘制、填充/描边处理和颜色样式转换等。

use tiny_skia::{FillRule, Paint, Path, PixmapMut, Shader, Transform};
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::gradient::Gradient;

/// 绘制路径（同时处理填充和描边）
/// 
/// # 参数
/// * `pixmap_mut` - 可变的像素图引用
/// * `path` - 要绘制的路径
/// * `draw_attr` - 绘制属性（包含填充和描边设置）
pub fn draw_path(pixmap_mut: &mut PixmapMut, path: &Path, draw_attr: &DrawAttr) {
    if let Some(fill_attr) = &draw_attr.fill_attr{
        draw_fill_path(pixmap_mut, path, fill_attr);
    }
    if let Some(stroke_path) = &draw_attr.stroke_attr{
        draw_stroke_path(pixmap_mut, path, stroke_path);
    }
}

pub fn draw_stroke_path(
    pixels: &mut PixmapMut,
    path: &Path,
    stroke_attr: &StrokeAttr
) {
    let paint = create_tiny_skia_paint(&stroke_attr.color_style);
    pixels.stroke_path(
        path,
        &paint,
        &tiny_skia::Stroke {
            width: stroke_attr.line_width as f32,
            ..Default::default()
        },
        Transform::identity(),
        None,
    );
}

pub fn draw_fill_path(
    pixels: &mut PixmapMut,
    path: &Path,
    fill_attr: &FillAttr
) {
    let paint = create_tiny_skia_paint(&fill_attr.color_style);
    pixels.fill_path(
        path,
        &paint,
        FillRule::default(),
        Transform::identity(),
        None,
    );
}

fn create_tiny_skia_paint(color_style: & ColorStyle)->Paint<'_> {
    let mut paint = Paint { anti_alias: true, ..Default::default() };
    match color_style {
        ColorStyle::Gradient(grad) => {
            // 渐变桩当前返回 None（真实渐变在 tiny_skia_render.rs 的 paint_for 中按包围盒实现）；
            // 用 if-let 避免误用时 unwrap panic——shader 保持默认，不会崩。
            if let Some(shader) = create_tiny_skia_gradient(grad) {
                paint.shader = shader;
            }
        }
        ColorStyle::Color(color) => {
            paint.set_color(tiny_skia::Color::from_rgba8(color.red,color.green,color.blue,color.alpha));
        }
        ColorStyle::None=>{}
    }
    paint
}


fn create_tiny_skia_gradient(_gradient: &Gradient)-> Option<Shader<'_>>{
    // 定义\平渐\
    // LinearGradient::new(
    //     Point::from_xy(x, y),
    //     Point::from_xy(x, y + h),
    //     vec![
    //         GradientStop::new(0.0, *color1),
    //         GradientStop::new(1.0, *color2),
    //     ],
    //     tiny_skia::SpreadMode::Pad,
    //     Transform::identity(),
    // )
    None
}