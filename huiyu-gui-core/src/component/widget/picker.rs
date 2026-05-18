use crate::component::widget::common::LayoutDirection;

pub enum PickerType {
    Color,
    Date,
    Time,
    DateTime,
    Custom(String),
}

pub struct Picker {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub is_expanded: bool,
    pub is_focused: bool,
    pub picker_type: PickerType,
    pub value: Option<String>,
    pub title: String,
    pub direction: LayoutDirection,
}

impl Picker {
    pub fn new(x: f32, y: f32, width: f32, height: f32, picker_type: PickerType) -> Self {
        Self {
            x, y, width, height,
            is_visible: true,
            is_expanded: false,
            is_focused: false,
            picker_type,
            value: None,
            title: "Select".to_string(),
            direction: LayoutDirection::Vertical,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn set_value(&mut self, value: &str) {
        self.value = Some(value.to_string());
    }

    pub fn get_value(&self) -> Option<&String> {
        self.value.as_ref()
    }

    pub fn expand(&mut self) {
        self.is_expanded = true;
    }

    pub fn collapse(&mut self) {
        self.is_expanded = false;
    }

    pub fn toggle(&mut self) {
        self.is_expanded = !self.is_expanded;
    }
}
