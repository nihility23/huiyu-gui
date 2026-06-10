//! 边缘/间距模块
//! 
/// 定义四边（上下左右）的数据结构，用于表示边距和内边距。

use crate::style::unit::Unit;

/// 边缘结构体
/// 
/// 表示四个方向的尺寸值（上、下、左、右），
/// 常用于表示内边距、外边距等属性。
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Edge{
    /// 左侧值
    pub left:Unit,
    /// 右侧值
    pub right:Unit,
    /// 顶部值
    pub top:Unit,
    /// 底部值
    pub bottom:Unit,
}

impl Edge{
    pub fn new(left:&str,right:&str,top:&str,bottom:&str) -> Self{
        Self{
            left:Unit::str_to_unit(left).unwrap_or(Unit::default()),
            right:Unit::str_to_unit(right).unwrap_or(Unit::default()),
            top:Unit::str_to_unit(top).unwrap_or(Unit::default()),
            bottom:Unit::str_to_unit(bottom).unwrap_or(Unit::default()),
        }
    }

    pub fn new_same(value: &str) -> Self{
        let v = Unit::str_to_unit(value).unwrap_or(Unit::default());
        Self{
            left:v,
            right:v,
            top:v,
            bottom:v,
        }
    }

    pub fn new_face_each(top_down: &str, left_right: &str) -> Self{
        let top_down_unit = Unit::str_to_unit(top_down).unwrap_or(Unit::default());
        let left_right_unit = Unit::str_to_unit(left_right).unwrap_or(Unit::default());
        Self{
            left:left_right_unit,
            right:left_right_unit,
            top:top_down_unit,
            bottom:top_down_unit,
        }
    }
}

impl From<&str> for Edge{
    fn from(s: &str) -> Self {
        let vs = s.split(" ").collect::<Vec<&str>>();
        match vs.len() {
            1 => Self::new_same(vs[0]),
            2 => Self::new_face_each(vs[0], vs[1]),
            4 => Self::new(vs[0], vs[1], vs[2], vs[3]),
            _=> Self::new_same("0")
        }
    }
}