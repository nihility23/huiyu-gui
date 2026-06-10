
/// 二维坐标点，表示平面上的一个位置
#[derive(Clone,Eq,PartialEq,Debug, Default)]
pub struct Point{
    /// X 坐标
    pub x: i32,
    /// Y 坐标
    pub y: i32,
}

impl Point{
    /// 创建新的坐标点
    pub fn new(x: i32, y: i32) -> Self{
        Point{x, y}
    }
}