
pub trait View{
    fn on_create(&mut self);
    
    fn on_destroy(&mut self);
    
    fn on_update(&mut self);
    
    fn on_render(&mut self);
    
    fn on_leave(&mut self);
}