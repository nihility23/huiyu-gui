//! 开关控件模块
//! 提供胶囊形开关组件，选中使用主题色、未选中置灰，带圆形滑块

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
    /// 选中时的颜色，可通过 color 属性配置
    pub active_color: Option<Color>,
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
            active_color: None,
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        self.checked = checked;
    }

    pub fn toggle(&mut self) {
        self.set_checked(!self.checked);
    }

    /// 实际绘制高度：为布局高度的一半
    fn draw_height(&self) -> f32 {
        (self.height / 2.0).max(12.0)
    }

    /// 实际绘制宽度：为布局宽度的 2/3
    fn draw_width(&self) -> f32 {
        (self.width * 2.0 / 3.0).max(24.0)
    }

    /// 绘制时的水平偏移，使开关在布局区域内水平居中
    fn draw_x(&self) -> f32 {
        self.x + (self.width - self.draw_width()) / 2.0
    }

    /// 绘制时的垂直偏移，使开关在布局区域内垂直居中
    fn draw_y(&self) -> f32 {
        self.y + (self.height - self.draw_height()) / 2.0
    }
}

impl crate::component::widget::widget_trait::Widget for Switch {
    fn render(&self, render: &mut dyn huiyu_gui_graphics::render::Render) {
        let theme = crate::theme::get_theme();
        let draw_w = self.draw_width();
        let draw_h = self.draw_height();
        let draw_x = self.draw_x();
        let draw_y = self.draw_y();

        // 先填充整个 widget 区域的背景色，清除旧内容（增量渲染时避免残影）
        let bg_clear_color = Color::rgba(30, 30, 35, 255);
        let clear_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let clear_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_clear_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(clear_rect, clear_draw_attr)));

        // 选中颜色：优先使用 active_color，否则使用主题 primary_color
        let active = self.active_color.unwrap_or(theme.primary_color);

        // 胶囊背景色：选中主题色，未选中灰色
        let track_color = if self.checked {
            if self.is_hovered {
                Color::rgba(
                    (active.red as f32 * 1.15).min(255.0) as u8,
                    (active.green as f32 * 1.15).min(255.0) as u8,
                    (active.blue as f32 * 1.15).min(255.0) as u8,
                    255,
                )
            } else {
                active
            }
        } else {
            if self.is_hovered {
                Color::rgb(120, 120, 128) // 未选中 hover 稍亮灰
            } else {
                Color::rgb(90, 90, 96)    // 未选中灰色
            }
        };

        // 绘制胶囊轨道（圆角矩形，半径为高度的一半）
        let radius = (draw_h / 2.0) as i32;
        let track_radius = Radius::new_with_same(Unit::Px(radius));
        let track_rect = Rectangle::new_with_radius(
            draw_x as i32, draw_y as i32,
            draw_w as i32, draw_h as i32,
            track_radius,
        );
        let track_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(track_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(track_rect, track_draw_attr)));

        // 绘制圆形滑块
        let knob_padding = 2.0;
        let knob_diameter = draw_h - knob_padding * 2.0;
        let knob_x = if self.checked {
            draw_x + draw_w - knob_diameter - knob_padding
        } else {
            draw_x + knob_padding
        };
        let knob_y = draw_y + knob_padding;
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        use crate::component::widget::widget_trait::parse_color;
        match attr_name {
            "checked" => self.checked = value == "true" || value == "1",
            "color" => self.active_color = parse_color(value),
            _ => {}
        }
    }
}

impl crate::component::widget::widget_trait::Clickable for Switch {
    fn on_click(&mut self) {
        self.toggle();
    }

    fn set_click_callback(&mut self, _callback: crate::component::widget::widget_trait::ClickCallback) {
    }
}
