use crate::attr::DrawAttr;
use crate::basic_shape::arc::Arc;
use crate::basic_shape::circle::Circle;
use crate::basic_shape::ellipse::{Ellipse, EllipseA};
use crate::basic_shape::image_data::ImageData;
use crate::basic_shape::line::Line;
use crate::basic_shape::polygon::Polygon;
use crate::basic_shape::polyline::Polyline;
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
    Polyline(ShapeAttr<Polyline>),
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
            Shape::Polyline(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Polyline(attr) }
            Shape::Sector(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Sector(attr) }
            Shape::Text(mut attr) => { attr.1.clip_mask = Some(clip); Shape::Text(attr) }
            Shape::Image(mut img) => { img.clip = Some(clip); Shape::Image(img) }
        }
    }

    /// 将形状几何沿 (dx, dy)（逻辑像素）平移，返回新的 Shape。
    /// 用于 Canvas 在 ScrollView 中滚动时，让已烘焙的绘制内容随画布整体位移，
    /// 避免其停留在绝对坐标而与背景/边框错位、溢出到相邻区域。
    pub fn translate(self, dx: f32, dy: f32) -> Self {
        // 整数坐标形状共用的取整偏移（Point/Rectangle/Text 等几何为 i32）
        let (ix, iy) = (dx.round() as i32, dy.round() as i32);
        match self {
            Shape::Arc(mut a) => { a.0.center.x += ix; a.0.center.y += iy; Shape::Arc(a) }
            Shape::Ellipse(mut a) => { a.0.center.x += ix; a.0.center.y += iy; Shape::Ellipse(a) }
            Shape::EllipseA(mut a) => { a.0.x += ix; a.0.y += iy; Shape::EllipseA(a) }
            Shape::Line(mut a) => {
                a.0.p1.x += ix; a.0.p1.y += iy;
                a.0.p2.x += ix; a.0.p2.y += iy;
                Shape::Line(a)
            }
            Shape::Rectangle(mut a) => { a.0.x += ix; a.0.y += iy; Shape::Rectangle(a) }
            Shape::Triangle(mut a) => {
                a.0.p1.x += ix; a.0.p1.y += iy;
                a.0.p2.x += ix; a.0.p2.y += iy;
                a.0.p3.x += ix; a.0.p3.y += iy;
                Shape::Triangle(a)
            }
            Shape::Circle(mut a) => { a.0.center_x += dx; a.0.center_y += dy; Shape::Circle(a) }
            Shape::Polygon(mut a) => {
                for p in a.0.points.iter_mut() { p.x += ix; p.y += iy; }
                Shape::Polygon(a)
            }
            Shape::Polyline(mut a) => {
                for sub in a.0.subpaths.iter_mut() {
                    for p in sub.iter_mut() { p.x += ix; p.y += iy; }
                }
                Shape::Polyline(a)
            }
            Shape::Sector(mut a) => { a.0.center.x += ix; a.0.center.y += iy; Shape::Sector(a) }
            Shape::Text(mut a) => { a.0.x += ix; a.0.y += iy; Shape::Text(a) }
            Shape::Image(mut img) => { img.dst_x += dx; img.dst_y += dy; Shape::Image(img) }
        }
    }
}

/// 形状属性包装器，将具体几何数据与绘制属性组合在一起
#[derive(Clone)]
pub struct ShapeAttr<T>(pub T, pub DrawAttr);

