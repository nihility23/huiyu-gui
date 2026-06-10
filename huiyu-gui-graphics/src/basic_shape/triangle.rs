use crate::basic_shape::point::Point;


/// 三角形，由三个顶点定义的封闭图形
#[derive(Clone)]
pub struct Triangle{
    /// 第一个顶点
    pub p1: Point,
    /// 第二个顶点
    pub p2: Point,
    /// 第三个顶点
    pub p3: Point,

}