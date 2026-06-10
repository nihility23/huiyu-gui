//! 加载指示器控件模块
//! 提供旋转动画风格的加载状态指示组件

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
/// 用于显示加载状态的旋转动画指示器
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
    /// 当前旋转角度（弧度），用于动画
    pub angle: f32,
    /// 是否显示文本提示
    pub show_text: bool,
    /// 提示文本内容
    pub text: String,
    /// 指示器颜色
    pub color: Color,
    /// 背景颜色
    pub background_color: Option<Color>,
}

impl Loading {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            size: LoadingSize::Medium,
            angle: 0.0,
            show_text: true,
            text: "Loading...".to_string(),
            color: Color::rgb(100, 150, 250),
            background_color: None,
        }
    }

    /// 获取指示器直径
    fn indicator_size(&self) -> f32 {
        match self.size {
            LoadingSize::Small => 16.0,
            LoadingSize::Medium => 24.0,
            LoadingSize::Large => 32.0,
        }
    }

    /// 推进动画帧，更新旋转角度
    pub fn tick(&mut self) {
        self.angle += 0.1;
        if self.angle > std::f32::consts::PI * 2.0 {
            self.angle -= std::f32::consts::PI * 2.0;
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
}

impl Loading {
    pub fn render(&self, render: &mut dyn Render) {
        // 先用背景色填充整个 Loading 区域，清除旧内容（避免增量渲染时残影）
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_color = self.background_color.unwrap_or(Color::rgba(30, 30, 35, 255));
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        let indicator_size = self.indicator_size();
        let center_x = self.x + self.width / 2.0;
        let center_y = if self.show_text {
            self.y + self.height / 2.0 - 10.0
        } else {
            self.y + self.height / 2.0
        };
        let radius = (indicator_size / 2.0) as i32;

        // 绘制旋转弧形（加载指示器）
        let arc = Arc {
            center: Point::new(center_x as i32, center_y as i32),
            radius: radius as u32,
            start_angle: self.angle,
            end_angle: self.angle + std::f32::consts::PI * 1.5,
        };
        let arc_draw_attr = DrawAttr::new()
            .stroke_attr(StrokeAttr::new()
                .line_width(3)
                .color_style(ColorStyle::Color(self.color)));
        render.draw_shape(Shape::Arc(ShapeAttr(arc, arc_draw_attr)));

        // 绘制提示文本
        if self.show_text {
            let text_color = Color::rgb(180, 180, 190);
            let text_shape = Text::new(
                (center_x - 30.0) as i32,
                (center_y + indicator_size / 2.0 + 8.0) as i32,
                self.text.clone(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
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
}
