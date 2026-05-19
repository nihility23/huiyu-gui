pub trait Hoverable {
    fn handle_mouse_move(&mut self, mx: f32, my: f32);
    fn is_hovered(&self) -> bool;
    
    fn on_hover_enter(&mut self, _x: f32, _y: f32) {}
    fn on_hover_leave(&mut self) {}
    fn on_hover_move(&mut self, _x: f32, _y: f32) {}
}
