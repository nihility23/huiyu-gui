use huiyu_gui_common::util::font_util::load_msyh_font;
use huiyu_gui_ui::style::font::Font;
use std::sync::Arc;

pub struct TextInput {
    pub text: String,
    pub font: Option<Font>,
    pub placeholder: String,
    pub cursor_position: usize,
}

impl Default for TextInput {
    fn default() -> Self {
        Self {
            text: String::new(),
            font: None,
            placeholder: String::from("请输入..."),
            cursor_position: 0,
        }
    }
}

impl TextInput {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_text(mut self, text: String) -> Self {
        self.text = text;
        self.cursor_position = self.text.len();
        self
    }

    pub fn with_font(mut self, font: Font) -> Self {
        self.font = Some(font);
        self
    }

    pub fn with_placeholder(mut self, placeholder: String) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// 获取字体，如果没有设置，则从 assets 或系统加载微软雅黑字体
    pub fn get_or_load_font(&mut self) -> Result<Font, String> {
        if let Some(font) = &self.font {
            return Ok(font.clone());
        }

        let font_data = load_msyh_font()?;
        let mut font = Font::default();
        font.data = Some(Arc::new(font_data));
        self.font = Some(font.clone());
        Ok(font)
    }

    pub fn get_text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
        self.cursor_position = self.text.len();
    }

    pub fn insert_char(&mut self, c: char) {
        self.text.insert(self.cursor_position, c);
        self.cursor_position += c.len_utf8();
    }

    pub fn delete_char(&mut self) {
        if self.cursor_position > 0 && !self.text.is_empty() {
            // 找到前一个字符的起始位置
            let chars: Vec<_> = self.text.char_indices().collect();
            if let Some(&(pos, _)) = chars.iter().rev().find(|&&(idx, _)| idx < self.cursor_position) {
                self.text.remove(pos);
                self.cursor_position = pos;
            }
        }
    }

    pub fn move_cursor_left(&mut self) {
        // 查找前一个字符的起始位置
        let chars: Vec<_> = self.text.char_indices().collect();
        if let Some(&(pos, _)) = chars.iter().rev().find(|&&(idx, _)| idx < self.cursor_position) {
            self.cursor_position = pos;
        }
    }

    pub fn move_cursor_right(&mut self) {
        // 查找后一个字符的起始位置
        let chars: Vec<_> = self.text.char_indices().collect();
        if let Some(&(pos, _)) = chars.iter().find(|&&(idx, _)| idx > self.cursor_position) {
            self.cursor_position = pos;
        } else if !self.text.is_empty() {
            // 如果在最后一个字符，移动到字符串末尾
            self.cursor_position = self.text.len();
        }
    }
}
