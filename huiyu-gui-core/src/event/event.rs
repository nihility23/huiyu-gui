use winit::keyboard::Key;
use crate::common::global::Mouse;

type WindowId = u64;

pub struct Pos {
    pub x:f32,
    pub y:f32,
}

pub enum Event{
    KeyBoardEvent(WindowId,Key),
    MouseClickEvent(WindowId, Mouse),
    MouseDbClickEvent(WindowId, Mouse),
    MousePressedEvent(WindowId, Mouse),
    MouseReleaseEvent(WindowId, Mouse),
}


impl Pos {
    pub fn new(x:f32,y:f32) -> Self {
        Pos{x,y}
    }
}