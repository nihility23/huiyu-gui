//! 颜色样式模块
//! 
/// 定义颜色样式的枚举类型，用于填充和描边操作。

use crate::style::color::Color;
use crate::style::gradient::Gradient;

/// 颜色样式枚举
/// 
/// 表示可用于绘制操作的样式类型。
#[derive(Default,Debug,Clone)]
pub enum ColorStyle{
    /// 无样式（透明）
    #[default]
    None,
    /// 纯色
    Color(Color),
    /// 渐变色
    Gradient(Gradient)
}