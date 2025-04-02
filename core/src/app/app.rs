use crate::window::window::Window;
use std::sync::{Arc, Mutex, OnceLock};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::WindowId;
static mut GL: OnceLock<Application> = OnceLock::new();
pub struct Global{
    app: Application,
}

#[derive(Debug)]
pub struct Application{
    windows: Vec<Arc<Window>>,
}

impl Application{
    pub fn new() -> &'static mut Application{
        unsafe {
            GL.get_or_init(||{
                Application{windows: Vec::new()}
            });
            GL.get_mut().unwrap()
        }
    }

    pub fn exec(&'static mut self){
        let el = EventLoop::new().unwrap();
        el.run_app(self).unwrap();
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
    }
}
