use huiyu_gui_ui::style::color::Color;
#[cfg(feature = "tiny-skia")]
use tiny_skia::{Pixmap, Paint, Rect};
#[cfg(feature = "tiny-skia")]
use std::sync::Arc;
#[cfg(feature = "tiny-skia")]
use fontdue::Font;

#[derive(Debug, Clone)]
pub struct Input {
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub opacity: u8,
    pub visible: bool,
    pub padding_left: f32,
    pub padding_right: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
    pub text: String,
    pub cursor: usize,
    pub selection_start: Option<usize>,
    pub selection_end: Option<usize>,
    pub text_align: TextAlign,
    pub font_size: f32,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_readonly: bool,
    pub is_multiline: bool,
    pub background_color: Option<Color>,
    pub foreground_color: Color,
    pub cursor_color: Color,
    pub selection_color: Color,
    pub placeholder: String,
    pub placeholder_color: Color,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl Default for Input {
    fn default() -> Self {
        Self {
            id: 0,
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 40.0,
            opacity: 255,
            visible: true,
            padding_left: 8.0,
            padding_right: 8.0,
            padding_top: 8.0,
            padding_bottom: 8.0,
            text: String::new(),
            cursor: 0,
            selection_start: None,
            selection_end: None,
            text_align: TextAlign::Left,
            font_size: 14.0,
            is_focused: false,
            is_hovered: false,
            is_pressed: false,
            is_readonly: false,
            is_multiline: false,
            background_color: Some(Color::rgb(50, 50, 55)),
            foreground_color: Color::rgb(220, 220, 220),
            cursor_color: Color::rgb(100, 150, 250),
            selection_color: Color::rgba(100, 150, 250, 128),
            placeholder: "Enter text...".to_string(),
            placeholder_color: Color::rgb(120, 120, 120),
        }
    }
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
        self.cursor = self.text.len();
        self.selection_start = None;
        self.selection_end = None;
    }

    pub fn insert_char(&mut self, c: char) {
        if self.is_readonly {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
        }
        
        self.text.insert(self.cursor, c);
        self.cursor += c.len_utf8();
    }

    pub fn backspace(&mut self) {
        if self.is_readonly || self.cursor == 0 {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        
        let mut char_indices = self.text.char_indices().rev();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx < self.cursor) {
            self.text.remove(idx);
            self.cursor = idx;
        }
    }

    pub fn delete(&mut self) {
        if self.is_readonly || self.cursor >= self.text.len() {
            return;
        }
        
        if self.selection_start.is_some() && self.selection_end.is_some() {
            self.delete_selection();
            return;
        }
        
        let mut char_indices = self.text.char_indices();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx == self.cursor) {
            self.text.remove(idx);
        }
    }

    pub fn move_cursor_left(&mut self) {
        let mut char_indices = self.text.char_indices().rev();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx < self.cursor) {
            self.cursor = idx;
        }
    }

    pub fn move_cursor_right(&mut self) {
        let mut char_indices = self.text.char_indices();
        if let Some((idx, _)) = char_indices.find(|(idx, _)| *idx > self.cursor) {
            self.cursor = idx;
        } else {
            self.cursor = self.text.len();
        }
    }

    pub fn move_cursor_home(&mut self) {
        self.cursor = 0;
    }

    pub fn move_cursor_end(&mut self) {
        self.cursor = self.text.len();
    }

    fn delete_selection(&mut self) {
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end {
                (start, end)
            } else {
                (end, start)
            };
            self.text.drain(min..max);
            self.cursor = min;
        }
        self.selection_start = None;
        self.selection_end = None;
    }
}

#[cfg(feature = "tiny-skia")]
impl Input {
    pub fn render(&self, font: &Option<Arc<Font>>, pixmap: &mut Pixmap) {
        if !self.visible {
            return;
        }

        // 背景
        let bg_color = if let Some(color) = self.background_color {
            tiny_skia::Color::from_rgba8(color.red, color.green, color.blue, self.opacity)
        } else {
            tiny_skia::Color::from_rgba8(50, 50, 55, self.opacity)
        };

        let bg_rect = Rect::from_xywh(self.x, self.y, self.width, self.height).unwrap();
        let mut paint = Paint::default();
        paint.set_color(bg_color);
        pixmap.fill_rect(bg_rect, &paint, tiny_skia::Transform::identity(), None);

        // 边框
        let border_width = 1.5;
        let border_color = if self.is_focused {
            tiny_skia::Color::from_rgba8(100, 150, 250, 255)
        } else if self.is_hovered {
            tiny_skia::Color::from_rgba8(100, 100, 110, 255)
        } else {
            tiny_skia::Color::from_rgba8(80, 80, 90, 255)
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

        let text_x = self.x + self.padding_left;
        let text_y = self.y + (self.height + self.font_size) / 2.0 - self.padding_top;

        // 选中区域
        if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
            let (min, max) = if start <= end { (start, end) } else { (end, start) };
            let before_selection = &self.text[0..min];
            let selection_text = &self.text[min..max];
            
            let before_width = self.get_text_width(font, before_selection, self.font_size);
            let selection_width = self.get_text_width(font, selection_text, self.font_size);
            
            let sel_rect = Rect::from_xywh(
                text_x + before_width,
                self.y + self.padding_top,
                selection_width,
                self.height - self.padding_top - self.padding_bottom
            ).unwrap();
            let sel_color = tiny_skia::Color::from_rgba8(
                self.selection_color.red,
                self.selection_color.green,
                self.selection_color.blue,
                self.selection_color.alpha
            );
            paint.set_color(sel_color);
            pixmap.fill_rect(sel_rect, &paint, tiny_skia::Transform::identity(), None);
        }

        // 文本渲染
        if self.text.is_empty() {
            // 占位符
            let placeholder_color = tiny_skia::Color::from_rgba8(
                self.placeholder_color.red,
                self.placeholder_color.green,
                self.placeholder_color.blue,
                self.opacity
            );
            self.render_text(font, pixmap, &self.placeholder, text_x, text_y, self.font_size, placeholder_color);
        } else {
            // 实际文本
            let text_color = tiny_skia::Color::from_rgba8(
                self.foreground_color.red,
                self.foreground_color.green,
                self.foreground_color.blue,
                self.opacity
            );
            self.render_text(font, pixmap, &self.text, text_x, text_y, self.font_size, text_color);

            // 光标
            if self.is_focused {
                let cursor_x = text_x + self.get_text_width(font, &self.text[0..self.cursor], self.font_size);
                let cursor_color = tiny_skia::Color::from_rgba8(
                    self.cursor_color.red,
                    self.cursor_color.green,
                    self.cursor_color.blue,
                    255
                );
                let cursor_rect = Rect::from_xywh(
                    cursor_x,
                    self.y + self.padding_top,
                    2.0,
                    self.height - self.padding_top - self.padding_bottom
                ).unwrap();
                paint.set_color(cursor_color);
                pixmap.fill_rect(cursor_rect, &paint, tiny_skia::Transform::identity(), None);
            }
        }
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
