use async_trait::async_trait;
use crate::event::callback::CallbackHandler;
use crate::component::widget::select::SelectOption;

#[async_trait]
pub trait View: Send + CallbackHandler {
    async fn on_create(&mut self){}
    
    async fn on_destroy(&mut self){}
    
    async fn on_update(&mut self){}
    
    async fn on_render(&mut self){}
    
    async fn on_leave(&mut self){}
    
    fn get_ui_content(&self) -> &str;
    
    fn get_ui_name(&self) -> &str;
    
    fn get_ui_path(&self) -> Option<&str> { None }
    
    fn reload_ui(&mut self) -> bool { false }
    
    fn set_field(&mut self, _name: &str, _value: &str) {}
    
    fn get_field(&self, _name: &str) -> Option<String> { None }
    
    fn get_select_options(&self, _field_name: &str) -> Option<Vec<SelectOption>> { None }

    /// 获取 Vec<T> 字段的值转为 Vec<Box<dyn ListItemData>>，用于 List 数据绑定
    fn get_field_as_any_vec(&self, _name: &str) -> Option<Vec<Box<dyn crate::component::widget::list::ListItemData>>> { None }
}
