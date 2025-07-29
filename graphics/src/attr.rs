use ui::style::border::LineStyle;
use ui::style::color_style::ColorStyle;
use crate::rect::Rect;
use crate::transformation::{Rotation, Scale, Transform};

#[derive(Debug, Clone)]
pub struct DrawAttr{
    pub stroke_attr: Option<StrokeAttr>,
    pub fill_attr: Option<FillAttr>,
    pub clip_mask: Option<Rect>,
    pub transform: Option<Transform>,
    pub scale: Option<Scale>,
    pub rotate: Option<Rotation>,
}

#[derive(Debug,Clone)]
pub struct StrokeAttr{
    pub color_style: ColorStyle,
    pub line_style: LineStyle,
    pub line_width: u32,
}

#[derive(Debug,Clone)]
pub struct FillAttr{
    pub color_style: ColorStyle,
}

impl StrokeAttr {
    pub fn new() -> Self{
        Self{
            color_style: Default::default(),
            line_style: Default::default(),
            line_width: 1,
        }
    }

    pub fn line_width(mut self,line_width : u32) -> Self{
        self.line_width = line_width;
        self
    }

    pub fn line_style(mut self,line_style: LineStyle) -> Self{
        self.line_style = line_style;
        self
    }

    pub fn color_style(mut self,color_style: ColorStyle) -> Self{
        self.color_style = color_style;
        self
    }

    pub fn is_equal(&self, other : &Self) -> bool{
        false
    }

}

impl FillAttr{
    pub fn new() -> FillAttr{
        FillAttr{
            color_style: ColorStyle::default(),
        }
    }

    pub fn color_style(mut self,color_style: ColorStyle) -> Self{
        self.color_style = color_style;
        self
    }
}

impl DrawAttr {
    pub fn new() -> Self{
        Self{
            stroke_attr: None,
            fill_attr: None,
            clip_mask: None,
            transform: None,
            scale: None,
            rotate: None,
        }
    }

    pub fn stroke_attr(mut self, stroke_attr: StrokeAttr) -> Self{
        self.stroke_attr = Some(stroke_attr);
        self
    }

    pub fn fill_attr(mut self, fill_attr: FillAttr) -> Self{
        self.fill_attr = Some(fill_attr);
        self
    }
}