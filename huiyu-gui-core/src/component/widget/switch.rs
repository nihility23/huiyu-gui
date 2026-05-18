use std::time::Instant;

pub struct Switch {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub checked: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub animation_progress: f32,
    pub is_animating: bool,
    last_animation_time: Instant,
}

impl Switch {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x, y,
            width: 50.0,
            height: 26.0,
            checked: false,
            is_focused: false,
            is_hovered: false,
            animation_progress: 0.0,
            is_animating: false,
            last_animation_time: Instant::now(),
        }
    }

    pub fn set_checked(&mut self, checked: bool) {
        if self.checked != checked {
            self.checked = checked;
            self.start_animation();
        }
    }

    pub fn toggle(&mut self) {
        self.set_checked(!self.checked);
    }

    fn start_animation(&mut self) {
        self.is_animating = true;
        self.animation_progress = 0.0;
        self.last_animation_time = Instant::now();
    }

    pub fn update_animation(&mut self) {
        if !self.is_animating {
            return;
        }
        let elapsed = self.last_animation_time.elapsed().as_secs_f32();
        self.animation_progress = (elapsed * 8.0).min(1.0);
        if self.animation_progress >= 1.0 {
            self.is_animating = false;
        }
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> bool {
        if mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height {
            self.toggle();
            return true;
        }
        false
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        self.is_hovered = mx >= self.x && mx <= self.x + self.width && my >= self.y && my <= self.y + self.height;
    }
}
