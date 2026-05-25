

#![allow(static_mut_refs)]
use crate::common::global::Mouse;
use crate::component::layout::layout_base::LayoutNode;
use crate::event::{Event, InnerEvent, Pos, UiMessage};
use crate::ui::view::View;
use crate::ui::UiBuilder;
use crate::ui::{ViewId, WidgetFactory};
use crate::window::window::{Window, WindowAttr};
use huiyu_gui_common::util::time_util;
use huiyu_gui_render_tiny_skia::TinySkiaRender;
use huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui_ui::tree::tokenizer::Component;
use softbuffer::Surface;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Once;
use tokio::runtime::Runtime;
use tokio::sync::{mpsc, Mutex, RwLock};
use tracing::warn;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, Ime, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::Window as WinitWindow;
use winit::window::WindowId;

static mut APP: Option<Application> = None;
static INIT: Once = Once::new();

pub type WindowMap = Arc<RwLock<HashMap<u64, Arc<std::sync::Mutex<Window>>>>>;
pub type UiSender = mpsc::UnboundedSender<UiMessage>;
pub type UiReceiver = mpsc::UnboundedReceiver<UiMessage>;

pub struct Application {
    runtime: Runtime,
    windows: WindowMap,
    ui_sender: Option<UiSender>,
    event_loop_proxy: Option<Arc<EventLoopProxy<UserEvent>>>,
    last_mouse_pos: Option<Pos>,
    last_mouse_time: Option<u128>,
    start_view: Option<Box<dyn View>>,
    view_id: Option<ViewId>,
}

impl Application {
    fn init() -> Self {
        Application {
            runtime: Runtime::new().unwrap(),
            windows: Arc::new(RwLock::new(HashMap::new())),
            ui_sender: None,
            event_loop_proxy: None,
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

    pub fn get_windows() -> WindowMap {
        Self::get_instance().windows.clone()
    }

    pub fn get_ui_sender() -> Option<UiSender> {
        Self::get_instance().ui_sender.clone()
    }

    pub fn exec(&'static mut self){
        let event_loop = EventLoop::<UserEvent>::with_user_event().build().unwrap();
        let proxy = Arc::new(event_loop.create_proxy());
        self.event_loop_proxy = Some(proxy.clone());
        
        let (ui_sender, ui_receiver) = mpsc::unbounded_channel::<UiMessage>();
        self.ui_sender = Some(ui_sender.clone());
        
        let windows = self.windows.clone();
        
        // Use tokio::spawn instead of std::thread::spawn for UI message handling
        self.runtime.spawn(async move {
            Self::handle_ui_loop(windows, ui_receiver).await;
        });
        
        // Use tokio::time::interval instead of std::thread::sleep for cursor blink timer
        let timer_proxy = proxy.clone();
        self.runtime.spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(530));
            loop {
                interval.tick().await;
                // Only send via winit proxy to trigger redraw on main thread
                let _ = timer_proxy.send_event(UserEvent::TimerTick(0));
            }
        });
        
