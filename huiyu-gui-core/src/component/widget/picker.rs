use crate::component::widget::common::LayoutDirection;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

pub enum PickerType {
    Color,
    Date,
    Time,
    DateTime,
    Custom(String),
}

pub struct Picker {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub is_expanded: bool,
    pub is_focused: bool,
    pub picker_type: PickerType,
    pub value: Option<String>,
    pub title: String,
    pub direction: LayoutDirection,
}

impl Picker {
    pub fn new(x: f32, y: f32, width: f32, height: f32, picker_type: PickerType) -> Self {
        Self {
            x, y, width, height,
            is_visible: true,
            is_expanded: false,
            is_focused: false,
            picker_type,
            value: None,
            title: "Select".to_string(),
            direction: LayoutDirection::Vertical,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn set_value(&mut self, value: &str) {
        self.value = Some(value.to_string());
    }

    pub fn get_value(&self) -> Option<&String> {
        self.value.as_ref()
    }

    pub fn expand(&mut self) {
        self.is_expanded = true;
    }

    pub fn collapse(&mut self) {
        self.is_expanded = false;
    }

    pub fn toggle(&mut self) {
        self.is_expanded = !self.is_expanded;
    }
}

impl Picker {
    pub fn render(&self, render: &mut dyn Render) {
        if !self.is_visible {
            return;
        }

        let bg_color = if self.is_focused {
            Color::rgb(60, 60, 70)
        } else {
            Color::rgb(50, 50, 55)
        };

        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(bg_color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));

        let border_color = if self.is_focused {
            Color::rgb(100, 150, 250)
        } else {
            Color::rgb(80, 80, 90)
        };

        let border_width = 1.0;
        let border_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(border_color),
            }),
            clip_mask: None,
            transform: None,
        };

        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(top, border_draw_attr.clone())));
        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - border_width) as i32, self.width as i32, border_width as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, border_draw_attr.clone())));
        let left = Rectangle::new(self.x as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(left, border_draw_attr.clone())));
        let right = Rectangle::new((self.x + self.width - border_width) as i32, self.y as i32, border_width as i32, self.height as i32);
        render.draw_shape(Shape::Rectangle(ShapeAttr(right, border_draw_attr)));

        let display_text = self.value.as_ref().map(|s| s.as_str()).unwrap_or(&self.title);
        let display_text_obj = Text::new((self.x + 10.0) as i32, (self.y + self.height / 2.0 + 5.0) as i32, display_text.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let display_text_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(display_text_obj, display_text_draw_attr)));

        let arrow_x = self.x + self.width - 20.0;
        let arrow_y = self.y + self.height / 2.0;

        let arrow_text = if self.is_expanded { "▲" } else { "▼" };
        let arrow_text_obj = Text::new(arrow_x as i32, (arrow_y + 5.0) as i32, arrow_text.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
        let arrow_text_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(arrow_text_obj, arrow_text_draw_attr)));
    }
}
