use winit::keyboard::Key;
use crate::common::global::Mouse;

pub enum Event{
    KeyBoardEvent(Key),
    MouseClickEvent(Mouse, f32, f32)
}