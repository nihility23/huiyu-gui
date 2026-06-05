//! 边框样式模块
//! 
//! 定义边框相关的数据结构，包括虚线模式、线型和边框属性。

use std::default::Default;

/***
    边框
 */
/***
    虚线
 */
use lombok::Builder;
use crate::style::color::Color;
use crate::style::radius::Radius;
use crate::style::unit::{Unit};

/// 虚线模式结构体
/// 
/// 定义虚线的显示模式和偏移量。
#[derive(Debug, Clone,PartialEq)]
pub struct Dash{
    /// 虚线数组（交替的实线和空白长度）
    pub dash_array: Vec<Unit>,
    /// 虚线起始偏移量
    pub dash_offset: Unit,
}

/***
    线样式
 */
/// 线条样式枚举
#[derive(Debug, Clone, PartialEq)]
pub enum LineStyle{
    /// 实线
    Solid,
    /// 虚线
    Dashed(Dash),
}

/***
    border
 */
/// 边框结构体
/// 
/// 定义组件边框的所有属性。
#[derive(Debug, Clone,PartialEq, Builder)]
pub struct Border{
    /// 边框宽度
    pub width: Unit,
    /// 边框颜色
    pub color: Color,
    /// 边框圆角半径
    pub radius: Radius,
    /// 边框线条样式
    pub line_style: LineStyle,
}

impl From<&str> for Border {
    fn from(value: &str) -> Self {
        let vs = value.split(" ").collect::<Vec<&str>>();
        Border::builder().width(Unit::str_to_unit(vs[0]).expect("REASON")).build()
    }
}

impl Default for Dash{
    fn default()->Self{
        Self{
            dash_array: vec![Unit::Px(5),Unit::Px(5)],
            dash_offset: Unit::Px(5),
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
            width:Unit::default(),
            color: Color{red:0,green:0,blue:0,alpha:0},
            radius: Radius::default(),
            line_style: LineStyle::Solid,
        }
    }
}

impl Border{

}