use huiyu_gui_ui::style::border::LineStyle;
use huiyu_gui_ui::style::color::Color;

/// 画布上下文，用于管理绘图状态和环境
pub struct CanvasContext{

}

/// 画笔，用于描述线条绘制的样式属性
#[allow(dead_code)]
pub struct Pen{
    /// 线条宽度（像素）
    line_width: i32,
    /// 线条颜色
    color: Color,
    /// 线条样式（实线/虚线等）
    line_style: LineStyle,
}
/// 画布，提供图形绑定的目标区域
pub struct Canvas{

}

/// 画笔的默认实现：白色实线，线宽 1 像素
impl Default for Pen{
    fn default() -> Self{
        Self{
            line_width: 1,
            color: Color::rgb(255, 255, 255),
            line_style: LineStyle::Solid,
        }
    }
}

#[allow(dead_code)]
impl Pen{
    /// 设置线条宽度（链式调用）
    fn line_width(mut self,line_width: i32) -> Self {
        self.line_width = line_width;
        self
    }

    /// 设置颜色（链式调用）
    fn color(mut self,color: Color) -> Self{
        self.color = color;
        self
    }

    /// 设置线条样式（链式调用）
    fn line_style(mut self,line_style: LineStyle) -> Self{
        self.line_style = line_style;
        self
    }
}