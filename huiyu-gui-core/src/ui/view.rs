use async_trait::async_trait;
use crate::event::callback::CallbackHandler;

#[async_trait]
pub trait View: Send + CallbackHandler {
    async fn on_create(&mut self){}
    
    async fn on_destroy(&mut self){}
    
    async fn on_update(&mut self){}
    
    async fn on_render(&mut self){}
    
    async fn on_leave(&mut self){}
    
    fn get_ui_content(&self) -> &str;
    
    fn get_ui_name(&self) -> &str;
}
