use graphics::basic_shape::circle::Circle;
use graphics::basic_shape::point::Point;
use graphics::basic_shape::polygon::Polygon;
use graphics::basic_shape::rectangle::Rectangle;
use graphics::basic_shape::sector::Sector;
use graphics::basic_shape::triangle::Triangle;
use graphics::image;
use graphics::style::border::LineStyle;
use graphics::style::color::Color;
use graphics::style::radius::Radius;
use softbuffer::Buffer;
use graphics::basic_shape::arc::Arc;
use graphics::basic_shape::line::Line;
use graphics::style::gradient::Gradient;

pub trait Renderer<T,D>{
    fn begin(&mut self, buffer: Buffer<T,D>);

    fn render(&mut self);

    fn draw_rectangle(&mut self, rectangle: &Rectangle, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_grad_rectangle(&mut self, rectangle: &Rectangle, gradient: &Gradient, line_style: &LineStyle, line_width: i32);
    fn draw_round_rectangle(&mut self, rectangle: &Rectangle, color: Color, line_style: &LineStyle, line_width: i32, radius: &Radius);
    fn draw_round_grad_rectangle(&mut self, rectangle: &Rectangle, gradient: &Gradient, line_style: &LineStyle, line_width: i32, radius: &Radius);
    fn draw_fill_rectangle(&mut self, rectangle: &Rectangle, color: Color);
    fn draw_fill_grad_rectangle(&mut self, rectangle: &Rectangle, gradient: &Gradient);
    fn draw_fill_round_rectangle(&mut self, rectangle: &Rectangle, color: Color, radius: &Radius);
    fn draw_fill_round_grad_rectangle(&mut self, rectangle: &Rectangle, gradient: &Gradient, radius: &Radius);
    fn draw_fill_border_rectangle(&mut self, rectangle: &Rectangle, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_fill_border_grad_rectangle(&mut self, rectangle: &Rectangle, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_fill_border_round_rectangle(&mut self, rectangle: &Rectangle, color: Color,border_color: Color, line_style: &LineStyle, line_width: i32, radius: &Radius);
    fn draw_fill_border_round_grad_rectangle(&mut self, rectangle: &Rectangle, gradient: &Gradient, border_gradient: &Gradient, line_style: &LineStyle, line_width: i32, radius: &Radius);

    fn draw_circle(&mut self, circle: &Circle, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_grad_circle(&mut self, circle: &Circle, gradient: &Gradient, line_style: &LineStyle, line_width: i32);
    fn draw_fill_circle(&mut self, circle: &Circle, color: Color);
    fn draw_fill_grad_circle(&mut self, circle: &Circle, gradient: &Gradient);
    fn draw_fill_border_grad_circle(&mut self, circle: &Circle, gradient: &Gradient, line_style: &LineStyle, line_width: i32);

    fn draw_triangle(&mut self, triangle: &Triangle, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_grad_triangle(&mut self, triangle: &Triangle, gradient: &Gradient, line_style: &LineStyle, line_width: i32);
    fn draw_fill_triangle(&mut self, triangle: &Triangle, color: Color);
    fn draw_fill_grad_triangle(&mut self, triangle: &Triangle, gradient: &Gradient);
    fn draw_fill_border_triangle(&mut self, triangle: &Triangle, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_fill_border_grad_triangle(&mut self, triangle: &Triangle, gradient: &Gradient, line_style: &LineStyle, line_width: i32);

    fn draw_polygon(&mut self, polygon: &Polygon, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_grad_polygon(&mut self, polygon: &Polygon, gradient: &Gradient, line_style: &LineStyle, line_width: i32);
    fn draw_fill_polygon(&mut self, polygon: &Polygon, color: Color);
    fn draw_fill_grad_polygon(&mut self, polygon: &Polygon, gradient: &Gradient);
    fn draw_fill_border_polygon(&mut self, polygon: &Polygon, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_fill_border_grad_polygon(&mut self, polygon: &Polygon, gradient: &Gradient, line_style: &LineStyle, line_width: i32);

    fn draw_sector(&mut self, sector: &Sector, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_grad_sector(&mut self, sector: &Sector, gradient: &Gradient, line_style: &LineStyle, line_width: i32);
    fn draw_fill_sector(&mut self, sector: &Sector, color: Color);
    fn draw_fill_grad_sector(&mut self, sector: &Sector, gradient: &Gradient);
    fn draw_fill_border_sector(&mut self, sector: &Sector, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_fill_border_grad_sector(&mut self, sector: &Sector, gradient: &Gradient, line_style: &LineStyle, line_width: i32);

    fn draw_line(&mut self, line: &Line, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_grad_line(&mut self, line: &Line, gradient: &Gradient, line_style: &LineStyle, line_width: i32);
    fn draw_arc(&mut self, arc: &Arc, color: Color, line_style: &LineStyle, line_width: i32);
    fn draw_grad_arc(&mut self, arc: &Arc, gradient: &Gradient, line_style: &LineStyle, line_width: i32);
    fn draw_point(&mut self, point: &Point, color: Color);

    fn draw_image(&mut self, image: &image::Image);

    fn draw_text(&mut self, text: &str, x: i32, y: i32, size: i32, color: Color);
    fn draw_grad_text(&mut self, text: &str, x: i32, y: i32, size: i32, gradient: &Gradient);

    fn flush(&mut self, buffer: Buffer<T,D>);
}
