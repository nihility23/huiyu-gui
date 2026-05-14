use crate::basic_shape::point::Point;

pub struct Sector{
    pub center: Point,
    pub radius: i32,
    pub start_angle: f32,
    pub end_angle: f32,
}

impl Sector{
    pub fn new(center: Point, radius: i32, start_angle: f32, end_angle: f32) -> Sector{
        Sector{center, radius, start_angle, end_angle}
    }
}