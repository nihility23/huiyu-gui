#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitelist_lists_only_keyboard_semantic_widgets() {
        for t in [
            "Button", "Input", "TextArea", "RichEditor", "Code", "Select", "DatePicker", "ColorPicker",
            "Cascader", "TreeSelect", "CheckBox", "Switch", "Radio", "Slider", "Link", "List", "Tree",
            "Table", "Tab",
        ] {
            assert!(is_focusable_tag(t), "{t} 应为可聚焦");
        }
        // 非交互 / 无键盘语义件不入白名单。
        for t in ["Label", "Image", "Divider", "Icon", "VLayout", "HLayout", "ScrollView", "Progress", "Loading", "TimePicker"] {
            assert!(!is_focusable_tag(t), "{t} 不应为可聚焦");
        }
    }

    #[test]
    fn generic_ring_skips_self_drawn_focus_borders() {
        // 会被置 is_focused、自绘聚焦边界的件：不画通用环（与 set_widget_focused_state 口径一致）。
        for t in ["Input", "TextArea", "RichEditor", "Code", "Select"] {
            assert!(!needs_generic_focus_ring(t), "{t} 自绘焦点边界，应跳过通用环");
        }
        // 其余可聚焦件（无自带焦点态）：一律画通用环，否则 Tab 后无视觉反馈。
        for t in ["Button", "CheckBox", "Switch", "Radio", "Link", "List", "Tree", "Table", "Tab", "DatePicker", "Slider"] {
            assert!(needs_generic_focus_ring(t), "{t} 应画通用焦点环");
        }
        // 非可聚焦件：不画环。
        assert!(!needs_generic_focus_ring("Label"));
    }

    #[test]
    fn focus_ring_needs_keyboard_origin() {
        // 鼠标来源（含「点表行把焦点丢给整表」）：不画环。
        assert!(!focus_ring_should_draw(false, Some(7), None));
        // 键盘来源、无模态：画。
        assert!(focus_ring_should_draw(true, Some(7), None));
        // 无焦点：不画。
        assert!(!focus_ring_should_draw(true, None, None));
    }

    #[test]
    fn focus_ring_is_trapped_by_modal_scope() {
        let scope = [7u64, 9];
        // 模态在场：栈顶作用域内的件照画，背景件不画（遮罩压不暗环 = 屏幕上多出蓝矩形）。
        assert!(focus_ring_should_draw(true, Some(7), Some(&scope)));
        assert!(!focus_ring_should_draw(true, Some(42), Some(&scope)));
        // 作用域为空（宿主未登记可聚焦内部件）：模态期间一律不画。
        assert!(!focus_ring_should_draw(true, Some(7), Some(&[])));
    }

    #[test]
    fn keyboard_activation_sets_are_narrow_and_disjoint_from_text() {
        assert!(enter_activates_tag("Button"));
        assert!(enter_activates_tag("Link"));
        assert!(!enter_activates_tag("Select")); // Select 的 Enter 走既有展开项选中
        assert!(!enter_activates_tag("TextArea")); // 文本件 Enter 换行
        assert!(space_activates_tag("CheckBox"));
        assert!(space_activates_tag("Button"));
        assert!(!space_activates_tag("Input")); // 空格须留给打字
        assert!(!space_activates_tag("TextArea"));
    }

    #[test]
    fn tab_indent_pass_through_covers_multiline_text() {
        assert!(eats_tab_for_indent_tag("TextArea"));
        assert!(eats_tab_for_indent_tag("RichEditor"));
        assert!(eats_tab_for_indent_tag("Code"));
        // 单行 Input 不吃 Tab（Tab 用于移焦）。
        assert!(!eats_tab_for_indent_tag("Input"));
        assert!(!eats_tab_for_indent_tag("Button"));
    }
}
