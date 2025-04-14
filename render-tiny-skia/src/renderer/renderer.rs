use std::rc::Rc;
use graphics::basic_shape::arc::Arc;
use graphics::basic_shape::circle::Circle;
use graphics::basic_shape::line::Line;
use graphics::basic_shape::point::Point;
use graphics::basic_shape::polygon::Polygon;
use graphics::basic_shape::rectangle::Rectangle;
use graphics::basic_shape::sector::Sector;
use graphics::basic_shape::triangle::Triangle;
use graphics::image::Image;
use graphics::style::border::LineStyle;
use graphics::style::color_style::ColorStyle;
use graphics::style::gradient::Gradient;
use graphics::style::radius::Radius;
use render::render::renderer::Renderer;
use softbuffer::Buffer;
use tiny_skia::{FillRule, LinearGradient, Paint, Path, PathBuilder, PixmapMut, Shader, StrokeDash, Transform};
use winit::window::Window;

pub struct TinySkiaRenderer<'a>{
    buffer: Option<Buffer<'a,Rc<Window>,Rc<Window>>>,
    pixmap_mut: Option<PixmapMut<'a>>,
    width: u32,
    height: u32,
}

impl Renderer for TinySkiaRenderer<'_>{
    fn begin<'a>(&mut self, buffer: &'a mut Buffer<Rc<Window>,Rc<Window>>) {
        let mut pixmap_mut= PixmapMut::from_bytes(
            bytemuck::cast_slice_mut(buffer),
            self.width,
            self.height,
        );
        let pm = pixmap_mut.unwrap();
        // self.pixmap_mut = Some(pm);
    }

    fn render(&mut self) {
        todo!()
    }

    fn draw_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        let path = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(rectangle.x as f32,rectangle.y as f32,rectangle.width as f32,rectangle.height as f32).unwrap());
        let mut paint = Self::create_tiny_skia_paint(&color_style);
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_stroke_path(pm,&color_style,&path,line_style,line_width);
    }

    fn draw_round_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, line_style: &LineStyle, line_width: u32, radius: &Radius) {
        // 矩形
        if radius.is_zero() {
            self.draw_rectangle(rectangle, color_style, line_style, line_width);
            return;
        }
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(rectangle.x as f32, rectangle.y  as f32 + radius.top_left as f32);
        // 左上角
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32,
            rectangle.y as f32 + radius.top_left as f32,
            rectangle.x as f32+ radius.top_left as f32,
            rectangle.y as f32,
            -180.0,
            radius.top_left as f32,
            false,
            true,
        );
        path_builder.line_to(rectangle.x  as f32+ rectangle.width  as f32- radius.top_right as f32, rectangle.y as f32);
        // 右上角
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32 + rectangle.width as f32 - radius.top_right as f32,
            rectangle.y as f32,
            rectangle.x as f32 + rectangle.width as f32,
            rectangle.y as f32 + radius.top_right as f32,
            -90.0,
            radius.top_right as f32,
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32 + rectangle.width as f32, rectangle.y as f32 + rectangle.height as f32 - radius.bottom_right as f32);
        // 右下角
        Self::arc_to(
            &mut path_builder,
            rectangle.x as f32 + rectangle.width as f32,
            rectangle.y as f32 + rectangle.height as f32 - radius.bottom_right as f32,
            rectangle.x as f32 + rectangle.width as f32 - radius.bottom_right as f32,
            rectangle.y as f32 + rectangle.height as f32,
            0.0,
            radius.bottom_right as f32,
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32 + radius.bottom_left as f32, rectangle.y as f32+ rectangle.height as f32);
        // 左下角
        Self::arc_to(
            &mut path_builder,
            rectangle.x  as f32+ radius.bottom_left as f32,
            rectangle.y  as f32+ rectangle.height as f32,
            rectangle.x as f32,
            rectangle.y  as f32+ rectangle.height as f32 - radius.bottom_left as f32,
            -180.0,
            radius.bottom_left as f32,
            false,
            true,
        );
        path_builder.line_to(rectangle.x as f32, rectangle.y as f32+ radius.bottom_left as f32);
        Self::draw_stroke_path(self.pixmap_mut.as_mut().unwrap(), &color_style, &path_builder.finish().unwrap(),line_style, line_width);
    }

    fn draw_fill_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle) {
        let rect = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(rectangle.x as f32, rectangle.y as f32,rectangle.width as f32, rectangle.height as f32).unwrap());

        let paint=  Self::create_tiny_skia_paint(&color_style);

        self.pixmap_mut.as_mut().unwrap().fill_path(
            &rect,
            &paint,
            FillRule::default(),
            Transform::identity(), 
            None,
        );
    }

    fn draw_fill_round_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, radius: &Radius) {
        todo!()
    }

    fn draw_fill_border_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        todo!()
    }

    fn draw_fill_border_round_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, border_color_style: ColorStyle, line_style: &LineStyle, line_width: u32, radius: &Radius) {
        todo!()
    }

    fn draw_circle(&mut self, circle: &Circle, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        // 圆形
        let path = PathBuilder::from_circle(circle.center.x as f32, circle.center.y as f32, circle.radius as f32).unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap(); 
        Self::draw_stroke_path(pm, &color_style, &path, line_style,line_width);
    }

    fn draw_fill_circle(&mut self, circle: &Circle, color_style: ColorStyle) {
        let circle_path = PathBuilder::from_circle(circle.center.x as f32, circle.center.y as f32, circle.radius as f32).unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_fill_path(pm, &color_style, &circle_path);
    }

    fn draw_fill_border_circle(&mut self, circle: &Circle, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        todo!()
    }

    fn draw_triangle(&mut self, triangle: &Triangle, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(triangle.p1.x as f32, triangle.p1.y as f32);
        path_builder.line_to(triangle.p2.x as f32, triangle.p2.y as f32);
        path_builder.line_to(triangle.p3.x as f32, triangle.p3.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap(); 
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_stroke_path(pm, &color_style, &path,line_style, line_width);
    }

    fn draw_fill_triangle(&mut self, triangle: &Triangle, color_style: ColorStyle) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(triangle.p1.x as f32, triangle.p1.y as f32);
        path_builder.line_to(triangle.p2.x as f32, triangle.p2.y as f32);
        path_builder.line_to(triangle.p3.x as f32, triangle.p3.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_fill_path(pm, &color_style, &path);
    }

    fn draw_fill_border_triangle(&mut self, triangle: &Triangle, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        todo!()
    }

    fn draw_polygon(&mut self, polygon: &Polygon, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        let mut path_builder = PathBuilder::new();
        let p = polygon.points.iter().next().unwrap();
        path_builder.move_to(p.x as f32 , p.y as f32);
        for p in polygon.points.iter() {
            path_builder.line_to(p.x as f32 , p.y as f32);
        }
        path_builder.close();
        let path = path_builder.finish().unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_stroke_path(pm, &color_style, &path, line_style, line_width);
    }

    fn draw_fill_polygon(&mut self, polygon: &Polygon, color_style: ColorStyle) {
        let mut path_builder = PathBuilder::new();
        let p = polygon.points.iter().next().unwrap();
        path_builder.move_to(p.x as f32 , p.y as f32);
        for p in polygon.points.iter() {
            path_builder.line_to(p.x as f32 , p.y as f32);
        }
        path_builder.close();
        let path = path_builder.finish().unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_fill_path(pm, &color_style, &path);
    }

    fn draw_fill_border_polygon(&mut self, polygon: &Polygon, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        todo!()
    }

    fn draw_sector(&mut self, sector: &Sector, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        let radius_f = sector.radius as f32;
        let center_x_f = sector.center.x as f32;
        let center_y_f = sector.center.y as f32;
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(center_x_f,center_y_f);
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
            false,
            false,
        );
        path_builder.line_to(center_x_f,center_y_f);
        let path = path_builder.finish().unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_stroke_path(pm, &color_style, &path,line_style, line_width);
    }

    fn draw_fill_sector(&mut self, sector: &Sector, color_style: ColorStyle) {
        let radius_f = sector.radius as f32;
        let center_x_f = sector.center.x as f32;
        let center_y_f = sector.center.y as f32;
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(center_x_f,center_y_f);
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
            false,
            false,
        );
        path_builder.line_to(center_x_f,center_y_f);
        let path = path_builder.finish().unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_fill_path(pm, &color_style, &path);
    }

    fn draw_fill_border_sector(&mut self, sector: &Sector, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        todo!()
    }

    fn draw_line(&mut self, line: &Line, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(line.p1.x as f32, line.p1.y as f32);
        path_builder.line_to(line.p2.x as f32, line.p2.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_stroke_path(pm, &color_style, &path,line_style, line_width);
    }

    fn draw_arc(&mut self, arc: &Arc, color_style: ColorStyle, line_style: &LineStyle, line_width: u32) {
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
            false,
            false,
        );
        let path = path_builder.finish().unwrap();
        let pm = self.pixmap_mut.as_mut().unwrap();
        Self::draw_stroke_path(pm, &color_style, &path,line_style, line_width);
    }

    fn draw_point(&mut self, point: &Point, color_style: ColorStyle) {
        todo!()
    }

    fn draw_image(&mut self, image: &Image) {
        todo!()
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, size: i32, color_style: ColorStyle) {
        todo!()
    }

    fn flush(&mut self, buffer: Buffer<Rc<Window>,Rc<Window>>) {
        todo!()
    }
}

