use crate::basic_shape::point::Point;

/// 多边形，由一组有序顶点定义的封闭图形
#[derive(Clone)]
pub struct Polygon{
    /// 多边形的顶点列表
    pub points: Vec<Point>,
}