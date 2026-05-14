use crate::basic_shape::point::Point;

pub struct Circle{
    pub center: Point,
    pub radius: u32,
}

impl Circle{
    pub fn new(center: Point, radius: u32) -> Self{
        Self{center, radius}
    }
}