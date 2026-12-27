//! 分割线控件模块
//! 提供水平/垂直分割线组件，支持虚线样式和文本标签

/// `draw_dashed_line` 的参数包，避免长参数列表。
pub struct DrawDashedLineArgs<'a> {
    pub render: &'a mut dyn Render,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub dash_len: f32,
    pub gap_len: f32,
}

use crate::component::widget::common::LayoutDirection;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 字形墨迹垂直中心距 em 盒顶端的比例（单位：em）。
///
/// `Text` 的光栅化以 em 盒顶端为原点、行高 1.2em，而字体 ascent 大于 descent，字形墨迹
/// 比 em 盒几何中心低约 0.075em（20px Microsoft YaHei 实测：`y=10` 时墨迹占 13..30 行，
/// 中心 21.5 = y + 0.575em）。带文字分割线要让字形的**水平中线压在分割线上**，必须按墨迹
/// 中心而非 em 盒中心对齐，否则文字整体偏下（20px 字号偏约 1.5px）。
const GLYPH_CENTER_RATIO: f32 = 0.575;

/// 分割线样式枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DividerStyle {
    /// 实线
    Solid,
    /// 虚线
    Dashed,
    /// 点线
    Dotted,
}

/// 分割线控件结构体
/// 用于在布局中创建水平或垂直的分割线，支持文本标签
pub struct Divider {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 分割线方向
    pub orientation: LayoutDirection,
    /// 分割线样式
    pub style: DividerStyle,
    /// 分割线颜色
    pub color: Color,
    /// 分割线粗细（像素）
    pub thickness: f32,
    /// 分割线与边缘的内边距（仅水平方向时左右边距，垂直方向时上下边距）
    pub margin: f32,
    /// 文本标签（可选，水平分割线中间显示的文本）
    pub text: Option<String>,
    /// 文本字体大小
    pub font_size: f32,
    /// 文本颜色
    pub text_color: Color,
    /// 文本水平位置："left" / "center" / "right"（默认 center，向后兼容）
    pub text_align: String,
    /// 文本距近端（left=距开头/right=距结尾）的距离（像素，center 时无意义）
    pub text_offset: f32,
}

impl Divider {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            orientation: LayoutDirection::Horizontal,
            style: DividerStyle::Solid,
            color: Color::rgb(80, 80, 90),
            thickness: 1.0,
            margin: 0.0,
            text: None,
            font_size: 12.0,
            text_color: Color::rgb(160, 160, 170),
            text_align: "center".to_string(),
            text_offset: 0.0,
        }
    }

    /// 创建带文本标签的水平分割线
    pub fn with_text(x: f32, y: f32, width: f32, height: f32, text: &str) -> Self {
        Self {
            x, y, width, height,
            orientation: LayoutDirection::Horizontal,
            style: DividerStyle::Solid,
            color: Color::rgb(80, 80, 90),
            thickness: 1.0,
            margin: 0.0,
            text: Some(text.to_string()),
            font_size: 12.0,
            text_color: Color::rgb(160, 160, 170),
            text_align: "center".to_string(),
            text_offset: 0.0,
        }
    }

    pub fn set_orientation(&mut self, orientation: LayoutDirection) {
        self.orientation = orientation;
    }

    pub fn set_style(&mut self, style: DividerStyle) {
        self.style = style;
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_thickness(&mut self, thickness: f32) {
        self.thickness = thickness;
    }

    pub fn set_margin(&mut self, margin: f32) {
        self.margin = margin;
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = Some(text.to_string());
    }

    /// 设置文本字号（负值/0 夹到 1px，避免取整后文字消失）
    pub fn set_font_size(&mut self, font_size: f32) {
        self.font_size = font_size.max(1.0);
    }

    /// 设置文本颜色（与线条颜色独立）
    pub fn set_text_color(&mut self, color: Color) {
        self.text_color = color;
    }

    /// 设置文本水平位置（"left" / "center" / "right"，其余值按 center 处理）
    pub fn set_text_align(&mut self, align: &str) {
        self.text_align = align.to_lowercase();
    }

    /// 设置文本距近端的距离（像素，负值夹到 0）
    pub fn set_text_offset(&mut self, offset: f32) {
        self.text_offset = offset.max(0.0);
    }
}

impl Divider {
    pub fn render(&self, render: &mut dyn Render) {
        // 仅绘制分割线本身，保持背景透明：
        // 之前此处会用固定深色矩形填充整个包围盒以“清除残影”，
        // 但在浅色主题下会留下不透明的暗色方块，且会遮挡其下方内容。
        match self.orientation {
            LayoutDirection::Horizontal => self.render_horizontal(render),
            LayoutDirection::Vertical => self.render_vertical(render),
        }
    }

