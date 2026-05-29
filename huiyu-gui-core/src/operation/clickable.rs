pub trait Clickable {
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool;
    fn handle_mouse_release(&mut self);
    fn is_pressed(&self) -> bool;
    
    fn on_click(&mut self, _x: f32, _y: f32) {}
    fn on_press(&mut self, _x: f32, _y: f32) {}
    fn on_release(&mut self) {}
}
