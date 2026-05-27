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

#[derive(Debug, Clone, PartialEq)]
pub enum EventValue {
    Bool(bool),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    ISize(isize),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    USize(usize),
    F32(f32),
    F64(f64),
    Char(char),
    String(String),
}

impl EventValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            EventValue::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_i32(&self) -> Option<i32> {
        match self {
            EventValue::I32(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            EventValue::I64(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            EventValue::U64(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        match self {
            EventValue::F32(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            EventValue::F64(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            EventValue::String(v) => Some(v),
            _ => None,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            EventValue::Bool(v) => v.to_string(),
            EventValue::I8(v) => v.to_string(),
            EventValue::I16(v) => v.to_string(),
            EventValue::I32(v) => v.to_string(),
            EventValue::I64(v) => v.to_string(),
            EventValue::I128(v) => v.to_string(),
            EventValue::ISize(v) => v.to_string(),
            EventValue::U8(v) => v.to_string(),
            EventValue::U16(v) => v.to_string(),
            EventValue::U32(v) => v.to_string(),
            EventValue::U64(v) => v.to_string(),
            EventValue::U128(v) => v.to_string(),
            EventValue::USize(v) => v.to_string(),
            EventValue::F32(v) => v.to_string(),
            EventValue::F64(v) => v.to_string(),
            EventValue::Char(v) => v.to_string(),
            EventValue::String(v) => v.clone(),
        }
    }
}

impl From<bool> for EventValue {
    fn from(v: bool) -> Self { EventValue::Bool(v) }
}

impl From<i8> for EventValue {
    fn from(v: i8) -> Self { EventValue::I8(v) }
}

impl From<i16> for EventValue {
    fn from(v: i16) -> Self { EventValue::I16(v) }
}

impl From<i32> for EventValue {
    fn from(v: i32) -> Self { EventValue::I32(v) }
}

impl From<i64> for EventValue {
    fn from(v: i64) -> Self { EventValue::I64(v) }
}

impl From<i128> for EventValue {
    fn from(v: i128) -> Self { EventValue::I128(v) }
}

impl From<isize> for EventValue {
    fn from(v: isize) -> Self { EventValue::ISize(v) }
}

impl From<u8> for EventValue {
    fn from(v: u8) -> Self { EventValue::U8(v) }
}

impl From<u16> for EventValue {
    fn from(v: u16) -> Self { EventValue::U16(v) }
}

impl From<u32> for EventValue {
    fn from(v: u32) -> Self { EventValue::U32(v) }
}

impl From<u64> for EventValue {
    fn from(v: u64) -> Self { EventValue::U64(v) }
}

impl From<u128> for EventValue {
    fn from(v: u128) -> Self { EventValue::U128(v) }
}

impl From<usize> for EventValue {
    fn from(v: usize) -> Self { EventValue::USize(v) }
}

impl From<f32> for EventValue {
    fn from(v: f32) -> Self { EventValue::F32(v) }
}

impl From<f64> for EventValue {
    fn from(v: f64) -> Self { EventValue::F64(v) }
}

impl From<char> for EventValue {
    fn from(v: char) -> Self { EventValue::Char(v) }
}

impl From<String> for EventValue {
    fn from(v: String) -> Self { EventValue::String(v) }
}

impl From<&str> for EventValue {
    fn from(v: &str) -> Self { EventValue::String(v.to_string()) }
}

#[derive(Debug, Clone)]
pub struct Event {
    pub event_type: EventType,
    pub widget_id: u64,
    pub value: Option<EventValue>,
    pub old_value: Option<EventValue>,
}

impl Event {
    pub fn new(event_type: EventType, widget_id: u64) -> Self {
        Self {
            event_type,
            widget_id,
            value: None,
            old_value: None,
        }
    }

    pub fn with_value(mut self, value: impl Into<EventValue>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn with_old_value(mut self, old_value: impl Into<EventValue>) -> Self {
        self.old_value = Some(old_value.into());
        self
    }

    pub fn with_value_opt(mut self, value: Option<EventValue>) -> Self {
        self.value = value;
        self
    }

    pub fn with_old_value_opt(mut self, old_value: Option<EventValue>) -> Self {
        self.old_value = old_value;
        self
    }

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
