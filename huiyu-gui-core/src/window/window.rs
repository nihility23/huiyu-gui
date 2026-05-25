use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Instant;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use huiyu_gui_graphics::render::Render;
use crate::component::layout::layout_base::LayoutNode;
use crate::ui::{WidgetFactory, ViewId};

type WindowItem = Arc<WinitWindow>;

pub struct WindowAttr{
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub min_width: u32,
    pub min_height: u32,
    pub max_width: u32,
    pub max_height: u32,
}

impl WindowAttr{
    pub fn new()->Self{
        Self{
            title:String::new(),
            width:0,
            height:0,
            min_width:0,
            min_height:0,
            max_width:0,
            max_height:0,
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
}

impl Window {
    pub fn get_dpi(&self)->f32{
        self.winit_window.scale_factor() as f32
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
        
        if let Some(tiny_skia_render) = self.render.as_any().downcast_ref::<huiyu_gui_render_tiny_skia::render::tiny_skia_render::TinySkiaRender>() {
            tiny_skia_render.save_pixmap();
        }
    }

    pub fn resize_surface(&mut self){
        let width = self.winit_window.inner_size().width;
        let height = self.winit_window.inner_size().height;
        
        self.surface
            .resize(
                NonZeroU32::new(width).unwrap(),
                NonZeroU32::new(height).unwrap(),
            )
            .unwrap();
        self.render.resize(width, height);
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
