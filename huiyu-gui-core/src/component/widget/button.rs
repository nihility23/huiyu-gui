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
        let text_x = self.x + (self.width - self.get_text_width(font, &self.label, 14.0)) / 2.0;
        let text_y = self.y + (self.height + 14.0) / 2.0;
        self.render_text(font, pixmap, &self.label, text_x, text_y, 14.0, text_color);
    }

    fn render_text(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap, text: &str, x: f32, y: f32, font_size: f32, color: tiny_skia::Color) {
        if let Some(font) = font {
            let mut cursor_x = x;
            for c in text.chars() {
                let (metrics, bitmap) = font.rasterize(c, font_size);
                let char_x = cursor_x + metrics.xmin as f32;
                let char_y = y - metrics.ymin as f32 - metrics.height as f32;

                for (pix_idx, &alpha_val) in bitmap.iter().enumerate() {
                    let px = char_x as i32 + (pix_idx % metrics.width) as i32;
                    let py = char_y as i32 + (pix_idx / metrics.width) as i32;

                    if px >= 0 && px < pixmap.width() as i32 && py >= 0 && py < pixmap.height() as i32 {
                        let data_idx = (py as usize * pixmap.width() as usize + px as usize) * 4;
                        let alpha = alpha_val as f32 / 255.0;
                        
                        let r = color.red() as f32 * alpha + pixmap.data()[data_idx] as f32 * (1.0 - alpha);
                        let g = color.green() as f32 * alpha + pixmap.data()[data_idx + 1] as f32 * (1.0 - alpha);
                        let b = color.blue() as f32 * alpha + pixmap.data()[data_idx + 2] as f32 * (1.0 - alpha);
                        let a = color.alpha() as f32 * alpha + pixmap.data()[data_idx + 3] as f32 * (1.0 - alpha);

                        pixmap.data_mut()[data_idx] = r as u8;
                        pixmap.data_mut()[data_idx + 1] = g as u8;
                        pixmap.data_mut()[data_idx + 2] = b as u8;
                        pixmap.data_mut()[data_idx + 3] = a as u8;
                    }
                }
                cursor_x += metrics.advance_width;
            }
        } else {
            let char_width = font_size * 0.6;
            let mut paint = Paint::default();
            paint.set_color(color);
            
            for (i, _c) in text.chars().enumerate() {
                let char_x = x + (i as f32) * char_width;
                let char_rect = Rect::from_xywh(char_x, y - font_size / 2.0, char_width - 1.0, font_size).unwrap();
                pixmap.fill_rect(char_rect, &paint, tiny_skia::Transform::identity(), None);
            }
        }
    }

    fn get_text_width(&self, font: &Option<Arc<Font>>, text: &str, font_size: f32) -> f32 {
        if let Some(font) = font {
            let mut width = 0.0;
            for c in text.chars() {
                let (metrics, _) = font.rasterize(c, font_size);
                width += metrics.advance_width;
            }
            width
        } else {
            (text.len() as f32) * font_size * 0.6
        }
    }
}
