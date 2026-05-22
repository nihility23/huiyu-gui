use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Instant;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use huiyu_gui_graphics::render::Render;
use crate::component::layout::layout_base::LayoutNode;
use huiyu_gui_ui::tree::tokenizer::Component;
use huiyu_gui_ui::tree::locate::LayoutResult;
use crate::ui::WidgetFactory;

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
    pub components: Vec<Component>,
    pub layout_results: Vec<LayoutResult>,
}

impl Window{
    pub fn draw(&mut self){
        let (width, height) = {
            let size = self.winit_window.inner_size();
            (size.width, size.height)
        };
        tracing::debug!("Window size: {}x{}", width, height);
        
        self.surface
            .resize(
                NonZeroU32::new(width).unwrap(),
                NonZeroU32::new(height).unwrap(),
            )
            .unwrap();
        self.render.resize(width, height);
        self.render.clear();

        WidgetFactory::render_tree(self.render.as_mut(), &self.components, &self.layout_results);
        
        let start_time = Instant::now();
        let mut buffer = self.surface.buffer_mut().unwrap();
        tracing::debug!("Buffer size: {}", buffer.len());
        self.render.render_to_buffer(buffer.as_mut());
        buffer.present().unwrap();
        let end_time = start_time.elapsed();
        tracing::debug!("render cost {:.3} us", end_time.as_micros() as f64);
        
        if let Some(tiny_skia_render) = self.render.as_any().downcast_ref::<huiyu_gui_render_tiny_skia::render::tiny_skia_render::TinySkiaRender>() {
            tiny_skia_render.save_pixmap();
        }
    }

    pub fn draw_dirty(&mut self) {
        let registry = WidgetFactory::get_registry();
        if let Ok(reg) = registry.lock() {
            if reg.get_dirty_widgets().is_empty() {
                return;
            }
        }

        {
            let registry = WidgetFactory::get_registry();
            if let Ok(reg) = registry.lock() {
                reg.update_scroll_offsets(self.render.as_mut());
            }
        }

        {
            let registry = WidgetFactory::get_registry();
            if let Ok(reg) = registry.lock() {
                reg.render_dirty_widgets(self.render.as_mut());
            }
        }

        let start_time = Instant::now();
        let mut buffer = self.surface.buffer_mut().unwrap();
        self.render.render_to_buffer(buffer.as_mut());
        buffer.present().unwrap();
        let end_time = start_time.elapsed();
        tracing::debug!("dirty render cost {:.3} us", end_time.as_micros() as f64);

        if let Some(tiny_skia_render) = self.render.as_any().downcast_ref::<huiyu_gui_render_tiny_skia::render::tiny_skia_render::TinySkiaRender>() {
            tiny_skia_render.save_pixmap();
        }

        {
            let registry = WidgetFactory::get_registry();
            if let Ok(mut reg) = registry.lock() {
                reg.clear_dirty();
            }
        }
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

    pub fn with_pos(self, _x : i32, _y : i32) -> Self{
        self
    }

    pub fn show_center(&self){
    }

    pub fn show_maximized(&self){

    }

    pub fn show_full_screen(&self){

    }

    pub fn get_width(&self) -> i32{
        0
    }
    pub fn get_height(&self) -> i32{
        0
    }


    pub fn show(&self){

    }

    pub fn get_dpi(&self) -> f64{
        self.winit_window.scale_factor()*96.0
    }
}
