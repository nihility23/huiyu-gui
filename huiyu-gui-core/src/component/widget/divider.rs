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
            let text_width = render.get_text_width(text, self.font_size);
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
}
