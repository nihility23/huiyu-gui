

/***
    边框
 */
use crate::style::color::Color;
use crate::style::radius::Radius;

/***
    虚线
 */
#[derive(Debug, Clone)]
pub struct Dash{
    pub dash_array: Vec<i32>,
    pub dash_offset: i32,
}

/***
    线样式
 */
#[derive(Debug, Clone)]
pub enum LineStyle{
    Solid,
    Dashed(Dash),
}

/***
    border
 */
#[derive(Debug, Clone)]
pub struct Border{
    pub width: i32,
    pub color: Color,
    pub radius: Radius,
    pub line_style: LineStyle,
}

impl Default for Dash{
    fn default()->Self{
        Self{
            dash_array: vec![5,5],
            dash_offset: 0,
        }
    }
}

impl Default for LineStyle{
    fn default()->Self{
        LineStyle::Solid
    }
}
impl Default for Border {
    fn default() -> Self {
        Self{
            width:0,
            color: Color{red:0,green:0,blue:0,alpha:0},
            radius: Radius::default(),
            line_style: LineStyle::Solid,
        }
    }
}

impl Border{

}