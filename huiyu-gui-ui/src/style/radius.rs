//! 圆角半径模块
//! 
/// 定义四角圆角半径的数据结构，用于实现圆角矩形等效果。

use crate::style::unit::Unit;

/// 圆角半径结构体
/// 
/// 分别存储四个角的圆角半径值，
/// 用于创建圆角矩形和圆角边框。
#[derive(Debug,Copy, Clone, PartialEq)]
pub struct Radius{
    /// 左上角圆角半径
    pub top_left: Unit,
    /// 右上角圆角半径
    pub top_right: Unit,
    /// 左下角圆角半径
    pub bottom_left: Unit,
    /// 右下角圆角半径
    pub bottom_right: Unit,
}

impl Default for Radius{
    fn default() -> Radius{
        Radius{
            top_left: Unit::default(),
            top_right: Unit::default(),
            bottom_left: Unit::default(),
            bottom_right: Unit::default(),
        }
    }
}
impl Radius{
    pub fn new(top_left: Unit, top_right: Unit, bottom_left: Unit, bottom_right: Unit) -> Self{
        Self{
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        }
    }

    pub fn new_with_same(radius: Unit) -> Self{
        Self{
            top_left: radius,
            top_right: radius,
            bottom_left: radius,
            bottom_right: radius,
        }
    }

    pub fn is_zero(&self)-> bool{
        self.top_left.is_zero() && self.top_right.is_zero() && self.bottom_left.is_zero() && self.bottom_right.is_zero()
    }
}