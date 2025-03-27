use crate::common::style::Border;

pub struct Point{
    pub x: f32,
    pub y: f32,
}

pub struct Line{
    pub p1: Point,
    pub p2: Point,
}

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

    pub border: Border,
}

pub struct Image{

}

pub struct Polygon{
    pub points: Vec<Point>,
}

pub struct Triangle{
    pub p1: Point,
    pub p2: Point,
    pub p3: Point,
}

pub struct Circle{
    pub center: Point,
    pub radius: f32,
}

pub struct Sector{
    pub center: Point,
    pub radius: f32,
    pub start_angle: f32,
    pub end_angle: f32,
}

pub struct Arc{
    pub center: Point,
    pub radius: f32,
    pub start_angle: f32,
    pub end_angle: f32,
}
