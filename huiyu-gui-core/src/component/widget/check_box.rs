use std::time::Instant;

pub struct CheckBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub label: String,
    pub checked: bool,
    pub is_focused: bool,
    pub is_hovered: bool,
    pub animation_progress: f32,
    pub is_animating: bool,
    last_animation_time: Instant,
}

impl CheckBox {
    pub fn new(x: f32, y: f32, label: &str) -> Self {
        Self {
            x, y,
            width: 20.0,
            height: 20.0,
            label: label.to_string(),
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
        self.animation_progress = (elapsed * 10.0).min(1.0);

        if self.animation_progress >= 1.0 {
            self.is_animating = false;
        }
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if mx >= self.x && mx <= self.x + self.width + (self.label.len() as f32 * 8.0) + 5.0 &&
            my >= self.y && my <= self.y + self.height {
            self.toggle();
            return true;
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        self.is_hovered = mx >= self.x && mx <= self.x + self.width + (self.label.len() as f32 * 8.0) + 5.0 &&
            my >= self.y && my <= self.y + self.height;
    }
}

// CheckBoxGroup
pub struct CheckBoxGroup {
    pub check_boxes: Vec<CheckBox>,
    pub x: f32,
    pub y: f32,
    pub spacing: f32,
}

impl CheckBoxGroup {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            check_boxes: Vec::new(),
            x, y,
            spacing: 30.0,
        }
    }

    pub fn add_check_box(&mut self, label: &str) -> usize {
        let index = self.check_boxes.len();
        let cb_y = self.y + index as f32 * self.spacing;
        self.check_boxes.push(CheckBox::new(self.x, cb_y, label));
        index
    }

    pub fn get_checked(&self) -> Vec<bool> {
        self.check_boxes.iter().map(|cb| cb.checked).collect()
    }

    pub fn get_checked_indices(&self) -> Vec<usize> {
        self.check_boxes.iter()
            .enumerate()
            .filter(|(_, cb)| cb.checked)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        for check_box in &mut self.check_boxes {
            if check_box.handle_mouse_click(mx, my) {
                return true;
            }
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        for check_box in &mut self.check_boxes {
            check_box.handle_mouse_move(mx, my);
        }
    }

    pub fn update_animation(&mut self) {
        for check_box in &mut self.check_boxes {
            check_box.update_animation();
        }
    }
}
