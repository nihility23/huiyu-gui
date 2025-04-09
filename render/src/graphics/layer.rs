use crate::graphics::basic_shape::{arc::Arc, circle::Circle, line::Line, rectangle::Rectangle, triangle::Triangle};
use crate::graphics::image::Image;

pub struct Layer{
    pub rectangles: Vec<Rectangle>,
    pub circles: Vec<Circle>,
    pub triangles: Vec<Triangle>,
    pub polygons: Vec<Rectangle>,
    pub images: Vec<Image>,
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
    pub texts: Vec<String>,
    pub rounded_rectangles: Vec<Rectangle>,
}

pub trait  LayerTrait{
    fn draw_rectangle();
    fn draw_round_rectangle();
    fn draw_arc();
    fn draw_circle();
    fn draw_polygon();
    fn draw_text();
    fn draw_image();

    fn diff(layer:&Layer);
}