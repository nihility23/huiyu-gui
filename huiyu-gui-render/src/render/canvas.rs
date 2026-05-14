use huiyu_gui_graphics::attr::DrawAttr;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::image::Image;
use huiyu_gui_graphics::rect::Rect;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_graphics::transform::Transform;

pub trait CanvasTrait{

    fn resize(&mut self, width: u32, height: u32);

    fn rotate(&mut self, angle: f32);

    fn translate(&mut self, x: i32, y: i32);

    fn scale(&mut self, factor_x: f32, factor_y: f32);

    fn clear(&mut self, x:i32, y:i32, width:u32, height:u32);

    fn clear_all(&mut self);

    fn draw_attr(&mut self, draw_attr: &DrawAttr);

    fn color_style(&mut self, color_style: &ColorStyle);

    fn draw_path(&mut self, path:&Path);

    fn draw_rect(&mut self, x: i32, y: i32, width:u32, height:u32);

    fn draw_triangle(&mut self, x1:u32, y1:u32, x2:u32, y2:u32, x3:u32, y3:u32);

    fn draw_polygon(&mut self, vec: Vec<(u32,u32)>);

    fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: u32);

    fn draw_line(&mut self, x1:u32, y1:u32, x2:u32, y2:u32);

    fn draw_arc(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32);

    fn draw_ellipse(&mut self, center_x: i32, center_y: i32, radius_a: u32, radius_b: u32);

    fn draw_ellipse_a(&mut self, x: i32, y: i32, width:u32, height:u32);

    fn draw_sector(&mut self, center_x: i32, center_y: i32, radius: u32, start_angle: f32, end_angle: f32);

    fn draw_text(&mut self, x: i32, y: i32, text:&str, width:u32, height:u32);

    fn draw_image(&mut self, x: i32, y: i32, width:u32, height:u32, image: &Image);

    fn flush(&mut self);
}

#[derive(Clone)]
pub struct CanvasState{
    draw_attr: Option<DrawAttr>,
    color_style: Option<ColorStyle>,
    anchor: Point,
    transform: Transform,
    clip: Option<Rect>,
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
pub trait CanvasImplTrait : CanvasTrait{
    fn change_state(&mut self, canvas_state: &CanvasState);
}

pub struct PathBuilder {
    // fn new()->Self;
    //
    // fn move_to(&mut self, x: f32, y: f32);
    //
    // fn line_to(&mut self, x: f32, y: f32);
    //
    // fn close(&mut self);
    //
    // fn to_path(&self)->Box<dyn Path>;
}

pub struct Path{

}