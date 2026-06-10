//! 阴影模块
//! 
/// 定义组件阴影效果的数据结构。

/***
    阴影
 */
use crate::style::gradient::Gradient;
use crate::style::unit::Unit;

/// 阴影结构体
/// 
/// 定义组件的阴影效果属性。
pub struct Shadow{
    // 宽度
    /// 阴影扩散宽度
    pub width: Unit,
    // 渐变
    /// 阴影渐变效果
    pub gradient : Gradient,
}