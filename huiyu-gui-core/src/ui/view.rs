use crate::ui::CallbackEvent;

pub trait View: Send {
    fn on_create(&mut self);
    
    fn on_destroy(&mut self);
    
    fn on_update(&mut self);
    
    fn on_render(&mut self);
    
    fn on_leave(&mut self);
    
    fn get_ui_content(&self) -> &str;
    
    fn on_callback(&mut self, handler_name: &str, event: &CallbackEvent);
}