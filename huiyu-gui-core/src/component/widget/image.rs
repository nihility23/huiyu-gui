//! 图像控件模块
//! 提供图像显示组件，支持多种适配模式和文件加载

use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::widget_trait::Widget;
use std::sync::Arc;

/// 图像适配模式枚举
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ImageFit {
    /// 保持比例完整显示图像，可能有留白（取宽高比中较小的缩放比）
    Contain,
    /// 保持比例填满显示区域，可能裁剪（取宽高比中较大的缩放比）
    Cover,
    /// 拉伸图像以完全填充显示区域（不保持比例）
    Fill,
    /// 按高等比例缩放，高度填满显示区域，宽度按比例计算
    FitHeight,
    /// 按宽等比例缩放，宽度填满显示区域，高度按比例计算
    FitWidth,
    /// 使用图像原始尺寸，居中显示
    None,
    /// 按原始比例缩放，取较短边填满，等比缩放（与Contain相同）
    ScaleDown,
}

/// 解码后的图像数据
struct DecodedImage {
    /// RGBA 像素数据
    data: Vec<u8>,
    /// 图像宽度
    width: u32,
    /// 图像高度
    height: u32,
}

/// 图像控件结构体
pub struct Image {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 显示区域的宽度
    pub width: f32,
    /// 显示区域的高度
    pub height: f32,
    /// 图像适配模式
    pub fit: ImageFit,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 图像源路径
    pub src: Option<String>,
    /// 解码后的图像数据
    decoded: Option<DecodedImage>,
    /// 图像加载是否出错
    load_error: bool,
    /// 背景颜色
    pub background_color: Option<Color>,
    /// 边框颜色
    pub border_color: Option<String>,
}

