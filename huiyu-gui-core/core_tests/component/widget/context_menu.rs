#[cfg(test)]
mod item_select_tests {
    use super::*;

    fn menu_with(items: Vec<ContextMenuItem>) -> ContextMenu {
        let mut m = ContextMenu::new(0.0, 0.0, 160.0, MENU_ITEM_H * items.len() as f32);
        m.set_items(items);
        m.show();
        m
    }

    #[test]
    fn leaf_command_is_carried_in_select_action() {
        // 逐项 @select 烘进 command：命中叶子时应随 Select 动作带出，供 child_handler 直投。
        let m = menu_with(vec![
            ContextMenuItem::leaf("复制").with_command("on_copy"),
            ContextMenuItem::leaf("粘贴").with_command("on_paste"),
        ]);
        match m.menu_click(10.0, MENU_ITEM_H + 4.0, 800.0, 600.0) {
            MenuClickAction::Select { label, index, command } => {
                assert_eq!(label, "粘贴");
                assert_eq!(index, 1);
                assert_eq!(command.as_deref(), Some("on_paste"));
            }
            other => panic!("应命中叶子项，实得 {other:?}"),
        }
    }

    #[test]
    fn leaf_without_command_falls_back_to_menu_level() {
        // 未声明逐项 @select：command=None，派发处不设 child_handler → 回落菜单级路由。
        let m = menu_with(vec![ContextMenuItem::leaf("仅菜单级")]);
        match m.menu_click(10.0, 4.0, 800.0, 600.0) {
            MenuClickAction::Select { command, .. } => assert!(command.is_none()),
            other => panic!("应命中叶子项，实得 {other:?}"),
        }
    }

    #[test]
    fn branch_click_does_not_select_even_with_command() {
        // 分支项即使带了 command 也不派发（保持展开），command 只在叶子命中时带出。
        let m = menu_with(vec![ContextMenuItem::branch(
            "更多",
            vec![ContextMenuItem::leaf("子项").with_command("on_child")],
        )]);
        match m.menu_click(10.0, 4.0, 800.0, 600.0) {
            MenuClickAction::Branch => {}
            other => panic!("分支项点击应保持展开，实得 {other:?}"),
        }
    }
}
