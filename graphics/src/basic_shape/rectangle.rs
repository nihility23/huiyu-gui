// use core::style::border::Border;

use crate::style::color::Color;
use crate::style::radius::Radius;

pub struct Rectangle{
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}


pub struct RoundedRectangle{
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: Radius,
}