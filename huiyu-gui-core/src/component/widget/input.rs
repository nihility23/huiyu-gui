use huiyu_gui_ui::style::color::Color;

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
