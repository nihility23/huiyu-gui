use crate::basic_shape::point::Point;
use crate::style::color::Color;

pub struct Sector{
    pub center: Point,
    pub radius: f32,
    pub start_angle: f32,
    pub end_angle: f32,
}