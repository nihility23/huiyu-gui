//! 颜色样式模块
//! 
/// 定义颜色样式的枚举类型，用于填充和描边操作。

use crate::style::color::Color;
use crate::style::gradient::Gradient;

/// 颜色样式枚举
/// 
/// 表示可用于绘制操作的样式类型。
#[derive(Default,Debug,Clone,PartialEq)]
pub enum ColorStyle{
    /// 无样式（透明）
    #[default]
    None,
    /// 纯色
    Color(Color),
    /// 渐变色
    Gradient(Gradient)
}

impl ColorStyle{
    /// 取一个「代表纯色」：
    /// - `Color(c)` → `Some(c)`；
    /// - `Gradient(g)` → 首色标（用于参与透明度/测量等只认单色的旧逻辑兜底）；
    /// - `None` → `None`。
    pub fn solid_color(&self) -> Option<Color> {
        match self {
            ColorStyle::Color(c) => Some(*c),
            ColorStyle::Gradient(g) => g.colors.first().copied(),
            ColorStyle::None => None,
        }
    }

    /// 取纯色，缺失（含 `None`/无色标渐变）时回退到 `fallback`。
    pub fn unwrap_or_color(&self, fallback: Color) -> Color {
        self.solid_color().unwrap_or(fallback)
    }
}