pub enum UploadStatus {
    Idle,
    Uploading,
    Success,
    Error,
    Canceled,
}

pub struct UploadComponent {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub status: UploadStatus,
    pub is_focused: bool,
    pub is_dragging: bool,
    pub is_hovered: bool,
    pub upload_progress: f32,
    pub uploaded_files: Vec<String>,
    pub max_files: usize,
    pub max_file_size: u64,
    pub allowed_extensions: Vec<String>,
    pub error_message: Option<String>,
}

impl UploadComponent {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            status: UploadStatus::Idle,
            is_focused: false,
            is_dragging: false,
            is_hovered: false,
            upload_progress: 0.0,
            uploaded_files: Vec::new(),
            max_files: 10,
            max_file_size: 10_000_000, // 10MB
            allowed_extensions: Vec::new(),
            error_message: None,
        }
    }

    pub fn set_allowed_extensions(&mut self, extensions: Vec<&str>) {
        self.allowed_extensions = extensions.iter().map(|&s| s.to_string()).collect();
    }

    pub fn add_file(&mut self, filename: &str) -> bool {
        if self.uploaded_files.len() >= self.max_files {
            self.error_message = Some("Maximum number of files reached".to_string());
            return false;
        }
        self.uploaded_files.push(filename.to_string());
        self.error_message = None;
        true
    }

    pub fn remove_file(&mut self, index: usize) {
        if index < self.uploaded_files.len() {
            self.uploaded_files.remove(index);
        }
    }

    pub fn clear(&mut self) {
        self.uploaded_files.clear();
        self.status = UploadStatus::Idle;
        self.upload_progress = 0.0;
        self.error_message = None;
    }

    pub fn start_upload(&mut self) {
        self.status = UploadStatus::Uploading;
        self.upload_progress = 0.0;
    }

    pub fn set_progress(&mut self, progress: f32) {
        self.upload_progress = progress.clamp(0.0, 100.0);
    }

    pub fn complete(&mut self) {
        self.status = UploadStatus::Success;
        self.upload_progress = 100.0;
    }

    pub fn error(&mut self, message: &str) {
        self.status = UploadStatus::Error;
        self.error_message = Some(message.to_string());
    }

    pub fn cancel(&mut self) {
        self.status = UploadStatus::Canceled;
    }
}
