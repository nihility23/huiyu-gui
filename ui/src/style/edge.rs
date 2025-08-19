use crate::style::unit::Unit;
use crate::style::unit::I32Unit;

#[derive(Default,Clone,Copy,Debug)]
pub struct Edge{
    pub left:I32Unit,
    pub right:I32Unit,
    pub top:I32Unit,
    pub bottom:I32Unit,
}

impl Edge{
    pub fn new(left:&str,right:&str,top:&str,bottom:&str) -> Self{
        Self{
            left:I32Unit::str_to_i32_unit(left).unwrap_or(Unit::Xh(0)),
            right:I32Unit::str_to_i32_unit(right).unwrap_or(Unit::Xh(0)),
            top:I32Unit::str_to_i32_unit(top).unwrap_or(Unit::Xh(0)),
            bottom:I32Unit::str_to_i32_unit(bottom).unwrap_or(Unit::Xh(0)),
        }
    }

    pub fn new_same(value: &str) -> Self{
        let v = I32Unit::str_to_i32_unit(value).unwrap_or(Unit::Xh(0));
        Self{
            left:v,
            right:v,
            top:v,
            bottom:v,
        }
    }

    pub fn new_face_each(top_down: &str, left_right: &str) -> Self{
        let top_down_unit = I32Unit::str_to_i32_unit(top_down).unwrap_or(Unit::Xh(0));
        let left_right_unit = I32Unit::str_to_i32_unit(left_right).unwrap_or(Unit::Xh(0));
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
            _=> Self::default()
        }
    }
}