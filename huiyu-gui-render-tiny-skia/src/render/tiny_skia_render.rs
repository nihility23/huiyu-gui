//! TinySkia 渲染器实现
//! 
//! 实现基于 tiny-skia 库的 2D 矢量图形渲染器，
//! 支持矩形、圆形、椭圆、多边形、线条、圆弧、扇形和文本等基本图形的绘制。
//! 使用 cosmic-text 库进行高质量文本渲染，支持字体加载和文本排版。

use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::arc::Arc as GraphicsArc;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::ellipse::{Ellipse, EllipseA};
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::sector::Sector;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::triangle::Triangle;
use huiyu_gui_graphics::layer::Layer;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::gradient::Gradient;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pattern, Pixmap, PixmapPaint, Rect, Shader, SpreadMode, Transform};
use std::sync::{Arc, RwLock, Mutex};
use cosmic_text::{FontSystem, SwashCache, Buffer, Metrics, Attrs, Shaping, Color as CosmicColor, Family};
use huiyu_gui_common::util::font_util::load_msyh_font;

/// TinySkia 渲染器结构体
/// 
/// 核心渲染引擎，管理像素缓冲区、字体系统和图层栈，
/// 支持高 DPI 缩放和裁剪区域管理。
pub struct TinySkiaRender {
    /// 渲染区域宽度（逻辑像素）
    width: u32,
    /// 渲染区域高度（逻辑像素）
    height: u32,
    /// 缩放因子（用于高 DPI 显示）
    scale_factor: f32,
    /// 像素图缓冲区（线程安全）
    pixmap: RwLock<Pixmap>,
    /// 字体系统（用于文本渲染）
    font_system: Mutex<FontSystem>,
    /// Swash 字体缓存（加速字形光栅化）
    swash_cache: Mutex<SwashCache>,
    /// 图层栈
    layers: RwLock<Vec<Layer>>,
    /// 裁剪区域栈，存储逻辑像素坐标的 (x, y, width, height)
    clip_stack: RwLock<Vec<(i32, i32, u32, u32)>>,
    /// 保存的背景像素缓冲区（用于 Overlay 渲染优化）
    saved_background: RwLock<Option<Pixmap>>,
    /// 裁剪 Mask 缓存（避免每次带 clip 绘制分配全屏 mask 内存）
    clip_mask: Mutex<Option<tiny_skia::Mask>>,
    /// 文本宽度缓存：(文本内容, 字号 bits) → 逻辑像素宽度
    /// 避免每次 render 都重新做完整的 cosmic-text shaping（极昂贵）
    text_width_cache: Mutex<std::collections::HashMap<(String, u32), f32>>,
    /// 文本光栅化位图缓存：(文本内容, 字号 bits, 颜色 u32) → 已光栅化的 RGBA8 位图
    /// 滚动时同一行文本只是 y 坐标变化，字形位图完全相同，命中缓存可直接 blit，
    /// 跳过 font_system/shaping/swash 等极昂贵的逐字形光栅化过程，显著提升滚动流畅度。
    text_bitmap_cache: Mutex<std::collections::HashMap<(String, String, u32, u32), CachedTextBitmap>>,
    /// 双缓冲：前台缓冲，保存"上一帧已完成"的画面（物理像素）。
    /// 与 pixmap（当前帧绘制目标，即后台缓冲）配合，滚动时可直接从前台缓冲
    /// 平移复用上一帧已光栅化的像素，避免全量重绘。
    front_buffer: RwLock<Option<Pixmap>>,
}

/// 缓存的单行文本光栅化结果（物理像素 RGBA8，premultiplied 前的普通 RGBA）
struct CachedTextBitmap {
    w: u32,
    h: u32,
    /// 行内像素数据，长度 = w * h * 4
    data: Vec<u8>,
}

/// 文本缓存位图四周预留的 padding（物理像素），用于容纳字形的 side bearing / 上下伸部，
/// 避免最后一个字或字符边缘被裁切。光栅化与 blit 必须共用同一值（blit 时目标坐标减 PAD）。
const TEXT_CACHE_PAD: i32 = 8;

impl TinySkiaRender {
    /// 创建新的 TinySkia 渲染器实例
    /// 
    /// 初始化字体系统、像素缓冲区和图层栈。
    /// 自动加载微软雅黑字体以支持中文显示。
    /// 
    /// # 参数
    /// * `width` - 初始渲染宽度
    /// * `height` - 初始渲染高度
    pub fn new(width: u32, height: u32) -> Self {
        let mut font_system = FontSystem::new();

        // 加载自定义字体
        if let Ok(font_data) = load_msyh_font() {
            font_system.db_mut().load_font_data(font_data);
            tracing::info!("Font loaded successfully with cosmic-text");
        } else {
            tracing::error!("Failed to load font for cosmic-text");
        }

        let swash_cache = SwashCache::new();

        Self {
            width,
            height,
            scale_factor: 1.0,
            pixmap: RwLock::new(Pixmap::new(width, height).unwrap()),
            font_system: Mutex::new(font_system),
            swash_cache: Mutex::new(swash_cache),
            layers: RwLock::new(vec![Layer::new(width, height, vec![])]),
            clip_stack: RwLock::new(vec![]),
            saved_background: RwLock::new(None),
            clip_mask: Mutex::new(None),
            text_width_cache: Mutex::new(std::collections::HashMap::new()),
            text_bitmap_cache: Mutex::new(std::collections::HashMap::new()),
            front_buffer: RwLock::new(None),
        }
    }

    pub fn clear_layers_only(&self) {
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
    }

    fn scale_transform(&self) -> Transform {
        Transform::from_scale(self.scale_factor, self.scale_factor)
    }

