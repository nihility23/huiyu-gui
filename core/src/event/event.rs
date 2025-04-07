use winit::keyboard::Key;
use crate::common::global::Mouse;

pub enum Event{
    KeyBoardEvent(Key),
    MouseEvent(Mouse)
}