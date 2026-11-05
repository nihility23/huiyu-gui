//! 图元几何 → kurbo 贝塞尔路径（逻辑坐标）。
//!
//! 几何口径与 tiny-skia 后端逐项对齐：圆角矩形用四段二次贝塞尔（控制点落在角点，
//! 即 `r/cos45°` 的经典近似）、圆弧用线段折线逼近、扇形与椭圆复用同一套弧段构造。
//! 两者若各写一套，同一份 UI 在两个后端会差出半像素级的轮廓偏移。
//!
//! 全部函数输出**逻辑坐标**路径：DPI 缩放与用户变换由调用方通过
//! `RenderContext::set_transform` 统一施加，路径本身不含设备像素。

// `Shape` 是 kurbo 的展平/包围盒**扩展 trait**（`to_path`/`bounding_box` 都在它上面），
// 不进作用域就调用不到这些方法。
use vello_cpu::kurbo::{
    Arc as KurboArc, BezPath, Circle as KurboCircle, Ellipse as KurboEllipse, Point, Shape as KurboShape, SvgArc,
    Vec2,
};

use huiyu_gui_graphics::basic_shape::arc::Arc as GraphicsArc;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::ellipse::{Ellipse, EllipseA};
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui_graphics::basic_shape::polyline::Polyline;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::sector::Sector;

/// 曲线离散容差（逻辑像素）。与 tiny-skia 后端的 `arc_to` 取同一值。
const CURVE_TOLERANCE: f64 = 0.1;

/// 向路径追加一段 SVG 弧（起点由调用方的上一段决定）。
///
/// 与 tiny-skia 后端同构：先转 `kurbo::Arc` 再展成三次贝塞尔；退化（半径为零、
/// 起终点重合等）时退回直线，保证路径不断开。
#[allow(clippy::too_many_arguments)]
fn arc_to(
    path: &mut BezPath,
    from: (f64, f64),
    to: (f64, f64),
    x_rotation: f64,
    radius_a: f64,
    radius_b: f64,
    large_arc: bool,
    sweep: bool,
) {
    let svg_arc = SvgArc {
        from: Point::new(from.0, from.1),
        to: Point::new(to.0, to.1),
        radii: Vec2::new(radius_a, radius_b),
        x_rotation,
        large_arc,
        sweep,
    };
    match KurboArc::from_svg_arc(&svg_arc) {
        Some(arc) => {
            arc.to_cubic_beziers(CURVE_TOLERANCE, |p1, p2, p| {
                path.curve_to(p1, p2, p);
            });
        }
        None => {
            path.line_to(Point::new(to.0, to.1));
        }
    }
}

/// 四角半径独立的圆角矩形路径（逻辑坐标）。
///
/// 每段四分之一圆弧用一条二次贝塞尔近似，控制点取在角点（等价于圆心处），与
/// tiny-skia 后端的 `round_rect_path_xywh` 完全同式。
///
/// 半径按半宽/半高钳位：单侧半径超过半边长时相邻两角的圆弧会互相穿插，填充结果
/// 出现自交空洞（CSS 规范同样要求按比例收缩），故此处收纳到安全区间。
pub(crate) fn rounded_rect_path(
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    tl: f64,
    tr: f64,
    br: f64,
    bl: f64,
) -> BezPath {
    let max_r = (w * 0.5).min(h * 0.5).max(0.0);
    let clamp = |v: f64| {
        if v.is_finite() {
            v.max(0.0).min(max_r)
        } else {
            0.0
        }
    };
    let (tl, tr, br, bl) = (clamp(tl), clamp(tr), clamp(br), clamp(bl));

    let mut pb = BezPath::new();
    // 从左上角圆弧的终点出发，顺时针走一圈。
    pb.move_to(Point::new(x, y + tl));
    if tl > 0.0 {
        pb.quad_to(Point::new(x, y), Point::new(x + tl, y));
    } else {
        pb.line_to(Point::new(x, y));
    }

    pb.line_to(Point::new(x + w - tr, y));
    if tr > 0.0 {
        pb.quad_to(Point::new(x + w, y), Point::new(x + w, y + tr));
    } else {
        pb.line_to(Point::new(x + w, y));
    }

    pb.line_to(Point::new(x + w, y + h - br));
    if br > 0.0 {
        pb.quad_to(Point::new(x + w, y + h), Point::new(x + w - br, y + h));
    } else {
        pb.line_to(Point::new(x + w, y + h));
    }

    pb.line_to(Point::new(x + bl, y + h));
    if bl > 0.0 {
        pb.quad_to(Point::new(x, y + h), Point::new(x, y + h - bl));
    } else {
        pb.line_to(Point::new(x, y + h));
    }

    pb.line_to(Point::new(x, y + tl));
    pb.close_path();
    pb
}