    fn render_horizontal(&self, render: &mut dyn Render) {
        let line_y = self.y + self.height / 2.0;

        if let Some(ref text) = self.text {
            // 带文本的分割线：文本两侧各一条线
            let family = crate::theme::get_theme().font_family.clone();
            // 必须用与实际绘制相同的字体族测量：默认族测出的中文 advance 与实绘字面不一致，
            // 文字会压到两侧线条上或与线之间留出缝隙。
            let text_width = render.get_text_width_font(text, self.font_size, &family, false, false);
            let line_start = self.x + self.margin;
            let line_end = self.x + self.width - self.margin;
            // 依 text_align / text_offset 计算文字左起点
            let text_x = self.compute_text_x(text_width, line_start, line_end);
            let text_padding = 8.0;

            // 左侧线条
            let left_end = text_x - text_padding;
            if left_end > line_start {
                self.draw_line(render, line_start, line_y, left_end, line_y);
            }

            // 右侧线条
            let right_start = text_x + text_width + text_padding;
            if right_start < line_end {
                self.draw_line(render, right_start, line_y, line_end, line_y);
            }

            // 文本：字形水平中线压在分割线上（见 compute_text_y），
            // 旧写法把「文字顶边」贴在线上，整段文字沉到线下方。
            let text_shape = Text::new(text_x as i32, self.compute_text_y(line_y) as i32, text.clone())
                .with_font(Font::new(family, self.font_size));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        } else {
            // 普通分割线
            self.draw_line(render, self.x + self.margin, line_y, self.x + self.width - self.margin, line_y);
        }
    }

    /// 依据 text_align/text_offset 计算文字左起点 x（纯几何，供单测）。
    /// - left：文字距分割线开头 `text_offset`
    /// - right：文字距分割线结尾 `text_offset`
    /// - center（含未知值）：整体居中，向后兼容
    fn compute_text_x(&self, text_width: f32, line_start: f32, line_end: f32) -> f32 {
        match self.text_align.as_str() {
            "left" => line_start + self.text_offset,
            "right" => line_end - self.text_offset - text_width,
            _ => self.x + (self.width - text_width) / 2.0,
        }
    }

    /// 文字 em 盒顶端的 y（纯几何，供单测）。
    ///
    /// `Text` 的 y 是 em 盒顶端（行高 1.2em），而字形墨迹并不居中于 em 盒：字体 ascent
    /// 大于 descent，墨迹中心比 em 盒几何中心低约 0.075em（见 [`GLYPH_CENTER_RATIO`]）。
    /// 故要把「字形水平中线」压在分割线上，顶端应取 `line_y − font_size × 0.575`。
    fn compute_text_y(&self, line_y: f32) -> f32 {
        line_y - self.font_size * GLYPH_CENTER_RATIO
    }

    /// 实际绘制的线宽（整数像素）：至少 1px。
    /// 矩形只有整数像素，`thickness = 0.5` 直接 `as i32` 会被截成 0，整条线消失。
    fn effective_thickness(&self) -> i32 {
        self.thickness.max(1.0).round() as i32
    }

    fn render_vertical(&self, render: &mut dyn Render) {
        let line_x = self.x + self.width / 2.0;
        self.draw_line(render, line_x, self.y + self.margin, line_x, self.y + self.height - self.margin);
    }

    /// 绘制一条线（根据样式选择实线/虚线/点线）
    fn draw_line(&self, render: &mut dyn Render, x1: f32, y1: f32, x2: f32, y2: f32) {
        match self.style {
            DividerStyle::Solid => {
                self.draw_solid_line(render, x1, y1, x2, y2);
            }
            DividerStyle::Dashed => {
                self.draw_dashed_line(DrawDashedLineArgs { render, x1, y1, x2, y2, dash_len: 8.0, gap_len: 4.0 });
            }
            DividerStyle::Dotted => {
                self.draw_dashed_line(DrawDashedLineArgs { render, x1, y1, x2, y2, dash_len: 2.0, gap_len: 4.0 });
            }
        }
    }

