/// 样式表是进程级全局表，跨模块单测共用这把串行锁，避免 `clear_all()` 互相踩踏。
#[cfg(test)]
pub(crate) static TEST_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
/// 清空样式表与快照（仅单测用）。
#[cfg(test)]
pub fn clear_all() {
    STYLE_RULES.write().unwrap().clear();
    RULE_KEYS.write().unwrap().clear();
    PRIVATE_RULES.write().unwrap().clear();
    PRIVATE_KEYS.write().unwrap().clear();
    INLINE_STYLES.write().unwrap().clear();
    ATTR_SELECTOR_KEYS.write().unwrap().clear();
    *ACTIVE_GROUP.write().unwrap() = None;
    STYLE_TOKENS.write().unwrap().clear();
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dsl_styles_register_dedupe_and_apply_to_tree() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"Style { selector: "Button.primary" background-color: "#409EFF" }
            VLayout { Button { class: "primary" } }"##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1, "重复解析不得叠加规则");
        assert_eq!(c.len(), 1, "Style 块应摘除");
        apply_to_tree(&mut c);
        let b = &c[0].children[0];
        assert_eq!(
            b.attributes.get("background-color").map(huiyu_gui_ui::tree::style::attr_value_repr).as_deref(),
            Some("#409EFF"),
            "got {:?}",
            b.attributes.get("background-color")
        );
        clear_all();
    }

    /// 没有 Style 块时 `apply_to_tree` 仍须展开 inline `var(--token)`。
    /// 对应 `path_animation.ui` 的移动块按钮：它不 Include 任何 Style，
    /// 早退会让 `background-color: "var(--primary)"` 以字面量下发、解析失败变白底白字。
    #[test]
    fn apply_to_tree_without_style_rules_expands_inline_tokens() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        set_style_tokens(
            [("primary".into(), "#7a4fe8".into()), ("surface".into(), "#ffffff".into())]
                .into_iter()
                .collect(),
        );
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r#"VLayout { Button { background-color: "var(--primary)" color: "var(--surface)" } }"#,
        );
        capture_inline(&c);
        apply_to_tree(&mut c);
        let b = &c[0].children[0];
        assert_eq!(bg(b).as_deref(), Some("#7a4fe8"));
        assert_eq!(
            b.attributes.get("color").map(huiyu_gui_ui::tree::style::attr_value_repr).as_deref(),
            Some("#ffffff")
        );
        clear_all();
    }

    fn bg(c: &Component) -> Option<String> {
        c.attributes
            .get("background-color")
            .map(huiyu_gui_ui::tree::style::attr_value_repr)
    }

    fn find_tag<'a>(nodes: &'a [Component], tag: &str) -> Option<&'a Component> {
        nodes.iter().find(|c| c.tag == tag).or_else(|| {
            nodes.iter().find_map(|c| find_tag(&c.children, tag))
        })
    }

    /// 写在容器内部的 `Style` 默认私有：只作用于该容器及子树，不泄漏到兄弟容器。
    #[test]
    fn nested_style_is_private_to_its_container() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            VLayout {
                Style { selector: "Button.primary" background-color: "#111111" }
                Button { class: "primary" text: "inside" }
            }
            HLayout {
                Button { class: "primary" text: "outside" }
            }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 0, "私有规则不得进入全局表");
        apply_to_tree(&mut c);
        let inside = find_tag(&c[0].children, "Button").unwrap();
        let outside = find_tag(&c[1].children, "Button").unwrap();
        assert_eq!(bg(inside).as_deref(), Some("#111111"));
        assert_eq!(bg(outside), None, "兄弟容器内的 Button 不得被私有规则命中");
        clear_all();
    }

    /// 私有规则也遵循 inline > #id > .class > tag 与同层后者胜。
    #[test]
    fn private_style_participates_in_cascade() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            Style { selector: "Button" background-color: "#000000" }
            VLayout {
                Style { selector: "Button" background-color: "#111111" }
                Style { selector: ".primary" background-color: "#222222" }
                Button { class: "primary" text: "a" }
                Button { id: "ok" class: "primary" text: "b" }
                Button { background-color: "#999999" text: "c" }
            }
            Button { text: "outside" }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1, "重复解析不得叠加全局规则");
        apply_to_tree(&mut c);
        let buttons: Vec<&Component> = c[0].children.iter().filter(|x| x.tag == "Button").collect();
        assert_eq!(bg(buttons[0]).as_deref(), Some("#222222"));
        assert_eq!(bg(buttons[1]).as_deref(), Some("#222222"));
        assert_eq!(bg(buttons[2]).as_deref(), Some("#999999"), "inline 恒胜");
        assert_eq!(bg(&c[1]).as_deref(), Some("#000000"), "全局规则仍生效");
        clear_all();
    }

    /// 显式 `private: false` 让嵌套 Style 回归全局语义。
    #[test]
    fn explicit_private_false_keeps_nested_style_global() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            VLayout {
                Style { private: false selector: "Button" background-color: "#333333" }
            }
            HLayout { Button {} }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 1);
        apply_to_tree(&mut c);
        assert_eq!(bg(find_tag(&c[1].children, "Button").unwrap()).as_deref(), Some("#333333"));
        clear_all();
    }

    /// 顶层 `private: true` 是文件私有：只影响本次 `.ui` 的根树，不泄漏到其他视图。
    #[test]
    fn top_level_private_style_is_file_scoped() {
        let _g = super::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            Style { private: true selector: "Button" background-color: "#444444" }
            VLayout { Button {} }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        assert_eq!(rule_count(), 0);
        apply_to_tree(&mut c);
        assert_eq!(bg(find_tag(&c[0].children, "Button").unwrap()).as_deref(), Some("#444444"));

        let other = huiyu_gui_ui::tree::tokenizer::parse_layout(r#"VLayout { Button {} }"#);
        let mut other = other;
        capture_inline(&other);
        apply_to_tree(&mut other);
        assert_eq!(bg(find_tag(&other[0].children, "Button").unwrap()), None,
            "文件私有规则不得泄漏到其他 .ui 树");
        clear_all();
    }

    /// 容器私有规则按「根 id + 路径」隔离，同结构的其他 `.ui` 树不得命中。
    #[test]
    fn container_private_style_does_not_leak_across_views() {
        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"
            VLayout { Style { selector: "Button" background-color: "#555555" } Button {} }
        "##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        apply_to_tree(&mut c);
        assert_eq!(bg(find_tag(&c[0].children, "Button").unwrap()).as_deref(), Some("#555555"));

        let mut other = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&other);
        apply_to_tree(&mut other);
        assert_eq!(bg(find_tag(&other[0].children, "Button").unwrap()), None,
            "同路径但不同根 id 的视图不得命中私有规则");
        clear_all();
    }

    /// 启动期 token 晚于 `.ui` 解析安装时，缓存命中重放仍须展开 `var(--token)`（advice §1）。
    #[test]
    fn late_token_install_expands_on_cached_tree_replay() {
        let _g = TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        clear_all();
        let dsl = r##"Style { selector: ".brand" background-color: "var(--primary)" } VLayout { class: "brand" }"##;
        let mut c = huiyu_gui_ui::tree::tokenizer::parse_layout(dsl);
        capture_inline(&c);
        extract_dsl_styles(&mut c);
        apply_to_tree(&mut c);
        assert_eq!(bg(&c[0]).as_deref(), Some("var(--primary)"), "未装 token 时保留原文");

        let prev = style_tokens();
        let mut tokens = StyleTokens::new();
        tokens.insert("primary".into(), "#18A058".into());
        set_style_tokens(tokens);
        apply_to_tree(&mut c);
        assert_eq!(bg(&c[0]).as_deref(), Some("#18A058"), "后装 token 重放即展开");
        set_style_tokens(prev);
        clear_all();
    }

    /// 主题 token 变更订阅：换肤后集中通知一次，取消订阅后不再触发（advice §10）。
    #[test]
    fn token_change_listener_notifies_and_unsubscribes() {
        let _g = TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let prev = style_tokens();
        let base = style_tokens_listener_count();
        let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let h2 = hits.clone();
        let listener = on_style_tokens_changed(move || { h2.fetch_add(1, std::sync::atomic::Ordering::Relaxed); });
        let mut tokens = StyleTokens::new();
        tokens.insert("primary".into(), "#409EFF".into());
        set_style_tokens(tokens.clone());
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 1);
        set_style_tokens(tokens.clone());
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 1, "token 未变不通知");
        tokens.insert("primary".into(), "#7C5CE0".into());
        set_style_tokens(tokens);
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 2);
        drop(listener);
        assert_eq!(style_tokens_listener_count(), base, "Drop 后应注销");
        set_style_tokens(StyleTokens::new());
        assert_eq!(hits.load(std::sync::atomic::Ordering::Relaxed), 2);
        set_style_tokens(prev);
    }
}
