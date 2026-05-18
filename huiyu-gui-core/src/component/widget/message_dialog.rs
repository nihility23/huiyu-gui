use crate::component::widget::common::MessageType;

pub struct MessageBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub title: String,
    pub message: String,
    pub message_type: MessageType,
    pub is_visible: bool,
    pub is_modal: bool,
    pub result: Option<MessageBoxResult>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MessageBoxResult {
    Ok,
    Cancel,
    Yes,
    No,
    Abort,
    Retry,
    Ignore,
}

impl MessageBox {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            title: "Message".to_string(),
            message: "".to_string(),
            message_type: MessageType::Info,
            is_visible: false,
            is_modal: true,
            result: None,
        }
    }

    pub fn with_title(mut self, title: &str) -> Self {
        self.title = title.to_string();
        self
    }

    pub fn with_message(mut self, message: &str) -> Self {
        self.message = message.to_string();
        self
    }

    pub fn with_type(mut self, msg_type: MessageType) -> Self {
        self.message_type = msg_type;
        self
    }

    pub fn show(&mut self) {
        self.is_visible = true;
        self.result = None;
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn set_result(&mut self, result: MessageBoxResult) {
        self.result = Some(result);
        self.hide();
    }
}
