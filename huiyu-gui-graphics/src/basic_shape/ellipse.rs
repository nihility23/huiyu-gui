use crate::basic_shape::point::Point;

/// 椭圆，通过中心点和两个半轴半径定义
#[derive(Clone)]
pub struct Ellipse {
    /// 椭圆中心点
    pub center: Point,
    /// 长轴半径（a）
    pub radius_a: f32,
    /// 短轴半径（b）
    pub radius_b: f32,
}

/// 轴对齐椭圆，通过外接矩形的位置和尺寸定义
#[derive(Clone)]
pub struct EllipseA {
    /// 外接矩形左上角 X 坐标
    pub x: i32,
    /// 外接矩形左上角 Y 坐标
    pub y: i32,
    /// 外接矩形宽度
    pub width: i32,
    /// 外接矩形高度
    pub height: i32,
}

/// 椭圆形状的内部包装结构
#[allow(dead_code)]
struct EllipseShape {
    /// 椭圆几何数据
    ellipse: Ellipse,
}