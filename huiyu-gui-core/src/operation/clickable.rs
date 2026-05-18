
pub trait Clickable {
    fn click(&self);
    fn on_click(&self, x: f32, y: f32);
    fn on_press(&mut self, x: f32, y: f32);
    fn on_release(&mut self, x: f32, y: f32);
    fn is_pressed(&self) -> bool;
}
