#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn node(dsl: &str) -> Component {
        let mut tree = parse_layout(dsl);
        assert_eq!(tree.len(), 1, "测试 DSL 应只有一个根节点");
        tree.remove(0)
    }

    #[test]
    fn decl_reads_every_documented_attribute() {
        let loader = node(
            r#"Loader {
                id: "top"
                source: "ui/part/header.ui"
                active: {{show_header}}
                as: "header"
                on-loaded: "on_header_loaded"
                on-unloaded: "on_header_unloaded"
            }"#,
        );
        let decl = decl_of(&loader);
        assert_eq!(decl.source, Some(SourceDecl::Literal("ui/part/header.ui".to_string())));
        // 纯字段名给裸名（判据见 `binding_text`）。
        assert_eq!(decl.active, ActiveDecl::Binding("show_header".to_string()));
        assert_eq!(decl.alias.as_deref(), Some("header"));
        assert_eq!(decl.on_loaded.as_deref(), Some("on_header_loaded"));
        assert_eq!(decl.on_unloaded.as_deref(), Some("on_header_unloaded"));
    }

    ///  的坑必须在这里钉住：`{{}}` 在词法侧分两支流（`tokenizer::interp_attr_value`）——
    /// 纯字段名进 `Interpolation`、含运算符进 `Expression`（存的是**不含花括号**的原文）。
    /// 后者必须**包回** `{{}}` 才会被 `eval_binding_expr` 认成表达式：漏包 ⇒ 被当成字段名去
    /// `get_field` ⇒ 永远取不到 ⇒ 装载判定静默冻结。前者反而**不能**包（包了要多过一遍模板合成）。
    #[test]
    fn expression_source_is_wrapped_back_into_braces() {
        let loader = node(r#"Loader { source: {{ page }} active: {{count > 0}} }"#);
        let decl = decl_of(&loader);
        // 纯字段名：给裸名，走 `get_field`。
        assert_eq!(decl.source, Some(SourceDecl::Binding("page".to_string())));
        // 含运算符：包回花括号，走表达式求值。
        assert_eq!(decl.active, ActiveDecl::Binding("{{count > 0}}".to_string()));

        // 三元拼路径是最常见的动态 source 写法，必须落在 Expression 支流上
        // （词法侧对 `{{}}` 内文做过 trim，故包回后花括号紧贴表达式）。
        let ternary = node(r#"Loader { source: {{ tab == 1 ? "ui/a.ui" : "ui/b.ui" }} }"#);
        assert_eq!(
            decl_of(&ternary).source,
            Some(SourceDecl::Binding(r#"{{tab == 1 ? "ui/a.ui" : "ui/b.ui"}}"#.to_string()))
        );
    }

    #[test]
    fn literal_active_and_defaults() {
        assert_eq!(decl_of(&node(r#"Loader { active: false }"#)).active, ActiveDecl::Literal(false));
        assert_eq!(decl_of(&node(r#"Loader { active: true }"#)).active, ActiveDecl::Literal(true));
        assert_eq!(decl_of(&node(r#"Loader { active: "off" }"#)).active, ActiveDecl::Literal(false));
        // 没写 active ⇒ 默认装载（绝不把「没写」判成「别显示」）。
        assert_eq!(decl_of(&node(r#"Loader { }"#)).active, ActiveDecl::Default);
        // 没写 source ⇒ None（调用侧按「配置不全」告警一次并留占位，不 panic）。
        assert_eq!(decl_of(&node(r#"Loader { }"#)).source, None);
    }

    #[test]
    fn quoted_braces_still_count_as_binding() {
        // 双引号里的 `{{}}` 按 DSL 约定不做插值 ⇒ 必须当绑定看，否则「加引号就静默失效」。
        let decl = decl_of(&node(r#"Loader { source: "{{page}}" }"#));
        assert_eq!(decl.source, Some(SourceDecl::Binding("{{page}}".to_string())));
    }

    #[test]
    fn tree_scan_finds_nested_loaders_with_ancestors() {
        let root = node(
            r#"VLayout {
                Loader {
                    source: "ui/a.ui"
                    Loader { source: "ui/b.ui" }
                }
            }"#,
        );
        assert!(tree_contains_loader(&root.children));
        let mut out = Vec::new();
        collect_loader_nodes(&root.children, &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].depth, 0);
        assert!(out[0].ancestors.is_empty());
        assert_eq!(out[1].depth, 1);
        assert_eq!(out[1].ancestors, vec!["ui/a.ui".to_string()]);

        let mut ids = HashSet::new();
        collect_loader_ids(&root.children, &mut ids);
        assert_eq!(ids.len(), 2);
        assert!(ids.contains(&out[0].id) && ids.contains(&out[1].id));
    }

    #[test]
    fn no_loader_short_circuits() {
        let root = node(r#"VLayout { Label { text: "hi" } Button { text: "ok" } }"#);
        assert!(!tree_contains_loader(&root.children));
        let mut out = Vec::new();
        collect_loader_nodes(&root.children, &mut out);
        assert!(out.is_empty());
    }

    /// 缺文件必须回 `Err` 而不 panic（判据 5）；空 source 同样只报错。
    #[test]
    fn missing_fragment_is_an_error_not_a_panic() {
        let err = load_fragment("ui/definitely_absent_loader_fragment.ui").unwrap_err();
        assert!(err.contains("not found") || err.contains("loader"), "错误文本应可定位: {err}");
        assert!(load_fragment("   ").is_err());
    }

    #[test]
    fn subtree_ids_cover_the_whole_branch() {
        let root = node(r#"VLayout { Label { text: "a" } Button { text: "b" } }"#);
        let mut ids = HashSet::new();
        collect_subtree_ids(&root.children, &mut ids);
        assert_eq!(ids.len(), 2, "只收集 children 时应含每个子件自身 id");
        let mut all = HashSet::new();
        collect_subtree_ids(std::slice::from_ref(&root), &mut all);
        assert_eq!(all.len(), 3);
    }
}
