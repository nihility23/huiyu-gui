use huiyu_gui_ui::style::border::LineStyle;
use huiyu_gui_ui::style::color_style::ColorStyle;
use crate::rect::Rect;
use crate::transform::Affine;

/***
    绘制相关所有属性，类似画笔
 */
#[derive(Debug, Clone)]
pub struct DrawAttr{
    pub stroke_attr: Option<StrokeAttr>,
    pub fill_attr: Option<FillAttr>,
    pub clip_mask: Option<Rect>,
    /// 用户变换矩阵（逻辑坐标空间，渲染时与 DPI 缩放矩阵复合后应用）
    pub transform: Option<Affine>,
}

/// 描边属性，定义形状轮廓的绘制样式
#[derive(Debug,Clone)]
pub struct StrokeAttr{
    /// 描边颜色样式
    pub color_style: ColorStyle,
    /// 线条样式（实线/虚线等）
    pub line_style: LineStyle,
    /// 线条宽度（像素）
    pub line_width: u32,
}

/// 填充属性，定义形状内部的填充样式
#[derive(Debug,Clone)]
pub struct FillAttr{
    /// 填充颜色样式
    pub color_style: ColorStyle,
}

impl StrokeAttr {
    /// 创建默认描边属性实例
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

    pub fn is_equal(&self, _other : &Self) -> bool{
        false
    }

}

impl Default for StrokeAttr {
    fn default() -> Self {
        Self::new()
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

impl Default for FillAttr {
    fn default() -> Self {
        Self::new()
    }
}

impl DrawAttr {
    pub fn new() -> Self{
        Self{
            stroke_attr: None,
            fill_attr: None,
            clip_mask: None,
            transform: None,
        }
    }

    /// 设置描边属性（链式调用）
    pub fn stroke_attr(mut self, stroke_attr: StrokeAttr) -> Self{
        self.stroke_attr = Some(stroke_attr);
        self
    }

    /// 设置填充属性（链式调用）
    pub fn fill_attr(mut self, fill_attr: FillAttr) -> Self{
        self.fill_attr = Some(fill_attr);
        self
    }

    /// 设置裁剪遮罩区域（链式调用）
    pub fn clip_mask(mut self, clip_mask: Rect) -> Self{
        self.clip_mask = Some(clip_mask);
        self
    }

    /// 设置用户变换矩阵（链式调用）：填充与描边均先经该矩阵再输出
    pub fn transform(mut self, transform: Affine) -> Self{
        self.transform = Some(transform);
        self
    }

    /// （`opacity` 接线）：把填充与描边的颜色样式按整体透明度系数**就地**折算。
    ///
    /// 与 [`DrawAttr::clip_mask`] 的区别只在用途：clip 由后端在成图时读，alpha 则在压栈时
    /// 就已经折算进色标（`255` 时不动，故对既有绘制路径逐位无影响）。
    pub fn mul_alpha(&mut self, factor: u8) {
        if factor == 255 {
            return;
        }
        if let Some(f) = self.fill_attr.as_mut() {
            f.color_style = f.color_style.mul_alpha(factor);
        }
        if let Some(s) = self.stroke_attr.as_mut() {
            s.color_style = s.color_style.mul_alpha(factor);
        }
    }
}

impl Default for DrawAttr {
    fn default() -> Self {
        Self::new()
    }
}