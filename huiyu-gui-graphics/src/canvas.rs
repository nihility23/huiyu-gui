use huiyu_gui_ui::style::border::LineStyle;
use huiyu_gui_ui::style::color::Color;

pub struct CanvasContext{

}

/***
    画笔
 */
pub struct Pen{
    line_width: i32,
    color: Color,
    line_style: LineStyle,
}
pub struct Canvas{

}

impl Default for Pen{
    fn default() -> Self{
        Self{
            line_width: 1,
            color: Color::rgb(255, 255, 255),
            line_style: LineStyle::Solid,
        }
    }
}

impl Pen{
    fn line_width(mut self,line_width:i32) -> Self{
        self.line_width = line_width;
        self
    }

    fn color(mut self,color: Color) -> Self{
        self.color = color;
        self
    }

    fn line_style(mut self,line_style: LineStyle) -> Self{
        self.line_style = line_style;
        self
    }
}