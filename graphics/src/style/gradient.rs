
/***
    渐变曲线（目前不在背景色提供，只在动画插值使用）
 */
use crate::basic_shape::point::Point;
use crate::style::color::Color;

#[derive(Copy, Clone,Eq,PartialEq,Debug)]
pub enum  GradientCurve{
    // 线性
    Linear,
    // Linear：线性过渡，无加速或减速效果。
    OutQuad,
    // EaseIn：缓入效果，开始时速度较慢，然后逐渐加速。
    EaseIn,
    // EaseOut：缓出效果，开始时速度较快，然后逐渐减速。
    EaseOut,
    // EaseInOut：缓入缓出效果，开始和结束时速度较慢，中间速度较快。
    EaseInOut,
    // OutBounce：弹性缓出效果，结束时具有弹跳效果。
    OutBounce,
    // InElastic、OutElastic、InOutElastic：弹性缓动效果，具有不同的起始和结束行为。
    InElastic,OutElastic,InOutElastic,
    // InBack、OutBack、InOutBack：回旋镖缓动效果，具有过冲和回弹的特性。
    InBack,OutBack,InOutBack,

}

pub enum GradientType{
    // 线性
    Linear,
    // 角度渐变
    Conical,
    // 径向渐变
    Radial,
}

/***
    渐变
 */
#[derive(Clone,Debug)]
pub struct Gradient{
    pub p1: Point,
    pub p2: Point,

    pub gradient_curve: GradientCurve,
    // 颜色
    pub colors: Vec<Color>,
    // 颜色到的比例最大1.0最小0.0
    pub rates: Vec<f32>,

}