    fn draw_rectangle(&self, rectangle: &Rectangle, draw_attr: &DrawAttr) {
        let path;
        let w = rectangle.width as f32;
        let h = rectangle.height as f32;
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        if rectangle.radius.is_none() || rectangle.radius.unwrap().is_zero() {
            path = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(rectangle.x as f32, rectangle.y as f32, w, h).unwrap_or_else(|| {
                tiny_skia::Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap()
            }));
        } else {
            path = self.round_rectangle_path(rectangle);
        }
        self.draw_path(&path, draw_attr);
    }

    /// 生成圆角矩形的矢量路径
    /// 使用二次贝塞尔曲线近似四分之一圆弧
    /// 对于二次贝塞尔曲线近似 90° 圆弧，控制点距圆心距离 = r / cos(45°) = r * sqrt(2)
    /// 顺时针方向绘制：左上 → 右上 → 右下 → 左下
    fn round_rectangle_path(&self, rectangle: &Rectangle) -> Path {
        let radius = rectangle.radius.unwrap();
        let x = rectangle.x as f32;
        let y = rectangle.y as f32;
        let w = rectangle.width as f32;
        let h = rectangle.height as f32;
        let mut pb = PathBuilder::new();

        let tl = radius.top_left.to_f32();
        let tr = radius.top_right.to_f32();
        let br = radius.bottom_right.to_f32();
        let bl = radius.bottom_left.to_f32();

        // 从左上角圆弧的起点开始（顺时针方向）
        pb.move_to(x, y + tl);

        // 左上角圆弧：从 (x, y+tl) 到 (x+tl, y)
        // 圆心 (x+tl, y+tl)，控制点在圆心处（二次贝塞尔近似90°圆弧的控制点就是圆心）
        if tl > 0.0 {
            pb.quad_to(x, y, x + tl, y);
        } else {
            pb.line_to(x, y);
        }

        // 上边 → 右上角
        pb.line_to(x + w - tr, y);
        // 右上角：从 (x+w-tr, y) 到 (x+w, y+tr)
        // 圆心 (x+w-tr, y+tr)
        if tr > 0.0 {
            pb.quad_to(x + w, y, x + w, y + tr);
        } else {
            pb.line_to(x + w, y);
        }

        // 右边 → 右下角
        pb.line_to(x + w, y + h - br);
        // 右下角：从 (x+w, y+h-br) 到 (x+w-br, y+h)
        // 圆心 (x+w-br, y+h-br)
        if br > 0.0 {
            pb.quad_to(x + w, y + h, x + w - br, y + h);
        } else {
            pb.line_to(x + w, y + h);
        }

        // 下边 → 左下角
        pb.line_to(x + bl, y + h);
        // 左下角：从 (x+bl, y+h) 到 (x, y+h-bl)
        // 圆心 (x+bl, y+h-bl)
        if bl > 0.0 {
            pb.quad_to(x, y + h, x, y + h - bl);
        } else {
            pb.line_to(x, y + h);
        }

        // 左边回到起点
        pb.line_to(x, y + tl);
        pb.close();
        pb.finish().unwrap()
    }

    fn draw_circle(&self, circle: &Circle, draw_attr: &DrawAttr) {
        let path = PathBuilder::from_circle(circle.center_x, circle.center_y, circle.radius).unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_ellipse(&self, ellipse: &Ellipse, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(ellipse.center.x as f32 - ellipse.radius_a, ellipse.center.y as f32);
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32 - ellipse.radius_a,
            ellipse.center.y as f32,
            ellipse.center.x as f32,
            ellipse.center.y as f32 - ellipse.radius_b,
            -180.0,
            ellipse.radius_a,
            ellipse.radius_b,
            false,
            true,
        );
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32,
            ellipse.center.y as f32 - ellipse.radius_b,
            ellipse.center.x as f32 + ellipse.radius_a,
            ellipse.center.y as f32,
            -90.0,
            ellipse.radius_b,
            ellipse.radius_a,
            false,
            true,
        );
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32 + ellipse.radius_a,
            ellipse.center.y as f32,
            ellipse.center.x as f32,
            ellipse.center.y as f32 + ellipse.radius_b,
            0.0,
            ellipse.radius_a,
            ellipse.radius_b,
            false,
            true,
        );
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32,
            ellipse.center.y as f32 + ellipse.radius_b,
            ellipse.center.x as f32 - ellipse.radius_a,
            ellipse.center.y as f32,
            -180.0,
            ellipse.radius_b,
            ellipse.radius_a,
            false,
            true,
        );
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_ellipse_a(&self, ellipse_a: &EllipseA, draw_attr: &DrawAttr) {
        let path = PathBuilder::from_oval(Rect::from_xywh(ellipse_a.x as f32, ellipse_a.y as f32, ellipse_a.width as f32, ellipse_a.height as f32).unwrap()).unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_triangle(&self, triangle: &Triangle, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(triangle.p1.x as f32, triangle.p1.y as f32);
        path_builder.line_to(triangle.p2.x as f32, triangle.p2.y as f32);
        path_builder.line_to(triangle.p3.x as f32, triangle.p3.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_polygon(&self, polygon: &Polygon, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        let p = polygon.points.iter().next().unwrap();
        path_builder.move_to(p.x as f32, p.y as f32);
        for p in polygon.points.iter() {
            path_builder.line_to(p.x as f32, p.y as f32);
        }
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr);
    }

    /// 绘制扇形
    fn draw_sector(&self, sector: &Sector, draw_attr: &DrawAttr) {
        let radius_f = sector.radius as f32;
        let center_x_f = sector.center.x as f32;
        let center_y_f = sector.center.y as f32;
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(center_x_f, center_y_f);
        let x_start = center_x_f + radius_f * (sector.start_angle.cos());
        let y_start = center_y_f - radius_f * (sector.start_angle.sin());
        let x_end = center_x_f + radius_f * (sector.end_angle.cos());
        let y_end = center_y_f - radius_f * (sector.end_angle.sin());
        path_builder.line_to(x_start, y_start);
        Self::arc_to(
            &mut path_builder,
            x_start,
            y_start,
            x_end,
            y_end,
            sector.start_angle as f64,
            radius_f,
            radius_f,
            false,
            false,
        );
        path_builder.line_to(center_x_f, center_y_f);
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr);
    }

    fn draw_line(&self, line: &Line, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(line.p1.x as f32, line.p1.y as f32);
        path_builder.line_to(line.p2.x as f32, line.p2.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr);
    }

    /// 绘制圆弧
    fn draw_arc(&self, arc: &GraphicsArc, draw_attr: &DrawAttr) {
        let radius_f = arc.radius as f32;
        let cx = arc.center.x as f32;
        let cy = arc.center.y as f32;

        // 用线段近似圆弧，保证圆形精度
        let total_angle = arc.end_angle - arc.start_angle;
        let num_segments = ((total_angle.abs() * radius_f / 2.0).ceil() as usize).max(8);
        let step = total_angle / num_segments as f32;

        let mut path_builder = PathBuilder::new();
        let start_x = cx + radius_f * arc.start_angle.cos();
        let start_y = cy - radius_f * arc.start_angle.sin();
        path_builder.move_to(start_x, start_y);

        for i in 1..=num_segments {
            let angle = arc.start_angle + step * i as f32;
            let px = cx + radius_f * angle.cos();
            let py = cy - radius_f * angle.sin();
            path_builder.line_to(px, py);
        }

        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr);
    }

    /// 绘制文本（使用 cosmic-text 库进行高质量文本渲染）
    fn draw_image_shape(&self, img_data: &huiyu_gui_graphics::basic_shape::image_data::ImageData) {
        // RGBA → 预乘 alpha 转换。
        // 该转换只取决于像素数据本身（与目标位置/尺寸无关），因此当调用方已提供
        // 预乘数据（如 Image 控件缓存的缩放位图）时直接跳过，避免每次重绘都做
        // 整图的逐像素乘除运算与整块内存分配。
        let owned_premultiplied;
        let pixels: &[u8] = if img_data.premultiplied {
            &img_data.data
        } else {
            let mut premultiplied = Vec::with_capacity(img_data.data.len());
            for chunk in img_data.data.chunks(4) {
                let r = chunk[0] as u32;
                let g = chunk[1] as u32;
                let b = chunk[2] as u32;
                let a = chunk[3] as u32;
                premultiplied.push(((r * a + 128) / 255) as u8);
                premultiplied.push(((g * a + 128) / 255) as u8);
                premultiplied.push(((b * a + 128) / 255) as u8);
                premultiplied.push(chunk[3]);
            }
            owned_premultiplied = premultiplied;
            &owned_premultiplied
        };

        if let Some(src_pixmap) = Pixmap::from_vec(pixels.to_vec(), tiny_skia::IntSize::from_wh(img_data.width, img_data.height).unwrap()) {
            if let Ok(mut pixmap) = self.pixmap.write() {
                let sf = self.scale_factor;
                let img_w = img_data.width as f32;
                let img_h = img_data.height as f32;

                // 创建裁剪 Mask（与 draw_path 逻辑一致）
                let clip = if let Some(ref clip_rect) = img_data.clip {
                    let cw = clip_rect.get_width() * sf;
                    let ch = clip_rect.get_height() * sf;
                    if cw <= 0.0 || ch <= 0.0 {
                        return;
                    }
                    if let Some(tiny_rect) = tiny_skia::Rect::from_xywh(
                        clip_rect.get_x() * sf,
                        clip_rect.get_y() * sf,
                        cw,
                        ch
                    ) {
                        let mut mask = tiny_skia::Mask::new(self.width, self.height).unwrap();
                        let clip_path = PathBuilder::from_rect(tiny_rect);
                        mask.fill_path(
                            &clip_path,
                            tiny_skia::FillRule::Winding,
                            true,
                            Transform::identity()
                        );
                        Some(mask)
                    } else {
                        return;
                    }
                } else {
                    None
                };

                // 目标矩形（逻辑像素）
                let dst_rect = tiny_skia::Rect::from_xywh(
                    img_data.dst_x, img_data.dst_y,
                    img_data.dst_w, img_data.dst_h
                ).unwrap_or_else(|| tiny_skia::Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap());

                // Pattern transform: 将源图像素映射到逻辑坐标
                //   源图(0,0) → 逻辑(dst_x, dst_y)
                //   源图(img_w, img_h) → 逻辑(dst_x+dst_w, dst_y+dst_h)
                // 矩阵 = | dst_w/img_w  0  dst_x |
                //         | 0  dst_h/img_h  dst_y |
                //         | 0  0  1 |
                let pattern_transform = Transform::from_row(
                    img_data.dst_w / img_w, 0.0, 0.0, img_data.dst_h / img_h,
                    img_data.dst_x, img_data.dst_y,
                );
                let pattern = tiny_skia::Pattern::new(
                    src_pixmap.as_ref(),
                    tiny_skia::SpreadMode::Pad,
                    tiny_skia::FilterQuality::Bicubic,
                    1.0,
                    pattern_transform,
                );

                let mut paint = Paint::default();
                paint.shader = pattern;

                // fill_rect 使用 scale_transform 处理 DPI 缩放，与其他 Shape 一致
                pixmap.fill_rect(dst_rect, &paint, self.scale_transform(), clip.as_ref());
            }
        }
    }

    fn draw_text_shape(&self, text: &Text, draw_attr: &DrawAttr) {
        let color = match &draw_attr.fill_attr {
            Some(fill_attr) => match &fill_attr.color_style {
                ColorStyle::Color(c) => CosmicColor::rgba(c.red, c.green, c.blue, c.alpha),
                _ => CosmicColor::rgb(0, 0, 0),
            },
            None => CosmicColor::rgb(0, 0, 0),
        };
        let color_bits = {
            let (r, g, b, a) = color.as_rgba_tuple();
            ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32)
        };

        // 将逻辑像素的clip_rect转为物理像素
        let clip_rect = draw_attr.clip_mask.as_ref().map(|rect| {
            let sf = self.scale_factor;
            ((rect.get_x() * sf) as i32, (rect.get_y() * sf) as i32,
             ((rect.get_x() + rect.get_width()) * sf) as i32,
             ((rect.get_y() + rect.get_height()) * sf) as i32)
        });

        // 文本位置转为物理像素
        let physical_x = (text.x as f32 * self.scale_factor) as i32;
        let physical_y = (text.y as f32 * self.scale_factor) as i32;

        // 缓存 key：文本内容 + 字体族 + 字号 + 颜色。必须包含字体族，否则不同组件
        // （如 collapse 用 "Microsoft YaHei"、label 用 theme.font_family）若文本/字号/颜色
        // 相同会复用错误的字形位图，导致 tree/collapse 等文本渲染不正确。
        let cache_key = (
            text.content.clone(),
            text.font.family.clone(),
            text.font.size.to_bits(),
            color_bits,
        );

        // 尝试命中文本位图缓存：命中则直接 blit 缓存位图到目标位置，跳过昂贵的 shaping/光栅化
        if let Some(cached) = self.text_bitmap_cache.lock().unwrap().get(&cache_key) {
            self.blit_cached_text(&cached, physical_x, physical_y, &clip_rect);
            return;
        }

        // 未命中：执行真实的字形光栅化
        // 缓存位图四周预留 TEXT_CACHE_PAD 像素，用于容纳字形的 side bearing /
        // 上下伸部（如 g、y、p 的下沉），避免最后一个字或字符边缘被裁切。
        let physical_font_size = text.font.size * self.scale_factor;
        let line_height = physical_font_size * 1.2;
        let metrics = Metrics::new(physical_font_size, line_height);

        let mut font_system = self.font_system.lock().unwrap();
        let mut buffer = Buffer::new(&mut font_system, metrics);

        let mut buffer = buffer.borrow_with(&mut font_system);

        // max_width也转为物理像素
        let max_width = text.max_width.map(|w| w as f32 * self.scale_factor);
        buffer.set_size(max_width, None);

        let attrs = Attrs::new().family(Family::Name(&text.font.family));
        buffer.set_text(&text.content, &attrs, Shaping::Advanced);
        buffer.shape_until_scroll(true);

        // 使用与实际光栅化完全相同的布局（同一字体、字号）测量精确物理行宽，
        // 而非 get_text_width（其内部用默认字体族测量）。否则当文本字体与默认字体
        // 宽度不一致时，位图宽度会偏小，导致 tree/collapse 等组件文本末字被裁切。
        let mut text_line_w = 0.0f32;
        for run in buffer.layout_runs() {
            if run.line_w > text_line_w {
                text_line_w = run.line_w;
            }
        }

        // 位图尺寸 = 文本物理尺寸 + 两侧各 TEXT_CACHE_PAD 余量
        let bmp_w = ((text_line_w.ceil() as i32) + TEXT_CACHE_PAD * 2).max(1) as u32;
        let bmp_h = ((line_height.ceil() as i32) + TEXT_CACHE_PAD * 2).max(1) as u32;
        let mut bmp_data = vec![0u8; (bmp_w * bmp_h * 4) as usize];

        let mut swash_cache = self.swash_cache.lock().unwrap();

        // 光栅化到 bmp_data（相对原点 (PAD,PAD)），而非直接写 pixmap。
        // 注意：blit 时目标坐标需减去该 PAD，最终像素落点与原直接绘制路径完全一致。
        buffer.draw(&mut swash_cache, color, |x, y, w, h, color| {
            let (cr, cg, cb, ca) = color.as_rgba_tuple();
            if ca == 0 {
                return;
            }
            let bx = x + TEXT_CACHE_PAD;
            let by = y + TEXT_CACHE_PAD;
            let inv_a = 255u16.saturating_sub(ca as u16);
            for row in 0..h as i32 {
                let py = by + row;
                if py < 0 || py as u32 >= bmp_h {
                    continue;
                }
                let row_start = (py as usize) * (bmp_w as usize);
                for col in 0..w as i32 {
                    let px = bx + col;
                    if px < 0 || px as u32 >= bmp_w {
                        continue;
                    }
                    let dst_idx = (row_start + px as usize) * 4;
                    bmp_data[dst_idx]     = ((inv_a as u32 * bmp_data[dst_idx]     as u32 + ca as u32 * cr as u32) >> 8) as u8;
                    bmp_data[dst_idx + 1] = ((inv_a as u32 * bmp_data[dst_idx + 1] as u32 + ca as u32 * cg as u32) >> 8) as u8;
                    bmp_data[dst_idx + 2] = ((inv_a as u32 * bmp_data[dst_idx + 2] as u32 + ca as u32 * cb as u32) >> 8) as u8;
                    bmp_data[dst_idx + 3] = ((inv_a as u32 * bmp_data[dst_idx + 3] as u32 + ca as u32 * ca as u32) >> 8) as u8;
                }
            }
        });

        let cached = CachedTextBitmap { w: bmp_w, h: bmp_h, data: bmp_data };
        // 先 blit 到目标（带 clip），再存入缓存供后续复用
        self.blit_cached_text(&cached, physical_x, physical_y, &clip_rect);
        self.text_bitmap_cache.lock().unwrap().insert(cache_key, cached);
    }

    /// 将缓存的文本位图 blit 到 pixmap 的目标物理坐标，并应用 clip 裁剪
    fn blit_cached_text(&self, cached: &CachedTextBitmap, physical_x: i32, physical_y: i32, clip_rect: &Option<(i32, i32, i32, i32)>) {
        let mut pixmap = self.pixmap.write().unwrap();
        let pixmap_width = pixmap.width();
        let pixmap_height = pixmap.height();
        let pixmap_data = pixmap.data_mut();
        let bmp_w = cached.w as i32;
        let bmp_h = cached.h as i32;
        // 缓存内字形原点相对 (TEXT_CACHE_PAD, TEXT_CACHE_PAD)，blit 时目标坐标需减去该 padding
        let origin_x = physical_x - TEXT_CACHE_PAD;
        let origin_y = physical_y - TEXT_CACHE_PAD;

        for by in 0..bmp_h {
            let draw_y = origin_y + by;
            if draw_y < 0 || (draw_y as u32) >= pixmap_height {
                continue;
            }
            if let Some((_, clip_y1, _, clip_y2)) = clip_rect {
                if draw_y < *clip_y1 || draw_y >= *clip_y2 {
                    continue;
                }
            }
            let dst_row_start = (draw_y as usize) * (pixmap_width as usize);
            let src_row_start = (by as usize) * (bmp_w as usize);
            for bx in 0..bmp_w {
                let draw_x = origin_x + bx;
                if draw_x < 0 || (draw_x as u32) >= pixmap_width {
                    continue;
                }
                if let Some((clip_x1, _, clip_x2, _)) = clip_rect {
                    if draw_x < *clip_x1 || draw_x >= *clip_x2 {
                        continue;
                    }
                }
                let src_idx = (src_row_start + bx as usize) * 4;
                let sa = cached.data[src_idx + 3];
                if sa == 0 {
                    continue;
                }
                let dst_idx = (dst_row_start + draw_x as usize) * 4;
                let inv_a = 255u16.saturating_sub(sa as u16);
                let (sr, sg, sb) = (cached.data[src_idx] as u32, cached.data[src_idx + 1] as u32, cached.data[src_idx + 2] as u32);
                pixmap_data[dst_idx]     = ((inv_a as u32 * pixmap_data[dst_idx]     as u32 + sa as u32 * sr) >> 8) as u8;
                pixmap_data[dst_idx + 1] = ((inv_a as u32 * pixmap_data[dst_idx + 1] as u32 + sa as u32 * sg) >> 8) as u8;
                pixmap_data[dst_idx + 2] = ((inv_a as u32 * pixmap_data[dst_idx + 2] as u32 + sa as u32 * sb) >> 8) as u8;
                pixmap_data[dst_idx + 3] = ((inv_a as u32 * pixmap_data[dst_idx + 3] as u32 + sa as u32 * sa as u32) >> 8) as u8;
            }
        }
    }

    /// 绘制通用路径（支持填充和描边）
    fn draw_path(&self, path: &Path, draw_attr: &DrawAttr) {
        let transform = self.scale_transform();
        let clip = if let Some(rect) = &draw_attr.clip_mask {
            let sf = self.scale_factor;
            let cw = rect.get_width() * sf;
            let ch = rect.get_height() * sf;
            if cw <= 0.0 || ch <= 0.0 {
                return; // 裁剪区域无效，跳过绘制
            }
            if let Some(tiny_rect) = tiny_skia::Rect::from_xywh(
                rect.get_x() * sf,
                rect.get_y() * sf,
                cw,
                ch
            ) {
                // 复用缓存的 Mask，避免每次带 clip 的绘制都分配全屏 mask 内存
                let mut mask = if let Some(m) = self.clip_mask.lock().unwrap().take() {
                    m
                } else {
                    tiny_skia::Mask::new(self.width, self.height).unwrap()
                };
                mask.clear();
                let clip_path = PathBuilder::from_rect(tiny_rect);
                mask.fill_path(
                    &clip_path,
                    tiny_skia::FillRule::Winding,
                    true,
                    Transform::identity()
                );
                Some(mask)
            } else {
                return; // 裁剪矩形无效，跳过绘制
            }
        } else {
            None
        };
        
        if let Some(fill_attr) = &draw_attr.fill_attr {
            self.draw_fill_path_with_clip(path, fill_attr, clip.as_ref(), transform);
        }
        if let Some(stroke_path) = &draw_attr.stroke_attr {
            self.draw_stroke_path_with_clip(path, stroke_path, clip.as_ref(), transform);
        }

        // 归还 mask 到缓存，避免下次重复分配全屏内存
        if let Some(mask) = clip {
            *self.clip_mask.lock().unwrap() = Some(mask);
        }
    }

    /// 带裁剪区域的描边路径绘制
    fn draw_stroke_path_with_clip(&self, path: &Path, stroke_attr: &StrokeAttr, clip: Option<&tiny_skia::Mask>, transform: Transform) {
        let paint = Self::create_tiny_skia_paint(&stroke_attr.color_style);
        self.pixmap.write().unwrap().stroke_path(
            path,
            &paint,
            &tiny_skia::Stroke {
                width: stroke_attr.line_width as f32,
                ..Default::default()
            },
            transform,
            clip,
        );
    }

    /// 带裁剪区域的填充路径绘制
    fn draw_fill_path_with_clip(&self, path: &Path, fill_attr: &FillAttr, clip: Option<&tiny_skia::Mask>, transform: Transform) {
        let paint = Self::create_tiny_skia_paint(&fill_attr.color_style);
        self.pixmap.write().unwrap().fill_path(
            path,
            &paint,
            FillRule::default(),
            transform,
            clip,
        );
    }

    /// 无裁剪区域的描边路径绘制
    fn draw_stroke_path(&self, path: &Path, stroke_attr: &StrokeAttr) {
        let transform = self.scale_transform();
        let paint = Self::create_tiny_skia_paint(&stroke_attr.color_style);
        self.pixmap.write().unwrap().stroke_path(
            path,
            &paint,
            &tiny_skia::Stroke {
                width: stroke_attr.line_width as f32,
                ..Default::default()
            },
            transform,
            None,
        );
    }

    fn draw_fill_path(&self, path: &Path, fill_attr: &FillAttr) {
        let transform = self.scale_transform();
        let paint = Self::create_tiny_skia_paint(&fill_attr.color_style);
        self.pixmap.write().unwrap().fill_path(
            path,
            &paint,
            FillRule::default(),
            transform,
            None,
        );
    }

    /// 从颜色样式创建 tiny-skia Paint 对象
    fn create_tiny_skia_paint(color_style: &ColorStyle) -> Paint<'_> {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        match color_style {
            ColorStyle::Gradient(grad) => {
                if let Some(shader) = Self::create_tiny_skia_gradient(grad) {
                    paint.shader = shader;
                }
            }
            ColorStyle::Color(color) => {
                paint.set_color(tiny_skia::Color::from_rgba8(color.red, color.green, color.blue, color.alpha));
            }
            ColorStyle::None => {}
        }
        paint
    }

    /// 创建 tiny-skia 渐变着色器（暂未实现）
    fn create_tiny_skia_gradient(_gradient: &Gradient) -> Option<Shader<'_>> {
        None
    }

    /// 向路径添加圆弧段（使用 kurbo 库进行 SVG 弧线到贝塞尔曲线的转换）
    fn arc_to(
        path: &mut PathBuilder,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        start_angle: f64,
        radius_a: f32,
        radius_b: f32,
        large_arc: bool,
        sweep: bool,
    ) {
        let svg_arc = kurbo::SvgArc {
            from: kurbo::Point::new(f64::from(x1), f64::from(y1)),
            to: kurbo::Point::new(f64::from(x2), f64::from(y2)),
            radii: kurbo::Vec2::new(f64::from(radius_a), f64::from(radius_b)),
            x_rotation: start_angle,
            large_arc,
            sweep,
        };

        match kurbo::Arc::from_svg_arc(&svg_arc) {
            Some(arc) => {
                arc.to_cubic_beziers(0.1, |p1, p2, p| {
                    path.cubic_to(
                        p1.x as f32,
                        p1.y as f32,
                        p2.x as f32,
                        p2.y as f32,
                        p.x as f32,
                        p.y as f32,
                    );
                });
            }
            None => {
                path.line_to(x2, y2);
            }
        }
    }
}

