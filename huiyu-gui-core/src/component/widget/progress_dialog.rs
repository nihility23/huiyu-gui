pub struct ProgressDialog {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub is_modal: bool,
    pub title: String,
    pub message: String,
    pub progress: f32,
    pub min_value: f32,
    pub max_value: f32,
    pub show_percentage: bool,
    pub cancel_button: bool,
    pub is_canceled: bool,
}

impl ProgressDialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            is_visible: false,
            is_modal: true,
            title: "Progress".to_string(),
            message: "Working...".to_string(),
            progress: 0.0,
            min_value: 0.0,
            max_value: 100.0,
            show_percentage: true,
            cancel_button: true,
            is_canceled: false,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn with_message(mut self, message: &str) -> Self {
        self.message = message.to_string();
        self
    }

    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min_value = min;
        self.max_value = max;
    }

    pub fn set_progress(&mut self, value: f32) {
        self.progress = value.clamp(self.min_value, self.max_value);
    }

    pub fn set_message(&mut self, message: &str) {
        self.message = message.to_string();
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.is_canceled = false;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn cancel(&mut self) {
        self.is_canceled = true;
    }

    pub fn get_percentage(&self) -> f32 {
        let range = self.max_value - self.min_value;
        if range == 0.0 {
            return 0.0;
        }
        (self.progress - self.min_value) / range * 100.0
    }
}
