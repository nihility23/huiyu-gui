//! 开关控件模块
//! 提供胶囊形开关组件，选中变绿、未选中置灰，带圆形滑块

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

pub struct Switch {
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub checked: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
}

impl Switch {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            id: 0,
            x, y,
            width, height,
            checked: false,
            is_focused: false,
            is_hovered: false,
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    pub fn toggle(&mut self) {
        self.set_checked(!self.checked);
    }
}

impl crate::component::widget::widget_trait::Widget for Switch {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        // 先填充整个 widget 区域的背景色，清除旧内容（增量渲染时避免残影）
        let bg_clear_color = Color::rgba(30, 30, 35, 255);
        let clear_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let clear_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_clear_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(clear_rect, clear_draw_attr)));

        // 胶囊背景色：选中绿色，未选中灰色
        let track_color = if self.checked {
            if self.is_hovered {
                Color::rgb(76, 175, 100) // 选中 hover 稍亮绿
            } else {
                Color::rgb(56, 142, 60)  // 选中绿色
            }
        } else {
            if self.is_hovered {
                Color::rgb(120, 120, 128) // 未选中 hover 稍亮灰
            } else {
                Color::rgb(90, 90, 96)    // 未选中灰色
            }
        };

        // 绘制胶囊轨道（圆角矩形，半径为高度的一半）
        let radius = (self.height / 2.0) as i32;
        let track_radius = Radius::new_with_same(Unit::Px(radius));
        let track_rect = Rectangle::new_with_radius(
            self.x as i32, self.y as i32,
            self.width as i32, self.height as i32,
            track_radius,
        );
        let track_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect, track_draw_attr)));

        // 绘制圆形滑块
        let knob_padding = 3.0;
        let knob_diameter = self.height - knob_padding * 2.0;
        let knob_x = if self.checked {
            self.x + self.width - knob_diameter - knob_padding
        } else {
            self.x + knob_padding
        };
        let knob_y = self.y + knob_padding;
        let knob_radius = Radius::new_with_same(Unit::Px((knob_diameter / 2.0) as i32));
        let knob_rect = Rectangle::new_with_radius(
            knob_x as i32, knob_y as i32,
            knob_diameter as i32, knob_diameter as i32,
            knob_radius,
        );
        let knob_color = Color::rgb(255, 255, 255);
        let knob_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(knob_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(knob_rect, knob_draw_attr)));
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
}

impl crate::component::widget::widget_trait::Clickable for Switch {
    fn on_click(&mut self) {
        self.toggle();
    }

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {
    }
}
