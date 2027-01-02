#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m41_rebuild_keeps_editor_state_and_empty_text() {
        let mut old = TextArea::new();
        old.text = "中文abc".into();
        old.cursor = 3;
        old.selection_start = Some(1);
        old.selection_end = Some(4);
        old.scroll_y = 42.0;
        old.set_focused(true);
        old.editing = true;
        old.ime_preedit = Some("拼".into());
        let mut fresh = TextArea::new();
        fresh.restore_runtime_state(old.runtime_state_snapshot(&[]).unwrap());
        assert_eq!((&fresh.text, fresh.cursor, fresh.selection_start, fresh.selection_end), (&old.text, 3, Some(1), Some(4)));
        assert_eq!(fresh.scroll_y, 42.0);
        assert!(fresh.is_focused && fresh.editing && fresh.cursor_visible.get());
        assert_eq!(fresh.ime_preedit.as_deref(), Some("拼"));
        old.text.clear();
        fresh.restore_runtime_state(old.runtime_state_snapshot(&[]).unwrap());
        assert!(fresh.text.is_empty());
        assert_eq!(fresh.cursor, 0);
    }

    #[test]
    fn m41_bound_text_wins_and_indices_are_clamped() {
        for attr in ["text", "value"] {
            let mut old = TextArea::new();
            old.set_text("旧内容较长");
            old.selection_start = Some(2);
            old.selection_end = Some(6);
            let mut fresh = TextArea::new();
            fresh.set_attr(attr, "新");
            fresh.restore_runtime_state(old.runtime_state_snapshot(&[attr.into()]).unwrap());
            assert_eq!(fresh.text, "新");
            assert_eq!((fresh.cursor, fresh.selection_start, fresh.selection_end), (1, Some(1), Some(1)));
        }
    }
    use std::sync::{Arc, Mutex};
    use crate::component::widget::widget_trait::{WidgetPtr, WidgetRegistry};
    use crate::event::EventType;

    /// 构造一个单可视行、可无 render 反算光标的 TextArea：行首屏幕 x = `x + 9`，第 j 个插入位屏幕 x = `x + 9 + j*char_w`。
    /// （padding 8 + border 1 = 9；缓存手播，绕过 `render` 测宽）
    fn line_ta(text: &str, x: f32, char_w: f32) -> TextArea {
        let mut ta = TextArea::new();
        ta.x = x;
        ta.y = 0.0;
        ta.width = 100.0;
        ta.height = 20.0;
        ta.padding_left = 8.0;
        ta.padding_right = 8.0;
        ta.padding_top = 8.0;
        ta.padding_bottom = 8.0;
        ta.border_width = None;
        ta.font_size = 10.0;
        ta.line_height = 1.0;
        ta.scroll_y = 0.0;
        ta.wrap = false;
        ta.text = text.to_string();
        ta.cursor = 0;
        let n = text.chars().count();
        let char_x: Vec<f32> = (0..=n).map(|j| j as f32 * char_w).collect();
        ta.cached_layout = RefCell::new(vec![CachedTextRow { global_start: 0, char_x }]);
        ta
    }

    /// 命中：仅当按下落在非空选区内才报拖拽源，区外/无选区均不报。
    #[test]
    fn hit_drag_item_only_inside_selection() {
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4); // "bcd"，选区屏 x 范围 [19, 49]
        // 区内 (30,13) → 源，携选区文本
        let hit = Widget::hit_drag_item(&ta, 30.0, 13.0).expect("区内应按为选区源");
        assert_eq!(hit.1, "bcd");
        // 区外 (5,13) 与无选区均不报
        assert!(Widget::hit_drag_item(&ta, 5.0, 13.0).is_none());
        let ta2 = line_ta("abcde", 0.0, 10.0);
        assert!(Widget::hit_drag_item(&ta2, 30.0, 13.0).is_none());
    }

    /// 同源移动：选区 "bcd" 拖到首部→"bcdae"，拖到尾部→"aebcd"，删后索引前移量据此校正。
    #[test]
    fn same_widget_move_forward_and_backward() {
        // 拖到光标 0 之前（首部）
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, 13.0), DndAuto::Restructured);
        assert_eq!(ta.text, "bcdae");
        assert!(ta.selection_start.is_none() && ta.selection_end.is_none(), "移动后应清选区");

        // 拖到末尾（光标 5）
        let mut tb = line_ta("abcde", 0.0, 10.0);
        tb.selection_start = Some(1);
        tb.selection_end = Some(4);
        assert_eq!(tb.dnd_auto_drop(None, 59.0, 13.0), DndAuto::Restructured);
        assert_eq!(tb.text, "aebcd");
    }

    /// 落点落在选区内部→自我移动无意义，不接管（交应用侧 `@drop`）。
    #[test]
    fn same_widget_drop_inside_selection_is_ignored() {
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        assert_eq!(ta.dnd_auto_drop(None, 29.0, 13.0), DndAuto::Ignored); // 光标 2 在 [1,4] 内
        assert_eq!(ta.text, "abcde", "不接管时文本不动");
    }

    /// 跨控件插入（复制）：在落点光标处插入拖来的文字，有选区先替换。
    #[test]
    fn cross_widget_insert_at_caret() {
        let mut ta = line_ta("XY", 200.0, 10.0); // 行首屏 x = 209
        assert!(ta.dnd_insert_text("bcd", 219.0, 13.0), "应插入并返回需重绘");
        assert_eq!(ta.text, "XbcdY");
        assert!(ta.dnd_accepts_text());
    }

    /// 只读保护：只读框既不同源移动也不同跨控件插入（不污染数据）。
    #[test]
    fn readonly_blocks_text_drag() {
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.is_readonly = true;
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        assert_eq!(ta.dnd_auto_drop(None, 9.0, 13.0), DndAuto::Ignored);
        assert!(!ta.dnd_insert_text("zz", 9.0, 13.0));
        assert_eq!(ta.text, "abcde");
    }

    /// 总线端到端·同源移动：只写 `draggable`（无 `drop-target`）也能拖选区到光标处就地搬运。
    #[test]
    fn bus_same_widget_drag_release_moves() {
        let mut reg = WidgetRegistry::new();
        let mut ta = line_ta("abcde", 0.0, 10.0);
        ta.selection_start = Some(1);
        ta.selection_end = Some(4);
        let ptr: WidgetPtr = Arc::new(Mutex::new(Box::new(ta) as Box<dyn Widget>));
        reg.insert(20, ptr.clone());
        reg.set_drag_caps(20, true, false);

        reg.drag_begin_at(30.0, 13.0); // 落在选区内
        assert_eq!(reg.drag_source(), Some(20));
        let _ = reg.drag_move_events(9.0, 13.0); // 越过阈值→激活
        let evs = reg.drag_release_events(9.0, 13.0);
        assert!(evs.iter().any(|e| e.event_type == EventType::Drop), "同源应发 Drop");
        // 残余：落地后总线按快照补发 `@input`（与逐键输入同一条绑定链路），且排在 Drop 之后。
        let drop_at = evs.iter().position(|e| e.event_type == EventType::Drop).unwrap();
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("同源移动应补发 @input");
        assert!(
            evs.iter().position(|e| e.event_type == EventType::Input).unwrap() > drop_at,
            "@input 须排在 Drop 之后"
        );
        assert_eq!(input.widget_id, 20);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("bcdae"), "@input 携拖拽后全文");

        assert_eq!(ptr.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().text, "bcdae");
        assert!(reg.take_dnd_reorder().is_none(), "文字移动为 Restructured，不入模型回写队");
    }

    /// 总线端到端·跨控件复制：源 A 选区拖到目标 B（`drop-target`）→ B 插入、A 不变（复制语义）。
    #[test]
    fn bus_cross_widget_drag_release_copies() {
        let mut reg = WidgetRegistry::new();
        let mut a = line_ta("abcde", 0.0, 10.0);
        a.selection_start = Some(1);
        a.selection_end = Some(4);
        let pa: WidgetPtr = Arc::new(Mutex::new(Box::new(a) as Box<dyn Widget>));
        reg.insert(30, pa.clone());
        reg.set_drag_caps(30, true, false);

        let b = line_ta("XY", 200.0, 10.0);
        let pb: WidgetPtr = Arc::new(Mutex::new(Box::new(b) as Box<dyn Widget>));
        reg.insert(31, pb.clone());
        reg.set_drag_caps(31, false, true); // 仅为落点

        reg.drag_begin_at(30.0, 13.0);
        let _ = reg.drag_move_events(210.0, 13.0);
        let evs = reg.drag_release_events(219.0, 13.0); // 落在 B 光标 1
        let drop = evs.iter().find(|e| e.event_type == EventType::Drop).expect("跨控件应发 Drop");
        assert_eq!(drop.widget_id, 31);
        // 残余：跨控件复制同样补发 `@input`，且挂**目标**控件 id。
        let input = evs.iter().find(|e| e.event_type == EventType::Input).expect("跨控件复制应补发 @input");
        assert_eq!(input.widget_id, 31);
        assert_eq!(input.value.as_ref().and_then(|v| v.as_str()), Some("XbcdY"));

        assert_eq!(pb.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().text, "XbcdY", "目标应收到副本");
        assert_eq!(pa.lock().unwrap().as_any().downcast_ref::<TextArea>().unwrap().text, "abcde", "源不变（复制）");
    }

    // ===== ：焦点在别处时程序化改文本、无 render 的滚到末尾/光标 =====

    /// 现状钉住：未聚焦 + `scroll-on-set` 缺省 keep 时，`set_text` 把光标移到文末，但
    /// 既不动 `scroll_y` 也不动 `auto_scroll_cursor`（光标与视图可以矛盾，正是本缺口的根子）。
    #[test]
    fn set_text_keeps_view_when_unfocused_and_keep() {
        let mut ta = TextArea::new();
        ta.scroll_y = 30.0;
        assert_eq!(ta.scroll_on_set, "keep", "缺省应为 keep");
        ta.set_text("一\n二\n三\n四\n五\n六");
        assert_eq!(ta.cursor, 11, "set_text 应把光标移到文末（6 字符 + 5 换行）");
        assert_eq!(ta.scroll_y, 30.0, "未聚焦且 keep 时视图原地不动");
        assert_eq!(ta.auto_scroll_cursor, 0, "keep 不认领光标跟随基线");
    }

    /// 构造一个多行、可无 render 算滚动的 TextArea：wrap=false，每行 1 字，缓存手播。
    /// `max_scroll_cache` = 内容总高 - 可视高；`cached_layout` 每行一行首索引。
    fn multiline_ta(lines: usize) -> TextArea {
        let mut ta = TextArea::new();
        ta.font_size = 10.0;
        ta.line_height = 1.0;
        ta.height = 60.0; // visible_h = 60 - 8 - 8 - 2 = 42
        ta.padding_top = 8.0;
        ta.padding_bottom = 8.0;
        ta.border_width = None;
        ta.wrap = false;
        let text: String = (0..lines).map(|i| ((b'a' + i as u8) as char).to_string() + "\n").collect();
        let text = text.trim_end().to_string();
        ta.text = text.clone();
        // 每行一个可视行：行 k 首字符索引 = k*2（字符 + 换行），行内 1 字（char_x 长 2）
        let rows: Vec<CachedTextRow> = (0..lines)
            .map(|k| CachedTextRow { global_start: k * 2, char_x: vec![0.0, 6.0] })
            .collect();
        ta.cached_layout = RefCell::new(rows);
        ta.max_scroll_cache.set((lines as f32 * 10.0 - 42.0).max(0.0));
        ta
    }

    /// `scroll_to_end` 无 render：把一个越过上界的定值交给每帧 clamp，断言其钳到新底（等价于“到底”）。
    #[test]
    fn scroll_to_end_lands_at_bottom_without_render() {
        let mut ta = multiline_ta(6); // max_scroll_cache = 60 - 42 = 18
        ta.cursor = 0;
        ta.scroll_to_end();
        let max = ta.max_scroll_cache.get();
        assert!(ta.scroll_y >= max, "应越过上界，借下一帧 clamp(0,新max) 落到底");
        assert_eq!(ta.scroll_y.clamp(0.0, max), max, "钳位后即真正底部");
        assert_eq!(ta.auto_scroll_cursor, ta.cursor, "到底同时认领跟随基线，防下一帧拉回");
        assert_eq!(ta.scroll_y, max, "落底值必须有界，不得留 1e7 哨兵把文字推出裁剪区");
    }

    /// `scroll_to_cursor` 无 render：光标在第 6 行（索引 10）时，按缓存可视行 5 跟光标，与 `update_scroll` 同公式。
    #[test]
    fn scroll_to_cursor_follows_wrapped_row_without_render() {
        let mut ta = multiline_ta(6);
        ta.cursor = 10; // 第 6 行行首（ri=5），cursor_y = 50；visible_h=42 → scroll = 50+10-42 = 18（钳至 max=18）
        ta.scroll_to_cursor();
        assert_eq!(ta.scroll_y, 18.0, "滚到光标行，钳位后与到底一致（末行）");
        assert_eq!(ta.auto_scroll_cursor, 10, "滚到光标后认领该光标");
    }

    /// `scroll-on-set: end`：写完直接落 “到底”（哨兵值）；`scroll-on-set: caret`：写完跟光标。
    #[test]
    fn scroll_on_set_drives_view_after_set_text() {
        let mut ta = multiline_ta(6);
        ta.scroll_on_set = "end".to_string();
        ta.cursor = 0;
        ta.set_text("a\nb\nc\nd\ne\nf"); // 未变长，但 keep→end 后应哨兵越界
        assert!(ta.scroll_y >= ta.max_scroll_cache.get(), "end 应越界待钳到底");

        let mut tb = multiline_ta(6);
        tb.scroll_on_set = "caret".to_string();
        tb.set_text("a\nb\nc\nd\ne\nf"); // set_text 把光标置文末 (11)，回退逻辑行(缓存行号越界→回退逻辑行)
        assert!(tb.scroll_y > 0.0, "caret 应跟光标离开顶部");
    }

    /// 绑定重放（运行控制台的 `value: {{output_text}}`）亦须遵守 `scroll-on-set: end`，
    /// 且不变文本不重复滚动，避免每帧标脏造成刷新抖动。
    #[test]
    fn scroll_on_set_applies_to_attr_replay_only_when_changed() {
        use crate::component::widget::Widget;
        let mut ta = multiline_ta(6);
        ta.scroll_on_set = "end".into();
        ta.set_attr("value", "a\\nb\\nc\\nd\\ne\\nZ");
        assert!(ta.scroll_y >= ta.max_scroll_cache.get(), "绑定写入应贴底");
        ta.scroll_y = 0.0;
        ta.set_attr("value", "a\\nb\\nc\\nd\\ne\\nZ");
        assert_eq!(ta.scroll_y, 0.0, "相同文本不应再触发滚动");
    }
}
/// **advice §7.2** 镜像到多行框的金标：`TextArea` 同样有 `text: {{…}}` 通道，同样会在绑定
/// 重放里被陈旧模型值盖掉正在敲的内容。口径与 `input::edit_guard_tests` 逐条对齐——两框一旦
/// 分裂（单行受保护、多行被盖），比两边都没有保护更糟。
#[cfg(test)]
mod edit_guard_tests {
    use super::*;
    use crate::ui::widget_factory::{AttrReplayScope, WidgetFactory};

