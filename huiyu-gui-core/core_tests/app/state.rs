#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_wildcards_match_any() {
        let t = StateTransitionDef {
            from: "*".into(),
            to: "expanded".into(),
            property: "".into(),
            duration_ms: 200,
            easing: EasingCurve::EaseInOut,
        };
        // from "*" 匹配基态（None）与任意具名态。
        assert!(t.matches(None, Some("expanded"), "height"));
        assert!(t.matches(Some("collapsed"), Some("expanded"), "background-color"));
        // to 不符 ⇒ 不匹配。
        assert!(!t.matches(Some("collapsed"), Some("collapsed"), "height"));
    }

    #[test]
    fn transition_explicit_from_matches_base_via_empty() {
        let t = StateTransitionDef {
            from: "".into(),
            to: "expanded".into(),
            property: "height".into(),
            duration_ms: 200,
            easing: EasingCurve::Linear,
        };
        // from "" 显式匹配基态。
        assert!(t.matches(None, Some("expanded"), "height"));
        assert!(!t.matches(None, Some("expanded"), "width"), "property 限定不匹配其它属性");
        assert!(!t.matches(Some("collapsed"), Some("expanded"), "height"));
    }

    #[test]
    fn implicit_matches_property_or_all() {
        let specific = ImplicitAnimDef {
            property: "background-color".into(),
            duration_ms: 150,
            easing: EasingCurve::EaseOut,
        };
        assert!(specific.matches("background-color"));
        assert!(!specific.matches("height"));
        let any = ImplicitAnimDef {
            property: "".into(),
            duration_ms: 150,
            easing: EasingCurve::EaseOut,
        };
        assert!(any.matches("background-color"));
        assert!(any.matches("height"));
    }
}
