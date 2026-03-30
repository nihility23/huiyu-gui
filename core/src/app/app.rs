use crate::window::window::{Window, WindowAttr};
use softbuffer::Surface;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::Window as WinitWindow;
use winit::window::WindowId;
use crate::component::layout::layout_base::LayoutNode;
use crate::component::widget::widget::Widget;
use crate::renderer::renderer;

static mut GL: OnceLock<Application> = OnceLock::new();
pub struct Global{
    app: Application,
}

pub struct Application{
    windows: HashMap<u64,Window>,
    event_loop_proxy: Option<Rc<EventLoopProxy<UserEvent>>>,
}

impl Application{

    fn init()->Self{
        Application{windows: HashMap::new(), event_loop_proxy: None}
    }
    pub fn new() -> &'static mut Self {
        unsafe {
            GL.set(Self::init()).err();
            GL.get_mut().unwrap()
        }

    }
    pub fn get_instance() -> &'static mut Application{
        unsafe {
            GL.get_mut().unwrap()
        }
    }

    pub fn exec(&'static mut self){
        let event_loop = EventLoop::<UserEvent>::with_user_event().build().unwrap();
        let event_loop_proxy = event_loop.create_proxy();
        self.event_loop_proxy = Some(Rc::new(event_loop_proxy));
        event_loop.set_control_flow(ControlFlow::Wait);
        event_loop.run_app(self).unwrap();
    }

    pub fn send_user_event(&self, user_event: UserEvent){

        self.event_loop_proxy.as_ref().unwrap().send_event(user_event).unwrap();
    }

    pub fn close_window(&mut self, window_id: u64, event_loop: &ActiveEventLoop){
        self.windows.remove(&window_id.into());
        if self.windows.is_empty(){
            event_loop.exit();
        }
        println!("windows size {}",self.windows.len());
    }

    pub fn create_window(&mut self, event_loop: &ActiveEventLoop){
        println!("create window");
        let win= event_loop.create_window(WinitWindow::default_attributes()).unwrap();
        let rc_win = Rc::new(win);
        let ctx = softbuffer::Context::new(rc_win.clone()).unwrap();
        let mut win = Window{
            winit_window:rc_win.clone(),
            surface:Surface::new(&ctx, rc_win.clone()).unwrap(),
            window_attr: WindowAttr::new(),
            renderer: Box::new(renderer::create_render(800,600)),
            root: LayoutNode::None,
        };
        win.draw();
        self.windows.insert(rc_win.clone().id().into(), win);

    }
}

#[derive(Debug)]
pub enum  UserEvent{
    UserInput(String),
    TimerTick(u32),
    CloseWindow(u64),
}
impl ApplicationHandler<UserEvent> for Application {

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.create_window(event_loop);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::UserInput(input) => {
                println!("user input: {:?}", input);
            }
            UserEvent::TimerTick(tick_time) => {
                println!("timer tick: {:?}", tick_time);
            }
            UserEvent::CloseWindow(window_id) => {
                self.close_window(window_id.into(), event_loop);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                self.close_window(window_id.into(), event_loop);

            },
            WindowEvent::RedrawRequested => {
                println!("The window redraw requested");
                println!("dpi = {}",self.windows.get_mut(&window_id.into()).unwrap().get_dpi());
                self.windows.get_mut(&window_id.into()).unwrap().draw()

            }
            WindowEvent::MouseInput {device_id, state, button }=>{
                println!("click mouse!!!");
                let mut btn_status = String::new();
                match state {
                    ElementState::Pressed => {btn_status.push_str("pressed");}
                    ElementState::Released => {btn_status.push_str("released");}
                }
                let mut btn = String::new();
                match button {
                    MouseButton::Left => {btn.push_str("Mouse Left");},
                    MouseButton::Middle => {btn.push_str("Mouse Middle");},
                    MouseButton::Right => {btn.push_str("Mouse Right");},
                    MouseButton::Forward => {btn.push_str("Mouse Forward");},
                    MouseButton::Back => {btn.push_str("Mouse Back");},
                    _=>{btn.push_str("Mouse Other");}
                }
                if button == MouseButton::Left && state.is_pressed(){
                    self.create_window(event_loop);
                }
                if button == MouseButton::Right && state.is_pressed(){
                    let key = self.windows.keys().last().unwrap();
                    self.send_user_event(UserEvent::CloseWindow(*key));
                }
                self.send_user_event(UserEvent::UserInput(format!("{} {} !!!",btn,btn_status)));
            }
            _ => {}
        }
    }
}
