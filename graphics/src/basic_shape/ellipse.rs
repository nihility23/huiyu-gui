use crate::basic_shape::point::Point;

pub struct Ellipse {
    pub center: Point,
    pub radius_a: f32,
    pub radius_b: f32,
}

pub struct EllipseA {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

struct EllipseShape {
    ellipse: Ellipse,
}