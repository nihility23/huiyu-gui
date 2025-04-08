use std::num::NonZeroU32;
use std::rc::Rc;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use render::render::renderer::Renderer;

pub struct Window{
    pub winit_window: Rc<WinitWindow>,
    pub surface: Surface<Rc<WinitWindow>,Rc<WinitWindow>>,
    pub title: String,
    pub renderer: Box<dyn Renderer>,
}
impl Window{
    // pub fn new_with_size(width : i32, height: i32) -> Self{
    //     Self{
    //         winit_window:None,
    //         title:String::new(),
    //         surface:
    //
    //     }
    // }

    pub fn draw(&mut self){
        let (width, height) = {
            let size = self.winit_window.inner_size();
            (size.width, size.height)
        };
        self.surface
            .resize(
                NonZeroU32::new(width).unwrap(),
                NonZeroU32::new(height).unwrap(),
            )
            .unwrap();

        let mut buffer = self.surface.buffer_mut().unwrap();
        // 可能是方法把所有权拿走，但是这种写法cast_slice_mut方法也会获得所有权啊
        // let mut pixmap_mut = softbuffer_to_pixmap_mut (&mut buffer, width, height);
        // let mut pixmap_mut = tiny_skia::PixmapMut::from_bytes(
        //     bytemuck::cast_slice_mut(&mut buffer),
        //     width,
        //     height,
        // ).unwrap();
    }

    pub fn get_id(&self) -> u64{
        self.winit_window.id().into()
    }

    pub fn with_title(mut self, title: &str) -> Self{
        self.title = title.to_string();
        self
    }

    pub fn with_pos(mut self, x : i32, y : i32) -> Self{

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
}