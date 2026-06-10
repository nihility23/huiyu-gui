//! 分割线控件模块
//! 提供水平/垂直分割线组件，支持虚线样式和文本标签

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
}

impl Divider {
    pub fn render(&self, render: &mut dyn Render) {
        // 先用背景色填充整个 Divider 区域，清除旧内容（避免增量渲染时残影）
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_color = Color::rgba(30, 30, 35, 255);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        match self.orientation {
            LayoutDirection::Horizontal => self.render_horizontal(render),
            LayoutDirection::Vertical => self.render_vertical(render),
        }
    }

    fn render_horizontal(&self, render: &mut dyn Render) {
        let line_y = self.y + self.height / 2.0;

        if let Some(ref text) = self.text {
            // 带文本的分割线：文本两侧各一条线
            let text_width = render.get_text_width(text, self.font_size);
            let text_x = self.x + (self.width - text_width) / 2.0;
            let text_padding = 8.0;

            // 左侧线条
            let left_end = text_x - text_padding;
            if left_end > self.x + self.margin {
                self.draw_line(render, self.x + self.margin, line_y, left_end, line_y);
            }

            // 右侧线条
            let right_start = text_x + text_width + text_padding;
            if right_start < self.x + self.width - self.margin {
                self.draw_line(render, right_start, line_y, self.x + self.width - self.margin, line_y);
            }

            // 文本
            let text_shape = Text::new(text_x as i32, (line_y + self.font_size / 2.0) as i32, text.clone())
                .with_font(Font::new("Microsoft YaHei".to_string(), self.font_size));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        } else {
            // 普通分割线
            self.draw_line(render, self.x + self.margin, line_y, self.x + self.width - self.margin, line_y);
        }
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
                self.draw_dashed_line(render, x1, y1, x2, y2, 8.0, 4.0);
            }
            DividerStyle::Dotted => {
                self.draw_dashed_line(render, x1, y1, x2, y2, 2.0, 4.0);
            }
        }
    }

    /// 绘制实线段
    fn draw_solid_line(&self, render: &mut dyn Render, x1: f32, y1: f32, x2: f32, y2: f32) {
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));

        if (y2 - y1).abs() < 0.01 {
            // 水平线
            let rect = Rectangle::new(x1 as i32, (y1 - self.thickness / 2.0) as i32, (x2 - x1) as i32, self.thickness as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        } else {
            // 垂直线
            let rect = Rectangle::new((x1 - self.thickness / 2.0) as i32, y1 as i32, self.thickness as i32, (y2 - y1) as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    /// 绘制虚线/点线
    fn draw_dashed_line(&self, render: &mut dyn Render, x1: f32, y1: f32, x2: f32, y2: f32, dash_len: f32, gap_len: f32) {
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(self.color)));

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
                    (y1 - self.thickness / 2.0) as i32,
                    (seg_end - seg_start) as i32,
                    self.thickness as i32,
                );
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr.clone())));
            } else {
                let rect = Rectangle::new(
                    (x1 - self.thickness / 2.0) as i32,
                    (y1 + seg_start) as i32,
                    self.thickness as i32,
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
}