impl TinySkiaRenderer<'_>{
    pub fn new(width: u32, height: u32) -> Self{
        Self{
            buffer:None,
            pixmap_mut:None,
            width,
            height
        }
    }

    pub fn draw_stroke_path(
        pixels: &mut PixmapMut,
        color_style: &ColorStyle,
        path: &Path,
        line_style: &LineStyle,
        width: u32,
    ) {
        let paint = Self::create_tiny_skia_paint(&color_style);
        pixels.stroke_path(
            path,
            &paint,
            &tiny_skia::Stroke {
                width: width as f32,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
    }

    pub fn draw_fill_path(
        pixels: &mut PixmapMut,
        color_style: &ColorStyle,
        path: &Path,
    ) {
        let paint = Self::create_tiny_skia_paint(&color_style);
        pixels.fill_path(
            path,
            &paint,
            FillRule::default(),
            Transform::identity(),
            None,
        );
    }

    fn create_tiny_skia_paint(color_style: & ColorStyle)->Paint {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        match color_style {
            ColorStyle::Gradient(grad) => {
                paint.shader = Self::create_tiny_skia_gradient(grad).unwrap();
            }
            ColorStyle::Color(color) => {
                paint.set_color(tiny_skia::Color::from_rgba8(color.red,color.green,color.blue,color.alpha));
            }
        }
        paint
    }


    fn create_tiny_skia_gradient(gradient: &Gradient)-> Option<Shader>{
        // 定义\平渐\
        // LinearGradient::new(
        //     Point::from_xy(x, y),
        //     Point::from_xy(x, y + h),
        //     vec![
        //         GradientStop::new(0.0, *color1),
        //         GradientStop::new(1.0, *color2),
        //     ],
        //     tiny_skia::SpreadMode::Pad,
        //     Transform::identity(),
        // )
        None
    }

    fn arc_to(
        path: &mut PathBuilder,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        start_angle: f64,
        radius: f32,
        large_arc: bool,
        sweep: bool,
    ) {
        let svg_arc = kurbo::SvgArc {
            from: kurbo::Point::new(f64::from(x1), f64::from(y1)),
            to: kurbo::Point::new(f64::from(x2), f64::from(y2)),
            radii: kurbo::Vec2::new(f64::from(radius), f64::from(radius)),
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

