//! 边界模块
//! 
//! 定义组件边界的数据结构，使用 Unit 类型表示位置和尺寸。

use crate::style::unit::{Unit};

/// 边界结构体
/// 
/// 表示组件的位置和尺寸边界。
#[derive(Copy, Clone)]
pub struct Bounds{
    /// X 坐标位置
    pub x: Unit,
    /// Y 坐标位置
    pub y: Unit,
    /// 宽度
    pub width: Unit,
    /// 高度
    pub height: Unit
}