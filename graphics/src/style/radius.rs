
#[derive(Debug,Copy, Clone)]
pub struct Radius{
    pub top_left: u32,
    pub top_right: u32,
    pub bottom_left: u32,
    pub bottom_right: u32,
}

impl Default for Radius{
    fn default() -> Radius{
        Radius{
            top_left: 0,
            top_right: 0,
            bottom_left: 0,
            bottom_right: 0,
        }
    }
}
impl Radius{
    pub fn new(top_left: u32, top_right: u32, bottom_left: u32, bottom_right: u32) -> Self{
        Self{
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        }
    }

    pub fn new_with_same(radius: u32) -> Self{
        Self{
            top_left: radius,
            top_right: radius,
            bottom_left: radius,
            bottom_right: radius,
        }
    }

    pub fn is_zero(&self)-> bool{
        self.top_left == 0 && self.top_right == 0 && self.bottom_left == 0 && self.bottom_right == 0
    }
}