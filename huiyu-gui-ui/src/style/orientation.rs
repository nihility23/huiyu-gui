//! 方向模块
//! 
/// 定义布局方向的枚举类型。

use std::default::Default;

/// 方向枚举
/// 
/// 表示组件或容器的排列方向。
#[derive(Default,Debug,Clone,PartialEq)]
pub enum Orientation{
    /// 水平方向（默认）
    #[default]
    Horizontal,
    /// 垂直方向
    Vertical,
    /// 无方向
    None
}

impl From<&str> for Orientation{
    fn from(value: &str) -> Self {
        match value {
            "Horizontal" => Self::Horizontal,
            "vertical" => Self::Vertical,
            _ => Self::None
        }
    }
}