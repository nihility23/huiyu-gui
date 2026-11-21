use crate::attr::DrawAttr;
use crate::basic_shape::arc::Arc;
use crate::basic_shape::circle::Circle;
use crate::basic_shape::ellipse::{Ellipse, EllipseA};
use crate::basic_shape::image_data::ImageData;
use crate::basic_shape::line::Line;
use crate::basic_shape::polygon::Polygon;
use crate::basic_shape::point::Point;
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
    /// 设置裁剪区域，返回新的 Shape（用于缓冲式渲染时烘焙 clip）。
    /// 若 shape 自身已携带 clip_mask（如 TextArea 设置的内容盒裁剪），则取两者交集，
    /// 确保组件内部裁剪不会被父容器 clip 覆盖而失效。
    pub fn with_clip(self, clip: Rect) -> Self {
        /// 计算两个 Rect 的交集；若任一为 None 则返回另一个。
        fn intersect(existing: &Option<Rect>, new_clip: &Rect) -> Rect {
            match existing {
                Some(e) => {
                    let x1 = e.get_x().max(new_clip.get_x());
                    let y1 = e.get_y().max(new_clip.get_y());
                    let x2 = (e.get_x() + e.get_width()).min(new_clip.get_x() + new_clip.get_width());
                    let y2 = (e.get_y() + e.get_height()).min(new_clip.get_y() + new_clip.get_height());
                    Rect::new(x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0))
                }
                None => new_clip.clone(),
            }
        }
        match self {
            Shape::Arc(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Arc(attr) }
            Shape::Ellipse(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Ellipse(attr) }
            Shape::EllipseA(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::EllipseA(attr) }
            Shape::Line(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Line(attr) }
            Shape::Rectangle(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Rectangle(attr) }
            Shape::Triangle(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Triangle(attr) }
            Shape::Circle(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Circle(attr) }
            Shape::Polygon(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Polygon(attr) }
            Shape::Polyline(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Polyline(attr) }
            Shape::Sector(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Sector(attr) }
            Shape::Text(mut attr) => { let c = intersect(&attr.1.clip_mask, &clip); attr.1.clip_mask = Some(c); Shape::Text(attr) }
            Shape::Image(mut img) => { let c = intersect(&img.clip, &clip); img.clip = Some(c); Shape::Image(img) }
        }
    }

    /// M29·G6（`opacity` 接线）：把整体透明度（0-255）烘焙进图元，返回新的 Shape。
    ///
    /// **为什么必须在此烘焙**：形态与调用位都和 [`with_clip`](Self::with_clip) 一致——两个 CPU 后端
    /// （tiny-skia / vello_cpu）都是「先收集 Shape、flush 时才成图」，届时渲染层的 alpha 栈早已
    /// pop 回，只在 paint 构造时读栈会读到 255。wgpu 是即时分派，同一处烘焙同样成立。
    ///
    /// 实现是把 alpha **折算进色标本身**（填充/描边的 `ColorStyle`；`Image` 另有独立系数），
    /// 故三家后端的取色路径无需感知 opacity 即自然生效，13 处测试 mock 亦无需改动。
    /// `alpha == 255` 时直接原样返回（零克隆、零取色改动），故可无条件调用。
    pub fn with_alpha(self, alpha: u8) -> Self {
        if alpha == 255 {
            return self;
        }
        match self {
            Shape::Arc(mut attr) => { attr.1.mul_alpha(alpha); Shape::Arc(attr) }
            Shape::Ellipse(mut attr) => { attr.1.mul_alpha(alpha); Shape::Ellipse(attr) }
            Shape::EllipseA(mut attr) => { attr.1.mul_alpha(alpha); Shape::EllipseA(attr) }
            Shape::Line(mut attr) => { attr.1.mul_alpha(alpha); Shape::Line(attr) }
            Shape::Rectangle(mut attr) => { attr.1.mul_alpha(alpha); Shape::Rectangle(attr) }
            Shape::Triangle(mut attr) => { attr.1.mul_alpha(alpha); Shape::Triangle(attr) }
            Shape::Circle(mut attr) => { attr.1.mul_alpha(alpha); Shape::Circle(attr) }
            Shape::Polygon(mut attr) => { attr.1.mul_alpha(alpha); Shape::Polygon(attr) }
            Shape::Polyline(mut attr) => { attr.1.mul_alpha(alpha); Shape::Polyline(attr) }
            Shape::Sector(mut attr) => { attr.1.mul_alpha(alpha); Shape::Sector(attr) }
            Shape::Text(mut attr) => { attr.1.mul_alpha(alpha); Shape::Text(attr) }
            Shape::Image(img) => Shape::Image(img.with_alpha(alpha)),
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

    /// 计算形状的**保守**轴对齐包围盒 `[min_x, min_y, max_x, max_y]`（已含 [`translate`] 平移后的位置）。
    ///
    /// 供 `Canvas::render` 做逐图元裁剪剔除（truncate_shapes）：包围盒整体落在裁剪区之外的图元可安全跳过，
    /// 无需进入后端绘制路径。返回 `None` 表示无法廉价给出可靠上界——包括文本（未测量宽高）与烘焙了
    /// 非单位变换矩阵（旋转/缩放会改变几何外沿）的形状——调用方据此**一律绘制**，确保绝不误裁可见内容。
    pub fn bounding_box(&self) -> Option<[f32; 4]> {
        // 描边外扩量：几何包围盒按线宽向四周外扩（含 1px 安全余量），避免边缘描边被误剔除。
        let stroke_pad = |t: &DrawAttr| -> f32 {
            t.stroke_attr.as_ref().map(|s| s.line_width as f32).unwrap_or(0.0).max(1.0) * 0.5 + 1.0
        };
        match self {
            Shape::Arc(a) => {
                if a.1.transform.is_some() { return None; }
                let (r, p) = (a.0.radius as f32, stroke_pad(&a.1));
                let (cx, cy) = (a.0.center.x as f32, a.0.center.y as f32);
                Some([cx - r - p, cy - r - p, cx + r + p, cy + r + p])
            }
            Shape::Circle(a) => {
                if a.1.transform.is_some() { return None; }
                let (r, p) = (a.0.radius, stroke_pad(&a.1));
                let (cx, cy) = (a.0.center_x, a.0.center_y);
                Some([cx - r - p, cy - r - p, cx + r + p, cy + r + p])
            }
            Shape::Ellipse(a) => {
                if a.1.transform.is_some() { return None; }
                let (r, p) = (a.0.radius_a.max(a.0.radius_b), stroke_pad(&a.1));
                let (cx, cy) = (a.0.center.x as f32, a.0.center.y as f32);
                Some([cx - r - p, cy - r - p, cx + r + p, cy + r + p])
            }
            Shape::EllipseA(a) => {
                if a.1.transform.is_some() { return None; }
                let p = stroke_pad(&a.1);
                let (x, y, w, h) = (a.0.x as f32, a.0.y as f32, a.0.width as f32, a.0.height as f32);
                Some([x - p, y - p, x + w + p, y + h + p])
            }
            Shape::Line(a) => {
                if a.1.transform.is_some() { return None; }
                let hw = a.0.width.max(1.0) * 0.5 + 1.0;
                let (x1, y1) = (a.0.p1.x as f32, a.0.p1.y as f32);
                let (x2, y2) = (a.0.p2.x as f32, a.0.p2.y as f32);
                Some([x1.min(x2) - hw, y1.min(y2) - hw, x1.max(x2) + hw, y1.max(y2) + hw])
            }
            Shape::Rectangle(a) => {
                if a.1.transform.is_some() { return None; }
                let p = stroke_pad(&a.1);
                let (x, y, w, h) = (a.0.x as f32, a.0.y as f32, a.0.width as f32, a.0.height as f32);
                Some([x - p, y - p, x + w + p, y + h + p])
            }
            Shape::Triangle(a) => {
                if a.1.transform.is_some() { return None; }
                let pts = [&a.0.p1, &a.0.p2, &a.0.p3];
                points_bbox(&pts, stroke_pad(&a.1))
            }
            Shape::Polygon(a) => {
                if a.1.transform.is_some() || a.0.points.is_empty() { return None; }
                let pts: Vec<&Point> = a.0.points.iter().collect();
                points_bbox(&pts, stroke_pad(&a.1))
            }
            Shape::Polyline(a) => {
                if a.1.transform.is_some() { return None; }
                let mut pts: Vec<&Point> = Vec::new();
                for sub in &a.0.subpaths { for p in sub { pts.push(p); } }
                if pts.is_empty() { return None; }
                points_bbox(&pts, stroke_pad(&a.1))
            }
            Shape::Sector(a) => {
                if a.1.transform.is_some() { return None; }
                let (r, p) = (a.0.radius as f32, stroke_pad(&a.1));
                let (cx, cy) = (a.0.center.x as f32, a.0.center.y as f32);
                Some([cx - r - p, cy - r - p, cx + r + p, cy + r + p])
            }
            // 文本宽高未经测量，保守：永不剔除。
            Shape::Text(_) => None,
            Shape::Image(img) => Some([img.dst_x, img.dst_y, img.dst_x + img.dst_w, img.dst_y + img.dst_h]),
        }
    }
}

/// 一组点的轴对齐包围盒（外扩 `pad`）；点集为空由调用方先行拦截。
fn points_bbox(pts: &[&Point], pad: f32) -> Option<[f32; 4]> {
    let first = pts.first()?;
    let (mut minx, mut miny, mut maxx, mut maxy) =
        (first.x as f32, first.y as f32, first.x as f32, first.y as f32);
    for p in pts {
        minx = minx.min(p.x as f32);
        miny = miny.min(p.y as f32);
        maxx = maxx.max(p.x as f32);
        maxy = maxy.max(p.y as f32);
    }
    Some([minx - pad, miny - pad, maxx + pad, maxy + pad])
}


/// 形状属性包装器，将具体几何数据与绘制属性组合在一起
#[derive(Clone)]
pub struct ShapeAttr<T>(pub T, pub DrawAttr);

