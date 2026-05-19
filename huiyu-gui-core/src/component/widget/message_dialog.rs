use crate::component::widget::common::MessageType;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;

pub struct MessageBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub title: String,
    pub message: String,
    pub message_type: MessageType,
    pub is_visible: bool,
    pub is_modal: bool,
    pub result: Option<MessageBoxResult>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MessageBoxResult {
    Ok,
    Cancel,
    Yes,
    No,
    Abort,
    Retry,
    Ignore,
}

impl MessageBox {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            title: "Message".to_string(),
            message: "".to_string(),
            message_type: MessageType::Info,
            is_visible: false,
            is_modal: true,
            result: None,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn with_message(mut self, message: &str) -> Self {
        self.message = message.to_string();
        self
    }

    pub fn with_type(mut self, msg_type: MessageType) -> Self {
        self.message_type = msg_type;
        self
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn set_result(&mut self, result: MessageBoxResult) {
        self.result = Some(result);
        self.hide();
    }
}

impl MessageBox {
    pub fn render(&self, render: &mut dyn Render) {
        if !self.is_visible {
            return;
        }

        if self.is_modal {
            let mask_rect = Rectangle::new(0, 0, 0, 0);
            let mask_draw_attr = DrawAttr {
                stroke_attr: None,
                fill_attr: Some(FillAttr {
                    color_style: ColorStyle::Color(Color::rgba(0, 0, 0, 180)),
                }),
                clip_mask: None,
                transform: None,
            };
            render.draw_shape(Shape::Rectangle(ShapeAttr(mask_rect, mask_draw_attr)));
        }

        let dialog_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let dialog_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(50, 50, 55)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(dialog_rect, dialog_draw_attr)));

        let border_width = 2.0;
        let border_color = Color::rgb(80, 80, 90);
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

        let title_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, 30);
        let title_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(70, 70, 80)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(title_rect, title_draw_attr)));

        let icon_color = match self.message_type {
            MessageType::Info => Color::rgb(100, 150, 250),
            MessageType::Warning => Color::rgb(250, 200, 100),
            MessageType::Error => Color::rgb(250, 100, 100),
            MessageType::Success => Color::rgb(100, 200, 100),
        };

        let icon = match self.message_type {
            MessageType::Info => "ℹ",
            MessageType::Warning => "⚠",
            MessageType::Error => "✖",
            MessageType::Success => "✓",
        };
        let icon_text = Text::new((self.x + 15.0) as i32, (self.y + 22.0) as i32, icon.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let icon_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(icon_color),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(icon_text, icon_draw_attr)));

        let title_text = Text::new((self.x + 35.0) as i32, (self.y + 22.0) as i32, self.title.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 16.0));
        let title_text_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(220, 220, 220)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(title_text, title_text_draw_attr)));

        let message_text = Text::new((self.x + 20.0) as i32, (self.y + 60.0) as i32, self.message.clone())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let message_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(200, 200, 200)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(message_text, message_draw_attr)));

        let btn_width = 80.0;
        let btn_height = 30.0;
        let btn_x = self.x + (self.width - btn_width) / 2.0;
        let btn_y = self.y + self.height - 50.0;

        let btn_rect = Rectangle::new(btn_x as i32, btn_y as i32, btn_width as i32, btn_height as i32);
        let btn_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(100, 150, 250)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Rectangle(ShapeAttr(btn_rect, btn_draw_attr)));

        let ok_text = Text::new((btn_x + btn_width / 2.0 - 10.0) as i32, (btn_y + 20.0) as i32, "OK".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 14.0));
        let ok_draw_attr = DrawAttr {
            stroke_attr: None,
            fill_attr: Some(FillAttr {
                color_style: ColorStyle::Color(Color::rgb(255, 255, 255)),
            }),
            clip_mask: None,
            transform: None,
        };
        render.draw_shape(Shape::Text(ShapeAttr(ok_text, ok_draw_attr)));
    }
}
