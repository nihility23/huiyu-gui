use crate::common::base::Image;



/***
    渐变曲线（目前不在背景色提供，只在动画插值使用）
 */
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
pub struct Gradient{
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,

    pub gradient_curve: GradientCurve,
    pub colors: Vec<Color>,
    pub rates: Vec<f32>,

}
pub struct Color{
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32
}


pub struct Radius{
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_left: f32,
    pub bottom_right: f32,
}

/***
    虚线
 */
pub struct Dash{
    pub dash_array: Vec<f32>,
    pub dash_offset: f32,
}

/***
    边框
 */
pub struct Border{
    pub width: f32,
    pub color: Color,
    pub radius: Radius,
    pub line_style: LineStyle,
}

/***
    背景
 */
pub struct Background{
    pub color: Color,
    pub image: Image,
}

/***
    阴影
 */
pub struct Shadow{
    // 宽度
    pub width: f32,
    // 渐变
    pub gradient : Gradient,
}

pub enum LineStyle{
    Solid,
    Dashed(Dash),
}