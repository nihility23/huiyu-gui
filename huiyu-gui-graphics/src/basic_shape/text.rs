use huiyu_gui_ui::style::font::Font;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Text {
    pub x: i32,
    pub y: i32,
    pub content: String,
    pub font: Font,
    pub max_width: Option<i32>,
    pub max_height: Option<i32>,
}

impl Text {
    pub fn new(x: i32, y: i32, content: String) -> Self {
        Self {
            x,
            y,
            content,
            font: Font::default(),
            max_width: None,
            max_height: None,
        }
    }

    pub fn with_font(mut self, font: Font) -> Self {
        self.font = font;
        self
    }

    pub fn with_max_width(mut self, width: i32) -> Self {
        self.max_width = Some(width);
        self
    }

    pub fn with_max_height(mut self, height: i32) -> Self {
        self.max_height = Some(height);
        self
    }
}
