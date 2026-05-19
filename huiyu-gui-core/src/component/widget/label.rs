use huiyu_gui_ui::style::color::Color;
use crate::component::widget::common::render;
#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Normal,
    Bold,
    Light,
}

pub struct Label {
    pub text: String,
    pub color: Color,
    pub background_color: Option<Color>,
    pub font_size: f32,
    pub font_weight: FontWeight,
    pub text_align: TextAlign,
    pub multiline: bool,
    pub auto_size: bool,
    pub visible: bool,
    pub opacity: u8,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Label {
    pub fn new(x: f32, y: f32, text: &str) -> Self {
        let width = (text.len() as f32) * 8.0;
        let height = 20.0;

        Self {
            x, y,
            width,
            height,
            text: text.to_string(),
            color: Color::rgba(220, 220, 220, 255),
            background_color: None,
            font_size: 14.0,
            font_weight: FontWeight::Normal,
            text_align: TextAlign::Left,
            multiline: false,
            auto_size: true,
            visible: true,
            opacity: 255,
        }
    }

    pub fn with_size(x: f32, y: f32, width: f32, height: f32, text: &str) -> Self {
        Self {
            x, y, width, height,
            text: text.to_string(),
            color: Color::rgba(220, 220, 220, 255),
            background_color: None,
            font_size: 14.0,
            font_weight: FontWeight::Normal,
            text_align: TextAlign::Left,
            multiline: false,
            auto_size: false,
            visible: true,
            opacity: 255,
        }
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        if self.auto_size {
            self.width = (self.text.len() as f32) * 8.0;
        }
    }

    pub fn get_text(&self) -> &str {
        &self.text
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_background(&mut self, color: Color) {
        self.background_color = Some(color);
    }

    pub fn clear_background(&mut self) {
        self.background_color = None;
    }

    pub fn set_font_size(&mut self, size: f32) {
        self.font_size = size;
        if self.auto_size {
            self.height = size + 6.0;
        }
    }

    pub fn set_font_weight(&mut self, weight: FontWeight) {
        self.font_weight = weight;
    }

    pub fn set_text_align(&mut self, align: TextAlign) {
        self.text_align = align;
    }

    pub fn set_multiline(&mut self, multiline: bool) {
        self.multiline = multiline;
        if multiline && self.auto_size {
            let lines: Vec<&str> = self.text.split('\n').collect();
            self.height = (lines.len() as f32) * (self.font_size + 4.0);
        }
    }

    pub fn set_opacity(&mut self, opacity: u8) {
        self.opacity = opacity;
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }
}

#[cfg(feature = "tiny-skia")]
impl Label {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        if !self.visible {
            return;
        }

        if let Some(bg_color) = self.background_color {
            let bg_with_opacity = tiny_skia::Color::from_rgba8(
                bg_color.red, 
                bg_color.green, 
                bg_color.blue, 
                self.opacity
            );
            let bg_rect = Rect::from_xywh(self.x, self.y, self.width, self.height).unwrap();
            let mut paint = Paint::default();
            paint.set_color(bg_with_opacity);
            pixmap.fill_rect(bg_rect, &paint, tiny_skia::Transform::identity(), None);

            let border_width = 1.0;
            paint.set_color(tiny_skia::Color::from_rgba8(80, 80, 90, 255));
            let top_rect = Rect::from_xywh(self.x, self.y, self.width, border_width).unwrap();
            pixmap.fill_rect(top_rect, &paint, tiny_skia::Transform::identity(), None);
            let bottom_rect = Rect::from_xywh(self.x, self.y + self.height - border_width, self.width, border_width).unwrap();
            pixmap.fill_rect(bottom_rect, &paint, tiny_skia::Transform::identity(), None);
            let left_rect = Rect::from_xywh(self.x, self.y, border_width, self.height).unwrap();
            pixmap.fill_rect(left_rect, &paint, tiny_skia::Transform::identity(), None);
            let right_rect = Rect::from_xywh(self.x + self.width - border_width, self.y, border_width, self.height).unwrap();
            pixmap.fill_rect(right_rect, &paint, tiny_skia::Transform::identity(), None);
        }

        if self.text.is_empty() {
            return;
        }

        let color_with_opacity = tiny_skia::Color::from_rgba8(
            self.color.red, 
            self.color.green, 
            self.color.blue, 
            self.opacity
        );

        if self.multiline {
            self.render_multiline(font, pixmap, color_with_opacity);
        } else {
            self.render_singleline(font, pixmap, color_with_opacity);
        }
    }

    fn render_singleline(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap, color: tiny_skia::Color) {
        let text_width = render::get_text_width(font, &self.text, self.font_size);
        let text_x = match self.text_align {
            TextAlign::Left => self.x,
            TextAlign::Center => self.x + (self.width - text_width) / 2.0,
            TextAlign::Right => self.x + self.width - text_width,
        };
        let text_y = self.y + (self.height + self.font_size) / 2.0;

        if matches!(self.font_weight, FontWeight::Bold) {
            let shadow_color = tiny_skia::Color::from_rgba8(
                color.red() as u8 / 2, 
                color.green() as u8 / 2, 
                color.blue() as u8 / 2, 
                self.opacity / 2
            );
            render::render_text(font, pixmap, &self.text, text_x + 1.0, text_y + 1.0, self.font_size, shadow_color);
        }

        render::render_text(font, pixmap, &self.text, text_x, text_y, self.font_size, color);
    }

    fn render_multiline(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap, color: tiny_skia::Color) {
        let lines: Vec<&str> = self.text.split('\n').collect();
        let line_height = self.font_size + 4.0;

        for (i, line) in lines.iter().enumerate() {
            let line_y = self.y + (i as f32) * line_height + self.font_size + 2.0;
            let line_width = render::get_text_width(font, line, self.font_size);

            let text_x = match self.text_align {
                TextAlign::Left => self.x,
                TextAlign::Center => self.x + (self.width - line_width) / 2.0,
                TextAlign::Right => self.x + self.width - line_width,
            };

            if matches!(self.font_weight, FontWeight::Bold) {
                let shadow_color = tiny_skia::Color::from_rgba8(
                    color.red() as u8 / 2, 
                    color.green() as u8 / 2, 
                    color.blue() as u8 / 2, 
                    self.opacity / 2
                );
                render::render_text(font, pixmap, line, text_x + 1.0, line_y + 1.0, self.font_size, shadow_color);
            }

            render::render_text(font, pixmap, line, text_x, line_y, self.font_size, color);
        }
    }
}

// Label styles for common use cases
impl Label {
    pub fn title(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(24.0);
        label.set_font_weight(FontWeight::Bold);
        label.set_color(Color::rgba(255, 255, 255, 255));
        label
    }

    pub fn subtitle(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(16.0);
        label.set_color(Color::rgba(200, 200, 200, 255));
        label
    }

    pub fn body(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(14.0);
        label.set_color(Color::rgba(220, 220, 220, 255));
        label
    }

    pub fn hint(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_font_size(12.0);
        label.set_color(Color::rgba(150, 150, 160, 255));
        label
    }

    pub fn error(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(250, 100, 100, 255));
        label
    }

    pub fn success(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(100, 250, 100, 255));
        label
    }

    pub fn warning(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(250, 200, 100, 255));
        label
    }

    pub fn highlight(x: f32, y: f32, text: &str) -> Label {
        let mut label = Label::new(x, y, text);
        label.set_color(Color::rgba(100, 150, 250, 255));
        label
    }
}
