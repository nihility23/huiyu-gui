//! 背景样式模块
//! 
//! 定义组件背景的枚举类型，支持纯色、渐变和图片背景。

/***
    背景
 */
use crate::style::color::Color;
use crate::style::gradient::Gradient;

/// 背景类型枚举
/// 
/// 定义组件可用的背景样式类型。
#[derive(Debug,Clone,PartialEq)]
pub enum Background{
    /// 纯色背景
    Color(Color),
    /// 渐变背景
    Gradient(Gradient),
    /// 图片背景（URL）
    ImageUrl(String),
}

impl From<&str> for Background {
    fn from(_s: &str) -> Background {
        // if Color::is_color(s.trim()) {
        //     return
        // }
        Background::Color(Color::default())
    }
}

impl Default for Background {
    fn default() -> Background {
        Background::Color(Color::default())
    }
}