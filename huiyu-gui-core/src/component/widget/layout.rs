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
}

impl Widget for Layout {
    fn render(&self, render: &mut dyn Render) {
        let radius = self.border_radius.unwrap_or(0.0).min(self.width.min(self.height) / 2.0);
        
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
