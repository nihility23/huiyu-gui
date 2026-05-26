use winit::keyboard::Key;
use crate::common::global::Mouse;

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

#[derive(Debug, Clone)]
pub struct Event<T = String> {
    pub event_type: EventType,
    pub widget_id: u64,
    pub value: Option<T>,
    pub old_value: Option<T>,
}

impl<T> Event<T> {
    pub fn new(event_type: EventType, widget_id: u64) -> Self {
        Self {
            event_type,
            widget_id,
            value: None,
            old_value: None,
        }
    }

    pub fn with_value(mut self, value: T) -> Self {
        self.value = Some(value);
        self
    }

    pub fn with_old_value(mut self, old_value: T) -> Self {
        self.old_value = Some(old_value);
        self
    }

    pub fn with_value_opt(mut self, value: Option<T>) -> Self {
        self.value = value;
        self
    }

    pub fn with_old_value_opt(mut self, old_value: Option<T>) -> Self {
        self.old_value = old_value;
        self
    }

    pub fn map_value<U, F: Fn(&T) -> U>(&self, f: F) -> Event<U> {
        Event {
            event_type: self.event_type,
            widget_id: self.widget_id,
            value: self.value.as_ref().map(&f),
            old_value: self.old_value.as_ref().map(&f),
        }
    }
}

impl<T: Clone> Event<T> {
    pub fn with_value_cloned(&self) -> Self {
        Self {
            event_type: self.event_type,
            widget_id: self.widget_id,
            value: self.value.clone(),
            old_value: self.old_value.clone(),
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
    MouseWheelEvent(WindowId, f32, f32),
    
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
