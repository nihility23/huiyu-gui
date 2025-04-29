use graphics::attr::DrawAttr;
use graphics::basic_shape::point::Point;
use graphics::image::Image;
use graphics::style::color_style::ColorStyle;
use render::render::canvas::{CanvasTrait, Path};
use render::render::rect::Rect;
use render::render::transform::Transform;
use crate::renderer::canvas::create_canvas_impl;

struct CanvasState{
    draw_attr: Option<DrawAttr>,
    color_style: Option<ColorStyle>,
    anchor: Point,
    transform: Transform,
    clip: Option<Rect>,
}

pub struct Canvas {
    canvas_impl: Box<dyn CanvasTrait>,
    states: Vec<CanvasState>,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self{
            draw_attr: None,
            color_style: None,
            anchor: Point::default(),
            transform: Transform::default(),
            clip: None,
        }
    }
}

impl Canvas {
    fn new(width: u32, height: u32)->Self{
        Self{
            canvas_impl: Box::new(create_canvas_impl(width, height)),
            states: vec![CanvasState::default()],
        }
    }

    fn save(&mut self){
        let last_state = Clone::clone(self.states.last().unwrap());
        self.states.push(last_state);
    }

    fn restore(&mut self){
        self.states.pop();
    }
}
impl CanvasTrait for Canvas {

    fn resize(&mut self, width: u32, height: u32) {
        self.canvas_impl.resize(width, height);
    }

    fn rotate(&mut self, angle: f32) {
        self.canvas_impl.rotate(angle);
    }

    fn translate(&mut self, x: i32, y: i32) {
        todo!()
    }

    fn scale(&mut self, factor_x: f32, factor_y: f32) {
        todo!()
    }

    fn clear(&mut self, x: i32, y: i32, width: u32, height: u32) {
        todo!()
    }

    fn clear_all(&mut self) {
        todo!()
    }

    fn draw_attr(&mut self, draw_attr: &DrawAttr) {
        todo!()
    }

    fn color_style(&mut self, color_style: &ColorStyle) {
        todo!()
    }

    fn draw_path(&mut self, path: &Path) {
        todo!()
    }

    fn draw_rect(&mut self, x: i32, y: i32, width: u32, height: u32) {
        todo!()
    }

    fn draw_triangle(&mut self, x1: u32, y1: u32, x2: u32, y2: u32, x3: u32, y3: u32) {
        todo!()
    }

    fn draw_polygon(&mut self, vec: Vec<(u32, u32)>) {
        todo!()
    }

    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: u32) {
        todo!()
    }

    fn draw_line(&mut self, x1: u32, y1: u32, x2: u32, y2: u32) {
        todo!()
    }

    fn draw_arc(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32) {
        todo!()
    }

    fn draw_ellipse(&mut self, center_x: i32, center_y: i32, radius_a: u32, radius_b: u32) {
        todo!()
    }

    fn draw_ellipse_a(&mut self, x: i32, y: i32, width: u32, height: u32) {
        todo!()
    }

    fn draw_sector(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32) {
        todo!()
    }

    fn draw_text(&mut self, x: i32, y: i32, text: &str, width: u32, height: u32) {
        todo!()
    }

    fn draw_image(&mut self, x: i32, y: i32, width: u32, height: u32, image: &Image) {
        todo!()
    }

    fn flush(&mut self) {
        todo!()
    }
}
