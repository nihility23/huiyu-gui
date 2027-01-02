/// AnimatableProperty 新增 3D 变体的 from_str / is_entity3d 行为测试。
#[cfg(test)]
mod e1_tests {
    use super::AnimatableProperty as AP;

    #[test]
    fn legacy_2d_names_still_parse() {
        // 回归：X/Y/W/H/Opacity 保留旧名不变。
        assert_eq!(AP::from_dsl("x"), Some(AP::X));
        assert_eq!(AP::from_dsl("y"), Some(AP::Y));
        assert_eq!(AP::from_dsl("width"), Some(AP::Width));
        assert_eq!(AP::from_dsl("w"), Some(AP::Width));
        assert_eq!(AP::from_dsl("height"), Some(AP::Height));
        assert_eq!(AP::from_dsl("h"), Some(AP::Height));
        assert_eq!(AP::from_dsl("opacity"), Some(AP::Opacity));
        assert_eq!(AP::from_dsl("alpha"), Some(AP::Opacity));
    }

    #[test]
    fn new_3d_names_parse() {
        // 3D 实体变换属性名，支持 -/_ 分隔与简写 px/py/pz。
        assert_eq!(AP::from_dsl("position-x"), Some(AP::PositionX));
        assert_eq!(AP::from_dsl("position_x"), Some(AP::PositionX));
        assert_eq!(AP::from_dsl("px"), Some(AP::PositionX));
        assert_eq!(AP::from_dsl("position-y"), Some(AP::PositionY));
        assert_eq!(AP::from_dsl("py"), Some(AP::PositionY));
        assert_eq!(AP::from_dsl("position-z"), Some(AP::PositionZ));
        assert_eq!(AP::from_dsl("pz"), Some(AP::PositionZ));
        assert_eq!(AP::from_dsl("scale"), Some(AP::Scale));
        assert_eq!(AP::from_dsl("rotate"), Some(AP::Rotate));
        assert_eq!(AP::from_dsl("rotation"), Some(AP::Rotate));
        assert_eq!(AP::from_dsl("rotation-offset"), Some(AP::Rotate));
        assert_eq!(AP::from_dsl("rotation_offset"), Some(AP::Rotate));
        // 大小写不敏感
        assert_eq!(AP::from_dsl("Position-Y"), Some(AP::PositionY));
        assert_eq!(AP::from_dsl("SCALE"), Some(AP::Scale));
    }

    #[test]
    fn unknown_names_become_custom_attr() {
        // 空串仍拒绝（保持默认 X，不吞掉整条声明却也无从落值）。
        assert_eq!(AP::from_dsl(""), None);
        assert_eq!(AP::from_dsl("   "), None);
        // 未具名属性名一律收编为 CustomAttr（归一为小写），不再整条静默丢弃。
        assert_eq!(AP::from_dsl("bogus"), Some(AP::CustomAttr("bogus".into())));
        assert_eq!(
            AP::from_dsl("Scroll-Offset-X"),
            Some(AP::CustomAttr("scroll-offset-x".into()))
        );
        // 未带轴后缀的 "position" 不再拒绝：按通用属性落 set_attr，
        // Scene3D 不认识即 no-op（ DSL 写错时表现为动画空转而非被吞）。
        assert_eq!(AP::from_dsl("position"), Some(AP::CustomAttr("position".into())));
        assert!(!AP::CustomAttr("stroke-width".into()).is_entity3d());
    }

    #[test]
    fn is_entity3d_partitions_correctly() {
        assert!(!AP::X.is_entity3d());
        assert!(!AP::Y.is_entity3d());
        assert!(!AP::Width.is_entity3d());
        assert!(!AP::Height.is_entity3d());
        assert!(!AP::Opacity.is_entity3d());
        assert!(AP::PositionX.is_entity3d());
        assert!(AP::PositionY.is_entity3d());
        assert!(AP::PositionZ.is_entity3d());
        assert!(AP::Scale.is_entity3d());
        assert!(AP::Rotate.is_entity3d());
    }
}
/// `TweenValue` 颜色逐通道插值端点/中值 + `parse_tween_value` 行为测试。
#[cfg(test)]
mod m26_tween_tests {
    use super::*;
    use crate::catalog::AttrKind;

    #[test]
    fn num_lerp_endpoints_and_mid() {
        let a = TweenValue::Num(0.0);
        let b = TweenValue::Num(100.0);
        assert_eq!(a.lerp(&b, 0.0), TweenValue::Num(0.0));
        assert_eq!(a.lerp(&b, 1.0), TweenValue::Num(100.0));
        assert_eq!(a.lerp(&b, 0.5), TweenValue::Num(50.0));
    }

    #[test]
    fn rgba_lerp_is_per_channel() {
        // 黑 → 白，中值应逐通道 = 0.5。
        let black = TweenValue::Rgba([0.0, 0.0, 0.0, 1.0]);
        let white = TweenValue::Rgba([1.0, 1.0, 1.0, 1.0]);
        let mid = black.lerp(&white, 0.5);
        if let TweenValue::Rgba(c) = mid {
            for (i, &ch) in c.iter().enumerate().take(3) {
                assert!((ch - 0.5).abs() < 1e-5, "通道 {} 中值应 0.5，实际 {}", i, ch);
            }
            assert!((c[3] - 1.0).abs() < 1e-5);
        } else {
            panic!("应为 Rgba");
        }
    }

    #[test]
    fn parse_color_and_roundtrip_format() {
        let red = parse_tween_value(AttrKind::Color, "#ff0000").unwrap();
        assert_eq!(red, TweenValue::Rgba([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(red.to_attr_string(), "#ff0000");
        // 命名色也走同一口。
        let blue = parse_tween_value(AttrKind::Color, "blue").unwrap();
        assert_eq!(blue.to_attr_string(), "#0000ff");
    }

    #[test]
    fn parse_number_and_reject_non_numeric() {
        assert_eq!(parse_tween_value(AttrKind::Length, "120"), Some(TweenValue::Num(120.0)));
        assert_eq!(parse_tween_value(AttrKind::Number, "0.5"), Some(TweenValue::Num(0.5)));
        // 带单位后缀（DSL 字面量 / 基态回读常见）⇒ 剥离单位后取数值。
        assert_eq!(parse_tween_value(AttrKind::Length, "400px"), Some(TweenValue::Num(400.0)));
        assert_eq!(parse_tween_value(AttrKind::Percent, "50%"), Some(TweenValue::Num(50.0)));
        // 文本/非数值 ⇒ None（交调用方立即赋值）。
        assert_eq!(parse_tween_value(AttrKind::Text, "hello"), None);
        // 非法颜色串 ⇒ None。
        assert_eq!(parse_tween_value(AttrKind::Color, "not-a-color"), None);
    }

    #[test]
    fn mismatched_kinds_fall_back_to_target() {
        let a = TweenValue::Num(1.0);
        let b = TweenValue::Rgba([0.0, 0.0, 0.0, 1.0]);
        // 类型不一致（异常路径）⇒ 保守取 target、不 panic。
        assert_eq!(a.lerp(&b, 0.3), b);
    }
}
