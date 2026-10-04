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
use std::cell::RefCell;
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
    /// 使用图像原始尺寸（不缩放），居中显示；超出显示区域的部分裁剪掉
    None,
    /// 按原始比例缩放，取较短边填满，等比缩放（与Contain相同）
    ScaleDown,
}

/// 解码后的图像数据
///
/// 像素数据以 `Arc<Vec<u8>>` 持有：加载/解码只发生一次，后续每次 render
/// 仅做引用计数克隆（零拷贝），避免滚动重绘时反复深拷贝整张位图。
struct DecodedImage {
    /// RGBA 像素数据（共享，渲染时零拷贝复用）
    data: Arc<Vec<u8>>,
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
    /// 按当前显示尺寸缩放并预乘后的位图缓存。
    ///
    /// 图片缩放重采样与 RGBA→预乘转换都只取决于「源像素 + 目标尺寸」，
    /// 与绘制位置无关。缓存后每帧只需一次 1:1 blit，避免滚动/重绘时
    /// 反复对整张图做重采样与逐像素乘除（这是此前滚动卡顿的主要来源）。
    scaled_cache: RefCell<Option<ScaledCache>>,
}

/// 缩放 + 预乘后的图片位图缓存
struct ScaledCache {
    /// 缓存对应的目标宽度（逻辑像素取整）
    dst_w: u32,
    /// 缓存对应的目标高度（逻辑像素取整）
    dst_h: u32,
    /// 预乘 alpha 后的像素数据
    data: Arc<Vec<u8>>,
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
            scaled_cache: RefCell::new(None),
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
                    let (w, h) = (rgba.width(), rgba.height());
                    tracing::debug!("Loaded image '{}': {}x{} pixels", path, w, h);
                    self.decoded = Some(DecodedImage {
                        data: Arc::new(rgba.into_raw()),
                        width: w,
                        height: h,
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
                let (w, h) = (rgba.width(), rgba.height());
                self.decoded = Some(DecodedImage {
                    data: Arc::new(rgba.into_raw()),
                    width: w,
                    height: h,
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

    /// 取得"按目标物理尺寸缩放 + 已预乘"的位图（命中缓存则直接复用）。
    ///
    /// `tw`/`th` 为**物理像素**目标尺寸（已乘 DPI 缩放因子）。位图按物理分辨率
    /// 生成，后端 Pattern 缩放比 dst_w/img_w≈1/sf 再叠加 scale_transform(×sf) 即 1:1
    /// 落到物理像素，避免"逻辑分辨率位图被上采样"造成的模糊。
    fn get_scaled_premultiplied(
        &self,
        decoded: &DecodedImage,
        tw: u32,
        th: u32,
    ) -> Option<Arc<Vec<u8>>> {
        if let Some(cached) = self.scaled_cache.borrow().as_ref() {
            if cached.dst_w == tw && cached.dst_h == th {
                return Some(Arc::clone(&cached.data));
            }
        }

        // 未命中：执行缩放重采样 + 预乘（仅在尺寸变化时发生，非常驻开销）
        let src = image::RgbaImage::from_raw(decoded.width, decoded.height, decoded.data.as_ref().clone())?;
        // 原图与目标尺寸一致时跳过重采样
        let resized: image::RgbaImage = if decoded.width == tw && decoded.height == th {
            src
        } else {
            image::imageops::resize(&src, tw, th, image::imageops::FilterType::Lanczos3)
        };

        let raw = resized.as_raw();
        let mut premultiplied = Vec::with_capacity(raw.len());
        for chunk in raw.chunks(4) {
            let r = chunk[0] as u32;
            let g = chunk[1] as u32;
            let b = chunk[2] as u32;
            let a = chunk[3] as u32;
            premultiplied.push(((r * a + 128) / 255) as u8);
            premultiplied.push(((g * a + 128) / 255) as u8);
            premultiplied.push(((b * a + 128) / 255) as u8);
            premultiplied.push(chunk[3]);
        }
        let data = Arc::new(premultiplied);
        *self.scaled_cache.borrow_mut() = Some(ScaledCache { dst_w: tw, dst_h: th, data: Arc::clone(&data) });
        Some(data)
    }

    /// 为 `fit: none` 构造"仅控件可视子矩形"的预乘位图（1:1 逻辑像素，居中）。
    ///
    /// 原图按原尺寸居中于控件，超出部分裁剪。直接绘制整张原图会让后端每帧拷贝/重建
    /// 数兆像素的 Pixmap（滚动卡顿主因）。这里只提取与控件矩形相交的那一小块源像素，
    /// 目标尺寸即该子矩形的逻辑尺寸，缓冲区极小。返回 None 表示二者不相交（无需绘制）。
    fn build_none_crop(&self, decoded: &DecodedImage) -> Option<ImageData> {
        let iw = decoded.width;
        let ih = decoded.height;
        // 原尺寸居中后的绘制矩形（逻辑像素，fit:none 下 1 源像素 = 1 逻辑像素）
        let dx = self.x + (self.width - iw as f32) / 2.0;
        let dy = self.y + (self.height - ih as f32) / 2.0;
        // 控件可视矩形与图像绘制矩形求交
        let ix0 = dx.max(self.x);
        let iy0 = dy.max(self.y);
        let ix1 = (dx + iw as f32).min(self.x + self.width);
        let iy1 = (dy + ih as f32).min(self.y + self.height);
        if ix0 >= ix1 || iy0 >= iy1 {
            return None;
        }
        // 交集映射回源像素坐标（1:1）
        let sx0 = ((ix0 - dx).floor().max(0.0) as u32).min(iw);
        let sy0 = ((iy0 - dy).floor().max(0.0) as u32).min(ih);
        let sx1 = ((ix1 - dx).ceil().max(0.0) as u32).min(iw);
        let sy1 = ((iy1 - dy).ceil().max(0.0) as u32).min(ih);
        let cw = sx1.saturating_sub(sx0);
        let ch = sy1.saturating_sub(sy0);
        if cw == 0 || ch == 0 {
            return None;
        }
        let src = &decoded.data;
        let stride = iw as usize;
        let mut buf = vec![0u8; (cw as usize * ch as usize) * 4];
        for row in 0..ch as usize {
            let s = ((sy0 as usize + row) * stride + sx0 as usize) * 4;
            let d = row * cw as usize * 4;
            let end = (s + cw as usize * 4).min(src.len());
            if s >= end {
                break;
            }
            buf[d..d + (end - s)].copy_from_slice(&src[s..end]);
        }
        // 预乘 alpha（后端对已预乘数据跳过自身转换）
        for chunk in buf.chunks_mut(4) {
            let a = chunk[3] as u32;
            chunk[0] = ((chunk[0] as u32 * a + 127) / 255) as u8;
            chunk[1] = ((chunk[1] as u32 * a + 127) / 255) as u8;
            chunk[2] = ((chunk[2] as u32 * a + 127) / 255) as u8;
        }
        // 目标位置取整到源像素边界，避免亚像素抖动
        let tx = dx + sx0 as f32;
        let ty = dy + sy0 as f32;
        Some(ImageData::new_premultiplied(
            Arc::new(buf),
            cw,
            ch,
            tx,
            ty,
            cw as f32,
            ch as f32,
        ))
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
            // fit: none 特殊路径——原尺寸居中、超出裁剪。若把整张原图（可能数兆像素）
            // 交给渲染后端，draw_image_shape 每帧都会 `pixels.to_vec()` 整块拷贝并重建
            // Pixmap，滚动时逐帧放大为严重卡顿（且 DPI>1 时还会被 Lanczos 放大）。
            // 这里只裁剪出与控件矩形相交的那一小块源像素，按 1:1 逻辑尺寸预乘后绘制，
            // 缓冲区仅可视区大小，开销与其余缩略图同量级。
            if self.fit == ImageFit::None {
                if let Some(img) = self.build_none_crop(decoded) {
                    render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
                    render.draw_shape(Shape::Image(img));
                    render.pop_clip();
                }
            } else {
            // 计算绘制区域
            let (dx, dy, dw, dh) = self.calc_draw_rect(decoded.width as f32, decoded.height as f32);

            // Cover/FitWidth/FitHeight 等比放大后可能超出显示区域；None 按原尺寸居中，
            // 原图大于显示区域时同样会溢出——均需裁剪到控件矩形，超出部分不绘制。
            let need_clip = matches!(self.fit, ImageFit::Cover | ImageFit::FitWidth | ImageFit::FitHeight | ImageFit::None);
            if need_clip {
                render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
            }

            // 使用 Shape::Image 纳入 Shape 渲染管线，避免被后续 flush 覆盖。
            // 优先使用"按物理尺寸缩放 + 已预乘"的缓存位图：后端 1:1 落到物理像素，
            // 既避免每帧重采样/预乘开销，又避免逻辑分辨率位图被上采样导致的模糊。
            let sf = render.get_scale_factor().max(1.0);
            let tw = (dw * sf).round().max(1.0) as u32;
            let th = (dh * sf).round().max(1.0) as u32;
            let cached = self.get_scaled_premultiplied(decoded, tw, th);
            let img_data = match cached {
                Some(data) => ImageData::new_premultiplied(
                    data,
                    tw, th,
                    dx, dy, dw, dh,
                ),
                None => ImageData::new(
                    Arc::clone(&decoded.data),
                    decoded.width, decoded.height,
                    dx, dy, dw, dh,
                ),
            };
            render.draw_shape(Shape::Image(img_data));

            if need_clip {
                render.pop_clip();
            }
            }
        } else if self.load_error {
            // 加载失败：显示错误提示
            let text_shape = Text::new(
                (self.x + 4.0) as i32,
                (self.y + (self.height - 12.0) / 2.0) as i32,
                "Load failed".to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 100, 100))));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        } else if self.src.is_some() {
            // 有路径但未加载
            let text_shape = Text::new(
                (self.x + 4.0) as i32,
                (self.y + (self.height - 12.0) / 2.0) as i32,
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
