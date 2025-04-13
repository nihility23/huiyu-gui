use std::rc::Rc;
use graphics::basic_shape::circle::Circle;
use graphics::basic_shape::point::Point;
use graphics::basic_shape::polygon::Polygon;
use graphics::basic_shape::rectangle::Rectangle;
use graphics::basic_shape::sector::Sector;
use graphics::basic_shape::triangle::Triangle;
use graphics::image;
use graphics::style::border::LineStyle;
use graphics::style::color_style::ColorStyle;
use graphics::style::radius::Radius;
use softbuffer::Buffer;
use winit::window::Window;
use graphics::basic_shape::arc::Arc;
use graphics::basic_shape::line::Line;
use graphics::style::gradient::Gradient;

pub trait Renderer{
    fn begin<'a>(&mut self, buffer: &'a mut Buffer<Rc<Window>,Rc<Window>>);

    fn render(&mut self);

    fn draw_rectangle(&mut self, rectangle: &Rectangle, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_round_rectangle(&mut self, rectangle: &Rectangle, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32, radius: &Radius);
    fn draw_fill_rectangle(&mut self, rectangle: &Rectangle, colorStyle: ColorStyle);
    fn draw_fill_round_rectangle(&mut self, rectangle: &Rectangle, colorStyle: ColorStyle, radius: &Radius);
    fn draw_fill_border_rectangle(&mut self, rectangle: &Rectangle, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_fill_border_round_rectangle(&mut self, rectangle: &Rectangle, colorStyle: ColorStyle,border_colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32, radius: &Radius);

    fn draw_circle(&mut self, circle: &Circle, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_fill_circle(&mut self, circle: &Circle, colorStyle: ColorStyle);
    fn draw_fill_border_grad_circle(&mut self, circle: &Circle, gradient: &Gradient, line_style: &LineStyle, line_width: u32);

    fn draw_triangle(&mut self, triangle: &Triangle, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_fill_triangle(&mut self, triangle: &Triangle, colorStyle: ColorStyle);
    fn draw_fill_border_triangle(&mut self, triangle: &Triangle, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);

    fn draw_polygon(&mut self, polygon: &Polygon, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_fill_polygon(&mut self, polygon: &Polygon, colorStyle: ColorStyle);
    fn draw_fill_border_polygon(&mut self, polygon: &Polygon, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);

    fn draw_sector(&mut self, sector: &Sector, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_fill_sector(&mut self, sector: &Sector, colorStyle: ColorStyle);
    fn draw_fill_border_sector(&mut self, sector: &Sector, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);

    fn draw_line(&mut self, line: &Line, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_arc(&mut self, arc: &Arc, colorStyle: ColorStyle, line_style: &LineStyle, line_width: u32);
    fn draw_point(&mut self, point: &Point, colorStyle: ColorStyle);

    fn draw_image(&mut self, image: &image::Image);

    fn draw_text(&mut self, text: &str, x: i32, y: i32, size: i32, colorStyle: ColorStyle);

    fn flush(&mut self, buffer: Buffer<Rc<Window>,Rc<Window>>);
}
