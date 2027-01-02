#[cfg(test)]
mod tests {
    use super::*;

    fn bar_with_two_menus() -> MenuBar {
        let mut mb = MenuBar::new(0.0, 0.0, 400.0);
        mb.add_menu(MenuItem::new("File").with_submenu(vec![MenuItem::new("New"), MenuItem::new("Open")]));
        mb.add_menu(MenuItem::new("Edit").with_submenu(vec![MenuItem::new("Cut"), MenuItem::new("Copy")]));
        mb
    }

    #[test]
    fn hover_top_opens_submenu() {
        let mut mb = bar_with_two_menus();
        // "File" 列：menu_width=4*10+20=60，x∈[0,60]，y∈[0,30]
        let (base, _panel, action) = mb.handle_mouse_move(10.0, 15.0, 1);
        assert!(base, "展开应标记菜单栏重绘");
        assert!(matches!(action, MenuBarHoverAction::Register(_)), "滑过带子菜单的顶级项应注册下拉");
        assert_eq!(mb.open_menu_index, Some(0));
        assert!(mb.is_open());
    }

    #[test]
    fn hover_sibling_switches() {
        let mut mb = bar_with_two_menus();
        mb.handle_mouse_move(10.0, 15.0, 1); // 先展开 File(0)
        // "Edit" 列：x∈[60,120]
        let (_base, _panel, action) = mb.handle_mouse_move(80.0, 15.0, 1);
        assert!(matches!(action, MenuBarHoverAction::Register(_)), "滑过相邻顶级项应重注册切换");
        assert_eq!(mb.open_menu_index, Some(1));
    }

    #[test]
    fn hover_panel_keeps_open_and_highlights_item() {
        let mut mb = bar_with_two_menus();
        mb.handle_mouse_move(10.0, 15.0, 1); // 展开 File(0)，面板 y∈[30,30+2*25]
        // 面板内第一项 (x∈[0,150], y∈[30,55])
        let (_base, panel, action) = mb.handle_mouse_move(20.0, 40.0, 1);
        assert!(matches!(action, MenuBarHoverAction::None), "面板内不应改变 Overlay");
        assert!(panel, "子项悬停变化应标记面板重绘");
        assert_eq!(mb.open_menu_index, Some(0), "面板内保持展开");
        assert_eq!(mb.hovered_item_index, Some((0, 0)));
    }

    #[test]
    fn leaving_bar_and_panel_closes() {
        let mut mb = bar_with_two_menus();
        mb.handle_mouse_move(10.0, 15.0, 1); // 展开
        // 远离菜单栏与面板
        let (base, _panel, action) = mb.handle_mouse_move(350.0, 300.0, 1);
        assert!(matches!(action, MenuBarHoverAction::Unregister), "离开应收起");
        assert!(base);
        assert!(!mb.is_open());
    }

    #[test]
    fn hover_item_without_submenu_closes_open() {
        let mut mb = MenuBar::new(0.0, 0.0, 400.0);
        mb.add_menu(MenuItem::new("File").with_submenu(vec![MenuItem::new("New")]));
        mb.add_menu(MenuItem::new("Help")); // 无子菜单
        mb.handle_mouse_move(10.0, 15.0, 1); // 展开 File(0)
        // "Help" 列：File width=60，Help x∈[60,60+ (4*10+20)=120]
        let (_base, _panel, action) = mb.handle_mouse_move(80.0, 15.0, 1);
        assert!(matches!(action, MenuBarHoverAction::Unregister), "滑过无子菜单项应收起当前展开");
        assert!(!mb.is_open());
    }

    /// BUG-003 旁证：示例页 `menu_toolbar_api.ui` 的三个顶级菜单必须都带子项，
    /// 且逐项悬停都能展开。此测试钉住「首项 submenu 未丢」——真正的 BUG-003 根因在
    /// registry 的 overlay bounds / 点击路由（见 widget_trait 的同名回归测试）。
    #[test]
    fn dsl_menu_toolbar_first_menu_has_submenu_and_expands() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;
        use crate::component::widget::widget_trait::create_widget;
        use huiyu_gui_ui::tree::locate::LayoutResult;

        let dsl = r#"MenuBar { id: "main_menu" width: match_parent height: 30px
            Menu { label: "文件"
                MenuItem { label: "新建" shortcut: "Ctrl+N" @click: "on_menu_new" }
                MenuItem { label: "打开" shortcut: "Ctrl+O" @click: "on_menu_open" }
                MenuSeparator { }
                MenuItem { label: "退出" shortcut: "Alt+F4" @click: "on_menu_exit" }
            }
            Menu { label: "编辑"
                MenuItem { label: "复制" @click: "on_menu_copy" }
                MenuItem { label: "粘贴" @click: "on_menu_paste" }
                MenuSeparator { }
                MenuItem { label: "高级查找" enabled: false }
            }
            Menu { label: "视图" }
        }"#;
        let comps = parse_layout(dsl);
        let layout = LayoutResult {
            id: comps[0].id, name: comps[0].tag.clone(),
            x: 0.0, y: 0.0, width: 600.0, height: 30.0, children: Vec::new(),
        };
        let ptr = create_widget(&comps[0], &layout, 1.0).expect("应建出 MenuBar");

        // 三个顶级菜单；文件/编辑各有 4 个子项，视图无子项。
        {
            let g = ptr.lock().unwrap();
            let mb = g.as_any().downcast_ref::<MenuBar>().unwrap();
            assert_eq!(mb.get_menu_count(), 3, "应解析出三个顶级菜单");
            let subs: Vec<usize> = mb.get_menus().iter().map(|m| m.submenu.as_ref().map(|s| s.len()).unwrap_or(0)).collect();
            assert_eq!(subs, vec![4, 4, 0], "首项「文件」不得丢子菜单: {:?}", subs);
        }

        // 逐一滑过「文件」「编辑」都应展开；视图无子项则保持收起。
        for idx in 0..2 {
            let mut g = ptr.lock().unwrap();
            let mb = g.as_any_mut().downcast_mut::<MenuBar>().unwrap();
            mb.close_menu();
            // 首项 x∈[0, w0]，次项从 w0 起；取各列中点的屏幕 y=15。
            let (mx, w0) = {
                let w_file = mb.menu_width("文件");
                (if idx == 0 { w_file / 2.0 } else { w_file + mb.menu_width("编辑") / 2.0 }, w_file)
            };
            let _ = w0;
            let (_base, _panel, action) = mb.handle_mouse_move(mx, 15.0, 1);
            assert!(matches!(action, MenuBarHoverAction::Register(_)), "菜单 {} 滑过应展开", idx);
            assert_eq!(mb.open_menu_index, Some(idx), "菜单 {} 应处于展开态", idx);
        }
    }
}
