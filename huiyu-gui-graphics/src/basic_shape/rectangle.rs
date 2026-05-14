use huiyu_gui_ui::style::radius::Radius;
use crate::attr::DrawAttr;

pub struct Rectangle{
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub radius: Option<Radius>,
}
pub struct RectangleShape{
    pub rectangle: Rectangle,
    pub draw_attr: DrawAttr
}

impl RectangleShape{
    pub fn new(rectangle: Rectangle, draw_attr: DrawAttr) -> RectangleShape{
        RectangleShape{
            rectangle,
            draw_attr
        }
    }

    pub fn rectangle(mut self, rectangle: Rectangle) -> Self{
        self.rectangle = rectangle;
        self
    }

    pub fn draw_attr(mut self, draw_attr: DrawAttr) -> Self{
        self.draw_attr = draw_attr;
        self
    }
}

impl Rectangle {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Rectangle{
        Rectangle{
            x,
            y,
            width,
            height,
            radius: None
        }
    }

    pub fn new_with_radius(x: i32, y: i32, width: i32, height: i32, radius: Radius) -> Rectangle{
        Rectangle{
            x,
            y,
            width,
            height,
            radius: Some(radius),
        }
    }

    pub fn x(mut self, x: i32) -> Self{
        self.x = x;
        self
    }
    pub fn y(mut self, y: i32) -> Self{
        self.y = y;
        self
    }
    pub fn width(mut self, width: i32) -> Self{
        self.width = width;
        self
    }
    pub fn height(mut self, height: i32) -> Self{
        self.height = height;
        self
    }
    pub fn radius(mut self, radius: Radius) -> Self{
        self.radius = Some(radius);
        self
    }

}