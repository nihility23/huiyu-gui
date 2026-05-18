use crate::attr::DrawAttr;
use crate::basic_shape::arc::Arc;
use crate::basic_shape::circle::Circle;
use crate::basic_shape::ellipse::{Ellipse, EllipseA};
use crate::basic_shape::line::Line;
use crate::basic_shape::polygon::Polygon;
use crate::basic_shape::rectangle::Rectangle;
use crate::basic_shape::sector::Sector;
use crate::basic_shape::triangle::Triangle;
use crate::basic_shape::text::Text;

pub enum Shape{
    Arc(ShapeAttr<Arc>),
    Ellipse(ShapeAttr<Ellipse>),
    EllipseA(ShapeAttr<EllipseA>),
    Line(ShapeAttr<Line>),
    Rectangle(ShapeAttr<Rectangle>),
    Triangle(ShapeAttr<Triangle>),
    Circle(ShapeAttr<Circle>),
    Polygon(ShapeAttr<Polygon>),
    Sector(ShapeAttr<Sector>),
    Text(ShapeAttr<Text>),
}

pub struct ShapeAttr<T>(pub T, pub DrawAttr);

