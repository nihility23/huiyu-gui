//! 位置模块
//! 
/// 定义组件位置的二维坐标结构体。

use crate::style::unit::Unit;

/// 位置结构体
/// 
/// 使用 Unit 类型表示二维坐标位置。
#[derive(Copy, Clone)]
pub struct Position {
    /// X 坐标
    pub x: Unit,
    /// Y 坐标
    pub y: Unit,
}