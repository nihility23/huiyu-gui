use crate::window::window::Window;
use std::sync::{Arc, Mutex, OnceLock};
use winit::application::ApplicationHandler;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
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

    fn add_window(&mut self, window: Arc<Window>){
        self.windows.push(window);
    }
}

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        event_loop.set_control_flow(ControlFlow::Wait);
        match event {
            Event::UserEvent(e) => {
                println!("user event: {:?}", e);
            }
        }
    }
}
