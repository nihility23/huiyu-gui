pub struct ToolBarButton {
    pub label: String,
    pub icon: Option<char>,
    pub is_hovered: bool,
    pub is_pressed: bool,
    pub is_enabled: bool,
    pub id: usize,
}

impl ToolBarButton {
    pub fn new(label: &str, id: usize) -> Self {
        Self {
            label: label.to_string(),
            icon: None,
            is_hovered: false,
            is_pressed: false,
            is_enabled: true,
            id,
        }
    }

    pub fn with_icon(mut self, icon: char) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.is_enabled = enabled;
    }
}

pub struct ToolBar {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub buttons: Vec<ToolBarButton>,
    pub is_focused: bool,
    button_width: f32,
    spacing: f32,
}

impl ToolBar {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            buttons: Vec::new(),
            is_focused: false,
            button_width: 40.0,
            spacing: 5.0,
        }
    }

    pub fn add_button(&mut self, label: &str, id: usize) {
        self.buttons.push(ToolBarButton::new(label, id));
    }

    pub fn add_button_with_icon(&mut self, label: &str, icon: char, id: usize) {
        let btn = ToolBarButton::new(label, id).with_icon(icon);
        self.buttons.push(btn);
    }

    pub fn handle_click(&mut self, mx: f32, my: f32) -> Option<usize> {
        if mx < self.x || mx > self.x + self.width || my < self.y || my > self.y + self.height {
            return None;
        }

        let mut x_offset = self.x + self.spacing;
        for (i, btn) in self.buttons.iter().enumerate() {
            if mx >= x_offset && mx <= x_offset + self.button_width {
                return Some(btn.id);
            }
            x_offset += self.button_width + self.spacing;
        }

        None
    }

    pub fn handle_hover(&mut self, mx: f32, my: f32) {
        for (i, btn) in self.buttons.iter_mut().enumerate() {
            let mut x_offset = self.x + self.spacing;
            for _ in 0..i {
                x_offset += self.button_width + self.spacing;
            }

            btn.is_hovered = mx >= x_offset && mx <= x_offset + self.button_width
                && my >= self.y && my <= self.y + self.height;
        }
    }
}
