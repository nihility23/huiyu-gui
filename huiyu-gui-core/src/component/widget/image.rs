//! 图像控件模块
//! 提供图像显示组件，支持多种适配模式和加载状态管理

use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;

/// 图像适配模式枚举
/// 定义图像在显示区域中的适配方式
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ImageFit {
    /// 包含模式：保持比例完整显示图像，可能有留白
    Contain,
    /// 覆盖模式：保持比例填满显示区域，可能裁剪部分图像
    Cover,
    /// 填充模式：拉伸图像以完全填充显示区域
    Fill,
    /// 无适配：使用图像原始尺寸
    None,
}

/// 图像控件结构体
/// 用于显示图片的UI组件，支持加载状态管理和多种显示模式
pub struct Image {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 显示区域的宽度
    pub width: f32,
    /// 显示区域的高度
    pub height: f32,
    /// 图像数据（字节向量，可选）
    pub data: Option<Vec<u8>>,
    /// 图像适配模式
    pub fit: ImageFit,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 是否正在加载图像
    pub is_loading: bool,
    /// 图像加载是否出错
    pub load_error: bool,
    /// 图像源路径（可选，用于 {{}} 绑定）
    pub src: Option<String>,
}

impl Image {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            data: None,
            fit: ImageFit::Contain,
            border_radius: 0.0,
            is_loading: false,
            load_error: false,
            src: None,
        }
    }

    pub fn set_fit(&mut self, fit: ImageFit) {
        self.fit = fit;
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = radius;
    }

    pub fn load_from_bytes(&mut self, data: Vec<u8>) {
        self.data = Some(data);
        self.is_loading = false;
        self.load_error = false;
    }
}

impl Image {
    pub fn render(&self, render: &mut dyn Render) {
        let draw_rect = |render: &mut dyn Render, x: f32, y: f32, width: f32, height: f32, color: Color| {
            let rect = Rectangle::new(x as i32, y as i32, width as i32, height as i32);
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        };

        let draw_text = |render: &mut dyn Render, text: &str, x: f32, y: f32, font_size: f32, color: Color| {
            let text_shape = Text::new(x as i32, y as i32, text.to_string())
                .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, draw_attr)));
        };

        if self.is_loading {
            draw_rect(render, self.x, self.y, self.width, self.height, Color::rgb(60, 60, 65));
            draw_text(render, "⏳ Loading...", self.x + self.width/2.0 - 40.0, self.y + self.height/2.0 + 5.0, 14.0,
                      Color::rgb(150, 150, 160));
        } else if self.load_error {
            draw_rect(render, self.x, self.y, self.width, self.height, Color::rgb(80, 60, 60));
            draw_text(render, "✗ Load failed", self.x + self.width/2.0 - 40.0, self.y + self.height/2.0 + 5.0, 14.0,
                      Color::rgb(200, 100, 100));
        } else if let Some(_data) = &self.data {
            draw_rect(render, self.x, self.y, self.width, self.height, Color::rgb(70, 70, 80));

            let color = Color::rgba(100, 150, 250, 200);
            match self.fit {
                ImageFit::Contain => {
                    let size = self.width.min(self.height);
                    draw_rect(render,
                        self.x + (self.width - size)/2.0,
                        self.y + (self.height - size)/2.0,
                        size, size,
                        color);
                }
                ImageFit::Cover => {
                    draw_rect(render, self.x, self.y, self.width, self.height, color);
                }
                _ => {
                    draw_rect(render, self.x, self.y, self.width, self.height, color);
                }
            }
            draw_text(render, "🖼️", self.x + self.width/2.0 - 8.0, self.y + self.height/2.0 + 8.0, 16.0,
                      Color::rgb(255, 255, 255));
        } else {
            draw_rect(render, self.x, self.y, self.width, self.height, Color::rgb(60, 60, 65));
            draw_text(render, "🖼️ No image", self.x + self.width/2.0 - 40.0, self.y + self.height/2.0 + 5.0, 14.0,
                      Color::rgb(150, 150, 160));
        }

        let border_width = 1.0;
        let border_color = Color::rgb(100, 100, 110);
        draw_rect(render, self.x, self.y, self.width, border_width, border_color);
        draw_rect(render, self.x, self.y + self.height - border_width, self.width, border_width, border_color);
        draw_rect(render, self.x, self.y, border_width, self.height, border_color);
        draw_rect(render, self.x + self.width - border_width, self.y, border_width, self.height, border_color);
    }
}

impl Widget for Image {
    fn render(&self, render: &mut dyn Render) {
        Image::render(self, render);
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
        match attr_name {
            "src" => self.src = Some(value.to_string()),
            _ => {}
        }
    }
}
