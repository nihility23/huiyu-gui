use crate::component::widget::common::Alignment;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use std::time::{Instant, Duration};

pub struct StatusPanel {
    pub content: String,
    pub width: f32,
    pub align: Alignment,
}

impl StatusPanel {
    pub fn new(content: &str, width: f32) -> Self {
        Self {
            content: content.to_string(),
            width,
            align: Alignment::Start,
        }
    }

    pub fn with_alignment(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }
}

pub struct StatusBar {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub panels: Vec<StatusPanel>,
    temporary_message: Option<String>,
    message_timeout: Option<Instant>,
    pub is_visible: bool,
}

impl StatusBar {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            x, y,
            width,
            height: 25.0,
            panels: Vec::new(),
            temporary_message: None,
            message_timeout: None,
            is_visible: true,
        }
    }

    pub fn add_panel(&mut self, content: &str, width: f32) {
        self.panels.push(StatusPanel::new(content, width));
    }

    pub fn add_panel_with_align(&mut self, content: &str, width: f32, align: Alignment) {
        self.panels.push(StatusPanel::new(content, width).with_alignment(align));
    }

    pub fn set_panel_text(&mut self, index: usize, text: &str) {
        if index < self.panels.len() {
            self.panels[index].content = text.to_string();
        }
    }

    pub fn show_message(&mut self, message: &str, duration_ms: u64) {
        self.temporary_message = Some(message.to_string());
        self.message_timeout = Some(Instant::now() + Duration::from_millis(duration_ms));
    }

    pub fn clear_message(&mut self) {
        self.temporary_message = None;
        self.message_timeout = None;
    }

    pub fn update(&mut self) {
        if let Some(timeout) = self.message_timeout {
            if Instant::now() >= timeout {
                self.clear_message();
            }
        }
    }

    pub fn get_temporary_message(&self) -> Option<&String> {
        self.temporary_message.as_ref()
    }
}

impl StatusBar {
    pub fn render(&self, render: &mut dyn Render) {
        if !self.is_visible {
            return;
        }

        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(45, 45, 50))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let top_line = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, 1);
        let top_line_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(80, 80, 90))));
        render.draw_shape(Shape::Rectangle(ShapeAttr(top_line, top_line_draw_attr)));

        if let Some(msg) = &self.temporary_message {
            let text = Text::new((self.x + 10.0) as i32, (self.y + self.height / 2.0 + 5.0) as i32, msg.clone());
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 200, 100))));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            return;
        }

        let mut x_offset = self.x;
        for panel in &self.panels {
            let panel_rect = Rectangle::new(x_offset as i32, self.y as i32, panel.width as i32, self.height as i32);
            let panel_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(50, 50, 55))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(panel_rect, panel_draw_attr)));

            let divider = Rectangle::new((x_offset + panel.width - 1.0) as i32, self.y as i32, 1, self.height as i32);
            let divider_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(70, 70, 80))));
            render.draw_shape(Shape::Rectangle(ShapeAttr(divider, divider_draw_attr)));

            let text_x = match panel.align {
                Alignment::Start => x_offset + 5.0,
                Alignment::Center => x_offset + (panel.width - render.get_text_width(&panel.content, 12.0)) / 2.0,
                Alignment::End => x_offset + panel.width - render.get_text_width(&panel.content, 12.0) - 5.0,
                Alignment::Stretch => x_offset + 5.0,
            };

            let text = Text::new(text_x as i32, (self.y + self.height / 2.0 + 5.0) as i32, panel.content.clone());
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 200, 200))));
            render.draw_shape(Shape::Text(ShapeAttr(text, draw_attr)));
            x_offset += panel.width;
        }
    }
}
