//! 重力/对齐模块
//! 
/// 定义组件内容或自身的对齐方式枚举。

/// 对齐方式枚举
/// 
/// 用于控制组件在容器中的位置对齐方式。
#[derive(Default,Copy, Clone,Debug,PartialEq)]
pub enum Gravity{
    /// 无特殊对齐
    #[default]
    None,
    /// 左对齐
    Left,
    /// 右对齐
    Right,
    /// 居中（水平和垂直同时居中）
    Center,
    /// 垂直居中
    CenterVertical,
    /// 水平居中
    CenterHorizontal,
    /// 顶部对齐
    Top,
    /// 底部对齐
    Bottom,
}

impl From<&str> for Gravity{
    fn from(value: &str) -> Self {
        match value {
            "left" => Self::Left,
            "right" => Self::Right,
            "center" => Self::Center,
            "center_vertical" => Self::CenterVertical,
            "center_horizontal" => Self::CenterHorizontal,
            "top" => Self::Top,
            "bottom" => Self::Bottom,
            _ => Self::None,
        }
    }
}