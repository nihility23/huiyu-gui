//! 框架自绘图标的几何绘制工具（统一收口）。
//!
//! 背景：框架内部大量用 Unicode 字形（✓ U+2713、✕ U+2715、▸/▾ U+25B8/25BE、⌄ U+2304）
//! 当图标画。这些符号不在 web 正文字体（msyh.ttc）里，浏览器端缺字成方框（tofu），
//! 现场 web 截图里树节点箭头、勾选标记全变成小方框。字体无法保证跨平台覆盖，
//! 故框架自绘图标一律改几何线段绘制，与字体彻底解耦。
//!
//! 本模块只依赖 `huiyu_gui_graphics` 的 Line/Point 与 `huiyu_gui_ui` 的 Color，
//! 各 widget 传入 `&mut dyn Render` 与颜色即可，不再自己 new Text。

/// `draw_chevron` 的参数包，避免长参数列表。
pub struct DrawChevronArgs<'a> {
    pub render: &'a mut dyn Render,
    pub cx: f32,
    pub cy: f32,
    pub half_w: f32,
    pub half_h: f32,
    pub w: f32,
    pub color: Color,
    pub dir: u8,
}

use huiyu_gui_graphics::attr::{DrawAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;

/// 画一条线段（几何图标的最小单元）。
#[inline]
fn seg(render: &mut dyn Render, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, color: Color) {
    let attr = DrawAttr::new().stroke_attr(
        StrokeAttr::new().line_width(w.max(1.0) as u32).color_style(ColorStyle::Color(color)),
    );
    let line = Line {
        p1: Point::new(x1 as i32, y1 as i32),
        p2: Point::new(x2 as i32, y2 as i32),
        width: w,
        color,
    };
    render.draw_shape(Shape::Line(ShapeAttr(line, attr)));
}

/// 对勾 ✓：以 (x, y) 为左上角、size 见方的框内画对勾。
/// 两笔：(28%,54%)→(45%,72%)→(80%,26%)，居中且比例稳定。
pub fn draw_check(render: &mut dyn Render, x: f32, y: f32, size: f32, w: f32, color: Color) {
    seg(render, x + size * 0.28, y + size * 0.54, x + size * 0.45, y + size * 0.72, w, color);
    seg(render, x + size * 0.45, y + size * 0.72, x + size * 0.80, y + size * 0.26, w, color);
}

/// 半选横线 –（复选框 indeterminate）：框内居中一条横线。
pub fn draw_minus(render: &mut dyn Render, x: f32, y: f32, size: f32, w: f32, color: Color) {
    seg(render, x + size * 0.26, y + size * 0.5, x + size * 0.74, y + size * 0.5, w, color);
}

/// 关闭 ✕：以 (cx, cy) 为中心、半径 r 的叉。
pub fn draw_close(render: &mut dyn Render, cx: f32, cy: f32, r: f32, w: f32, color: Color) {
    seg(render, cx - r, cy - r, cx + r, cy + r, w, color);
    seg(render, cx - r, cy + r, cx + r, cy - r, w, color);
}

/// 信息/警告字形（i / !）：上半竖线 + 下方一个方点（几何，不用字体）。
pub fn draw_check_point(render: &mut dyn Render, cx: f32, cy: f32, half: f32, w: f32, color: Color) {
    seg(render, cx, cy - half, cx, cy + half * 0.25, w, color);
    let r = (w * 0.6).max(1.0);
    // 点用一个极短的粗线段近似（避免引入 circle 依赖）
    seg(render, cx, cy + half * 0.7 - r, cx, cy + half * 0.7 + r, w * 1.6, color);
}

/// 方向箭头（chevron），以 (cx, cy) 为中心、half_w/half_h 为半宽半高。
/// `dir`: b'u' 上 / b'd' 下 / b'l' 左 / b'r' 右。
pub fn draw_chevron(args: DrawChevronArgs<'_>) {
    let DrawChevronArgs { render, cx, cy, half_w, half_h, w, color, dir } = args;
    let (a, tip, b) = match dir {
        b'u' => ((cx - half_w, cy + half_h), (cx, cy - half_h), (cx + half_w, cy + half_h)),
        b'l' => ((cx + half_w, cy - half_h), (cx - half_w, cy), (cx + half_w, cy + half_h)),
        b'r' => ((cx - half_w, cy - half_h), (cx + half_w, cy), (cx - half_w, cy + half_h)),
        _ => ((cx - half_w, cy - half_h), (cx, cy + half_h), (cx + half_w, cy - half_h)), // b'd'
    };
    seg(render, a.0, a.1, tip.0, tip.1, w, color);
    seg(render, tip.0, tip.1, b.0, b.1, w, color);
}
