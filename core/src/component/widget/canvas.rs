use render::render::canvas::CanvasImpl;
use crate::renderer::canvas::create_canvas_impl;

pub struct Canvas {
    canvas_impl: Box<dyn CanvasImpl>,
}

impl Canvas {
    fn new(width: u32, height: u32)->Self{
        Self{
            canvas_impl: Box::new(create_canvas_impl(width, height)),
        }
    }
    // fn resize(&mut self, width: u32, height: u32);
    //
    // fn rotate(&mut self, angle: u32);
    //
    // fn translate(&mut self, x: u32, y: u32);
    //
    // fn scale(&mut self, factor_x: f32, factor_y: f32);
    //
    // fn draw_rect(&mut self, x: u32, y: u32, w: u32, h: u32);
}
