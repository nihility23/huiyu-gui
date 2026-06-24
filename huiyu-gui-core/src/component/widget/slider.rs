//! 滑块控件模块
//! 提供滑块/滑动条组件，支持水平/垂直方向、步进值调整和数值显示

use super::common::LayoutDirection;
use crate::component::widget::widget_trait::Widget;
use crate::operation::clickable::Clickable;
use crate::operation::hoverable::Hoverable;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;

/// 滑块控件结构体
/// 用于在指定范围内选择数值的交互式滑块组件
pub struct Slider {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 最小值
    pub min_value: f32,
    /// 最大值
    pub max_value: f32,
    /// 当前值
    pub value: f32,
    /// 步进值（每次调整的最小增量）
    pub step: f32,
    /// 是否正在拖拽滑块手柄
    pub is_dragging: bool,
    /// 是否获得焦点
    pub is_focused: bool,
    /// 滑块方向（水平或垂直）
    pub orientation: LayoutDirection,
    /// 是否显示当前数值
    pub show_value: bool,
    /// 是否处于按下状态
    pub is_pressed: bool,
    /// 鼠标是否悬停在控件上
    pub is_hovered: bool,
    /// 填充颜色（可选，支持颜色字符串解析）
    pub color: Option<String>,
}

impl Slider {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            min_value: 0.0,
            max_value: 100.0,
            value: 50.0,
            step: 1.0,
            is_dragging: false,
            is_focused: false,
            orientation: LayoutDirection::Horizontal,
            show_value: true,
            is_pressed: false,
            is_hovered: false,
            color: None,
        }
    }

    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min_value = min;
        self.max_value = max;
        self.value = self.value.clamp(min, max);
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value.clamp(self.min_value, self.max_value);
    }

    pub fn set_step(&mut self, step: f32) {
        self.step = step;
    }

    pub fn set_orientation(&mut self, orientation: LayoutDirection) {
        self.orientation = orientation;
    }

    fn update_value_from_position(&mut self, mx: f32, my: f32) {
        let percent = match self.orientation {
            LayoutDirection::Horizontal => {
                ((mx - self.x) / self.width).clamp(0.0, 1.0)
            }
            LayoutDirection::Vertical => {
                ((self.y + self.height - my) / self.height).clamp(0.0, 1.0)
            }
        };

        let raw_value = self.min_value + percent * (self.max_value - self.min_value);
        let stepped_value = (raw_value / self.step).round() * self.step;
        self.set_value(stepped_value);
    }

    fn is_point_inside(&self, mx: f32, my: f32) -> bool {
        mx >= self.x && mx <= self.x + self.width &&
        my >= self.y && my <= self.y + self.height
    }
}

impl Clickable for Slider {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_point_inside(mx, my) {
            self.is_focused = true;
            self.is_dragging = true;
            self.is_pressed = true;
            self.update_value_from_position(mx, my);
            return true;
        }
        self.is_focused = false;
        false
    }

    fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
        self.is_pressed = false;
    }

    fn is_pressed(&self) -> bool {
        self.is_pressed
    }
}

impl Hoverable for Slider {
    fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if self.is_dragging {
            self.update_value_from_position(mx, my);
        }
        self.is_hovered = self.is_point_inside(mx, my);
    }

    fn is_hovered(&self) -> bool {
        self.is_hovered
    }
}

impl Slider {
    pub fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
        use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
        use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
        use huiyu_gui_ui::style::color::Color;
        use huiyu_gui_ui::style::color_style::ColorStyle;

