/***
    阴影
 */
use crate::style::gradient::Gradient;
use crate::style::unit::I32Unit;

pub struct Shadow{
    // 宽度
    pub width: I32Unit,
    // 渐变
    pub gradient : Gradient,
}