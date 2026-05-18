pub trait Hoverable {
    fn on_hover_enter(&mut self, x: f32, y: f32);
    fn on_hover_leave(&mut self);
    fn is_hovered(&self) -> bool;
}
