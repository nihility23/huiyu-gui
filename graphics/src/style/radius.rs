
#[derive(Debug,Copy, Clone)]
pub struct Radius{
    pub top_left: i32,
    pub top_right: i32,
    pub bottom_left: i32,
    pub bottom_right: i32,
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