        event_loop.set_control_flow(ControlFlow::Wait);
        event_loop.run_app(self).unwrap();
    }

    async fn handle_ui_loop(windows: WindowMap, mut ui_receiver: UiReceiver) {
        while let Some(msg) = ui_receiver.recv().await {
            Self::handle_ui_message(&windows, msg).await;
        }
    }

    async fn handle_ui_message(windows: &WindowMap, msg: UiMessage) {
        match msg {
            UiMessage::InnerEvent(window_id, event) => {
                Self::handle_inner_event(windows, window_id, event).await;
            }
            UiMessage::RenderRequest(window_id) => {
                let windows_read = windows.read().await;
                if let Some(window) = windows_read.get(&window_id) {
                    let mut win = window.lock().unwrap();
                    win.resize_surface();
                    if let Some(view_id) = win.view_id {
                        let render = win.render.as_mut();
                        WidgetFactory::render_tree_for_view_sync(render, view_id);
                    }
                    win.present();
                }
            }
            UiMessage::RenderDirtyRequest(window_id) => {
                Self::render_dirty_window(windows, window_id).await;
            }
            UiMessage::TimerTick => {
                let windows_read = windows.read().await;
                let window_keys: Vec<u64> = windows_read.keys().copied().collect();
                drop(windows_read);
                
                for window_id in window_keys {
                    let view_id = {
                        let windows_read = windows.read().await;
                        if let Some(window) = windows_read.get(&window_id) {
                            let win = window.lock().unwrap();
                            win.view_id
                        } else {
                            None
                        }
                    };
                    
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            registry.toggle_cursor_blink();
                        }
                    }
                    
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            UiMessage::CloseWindow(window_id) => {
                let mut windows_write = windows.write().await;
                windows_write.remove(&window_id);
            }
            UiMessage::UserInput(input) => {
                warn!("user input: {:?}", input);
            }
        }
    }

    async fn render_dirty_window(windows: &WindowMap, window_id: u64) {
        let windows_read = windows.read().await;
        if let Some(window) = windows_read.get(&window_id) {
            let view_id = {
                let win = window.lock().unwrap();
                win.view_id
            };
            
            if let Some(view_id) = view_id {
                if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                    {
                        let registry = widget_registry.lock().unwrap();
                        if registry.get_dirty_widgets().is_empty() {
                            return;
                        }
                    }
                    
                    {
                        let mut registry = widget_registry.lock().unwrap();
                        let mut win = window.lock().unwrap();
                        registry.update_scroll_offsets(win.render.as_mut());
                        registry.render_dirty_widgets(win.render.as_mut());
                        win.present();
                    }
                    
                    let mut registry = widget_registry.lock().unwrap();
                    registry.clear_dirty();
                }
            }
        }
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

    async fn handle_inner_event(windows: &WindowMap, window_id: u64, event: InnerEvent) {
        match event {
            InnerEvent::MousePressedEvent(_, _mouse, pos) => {
                let mut widget_events: Vec<Event> = Vec::new();
                {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);
                    
                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };
                        
                        if let Some(view_id) = view_id {
                            if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                let mut registry = widget_registry.lock().unwrap();
                                {
                                    let mut win = window.lock().unwrap();
                                    widget_events = registry.handle_mouse_click(pos.x, pos.y, win.render.as_mut());
                                }
                            }
                        }
                        
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
                
                if !widget_events.is_empty() {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);
                    
                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };
                        
                        if let Some(view_id) = view_id {
                            let view_registry = WidgetFactory::get_view_registry();
                            for widget_event in widget_events {
                                view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                            }
                        }
                    }
                }
            }
            InnerEvent::MouseReleaseEvent(_, _mouse, _pos) => {
                let windows_read = windows.read().await;
                let window = windows_read.get(&window_id).cloned();
                drop(windows_read);
                
                if let Some(window) = window {
                    let view_id = {
                        let win = window.lock().unwrap();
                        win.view_id
                    };
                    
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            registry.handle_mouse_release();
                        }
                    }
                    
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            InnerEvent::KeyPressEvent(_, key) => {
                if let Some(text) = key.to_text() {
                    if !text.is_empty() {
                        let is_special_key = matches!(text, "Backspace" | "Delete" | "ArrowLeft" | "ArrowRight" | "Home" | "End" | "Tab" | "Enter" | "Escape");
                        
                        let windows_read = windows.read().await;
                        let window = windows_read.get(&window_id).cloned();
                        drop(windows_read);
                        
                        if let Some(window) = window {
                            let view_id = {
                                let win = window.lock().unwrap();
                                win.view_id
                            };
                            
                            if let Some(view_id) = view_id {
                                if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                    let mut registry = widget_registry.lock().unwrap();
                                    if is_special_key {
                                        registry.handle_key_event(text);
                                    } else {
                                        for c in text.chars() {
                                            if !c.is_control() {
                                                registry.handle_char_input(c);
                                            }
                                        }
                                    }
                                }
                            }
                            
                            Self::render_dirty_window(windows, window_id).await;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn load_ui(&mut self) -> Option<ViewId> {
        if let Some(view) = self.start_view.take() {
            let view_id = self.runtime.block_on(WidgetFactory::register_view_from_box(view));
            warn!("Loading UI from View, view_id: {}", view_id);
            Some(view_id)
        } else {
            let ui_path = PathBuf::from("assets/index.ui");
            
            if ui_path.exists() {
                match UiBuilder::parse_file(&ui_path) {
                    Ok(components) => {
                        warn!("Successfully parsed UI file with {} components", components.len());
                        let layout_results = UiBuilder::locate(&components);
                        let view_id = self.runtime.block_on(
                            WidgetFactory::register_view_with_components("index.ui".to_string(), components, layout_results)
                        );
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
}

#[derive(Debug)]
pub enum UserEvent {
    UserInput(String),
    TimerTick(u32),
    CloseWindow(u64),
}

impl ApplicationHandler<UserEvent> for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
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
        
        let win = Window {
            winit_window: arc_win.clone(),
            surface: Surface::new(&ctx, arc_win.clone()).unwrap(),
            window_attr: WindowAttr::new(),
            render: Box::new(TinySkiaRender::new(800, 600)),
            root: LayoutNode::None,
            view_id: self.view_id,
        };
        
        let window_id: u64 = arc_win.id().into();
        let win = Arc::new(std::sync::Mutex::new(win));
        
        {
            let mut win_guard = win.lock().unwrap();
            win_guard.draw();
        }
        
        if let Some(sender) = &self.ui_sender {
            let _ = sender.send(UiMessage::RenderRequest(window_id));
        }
        
        self.runtime.block_on(async {
            let mut windows = self.windows.write().await;
            windows.insert(window_id, win);
        });
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::UserInput(input) => {
                if let Some(sender) = &self.ui_sender {
                    let _ = sender.send(UiMessage::UserInput(input));
                }
            }
            UserEvent::TimerTick(_tick_time) => {
                // Handle cursor blink directly on main thread to avoid double-toggle issue
                let window_keys: Vec<u64> = {
                    let windows = self.windows.blocking_read();
                    windows.keys().copied().collect()
                };
                
                for window_id in window_keys {
                    let view_id = {
                        let windows = self.windows.blocking_read();
                        if let Some(window) = windows.get(&window_id) {
                            let win = window.lock().unwrap();
                            win.view_id
                        } else {
                            None
                        }
                    };
                    
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            registry.toggle_cursor_blink();
                        }
                    }
                    
                    self.render_dirty_window_sync(window_id);
                }
            }
            UserEvent::CloseWindow(window_id) => {
                if let Some(sender) = &self.ui_sender {
                    let _ = sender.send(UiMessage::CloseWindow(window_id));
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                warn!("The close button was pressed; stopping");
                let window_id: u64 = window_id.into();
                self.runtime.block_on(async {
                    let mut windows = self.windows.write().await;
                    windows.remove(&window_id);
                });
                if self.runtime.block_on(async {
                    let windows = self.windows.read().await;
                    windows.is_empty()
                }) {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                let window_id: u64 = window_id.into();
                self.runtime.block_on(async {
                    let windows = self.windows.read().await;
                    if let Some(window) = windows.get(&window_id) {
                        let mut win = window.lock().unwrap();
                        win.draw();
                    }
                });
            }
            WindowEvent::CursorMoved { device_id: _, position } => {
                let pos = Pos::new(position.x as f32, position.y as f32);
                self.last_mouse_pos = Some(pos.clone());
                if let Some(sender) = &self.ui_sender {
                    let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseMoveEvent(window_id.into(), pos)));
                }
            }
            WindowEvent::MouseInput { device_id: _, state, button } => {
                let mut mouse = Mouse::Other;
                match button {
                    MouseButton::Left => { mouse = Mouse::Left; }
                    MouseButton::Middle => { mouse = Mouse::Middle; }
                    MouseButton::Right => { mouse = Mouse::Right; }
                    MouseButton::Forward => { mouse = Mouse::Forward; }
                    MouseButton::Back => { mouse = Mouse::Back; }
                    _ => {}
                }
                let pos = self.last_mouse_pos.clone().unwrap_or(Pos::new(0.0, 0.0));
                if let Some(sender) = &self.ui_sender {
                    match state {
                        ElementState::Pressed => {
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MousePressedEvent(window_id.into(), mouse, pos.clone())));
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseClickEvent(window_id.into(), mouse, pos.clone())));
                            if self.last_mouse_time.is_some() && self.last_mouse_time.unwrap() - time_util::get_current_time_millis() < 300 {
                                let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseDbClickEvent(window_id.into(), mouse, pos)));
                            }
                        }
                        ElementState::Released => {
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseReleaseEvent(window_id.into(), mouse, pos)));
                        }
                    }
                }
            }
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                if event.state == ElementState::Pressed {
                    if let Some(sender) = &self.ui_sender {
                        let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::KeyPressEvent(window_id.into(), event.logical_key)));
                    }
                }
            }
            WindowEvent::Ime(ime_event) => {
                match ime_event {
                    Ime::Commit(text) => {
                        let window_id: u64 = window_id.into();
                        let windows = self.windows.blocking_read();
                        if let Some(window) = windows.get(&window_id) {
                            {
                                let mut win = window.lock().unwrap();
                                if let Some(view_id) = win.view_id {
                                    if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                        let mut registry = widget_registry.lock().unwrap();
                                        registry.handle_ime_commit(&text);
                                    }
                                }
                            }
                            drop(windows);
                            self.render_dirty_window_sync(window_id);
                        }
                    }
                    Ime::Preedit(text, _cursor) => {
                        let window_id: u64 = window_id.into();
                        let windows = self.windows.blocking_read();
                        if let Some(window) = windows.get(&window_id) {
                            {
                                let mut win = window.lock().unwrap();
                                if let Some(view_id) = win.view_id {
                                    if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                        let mut registry = widget_registry.lock().unwrap();
                                        registry.handle_ime_preedit(if text.is_empty() { None } else { Some(text.clone()) });
                                    }
                                }
                            }
                            drop(windows);
                            self.render_dirty_window_sync(window_id);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
    }
}

impl Application {
    fn render_dirty_window_sync(&self, window_id: u64) {
        let windows = self.windows.blocking_read();
        if let Some(window) = windows.get(&window_id) {
            let view_id = {
                let win = window.lock().unwrap();
                win.view_id
            };

            if let Some(view_id) = view_id {
                if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                    {
                        let registry = widget_registry.lock().unwrap();
                        if registry.get_dirty_widgets().is_empty() {
                            return;
                        }
                    }

                    {
                        let mut registry = widget_registry.lock().unwrap();
                        let mut win = window.lock().unwrap();
                        registry.update_scroll_offsets(win.render.as_mut());
                        registry.render_dirty_widgets(win.render.as_mut());
                        win.present();
                    }

                    let mut registry = widget_registry.lock().unwrap();
                    registry.clear_dirty();
                }
            }
        }
    }
}
