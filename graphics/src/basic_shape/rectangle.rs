// use core::style::border::Border;

use crate::style::color::Color;
use crate::style::radius::Radius;

pub struct Rectangle{
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}


pub struct RoundedRectangle{
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub radius: Radius,
}