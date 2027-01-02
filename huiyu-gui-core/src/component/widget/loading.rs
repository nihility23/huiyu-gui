//! 加载指示器控件模块
//! 提供旋转动画风格的加载状态指示组件
//! 内部使用 FrameAnimation 帧同步机制驱动旋转动画

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::arc::Arc;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;
use crate::component::widget::frame_animation::FrameAnimation;
use crate::component::widget::label::BgSource;

/// 加载指示器尺寸枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LoadingSize {
    /// 小尺寸（16px）
    Small,
    /// 中等尺寸（24px）
    Medium,
    /// 大尺寸（32px）
    Large,
}

/// 加载指示器控件结构体
/// 内部使用 FrameAnimation 帧同步机制驱动旋转动画
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Loading {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 控件的宽度
    pub width: f32,
    /// 控件的高度
    pub height: f32,
    /// 加载指示器尺寸
    pub size: LoadingSize,
    /// 当前旋转角度（弧度），由 FrameAnimation 驱动
    #[bind(skip)]
    pub angle: f32,
    /// 是否显示文本提示
    pub show_text: bool,
    /// 提示文本内容
    pub text: String,
    /// 指示器颜色
    pub color: Color,
    /// 背景颜色（可选，支持纯色与 linear-gradient 渐变）
    pub background_color: Option<ColorStyle>,
    /// 无显式 background-color 时的继承底色来源（构建期注入，见 [`BgSource`]）。
    /// 未声明背景或声明 transparent 时用它同色擦除上一帧弧段（视觉上等于露出父级底色）。
    pub inherited_bg: Option<BgSource>,
    /// 内部帧同步动画驱动器
    frame_animation: FrameAnimation,
}

impl Loading {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let mut fa = FrameAnimation::new(x, y, width, height);
        fa.start(); // 自动开始
        Self {
            x, y, width, height,
            size: LoadingSize::Medium,
            angle: 0.0,
            show_text: true,
            text: "Loading...".to_string(),
            color: Color::rgb(100, 150, 250),
            background_color: None,
            inherited_bg: None,
            frame_animation: fa,
        }
    }

    /// 获取指示器直径
    fn indicator_size(&self) -> f32 {
        match self.size {
            LoadingSize::Small => 12.0,
            LoadingSize::Medium => 18.0,
            LoadingSize::Large => 24.0,
        }
    }

    /// 帧同步信号：由渲染管线每帧调用
    /// 通过内部 FrameAnimation 驱动旋转角度
    pub fn tick(&mut self) {
        if self.frame_animation.tick() {
            // 每帧递增旋转角度（与渲染管线同步）
            self.angle += 0.1;
            if self.angle > std::f32::consts::PI * 2.0 {
                self.angle -= std::f32::consts::PI * 2.0;
            }
        }
    }

    pub fn set_size_type(&mut self, size: LoadingSize) {
        self.size = size;
    }

    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    /// 获取当前帧计数（来自 FrameAnimation）
    pub fn current_frame(&self) -> u64 {
        self.frame_animation.current_frame
    }
}

impl Loading {
    pub fn render(&self, render: &mut dyn Render) {
        // 背景铺底（增量渲染必须先清除旧弧段）：
        // - 显式非透明 background-color → 用它（纯色 / 渐变）；
        // - 未声明、或声明 transparent → 用擦除色（继承纯色 > 主题面兜底）。
        //   视觉上「无背景」= 露出父级底色，物理上仍需同色清掉上一帧旋转弧段像素。
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_style = match &self.background_color {
            Some(cs) if cs.solid_color().map(|c| c.alpha > 0).unwrap_or(true) => cs.clone(),
            _ => ColorStyle::Color(
                self.inherited_bg
                    .map(|b| b.resolve())
                    .unwrap_or_else(|| crate::theme::get_theme().surface_color),
            ),
        };
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(bg_style));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let indicator_size = self.indicator_size();
        let center_x = self.x + self.width / 2.0;
        let center_y = if self.show_text {
            self.y + self.height / 2.0 - 6.0
        } else {
            self.y + self.height / 2.0
        };
        let radius = indicator_size / 2.0;

        // 绘制渐变旋转弧：将 270 度弧分成多段，每段透明度递减
        let total_arc = std::f32::consts::PI * 1.5; // 270 度
        let num_segments = 8;
        let seg_angle = total_arc / num_segments as f32;

        for i in 0..num_segments {
            let progress = i as f32 / (num_segments - 1) as f32;
            // 从完全不透明渐变到几乎透明
            let alpha = (255.0 * (1.0 - progress * 0.85)) as u8;
            let seg_color = Color::rgba(self.color.red, self.color.green, self.color.blue, alpha);

            let start_angle = self.angle + seg_angle * i as f32;
            let end_angle = start_angle + seg_angle + 0.02; // 微小重叠避免缝隙

            let arc = Arc {
                center: Point::new(center_x as i32, center_y as i32),
                radius: radius as u32,
                start_angle,
                end_angle,
            };
            let arc_draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new()
                    .line_width(2)
                    .color_style(ColorStyle::Color(seg_color)));
            render.draw_shape(Shape::Arc(ShapeAttr(arc, arc_draw_attr)));
        }

        // 绘制提示文本
        if self.show_text {
            let text_color = Color::rgb(180, 180, 190);
            let text_shape = Text::new(
                (center_x - 30.0) as i32,
                (center_y + indicator_size / 2.0 + 6.0) as i32,
                self.text.clone(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 10.0));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        }
    }
}

impl Widget for Loading {
    fn render(&self, render: &mut dyn Render) {
        Loading::render(self, render);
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // text/color/show-text/background-color 等可解析字段交由派生宏统一绑定。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

#[cfg(test)]
include!("../../../core_tests/component/widget/loading.rs");