    /// 造一个「已聚焦并敲过字」的多行框。
    fn dirty_focused(extra: &str) -> TextArea {
        let mut ta = TextArea::new();
        ta.text = "备注".to_string();
        ta.cursor = 2;
        ta.set_focused(true);
        for c in extra.chars() {
            ta.insert_char(c);
        }
        ta
    }

    #[test]
    fn latch_follows_edits_and_focus() {
        let mut ta = TextArea::new();
        ta.insert_char('a');
        assert!(ta.editing, "键入应置位闩");
        assert!(!ta.is_editing(), "未聚焦 ⇒ 不算正在编辑");
        ta.set_focused(true);
        assert!(!ta.is_editing(), "获焦瞬间复位");
        ta.insert_char('b');
        assert!(ta.is_editing());
        ta.insert_newline();
        assert!(ta.is_editing(), "回车（多行框的核心输入）也必须置位");
        ta.backspace();
        assert!(ta.is_editing());
        ta.set_text("程序化写入");
        assert!(!ta.is_editing(), "主动推入必然落笔 ⇒ 闩复位");
    }

    #[test]
    fn replay_keeps_hands_off_editing_textarea() {
        let mut ta = dirty_focused("在敲");
        let typed = ta.text.clone();
        assert!(ta.is_editing());
        let _scope = AttrReplayScope::new();
        ta.set_attr("value", "旧备注");
        assert_eq!(ta.text, typed, "重放不得盖掉焦点内正在编辑的多行框");
    }

