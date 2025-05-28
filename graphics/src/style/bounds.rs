use crate::style::unit::{I32Unit, U32Unit};

#[derive(Copy, Clone)]
pub struct Bounds{
    pub x: I32Unit,
    pub y: I32Unit,
    pub width: U32Unit,
    pub height: U32Unit
}