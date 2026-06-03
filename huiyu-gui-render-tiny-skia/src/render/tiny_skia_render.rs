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
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Rect, Shader, Transform};
use std::sync::{Arc, RwLock, Mutex};
use cosmic_text::{FontSystem, SwashCache, Buffer, Metrics, Attrs, Shaping, Color as CosmicColor, Family};
use huiyu_gui_common::util::font_util::load_msyh_font;

pub struct TinySkiaRender {
    width: u32,
    height: u32,
    scale_factor: f32,
    pixmap: RwLock<Pixmap>,
    font_system: Mutex<FontSystem>,
    swash_cache: Mutex<SwashCache>,
    layers: RwLock<Vec<Layer>>,
    /// 裁剪区域栈，存储逻辑像素坐标的 (x, y, width, height)
    clip_stack: RwLock<Vec<(i32, i32, u32, u32)>>,
}

impl TinySkiaRender {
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
        if rectangle.radius.is_none() || rectangle.radius.unwrap().is_zero() {
            path = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(rectangle.x as f32, rectangle.y as f32, rectangle.width as f32, rectangle.height as f32).unwrap());
        } else {
            path = self.round_rectangle_path(rectangle);
        }
        self.draw_path(&path, draw_attr);
    }

    fn round_rectangle_path(&self, rectangle: &Rectangle) -> Path {
        let radius = rectangle.radius.unwrap();
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(rectangle.x as f32, rectangle.y as f32 + radius.top_left.to_f32());
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32,
            rectangle.y as f32 + radius.top_left.to_f32(),
            rectangle.x as f32 + radius.top_left.to_f32(),
            rectangle.y as f32,
            -180.0,
            radius.top_left.to_f32(),
            radius.top_left.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32 + rectangle.width as f32 - radius.top_left.to_f32(), rectangle.y as f32);
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32 + rectangle.width as f32 - radius.top_left.to_f32(),
            rectangle.y as f32,
            rectangle.x as f32 + rectangle.width as f32,
            rectangle.y as f32 + radius.top_left.to_f32(),
            -90.0,
            radius.top_left.to_f32(),
            radius.top_left.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32 + rectangle.width as f32, rectangle.y as f32 + rectangle.height as f32 - radius.bottom_right.to_f32());
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32 + rectangle.width as f32,
            rectangle.y as f32 + rectangle.height as f32 - radius.bottom_right.to_f32(),
            rectangle.x as f32 + rectangle.width as f32 - radius.bottom_right.to_f32(),
            rectangle.y as f32 + rectangle.height as f32,
            0.0,
            radius.bottom_right.to_f32(),
            radius.bottom_right.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32 + radius.bottom_left.to_f32(), rectangle.y as f32 + rectangle.height as f32);
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32 + radius.bottom_left.to_f32(),
            rectangle.y as f32 + rectangle.height as f32,
            rectangle.x as f32,
            rectangle.y as f32 + rectangle.height as f32 - radius.bottom_left.to_f32(),
            -180.0,
            radius.bottom_left.to_f32(),
            radius.bottom_left.to_f32(),
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32, rectangle.y as f32 + radius.bottom_left.to_f32());
        path_builder.close();
        path_builder.finish().unwrap()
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

    fn draw_sector(&self, sector: &Sector, draw_attr: &DrawAttr) {
        let radius_f = sector.radius as f32;
        let center_x_f = sector.center.x as f32;
        let center_y_f = sector.center.y as f32;
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(center_x_f, center_y_f);
        let x_start = center_x_f + radius_f * (sector.start_angle.to_radians().cos());
        let y_start = center_y_f - radius_f * (sector.start_angle.to_radians().sin());
        let x_end = center_x_f + radius_f * (sector.end_angle.to_radians().cos());
        let y_end = center_y_f - radius_f * (sector.end_angle.to_radians().sin());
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
        self.draw_stroke_path(&path, draw_attr.stroke_attr.as_ref().unwrap());
    }

    fn draw_arc(&self, arc: &GraphicsArc, draw_attr: &DrawAttr) {
        let radius_f = arc.radius as f32;
        let center_x_f = arc.center.x as f32;
        let center_y_f = arc.center.y as f32;
        let mut path_builder = PathBuilder::new();
        let x_start = center_x_f + radius_f * (arc.start_angle.to_radians().cos());
        let y_start = center_y_f - radius_f * (arc.start_angle.to_radians().sin());
        let x_end = center_x_f + radius_f * (arc.end_angle.to_radians().cos());
        let y_end = center_y_f - radius_f * (arc.end_angle.to_radians().sin());
        path_builder.move_to(x_start, y_start);
        Self::arc_to(
            &mut path_builder,
            x_start,
            y_start,
            x_end,
            y_end,
            arc.start_angle as f64,
            radius_f,
            radius_f,
            false,
            false,
        );
        let path = path_builder.finish().unwrap();
        self.draw_stroke_path(&path, draw_attr.stroke_attr.as_ref().unwrap());
    }

    fn draw_text_shape(&self, text: &Text, draw_attr: &DrawAttr) {
        tracing::debug!("draw_text_shape called: content='{}', x={}, y={}, font_size={}, scale_factor={}", 
                       text.content, text.x, text.y, text.font.size, self.scale_factor);

        let color = match &draw_attr.fill_attr {
            Some(fill_attr) => match &fill_attr.color_style {
                ColorStyle::Color(c) => CosmicColor::rgba(c.red, c.green, c.blue, c.alpha),
                _ => CosmicColor::rgb(0, 0, 0),
            },
            None => CosmicColor::rgb(0, 0, 0),
        };

        // 将逻辑像素的clip_rect转为物理像素
        let clip_rect = draw_attr.clip_mask.as_ref().map(|rect| {
            let sf = self.scale_factor;
            ((rect.get_x() * sf) as i32, (rect.get_y() * sf) as i32,
             ((rect.get_x() + rect.get_width()) * sf) as i32,
             ((rect.get_y() + rect.get_height()) * sf) as i32)
        });

        // 字体大小乘以scale_factor转为物理像素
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

        // 文本位置转为物理像素
        let physical_x = (text.x as f32 * self.scale_factor) as i32;
        let physical_y = (text.y as f32 * self.scale_factor) as i32;

        let mut pixmap = self.pixmap.write().unwrap();
        let pixmap_width = pixmap.width();
        let pixmap_height = pixmap.height();
        let pixmap_data = pixmap.data_mut();

        let mut swash_cache = self.swash_cache.lock().unwrap();

        // 使用 buffer.draw() 方法进行渲染
        // 回调签名: FnMut(x: i32, y: i32, w: u32, h: u32, color: cosmic_text::Color)
        buffer.draw(&mut swash_cache, color, |x, y, w, h, color| {
            let base_x = physical_x + x;
            let base_y = physical_y + y;
            let (cr, cg, cb, ca) = color.as_rgba_tuple();

            for row in 0..h as i32 {
                let draw_y = base_y + row;
                if draw_y < 0 || (draw_y as u32) >= pixmap_height {
                    continue;
                }
                if let Some((_, clip_y1, _, clip_y2)) = clip_rect {
                    if draw_y < clip_y1 || draw_y >= clip_y2 {
                        continue;
                    }
                }
                for col in 0..w as i32 {
                    let draw_x = base_x + col;
                    if draw_x < 0 || (draw_x as u32) >= pixmap_width {
                        continue;
                    }
                    if let Some((clip_x1, _, clip_x2, _)) = clip_rect {
                        if draw_x < clip_x1 || draw_x >= clip_x2 {
                            continue;
                        }
                    }

                    if ca == 0 {
                        continue;
                    }

                    let dst_idx = (draw_y as usize) * (pixmap_width as usize) + (draw_x as usize);
                    let dst_idx_bytes = dst_idx * 4;

                    let blend_alpha = ca as f32 / 255.0;
                    pixmap_data[dst_idx_bytes] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes] as f32 + blend_alpha * cr as f32) as u8;
                    pixmap_data[dst_idx_bytes + 1] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes + 1] as f32 + blend_alpha * cg as f32) as u8;
                    pixmap_data[dst_idx_bytes + 2] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes + 2] as f32 + blend_alpha * cb as f32) as u8;
                    pixmap_data[dst_idx_bytes + 3] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes + 3] as f32 + blend_alpha * ca as f32) as u8;
                }
            }
        });
    }

    fn draw_path(&self, path: &Path, draw_attr: &DrawAttr) {
        let transform = self.scale_transform();
        let clip = if let Some(rect) = &draw_attr.clip_mask {
            let mut mask = tiny_skia::Mask::new(self.width, self.height).unwrap();
            let sf = self.scale_factor;
            let clip_path = PathBuilder::from_rect(
                tiny_skia::Rect::from_xywh(
                    rect.get_x() * sf,
                    rect.get_y() * sf,
                    rect.get_width() * sf,
                    rect.get_height() * sf
                ).unwrap()
            );
            mask.fill_path(
                &clip_path,
                tiny_skia::FillRule::Winding,
                true,
                Transform::identity()
            );
            Some(mask)
        } else {
            None
        };
        
        if let Some(fill_attr) = &draw_attr.fill_attr {
            self.draw_fill_path_with_clip(path, fill_attr, clip.as_ref(), transform);
        }
        if let Some(stroke_path) = &draw_attr.stroke_attr {
            self.draw_stroke_path_with_clip(path, stroke_path, clip.as_ref(), transform);
        }
    }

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

    fn draw_fill_path_with_clip(&self, path: &Path, fill_attr: &FillAttr, clip: Option<&tiny_skia::Mask>, transform: Transform) {
        let paint = Self::create_tiny_skia_paint(&fill_attr.color_style);
        let bounds = path.bounds();
        tracing::debug!("draw_fill_path called: path bounds=({}, {}, {}, {}), color_style={:?}", 
                       bounds.left(), bounds.top(), bounds.right(), bounds.bottom(), 
                       fill_attr.color_style);
        self.pixmap.write().unwrap().fill_path(
            path,
            &paint,
            FillRule::default(),
            transform,
            clip,
        );
    }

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
        let bounds = path.bounds();
        tracing::debug!("draw_fill_path called: path bounds=({}, {}, {}, {}), color_style={:?}", 
                       bounds.left(), bounds.top(), bounds.right(), bounds.bottom(), 
                       fill_attr.color_style);
        self.pixmap.write().unwrap().fill_path(
            path,
            &paint,
            FillRule::default(),
            transform,
            None,
        );
    }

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

    fn create_tiny_skia_gradient(_gradient: &Gradient) -> Option<Shader<'_>> {
        None
    }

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
        tracing::debug!("TinySkiaRender::draw_shape called");

        // 将当前全局裁剪区域烘焙到该 shape 的 DrawAttr.clip_mask 中
        // 因为渲染是缓冲式的（先收集后批量绘制），运行时 clip 状态在绘制时已失效
        let clip_rect = self.clip_stack.read().ok().and_then(|s| {
            s.last().map(|&(cx, cy, cw, ch)| (cx, cy, cw, ch))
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

    fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        if let Ok(mut pixmap) = self.pixmap.write() {
            *pixmap = Pixmap::new(width, height).unwrap();
        }
    }

    fn set_scale_factor(&mut self, scale_factor: f32) {
        self.scale_factor = scale_factor;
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

    fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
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
        logical_width / self.scale_factor
    }

    fn render_to_buffer(&mut self, buffer: &mut [u32]) {
        tracing::debug!("TinySkiaRender::render_to_buffer called");
        
        {
            if let Ok(layers) = self.layers.read() {
                tracing::debug!("Layers count: {}, shapes in layer 0: {}", layers.len(), layers.get(0).map(|l| l.shapes.len()).unwrap_or(0));
                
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
            for (i, pixel) in buffer.iter_mut().enumerate() {
                let offset = i * 4;
                if offset + 3 < pixmap_data.len() {
                    let r = pixmap_data[offset];
                    let g = pixmap_data[offset + 1];
                    let b = pixmap_data[offset + 2];
                    let _a = pixmap_data[offset + 3];
                    *pixel = (b as u32) | ((g as u32) << 8) | ((r as u32) << 16);
                }
            }
        } else {
            tracing::error!("Failed to read pixmap");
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

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
