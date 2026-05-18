use huiyu_gui_ui::style::color::Color;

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
