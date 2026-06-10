use crate::basic_shape::point::Point;

/// 扇形，由圆心、半径和起始/结束角度定义的饼状区域
#[derive(Clone)]
pub struct Sector{
    /// 圆心坐标
    pub center: Point,
    /// 半径长度
    pub radius: i32,
    /// 起始角度（弧度）
    pub start_angle: f32,
    /// 结束角度（弧度）
    pub end_angle: f32,
}

impl Sector{
    /// 创建新的扇形实例
    pub fn new(center: Point, radius: i32, start_angle: f32, end_angle: f32) -> Sector{
        Sector{center, radius, start_angle, end_angle}
    }
}