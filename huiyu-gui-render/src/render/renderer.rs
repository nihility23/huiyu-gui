use huiyu_gui_graphics::shape::Shape;
use softbuffer::Buffer;
use std::sync::Arc;
use winit::window::Window;

pub trait Renderer{
    type Item;

    fn resize(&mut self, width: u32, height: u32);

    fn render(&mut self, buffer: Buffer<Self::Item,Self::Item>);

    fn draw_shape(&mut self, shape: Shape);

}
