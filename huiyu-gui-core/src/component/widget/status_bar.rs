use crate::component::widget::common::Alignment;
use std::time::{Instant, Duration};

pub struct StatusPanel {
    pub content: String,
    pub width: f32,
    pub align: Alignment,
}

impl StatusPanel {
    pub fn new(content: &str, width: f32) -> Self {
        Self {
            content: content.to_string(),
            width,
            align: Alignment::Start,
        }
    }

    pub fn with_alignment(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }
}

pub struct StatusBar {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub panels: Vec<StatusPanel>,
    temporary_message: Option<String>,
    message_timeout: Option<Instant>,
    pub is_visible: bool,
}

impl StatusBar {
    pub fn new(x: f32, y: f32, width: f32) -> Self {
        Self {
            x, y,
            width,
            height: 25.0,
            panels: Vec::new(),
            temporary_message: None,
            message_timeout: None,
            is_visible: true,
        }
    }

    pub fn add_panel(&mut self, content: &str, width: f32) {
        self.panels.push(StatusPanel::new(content, width));
    }

    pub fn add_panel_with_align(&mut self, content: &str, width: f32, align: Alignment) {
        self.panels.push(StatusPanel::new(content, width).with_alignment(align));
    }

    pub fn set_panel_text(&mut self, index: usize, text: &str) {
        if index < self.panels.len() {
            self.panels[index].content = text.to_string();
        }
    }

    pub fn show_message(&mut self, message: &str, duration_ms: u64) {
        self.temporary_message = Some(message.to_string());
        self.message_timeout = Some(Instant::now() + Duration::from_millis(duration_ms));
    }

    pub fn clear_message(&mut self) {
        self.temporary_message = None;
        self.message_timeout = None;
    }

    pub fn update(&mut self) {
        if let Some(timeout) = self.message_timeout {
            if Instant::now() >= timeout {
                self.clear_message();
            }
        }
    }

    pub fn get_temporary_message(&self) -> Option<&String> {
        self.temporary_message.as_ref()
    }
}
