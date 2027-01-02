#[cfg(test)]
mod tests {
    use super::*;

    /// §76 回归：TB_SPECS 里的每个按钮索引都必须指向一个真实存在的 TB_* 常量；
    /// 且不存在「声明了常量却不在工具栏表里」的死按钮（防止再留 TB_LIST_TODO/TB_FULL 这类空壳）。
    #[test]
    fn toolbar_specs_and_constants_are_consistent() {
        let declared = [
            TB_H1, TB_FONTSIZE, TB_FONTFAM, TB_BOLD, TB_ITALIC, TB_UNDERLINE, TB_STRIKE,
            TB_COLOR, TB_HILITE, TB_LIST_BULLET, TB_LIST_ORDERED, TB_ALIGN_LEFT,
            TB_ALIGN_CENTER, TB_ALIGN_RIGHT, TB_ALIGN_JUSTIFY, TB_LINK, TB_IMAGE, TB_TABLE,
            TB_CODE, TB_QUOTE, TB_UNDO, TB_REDO,
        ];
        // 表内索引全部是已声明常量
        for spec in TB_SPECS {
            assert!(declared.contains(&spec.idx), "TB_SPECS 含未声明的按钮索引 {}", spec.idx);
        }
        // 已声明常量全部出现在表里（无死按钮）
        for idx in declared {
            assert!(TB_SPECS.iter().any(|s| s.idx == idx), "TB_* 常量 {} 未出现在工具栏表", idx);
        }
    }

    #[test]
    fn m41_rich_rebuild_keeps_document_style_and_undo() {
        let mut old = RichEditor::new();
        old.set_text("中文");
        old.push_history();
        old.text.push('字');
        old.typing_style.bold = true;
        old.cursor = 2;
        old.selection_start = Some(0);
        old.selection_end = Some(2);
        old.set_focused(true);
        old.scroll_y = 35.0;
        let mut fresh = RichEditor::new();
        fresh.restore_runtime_state(old.runtime_state_snapshot(&[]).unwrap());
        assert_eq!(fresh.text, "中文字");
        assert_eq!((fresh.cursor, fresh.selection_start, fresh.selection_end), (2, Some(0), Some(2)));
        assert!(fresh.typing_style.bold && fresh.is_focused && fresh.cursor_visible.get());
        assert_eq!(fresh.scroll_y, 35.0);
        fresh.undo();
        assert_eq!(fresh.text, "中文");
    }

    #[test]
    fn m41_rich_bound_document_and_history_belong_to_model() {
        for attr in ["text", "value"] {
            let mut old = RichEditor::new();
            old.set_text("原来的长内容");
            old.push_history();
            old.selection_start = Some(3);
            old.selection_end = Some(6);
            let mut fresh = RichEditor::new();
            fresh.set_attr(attr, "新");
            fresh.restore_runtime_state(old.runtime_state_snapshot(&[attr.into()]).unwrap());
            assert_eq!(fresh.text, "新");
            assert_eq!((fresh.cursor, fresh.selection_start, fresh.selection_end), (1, Some(1), Some(1)));
            assert!(fresh.undo_stack.is_empty() && fresh.redo_stack.is_empty());
        }
    }

    /// 构造一个单可视行、可无 render 反算光标的 RichEditor：手动播种 `dnd_positions`（绕过 `render` 测宽）。
    /// 行首屏幕 x = `x + 9`（padding 8 + border 1），第 i 个插入位屏 x = `x + 9 + i*char_w`。
    fn rich_ta(text: &str, x: f32, char_w: f32) -> RichEditor {
        let mut re = RichEditor::new();
        re.x = x;
        re.y = 0.0;
        re.width = 400.0;
        re.height = 300.0;
        re.border_width = Some(1.0);
        re.padding_left = 8.0;
        re.padding_top = 6.0;
        re.toolbar_height = 68.0;
        re.font_size = 14.0;
        re.line_height = 1.5;
        re.scroll_y = 0.0;
        re.text = text.to_string();
        re.cursor = 0;
        let text_x = re.content_text_x();
        let base_y = re.content_top() + re.padding_top - re.scroll_y;
        let lh = re.line_h();
        let n = text.chars().count();
        let positions: Vec<(f32, f32, f32)> =
            (0..=n).map(|i| (text_x + i as f32 * char_w, base_y, lh)).collect();
        re.dnd_positions = RefCell::new(positions);
        re
    }

    /// 行中部屏幕 y（落在 base_y 行带内）。
    fn mid_y(re: &RichEditor) -> f32 {
        let base_y = re.content_top() + re.padding_top - re.scroll_y;
        base_y + re.line_h() * 0.5
    }

