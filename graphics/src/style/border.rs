

/***
    边框
 */
use crate::style::color::Color;
use crate::style::radius::Radius;
use crate::style::unit::{I32Unit, U32Unit};
/***
    虚线
 */
#[derive(Debug, Clone)]
pub struct Dash{
    pub dash_array: Vec<U32Unit>,
    pub dash_offset: U32Unit,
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
    pub width: U32Unit,
    pub color: Color,
    pub radius: Radius,
    pub line_style: LineStyle,
}

impl Default for Dash{
    fn default()->Self{
        Self{
            dash_array: vec![U32Unit::Px(5),U32Unit::Px(5)],
            dash_offset: U32Unit::Px(0),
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
            width:U32Unit::default(),
            color: Color{red:0,green:0,blue:0,alpha:0},
            radius: Radius::default(),
            line_style: LineStyle::Solid,
        }
    }
}

impl Border{

}