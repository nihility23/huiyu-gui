//! 布局容器控件模块
//! 提供通用的布局容器组件，支持垂直布局、水平布局、盒式布局、网格布局和叠放布局

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

use crate::component::widget::Widget;

/// 布局类型枚举
/// 定义容器支持的三种布局模式
pub enum LayoutType {
    /// 垂直布局：子组件从上到下排列
    VLayout,
    /// 水平布局：子组件从左到右排列
    HLayout,
    /// 盒式布局：灵活的盒子模型布局
    BoxLayout,
    /// 网格布局：子组件按等宽等高单元格行列排布
    GridLayout,
    /// 叠放布局（帧布局）：所有子组件叠放于容器同一区域，按 .ui 声明顺序绘制（后声明者覆盖于上层）；
    /// 子组件可通过自身 h-align/v-align 在框内对齐，默认左上角
    FrameLayout,
    /// 叠放容器（M29·G4 StackLayout）：与 BoxLayout/FrameLayout 同族叠放语义，但「只渲染当前页」——
    /// 非当前页由构建期 `fold_stack_layouts` 折叠成 `hidden`，不建控件、不进渲染（懒渲染）。
    /// 渲染口径与 BoxLayout 一致（仅背景/边框/阴影，子件独立成 widget），故本类型仅作语义标识、不参与渲染分支。
    StackLayout,
}

/// 盒阴影（CSS `box-shadow` 近似）。软渲管线无模糊原语，渲染时按 `blur` 切成
/// 多层同心圆角矩形叠加、由外向内逐层累加透明度，逼近高斯衰减的柔和投影。
#[derive(Clone, Copy, Debug)]
pub struct BoxShadow {
    /// 水平偏移（px，正向右）
    pub offset_x: f32,
    /// 垂直偏移（px，正向下）
    pub offset_y: f32,
    /// 模糊半径（px，0 = 硬边投影）
    pub blur: f32,
    /// 扩散半径（px，正向外扩张、负向内收缩）
    pub spread: f32,
    /// 阴影颜色（其 alpha 决定投影浓度）
    pub color: Color,
}

/// 布局容器结构体
/// 一个通用容器组件，用于组织和排列其他UI元素
pub struct Layout {
    /// 容器的x坐标位置
    pub x: f32,
    /// 容器的y坐标位置
    pub y: f32,
    /// 容器的宽度
    pub width: f32,
    /// 容器的高度
    pub height: f32,
    /// 布局类型（垂直/水平/盒式/网格/叠放）
    pub layout_type: LayoutType,
    /// 背景颜色（可选，支持纯色与 linear-gradient 渐变）
    pub background: Option<ColorStyle>,
    /// 边框宽度（可选）
    pub border_width: Option<f32>,
    /// 边框颜色（可选，支持纯色与 linear-gradient 渐变）
    pub border_color: Option<ColorStyle>,
    /// 边框圆角半径（可选）
    pub border_radius: Option<f32>,
    /// 盒阴影（可选，DSL `box-shadow: "偏移X 偏移Y 模糊 扩散 颜色"`，绘制于背景之下）
    pub box_shadow: Option<BoxShadow>,
}