    /// 放行面：作用域外 / 未聚焦 / 失焦 / 旋钮关 ⇒ 一律照旧覆盖（零回归 + 两条逃生阀）。
    #[test]
    fn guard_releases_on_every_escape_hatch() {
        // ① 作用域外：应用侧显式下发必须能强制归一。
        let mut ta = dirty_focused("!");
        ta.set_attr("value", "A");
        assert_eq!(ta.text, "A", "作用域外照旧落笔");
        assert!(!ta.editing, "被接受的推入应复位闩");

        // ② 未聚焦 + 作用域内。
        let mut tb = TextArea::new();
        let _scope = AttrReplayScope::new();
        tb.insert_char('x');
        tb.set_attr("text", "B");
        assert_eq!(tb.text, "B", "未聚焦时重放照旧覆盖");
        drop(_scope);

        // ③ 失焦即解除。
        let mut tc = dirty_focused("!");
        tc.set_focused(false);
        let _scope = AttrReplayScope::new();
        tc.set_attr("text", "C");
        assert_eq!(tc.text, "C", "失焦意味着「说完了」");
        drop(_scope);

        // ④ 旋钮关 ⇒ 逐字退回旧行为（切档后立即复位，其余用例依赖默认开档）。
        WidgetFactory::set_input_edit_guard(true);
        let mut td = dirty_focused("!");
        let _scope = AttrReplayScope::new();
        WidgetFactory::set_input_edit_guard(false);
        td.set_attr("text", "D");
        WidgetFactory::set_input_edit_guard(true);
        assert_eq!(td.text, "D", "进程内旁路关闭护栏必须退回旧行为");
    }

    /// `\n` 反转义仍须生效：护栏只拦「正在编辑时的覆盖」，不该顺带改掉多行框的取值口径。
    #[test]
    fn guard_does_not_change_unescape_semantics() {
        let mut ta = TextArea::new();
        ta.set_attr("text", r#"一\n二"#);
        assert_eq!(ta.text, "一\n二", "转义换行须还原成真换行");
        assert_eq!(ta.cursor, 3, "非同值推入仍按既有语义把光标落到文末");
    }
}
