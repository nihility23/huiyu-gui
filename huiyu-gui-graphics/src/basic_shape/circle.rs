/// 圆形，由圆心坐标和半径定义
#[derive(Clone)]
pub struct Circle {
    /// 圆心 X 坐标
    pub center_x: f32,
    /// 圆心 Y 坐标
    pub center_y: f32,
    /// 半径长度
    pub radius: f32,
}

impl Circle {
    /// 创建新的圆形实例
    pub fn new(center_x: f32, center_y: f32, radius: f32) -> Self {
        Self { center_x, center_y, radius }
    }
}
