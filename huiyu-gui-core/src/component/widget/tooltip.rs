pub struct Tooltip {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub delay_ms: u64,
    pub show_timer: Option<std::time::Instant>,
    pub fade_in_progress: f32,
    pub is_fading: bool,
}

impl Tooltip {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 50.0,
            is_visible: false,
            delay_ms: 500,
            show_timer: None,
            fade_in_progress: 0.0,
            is_fading: false,
        }
    }

    pub fn show_at(&mut self, x: f32, y: f32, text: &str) {
        self.x = x;
        self.y = y;
        self.text = text.to_string();
        self.is_visible = true;
        self.show_timer = Some(std::time::Instant::now());
        self.fade_in_progress = 0.0;
        self.is_fading = true;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
        self.show_timer = None;
        self.is_fading = false;
    }

    pub fn update(&mut self) {
        if self.is_fading && self.is_visible {
            self.fade_in_progress += 0.05;
            if self.fade_in_progress >= 1.0 {
                self.fade_in_progress = 1.0;
                self.is_fading = false;
            }
        }
    }

    pub fn get_opacity(&self) -> f32 {
        self.fade_in_progress.min(1.0)
    }
}