        // 先用背景色填充 Slider 区域及手柄溢出区域，清除旧内容（避免增量渲染时残影）
        // 手柄宽12px，中心对齐滑块位置，左右各溢出6px
        let handle_overflow = 6.0;
        let bg_x = (self.x - handle_overflow).max(0.0) as i32;
        let bg_y = self.y as i32;
        let bg_w = (self.width + handle_overflow * 2.0) as i32;
        let bg_h = self.height as i32;
        let bg_color = Color::rgba(30, 30, 35, 255);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(Rectangle::new(bg_x, bg_y, bg_w, bg_h), bg_draw_attr)));

        let track_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                Rectangle::new(self.x as i32, (self.y + self.height/2.0 - 1.5) as i32, self.width as i32, 3)
            }
            LayoutDirection::Vertical => {
                Rectangle::new((self.x + self.width/2.0 - 1.5) as i32, self.y as i32, 3, self.height as i32)
            }
        };

        let track_color = Color::rgb(60, 60, 65);
        let draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect, draw_attr)));

        let percent = (self.value - self.min_value) / (self.max_value - self.min_value);
        let filled_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                Rectangle::new(self.x as i32, (self.y + self.height/2.0 - 1.5) as i32, (self.width * percent) as i32, 3)
            }
            LayoutDirection::Vertical => {
                let filled_height = self.height * percent;
                Rectangle::new((self.x + self.width/2.0 - 1.5) as i32, (self.y + self.height - filled_height) as i32, 3, filled_height as i32)
            }
        };

        let filled_color = Color::rgb(100, 150, 250);
        let filled_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(filled_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(filled_rect, filled_draw_attr)));

        let handle_pos = match self.orientation {
            LayoutDirection::Horizontal => self.x + self.width * percent,
            LayoutDirection::Vertical => self.y + self.height * (1.0 - percent),
        };

        let handle_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                let handle_h = (self.height * 0.5).max(8.0);
                let handle_y = self.y + (self.height - handle_h) / 2.0;
                Rectangle::new((handle_pos - 5.0) as i32, handle_y as i32, 10, handle_h as i32)
            }
            LayoutDirection::Vertical => {
                let handle_w = (self.width * 0.5).max(8.0);
                let handle_x = self.x + (self.width - handle_w) / 2.0;
                Rectangle::new(handle_x as i32, (handle_pos - 5.0) as i32, handle_w as i32, 10)
            }
        };

        let handle_color = if self.is_focused || self.is_dragging {
            Color::rgb(150, 200, 255)
        } else if self.is_hovered {
            Color::rgb(120, 120, 130)
        } else {
            Color::rgb(100, 100, 110)
        };

        let handle_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(handle_color)));
        
        let (hx, hy, hw, hh) = (handle_rect.x, handle_rect.y, handle_rect.width, handle_rect.height);
        render.draw_shape(Shape::Rectangle(ShapeAttr(handle_rect, handle_draw_attr)));

        let border_width = 1;
        let border_color = Color::rgb(120, 120, 130);
        let border_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(border_color)));

        let h_top = Rectangle::new(hx, hy, hw, border_width);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_top, border_draw_attr.clone())));
        let h_bottom = Rectangle::new(hx, hy + hh - border_width, hw, border_width);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_bottom, border_draw_attr.clone())));
        let h_left = Rectangle::new(hx, hy, border_width, hh);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_left, border_draw_attr.clone())));
        let h_right = Rectangle::new(hx + hw - border_width, hy, border_width, hh);
        render.draw_shape(Shape::Rectangle(ShapeAttr(h_right, border_draw_attr)));

        if self.show_value {
            let value_text = format!("{:.0}", self.value);
            let text_x = match self.orientation {
                LayoutDirection::Horizontal => self.x + self.width + 6.0,
                LayoutDirection::Vertical => self.x + self.width + 6.0,
            };
            let text_y = self.y + self.height/2.0 + 4.0;

            // 清除文本区域旧内容（文本在控件区域之外，需要单独清除）
            let text_bg = Rectangle::new(text_x as i32, self.y as i32, 30, self.height as i32);
            let text_bg_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgba(30, 30, 35, 255))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(text_bg, text_bg_draw_attr)));

            let text_color = Color::rgb(220, 220, 220);
            let text = Text::new(text_x as i32, text_y as i32, value_text);
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text, text_draw_attr)));
        }
    }
}

impl Widget for Slider {
    fn render(&self, render: &mut dyn Render) {
        Slider::render(self, render);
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

    fn as_clickable(&mut self) -> Option<&mut dyn crate::component::widget::widget_trait::Clickable> {
        Some(self)
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "value" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.value = v.clamp(self.min_value, self.max_value);
                }
            }
            "min" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.min_value = v;
                }
            }
            "max" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.max_value = v;
                }
            }
            "color" => self.color = Some(value.to_string()),
            _ => {}
        }
    }
}

impl crate::component::widget::widget_trait::Clickable for Slider {
    fn on_click(&mut self) {}

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {}
}
