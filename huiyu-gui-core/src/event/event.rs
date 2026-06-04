use winit::keyboard::Key;
use crate::common::global::Mouse;
use huiyu_gui_common::Value;

pub type WindowId = u64;

#[derive(Clone, Debug)]
pub struct Pos {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Debug)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug)]
pub struct TouchPoint {
    pub id: u64,
    pub pos: Pos,
    pub pressure: f32,
}

#[derive(Clone, Debug)]
pub struct DragData {
    pub pos: Pos,
    pub data: String,
}

impl Pos {
    pub fn new(x: f32, y: f32) -> Self {
        Pos { x, y }
    }
}

impl Size {
    pub fn new(width: u32, height: u32) -> Self {
        Size { width, height }
    }
}

impl TouchPoint {
    pub fn new(id: u64, x: f32, y: f32, pressure: f32) -> Self {
        TouchPoint {
            id,
            pos: Pos::new(x, y),
            pressure,
        }
    }
}

impl DragData {
    pub fn new(x: f32, y: f32, data: String) -> Self {
        DragData {
            pos: Pos::new(x, y),
            data,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventType {
    Click,
    Focus,
    Blur,
    Change,
    Input,
    Clear,
    Select,
}

impl EventType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "click" => Some(EventType::Click),
            "focus" => Some(EventType::Focus),
            "blur" => Some(EventType::Blur),
            "change" => Some(EventType::Change),
            "input" => Some(EventType::Input),
            "clear" => Some(EventType::Clear),
            "select" => Some(EventType::Select),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Event {
    pub event_type: EventType,
    pub widget_id: u64,
    pub value: Option<Value>,
    pub old_value: Option<Value>,
    /// List/Radio/Select 等组件点击时的项索引
    pub item_index: Option<usize>,
    /// List 绑定数据时，被点击项的数据值（display_value）
    pub item_data: Option<String>,
    /// List 绑定数据时，被点击项的完整数据（用于回调传参 downcast 为具体结构体）
    pub item_data_any: Option<Box<dyn std::any::Any + Send + Sync>>,
}

// 手动实现 Clone：item_data_any 不参与 clone（仅用于事件分发时一次性传递）
impl Clone for Event {
    fn clone(&self) -> Self {
        Self {
            event_type: self.event_type.clone(),
            widget_id: self.widget_id,
            value: self.value.clone(),
            old_value: self.old_value.clone(),
            item_index: self.item_index,
            item_data: self.item_data.clone(),
            item_data_any: None,
        }
    }
}

impl Event {
    pub fn new(event_type: EventType, widget_id: u64) -> Self {
        Self {
            event_type,
            widget_id,
            value: None,
            old_value: None,
            item_index: None,
            item_data: None,
            item_data_any: None,
        }
    }

    pub fn with_value(mut self, value: impl Into<Value>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn with_old_value(mut self, old_value: impl Into<Value>) -> Self {
        self.old_value = Some(old_value.into());
        self
    }

    pub fn with_value_opt(mut self, value: Option<Value>) -> Self {
        self.value = value;
        self
    }

    pub fn with_old_value_opt(mut self, old_value: Option<Value>) -> Self {
        self.old_value = old_value;
        self
    }

    /// 设置 List/Radio/Select 等组件的项索引和数据值
    pub fn with_item(mut self, index: usize, data: impl Into<String>) -> Self {
        self.item_index = Some(index);
        self.item_data = Some(data.into());
        self
    }

    pub fn with_item_index(mut self, index: usize) -> Self {
        self.item_index = Some(index);
        self
    }

    pub fn with_item_data(mut self, data: impl Into<String>) -> Self {
        self.item_data = Some(data.into());
        self
    }

    /// 设置 List 绑定数据的完整 Any 值（用于回调 downcast 为具体结构体）
    pub fn with_item_any(mut self, data: Box<dyn std::any::Any + Send + Sync>) -> Self {
        self.item_data_any = Some(data);
        self
    }

    pub fn with_value_cloned(&self) -> Self {
        Self {
            event_type: self.event_type,
            widget_id: self.widget_id,
            value: self.value.clone(),
            old_value: self.old_value.clone(),
            item_index: self.item_index,
            item_data: self.item_data.clone(),
            item_data_any: None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum InnerEvent {
    KeyPressEvent(WindowId, Key),
    KeyReleaseEvent(WindowId, Key),
    
    MouseClickEvent(WindowId, Mouse, Pos),
    MouseDbClickEvent(WindowId, Mouse, Pos),
    MousePressedEvent(WindowId, Mouse, Pos),
    MouseReleaseEvent(WindowId, Mouse, Pos),
    MouseMoveEvent(WindowId, Pos),
    MouseEnterEvent(WindowId, Pos),
    MouseLeaveEvent(WindowId),
    MouseWheelEvent(WindowId, f32, f32, f32, f32),
    
    TouchStartEvent(WindowId, Vec<TouchPoint>),
    TouchMoveEvent(WindowId, Vec<TouchPoint>),
    TouchEndEvent(WindowId, Vec<TouchPoint>),
    TouchCancelEvent(WindowId),
    
    WindowResizeEvent(WindowId, Size),
    WindowMoveEvent(WindowId, Pos),
    WindowCloseEvent(WindowId),
    WindowFocusEvent(WindowId),
    WindowBlurEvent(WindowId),
    WindowMinimizeEvent(WindowId),
    WindowMaximizeEvent(WindowId),
    WindowRestoreEvent(WindowId),
    
    DragStartEvent(WindowId, Pos),
    DragMoveEvent(WindowId, Pos),
    DragEndEvent(WindowId, Pos),
    DropEvent(WindowId, Pos, DragData),
    
    FocusInEvent(WindowId),
    FocusOutEvent(WindowId),
}

#[derive(Clone, Debug)]
pub enum UiMessage {
    InnerEvent(WindowId, InnerEvent),
    RenderRequest(WindowId),
    RenderDirtyRequest(WindowId),
    CursorBlinkTick,
    CloseWindow(WindowId),
    UserInput(String),
    NavigateToView { window_id: WindowId, ui_name: String, new_window: bool },
    CreateWindowForView { view_id: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowHandle(pub u64);

impl From<u64> for WindowHandle {
    fn from(id: u64) -> Self {
        WindowHandle(id)
    }
}

impl From<WindowHandle> for u64 {
    fn from(handle: WindowHandle) -> Self {
        handle.0
    }
}
