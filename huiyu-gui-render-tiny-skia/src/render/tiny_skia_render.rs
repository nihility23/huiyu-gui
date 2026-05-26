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
use std::sync::{Arc, RwLock};
use ab_glyph::{FontRef, Font, Glyph, ScaleFont};
use huiyu_gui_common::util::font_util::load_msyh_font;

pub struct TinySkiaRender {
    width: u32,
    height: u32,
    pixmap: RwLock<Pixmap>,
    font: RwLock<Option<Arc<FontRef<'static>>>>,
    layers: RwLock<Vec<Layer>>,
    saved_pixmap: RwLock<Option<Pixmap>>,
}

impl TinySkiaRender {
    pub fn new(width: u32, height: u32) -> Self {
        let font = match load_msyh_font() {
            Ok(font_data) => {
                let font_data: &'static [u8] = Box::leak(font_data.into_boxed_slice());
                match FontRef::try_from_slice(font_data) {
                    Ok(f) => {
                        tracing::info!("Font loaded successfully with ab_glyph");
                        Some(Arc::new(f))
                    }
                    Err(e) => {
                        tracing::error!("Failed to parse font with ab_glyph: {:?}", e);
                        None
                    }
                }
            }
            Err(e) => {
                tracing::error!("Failed to load font: {}", e);
                None
            }
        };

        Self {
            width,
            height,
            pixmap: RwLock::new(Pixmap::new(width, height).unwrap()),
            font: RwLock::new(font),
            layers: RwLock::new(vec![Layer::new(width, height, vec![])]),
            saved_pixmap: RwLock::new(None),
        }
    }

    pub fn save_pixmap(&self) {
        if let Ok(mut saved) = self.saved_pixmap.write() {
            if let Ok(pixmap) = self.pixmap.read() {
                *saved = Some(pixmap.clone());
            }
        }
    }

    pub fn restore_pixmap(&self) {
        if let Ok(mut pixmap) = self.pixmap.write() {
            if let Ok(saved) = self.saved_pixmap.read() {
                if let Some(ref saved_pixmap) = *saved {
                    *pixmap = saved_pixmap.clone();
                }
            }
        }
    }

