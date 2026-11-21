//! 渐变模块
//! 
/// 定义渐变效果的相关类型，包括渐变曲线、渐变类型和渐变配置。

/***
    渐变曲线（目前不在背景色提供，只在动画插值使用）
 */
use crate::style::color::Color;

/// 渐变曲线枚举
/// 
/// 定义颜色过渡时的缓动函数类型。
#[derive(Copy, Clone,Eq,PartialEq,Debug,Hash)]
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

/// 渐变类型枚举
pub enum GradientType{
    // 线性渐变
    Linear,
    // 角度渐变
    Conical,
    // 径向渐变
    Radial,
}

/***
    渐变
 */
/// 渐变结构体
/// 
/// 定义线性渐变的参数配置。
#[derive(Clone,Debug,PartialEq)]
pub struct Gradient{
    /// 起点 X 坐标
    pub x1: i32,
    /// 终点 X 坐标
    pub x2: i32,
    /// 起点 Y 坐标
    pub y1: i32,
    /// 终点 Y 坐标
    pub y2: i32,

    /// 线性渐变方向向量（图像坐标：x 向右、y 向下）。
    /// 渲染后端按图形包围盒沿此方向计算实际起止点，故此处只需方向、无需绝对坐标。
    /// 默认 `(0.0, 1.0)` 即自上而下（与 CSS 缺省 `to bottom` 一致）。
    pub dir: (f32, f32),

    /// 渐变曲线类型
    pub gradient_curve: GradientCurve,
    // 颜色
    /// 渐变色列表
    pub colors: Vec<Color>,
    // 每种颜色覆盖到的比例最大1.0最小0.0
    /// 各颜色的位置比例
    pub rates: Vec<f32>,
}

impl Gradient {
    /// M29·G6：逐色标折算 alpha（语义同 [`Color::mul_alpha`]），位置/方向/曲线保持不变。
    /// `factor == 255` 时恒等。
    pub fn mul_alpha(&self, factor: u8) -> Gradient {
        if factor == 255 {
            return self.clone();
        }
        Gradient {
            x1: self.x1,
            x2: self.x2,
            y1: self.y1,
            y2: self.y2,
            dir: self.dir,
            gradient_curve: self.gradient_curve,
            colors: self.colors.iter().map(|c| c.mul_alpha(factor)).collect(),
            rates: self.rates.clone(),
        }
    }

    /// 构造一个线性渐变：`dir` 为图像坐标方向向量，`stops` 为 `(颜色, 位置0..1)` 且需已按位置升序。
    /// 位置数组缺省或长度不符时由后端按均匀分布兜底。
    pub fn linear(dir: (f32, f32), stops: &[(Color, f32)]) -> Gradient {
        let mut colors = Vec::with_capacity(stops.len());
        let mut rates = Vec::with_capacity(stops.len());
        for (c, p) in stops {
            colors.push(*c);
            rates.push(*p);
        }
        Gradient {
            x1: 0,
            x2: 0,
            y1: 0,
            y2: 0,
            dir,
            gradient_curve: GradientCurve::Linear,
            colors,
            rates,
        }
    }
}

impl From<&str> for Gradient {
    fn from(_s: &str) -> Gradient {
        Gradient{
            x1: 0,
            x2: 0,
            y1: 0,
            y2: 0,
            dir: (0.0, 1.0),
            gradient_curve: GradientCurve::EaseIn,
            colors: Vec::new(),
            rates: Vec::new(),
        }
    }
}


