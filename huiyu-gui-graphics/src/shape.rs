use crate::attr::DrawAttr;
use crate::basic_shape::arc::Arc;
use crate::basic_shape::circle::Circle;
use crate::basic_shape::ellipse::{Ellipse, EllipseA};
use crate::basic_shape::image_data::ImageData;
use crate::basic_shape::line::Line;
use crate::basic_shape::polygon::Polygon;
use crate::basic_shape::rectangle::Rectangle;
use crate::basic_shape::sector::Sector;
use crate::basic_shape::triangle::Triangle;
use crate::basic_shape::text::Text;
use crate::rect::Rect;

#[derive(Clone)]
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
    Image(ImageData),
}

impl Shape {
    /// 设置裁剪区域，返回新的 Shape（用于缓冲式渲染时烘焙 clip）
    pub fn with_clip(self, clip: Rect) -> Self {
        match self {
            Shape::Arc(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Arc(attr) }
            Shape::Ellipse(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Ellipse(attr) }
            Shape::EllipseA(mut attr) => { attr.1.clip_mask = Some(clip); Shape::EllipseA(attr) }
            Shape::Line(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Line(attr) }
            Shape::Rectangle(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Rectangle(attr) }
            Shape::Triangle(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Triangle(attr) }
            Shape::Circle(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Circle(attr) }
            Shape::Polygon(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Polygon(attr) }
            Shape::Sector(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Sector(attr) }
            Shape::Text(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Text(attr) }
            Shape::Image(mut img) => { img.clip = Some(clip); Shape::Image(img) }
        }
    }
}

/// 形状属性包装器，将具体几何数据与绘制属性组合在一起
#[derive(Clone)]
pub struct ShapeAttr<T>(pub T, pub DrawAttr);