    pub fn clear_layers_only(&self) {
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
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
        let path = PathBuilder::from_circle(circle.center.x as f32, circle.center.y as f32, circle.radius as f32).unwrap();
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
        tracing::debug!("draw_text_shape called: content='{}', x={}, y={}, font_size={}", 
                       text.content, text.x, text.y, text.font.size);
        
        let font = self.font.read().unwrap();
        let Some(font) = font.as_ref() else {
            tracing::error!("Font not loaded, cannot draw text");
            return;
        };

        let color = match &draw_attr.fill_attr {
            Some(fill_attr) => match &fill_attr.color_style {
                ColorStyle::Color(c) => c,
                _ => &Color::rgb(0, 0, 0),
            },
            None => &Color::rgb(0, 0, 0),
        };

        let clip_rect = draw_attr.clip_mask.as_ref().map(|rect| {
            (rect.get_x() as i32, rect.get_y() as i32, 
             (rect.get_x() + rect.get_width()) as i32, 
             (rect.get_y() + rect.get_height()) as i32)
        });

        let mut pixmap = self.pixmap.write().unwrap();
        let pixmap_width = pixmap.width();
        let pixmap_height = pixmap.height();
        let pixmap_data = pixmap.data_mut();

        let font_size = text.font.size as f32;
        let scaled_font = font.as_scaled(font_size);

        let mut x = text.x as f32;
        let y = text.y as f32;

        for c in text.content.chars() {
            let glyph_id = scaled_font.glyph_id(c);
            let glyph = Glyph {
                id: glyph_id,
                scale: ab_glyph::PxScale::from(font_size),
                position: ab_glyph::Point { x, y },
            };
            
            if let Some(outlined) = scaled_font.outline_glyph(glyph) {
                let bounds = outlined.px_bounds();
                
                outlined.draw(|off_x, off_y, alpha| {
                    let px = bounds.min.x as i32 + off_x as i32;
                    let py = bounds.min.y as i32 + off_y as i32;

                    if px >= 0 && (px as u32) < pixmap_width && py >= 0 && (py as u32) < pixmap_height {
                        if let Some((clip_x1, clip_y1, clip_x2, clip_y2)) = clip_rect {
                            if px < clip_x1 || px >= clip_x2 || py < clip_y1 || py >= clip_y2 {
                                return;
                            }
                        }
                        
                        if alpha > 0.0 {
                            let dst_idx = (py as usize) * (pixmap_width as usize) + (px as usize);
                            let dst_idx_bytes = dst_idx * 4;

                            let blend_alpha = alpha;

                            pixmap_data[dst_idx_bytes] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes] as f32 + blend_alpha * color.red as f32) as u8;
                            pixmap_data[dst_idx_bytes + 1] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes + 1] as f32 + blend_alpha * color.green as f32) as u8;
                            pixmap_data[dst_idx_bytes + 2] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes + 2] as f32 + blend_alpha * color.blue as f32) as u8;
                            pixmap_data[dst_idx_bytes + 3] = ((1.0 - blend_alpha) * pixmap_data[dst_idx_bytes + 3] as f32 + blend_alpha * color.alpha as f32) as u8;
                        }
                    }
                });
            }

            x += scaled_font.h_advance(glyph_id);
        }
    }

    fn draw_path(&self, path: &Path, draw_attr: &DrawAttr) {
        let clip = if let Some(rect) = &draw_attr.clip_mask {
            let mut mask = tiny_skia::Mask::new(self.width, self.height).unwrap();
            let clip_path = PathBuilder::from_rect(
                tiny_skia::Rect::from_xywh(
                    rect.get_x(),
                    rect.get_y(),
                    rect.get_width(),
                    rect.get_height()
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
            self.draw_fill_path_with_clip(path, fill_attr, clip.as_ref());
        }
        if let Some(stroke_path) = &draw_attr.stroke_attr {
            self.draw_stroke_path_with_clip(path, stroke_path, clip.as_ref());
        }
    }

    fn draw_stroke_path_with_clip(&self, path: &Path, stroke_attr: &StrokeAttr, clip: Option<&tiny_skia::Mask>) {
        let paint = Self::create_tiny_skia_paint(&stroke_attr.color_style);
        self.pixmap.write().unwrap().stroke_path(
            path,
            &paint,
            &tiny_skia::Stroke {
                width: stroke_attr.line_width as f32,
                ..Default::default()
            },
            Transform::identity(),
            clip,
        );
    }

    fn draw_fill_path_with_clip(&self, path: &Path, fill_attr: &FillAttr, clip: Option<&tiny_skia::Mask>) {
        let paint = Self::create_tiny_skia_paint(&fill_attr.color_style);
        let bounds = path.bounds();
        tracing::debug!("draw_fill_path called: path bounds=({}, {}, {}, {}), color_style={:?}", 
                       bounds.left(), bounds.top(), bounds.right(), bounds.bottom(), 
                       fill_attr.color_style);
        self.pixmap.write().unwrap().fill_path(
            path,
            &paint,
            FillRule::default(),
            Transform::identity(),
            clip,
        );
    }

    fn draw_stroke_path(&self, path: &Path, stroke_attr: &StrokeAttr) {
        let paint = Self::create_tiny_skia_paint(&stroke_attr.color_style);
        self.pixmap.write().unwrap().stroke_path(
            path,
            &paint,
            &tiny_skia::Stroke {
                width: stroke_attr.line_width as f32,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
    }

    fn draw_fill_path(&self, path: &Path, fill_attr: &FillAttr) {
        let paint = Self::create_tiny_skia_paint(&fill_attr.color_style);
        let bounds = path.bounds();
        tracing::debug!("draw_fill_path called: path bounds=({}, {}, {}, {}), color_style={:?}", 
                       bounds.left(), bounds.top(), bounds.right(), bounds.bottom(), 
                       fill_attr.color_style);
        self.pixmap.write().unwrap().fill_path(
            path,
            &paint,
            FillRule::default(),
            Transform::identity(),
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
    fn draw_shape(&mut self, shape: Shape) {
        tracing::debug!("TinySkiaRender::draw_shape called");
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
        if let Ok(mut saved) = self.saved_pixmap.write() {
            *saved = None;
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

    fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
        let font = self.font.read().unwrap();
        if let Some(f) = font.as_ref() {
            let scaled_font = f.as_scaled(font_size);
            let mut width = 0.0;
            for c in text.chars() {
                let glyph_id = scaled_font.glyph_id(c);
                width += scaled_font.h_advance(glyph_id);
            }
            return width;
        }
        (text.len() as f32) * font_size * 0.6
    }

    fn render_to_buffer(&mut self, buffer: &mut [u32]) {
        tracing::debug!("TinySkiaRender::render_to_buffer called");
        
        self.restore_pixmap();
        
        let text_indices: Vec<usize>;
        {
            if let Ok(layers) = self.layers.read() {
                tracing::debug!("Layers count: {}, shapes in layer 0: {}", layers.len(), layers.get(0).map(|l| l.shapes.len()).unwrap_or(0));
                
                text_indices = layers.get(0)
                    .map(|l| l.shapes.iter().enumerate()
                        .filter(|(_, s)| matches!(s, Shape::Text(_)))
                        .map(|(i, _)| i)
                        .collect())
                    .unwrap_or_default();
                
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
                            Shape::Text(_) => {}
                        }
                    }
                }
                
                if let Some(layer) = layers.get(0) {
                    for idx in text_indices.iter() {
                        if let Some(Shape::Text(text)) = layer.shapes.get(*idx) {
                            self.draw_text_shape(&(text.0), &text.1);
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

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