impl Render for TinySkiaRender {
    fn draw_shape(&mut self, mut shape: Shape) {
        // 将当前全局裁剪区域烘焙到该 shape 的 DrawAttr.clip_mask 中
        // 因为渲染是缓冲式的（先收集后批量绘制），运行时 clip 状态在绘制时已失效
        // 注意：clip 栈上所有矩形取**交集**（而非仅栈顶），确保嵌套容器
        // （如 ScrollView 内的 List）的子组件绘制始终受父容器视口约束，
        // 不会因子组件内部 push 自身 clip 而"逃逸"父容器、覆盖视口外内容。
        let clip_rect = self.clip_stack.read().ok().and_then(|s| {
            if s.is_empty() {
                return None;
            }
            let mut acc = s[0];
            for &(cx, cy, cw, ch) in s.iter().skip(1) {
                let x1 = acc.0.max(cx);
                let y1 = acc.1.max(cy);
                let x2 = (acc.0 + acc.2 as i32).min(cx + cw as i32);
                let y2 = (acc.1 + acc.2 as i32).min(cy + ch as i32);
                let w = (x2 - x1).max(0) as u32;
                let h = (y2 - y1).max(0) as u32;
                acc = (x1, y1, w, h);
            }
            Some(acc)
        });
        if let Some((cx, cy, cw, ch)) = clip_rect {
            use huiyu_gui_graphics::rect::Rect;
            let clip = Rect::new(cx as f32, cy as f32, cw as f32, ch as f32);
            shape = shape.with_clip(clip);
        }

        if let Ok(mut layers) = self.layers.write() {
            if !layers.is_empty() {
                layers[0].shapes.push(shape);
            }
        }
    }

