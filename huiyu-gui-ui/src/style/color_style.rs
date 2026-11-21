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

    /// M29·G6（`opacity` 接线）：按整体透明度系数折算出**新样式**，纯色与渐变逐色标同一口径。
    ///
    /// 为什么折算在 ColorStyle 上而不是给 `DrawAttr` 加字段：`DrawAttr` 由 40+ 处组件侧结构体
    /// 字面量直接构造，加字段即全面破编译；而各后端的 paint 一律从 `ColorStyle` 取色
    /// （纯色 / 渐变 / None 三分支都在同一处收口），改色标 alpha 即三家后端**零改动**通吃。
    /// `factor == 255` 时恒等返回，调用方可无条件调用。
    pub fn mul_alpha(&self, factor: u8) -> ColorStyle {
        match self {
            ColorStyle::None => ColorStyle::None,
            ColorStyle::Color(c) => ColorStyle::Color(c.mul_alpha(factor)),
            ColorStyle::Gradient(g) => ColorStyle::Gradient(g.mul_alpha(factor)),
        }
    }
}