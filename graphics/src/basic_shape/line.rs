
/***
    线：
    1.宽度
    2.颜色
    3.起始点位置
 */
use crate::basic_shape::point::Point;
use crate::style::color::Color;

pub struct Line{
    pub p1: Point,
    pub p2: Point,

    pub width: f32,
    pub color: Color,
}