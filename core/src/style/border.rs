

/***
    边框
 */
use crate::style::color::Color;
use crate::style::radius::Radius;

/***
    虚线
 */
pub struct Dash{
    pub dash_array: Vec<f32>,
    pub dash_offset: f32,
}

/***
    线样式
 */
pub enum LineStyle{
    Solid,
    Dashed(Dash),
}



/***
    border
 */
pub struct Border{
    pub width: f32,
    pub color: Color,
    pub radius: Radius,
    pub line_style: LineStyle,
}