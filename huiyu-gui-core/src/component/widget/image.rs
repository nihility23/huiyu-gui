#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ImageFit {
    Contain,
    Cover,
    Fill,
    None,
}

pub struct Image {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub data: Option<Vec<u8>>,
    pub fit: ImageFit,
    pub border_radius: f32,
    pub is_loading: bool,
    pub load_error: bool,
}

impl Image {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            data: None,
            fit: ImageFit::Contain,
            border_radius: 0.0,
            is_loading: false,
            load_error: false,
        }
    }

    pub fn set_fit(&mut self, fit: ImageFit) {
        self.fit = fit;
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = radius;
    }

    pub fn load_from_bytes(&mut self, data: Vec<u8>) {
        self.data = Some(data);
        self.is_loading = false;
        self.load_error = false;
    }
}

#[cfg(feature = "tiny-skia")]
impl Image {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        let image_rect = tiny_skia::Rect::from_xywh(self.x, self.y, self.width, self.height).unwrap();
        let mut paint = tiny_skia::Paint::default();

        // 占位背景
        if self.is_loading {
            paint.set_color(tiny_skia::Color::from_rgba8(60, 60, 65, 255));
            pixmap.fill_rect(image_rect, &paint, tiny_skia::Transform::identity(), None);
            self.render_text(font, pixmap, "⏳ Loading...", self.x + self.width/2.0 - 40.0, self.y + self.height/2.0 + 5.0, 14.0,
                      tiny_skia::Color::from_rgba8(150, 150, 160, 255));
        } else if self.load_error {
            paint.set_color(tiny_skia::Color::from_rgba8(80, 60, 60, 255));
            pixmap.fill_rect(image_rect, &paint, tiny_skia::Transform::identity(), None);
            self.render_text(font, pixmap, "✗ Load failed", self.x + self.width/2.0 - 40.0, self.y + self.height/2.0 + 5.0, 14.0,
                      tiny_skia::Color::from_rgba8(200, 100, 100, 255));
        } else if let Some(_data) = &self.data {
            paint.set_color(tiny_skia::Color::from_rgba8(70, 70, 80, 255));
            pixmap.fill_rect(image_rect, &paint, tiny_skia::Transform::identity(), None);

            // 模拟图片内容（实际应该解码并绘制真实图片）
            let color = tiny_skia::Color::from_rgba8(100, 150, 250, 200);
            paint.set_color(color);
            match self.fit {
                ImageFit::Contain => {
                    let size = self.width.min(self.height);
                    let img_rect = tiny_skia::Rect::from_xywh(
                        self.x + (self.width - size)/2.0,
                        self.y + (self.height - size)/2.0,
                        size, size
                    ).unwrap();
                    pixmap.fill_rect(img_rect, &paint, tiny_skia::Transform::identity(), None);
                }
                ImageFit::Cover => {
                    pixmap.fill_rect(image_rect, &paint, tiny_skia::Transform::identity(), None);
                }
                _ => {
                    pixmap.fill_rect(image_rect, &paint, tiny_skia::Transform::identity(), None);
                }
            }
            self.render_text(font, pixmap, "🖼️", self.x + self.width/2.0 - 8.0, self.y + self.height/2.0 + 8.0, 16.0,
                      tiny_skia::Color::from_rgba8(255, 255, 255, 255));
        } else {
            paint.set_color(tiny_skia::Color::from_rgba8(60, 60, 65, 255));
            pixmap.fill_rect(image_rect, &paint, tiny_skia::Transform::identity(), None);
            self.render_text(font, pixmap, "🖼️ No image", self.x + self.width/2.0 - 40.0, self.y + self.height/2.0 + 5.0, 14.0,
                      tiny_skia::Color::from_rgba8(150, 150, 160, 255));
        }

        // 边框
        let border_width = 1.0;
        paint.set_color(tiny_skia::Color::from_rgba8(100, 100, 110, 255));
        let top_rect = tiny_skia::Rect::from_xywh(self.x, self.y, self.width, border_width).unwrap();
        pixmap.fill_rect(top_rect, &paint, tiny_skia::Transform::identity(), None);
        let bottom_rect = tiny_skia::Rect::from_xywh(self.x, self.y + self.height - border_width, self.width, border_width).unwrap();
        pixmap.fill_rect(bottom_rect, &paint, tiny_skia::Transform::identity(), None);
        let left_rect = tiny_skia::Rect::from_xywh(self.x, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(left_rect, &paint, tiny_skia::Transform::identity(), None);
        let right_rect = tiny_skia::Rect::from_xywh(self.x + self.width - border_width, self.y, border_width, self.height).unwrap();
        pixmap.fill_rect(right_rect, &paint, tiny_skia::Transform::identity(), None);
    }

    fn render_text(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap, text: &str, x: f32, y: f32, font_size: f32, color: tiny_skia::Color) {
        if let Some(font) = font {
            let mut current_x = x;

            for c in text.chars() {
                let (metrics, bitmap) = font.rasterize(c, font_size);

                let char_x = current_x + metrics.xmin as f32;
                let char_y = y - metrics.ymin as f32 - metrics.height as f32;

                for (pix_idx, &alpha_val) in bitmap.iter().enumerate() {
                    if alpha_val == 0 {
                        continue;
                    }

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

                current_x += metrics.advance_width;
            }
        } else {
            let mut paint = tiny_skia::Paint::default();
            paint.set_color(color);

            for (i, _ch) in text.chars().enumerate() {
                let char_rect = tiny_skia::Rect::from_xywh(
                    x + (i as f32) * font_size * 0.6, 
                    y - font_size / 2.0, 
                    font_size * 0.6 - 1.0, 
                    font_size
                ).unwrap();
                pixmap.fill_rect(char_rect, &paint, tiny_skia::Transform::identity(), None);
            }
        }
    }
}
