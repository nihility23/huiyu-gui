#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_range_double_dot() {
        assert_eq!(BehaviorAnimation::parse_range("0..200"), Some((0.0, 200.0)));
    }

    #[test]
    fn parse_range_comma() {
        assert_eq!(BehaviorAnimation::parse_range("48, 120"), Some((48.0, 120.0)));
    }

    #[test]
    fn parse_range_invalid() {
        assert_eq!(BehaviorAnimation::parse_range("abc"), None);
    }

    #[test]
    fn resolve_linear_midpoint() {
        let mut ba = BehaviorAnimation::new();
        ba.source_range = (0.0, 200.0);
        ba.target_range = (48.0, 120.0);
        ba.curve = EasingCurve::Linear;
        // 源 100 → t=0.5 → 48 + 0.5*72 = 84
        assert!((ba.resolve(100.0) - 84.0).abs() < 0.01);
    }

    #[test]
    fn resolve_clamps_below_and_above() {
        let mut ba = BehaviorAnimation::new();
        ba.source_range = (0.0, 100.0);
        ba.target_range = (10.0, 20.0);
        ba.curve = EasingCurve::Linear;
        assert!((ba.resolve(-50.0) - 10.0).abs() < 0.01); // 钳制下界
        assert!((ba.resolve(500.0) - 20.0).abs() < 0.01); // 钳制上界
    }

    #[test]
    fn resolve_reversed_target_range() {
        // 源增大 → 目标减小（折叠反向）
        let mut ba = BehaviorAnimation::new();
        ba.source_range = (0.0, 100.0);
        ba.target_range = (120.0, 48.0);
        ba.curve = EasingCurve::Linear;
        assert!((ba.resolve(50.0) - 84.0).abs() < 0.01);
    }

    #[test]
    fn source_property_parses_geometry_and_rotation() {
        // 源端扩充：几何与旋转采集量可被解析
        assert_eq!(SourceProperty::from_dsl("width"), Some(SourceProperty::Width));
        assert_eq!(SourceProperty::from_dsl("height"), Some(SourceProperty::Height));
        assert_eq!(SourceProperty::from_dsl("rotation"), Some(SourceProperty::Rotation));
        assert_eq!(SourceProperty::from_dsl("rotate"), Some(SourceProperty::Rotation));
        // 未知源采集量仍拒绝（无通用 getter，无法读取任意字段）
        assert_eq!(SourceProperty::from_dsl("border-radius"), None);
    }

    #[test]
    fn target_property_falls_back_to_custom_name() {
        // 目标端全泛化：内置几何/透明度精确命中，其余任意数值属性名归入 Custom
        assert_eq!(TargetProperty::from_dsl("width"), Some(TargetProperty::Width));
        assert_eq!(TargetProperty::from_dsl("opacity"), Some(TargetProperty::Opacity));
        assert_eq!(TargetProperty::from_dsl("alpha"), Some(TargetProperty::Opacity));
        assert_eq!(
            TargetProperty::from_dsl("rotation"),
            Some(TargetProperty::Custom("rotation".to_string()))
        );
        assert_eq!(
            TargetProperty::from_dsl("font-size"),
            Some(TargetProperty::Custom("font-size".to_string()))
        );
        // 空串不产生 Custom
        assert_eq!(TargetProperty::from_dsl("  "), None);
    }
}
