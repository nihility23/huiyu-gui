#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_svg_path_basic_moveto_lineto() {
        let segs = parse_svg_path("M 0,0 L 100,50").unwrap();
        assert_eq!(segs.len(), 2);
        assert!(matches!(segs[0], PathSeg::MoveTo(0.0, 0.0)));
        assert!(matches!(segs[1], PathSeg::LineTo(100.0, 50.0)));
    }

    #[test]
    fn parse_svg_path_relative_lineto() {
        let segs = parse_svg_path("M 10,10 l 5,5").unwrap();
        assert!(matches!(segs[1], PathSeg::LineTo(x, y) if (x - 15.0).abs() < 1e-3 && (y - 15.0).abs() < 1e-3));
    }

    #[test]
    fn parse_svg_path_cubic() {
        let segs = parse_svg_path("M 0,0 C 50,-80 150,-80 200,0").unwrap();
        assert_eq!(segs.len(), 2);
        assert!(matches!(segs[1], PathSeg::CubicTo(..)));
    }

    #[test]
    fn parse_svg_path_closepath() {
        let segs = parse_svg_path("M 0,0 L 100,0 L 100,100 Z").unwrap();
        assert!(matches!(segs.last(), Some(PathSeg::ClosePath)));
    }

    #[test]
    fn segments_to_polyline_straight_line() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        assert_eq!(poly.points.len(), 2);
        assert!((poly.total_length - 100.0).abs() < 0.1);
    }

    #[test]
    fn segments_to_polyline_cubic_approx() {
        let segs = parse_svg_path("M 0,0 C 50,-80 150,-80 200,0").unwrap();
        let poly = segments_to_polyline(&segs, 0.5);
        // 弧长应大于直线距离 200
        assert!(poly.total_length > 200.0);
        // 首尾点正确
        assert!((poly.points[0].0 - 0.0).abs() < 1e-3);
        assert!((poly.points.last().unwrap().0 - 200.0).abs() < 1.0);
    }

    #[test]
    fn point_at_length_start() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        let (x, y, angle) = point_at_length(&poly, 0.0);
        assert!((x - 0.0).abs() < 0.1);
        assert!((y - 0.0).abs() < 0.1);
        assert!(angle.abs() < 0.01); // 水平向右
    }

    #[test]
    fn point_at_length_mid() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        let (x, _y, _angle) = point_at_length(&poly, 50.0);
        assert!((x - 50.0).abs() < 0.5);
    }

    #[test]
    fn point_at_length_clamped() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        let (x, _y, _a) = point_at_length(&poly, 200.0); // 超出
        assert!((x - 100.0).abs() < 0.1);
    }

    #[test]
    fn point_at_length_uniform_speed() {
        let segs = vec![PathSeg::MoveTo(0.0, 0.0), PathSeg::LineTo(100.0, 0.0)];
        let poly = segments_to_polyline(&segs, 1.0);
        // 等距采样，x 坐标应等差
        let mut xs = Vec::new();
        for i in 0..=10 {
            let s = i as f32 / 10.0 * poly.total_length;
            let (x, _, _) = point_at_length(&poly, s);
            xs.push(x);
        }
        for i in 1..xs.len() {
            let d = xs[i] - xs[i - 1];
            assert!((d - 10.0).abs() < 0.5, "Expected ~10.0, got {}", d);
        }
    }

    #[test]
    fn preset_arc_half_circle() {
        let shape = PresetShape::Arc(100.0, 100.0, 50.0, 0.0, 180.0);
        let poly = preset_to_polyline(&shape, 64);
        // 起点 (150, 100), 终点 (50, 100)
        assert!((poly.points[0].0 - 150.0).abs() < 1.0);
        assert!((poly.points[0].1 - 100.0).abs() < 1.0);
        let last = poly.points.last().unwrap();
        assert!((last.0 - 50.0).abs() < 1.0);
        assert!((last.1 - 100.0).abs() < 1.0);
        // 半圆弧长 ≈ pi * r ≈ 157
        assert!((poly.total_length - std::f32::consts::PI * 50.0).abs() < 2.0);
    }

    #[test]
    fn preset_line_exact() {
        let shape = PresetShape::Line(0.0, 0.0, 300.0, 400.0);
        let poly = preset_to_polyline(&shape, 2);
        assert!((poly.total_length - 500.0).abs() < 0.1);
    }

    #[test]
    fn parse_preset_shape_arc() {
        let shape = parse_preset_shape("arc(100,100,80,0,180)").unwrap();
        match shape {
            PresetShape::Arc(cx, _cy, r, _start, sweep) => {
                assert!((cx - 100.0).abs() < 1e-3);
                assert!((r - 80.0).abs() < 1e-3);
                assert!((sweep - 180.0).abs() < 1e-3);
            }
            _ => panic!("Expected Arc"),
        }
    }

    #[test]
    fn parse_preset_shape_line() {
        let shape = parse_preset_shape("line(0,0,200,100)").unwrap();
        match shape {
            PresetShape::Line(x1, _y1, x2, _y2) => {
                assert!((x1 - 0.0).abs() < 1e-3);
                assert!((x2 - 200.0).abs() < 1e-3);
            }
            _ => panic!("Expected Line"),
        }
    }

    #[test]
    fn closed_path_arc_length_no_overlap() {
        // 正方形 ,0 L100,0 L100,100 L0,100 Z
        let segs = parse_svg_path("M 0,0 L 100,0 L 100,100 L 0,100 Z").unwrap();
        let poly = segments_to_polyline(&segs, 1.0);
        assert!(poly.closed);
        // 4 条边 = 400
        assert!((poly.total_length - 400.0).abs() < 1.0);
    }
}
