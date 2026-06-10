use crate::basic_shape::point::Point;

/// 弧形，由圆心、半径和起始/结束角度定义的一段圆弧
#[derive(Clone)]
pub struct Arc{
    /// 圆心坐标
    pub center: Point,
    /// 半径长度
    pub radius: u32,
    /// 起始角度（弧度）
    pub start_angle: f32,
    /// 结束角度（弧度）
    pub end_angle: f32,
}