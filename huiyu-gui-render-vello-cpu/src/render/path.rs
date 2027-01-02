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
/// `rounded_rect_path` 的参数包，避免长参数列表。
pub struct RoundedRectPathArgs {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub tl: f64,
    pub tr: f64,
    pub br: f64,
    pub bl: f64,
}

use vello_cpu::kurbo::{
    BezPath, Circle as KurboCircle, Ellipse as KurboEllipse, Point, Shape as KurboShape, Vec2,
};

use huiyu_gui_graphics::basic_shape::arc::Arc as GraphicsArc;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::ellipse::{Ellipse, EllipseA};
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui_graphics::basic_shape::polyline::Polyline;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::sector::Sector;

/// 曲线离散容差（逻辑像素）。圆/椭圆/圆角矩形展平用。
const CURVE_TOLERANCE: f64 = 0.1;

/// 四角半径独立的圆角矩形路径（逻辑坐标）。
///
/// 每段四分之一圆弧用一条二次贝塞尔近似，控制点取在角点（等价于圆心处），与
/// tiny-skia 后端的 `round_rect_path_xywh` 完全同式。
///
/// 半径按半宽/半高钳位：单侧半径超过半边长时相邻两角的圆弧会互相穿插，填充结果
/// 出现自交空洞（CSS 规范同样要求按比例收缩），故此处收纳到安全区间。
pub(crate) fn rounded_rect_path(args: RoundedRectPathArgs) -> BezPath {
    let RoundedRectPathArgs { x, y, w, h, tl, tr, br, bl } = args;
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

/// 圆路径。
pub(crate) fn circle_path(circle: &Circle) -> BezPath {
    KurboCircle::new(
        Point::new(circle.center_x as f64, circle.center_y as f64),
        circle.radius.max(0.0) as f64,
    )
    .to_path(CURVE_TOLERANCE)
}

/// 带描边矩形的路径：与 tiny-skia `inset_rect_for_stroke` 同口径，把路径向内缩
/// `stroke_width / 2` 并同步减去圆角半径，让居中描边的外缘恰好落在原矩形边界上
/// （贴 ScrollView 视口一侧时不会被裁掉半线宽，见 advice #64）。
/// 保留 f32 中间精度，1px 描边的半像素内缩在高 DPI 下也能上下/左右对称。
pub(crate) fn stroked_rectangle_path(rect: &Rectangle, stroke_width: f32) -> BezPath {
    let (x, y) = (rect.x as f32, rect.y as f32);
    let (w, h) = (rect.width as f32, rect.height as f32);
    let (tl, tr, br, bl) = rect.radius.map(|r| {
        (
            r.top_left.to_f32(),
            r.top_right.to_f32(),
            r.bottom_right.to_f32(),
            r.bottom_left.to_f32(),
        )
    }).unwrap_or((0.0, 0.0, 0.0, 0.0));
    let (px, py, pw, ph, tl, tr, br, bl) = if stroke_width <= 0.0 {
        (x, y, w, h, tl, tr, br, bl)
    } else {
        let inset = (stroke_width * 0.5).min(w * 0.5).min(h * 0.5);
        let clamp = |r: f32| (r - inset).max(0.0);
        (
            x + inset,
            y + inset,
            (w - inset * 2.0).max(0.0),
            (h - inset * 2.0).max(0.0),
            clamp(tl),
            clamp(tr),
            clamp(br),
            clamp(bl),
        )
    };
    if (tl, tr, br, bl) == (0.0, 0.0, 0.0, 0.0) {
        let mut pb = BezPath::new();
        pb.move_to(Point::new(px as f64, py as f64));
        pb.line_to(Point::new((px + pw) as f64, py as f64));
        pb.line_to(Point::new((px + pw) as f64, (py + ph) as f64));
        pb.line_to(Point::new(px as f64, (py + ph) as f64));
        pb.close_path();
        pb
    } else {
        rounded_rect_path(RoundedRectPathArgs {
            x: px as f64,
            y: py as f64,
            w: pw as f64,
            h: ph as f64,
            tl: tl as f64,
            tr: tr as f64,
            br: br as f64,
            bl: bl as f64,
        })
    }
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
    for p in &polygon.points {
        pb.line_to(Point::new(p.x as f64, p.y as f64));
    }
    pb.close_path();
    Some(pb)
}

/// 折线路径（开放，多子路径）。不足 2 点的子路径无法成段，跳过；全部无效时返回 None。
pub(crate) fn polyline_path(polyline: &Polyline) -> Option<BezPath> {
    let mut pb = BezPath::new();
    let mut has_segment = false;
    for sub in &polyline.subpaths {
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
///
/// 弧段按 start→end 角度逐段采样，不用 SVG 椭圆弧从起终点反推：后者靠
/// `large_arc`/`sweep` 标志决定画哪段，占比过半的扇区（>180°）写死
/// `large_arc=false` 会退化成同起终点的短弧（饼图只剩两条窄边）。
/// 段数口径与 tiny-skia / wgpu 后端一致：`ceil(|Δangle| * r / 2)`，下限 8。
pub(crate) fn sector_path(sector: &Sector) -> BezPath {
    let r = sector.radius.max(0) as f64;
    let (cx, cy) = (sector.center.x as f64, sector.center.y as f64);
    let total = sector.end_angle - sector.start_angle;
    let segments = (((total.abs() as f64) * r / 2.0).ceil() as usize).max(8);
    let step = total / segments as f32;

    let mut pb = BezPath::new();
    pb.move_to(Point::new(cx, cy));
    for i in 0..=segments {
        let a = sector.start_angle + step * i as f32;
        // 框架角度口径：数学正方向（y 向上），屏幕 y 向下故取负——与 tiny-skia 一致。
        pb.line_to(Point::new(
            cx + r * (a as f64).cos(),
            cy - r * (a as f64).sin(),
        ));
    }
    pb.close_path();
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

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_graphics::basic_shape::point::Point as GPoint;

    fn sector(start: f32, end: f32, r: i32) -> Sector {
        Sector::new(GPoint::new(0, 0), r, start, end)
    }

    #[test]
    fn large_sector_path_sweeps_past_180_degrees() {
        // 大扇区（249°）路径须逐段覆盖整段圆弧：末点落在 249° 终点圆上，
        // 且中途经过左侧（x≈-r）；旧 SVG 弧实现 large_arc=false 会退化成短弧。
        let r = 100;
        let start = std::f32::consts::FRAC_PI_2;
        let end = start + 0.692 * 2.0 * std::f32::consts::PI;
        let path = sector_path(&sector(start, end, r));
        let pts: Vec<(f64, f64)> = path
            .elements()
            .iter()
            .filter_map(|el| match el {
                vello_cpu::kurbo::PathEl::LineTo(p) => Some((p.x, p.y)),
                _ => None,
            })
            .collect();
        // 圆心(0,0)起点 + 逐段弧点，弧点数量应远大于下限 8。
        assert!(pts.len() > 100, "大扇区弧段数不足: {}", pts.len());
        // 末点 = 圆上 end 角度处。
        let (lx, ly) = pts[pts.len() - 1];
        let exp_x = r as f64 * (end as f64).cos();
        let exp_y = -r as f64 * (end as f64).sin();
        assert!((lx - exp_x).abs() < 1e-2 && (ly - exp_y).abs() < 1e-2);
        // 中途须扫过左侧半圆。
        assert!(
            pts.iter().any(|&(x, _)| x < -(r as f64) * 0.98),
            "大扇区未扫过左侧半圆"
        );
    }
}
