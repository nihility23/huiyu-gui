use std::collections::HashMap;
use crate::window::window::Window;
use std::sync::{Arc, OnceLock};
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
    windows: HashMap<u64, Arc<Window>>,
}

impl Application{

    fn init()->Self{
        Application{windows: HashMap::new()}
    }
    pub fn new() -> &'static mut Self {
        unsafe {
            GL.set(Self::init()).expect("Application has be created !!!");
            GL.get_mut().unwrap()
        }

    }
    pub fn get_instance() -> &'static mut Application{
        unsafe {
            GL.get_mut().unwrap()
        }
    }

    pub fn exec(&'static mut self){
        let el = EventLoop::new().unwrap();
        el.run_app(self).unwrap();
    }

    fn add_window(&mut self, window: Arc<Window>){
        self.windows.insert(window.get_id(),window);
    }

    pub fn send_user_event(){

    }
}

pub struct UserEvent{
    pub event_type : i32
}
impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    }

    // fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
    //     event_loop.set_control_flow(ControlFlow::Wait);
    //     match event.event_type {
    //         1=>{println!("dddd")}
    //         _=>{}
    //     }
    // }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        event_loop.set_control_flow(ControlFlow::Wait);
        match event {
            _ => {}
        }
    }
}
