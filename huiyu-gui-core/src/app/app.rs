
#![allow(static_mut_refs)]
use crate::window::window::{Window, WindowAttr};
use softbuffer::Surface;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::Once;
use std::path::PathBuf;
use tracing::warn;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, Ime, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::Window as WinitWindow;
use winit::window::WindowId;
use huiyu_gui_common::util::time_util;
use crate::common::global::Mouse;
use crate::component::layout::layout_base::LayoutNode;
use crate::event::event::{Event, Pos};
use crate::ui::UiBuilder;
use huiyu_gui_ui::tree::tokenizer::Component;
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_render_tiny_skia::TinySkiaRender;
use crate::ui::{WidgetFactory, ViewId, EventType, CallbackEvent};
use crate::ui::view::View;
use crate::component::widget::WidgetEvent;

static mut APP: Option<Application> = None;
static INIT: Once = Once::new();

pub struct Application {
    windows: HashMap<u64, Window>,
    event_loop_proxy: Option<Arc<EventLoopProxy<UserEvent>>>,
    event_queue: VecDeque<Event>,
    last_mouse_pos: Option<Pos>,
    last_mouse_time: Option<u128>,
    start_view: Option<Box<dyn View>>,
    view_id: Option<ViewId>,
}

impl Application {
    fn init() -> Self {
        Application {
            windows: HashMap::new(),
            event_loop_proxy: None,
            event_queue: VecDeque::new(),
            last_mouse_pos: None,
            last_mouse_time: None,
            start_view: None,
            view_id: None,
        }
    }
    
