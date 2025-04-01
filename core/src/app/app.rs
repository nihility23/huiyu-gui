use std::rc::Rc;
use winit::event_loop::ActiveEventLoop;
use crate::window::window::Window;

pub struct Application{
    windows: Vec<Rc<Window>>,
}

impl Application{
    pub fn new() -> Application{
        Application{windows: Vec::new(),}
    }

    pub fn exec(&mut self){

    }
}