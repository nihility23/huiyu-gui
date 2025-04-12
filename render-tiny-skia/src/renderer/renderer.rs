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
use tiny_skia::{FillRule, LinearGradient, Paint, Path, PathBuilder, PixmapMut, Transform};

pub struct TinySkiaRenderer<'a, T, D>{
    buffer: Option<Buffer<'a, T, D>>,
    pixmap_mut: Option<PixmapMut<'a>>,
    width: u32,
    height: u32,
}

impl<T, D> Renderer<T, D> for TinySkiaRenderer<'_, T, D>{
    fn begin(&mut self, buffer: Buffer<T, D>) {
        // let pixmap_mut = PixmapMut::from_bytes(
        //     bytemuck::cast_slice_mut(&mut buffer),
        //     self.width,
        //     self.height,
        // ).unwrap();
        // self.pixmap_mut = Some(pixmap_mut);
    }

    fn render(&mut self) {
        todo!()
    }

    fn draw_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        let pm = self.pixmap_mut.as_mut().unwrap();
    }

    fn draw_round_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, line_style: &LineStyle, line_width: i32, radius: &Radius) {
        todo!()
    }

    fn draw_fill_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle) {
        let rect = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(rectangle.x, rectangle.y,rectangle.width, rectangle.height).unwrap());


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

    fn draw_fill_border_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_border_round_rectangle(&mut self, rectangle: &Rectangle, color_style: ColorStyle, border_color_style: ColorStyle, line_style: &LineStyle, line_width: i32, radius: &Radius) {
        todo!()
    }

    fn draw_circle(&mut self, circle: &Circle, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_circle(&mut self, circle: &Circle, color_style: ColorStyle) {
        todo!()
    }

    fn draw_fill_border_grad_circle(&mut self, circle: &Circle, gradient: &Gradient, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_triangle(&mut self, triangle: &Triangle, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_triangle(&mut self, triangle: &Triangle, color_style: ColorStyle) {
        todo!()
    }

    fn draw_fill_border_triangle(&mut self, triangle: &Triangle, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_polygon(&mut self, polygon: &Polygon, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_polygon(&mut self, polygon: &Polygon, color_style: ColorStyle) {
        todo!()
    }

    fn draw_fill_border_polygon(&mut self, polygon: &Polygon, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_sector(&mut self, sector: &Sector, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_sector(&mut self, sector: &Sector, color_style: ColorStyle) {
        todo!()
    }

    fn draw_fill_border_sector(&mut self, sector: &Sector, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_line(&mut self, line: &Line, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_arc(&mut self, arc: &Arc, color_style: ColorStyle, line_style: &LineStyle, line_width: i32) {
        todo!()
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

    fn flush(&mut self, buffer: Buffer<T, D>) {
        todo!()
    }
}

impl<'a, T, D> TinySkiaRenderer<'a, T, D>{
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
        paint: &mut Paint,
        path: &Path,
        color: &tiny_skia::Color,
        width: f32,
    ) {
        paint.set_color(*color);

        pixels.stroke_path(
            path,
            paint,
            &tiny_skia::Stroke {
                width,
                ..Default::default()
            },
            tiny_skia::Transform::identity(),
            None,
        );
    }

    pub fn draw_fill_path(
        pixels: &mut PixmapMut,
        paint: &mut Paint,
        path: &Path,
        color: &tiny_skia::Color,
    ) {
        paint.set_color(*color);
        pixels.fill_path(
            path,
            paint,
            FillRule::default(),
            Transform::identity(),
            None,
        );
    }

    fn create_tiny_skia_paint(color_style: &ColorStyle)->Paint {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        match color_style {
            ColorStyle::Gradient(grad) => {}
            ColorStyle::Color(color) => {
                paint.set_color(tiny_skia::Color::from_rgba8(color.red,color.green,color.blue,color.alpha));
            }
        }
        paint
    }


    fn create_tiny_skia_gradient(gradient: &Gradient)->Option<LinearGradient>{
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
}

