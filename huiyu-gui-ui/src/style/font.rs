use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    pub family: String,
    pub size: f32,
    pub weight: FontWeight,
    pub style: FontStyle,
    pub data: Option<Arc<Vec<u8>>>,
}

impl Default for Font {
    fn default() -> Self {
        Self {
            family: "Microsoft YaHei".to_string(),
            size: 14.0,
            weight: FontWeight::Normal,
            style: FontStyle::Normal,
            data: None,
        }
    }
}

impl Font {
    pub fn new(family: String, size: f32) -> Self {
        Self {
            family,
            size,
            ..Default::default()
        }
    }

    pub fn with_data(mut self, data: Vec<u8>) -> Self {
        self.data = Some(Arc::new(data));
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontWeight {
    Thin,
    ExtraLight,
    Light,
    #[default]
    Normal,
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontStyle {
    #[default]
    Normal,
    Italic,
    Oblique,
}