/// 矩形（含可选圆角）路径。
pub(crate) fn rectangle_path(rect: &Rectangle) -> BezPath {
    let (x, y) = (rect.x as f64, rect.y as f64);
    let (w, h) = (rect.width as f64, rect.height as f64);
    match rect.radius {
        Some(r) if !r.is_zero() => rounded_rect_path(
            x,
            y,
            w,
            h,
            r.top_left.to_f32() as f64,
            r.top_right.to_f32() as f64,
            r.bottom_right.to_f32() as f64,
            r.bottom_left.to_f32() as f64,
        ),
        _ => {
            let mut pb = BezPath::new();
            pb.move_to(Point::new(x, y));
            pb.line_to(Point::new(x + w, y));
            pb.line_to(Point::new(x + w, y + h));
            pb.line_to(Point::new(x, y + h));
            pb.close_path();
            pb
        }
    }
}

/// 圆路径。
pub(crate) fn circle_path(circle: &Circle) -> BezPath {
    KurboCircle::new(
        Point::new(circle.center_x as f64, circle.center_y as f64),
        circle.radius.max(0.0) as f64,
    )
    .to_path(CURVE_TOLERANCE)
}

/// 椭圆路径（中心 + 两半轴）。
pub(crate) fn ellipse_path(ellipse: &Ellipse) -> BezPath {
    KurboEllipse::new(
        Point::new(ellipse.center.x as f64, ellipse.center.y as f64),
        Vec2::new(
            ellipse.radius_a.max(0.0) as f64,
            ellipse.radius_b.max(0.0) as f64,
        ),
        0.0,
    )
    .to_path(CURVE_TOLERANCE)
}

/// 轴对齐椭圆路径（外接矩形口径）。
pub(crate) fn ellipse_a_path(ellipse: &EllipseA) -> BezPath {
    let (x, y) = (ellipse.x as f64, ellipse.y as f64);
    let (w, h) = (ellipse.width as f64, ellipse.height as f64);
    KurboEllipse::new(
        Point::new(x + w * 0.5, y + h * 0.5),
        Vec2::new((w * 0.5).max(0.0), (h * 0.5).max(0.0)),
        0.0,
    )
    .to_path(CURVE_TOLERANCE)
}

/// 三角形路径。
pub(crate) fn triangle_path(triangle: &huiyu_gui_graphics::basic_shape::triangle::Triangle) -> BezPath {
    let mut pb = BezPath::new();
    pb.move_to(Point::new(triangle.p1.x as f64, triangle.p1.y as f64));
    pb.line_to(Point::new(triangle.p2.x as f64, triangle.p2.y as f64));
    pb.line_to(Point::new(triangle.p3.x as f64, triangle.p3.y as f64));
    pb.close_path();
    pb
}