    pub fn new() -> &'static mut Self {
        unsafe {
            INIT.call_once(|| {
                APP = Some(Self::init());
            });
            APP.as_mut().unwrap()
        }
    }
    
    pub fn get_instance() -> &'static mut Self{
        unsafe {
            APP.as_mut().unwrap()
        }
    }

    pub fn exec(&'static mut self){
        let event_loop = EventLoop::<UserEvent>::with_user_event().build().unwrap();
        let proxy = Arc::new(event_loop.create_proxy());
        self.event_loop_proxy = Some(proxy.clone());
        
        let timer_proxy = proxy.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_millis(530));
                let _ = timer_proxy.send_event(UserEvent::TimerTick(0));
            }
        });
        
        event_loop.set_control_flow(ControlFlow::Wait);
        event_loop.run_app(self).unwrap();
    }

    pub fn run(&'static mut self) {
        self.exec();
    }

    pub fn set_start_view<V: View + 'static>(&mut self, view: V) {
        self.start_view = Some(Box::new(view));
    }

    pub fn get_view_id(&self) -> Option<ViewId> {
        self.view_id
    }

    pub fn send_user_event(&self, user_event: UserEvent) {
        self.event_loop_proxy.as_ref().unwrap().send_event(user_event).unwrap();
    }

    pub fn close_window(&mut self, window_id: u64, event_loop: &ActiveEventLoop){
        self.windows.remove(&window_id.into());
        if self.windows.is_empty(){
            event_loop.exit();
        }
        warn!("windows size {}",self.windows.len());
    }

    pub fn create_window(&mut self, event_loop: &ActiveEventLoop){
        warn!("create window");
        let win = event_loop.create_window(WinitWindow::default_attributes()).unwrap();
        let arc_win = Arc::new(win);
        arc_win.set_ime_allowed(true);
        let ctx = softbuffer::Context::new(arc_win.clone()).unwrap();
        
        let view_id = self.load_ui();
        
        if let Some(vid) = view_id {
            warn!("View loaded with id: {}", vid);
            self.view_id = Some(vid);
        }
        
        let mut win = Window{
            winit_window:arc_win.clone(),
            surface:Surface::new(&ctx, arc_win.clone()).unwrap(),
            window_attr: WindowAttr::new(),
            render: Box::new(TinySkiaRender::new(800, 600)),
            root: LayoutNode::None,
            view_id: self.view_id,
        };
        win.draw();
        self.windows.insert(arc_win.clone().id().into(), win);
    }

    fn load_ui(&mut self) -> Option<ViewId> {
        if let Some(view) = self.start_view.take() {
            let view_id = WidgetFactory::register_view_from_box(view);
            warn!("Loading UI from View, view_id: {}", view_id);
            Some(view_id)
        } else {
            let ui_path = PathBuf::from("assets/index.ui");
            
            if ui_path.exists() {
                match UiBuilder::parse_file(&ui_path) {
                    Ok(components) => {
                        warn!("Successfully parsed UI file with {} components", components.len());
                        let layout_results = UiBuilder::locate(&components);
                        let view_id = WidgetFactory::register_view_with_components("index.ui".to_string(), components, layout_results);
                        Some(view_id)
                    }
                    Err(e) => {
                        warn!("Failed to parse UI file: {}", e);
                        None
                    }
                }
            } else {
                warn!("UI file not found at {:?}", ui_path);
                None
            }
        }
    }

    pub fn emit(&mut self, event:Event){
        self.event_queue.push_back(event);
    }

    fn deal_events(&mut self){
        loop { 
            let e = self.event_queue.pop_front();
            if e.is_none(){
                break;
            }
            self.deal_event(e.unwrap());
        }
    }
    fn deal_event(&mut self, e:Event){
        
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
                warn!("user input: {:?}", input);
            }
            UserEvent::TimerTick(_tick_time) => {
                for (_, window) in self.windows.iter_mut() {
                    if let Some(view_id) = window.view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry(view_id) {
                            if let Ok(mut registry) = widget_registry.lock() {
                                registry.toggle_cursor_blink();
                            }
                        }
                    }
                    window.draw_dirty();
                }
            }
            UserEvent::CloseWindow(window_id) => {
                self.close_window(window_id.into(), event_loop);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                warn!("The close button was pressed; stopping");
                self.close_window(window_id.into(), event_loop);
            }
            WindowEvent::RedrawRequested => {
                warn!("The window redraw requested");
                warn!("dpi = {}",self.windows.get_mut(&window_id.into()).unwrap().get_dpi());
                self.windows.get_mut(&window_id.into()).unwrap().draw()
            }
            WindowEvent::CursorMoved { device_id: _, position } => {
                let pos = Pos::new(position.x as f32, position.y as f32);
                self.last_mouse_pos = Some(pos.clone());
                self.emit(Event::MouseMoveEvent(window_id.into(), pos));
            }
            WindowEvent::MouseInput {device_id: _, state, button }=>{
                warn!("click mouse!!!");
                let mut mouse = Mouse::Other;
                match button {
                    MouseButton::Left => {mouse = Mouse::Left;}
                    MouseButton::Middle => {mouse = Mouse::Middle;}
                    MouseButton::Right => {mouse = Mouse::Right;}
                    MouseButton::Forward => {mouse = Mouse::Forward;}
                    MouseButton::Back => {mouse = Mouse::Back;}
                    _=>{}
                }
                let pos = self.last_mouse_pos.clone().unwrap_or(Pos::new(0.0, 0.0));
                match state {
                    ElementState::Pressed => {
                        let mut widget_events: Vec<WidgetEvent> = Vec::new();
                        if let Some(window) = self.windows.get_mut(&window_id.into()) {
                            if let Some(view_id) = window.view_id {
                                if let Some(widget_registry) = WidgetFactory::get_widget_registry(view_id) {
                                    if let Ok(mut registry) = widget_registry.lock() {
                                        widget_events = registry.handle_mouse_click(pos.x, pos.y, window.render.as_mut());
                                    }
                                }
                            }
                            window.draw_dirty();
                        }
                        if let Some(window) = self.windows.get(&window_id.into()) {
                            if let Some(view_id) = window.view_id {
                                if let Ok(view_registry) = WidgetFactory::get_view_registry().lock() {
                                    for widget_event in widget_events {
                                        let callback_event = CallbackEvent::new(widget_event.event_type, widget_event.widget_id)
                                            .with_value(widget_event.value.unwrap_or_default())
                                            .with_old_value(widget_event.old_value.unwrap_or_default());
                                        view_registry.trigger_event_with_callback(view_id, callback_event);
                                    }
                                }
                            }
                        }
                        self.emit(Event::MousePressedEvent(window_id.into(), mouse, pos.clone()));
                        self.emit(Event::MouseClickEvent(window_id.into(), mouse, pos.clone()));
                        if self.last_mouse_time.is_some() && self.last_mouse_time.unwrap() - time_util::get_current_time_millis()<300 {
                            self.emit(Event::MouseDbClickEvent(window_id.into(), mouse, pos));
                        }
                    }
                    ElementState::Released => {
                        if let Some(window) = self.windows.get_mut(&window_id.into()) {
                            if let Some(view_id) = window.view_id {
                                if let Some(widget_registry) = WidgetFactory::get_widget_registry(view_id) {
                                    if let Ok(mut registry) = widget_registry.lock() {
                                        registry.handle_mouse_release();
                                    }
                                }
                            }
                            window.draw_dirty();
                        }
                        self.emit(Event::MouseReleaseEvent(window_id.into(), mouse, pos));
                    }
                }
            }
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                if event.state == ElementState::Pressed {
                    if let Some(text) = event.logical_key.to_text() {
                        if !text.is_empty() {
                            let is_special_key = matches!(text, "Backspace" | "Delete" | "ArrowLeft" | "ArrowRight" | "Home" | "End" | "Tab" | "Enter" | "Escape");
                            
                            if let Some(window) = self.windows.get(&window_id.into()) {
                                if let Some(view_id) = window.view_id {
                                    if let Some(widget_registry) = WidgetFactory::get_widget_registry(view_id) {
                                        if is_special_key {
                                            if let Ok(mut registry) = widget_registry.lock() {
                                                registry.handle_key_event(text);
                                            }
                                        } else {
                                            for c in text.chars() {
                                                if !c.is_control() {
                                                    if let Ok(mut registry) = widget_registry.lock() {
                                                        registry.handle_char_input(c);
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            for (_, window) in self.windows.iter_mut() {
                                window.draw_dirty();
                            }
                        }
                    }
                }
            }
            WindowEvent::Ime(ime_event) => {
                match ime_event {
                    Ime::Commit(text) => {
                        if let Some(window) = self.windows.get(&window_id.into()) {
                            if let Some(view_id) = window.view_id {
                                if let Some(widget_registry) = WidgetFactory::get_widget_registry(view_id) {
                                    if let Ok(mut registry) = widget_registry.lock() {
                                        registry.handle_ime_commit(&text);
                                    }
                                }
                            }
                        }
                        for (_, window) in self.windows.iter_mut() {
                            window.draw_dirty();
                        }
                    }
                    Ime::Preedit(text, cursor) => {
                        if let Some(window) = self.windows.get(&window_id.into()) {
                            if let Some(view_id) = window.view_id {
                                if let Some(widget_registry) = WidgetFactory::get_widget_registry(view_id) {
                                    if let Ok(mut registry) = widget_registry.lock() {
                                        registry.handle_ime_preedit(if text.is_empty() { None } else { Some(text.clone()) });
                                    }
                                }
                            }
                        }
                        for (_, window) in self.windows.iter_mut() {
                            window.draw_dirty();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.deal_events()
    }
}
