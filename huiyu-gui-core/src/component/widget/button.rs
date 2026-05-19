use crate::component::widget::common::render;
#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

pub struct Button {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_disabled: bool,
}

impl Button {
    pub fn new(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            x, y, width, height,
            label: label.to_string(),
            is_hovered: false,
            is_pressed: false,
            is_disabled: false,
        }
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = !self.is_disabled && mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }

    pub fn handle_press(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        let in_rect = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
        self.is_pressed = in_rect;
        in_rect
    }

    pub fn handle_release(&mut self) {
        self.is_pressed = false;
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_disabled = !enabled;
    }

    pub fn is_enabled(&self) -> bool {
        !self.is_disabled
    }
}

#[cfg(feature = "tiny-skia")]
impl Button {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        let bg_color = if self.is_disabled {
            tiny_skia::Color::from_rgba8(60, 60, 65, 255)
        } else if self.is_pressed {
            tiny_skia::Color::from_rgba8(80, 130, 200, 255)
        } else if self.is_hovered {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else {
            tiny_skia::Color::from_rgba8(80, 80, 85, 255)
        };

        let button_rect = Rect::from_xywh(self.x, self.y, self.width, self.height).unwrap();
        let mut paint = Paint::default();
        paint.set_color(bg_color);
        pixmap.fill_rect(button_rect, &paint, tiny_skia::Transform::identity(), None);

        let border_width = 2.0;
        let border_color = if self.is_disabled {
            tiny_skia::Color::from_rgba8(80, 80, 90, 255)
        } else if self.is_pressed {
            tiny_skia::Color::from_rgba8(60, 110, 180, 255)
        } else if self.is_hovered {
            tiny_skia::Color::from_rgba8(120, 170, 255, 255)
        } else {
            tiny_skia::Color::from_rgba8(100, 100, 110, 255)
        };
        paint.set_color(border_color);
        let top_rect = Rect::from_xywh(self.x, self.y, self.width, border_width).unwrap();
        pixmap.fill_rect(top_rect, &paint, tiny_skia::Transform::identity(), None);
        let bottom_rect = Rect::from_xywh(self.x, self.y + self.height - border_width, self.width, border_width).unwrap();
        pixmap.fill_rect(bottom_rect, &paint, tiny_skia::Transform::identity(), None);
        let left_rect = Rect::from_xywh(self.x, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(left_rect, &paint, tiny_skia::Transform::identity(), None);
        let right_rect = Rect::from_xywh(self.x + self.width - border_width, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(right_rect, &paint, tiny_skia::Transform::identity(), None);

        let text_color = if self.is_disabled {
            tiny_skia::Color::from_rgba8(120, 120, 130, 255)
        } else {
            tiny_skia::Color::from_rgba8(255, 255, 255, 255)
        };
        let text_x = self.x + (self.width - render::get_text_width(font, &self.label, 14.0)) / 2.0;
        let text_y = self.y + (self.height + 14.0) / 2.0;
        render::render_text(font, pixmap, &self.label, text_x, text_y, 14.0, text_color);
    }
}