/// 多边形路径（闭合）。点集为空时返回空路径，调用方据此跳过。
pub(crate) fn polygon_path(polygon: &Polygon) -> Option<BezPath> {
    let first = polygon.points.first()?;
    let mut pb = BezPath::new();
    pb.move_to(Point::new(first.x as f64, first.y as f64));
    // 与 tiny-skia 后端一致：对全部点（含首点）各发一次 line_to，闭合语义由
    // close_path 补齐，重复的首点不会产生可见差异。
    for p in polygon.points.iter() {
        pb.line_to(Point::new(p.x as f64, p.y as f64));
    }
    pb.close_path();
    Some(pb)
}

/// 折线路径（开放，多子路径）。不足 2 点的子路径无法成段，跳过；全部无效时返回 None。
pub(crate) fn polyline_path(polyline: &Polyline) -> Option<BezPath> {
    let mut pb = BezPath::new();
    let mut has_segment = false;
    for sub in polyline.subpaths.iter() {
        if sub.len() < 2 {
            continue;
        }
        pb.move_to(Point::new(sub[0].x as f64, sub[0].y as f64));
        for p in sub.iter().skip(1) {
            pb.line_to(Point::new(p.x as f64, p.y as f64));
        }
        has_segment = true;
    }
    if has_segment { Some(pb) } else { None }
}

/// 扇形路径：圆心 → 起始边 → 圆弧 → 圆心。
pub(crate) fn sector_path(sector: &Sector) -> BezPath {
    let r = sector.radius.max(0) as f64;
    let (cx, cy) = (sector.center.x as f64, sector.center.y as f64);
    // 框架的角度口径：以数学正方向（x 轴向右、y 轴向上）计时，屏幕 y 轴向下，
    // 故 y 分量为负——与 tiny-skia 后端一致。
    let (sx, sy) = (
        cx + r * (sector.start_angle as f64).cos(),
        cy - r * (sector.start_angle as f64).sin(),
    );
    let (ex, ey) = (
        cx + r * (sector.end_angle as f64).cos(),
        cy - r * (sector.end_angle as f64).sin(),
    );

    let mut pb = BezPath::new();
    pb.move_to(Point::new(cx, cy));
    pb.line_to(Point::new(sx, sy));
    arc_to(
        &mut pb,
        (sx, sy),
        (ex, ey),
        sector.start_angle as f64,
        r,
        r,
        false,
        false,
    );
    pb.line_to(Point::new(cx, cy));
    pb
}

/// 线段路径。与 tiny-skia 后端一致地调用 `close_path`：对实心描边无视觉差异，
/// 但保留该调用可让两端在斜接（miter）下的接缝处理与参照实现逐点相同。
pub(crate) fn line_path(line: &Line) -> BezPath {
    let mut pb = BezPath::new();
    pb.move_to(Point::new(line.p1.x as f64, line.p1.y as f64));
    pb.line_to(Point::new(line.p2.x as f64, line.p2.y as f64));
    pb.close_path();
    pb
}

/// 圆弧路径：以线段折线逼近。
///
/// 折线段数与 tiny-skia 后端同式（`ceil(|Δangle| * r / 2)`，下限 8 段），保证两个
/// 后端画出的圆弧顶点落在同一组位置上。
pub(crate) fn arc_path(arc: &GraphicsArc) -> BezPath {
    let r = arc.radius as f64;
    let (cx, cy) = (arc.center.x as f64, arc.center.y as f64);
    let total = arc.end_angle - arc.start_angle;
    let segments = ((total.abs() as f64 * r / 2.0).ceil() as usize).max(8);
    let step = total / segments as f32;

    let mut pb = BezPath::new();
    pb.move_to(Point::new(
        cx + r * (arc.start_angle as f64).cos(),
        cy - r * (arc.start_angle as f64).sin(),
    ));
    for i in 1..=segments {
        let angle = arc.start_angle + step * i as f32;
        pb.line_to(Point::new(
            cx + r * (angle as f64).cos(),
            cy - r * (angle as f64).sin(),
        ));
    }
    pb
}
