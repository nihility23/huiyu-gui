use crate::style::unit::Unit;

#[derive(Debug,Copy, Clone, PartialEq)]
pub struct Radius{
    pub top_left: Unit,
    pub top_right: Unit,
    pub bottom_left: Unit,
    pub bottom_right: Unit,
}

impl Default for Radius{
    fn default() -> Radius{
        Radius{
            top_left: Unit::default::<i32>(),
            top_right: Unit::default::<i32>(),
            bottom_left: Unit::default::<i32>(),
            bottom_right: Unit::default::<i32>(),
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