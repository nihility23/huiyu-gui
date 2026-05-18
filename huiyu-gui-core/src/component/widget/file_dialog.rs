pub enum FileDialogMode {
    Open,
    Save,
    Directory,
}

pub struct FileDialog {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub is_visible: bool,
    pub is_modal: bool,
    pub mode: FileDialogMode,
    pub title: String,
    pub current_path: String,
    pub selected_path: Option<String>,
    pub filters: Vec<String>,
    pub current_filter: Option<usize>,
    pub result: Option<FileDialogResult>,
}

pub enum FileDialogResult {
    Ok(String),
    Cancel,
}

impl FileDialog {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            is_visible: false,
            is_modal: true,
            mode: FileDialogMode::Open,
            title: "Select File".to_string(),
            current_path: ".".to_string(),
            selected_path: None,
            filters: Vec::new(),
            current_filter: None,
            result: None,
        }
    }

    pub fn with_mode(mut self, mode: FileDialogMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn add_filter(&mut self, filter: &str) {
        self.filters.push(filter.to_string());
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn set_path(&mut self, path: &str) {
        self.current_path = path.to_string();
    }

    pub fn set_result_ok(&mut self, path: &str) {
        self.result = Some(FileDialogResult::Ok(path.to_string()));
        self.hide();
    }

    pub fn set_result_cancel(&mut self) {
        self.result = Some(FileDialogResult::Cancel);
        self.hide();
    }
}
