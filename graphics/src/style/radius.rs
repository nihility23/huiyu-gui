use crate::style::unit::{I32Unit, U32Unit};

#[derive(Debug,Copy, Clone)]
pub struct Radius{
    pub top_left: U32Unit,
    pub top_right: U32Unit,
    pub bottom_left: U32Unit,
    pub bottom_right: U32Unit,
}

impl Default for Radius{
    fn default() -> Radius{
        Radius{
            top_left: U32Unit::default(),
            top_right: U32Unit::default(),
            bottom_left: U32Unit::default(),
            bottom_right: U32Unit::default(),
        }
    }
}
impl Radius{
    pub fn new(top_left: U32Unit, top_right: U32Unit, bottom_left: U32Unit, bottom_right: U32Unit) -> Self{
        Self{
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        }
    }

    pub fn new_with_same(radius: U32Unit) -> Self{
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