    /// 绘制实线段
    fn draw_solid_line(&self, render: &mut dyn Render, x1: f32, y1: f32, x2: f32, y2: f32) {
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));
        let t = self.effective_thickness();

        if (y2 - y1).abs() < 0.01 {
            // 水平线
            let rect = Rectangle::new(x1 as i32, (y1 - t as f32 / 2.0) as i32, (x2 - x1) as i32, t);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        } else {
            // 垂直线
            let rect = Rectangle::new((x1 - t as f32 / 2.0) as i32, y1 as i32, t, (y2 - y1) as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    /// 绘制虚线/点线
    fn draw_dashed_line(&self, args: DrawDashedLineArgs<'_>) {
    let DrawDashedLineArgs { render, x1, y1, x2, y2, dash_len, gap_len } = args;
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));
        let t = self.effective_thickness();

        let is_horizontal = (y2 - y1).abs() < 0.01;
        let total_len = if is_horizontal { x2 - x1 } else { y2 - y1 };
        let step = dash_len + gap_len;

        let mut pos = 0.0f32;
        while pos < total_len {
            let seg_start = pos;
            let seg_end = (pos + dash_len).min(total_len);

            if is_horizontal {
                let rect = Rectangle::new(
                    (x1 + seg_start) as i32,
                    (y1 - t as f32 / 2.0) as i32,
                    (seg_end - seg_start) as i32,
                    t,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr.clone())));
            } else {
                let rect = Rectangle::new(
                    (x1 - t as f32 / 2.0) as i32,
                    (y1 + seg_start) as i32,
                    t,
                    (seg_end - seg_start) as i32,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr.clone())));
            }

            pos += step;
        }
    }
}

impl Widget for Divider {
    fn render(&self, render: &mut dyn Render) {
        Divider::render(self, render);
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    /// 运行时属性回填（DSL `{{}}` 绑定/设计器实时编辑）：与 create_widget 工厂臂口径一致，
    /// Divider 无 BindableWidget 派生宏，故手写全部强类型分支，未识别项交公共几何兜底。
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "orientation" => match value.to_lowercase().as_str() {
                "vertical" | "v" => self.set_orientation(LayoutDirection::Vertical),
                _ => self.set_orientation(LayoutDirection::Horizontal),
            },
            "style" => match value.to_lowercase().as_str() {
                "dashed" => self.set_style(DividerStyle::Dashed),
                "dotted" => self.set_style(DividerStyle::Dotted),
                _ => self.set_style(DividerStyle::Solid),
            },
            "color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.set_color(c);
                }
            }
            "thickness" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_thickness(v);
                }
            }
            "margin" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_margin(v);
                }
            }
            "text" => self.set_text(value),
            "text-align" => self.set_text_align(value),
            "text-offset" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_text_offset(v);
                }
            }
            "font-size" => {
                if let Some(v) = crate::ui::attr_parse::parse_f32(value) {
                    self.set_font_size(v);
                }
            }
            "text-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.set_text_color(c);
                }
            }
            _ => crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::widget::widget_trait::Widget;

    fn divider_with_text() -> Divider {
        // x=0, y=0, width=100, height=20
        let mut d = Divider::with_text(0.0, 0.0, 100.0, 20.0, "标题");
        d.text_align = "center".to_string();
        d
    }

    #[test]
    fn compute_text_x_center_is_backward_compatible() {
        let d = divider_with_text();
        // 居中：x + (width - text_width)/2 = 0 + (100-20)/2 = 40
        assert_eq!(d.compute_text_x(20.0, 0.0, 100.0), 40.0);
    }

    #[test]
    fn compute_text_x_left_uses_offset_from_start() {
        let mut d = divider_with_text();
        d.set_text_align("left");
        d.set_text_offset(10.0);
        // 左：line_start(0) + offset(10) = 10
        assert_eq!(d.compute_text_x(20.0, 0.0, 100.0), 10.0);
    }

    #[test]
    fn compute_text_x_right_uses_offset_from_end() {
        let mut d = divider_with_text();
        d.set_text_align("RIGHT"); // 大小写归一
        d.set_text_offset(10.0);
        // 右：line_end(100) - offset(10) - text_width(20) = 70
        assert_eq!(d.compute_text_x(20.0, 0.0, 100.0), 70.0);
    }

    #[test]
    fn compute_text_x_respects_margin() {
        let mut d = divider_with_text();
        d.set_margin(5.0);
        d.set_text_align("left");
        d.set_text_offset(0.0);
        // line_start = x + margin = 5；左：5 + 0 = 5
        assert_eq!(d.compute_text_x(20.0, 5.0, 95.0), 5.0);
    }

    #[test]
    fn set_text_offset_clamps_negative() {
        let mut d = divider_with_text();
        d.set_text_offset(-30.0);
        assert_eq!(d.text_offset, 0.0);
    }

    #[test]
    fn set_attr_routes_new_attrs() {
        let mut d = divider_with_text();
        d.set_attr("text-align", "left");
        d.set_attr("text-offset", "24px");
        assert_eq!(d.text_align, "left");
        assert_eq!(d.text_offset, 24.0);
    }

    #[test]
    fn compute_text_y_centers_glyph_midline_on_the_line() {
        let mut d = divider_with_text();
        d.set_font_size(20.0);
        // 线中点 20：文字顶端 = 20 − 20 × 0.575 = 8.5，墨迹中心正好落回 20（线上）；
        // 旧实现取 20 + 20/2 = 30，相当于把文字顶边贴在线上、整段沉到线下方。
        assert!((d.compute_text_y(20.0) - 8.5).abs() < 1e-4);
    }

    #[test]
    fn effective_thickness_never_collapses_to_zero() {
        let mut d = divider_with_text();
        // 0.5px 若直接截断成 0，整条线会消失
        d.set_thickness(0.5);
        assert_eq!(d.effective_thickness(), 1);
        d.set_thickness(0.0);
        assert_eq!(d.effective_thickness(), 1);
        d.set_thickness(2.4);
        assert_eq!(d.effective_thickness(), 2);
        d.set_thickness(3.0);
        assert_eq!(d.effective_thickness(), 3);
    }

    #[test]
    fn set_attr_routes_text_font_size_and_color() {
        let mut d = divider_with_text();
        d.set_attr("font-size", "18px");
        d.set_attr("text-color", "#ff0000");
        assert_eq!(d.font_size, 18.0);
        assert_eq!((d.text_color.red, d.text_color.green, d.text_color.blue), (255, 0, 0));
        // 与线条颜色互不影响
        assert_eq!((d.color.red, d.color.green, d.color.blue), (80, 80, 90));
    }

    #[test]
    fn set_font_size_clamps_non_positive() {
        let mut d = divider_with_text();
        d.set_font_size(0.0);
        assert_eq!(d.font_size, 1.0);
    }
}