    fn draw_image(&mut self, data: &[u8], img_width: u32, img_height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32) {
        // 从 RGBA 数据创建 tiny-skia Pixmap
        // tiny-skia 要求预乘 alpha 格式，需要转换
        let mut premultiplied = Vec::with_capacity(data.len());
        for chunk in data.chunks(4) {
            let r = chunk[0] as u32;
            let g = chunk[1] as u32;
            let b = chunk[2] as u32;
            let a = chunk[3] as u32;
            premultiplied.push(((r * a + 128) / 255) as u8);
            premultiplied.push(((g * a + 128) / 255) as u8);
            premultiplied.push(((b * a + 128) / 255) as u8);
            premultiplied.push(chunk[3]);
        }

        if let Some(src_pixmap) = Pixmap::from_vec(premultiplied, tiny_skia::IntSize::from_wh(img_width, img_height).unwrap()) {
            if let Ok(mut pixmap) = self.pixmap.write() {
                let scale_x = dst_w / img_width as f32;
                let scale_y = dst_h / img_height as f32;
                let transform = Transform::from_translate(dst_x * self.scale_factor, dst_y * self.scale_factor)
                    .post_scale(scale_x * self.scale_factor, scale_y * self.scale_factor);
                let paint = PixmapPaint::default();
                pixmap.draw_pixmap(
                    0, 0,
                    src_pixmap.as_ref(),
                    &paint,
                    transform,
                    None,
                );
            }
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        if let Ok(mut pixmap) = self.pixmap.write() {
            *pixmap = Pixmap::new(width, height).unwrap();
        }
        // 尺寸变化，前台缓冲（上一帧画面）尺寸不再匹配，必须失效，否则滚动复用会取到错误像素
        if let Ok(mut front) = self.front_buffer.write() {
            *front = None;
        }
        // 尺寸变化，丢弃旧尺寸的 mask 缓存
        *self.clip_mask.lock().unwrap() = None;
        // DPI/尺寸变化时文本宽度缓存失效
        self.text_width_cache.lock().unwrap().clear();
    }

    fn set_scale_factor(&mut self, scale_factor: f32) {
        let changed = (self.scale_factor - scale_factor).abs() > 1e-6;
        self.scale_factor = scale_factor;
        if changed {
            // scale_factor 变化时文本缓存失效
            self.text_width_cache.lock().unwrap().clear();
            self.text_bitmap_cache.lock().unwrap().clear();
        }
    }

    fn clear(&mut self) {
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
        if let Ok(mut pixmap) = self.pixmap.write() {
            pixmap.fill(tiny_skia::Color::from_rgba8(30, 30, 35, 255));
        }
    }

    fn clear_rect(&mut self, x: i32, y: i32, width: u32, height: u32) {
        let mut sx = (x as f32 * self.scale_factor) as i32;
        let mut sy = (y as f32 * self.scale_factor) as i32;
        let mut sw = (width as f32 * self.scale_factor) as i32;
        let mut sh = (height as f32 * self.scale_factor) as i32;
        // 将清除范围约束在 clip 栈交集内，避免嵌套容器（如 ScrollView 内再嵌 ScrollView）
        // 在被滚动偏移定位后，clear_rect 越界清除父视口外像素、覆盖不该覆盖的内容。
        if let Ok(stack) = self.clip_stack.read() {
            if !stack.is_empty() {
                let mut acc = stack[0];
                for &(cx, cy, cw, ch) in stack.iter().skip(1) {
                    let x1 = acc.0.max(cx);
                    let y1 = acc.1.max(cy);
                    let x2 = (acc.0 + acc.2 as i32).min(cx + cw as i32);
                    let y2 = (acc.1 + acc.2 as i32).min(cy + ch as i32);
                    let w = (x2 - x1).max(0);
                    let h = (y2 - y1).max(0);
                    acc = (x1, y1, w as u32, h as u32);
                }
                let (cx, cy, cw, ch) = acc;
                let scale = self.scale_factor;
                let csx = (cx as f32 * scale) as i32;
                let csy = (cy as f32 * scale) as i32;
                let csw = (cw as f32 * scale) as i32;
                let csh = (ch as f32 * scale) as i32;
                // 与 clip 交集
                let ix1 = sx.max(csx);
                let iy1 = sy.max(csy);
                let ix2 = (sx + sw).min(csx + csw);
                let iy2 = (sy + sh).min(csy + csh);
                sx = ix1;
                sy = iy1;
                sw = (ix2 - ix1).max(0);
                sh = (iy2 - iy1).max(0);
            }
        }
        let sx = sx as u32;
        let sy = sy as u32;
        let sw = sw as u32;
        let sh = sh as u32;
        if let Ok(mut guard) = self.pixmap.write() {
            let pixmap: &mut Pixmap = &mut guard;
            let pw = pixmap.width();
            let ph = pixmap.height();
            // 背景色 BGRA: (30, 30, 35, 255) → little-endian u32: 0xFF231E1E
            let bg_pixel: u32 = 0xFF231E1E;
            let data = pixmap.data_mut();
            let bpp = 4; // bytes per pixel
            for row in sy..sy.saturating_add(sh).min(ph) {
                let row_start = row as usize * pw as usize * bpp;
                for col in sx..sx.saturating_add(sw).min(pw) {
                    let offset = row_start + col as usize * bpp;
                    let pixel_bytes = bg_pixel.to_le_bytes();
                    data[offset] = pixel_bytes[0];
                    data[offset + 1] = pixel_bytes[1];
                    data[offset + 2] = pixel_bytes[2];
                    data[offset + 3] = pixel_bytes[3];
                }
            }
        }
    }

    /// 双缓冲滚动复用：从前台缓冲（上一帧画面）取区域，按 (dx, dy) 平移写入当前绘制目标。
    /// 参数均为逻辑像素，内部按 scale_factor 转换为物理像素后按行 memcpy。
    fn blit_scroll(&mut self, x: i32, y: i32, w: u32, h: u32, dx: i32, dy: i32, from_front: bool) -> bool {
        let sf = self.scale_factor;
        let px = (x as f32 * sf) as i32;
        let py = (y as f32 * sf) as i32;
        let pw = (w as f32 * sf) as i32;
        let ph = (h as f32 * sf) as i32;
        let pdx = (dx as f32 * sf) as i32;
        let pdy = (dy as f32 * sf) as i32;

        if from_front {
            // 顶层 ScrollView：从整页上一帧（front_buffer）平移复用已光栅化像素
            let front = match self.front_buffer.read() {
                Ok(g) => g,
                Err(_) => return false,
            };
            let src = match &*front {
                Some(p) => p,
                None => return false,
            };
            let mut dst = match self.pixmap.write() {
                Ok(g) => g,
                Err(_) => return false,
            };
            let src_w = src.width() as i32;
            let src_h = src.height() as i32;
            let dst_w = dst.width() as i32;
            let dst_h = dst.height() as i32;
            // 尺寸不一致（如刚 resize）时无法安全复用
            if src_w != dst_w || src_h != dst_h {
                return false;
            }
            let src_data = src.data();
            let dst_data = dst.data_mut();
            let stride = dst_w as usize * 4;
            macro_rules! copy_rows {
                ($rows:expr) => {
                    for row in $rows {
                        let sy = py + row;
                        let dy2 = sy + pdy;
                        if sy < 0 || sy >= src_h || dy2 < 0 || dy2 >= dst_h {
                            continue;
                        }
                        let sxs = px.max(0);
                        let sxe = (px + pw).min(src_w);
                        let dxs = (px + pdx).max(0);
                        let dxe = (px + pdx + pw).min(dst_w);
                        let count = (sxe - sxs).min(dxe - dxs);
                        if count <= 0 {
                            continue;
                        }
                        let s_off = (sy as usize * stride) + (sxs as usize * 4);
                        let d_off = (dy2 as usize * stride) + (dxs as usize * 4);
                        let len = count as usize * 4;
                        // 跨缓冲的行拷贝
                        dst_data[d_off..d_off + len].copy_from_slice(&src_data[s_off..s_off + len]);
                    }
                };
            }
            if pdy > 0 {
                copy_rows!((0..ph).rev());
            } else {
                copy_rows!(0..ph);
            }
            true
        } else {
            // 嵌套 ScrollView：从"当前主缓冲区"自我平移。此时本组件被包含在父 ScrollView
            // 的滚动内容中，父已把包含本组件的像素平移到正确位置，故直接从当前主 pixmap
            // 平移即可，避免从整页上一帧复制而被父滚动的像素覆盖（否则会"钉"在原位、不
            // 随父滚动移动）。源与目标为同一 pixmap，需用 copy_within（memmove 语义）防止重叠覆盖。
            let mut dst = match self.pixmap.write() {
                Ok(g) => g,
                Err(_) => return false,
            };
            let dw = dst.width() as i32;
            let dh = dst.height() as i32;
            let stride = dw as usize * 4;
            macro_rules! copy_rows_self {
                ($rows:expr) => {
                    for row in $rows {
                        let sy = py + row;
                        let dy2 = sy + pdy;
                        if sy < 0 || sy >= dh || dy2 < 0 || dy2 >= dh {
                            continue;
                        }
                        let sxs = px.max(0);
                        let sxe = (px + pw).min(dw);
                        let dxs = (px + pdx).max(0);
                        let dxe = (px + pdx + pw).min(dw);
                        let count = (sxe - sxs).min(dxe - dxs);
                        if count <= 0 {
                            continue;
                        }
                        let s_off = (sy as usize * stride) + (sxs as usize * 4);
                        let d_off = (dy2 as usize * stride) + (dxs as usize * 4);
                        let len = count as usize * 4;
                        dst.data_mut()[d_off..d_off + len].copy_within(s_off..s_off + len, d_off);
                    }
                };
            }
            if pdy > 0 {
                copy_rows_self!((0..ph).rev());
            } else {
                copy_rows_self!(0..ph);
            }
            true
        }
    }

    fn flush_shapes(&mut self) {
        // 将缓冲的图层形状渲染到 pixmap，然后清除图层
        if let Ok(layers) = self.layers.read() {
            for layer in layers.iter() {
                for shape in layer.shapes.iter() {
                    match shape {
                        Shape::Rectangle(rectangle) => self.draw_rectangle(&(rectangle.0), &rectangle.1),
                        Shape::Polygon(polygon) => self.draw_polygon(&(polygon.0), &polygon.1),
                        Shape::Triangle(triangle) => self.draw_triangle(&(triangle.0), &triangle.1),
                        Shape::Circle(circle) => self.draw_circle(&(circle.0), &circle.1),
                        Shape::Line(line) => self.draw_line(&(line.0), &line.1),
                        Shape::Arc(arc) => self.draw_arc(&(arc.0), &arc.1),
                        Shape::Ellipse(ellipse) => self.draw_ellipse(&(ellipse.0), &ellipse.1),
                        Shape::EllipseA(ellipse_a) => self.draw_ellipse_a(&(ellipse_a.0), &ellipse_a.1),
                        Shape::Sector(sector) => self.draw_sector(&(sector.0), &sector.1),
                        Shape::Text(text) => self.draw_text_shape(&(text.0), &text.1),
                        Shape::Image(img_data) => self.draw_image_shape(img_data),
                    }
                }
            }
        }
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
    }

    /// 计算文本宽度（返回逻辑像素值）
    /// 使用缓存避免每次都做完整的 cosmic-text shaping（HarfBuzz 复杂文字布局，极昂贵）
    fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
        // 缓存命中检查
        let cache_key = (text.to_string(), font_size.to_bits());
        if let Some(&w) = self.text_width_cache.lock().unwrap().get(&cache_key) {
            return w;
        }

        // font_size是逻辑像素，需要转为物理像素给cosmic-text
        let physical_font_size = font_size * self.scale_factor;
        let line_height = physical_font_size * 1.2;
        let metrics = Metrics::new(physical_font_size, line_height);

        let mut font_system = self.font_system.lock().unwrap();
        let mut buffer = Buffer::new(&mut font_system, metrics);
        let mut buffer = buffer.borrow_with(&mut font_system);
        buffer.set_size(None, None);

        let attrs = Attrs::new();
        buffer.set_text(text, &attrs, Shaping::Advanced);
        buffer.shape_until_scroll(true);

        let mut max_width = 0.0f32;
        for run in buffer.layout_runs() {
            let run_width = run.line_w;
            if run_width > max_width {
                max_width = run_width;
            }
        }
        // 返回逻辑像素宽度
        let logical_width = if max_width > 0.0 { max_width } else { (text.len() as f32) * physical_font_size * 0.6 };
        let result = logical_width / self.scale_factor;
        // 写入缓存
        self.text_width_cache.lock().unwrap().insert(cache_key, result);
        result
    }

