pub trait Focusable {
    fn focus(&mut self);
    fn unfocus(&mut self);
    fn is_focused(&self) -> bool;
    fn handle_key_press(&mut self, key: &str);
    fn handle_key_release(&mut self, key: &str);
    
    fn on_focus(&mut self) {}
    fn on_unfocus(&mut self) {}
    fn on_key_press(&mut self, _key: &str) {}
    fn on_key_release(&mut self, _key: &str) {}
}
