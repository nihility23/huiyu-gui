//! 布局约束模块
//! 
//! 定义布局约束结构体，用于限制组件的最小和最大尺寸。

/// 布局约束结构体
/// 
/// 用于在布局过程中限制组件的尺寸范围，
/// 确保组件不会小于最小值或超过最大值。
#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct Constraints{
    /// 最大宽度约束
    pub max_width: f32,
    /// 最大高度约束
    pub max_height: f32,
    /// 最小宽度约束
    pub min_width: f32,
    /// 最小高度约束
    pub min_height: f32,
}