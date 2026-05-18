use super::common::LayoutDirection;

pub struct Slider {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub min_value: f32,
    pub max_value: f32,
    pub value: f32,
    pub step: f32,
    pub is_dragging: bool,
    pub is_focused: bool,
    pub orientation: LayoutDirection,
    pub show_value: bool,
}

impl Slider {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            min_value: 0.0,
            max_value: 100.0,
            value: 50.0,
            step: 1.0,
            is_dragging: false,
            is_focused: false,
            orientation: LayoutDirection::Horizontal,
            show_value: true,
        }
    }

    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min_value = min;
        self.max_value = max;
        self.value = self.value.clamp(min, max);
    }

    pub fn set_value(&mut self, value: f32) {
        self.value = value.clamp(self.min_value, self.max_value);
    }

    pub fn set_step(&mut self, step: f32) {
        self.step = step;
    }

    pub fn set_orientation(&mut self, orientation: LayoutDirection) {
        self.orientation = orientation;
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        if mx >= self.x && mx <= self.x + self.width &&
            my >= self.y && my <= self.y + self.height {
            self.is_focused = true;
            self.is_dragging = true;
            self.update_value_from_position(mx, my);
            return true;
        }
        self.is_focused = false;
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if self.is_dragging {
            self.update_value_from_position(mx, my);
        }
    }

    pub fn handle_mouse_release(&mut self) {
        self.is_dragging = false;
    }

    fn update_value_from_position(&mut self, mx: f32, my: f32) {
        let percent = match self.orientation {
            LayoutDirection::Horizontal => {
                ((mx - self.x) / self.width).clamp(0.0, 1.0)
            }
            LayoutDirection::Vertical => {
                ((self.y + self.height - my) / self.height).clamp(0.0, 1.0)
            }
        };

        let raw_value = self.min_value + percent * (self.max_value - self.min_value);
        let stepped_value = (raw_value / self.step).round() * self.step;
        self.set_value(stepped_value);
    }
}
