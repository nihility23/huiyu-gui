use crate::graphics::basic_shape::point::Point;

pub struct Sector{
    pub center: Point,
    pub radius: f32,
    pub start_angle: f32,
    pub end_angle: f32,
}