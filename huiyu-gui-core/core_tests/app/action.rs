#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_shortcut_matches_combo_key_label() {
        // 单字母小写 + 前缀固定顺序 Ctrl/Shift/Alt。
        assert_eq!(normalize_shortcut("Ctrl+S"), Shortcut::Ctrl(ShortcutKey::Char('s')));
        assert_eq!(normalize_shortcut("ctrl+s"), Shortcut::Ctrl(ShortcutKey::Char('s')));
        assert_eq!(normalize_shortcut("Shift+Ctrl+D"), Shortcut::CtrlShift(ShortcutKey::Char('d')));
        assert_eq!(normalize_shortcut("Alt F4"), Shortcut::Alt(ShortcutKey::F(4)));
        assert_eq!(normalize_shortcut("Control+F12"), Shortcut::Ctrl(ShortcutKey::F(12)));
        // 命名键与运行期对齐。
        assert_eq!(normalize_shortcut("Ctrl+Enter"), Shortcut::Ctrl(ShortcutKey::Enter));
        assert_eq!(normalize_shortcut("Ctrl+ArrowLeft"), Shortcut::Ctrl(ShortcutKey::ArrowLeft));
        // cmd/meta 兜底映射到 Ctrl。
        assert_eq!(normalize_shortcut("Cmd+K"), Shortcut::Ctrl(ShortcutKey::Char('k')));
        // 规范编码与事件 value 一致。
        assert_eq!(normalize_shortcut("Shift+Ctrl+D").to_string(), "Ctrl+Shift+d");
    }

    #[test]
    fn register_and_get_roundtrip_keeps_first_on_dup() {
        // 用**唯一 id**（进程级表、并行测试共享）规避跨测试串扰，不做大范围 clear（否则会抹掉
        // `widget_factory` 侧并发登记的条目）。
        let id = "__k3_roundtrip_action__";
        let first = ActionDef {
            id: id.into(),
            text: "保存".into(),
            shortcut: Some("Ctrl+S".into()),
            handler: "on_save".into(),
            owner: "view_a".into(),
        };
        assert!(register_action(first.clone()), "首次登记应生效");
        assert_eq!(get_action(id), Some(first.clone()));
        // 重复 id ⇒ 保留先者（handler 仍是 on_save），返回 false。
        let later = ActionDef {
            handler: "on_other".into(),
            ..first.clone()
        };
        assert!(!register_action(later), "重复 id 应被忽略");
        assert_eq!(get_action(id).unwrap().handler, "on_save");
        // 完全相同的重复登记（同一定义重跑构建期 pass）静默幂等。
        assert!(!register_action(first), "相同定义重复登记应幂等返回 false");
    }

    #[test]
    fn unregister_actions_of_view_removes_only_that_owner() {
        register_action(ActionDef {
            id: "__k3_owner_a1__".into(),
            text: "A".into(),
            shortcut: None,
            handler: "ha".into(),
            owner: "owner_a".into(),
        });
        register_action(ActionDef {
            id: "__k3_owner_b1__".into(),
            text: "B".into(),
            shortcut: None,
            handler: "hb".into(),
            owner: "owner_b".into(),
        });
        unregister_actions_of_view("owner_a");
        assert!(get_action("__k3_owner_a1__").is_none());
        assert!(get_action("__k3_owner_b1__").is_some());
    }
}
