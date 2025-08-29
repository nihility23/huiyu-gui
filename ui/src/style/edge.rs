use crate::style::unit::Unit;

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Edge{
    pub left:Unit,
    pub right:Unit,
    pub top:Unit,
    pub bottom:Unit,
}

impl Edge{
    pub fn new(left:&str,right:&str,top:&str,bottom:&str) -> Self{
        Self{
            left:Unit::str_to_unit::<i32>(left).unwrap_or(Unit::default_i32()),
            right:Unit::str_to_unit::<i32>(right).unwrap_or(Unit::default_i32()),
            top:Unit::str_to_unit::<i32>(top).unwrap_or(Unit::default_i32()),
            bottom:Unit::str_to_unit::<i32>(bottom).unwrap_or(Unit::default_i32()),
        }
    }

    pub fn new_same(value: &str) -> Self{
        let v = Unit::str_to_unit::<i32>(value).unwrap_or(Unit::default_i32());
        Self{
            left:v,
            right:v,
            top:v,
            bottom:v,
        }
    }

    pub fn new_face_each(top_down: &str, left_right: &str) -> Self{
        let top_down_unit = Unit::str_to_unit::<i32>(top_down).unwrap_or(Unit::default_i32());
        let left_right_unit = Unit::str_to_unit::<i32>(left_right).unwrap_or(Unit::default_i32());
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