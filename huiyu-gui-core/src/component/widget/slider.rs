use super::common::LayoutDirection;
#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

pub struct Slider {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub min_value: f32,
    pub max_value: f32,
    pub value: f32,
    pub step: f32,
    pub is_dragging: bool,
    pub is_focused: bool,
    pub orientation: LayoutDirection,
    pub show_value: bool,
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

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if mx >= self.x && mx <= self.x + self.width &&
            my >= self.y && my <= self.y + self.height {
            self.is_focused = true;
            self.is_dragging = true;
            self.update_value_from_position(mx, my);
            return true;
        }
        self.is_focused = false;
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if self.is_dragging {
            self.update_value_from_position(mx, my);
        }
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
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
}

#[cfg(feature = "tiny-skia")]
impl Slider {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        // 轨道
        let track_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                tiny_skia::Rect::from_xywh(self.x, self.y + self.height/2.0 - 3.0, self.width, 6.0).unwrap()
            }
            LayoutDirection::Vertical => {
                tiny_skia::Rect::from_xywh(self.x + self.width/2.0 - 3.0, self.y, 6.0, self.height).unwrap()
            }
        };

        let mut paint = tiny_skia::Paint::default();
        paint.set_color(tiny_skia::Color::from_rgba8(60, 60, 65, 255));
        pixmap.fill_rect(track_rect, &paint, tiny_skia::Transform::identity(), None);

        // 已填充部分
        let percent = (self.value - self.min_value) / (self.max_value - self.min_value);
        let filled_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                tiny_skia::Rect::from_xywh(self.x, self.y + self.height/2.0 - 3.0, self.width * percent, 6.0).unwrap()
            }
            LayoutDirection::Vertical => {
                let filled_height = self.height * percent;
                tiny_skia::Rect::from_xywh(self.x + self.width/2.0 - 3.0, self.y + self.height - filled_height, 6.0, filled_height).unwrap()
            }
        };

        paint.set_color(tiny_skia::Color::from_rgba8(100, 150, 250, 255));
        pixmap.fill_rect(filled_rect, &paint, tiny_skia::Transform::identity(), None);

        // 滑块按钮
        let handle_pos = match self.orientation {
            LayoutDirection::Horizontal => self.x + self.width * percent,
            LayoutDirection::Vertical => self.y + self.height * (1.0 - percent),
        };

        let handle_rect = match self.orientation {
            LayoutDirection::Horizontal => {
                tiny_skia::Rect::from_xywh(handle_pos - 8.0, self.y, 16.0, self.height).unwrap()
            }
            LayoutDirection::Vertical => {
                tiny_skia::Rect::from_xywh(self.x, handle_pos - 8.0, self.width, 16.0).unwrap()
            }
        };

        let handle_color = if self.is_focused || self.is_dragging {
            tiny_skia::Color::from_rgba8(150, 200, 255, 255)
        } else {
            tiny_skia::Color::from_rgba8(100, 100, 110, 255)
        };

        paint.set_color(handle_color);
        pixmap.fill_rect(handle_rect, &paint, tiny_skia::Transform::identity(), None);

        // 边框
        let border_width = 1.0;
        paint.set_color(tiny_skia::Color::from_rgba8(120, 120, 130, 255));
        let h_top = tiny_skia::Rect::from_xywh(handle_rect.x(), handle_rect.y(), handle_rect.width(), border_width).unwrap();
        pixmap.fill_rect(h_top, &paint, tiny_skia::Transform::identity(), None);
        let h_bottom = tiny_skia::Rect::from_xywh(handle_rect.x(), handle_rect.y() + handle_rect.height() - border_width, handle_rect.width(), border_width).unwrap();
        pixmap.fill_rect(h_bottom, &paint, tiny_skia::Transform::identity(), None);
        let h_left = tiny_skia::Rect::from_xywh(handle_rect.x(), handle_rect.y(), border_width, handle_rect.height()).unwrap();
        pixmap.fill_rect(h_left, &paint, tiny_skia::Transform::identity(), None);
        let h_right = tiny_skia::Rect::from_xywh(handle_rect.x() + handle_rect.width() - border_width, handle_rect.y(), border_width, handle_rect.height()).unwrap();
        pixmap.fill_rect(h_right, &paint, tiny_skia::Transform::identity(), None);

        // 显示数值
        if self.show_value {
            let value_text = format!("{:.0}", self.value);
            let text_x = match self.orientation {
                LayoutDirection::Horizontal => self.x + self.width + 10.0,
                LayoutDirection::Vertical => self.x + self.width + 10.0,
            };
            let text_y = self.y + self.height/2.0 + 5.0;
            self.render_text(font, pixmap, &value_text, text_x, text_y, 14.0, tiny_skia::Color::from_rgba8(220, 220, 220, 255));
        }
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