    fn render_to_buffer(&mut self, buffer: &mut [u32]) {
        {
            if let Ok(layers) = self.layers.read() {
                for layer in layers.iter() {
                    for shape in layer.shapes.iter() {
                        match shape {
                            Shape::Rectangle(rectangle) => self.draw_rectangle(&(rectangle.0), &rectangle.1),
                            Shape::Polygon(polygon) => self.draw_polygon(&(polygon.0), &polygon.1),
                            Shape::Triangle(triangle) => self.draw_triangle(&(triangle.0), &triangle.1),
                            Shape::Circle(circle) => self.draw_circle(&(circle.0), &circle.1),
                            Shape::Line(line) => self.draw_line(&(line.0), &line.1),
                            Shape::Arc(arc) => self.draw_arc(&(arc.0), &arc.1),
                            Shape::Ellipse(ellipse) => self.draw_ellipse(&(ellipse.0), &ellipse.1),
                            Shape::EllipseA(ellipse_a) => self.draw_ellipse_a(&(ellipse_a.0), &ellipse_a.1),
                            Shape::Sector(sector) => self.draw_sector(&(sector.0), &sector.1),
                            Shape::Text(text) => self.draw_text_shape(&(text.0), &text.1),
                            Shape::Image(img_data) => self.draw_image_shape(img_data),
                        }
                    }
                }
            }
        }
        
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }

