#[derive(Clone)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
}

impl SelectOption {
    pub fn new(label: &str, value: &str) -> Self {
        Self {
            label: label.to_string(),
            value: value.to_string(),
        }
    }
}

pub struct Select {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    options: Vec<SelectOption>,
    pub selected_index: usize,
    pub is_expanded: bool,
    pub is_focused: bool,
    hovered_index: Option<usize>,
}

impl Select {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            options: Vec::new(),
            selected_index: 0,
            is_expanded: false,
            is_focused: false,
            hovered_index: None,
        }
    }

    pub fn add_option(&mut self, label: &str, value: &str) {
        self.options.push(SelectOption::new(label, value));
    }

    pub fn add_options(&mut self, options: Vec<(String, String)>) {
        for (label, value) in options {
            self.options.push(SelectOption::new(&label, &value));
        }
    }

    pub fn get_selected(&self) -> Option<&SelectOption> {
        self.options.get(self.selected_index)
    }

    pub fn get_selected_value(&self) -> Option<&str> {
        self.options.get(self.selected_index).map(|opt| opt.value.as_str())
    }

    pub fn get_selected_label(&self) -> Option<&str> {
        self.options.get(self.selected_index).map(|opt| opt.label.as_str())
    }

    pub fn select_by_index(&mut self, index: usize) {
        if index < self.options.len() {
            self.selected_index = index;
        }
    }

    pub fn select_by_value(&mut self, value: &str) -> bool {
        if let Some(index) = self.options.iter().position(|opt| opt.value == value) {
            self.selected_index = index;
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.options.clear();
        self.selected_index = 0;
        self.is_expanded = false;
    }

    pub fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool {
        let in_main = mx >= self.x && mx <= self.x + self.width
            && my >= self.y && my <= self.y + self.height;

        if in_main {
            self.is_focused = true;
            self.is_expanded = !self.is_expanded;
            return true;
        }

        if self.is_expanded {
            let list_y = self.y + self.height;
            let list_height = (self.options.len() as f32) * self.height;

            if mx >= self.x && mx <= self.x + self.width
                && my >= list_y && my <= list_y + list_height {
                let clicked_index = ((my - list_y) / self.height) as usize;
                if clicked_index < self.options.len() {
                    self.selected_index = clicked_index;
                    self.is_expanded = false;
                    return true;
                }
            }
        }

        if self.is_expanded || self.is_focused {
            self.is_expanded = false;
            self.is_focused = false;
        }

        false
    }

    pub fn handle_mouse_move(&mut self, mx: f32, my: f32) {
        if !self.is_expanded {
            self.hovered_index = None;
            return;
        }

        let list_y = self.y + self.height;
        let list_height = (self.options.len() as f32) * self.height;

        if mx >= self.x && mx <= self.x + self.width
            && my >= list_y && my <= list_y + list_height {
            let hovered_idx = ((my - list_y) / self.height) as usize;
            if hovered_idx < self.options.len() {
                self.hovered_index = Some(hovered_idx);
            }
        } else {
            self.hovered_index = None;
        }
    }
}
