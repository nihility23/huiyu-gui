use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Instant;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use huiyu_gui_graphics::render::Render;
use crate::component::layout::layout_base::LayoutNode;
use crate::ui::{WidgetFactory, ViewId};
use huiyu_gui_ui::tree::locate::WindowConfig;

type WindowItem = Arc<WinitWindow>;

pub struct WindowAttr{
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub resizable: bool,
    pub minimizable: bool,
    pub maximizable: bool,
    pub closeable: bool,
    pub decorations: bool,
    pub transparent: bool,
    pub always_on_top: bool,
    pub maximized: bool,
    pub visible: bool,
    pub fullscreen: bool,
    pub focused: bool,
}

impl WindowAttr{
    pub fn new()->Self{
        Self{
            title:String::new(),
            width:800,
            height:600,
            x: -1,
            y: -1,
            min_width:0,
            min_height:0,
            max_width:0,
            max_height:0,
            resizable: true,
            minimizable: true,
            maximizable: true,
            closeable: true,
            decorations: true,
            transparent: false,
            always_on_top: false,
            maximized: false,
            visible: true,
            fullscreen: false,
            focused: true,
        }
    }
    
    pub fn from_window_config(config: &WindowConfig) -> Self {
        Self {
            title: config.title.clone(),
            width: config.width,
            height: config.height,
            x: config.x,
            y: config.y,
            min_width: config.min_width,
            min_height: config.min_height,
            max_width: config.max_width,
            max_height: config.max_height,
            resizable: config.resizable,
            minimizable: config.minimizable,
            maximizable: config.maximizable,
            closeable: config.closeable,
            decorations: config.decorations,
            transparent: config.transparent,
            always_on_top: config.always_on_top,
            maximized: config.maximized,
            visible: config.visible,
            fullscreen: config.fullscreen,
            focused: config.focused,
        }
    }
}


pub struct Window{
    pub winit_window: WindowItem,
    pub surface: Surface<WindowItem,WindowItem>,
    pub render: Box<dyn Render>,
    pub root : LayoutNode,
    pub window_attr: WindowAttr,
    pub view_id: Option<ViewId>,
    pub scale_factor: f32,
}

impl Window {
    pub fn get_dpi(&self) -> crate::common::dpi::Dpi {
        crate::common::dpi::Dpi::from_window(&self.winit_window)
    }
    
    pub fn get_dpi_value(&self) -> f32 {
        self.scale_factor
    }
    
    pub fn get_scale_factor(&self) -> f32 {
        self.scale_factor
    }
    
    pub fn get_size(&self) -> (u32, u32) {
        let logical_size = self.winit_window.inner_size().to_logical::<f32>(self.winit_window.scale_factor());
        (logical_size.width as u32, logical_size.height as u32)
    }

    pub fn draw(&mut self){
        self.resize_surface();
        if let Some(view_id) = self.view_id {
            WidgetFactory::render_tree_for_view_sync(self.render.as_mut(), view_id);
        }
        self.present();
    }

    pub fn present(&mut self){
        let start_time = Instant::now();
        let mut buffer = self.surface.buffer_mut().unwrap();
        tracing::debug!("Buffer size: {}", buffer.len());
        self.render.render_to_buffer(buffer.as_mut());
        buffer.present().unwrap();
        let end_time = start_time.elapsed();
        tracing::debug!("present cost {:.3} us", end_time.as_micros() as f64);
    }

    pub fn resize_surface(&mut self){
        let physical_size = self.winit_window.inner_size();
        let width = physical_size.width;
        let height = physical_size.height;
        
        self.surface
            .resize(
                NonZeroU32::new(width).unwrap(),
                NonZeroU32::new(height).unwrap(),
            )
            .unwrap();
        self.render.resize(width, height);
        self.render.set_scale_factor(self.scale_factor);
        self.render.clear();
    }

    pub fn draw_shape(&mut self, shape: huiyu_gui_graphics::shape::Shape) {
        self.render.draw_shape(shape);
    }

    pub fn get_id(&self) -> u64{
        self.winit_window.id().into()
    }

    pub fn with_title(mut self, title: &str) -> Self{
        self.window_attr.title = title.to_string();
        self
    }
}
