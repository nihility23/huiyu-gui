

/***
    边框
 */
/***
    虚线
 */
use lombok::Builder;
use crate::style::color::Color;
use crate::style::radius::Radius;
use crate::style::unit::{IntType, Unit};

#[derive(Debug, Clone,PartialEq)]
pub struct Dash{
    pub dash_array: Vec<Unit>,
    pub dash_offset: Unit,
}

/***
    线样式
 */
#[derive(Debug, Clone, PartialEq)]
pub enum LineStyle{
    Solid,
    Dashed(Dash),
}

/***
    border
 */
#[derive(Debug, Clone,PartialEq, Builder)]
pub struct Border{
    pub width: Unit,
    pub color: Color,
    pub radius: Radius,
    pub line_style: LineStyle,
}

impl From<&str> for Border {
    fn from(value: &str) -> Self {
        let vs = value.split(" ").collect::<Vec<&str>>();
        Border::builder().width(Unit::str_to_unit::<i32>(vs[0]).expect("REASON")).build()
    }
}

impl Default for Dash{
    fn default()->Self{
        Self{
            dash_array: vec![Unit::Px(IntType::I32(5)),Unit::Px(IntType::I32(5))],
            dash_offset: Unit::Px(IntType::I32(5)),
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
            width:Unit::default::<i32>(),
            color: Color{red:0,green:0,blue:0,alpha:0},
            radius: Radius::default(),
            line_style: LineStyle::Solid,
        }
    }
}

impl Border{

}