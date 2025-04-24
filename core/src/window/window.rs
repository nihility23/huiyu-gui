use std::num::NonZeroU32;
use std::rc::Rc;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use graphics::attr::{DrawAttr, FillAttr};
use graphics::basic_shape::circle::Circle;
use graphics::basic_shape::point::Point;
use graphics::basic_shape::sector::Sector;
use graphics::shape::{Shape, ShapeAttr};
use graphics::style::color::Color;
use graphics::style::color_style::ColorStyle;
use render::render::renderer::Renderer;

pub struct Window{
    pub winit_window: Rc<WinitWindow>,
    pub surface: Surface<Rc<WinitWindow>,Rc<WinitWindow>>,
    pub title: String,
    pub renderer: Box<dyn Renderer>,
}
impl Window{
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

        let buffer = self.surface.buffer_mut().unwrap();
        let sector = Sector::new(Point::new(300,200),50,0.0,90.0);
        let circle = Circle::new(Point::new(100,200),20);
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255,0,0))));
        let draw_attr1 = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255,0,0))));
        self.renderer.draw_shape(Shape::Sector(ShapeAttr(sector, draw_attr)));
        self.renderer.draw_shape(Shape::Circle(ShapeAttr(circle, draw_attr1)));
        self.renderer.render(buffer);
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