use crate::shape::Shape;
use std::sync::Arc;
use fontdue::Font;

pub trait Render: Send + Sync {
    fn draw_shape(&mut self, shape: Shape);
    
    fn resize(&mut self, width: u32, height: u32);
    
    fn clear(&mut self);
    
    fn get_font(&self) -> Option<Arc<Font>>;
    
    fn get_text_width(&self, text: &str, font_size: f32) -> f32;
    
    fn render_to_buffer(&mut self, buffer: &mut [u32]);
    
    fn as_any(&self) -> &dyn std::any::Any;
}
