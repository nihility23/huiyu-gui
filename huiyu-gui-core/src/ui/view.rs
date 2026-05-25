use async_trait::async_trait;
use crate::event::Event;

#[async_trait]
pub trait View: Send {
    async fn on_create(&mut self);
    
    async fn on_destroy(&mut self);
    
    async fn on_update(&mut self);
    
    async fn on_render(&mut self);
    
    async fn on_leave(&mut self);
    
    fn get_ui_content(&self) -> &str;
    
    async fn on_callback(&mut self, handler_name: &str, event: &Event);
}
