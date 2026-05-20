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

#[derive(Clone, Debug)]
pub enum Event {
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
