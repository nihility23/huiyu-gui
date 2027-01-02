#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_gradient_to_right_two_stops() {
        let g = parse_linear_gradient("linear-gradient(to right, #ff0000, #0000ff)").unwrap();
        assert_eq!(g.dir, (1.0, 0.0));
        assert_eq!(g.stops.len(), 2);
        assert_eq!(g.stops[0].pos, 0.0);
        assert_eq!(g.stops[1].pos, 1.0);
        assert_eq!(g.stops[0].color, Color::rgb(255, 0, 0));
        assert_eq!(g.stops[1].color, Color::rgb(0, 0, 255));
    }

    #[test]
    fn parse_gradient_default_direction_when_first_is_color() {
        let g = parse_linear_gradient("linear-gradient(#ff0000, #00ff00, #0000ff)").unwrap();
        // 首段为颜色 → 缺省方向 to bottom
        assert_eq!(g.dir, (0.0, 1.0));
        assert_eq!(g.stops.len(), 3);
        // 均分位置 0 / 0.5 / 1
        assert!((g.stops[1].pos - 0.5).abs() < 1e-6);
    }

    #[test]
    fn parse_gradient_explicit_positions_sorted() {
        let g = parse_linear_gradient("linear-gradient(to top, #ff0000 70%, #0000ff 10%)").unwrap();
        assert_eq!(g.dir, (0.0, -1.0));
        // 应按 pos 升序排列
        assert!(g.stops[0].pos < g.stops[1].pos);
        assert!((g.stops[0].pos - 0.1).abs() < 1e-6);
        assert!((g.stops[1].pos - 0.7).abs() < 1e-6);
    }

    #[test]
    fn parse_gradient_angle() {
        let g = parse_linear_gradient("linear-gradient(135deg, #30cfd0, #330867)").unwrap();
        // 135deg 方向向量应在右下象限（x>0, y>0）
        assert!(g.dir.0 > 0.0);
        assert!(g.dir.1 > 0.0);
    }

    #[test]
    fn parse_gradient_rejects_single_stop() {
        assert!(parse_linear_gradient("linear-gradient(to right, #ff0000)").is_none());
    }

    #[test]
    fn is_gradient_str_detects_case_and_spaces() {
        assert!(is_gradient_str("  linear-gradient(to right, #fff, #000) "));
        assert!(is_gradient_str("LINEAR-GRADIENT(to bottom, #fff, #000)"));
        assert!(!is_gradient_str("#409EFF"));
    }

    #[test]
    fn resolve_paint_gradient_yields_color_style_gradient() {
        let s = Some("linear-gradient(to right, #ff0000, #0000ff)".to_string());
        match resolve_paint(s.as_ref(), Color::rgb(1, 2, 3)) {
            ColorStyle::Gradient(g) => {
                assert_eq!(g.dir, (1.0, 0.0));
                assert_eq!(g.colors.len(), 2);
                assert_eq!(g.colors[0], Color::rgb(255, 0, 0));
            }
            other => panic!("expected Gradient, got {:?}", other),
        }
    }

    #[test]
    fn resolve_paint_solid_and_fallback() {
        let solid = Some("#ff0000".to_string());
        match resolve_paint(solid.as_ref(), Color::rgb(9, 9, 9)) {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(255, 0, 0)),
            other => panic!("expected Color, got {:?}", other),
        }
        // None → fallback 纯色
        match resolve_paint(None, Color::rgb(10, 20, 30)) {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(10, 20, 30)),
            other => panic!("expected Color fallback, got {:?}", other),
        }
        // 非法渐变串（单色标）→ 按纯色解析失败 → fallback
        let bad = Some("linear-gradient(to right, #ff0000)".to_string());
        match resolve_paint(bad.as_ref(), Color::rgb(7, 7, 7)) {
            ColorStyle::Color(c) => assert_eq!(c, Color::rgb(7, 7, 7)),
            other => panic!("expected Color fallback, got {:?}", other),
        }
    }
}
