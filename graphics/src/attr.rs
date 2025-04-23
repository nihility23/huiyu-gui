use crate::style::border::LineStyle;
use crate::style::color_style::ColorStyle;

pub struct DrawAttr{
    pub stroke_attr: Option<StrokeAttr>,
    pub fill_attr: Option<FillAttr>,
}

pub struct StrokeAttr{
    pub color_style: ColorStyle,
    pub line_style: LineStyle,
    pub line_width: u32,
}

pub struct FillAttr{
    pub color_style: ColorStyle,
}

impl StrokeAttr {
    fn new() -> Self{
        Self{
            color_style: Default::default(),
            line_style: Default::default(),
            line_width: 1,
        }
    }

    fn line_width(mut self,line_width : u32) -> Self{
        self.line_width = line_width;
        self
    }

    fn line_style(mut self,line_style: LineStyle) -> Self{
        self.line_style = line_style;
        self
    }

    fn color_style(mut self,color_style: ColorStyle) -> Self{
        self.color_style = color_style;
        self
    }

}

impl FillAttr{
    fn new() -> FillAttr{
        FillAttr{
            color_style: ColorStyle::default(),
        }
    }

    fn color_style(mut self,color_style: ColorStyle) -> Self{
        self.color_style = color_style;
        self
    }
}
