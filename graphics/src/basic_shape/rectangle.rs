use crate::attr::DrawAttr;
use crate::style::radius::Radius;

pub struct Rectangle{
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub radius: Option<Radius>,
}
pub struct RectangleShape{
    rectangles: Rectangle,
    draw_attr: DrawAttr
}
