use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Instant;
use softbuffer::Surface;
use winit::window::Window as WinitWindow;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::point::Point;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::sector::Sector;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::render::{Render, Renderer};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;
use crate::component::layout::layout_base::LayoutNode;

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
    pub renderer: Box<dyn Renderer<Item = WindowItem>>,
    pub render: Box<dyn Render>,
    pub root : LayoutNode,
    pub window_attr: WindowAttr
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
        self.renderer.resize(width, height);
        self.render.resize(width, height);
        
        let sector = Sector::new(Point::new(300,200),50,0.0,90.0);
        let circle = Circle::new(Point::new(100,200),20);
        let rect = Rectangle::new_with_radius(400,400,400,200, Radius::new(Unit::Px(10.into()),Unit::Px(10.into()),Unit::Px(10.into()),Unit::Px(10.into())));
        let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255,0,0))));
        let draw_attr1 = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255,0,0))));
        let draw_attr2 = DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255,255,120)))).stroke_attr(StrokeAttr::new().line_width(3).color_style(ColorStyle::Color(Color::rgb(255,0,255))));

        self.render.draw_shape(Shape::Sector(ShapeAttr(sector, draw_attr)));
        self.render.draw_shape(Shape::Circle(ShapeAttr(circle, draw_attr1)));
        self.render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr2)));
        
        let start_time = Instant::now();
        self.renderer.render(self.surface.buffer_mut().unwrap());
        let end_time = start_time.elapsed();
        println!("render cost {:.3} us", end_time.as_micros() as f64);
    }

    pub fn draw_shape(&mut self, shape: Shape) {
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