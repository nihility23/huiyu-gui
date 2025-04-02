use std::rc::Rc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;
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

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        todo!()
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        todo!()
    }
}