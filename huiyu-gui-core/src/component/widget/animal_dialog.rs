pub struct AnimalOption {
    pub name: String,
    pub icon: char,
    pub description: String,
}

impl AnimalOption {
    pub fn new(name: &str, icon: char, description: &str) -> Self {
        Self {
            name: name.to_string(),
            icon,
            description: description.to_string(),
        }
    }
}

pub struct AnimalDialog {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub is_modal: bool,
    pub title: String,
    pub animals: Vec<AnimalOption>,
    pub selected_animal: Option<usize>,
    pub result: Option<AnimalDialogResult>,
    pub is_focused: bool,
}

pub enum AnimalDialogResult {
    Ok(usize),
    Cancel,
}

impl AnimalDialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            is_visible: false,
            is_modal: true,
            title: "Select Animal".to_string(),
            animals: Vec::new(),
            selected_animal: None,
            result: None,
            is_focused: false,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn add_animal(&mut self, name: &str, icon: char, description: &str) {
        self.animals.push(AnimalOption::new(name, icon, description));
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.selected_animal = None;
        self.result = None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn select_animal(&mut self, index: usize) {
        if index < self.animals.len() {
            self.selected_animal = Some(index);
        }
    }

    pub fn confirm(&mut self) {
        if let Some(selected) = self.selected_animal {
            self.result = Some(AnimalDialogResult::Ok(selected));
            self.hide();
        }
    }

    pub fn cancel(&mut self) {
        self.result = Some(AnimalDialogResult::Cancel);
        self.hide();
    }
}
