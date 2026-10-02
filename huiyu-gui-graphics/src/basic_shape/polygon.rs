use crate::basic_shape::point::Point;

/// 多边形，由一组有序顶点定义的封闭图形
#[derive(Clone)]
pub struct Polygon{
    /// 多边形的顶点列表
    pub points: Vec<Point>,
    /// 填充时是否使用**奇偶规则（Even-Odd）**：
    /// true 时自相交多边形（如五角星）的重叠区域留空，false 为默认的环绕规则（Non-Zero）。
    pub even_odd: bool,
}