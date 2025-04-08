use std::rc::Weak;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use crate::app::app::Application;

#[derive(Debug)]
pub struct Window{
    winit_window: Option<WinitWindow>,
    // pub surface: Surface<>,
    title: String,
}

impl Window{
    pub fn new_with_size(width : i32, height: i32) -> Self{
        Self{
            winit_window:None,
            title:String::new(),
        }
    }

    pub fn get_id(&self) -> u64{
        self.winit_window.as_ref().unwrap().id().into()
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