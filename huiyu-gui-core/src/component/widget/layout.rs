use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::radius::Radius;
use huiyu_gui_ui::style::unit::Unit;

use crate::component::widget::Widget;

pub enum LayoutType {
    VLayout,
    HLayout,
    BoxLayout,
}

pub struct Layout {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub layout_type: LayoutType,
    pub background: Option<Color>,
    pub border_width: Option<f32>,
    pub border_color: Option<Color>,
    pub border_radius: Option<f32>,
}

impl Layout {
    pub fn new(layout_type: LayoutType, x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            layout_type,
            background: None,
            border_width: None,
            border_color: None,
            border_radius: None,
        }
    }

    pub fn set_background(&mut self, color: Color) {
        self.background = Some(color);
    }

    pub fn set_border(&mut self, width: f32, color: Color) {
        self.border_width = Some(width);
        self.border_color = Some(color);
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = Some(radius);
    }
}

impl Widget for Layout {
    fn render(&self, render: &mut dyn Render) {
        let radius = self.border_radius.unwrap_or(0.0).min(self.width.min(self.height) / 2.0);
        
        if let Some(bg_color) = self.background {
            let draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            } else {
                let rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            }
        }

        if let (Some(width), Some(color)) = (self.border_width, self.border_color) {
            if radius > 0.0 {
                let rounded_radius = Radius::new_with_same(Unit::Px(radius as i32));
                let rect = Rectangle::new_with_radius(self.x as i32, self.y as i32, self.width as i32, self.height as i32, rounded_radius);
                let draw_attr = DrawAttr::new()
                    .stroke_attr(StrokeAttr::new().line_width(width as u32).color_style(ColorStyle::Color(color)));
                render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
            } else {
                let draw_attr = DrawAttr::new()
                    .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)));

                let top = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, width as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(top, draw_attr.clone())));

                let bottom = Rectangle::new(self.x as i32, (self.y + self.height - width) as i32, self.width as i32, width as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(bottom, draw_attr.clone())));

                let left = Rectangle::new(self.x as i32, self.y as i32, width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(left, draw_attr.clone())));

                let right = Rectangle::new((self.x + self.width - width) as i32, self.y as i32, width as i32, self.height as i32);
                render.draw_shape(Shape::Rectangle(ShapeAttr(right, draw_attr)));
            }
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
