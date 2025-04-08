use std::rc::Rc;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;

pub struct Window{
    pub winit_window: Rc<WinitWindow>,
    pub surface: Surface<Rc<WinitWindow>,Rc<WinitWindow>>,
    pub title: String,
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