impl Image {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            fit: ImageFit::Fill,
            border_radius: 0.0,
            src: None,
            decoded: None,
            load_error: false,
            background_color: None,
            border_color: None,
        }
    }

    pub fn set_fit(&mut self, fit: ImageFit) {
        self.fit = fit;
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = radius;
    }

    /// 设置图片源路径并加载
    pub fn set_src(&mut self, path: &str) {
        self.src = Some(path.to_string());
        self.load_error = false;
        self.decoded = None;
        self.load_image();
    }

    /// 从文件加载图片
    fn load_image(&mut self) {
        if let Some(ref path) = self.src {
            // 尝试直接路径和相对于 assets 目录的路径
            let result = image::open(path)
                .or_else(|_| {
                    let abs_path = std::path::Path::new(path);
                    if !abs_path.is_absolute() {
                        // 尝试从可执行文件所在目录查找
                        if let Ok(exe_dir) = std::env::current_exe() {
                            if let Some(parent) = exe_dir.parent() {
                                let full_path = parent.join(path);
                                image::open(&full_path)
                            } else {
                                Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "no parent dir")))
                            }
                        } else {
                            Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "no exe dir")))
                        }
                    } else {
                        Err(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::NotFound, "not found")))
                    }
                });
            match result {
                Ok(img) => {
                    let rgba = img.to_rgba8();
                    tracing::info!("Loaded image '{}': {}x{} pixels", path, rgba.width(), rgba.height());
                    self.decoded = Some(DecodedImage {
                        data: rgba.as_raw().clone(),
                        width: rgba.width(),
                        height: rgba.height(),
                    });
                    self.load_error = false;
                }
                Err(e) => {
                    tracing::warn!("Failed to load image '{}': {}", path, e);
                    self.load_error = true;
                    self.decoded = None;
                }
            }
        }
    }

    /// 从字节数据加载图片
    pub fn load_from_bytes(&mut self, data: Vec<u8>) {
        match image::load_from_memory(&data) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                self.decoded = Some(DecodedImage {
                    data: rgba.as_raw().clone(),
                    width: rgba.width(),
                    height: rgba.height(),
                });
                self.load_error = false;
            }
            Err(e) => {
                tracing::warn!("Failed to decode image from bytes: {}", e);
                self.load_error = true;
                self.decoded = None;
            }
        }
    }

    /// 根据 fit 模式计算实际绘制区域
    fn calc_draw_rect(&self, img_w: f32, img_h: f32) -> (f32, f32, f32, f32) {
        let area_w = self.width;
        let area_h = self.height;

        match self.fit {
            ImageFit::Fill => (self.x, self.y, area_w, area_h),
            ImageFit::Contain | ImageFit::ScaleDown => {
                let scale = (area_w / img_w).min(area_h / img_h);
                let draw_w = img_w * scale;
                let draw_h = img_h * scale;
                let dx = self.x + (area_w - draw_w) / 2.0;
                let dy = self.y + (area_h - draw_h) / 2.0;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::Cover => {
                let scale = (area_w / img_w).max(area_h / img_h);
                let draw_w = img_w * scale;
                let draw_h = img_h * scale;
                let dx = self.x + (area_w - draw_w) / 2.0;
                let dy = self.y + (area_h - draw_h) / 2.0;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::FitWidth => {
                let scale = area_w / img_w;
                let draw_w = area_w;
                let draw_h = img_h * scale;
                let dx = self.x;
                let dy = self.y + (area_h - draw_h) / 2.0;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::FitHeight => {
                let scale = area_h / img_h;
                let draw_w = img_w * scale;
                let draw_h = area_h;
                let dx = self.x + (area_w - draw_w) / 2.0;
                let dy = self.y;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::None => {
                let dx = self.x + (area_w - img_w) / 2.0;
                let dy = self.y + (area_h - img_h) / 2.0;
                (dx, dy, img_w, img_h)
            }
        }
    }
}

impl Widget for Image {
    fn render(&self, render: &mut dyn Render) {
        // 绘制背景
        let bg_color = self.background_color.unwrap_or(Color::rgb(45, 45, 50));
        let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));

        if let Some(ref decoded) = self.decoded {
            // 计算绘制区域
            let (dx, dy, dw, dh) = self.calc_draw_rect(decoded.width as f32, decoded.height as f32);

            // Cover/FitWidth/FitHeight 可能超出显示区域，需要裁剪
            let need_clip = matches!(self.fit, ImageFit::Cover | ImageFit::FitWidth | ImageFit::FitHeight);
            if need_clip {
                render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
            }

            // 使用 Shape::Image 纳入 Shape 渲染管线，避免被后续 flush 覆盖
            let img_data = ImageData::new(
                Arc::new(decoded.data.clone()),
                decoded.width, decoded.height,
                dx, dy, dw, dh,
            );
            render.draw_shape(Shape::Image(img_data));

            if need_clip {
                render.pop_clip();
            }
        } else if self.load_error {
            // 加载失败：显示错误提示
            let text_shape = Text::new(
                (self.x + 4.0) as i32,
                (self.y + self.height / 2.0 + 5.0) as i32,
                "Load failed".to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 100, 100))));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        } else if self.src.is_some() {
            // 有路径但未加载
            let text_shape = Text::new(
                (self.x + 4.0) as i32,
                (self.y + self.height / 2.0 + 5.0) as i32,
                "Loading...".to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(150, 150, 160))));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        }

        // 绘制边框
        if let Some(ref border_color) = self.border_color {
            let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            if let Ok(color) = Color::parse(border_color) {
                let draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new()
                        .line_width(1)
                        .color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, draw_attr)));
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

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "src" => self.set_src(value),
            "background-color" => {
                if let Ok(c) = Color::parse(value) {
                    self.background_color = Some(c);
                }
            }
            "border-color" => self.border_color = Some(value.to_string()),
            "fit" => {
                self.fit = match value {
                    "contain" | "Contain" => ImageFit::Contain,
                    "cover" | "Cover" => ImageFit::Cover,
                    "fill" | "Fill" => ImageFit::Fill,
                    "fit-width" | "FitWidth" => ImageFit::FitWidth,
                    "fit-height" | "FitHeight" => ImageFit::FitHeight,
                    "scale-down" | "ScaleDown" => ImageFit::ScaleDown,
                    "none" | "None" => ImageFit::None,
                    _ => ImageFit::Fill,
                };
            }
            "border-radius" => {
                if let Ok(r) = value.parse::<f32>() {
                    self.border_radius = r;
                }
            }
            _ => {}
        }
    }
}
