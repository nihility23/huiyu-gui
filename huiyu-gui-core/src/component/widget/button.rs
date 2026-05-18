pub struct Button {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_disabled: bool,
}

impl Button {
    pub fn new(x: f32, y: f32, width: f32, height: f32, label: &str) -> Self {
        Self {
            x, y, width, height,
            label: label.to_string(),
            is_hovered: false,
            is_pressed: false,
            is_disabled: false,
        }
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = !self.is_disabled && mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }

    pub fn handle_press(&mut self, mx: f32, my: f32) -> bool {
        if self.is_disabled {
            return false;
        }
        let in_rect = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
        self.is_pressed = in_rect;
        in_rect
    }

    pub fn handle_release(&mut self) {
        self.is_pressed = false;
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_disabled = !enabled;
    }

    pub fn is_enabled(&self) -> bool {
        !self.is_disabled
    }
}
