
/***
    线：
    1.宽度
    2.颜色
    3.起始点位置
 */
use huiyu_gui_ui::style::color::Color;
use crate::basic_shape::point::Point;


#[derive(Clone)]
pub struct Line{
    /// 起始点
    pub p1: Point,
    /// 结束点
    pub p2: Point,

    /// 线条宽度
    pub width: f32,
    /// 线条颜色
    pub color: Color,
}