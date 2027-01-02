#[cfg(test)]
mod tests {
    use super::*;

    const UI: &str = r#"
Window {
    Dialog { name: "name_dialog" }
    ContextMenu { name: "tree_menu" }
    Popup { ui-name: "help_dialog" }
}
"#;

    #[test]
    fn typed_handles_and_const_name_check() {
        const NAME: DialogName = DialogName::new("name_dialog");
        const MENU: MenuName = MenuName::new("tree_menu");
        assert_eq!(NAME.as_str(), "name_dialog");
        assert_eq!(MENU.as_str(), "tree_menu");
        const _: () = assert_overlay_name_in_ui(UI, "name_dialog");
        const _: () = assert_overlay_name_in_ui(UI, "tree_menu");
        const _: () = assert_overlay_name_in_ui(UI, "help_dialog");
        assert!(overlay_name_declared(UI, "name_dialog"));
        assert!(!overlay_name_declared(UI, "missing_dialog"));
        assert!(!overlay_name_declared(UI, ""));
        // 注释 / 普通字符串里碰巧同名、但不是 name: 声明 ⇒ 不误判为已声明。
        assert!(!overlay_name_declared("Label { text: \"tree_menu\" }", "tree_menu"));
    }
}