    /// 命中：仅当按下落在非空选区内才报拖拽源，区外/无选区均不报。
    #[test]
    fn hit_drag_item_only_inside_selection() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4); // "bcd"，选区屏 x 范围 [19, 49]
        let y = mid_y(&ta);
        let hit = Widget::hit_drag_item(&ta, 30.0, y).expect("区内应按为选区源");
        assert_eq!(hit.1, "bcd");
        assert!(Widget::hit_drag_item(&ta, 5.0, y).is_none());
        let ta2 = rich_ta("abcde", 0.0, 10.0);
        assert!(Widget::hit_drag_item(&ta2, 30.0, mid_y(&ta2)).is_none());
    }

    /// 同源移动：选区 "bcd" 拖到首部→"bcdae"，拖到尾部→"aebcd"。
    #[test]
    fn same_widget_move_forward_and_backward() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let y = mid_y(&ta);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, y), DndAuto::Restructured);
        assert_eq!(ta.text, "bcdae");
        assert!(ta.selection_start.is_none() && ta.selection_end.is_none(), "移动后应清选区");

        let mut tb = rich_ta("abcde", 0.0, 10.0);
        tb.selection_start = Some(1);
        tb.selection_end = Some(4);
        let yb = mid_y(&tb);
        assert_eq!(tb.dnd_auto_drop(None, 59.0, yb), DndAuto::Restructured);
        assert_eq!(tb.text, "aebcd");
    }

    /// 落点落在选区内部→自我移动无意义，不接管。
    #[test]
    fn same_widget_drop_inside_selection_is_ignored() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let y = mid_y(&ta);
        assert_eq!(ta.dnd_auto_drop(None, 29.0, y), DndAuto::Ignored);
        assert_eq!(ta.text, "abcde", "不接管时文本不动");
    }

    /// 跨控件插入（复制）：在落点光标处插入拖来的文字。
    #[test]
    fn cross_widget_insert_at_caret() {
        let mut ta = rich_ta("XY", 200.0, 10.0); // 行首屏 x = 209
        let y = mid_y(&ta);
        assert!(ta.dnd_insert_text("bcd", 219.0, y), "应插入并返回需重绘");
        assert_eq!(ta.text, "XbcdY");
        assert!(ta.dnd_accepts_text());
    }

    /// 只读保护：只读框既不同源移动也不同跨控件插入。
    #[test]
    fn readonly_blocks_text_drag() {
        let mut ta = rich_ta("abcde", 0.0, 10.0);
        ta.is_readonly = true;
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let y = mid_y(&ta);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, y), DndAuto::Ignored);
        assert!(!ta.dnd_insert_text("zz", 9.0, y));
        assert_eq!(ta.text, "abcde");
    }

    #[test]
    fn table_merge_resolves_anchor_and_rejects_overlap() {
        let mut tb = TableBlock::new(0, 3, 3, 20.0);
        *tb.cell_mut(1, 1).unwrap() = "附注".into();
        assert!(tb.merge_cells(0, 0, 2, 2), "合法合并应成功");
        assert_eq!(tb.resolve_cell(1, 1), (0, 0), "被覆盖格焦点回落到锚点");
        assert_eq!(tb.cell(0, 0), "附注", "被吞并格文本以换行并入锚点");
        assert!(!tb.merge_cells(1, 1, 2, 2), "与既有合并区重叠应拒绝");
        assert!(!tb.merge_cells(2, 2, 2, 2), "越界合并应拒绝");
        assert_eq!(tb.resolve_cell(2, 2), (2, 2));
    }

    #[test]
    fn table_column_weights_drive_pixel_widths() {
        let mut tb = TableBlock::new(0, 1, 3, 20.0);
        assert!(tb.set_col_boundary(1, 60.0, 40.0));
        assert!(tb.set_col_boundary(2, 40.0, 100.0));
        let w = tb.col_pixel_widths(200.0);
        assert_eq!(w.len(), 3);
        assert!((w[0] - 60.0).abs() < 0.01);
        assert!((w[1] - 40.0).abs() < 0.01);
        assert!((w[2] - 100.0).abs() < 0.01);
        assert!(!tb.set_col_boundary(0, 1.0, 1.0), "边界 0 不是可拖拽竖线");
    }

    #[test]
    fn cell_enter_inserts_newline_without_moving_document_cursor() {
        let mut ed = RichEditor::new();
        ed.insert_table(2, 2);
        let anchor = ed.table_focus.unwrap().0;
        let doc_cursor = ed.cursor;
        ed.handle_char_input('a');
        ed.handle_key("Enter", Default::default());
        ed.handle_char_input('b');
        assert_eq!(ed.table_at(anchor).unwrap().cell(0, 0), "a\nb", "单元格内应支持换行");
        assert_eq!(ed.cursor, doc_cursor, "单元格编辑不得移动主文档光标");
    }

    #[test]
    fn column_drag_state_can_begin_and_end() {
        let mut ed = RichEditor::new();
        ed.insert_table(2, 2);
        let anchor = ed.table_focus.unwrap().0;
        ed.begin_col_drag(anchor, 1);
        assert_eq!(ed.table_col_drag, Some((anchor, 1)));
        assert!(ed.end_col_drag());
        assert!(ed.table_col_drag.is_none());
        assert!(!ed.end_col_drag());
    }

}