        if let Ok(pix) = self.pixmap.read() {
            let pixmap_data = pix.data();
            let len = buffer.len().min(pixmap_data.len() / 4);
            let src = &pixmap_data[..len * 4];
            let dst = &mut buffer[..len];
            // 批量处理：用 chunks_exact(4) 让编译器自动向量化，
            // 远快于逐指针循环；颜色重排 RGBA8 → 0RGB（softbuffer 要求）。
            for (i, rgba) in src.chunks_exact(4).enumerate() {
                dst[i] = (rgba[2] as u32)          // R
                    | ((rgba[1] as u32) << 8)      // G
                    | ((rgba[0] as u32) << 16);    // B
            }
        } else {
            tracing::error!("Failed to read pixmap");
        }

        // 双缓冲交换：present 后把"当前帧画面"与"上一帧画面"两块缓冲区互换。
        // 仅交换内部缓冲区（O(1) 指针交换，零拷贝），因此维护上一帧画面不带来每帧开销，
        // 下一帧的 clear() 只需覆盖即将重绘的那块缓冲即可。
        {
            let pix_guard = match self.pixmap.write() {
                Ok(g) => g,
                Err(_) => return,
            };
            let mut front_guard = match self.front_buffer.write() {
                Ok(g) => g,
                Err(_) => return,
            };
            let mut pix_guard = pix_guard;
            match &mut *front_guard {
                Some(front)
                    if front.width() == pix_guard.width()
                        && front.height() == pix_guard.height() =>
                {
                    std::mem::swap(&mut *pix_guard, front);
                }
                _ => {
                    // 首帧或尺寸刚变化：尚未建立前台缓冲，无法交换。
                    // 分配同尺寸缓冲并拷贝一次（仅此一次，非常驻开销）。
                    match Pixmap::new(pix_guard.width(), pix_guard.height()) {
                        Some(mut new_front) => {
                            new_front.data_mut().copy_from_slice(pix_guard.data());
                            *front_guard = Some(new_front);
                        }
                        None => {
                            *front_guard = None;
                        }
                    }
                }
            }
        }
    }

    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32) {
        if let Ok(mut stack) = self.clip_stack.write() {
            stack.push((x, y, width, height));
        }
    }

    fn pop_clip(&mut self) {
        if let Ok(mut stack) = self.clip_stack.write() {
            stack.pop();
        }
    }

    /// 返回 Any trait 引用（用于向下转型）
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    /// 返回可变 Any trait 引用（用于向下转型）
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn save_background(&mut self) {
        if let Ok(pixmap) = self.pixmap.read() {
            let clone = pixmap.clone();
            if let Ok(mut saved) = self.saved_background.write() {
                *saved = Some(clone);
            }
        }
    }

    fn restore_background(&mut self) {
        if let Ok(saved) = self.saved_background.read() {
            if let Some(bg) = saved.as_ref() {
                if let Ok(mut pixmap) = self.pixmap.write() {
                    pixmap.data_mut().copy_from_slice(bg.data());
                }
            }
        }
    }

    fn has_saved_background(&self) -> bool {
        if let Ok(saved) = self.saved_background.read() {
            saved.is_some()
        } else {
            false
        }
    }

    fn clear_saved_background(&mut self) {
        if let Ok(mut saved) = self.saved_background.write() {
            *saved = None;
        }
    }

    fn get_logical_size(&self) -> (f32, f32) {
        let logical_w = self.width as f32 / self.scale_factor;
        let logical_h = self.height as f32 / self.scale_factor;
        (logical_w, logical_h)
    }
}
