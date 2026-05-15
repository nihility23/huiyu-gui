use winit::keyboard::Key;
use crate::common::global::Mouse;

type WindowId = u64;

pub struct Pos {
    pub x:f32,
    pub y:f32,
}

pub enum Event{
    KeyBoardEvent(WindowId,Key),
    MouseClickEvent(WindowId, Mouse, Pos),
    MouseDbClickEvent(WindowId, Mouse, Pos),
}