/// **带文字分割线的「文字中线压线」**：`Text` 的 y 是 em 盒顶端，居中必须按字形墨迹中心
/// （`line_y − font_size × 0.575`）。旧实现取 `line_y + font_size/2`，文字整体沉到线下方。
///
/// 几何函数单测只能证明公式，这里补一条像素级用例：实际光栅化中文，按墨迹包围盒验证
/// 文字确实跨在分割线上下两侧、中线压在线上。
#[cfg(all(test, feature = "tiny-skia"))]
mod text_on_line_tests {
    use super::*;
    use huiyu_gui_render_tiny_skia::TinySkiaRender;

    const W: usize = 200;
    const H: usize = 40;

    /// 缓冲区为 0x00RRGGBB 打包（render_to_buffer 里 RGBA8 → 0RGB 的重排）
    fn channels(v: u32) -> (u32, u32, u32) {
        ((v >> 16) & 0xff, (v >> 8) & 0xff, v & 0xff)
    }

    fn render_divider(d: &Divider, sf: f32) -> Vec<u32> {
        let mut render = TinySkiaRender::new((W as f32 * sf) as u32, (H as f32 * sf) as u32);
        render.set_scale_factor(sf);
        Divider::render(d, &mut render);
        let mut buf = vec![0u32; ((W as f32 * sf) as usize) * ((H as f32 * sf) as usize)];
        render.render_to_buffer(&mut buf);
        buf
    }

    /// 文字墨迹包围盒的垂直中心（逻辑像素）。
    fn ink_center(d: &Divider, sf: f32) -> f64 {
        let (pw, ph) = ((W as f32 * sf) as usize, (H as f32 * sf) as usize);
        let buf = render_divider(d, sf);
        let mut rows: Vec<usize> = Vec::new();
        for row in 0..ph {
            // 文字是红色、线条是蓝色且只画在文字左右两侧，故「红通道显著高于蓝」即文字墨迹
            for col in 0..pw {
                let (r, _, b) = channels(buf[row * pw + col]);
                if r > b + 20 && rows.last() != Some(&row) {
                    rows.push(row);
                    break;
                }
            }
        }
        assert!(!rows.is_empty(), "应能取到文字墨迹，否则本测试取样为空");
        let (top, bottom) = (rows[0] as f64, *rows.last().unwrap() as f64 + 1.0);
        // 用墨迹包围盒中心而非加权重心：字形笔画分布并不上下对称（如「国」顶部横画重），
        // 重心会被笔画带偏；包围盒中心才是「文字的水平中线」。
        (top + bottom) / 2.0 / sf as f64
    }

    #[test]
    fn text_glyph_center_sits_on_the_line() {
        // 分割线几何中心 = h/2 = 20（1px 线取整后落在第 19 行，像素中线 19.5）
        let line_y = 20.0f64;
        for sf in [1.0f32, 2.0] {
            for font_size in [12.0f32, 20.0] {
                let mut d = Divider::with_text(0.0, 0.0, W as f32, H as f32, "国");
                d.set_font_size(font_size);
                d.set_color(Color::rgb(0, 0, 255));
                d.set_text_color(Color::rgb(255, 0, 0));

                let center = ink_center(&d, sf);
                assert!(
                    (center - line_y).abs() <= 1.0,
                    "sf={sf} {font_size}px：文字水平中线应压在分割线上（≈{line_y}），实际 {center:.1}；\
                     旧实现（文字顶边贴线）会偏低约半个字号"
                );
            }
        }
    }
}
