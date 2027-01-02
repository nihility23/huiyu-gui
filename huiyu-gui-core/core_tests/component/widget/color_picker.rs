#[cfg(test)]
mod keyboard_edit_tests {
    use super::*;
    use crate::component::widget::widget_trait::{Widget, WidgetPtr, WidgetRegistry};

    fn picker() -> ColorPicker { ColorPicker::new(0.0, 0.0, 48.0, 24.0) }

    #[test]
    fn hex_field_commit_rewrites_color_and_returns_hex() {
        let mut p = picker();
        assert!(p.begin_edit(0));
        p.edit_buffer = "#FF0000".into();
        p.edit_cursor = 7;
        let hex = p.commit_edit().expect("合法 hex 应提交成功");
        assert_eq!(hex, "#FF0000");
        assert_eq!(p.current_hex(), "#FF0000");
        assert!(!p.is_editing());
    }

    #[test]
    fn rgb_field_commit_only_changes_selected_channel() {
        let mut p = picker();
        p.format = CpFormat::Rgb;
        p.set_hex("#000000");
        assert!(p.begin_edit(1));
        p.edit_buffer = "128".into();
        p.edit_cursor = 3;
        assert!(p.commit_edit().is_some());
        assert_eq!(p.current_rgb(), (0, 128, 0));
    }

    #[test]
    fn alpha_field_commit_rewrites_alpha() {
        let mut p = picker();
        p.set_hex("#1677FF");
        assert!(p.begin_edit(1)); // Hex：数值格 0 + 透明度格 1（与 value_box_rects 同序）
        p.edit_buffer = "50".into();
        p.edit_cursor = 2;
        assert!(p.commit_edit().is_some());
        assert!(p.current_hex().ends_with("80"), "50% ≈ 0x80，实得 {}", p.current_hex());

        // RGB/HSB 的透明度格索引为 3，不能与数值格混用。
        let mut p = picker();
        p.format = CpFormat::Rgb;
        assert!(p.begin_edit(3));
        assert_eq!(p.edit_buffer, "100"); // 默认 a=1 → 100%
    }

    #[test]
    fn cancel_edit_discards_input_and_rejects_out_of_range_field() {
        let mut p = picker();
        p.set_hex("#1677FF");
        assert!(p.begin_edit(0));
        p.edit_buffer = "#000000".into();
        assert!(p.cancel_edit());
        assert_eq!(p.current_hex(), "#1677FF");
        assert!(!p.is_editing());
        assert!(!p.begin_edit(99), "越界字段不得进入编辑");
        assert!(!p.is_editing());
    }

    #[test]
    fn cursor_editing_insert_backspace_and_move() {
        let mut p = picker();
        assert!(p.begin_edit(0));
        p.edit_buffer.clear();
        p.edit_cursor = 0;
        assert!(p.edit_insert('a'));
        assert!(p.edit_insert('b'));
        assert_eq!(p.edit_buffer, "ab");
        assert!(p.edit_backspace());
        assert_eq!(p.edit_buffer, "a");
        assert!(p.edit_move(-1));
        assert_eq!(p.edit_cursor, 0);
        assert!(!p.edit_move(-1), "左移越界应无变化");
    }

    #[test]
    fn edit_buffer_is_shared_with_overlay_render_state() {
        let mut p = picker();
        assert!(p.begin_edit(0));
        assert!(p.edit_insert('F'));
        let st = p.edit_state.lock().unwrap();
        assert_eq!(st.as_ref().map(|(f, b)| (*f, b.as_str())), Some((0, "#1677FFF")));
    }

    #[test]
    fn registry_enter_commits_and_emits_change() {
        let mut p = picker();
        p.is_expanded = true;
        assert!(p.begin_edit(0));
        p.edit_buffer = "#00FF00".into();
        p.edit_cursor = 7;
        p.sync_visual();
        let ptr: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(p) as Box<dyn Widget>));
        let mut reg = WidgetRegistry::new();
        reg.insert(9, ptr.clone());

        let events = reg.handle_key_event("Enter", Default::default());
        assert_eq!(events.len(), 1, "Enter 应提交编辑并派发一条 Change");
        let g = ptr.lock().unwrap();
        let cp = g.as_any().downcast_ref::<ColorPicker>().unwrap();
        assert_eq!(cp.current_hex(), "#00FF00");
        assert!(!cp.is_editing());
    }

    #[test]
    fn registry_routes_char_input_to_expanded_editing_picker() {
        let mut p = picker();
        p.is_expanded = true;
        assert!(p.begin_edit(0));
        let base_len = p.edit_buffer.len();
        let ptr: WidgetPtr = std::sync::Arc::new(std::sync::Mutex::new(Box::new(p) as Box<dyn Widget>));
        let mut reg = WidgetRegistry::new();
        reg.insert(7, ptr.clone());

        let events = reg.handle_char_input('A');
        assert_eq!(events.len(), 1, "编辑中字符应被截获，不再走空格激活/搜索");
        let g = ptr.lock().unwrap();
        let cp = g.as_any().downcast_ref::<ColorPicker>().unwrap();
        assert_eq!(cp.edit_buffer.len(), base_len + 1);
        assert!(cp.edit_buffer.ends_with('A'));
    }
}
