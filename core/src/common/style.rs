use crate::common::base::Image;

/***
    渐变曲线
 */
pub enum  GradientCurve{
    // 线性
    Linear,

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