impl Layout {
    pub fn new(layout_type: LayoutType, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            layout_type,
            background: None,
            border_width: None,
            border_color: None,
            border_radius: None,
            box_shadow: None,
        }
    }

    pub fn set_background(&mut self, color: Color) {
        self.background = Some(ColorStyle::Color(color));
    }

    /// 设置背景样式（纯色或渐变）。
    pub fn set_background_style(&mut self, style: ColorStyle) {
        self.background = Some(style);
    }

    pub fn set_border(&mut self, width: f32, color: Color) {
        self.border_width = Some(width);
        self.border_color = Some(ColorStyle::Color(color));
    }

    /// 设置边框样式（纯色或渐变）。
    pub fn set_border_style(&mut self, width: f32, style: ColorStyle) {
        self.border_width = Some(width);
        self.border_color = Some(style);
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = Some(radius);
    }

    /// 以填充（可选圆角）绘制一个矩形。
    fn fill_rect(render: &mut dyn Render, x: f32, y: f32, w: f32, h: f32, radius: f32, style: ColorStyle) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let rect = if radius > 0.0 {
            let r = Radius::new_with_same(Unit::Px(radius.max(0.0) as i32));
            Rectangle::new_with_radius(x as i32, y as i32, w as i32, h as i32, r)
        } else {
            Rectangle::new(x as i32, y as i32, w as i32, h as i32)
        };
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
    }

    /// 绘制盒阴影：按 `blur` 切成 `n`（1~6）层同心圆角矩形，由外向内逐层填充。
    /// 每层取相同低透明度 `per`，靠重叠累加在靠近本体处叠到目标浓度、向外自然衰减，
    /// 在无模糊原语的软渲管线上近似柔和投影。层间 alpha 由 `1-(1-A)^(1/n)` 反解，
    /// 使 `n` 层叠加后浓度恰等于 `color` 的 alpha，避免层数越多阴影越黑。
    fn render_box_shadow(&self, render: &mut dyn Render, sh: BoxShadow, base_radius: f32) {
        let blur = sh.blur.max(0.0);
        // 层数：硬边 1 层；否则按模糊半径每 2px 一层，封顶 6 层控开销。
        let layers = if blur <= 0.5 { 1usize } else { ((blur / 2.0).round() as usize).clamp(2, 6) };
        let target_a = sh.color.alpha as f32 / 255.0;
        let per_a = if layers == 1 {
            target_a
        } else {
            1.0 - (1.0 - target_a).powf(1.0 / layers as f32)
        };
        let per_alpha = (per_a * 255.0).round().clamp(1.0, 255.0) as u8;

        for i in 0..layers {
            // i=0 最外（grow≈blur）、i 越大越靠内（grow→spread）。
            let frac = (i + 1) as f32 / layers as f32;
            let grow = sh.spread + blur * (1.0 - frac);
            let x = self.x + sh.offset_x - grow;
            let y = self.y + sh.offset_y - grow;
            let w = self.width + grow * 2.0;
            let h = self.height + grow * 2.0;
            let r = (base_radius + grow.max(0.0)).max(0.0);
            let style = ColorStyle::Color(Color::rgba(sh.color.red, sh.color.green, sh.color.blue, per_alpha));
            Layout::fill_rect(render, x, y, w, h, r, style);
        }
    }
}

impl Widget for Layout {
    fn render(&self, render: &mut dyn Render) {
        let radius = self.border_radius.unwrap_or(0.0).min(self.width.min(self.height) / 2.0);

        // 阴影先绘于背景之下：本体矩形会被不透明背景覆盖，只余向外偏移/模糊的投影晕环可见。
        if let Some(sh) = self.box_shadow {
            self.render_box_shadow(render, sh, radius);
        }

        if let Some(bg_style) = self.background.clone() {
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            } else {
                let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            }
        }

        if let (Some(width), Some(border_style)) = (self.border_width, self.border_color.clone()) {
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                let draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(border_style));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            } else {
                match border_style {
                    // 纯色：四矩形填充（保持既有像素观感、规避 stroke 截断毛边）。
                    ColorStyle::Color(color) => {
                        let draw_attr = DrawAttr::new()
                            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));

                        let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, width as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr.clone())));

                        let bottom = Rectangle::new(self.x as i32, (self.y + self.height - width) as i32, self.width as i32, width as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr.clone())));

                        let left = Rectangle::new(self.x as i32, self.y as i32, width as i32, self.height as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr.clone())));

                        let right = Rectangle::new((self.x + self.width - width) as i32, self.y as i32, width as i32, self.height as i32);
                        render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
                    }
                    // 渐变：改走一次描边（四矩形各自渐变会割裂）。
                    ColorStyle::Gradient(_) => {
                        let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                        let draw_attr = DrawAttr::new()
                            .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(border_style));
                        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
                    }
                    ColorStyle::None => {}
                }
            }
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
