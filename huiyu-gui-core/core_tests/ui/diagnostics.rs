#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_tag_and_attr_typo_are_reported() {
        let src = "Window {\n  Buttonn {\n    v-algin: center\n    text: \"ok\"\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.items.iter().any(|x| x.code == "HYUI020" && x.line == 2));
        assert!(d.items.iter().any(|x| x.code == "HYUI021" && x.line == 3 && x.is_error()));
        assert!(d.items.iter().all(|x| x.file.as_deref() == Some("demo.ui")));
    }

    #[test]
    fn enum_violation_is_blocking_error() {
        let src = "Window {\n  Button {\n    h-align: midle\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.items.iter().any(|x| x.code == "HYUI022" && x.line == 3));
    }

    #[test]
    fn valid_dsl_produces_no_diagnostics() {
        let src = "Window {\n  Button {\n    text: \"确定\"\n    h-align: center\n    @click: \"on_ok\"\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.is_empty(), "{:?}", d.items);
    }

    #[test]
    fn unknown_event_is_warning_not_error() {
        let src = "Window {\n  Button {\n    @clik: \"on_ok\"\n  }\n}\n";
        let d = diagnose_ui(src, "demo.ui");
        assert!(d.items.iter().any(|x| x.code == "HYUI023" && !x.is_error()));
        assert!(!d.has_errors());
    }
}
