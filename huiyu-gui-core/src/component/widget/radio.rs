pub struct RadioButton {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub label: String,
    pub selected: bool,
    pub group_id: usize,
    pub is_focused: bool,
    pub is_hovered: bool,
}

impl RadioButton {
    pub fn new(x: f32, y: f32, radius: f32, label: &str, group_id: usize) -> Self {
        Self {
            x, y, radius,
            label: label.to_string(),
            selected: false,
            group_id,
            is_focused: false,
            is_hovered: false,
        }
    }

    pub fn set_selected(&mut self, selected: bool) {
        self.selected = selected;
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let dx = mx - (self.x + self.radius);
        let dy = my - (self.y + self.radius);
        let distance = (dx * dx + dy * dy).sqrt();

        let label_width = self.label.len() as f32 * 8.0;
        if distance <= self.radius ||
            (mx >= self.x + self.radius * 2.0 + 5.0 &&
                mx <= self.x + self.radius * 2.0 + 5.0 + label_width &&
                my >= self.y && my <= self.y + self.radius * 2.0) {
            self.set_selected(true);
            return true;
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        let dx = mx - (self.x + self.radius);
        let dy = my - (self.y + self.radius);
        let distance = (dx * dx + dy * dy).sqrt();

        let label_width = self.label.len() as f32 * 8.0;
        self.is_hovered = distance <= self.radius ||
            (mx >= self.x + self.radius * 2.0 + 5.0 &&
                mx <= self.x + self.radius * 2.0 + 5.0 + label_width &&
                my >= self.y && my <= self.y + self.radius * 2.0);
    }
}

// RadioGroup
pub struct RadioGroup {
    pub radios: Vec<RadioButton>,
    pub selected_index: Option<usize>,
    pub x: f32,
    pub y: f32,
    pub spacing: f32,
}

impl RadioGroup {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            radios: Vec::new(),
            selected_index: None,
            x, y,
            spacing: 35.0,
        }
    }

    pub fn add_radio(&mut self, label: &str) -> usize {
        let index = self.radios.len();
        let radio_y = self.y + index as f32 * self.spacing;
        self.radios.push(RadioButton::new(self.x, radio_y, 10.0, label, index));
        index
    }

    pub fn select(&mut self, index: usize) {
        if index >= self.radios.len() {
            return;
        }

        if let Some(selected) = self.selected_index {
            if selected == index {
                return;
            }
            self.radios[selected].set_selected(false);
        }

        self.selected_index = Some(index);
        self.radios[index].set_selected(true);
    }

    pub fn get_selected(&self) -> Option<usize> {
        self.selected_index
    }

    pub fn get_selected_label(&self) -> Option<String> {
        self.selected_index.map(|i| self.radios[i].label.clone())
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        for (i, radio) in self.radios.iter_mut().enumerate() {
            if radio.handle_mouse_click(mx, my) {
                self.select(i);
                return true;
            }
        }
        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        for radio in &mut self.radios {
            radio.handle_mouse_move(mx, my);
        }
    }
}
