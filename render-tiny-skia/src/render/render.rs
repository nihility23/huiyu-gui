use softbuffer::Buffer;
use tiny_skia::PixmapMut;
use graphics::image::Image;
use graphics::style::color::Color;
use render::render::renderer::Renderer;

pub struct TinySkiaRenderer<'a, T, D>{
    buffer: Option<Buffer<'a, T, D>>,
    pixmap_mut: Option<PixmapMut<'a>>,
    width: u32,
    height: u32,
}

impl<T, D> Renderer<T, D> for TinySkiaRenderer<T, D>{
    fn begin(&mut self, buffer: Buffer<T, D>) {
        // 可能是方法把所有权拿走，但是这种写法cast_slice_mut方法也会获得所有权啊
        let mut pixmap_mut = PixmapMut::from_bytes(
            bytemuck::cast_slice_mut(&mut self.buffer),
            self.width,
            self.height,
        ).unwrap();
        self.pixmap_mut = Some(pixmap_mut);
    }

    fn render(&mut self) {
        todo!()
    }

    fn draw_rectangle(&mut self, rectangle: &graphics::basic_shape::rectangle::Rectangle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        let pm = self.pixmap_mut.as_mut().unwrap();
    }

    fn draw_round_rectangle(&mut self, rectangle: &graphics::basic_shape::rectangle::Rectangle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32, radius: &graphics::style::radius::Radius) {
        todo!()
    }

    fn draw_fill_rectangle(&mut self, rectangle: &graphics::basic_shape::rectangle::Rectangle, color: Color) {
        todo!()
    }

    fn draw_fill_round_rectangle(&mut self, rectangle: &graphics::basic_shape::rectangle::Rectangle, color: Color, radius: &graphics::style::radius::Radius) {
        todo!()
    }

    fn draw_fill_border_rectangle(&mut self, rectangle: &graphics::basic_shape::rectangle::Rectangle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_border_round_rectangle(&mut self, rectangle: &graphics::basic_shape::rectangle::Rectangle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32, radius: &graphics::style::radius::Radius) {
        todo!()
    }

    fn draw_circle(&mut self, circle: &graphics::basic_shape::circle::Circle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_circle(&mut self, circle: &graphics::basic_shape::circle::Circle, color: Color) {
        todo!()
    }

    fn draw_fill_border_circle(&mut self, circle: &graphics::basic_shape::circle::Circle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_triangle(&mut self, triangle: &graphics::basic_shape::triangle::Triangle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_triangle(&mut self, triangle: &graphics::basic_shape::triangle::Triangle, color: Color) {
        todo!()
    }

    fn draw_fill_border_triangle(&mut self, triangle: &graphics::basic_shape::triangle::Triangle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_polygon(&mut self, polygon: &graphics::basic_shape::polygon::Polygon, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_polygon(&mut self, polygon: &graphics::basic_shape::polygon::Polygon, color: Color) {
        todo!()
    }

    fn draw_fill_border_polygon(&mut self, polygon: &graphics::basic_shape::polygon::Polygon, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_sector(&mut self, sector: &graphics::basic_shape::sector::Sector, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_fill_sector(&mut self, sector: &graphics::basic_shape::sector::Sector, color: Color) {
        todo!()
    }

    fn draw_fill_border_sector(&mut self, sector: &graphics::basic_shape::sector::Sector, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_line(&mut self, circle: &graphics::basic_shape::circle::Circle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_arc(&mut self, circle: &graphics::basic_shape::circle::Circle, color: Color, line_style: &graphics::style::border::LineStyle, line_width: i32) {
        todo!()
    }

    fn draw_point(&mut self, point: &graphics::basic_shape::point::Point, color: Color) {
        todo!()
    }

    fn draw_image(&mut self, image: &Image) {
        todo!()
    }

    fn draw_text(&mut self, text: &str, x: i32, y: i32, size: i32, color: Color) {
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
}