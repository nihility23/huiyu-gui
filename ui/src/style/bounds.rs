use crate::style::unit::{Unit};

#[derive(Copy, Clone)]
pub struct Bounds{
    pub x: Unit,
    pub y: Unit,
    pub width: Unit,
    pub height: Unit
}