#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use crate::component::widget::widget_trait::{WidgetPtr, WidgetRegistry};
    use crate::event::EventType;

    /// 构造一个可无 render 反算光标的 Input：文本原点屏 x = `x + 7`（padding_left 6 + 边框 1），
    /// 第 j 个插入位屏 x = `x + 7 + j*char_w`。默认 padding_top/bottom 6 → 选区带 y∈[6,26]。（缓存手播，绕过 render 测宽）
    fn line_input(text: &str, x: f32, char_w: f32) -> Input {
        let mut inp = Input { x, y: 0.0, width: 200.0, height: 32.0, text: text.to_string(), cursor: 0, ..Default::default() };
        let n = text.chars().count();
        let char_x: Vec<f32> = (0..=n).map(|j| j as f32 * char_w).collect();
        inp.dnd_char_x = RefCell::new(char_x);
        inp
    }

    /// 命中：仅当按下落在非空选区内才报拖拽源，区外/无选区均不报。
    #[test]
    fn hit_drag_item_only_inside_selection() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4); // "bcd"，选区屏 x 范围 [17, 47]
        let hit = Widget::hit_drag_item(&inp, 30.0, 13.0).expect("区内应按为选区源");
        assert_eq!(hit.1, "bcd");
        assert!(Widget::hit_drag_item(&inp, 5.0, 13.0).is_none());
        let inp2 = line_input("abcde", 0.0, 10.0);
        assert!(Widget::hit_drag_item(&inp2, 30.0, 13.0).is_none());
    }

    /// 同源移动：选区 "bcd" 拖到首部→"bcdae"，拖到尾部→"aebcd"，删后索引前移量据此校正。
    #[test]
    fn same_widget_move_forward_and_backward() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp, None, 7.0, 13.0), DndAuto::Restructured);
        assert_eq!(inp.text, "bcdae");
        assert!(inp.selection_start.is_none() && inp.selection_end.is_none(), "移动后应清选区");

        let mut inp2 = line_input("abcde", 0.0, 10.0);
        inp2.selection_start = Some(1);
        inp2.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp2, None, 57.0, 13.0), DndAuto::Restructured);
        assert_eq!(inp2.text, "aebcd");
    }

    /// 落点落在选区内部→自我移动无意义，不接管（交应用侧 `@drop`）。
    #[test]
    fn same_widget_drop_inside_selection_is_ignored() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp, None, 27.0, 13.0), DndAuto::Ignored); // 光标 2 在 [1,4] 内
        assert_eq!(inp.text, "abcde", "不接管时文本不动");
    }

    /// 跨控件插入（复制）：在落点光标处插入拖来的文字。
    #[test]
    fn cross_widget_insert_at_caret() {
        let mut inp = line_input("XY", 200.0, 10.0); // 文本原点屏 x = 207
        assert!(Widget::dnd_insert_text(&mut inp, "bcd", 219.0, 13.0), "应插入并返回需重绘");
        assert_eq!(inp.text, "XbcdY");
        assert!(Widget::dnd_accepts_text(&inp));
    }

    /// 只读/禁用保护：既不同源移动也不同跨控件插入。
    #[test]
    fn readonly_blocks_text_drag() {
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.is_readonly = true;
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert_eq!(Widget::dnd_auto_drop(&mut inp, None, 7.0, 13.0), DndAuto::Ignored);
        assert!(!Widget::dnd_insert_text(&mut inp, "zz", 7.0, 13.0));
        assert_eq!(inp.text, "abcde");
    }

    /// 密文态密码框：选区不可拖出（防把密码原文拖进其它控件），也不报拖拽源。
    #[test]
    fn hidden_password_blocks_text_drag_out() {
        let mut inp = line_input("secret", 0.0, 10.0);
        inp.is_password = true;
        inp.password_revealed = false;
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        assert!(Widget::hit_drag_item(&inp, 30.0, 13.0).is_none(), "密文态不报选区源");
        assert!(!inp.press_starts_text_drag(30.0, 13.0));
        inp.password_revealed = true;
        assert!(Widget::hit_drag_item(&inp, 30.0, 13.0).is_some(), "明文态恢复可拖");
    }

    /// 总线端到端·同源移动：只写 `draggable` 也能拖选区就地搬运；Restructured 不入模型回写队。
    #[test]
    fn bus_same_widget_drag_release_moves() {
        let mut reg = WidgetRegistry::new();
        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        let ptr: WidgetPtr = Arc::new(Mutex::new(Box::new(inp) as Box<dyn Widget>));
        reg.insert(20, ptr.clone());
        reg.set_drag_caps(20, true, false);

        reg.drag_begin_at(30.0, 13.0); // 落在选区内
        assert_eq!(reg.drag_source(), Some(20));
        let _ = reg.drag_move_events(7.0, 13.0); // 越过阈值→激活
        let evs = reg.drag_release_events(7.0, 13.0);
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

        assert_eq!(ptr.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "bcdae");
        assert!(reg.take_dnd_reorder().is_none(), "文字移动为 Restructured，不入模型回写队");
    }

    /// 总线端到端·跨控件复制：源 A 选区拖到目标 B（`drop-target`）→ B 插入、A 不变。
    #[test]
    fn bus_cross_widget_drag_release_copies() {
        let mut reg = WidgetRegistry::new();
        let mut a = line_input("abcde", 0.0, 10.0);
        a.selection_start = Some(1);
        a.selection_end = Some(4);
        let pa: WidgetPtr = Arc::new(Mutex::new(Box::new(a) as Box<dyn Widget>));
        reg.insert(30, pa.clone());
        reg.set_drag_caps(30, true, false);

        let b = line_input("XY", 200.0, 10.0);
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

        assert_eq!(pb.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "XbcdY", "目标应收到副本");
        assert_eq!(pa.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "abcde", "源不变（复制）");
    }

    /// 光标/选区/焦点/IME/明暗文态全部 `#[bind(skip)]`（绑定宏不认 ⇒ 无通道），
    /// 而注册表的 `focused_id` 不随 `clear()` 清除 ⇒ 不搬就会出现「注册表认为有焦点、
    /// 控件自报无焦点」的错位：光标看不见、按键无处可去。
    #[test]
    fn caret_selection_and_focus_survive_roundtrip() {
        let clean = line_input("", 0.0, 10.0);
        assert!(clean.runtime_state_snapshot(&[]).is_none(), "空文本 + 光标在原点 + 无焦点 = 初值，不交载荷");

        let mut inp = line_input("abcde", 0.0, 10.0);
        inp.cursor = 3;
        inp.selection_start = Some(1);
        inp.selection_end = Some(4);
        inp.scroll_offset = 12.0;
        inp.set_focused(true);
        inp.ime_preedit = Some("拼".to_string());
        let st = inp.runtime_state_snapshot(&[]).expect("有编辑痕迹应交出载荷");
        {
            let p = st.downcast_ref::<InputRuntimeState>().unwrap();
            assert_eq!(p.text.as_deref(), Some("abcde"), "无绑定时全文也归快照");
            assert_eq!(p.cursor, 3);
            assert!(p.is_focused);
        }

        let mut fresh = line_input("abcde", 0.0, 10.0);
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.cursor, 3);
        assert_eq!((fresh.selection_start, fresh.selection_end), (Some(1), Some(4)));
        assert_eq!(fresh.scroll_offset, 12.0);
        assert!(fresh.is_focused, "焦点须跟注册表的 focused_id 同口径");
        assert_eq!(fresh.text_on_focus, "abcde", "获焦快照不得丢，否则重建后首次失焦会误判 @change");
        assert_eq!(fresh.ime_preedit.as_deref(), Some("拼"));
        assert!(fresh.is_cursor_visible(), "回注焦点需重置闪烁相位，否则光标长期停在不可见半周期");
    }

    /// 两条钳制口径：① 无绑定时快照带全文，旧索引仍成立；② 已绑 `text`/`value` 时
    /// 全文归模型（绑定重放下发的可能是更短的新值），旧索引越界会直接让后续
    /// `&text[..cursor]` 类切片 panic，故按新文本字符数钉回。
    #[test]
    fn text_ownership_and_index_clamping() {
        let mut inp = line_input("abcdefgh", 0.0, 10.0);
        inp.cursor = 8;
        inp.selection_start = Some(6);
        inp.selection_end = Some(8);

        let st = inp.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = line_input("ab", 0.0, 10.0);
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.text, "abcdefgh", "无绑定 → 旧全文由快照带走");
        assert_eq!(fresh.cursor, 8);

        let bound = vec!["value".to_string()];
        let st2 = inp.runtime_state_snapshot(&bound).unwrap();
        assert!(
            st2.downcast_ref::<InputRuntimeState>().unwrap().text.is_none(),
            "已绑 `value` → 全文归模型，不得认领"
        );
        let mut bound_fresh = line_input("ab", 0.0, 10.0);
        bound_fresh.restore_runtime_state(st2);
        assert_eq!(bound_fresh.text, "ab", "不得用旧全文盖掉绑定下发的模型新值");
        assert_eq!(bound_fresh.cursor, 2, "旧光标越界 → 钳到新文本末尾");
        assert_eq!(
            (bound_fresh.selection_start, bound_fresh.selection_end),
            (Some(2), Some(2)),
            "选区两端同样钳制"
        );
    }

    /// 明暗文切换态：`show-password` 是派生宏认识的 bool 字段 ⇒ 一旦绑上就不认领，
    /// 否则回注会把模型下发的显隐意图顶掉。
    #[test]
    fn password_reveal_respects_binding_channel() {
        let mut inp = line_input("secret", 0.0, 10.0);
        inp.is_password = true;
        inp.password_revealed = true;
        let st = inp.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(st.downcast_ref::<InputRuntimeState>().unwrap().password_revealed, Some(true));

        let mut fresh = line_input("secret", 0.0, 10.0);
        fresh.is_password = true;
        fresh.restore_runtime_state(st);
        assert!(fresh.password_revealed, "明暗文切换态应随重建保留（不能打回圆点）");

        let bound = vec!["show-password".to_string()];
        let st2 = inp.runtime_state_snapshot(&bound).unwrap();
        assert!(st2.downcast_ref::<InputRuntimeState>().unwrap().password_revealed.is_none());
    }

    /// 失焦必须把 IME 合成串上屏并清空 `ime_preedit`，且 `text` 含该串
    /// （判住「灰字残留 + 模型为空」这一必现缺陷）。
    #[test]
    fn blur_commits_ime_preedit_into_text() {
        let mut inp = line_input("", 0.0, 10.0);
        inp.set_focused(true);
        inp.ime_preedit = Some("拼".to_string());
        // 组字态：模型口径（回写兜底）已含合成串
        assert_eq!(inp.model_value_with_preedit(), "拼");
        // 失焦：合成串落进 text 且置空
        inp.set_focused(false);
        assert!(inp.ime_preedit.is_none(), "失焦后 ime_preedit 必须已上屏且为 None");
        assert_eq!(inp.text, "拼", "失焦后 text 必须含该合成串");
        // 无合成串时幂等：再次收尾不改文本、返回 false
        assert!(!inp.finalize_ime_preedit(true));
        assert_eq!(inp.text, "拼");
    }

    /// `finalize_ime_preedit(commit=false)` 只丢弃合成串、不上屏；`commit=true` 追加到光标处。
    #[test]
    fn finalize_ime_preedit_commit_and_discard() {
        let mut a = line_input("ab", 0.0, 10.0);
        a.cursor = 1;
        a.ime_preedit = Some("X".to_string());
        assert!(a.finalize_ime_preedit(false), "曾有非空合成串应返回 true");
        assert_eq!(a.text, "ab", "commit=false 不上屏");
        assert!(a.ime_preedit.is_none());

        let mut b = line_input("ab", 0.0, 10.0);
        b.cursor = 1;
        b.ime_preedit = Some("X".to_string());
        assert!(b.finalize_ime_preedit(true));
        assert_eq!(b.text, "aXb", "commit=true 应按光标位置落进 text");
        assert!(b.ime_preedit.is_none());
    }

    /// `model_value_with_preedit` 在光标处拼入合成串，无合成串时等价 `text`。
    #[test]
    fn model_value_with_preedit_inserts_at_caret() {
        let mut inp = line_input("hello", 0.0, 10.0);
        inp.cursor = 2;
        inp.ime_preedit = Some("世界".to_string());
        assert_eq!(inp.model_value_with_preedit(), "he世界llo");
        inp.ime_preedit = None;
        assert_eq!(inp.model_value_with_preedit(), "hello");
    }

    /// 组字态防吸收：聚焦且有非空合成串时，`set_attr("value")` 不得把
    /// 「text+合成串」的绑定重放回显写进 `text`——否则屏显翻倍、逐轮累加
    /// （切换输入法时 commit→回调→属性重放 与新 IME 组字交错的必现缺陷）。
    #[test]
    fn set_attr_value_ignored_while_composing() {
        let mut inp = line_input("", 0.0, 10.0);
        inp.set_focused(true);
        inp.ime_preedit = Some("li'ba".to_string());
        // 绑定重放推回的正是 `get_input_bindings` 回写的「text+合成串」
        inp.set_attr("value", "li'ba");
        assert_eq!(inp.text, "", "组字态下 text 不得吸收合成串");
        assert_eq!(inp.ime_preedit.as_deref(), Some("li'ba"), "合成串原样保留");
        // 再次重放（值已翻倍的形态）同样不得写进 text
        inp.set_attr("value", "li'bali'ba");
        assert_eq!(inp.text, "");

        // 合成结束（commit/失焦置空 preedit）后，同一回写照常落笔，无永久丢失
        inp.ime_preedit = None;
        inp.set_attr("value", "篱笆");
        assert_eq!(inp.text, "篱笆");
        assert_eq!(inp.cursor, 2);

        // 失焦态不受防吸收门影响：程序化赋值照常生效
        let mut unfocused = line_input("", 0.0, 10.0);
        unfocused.ime_preedit = Some("拼".to_string());
        unfocused.set_attr("text", "abc");
        assert_eq!(unfocused.text, "abc", "未聚焦时防吸收门不生效");
    }

    /// 记录绘制指令顺序与光标矩形的轻量探针（验证光标不覆盖文本、熄灭相位不画占位矩形）。
    struct CaretOrderProbe {
        order: Vec<&'static str>,
        caret_rect: Option<(i32, i32, i32, i32)>,
        caret_pos: Option<usize>,
        first_text_pos: Option<usize>,
    }

    impl CaretOrderProbe {
        fn new() -> Self {
            Self { order: Vec::new(), caret_rect: None, caret_pos: None, first_text_pos: None }
        }
    }

    impl huiyu_gui_graphics::render::Render for CaretOrderProbe {
        fn draw_shape(&mut self, shape: huiyu_gui_graphics::shape::Shape) {
            match shape {
                huiyu_gui_graphics::shape::Shape::Text(_) => {
                    if self.first_text_pos.is_none() {
                        self.first_text_pos = Some(self.order.len());
                    }
                    self.order.push("text");
                }
                huiyu_gui_graphics::shape::Shape::Rectangle(ShapeAttr(rect, attr)) => {
                    let is_caret = rect.width == 2
                        && attr.fill_attr.is_some_and(|f| match f.color_style {
                            ColorStyle::Color(c) => c == self_caret_color(),
                            _ => false,
                        });
                    if is_caret {
                        self.caret_rect = Some((rect.x, rect.y, rect.width, rect.height));
                        self.caret_pos = Some(self.order.len());
                        self.order.push("caret");
                    } else {
                        self.order.push("rect");
                    }
                }
                _ => self.order.push("other"),
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    fn self_caret_color() -> Color {
        Input::new().cursor_color
    }

    /// 光标闪烁不占用字母宽度：
    /// 亮相位光标位于文本下层（不挖掉字形像素），熄灭相位不画任何光标/擦除矩形。
    #[test]
    fn blinking_caret_never_occludes_text_or_draws_erase_rect() {
        let mut inp = Input::new();
        inp.x = 10.0;
        inp.y = 5.0;
        inp.text = "AB".into();
        inp.cursor = 1;
        inp.set_focused(true);
        assert!(inp.is_cursor_visible());

        let mut probe = CaretOrderProbe::new();
        inp.render(&mut probe);
        // 文本原点 x = 10 + padding_left 6 + border 1 = 17，前缀 "A" 宽 8 ⇒ 光标 x = 25；
        // 竖直按字号居中：默认高 32 / 字号 12 ⇒ 光标 y = 5 + (32 - 14)/2 = 14、高 14。
        assert_eq!(probe.caret_rect, Some((25, 14, 2, 14)), "亮相位应画 2px 光标于正确字符间隙");
        assert!(probe.caret_pos.unwrap() < probe.first_text_pos.unwrap(),
            "光标须在文本下层，不得覆盖字母像素");

        // 走满一个闪烁周期进入熄灭相位
        for _ in 0..inp.cursor_blink_interval {
            inp.tick_cursor();
        }
        assert!(!inp.is_cursor_visible());
        let mut off_probe = CaretOrderProbe::new();
        inp.render(&mut off_probe);
        assert!(off_probe.caret_rect.is_none(), "熄灭相位不得再画光标或背景色擦除矩形");
        assert!(off_probe.first_text_pos.is_some(), "熄灭相位文本仍须完整绘制");
    }
}
/// **advice §7.2** 的常驻金标：编辑闩的生命周期 + `set_attr` 重放护栏的三条放行边界。
///
/// 这里刻意把「拦住」与「必须放行」两侧都钉住——只断言拦住，将来有人为了「修好」一个显示
/// 问题把护栏放宽成恒不覆盖，本文件其余用例（尤其 `set_attr_value_ignored_while_composing`
/// 里「合成结束后照常落笔」那一串）也不会报警。
#[cfg(test)]
mod edit_guard_tests {
    use super::*;
    use crate::ui::widget_factory::{AttrReplayScope, WidgetFactory};

    /// 造一个「用户已聚焦并敲过字」的框：返回 (控件, 用户敲出来的文本)。
    fn dirty_focused(typed_extra: &str) -> (Input, String) {
        let mut inp = Input::new();
        inp.text = "张三".to_string();
        inp.cursor = 2;
        inp.set_focused(true);
        for c in typed_extra.chars() {
            inp.insert_char(c);
        }
        let snapshot = inp.text.clone();
        (inp, snapshot)
    }

    /// 闩的置位/复位只跟着**编辑动作**与**焦点**走，与是否聚焦解耦。
    #[test]
    fn latch_follows_edits_and_focus() {
        let mut inp = Input::new();
        inp.insert_char('a');
        assert!(inp.editing, "键入应置位闩");
        assert!(!inp.is_editing(), "未聚焦 ⇒ 对外仍判「没在编辑」（护栏不该为此拦住）");

        inp.set_focused(true);
        assert!(!inp.is_editing(), "获焦瞬间复位：此刻框内还是模型原样，不能算「用户改过」");
        inp.insert_char('b');
        assert!(inp.is_editing());
        inp.backspace();
        assert!(inp.is_editing(), "退格同样是编辑");
        inp.clear_text();
        assert!(inp.is_editing(), "点清除按钮清空也是用户动作");
        inp.set_text("程序化写入");
        assert!(!inp.is_editing(), "主动推入必然落笔 ⇒ 闩复位");
        assert_eq!(inp.text, "程序化写入");
    }

    /// 核心断言：绑定重放作用域内，旧模型值不得盖掉焦点内正在编辑的框。
    #[test]
    fn replay_keeps_hands_off_editing_input() {
        let (mut inp, typed) = dirty_focused("三");
        assert!(inp.is_editing());
        let _scope = AttrReplayScope::new();
        inp.set_attr("value", "李四");
        assert_eq!(inp.text, typed, "重放不得盖掉焦点内正在编辑的框（advice §7.2）");
        assert_eq!(inp.cursor, 3, "光标也不该被弹到模型值末尾");
    }

    /// 放行边界①：作用域外（DSL 构建期初值 / 应用侧显式 `set_widget_attr`）一律照旧落笔——
    /// 这是「需要强制归一时仍然办得到」的逃生通道，也是零回归的主路径。
    #[test]
    fn outside_scope_still_overwrites() {
        let (mut inp, dirty) = dirty_focused("!");
        inp.set_attr("value", "李四");
        assert_eq!(inp.text, "李四", "作用域外必须强制归一");
        assert_ne!(inp.text, dirty);
        assert!(!inp.editing, "被接受的推入应把闩复位");
    }

    /// 放行边界②：未聚焦 ⇒ 重放照旧覆盖（用户没在敲，盖回去本来就是对的）。
    #[test]
    fn unfocused_replay_still_overwrites() {
        let mut inp = Input::new();
        inp.text = "old".to_string();
        let _scope = AttrReplayScope::new();
        inp.insert_char('x');
        assert!(inp.editing && !inp.is_editing(), "未聚焦：置位但不算正在编辑");
        inp.set_attr("value", "new");
        assert_eq!(inp.text, "new", "未聚焦时重放照旧覆盖（零回归）");
    }

    /// 放行边界③：失焦即「用户说完了」——下一轮重放必须能把模型值落回框里。
    #[test]
    fn blur_releases_guard() {
        let (mut inp, _typed) = dirty_focused("!");
        {
            let _scope = AttrReplayScope::new();
            inp.set_attr("value", "李四");
            assert_eq!(inp.text, "张三!", "护栏生效中");
        }
        inp.set_focused(false);
        let _scope = AttrReplayScope::new();
        inp.set_attr("value", "王五");
        assert_eq!(inp.text, "王五", "失焦即解除护栏");
    }

    /// 放行边界④：进程内旁路 `set_input_edit_guard(false)` ⇒ 行为逐字退回改动前
    /// （原 `HYGUI_INPUT_EDIT_GUARD` 环境变量已固化删除，仅保留进程内旁路）。
    /// 切档后务必立刻复位（进程级旋钮，本文件其余用例都依赖默认开档）。
    #[test]
    fn knob_off_restores_legacy_overwrite() {
        WidgetFactory::set_input_edit_guard(true);
        let (mut inp, _typed) = dirty_focused("!");
        let _scope = AttrReplayScope::new();
        WidgetFactory::set_input_edit_guard(false);
        inp.set_attr("value", "旧模型");
        WidgetFactory::set_input_edit_guard(true);
        assert_eq!(inp.text, "旧模型", "旋钮关 ⇒ 逐字退回旧行为");
    }

    /// 「同值早退」刻意**不**清闩：清了会在「Timer 把现名又写回模型」这类场景里重新打开盖框
    /// 漏洞（先推一个与框内一致的值把闩抹掉，紧接着推陈旧值就畅通无阻了）。
    #[test]
    fn equal_value_early_return_keeps_latch() {
        let (mut inp, typed) = dirty_focused("!");
        let _scope = AttrReplayScope::new();
        let same = inp.text.clone();
        inp.set_attr("value", &same);
        assert!(inp.editing, "同值早退不得把编辑闩抹掉");
        inp.set_attr("value", "李四");
        assert_eq!(inp.text, typed, "同值早退之后，陈旧值的覆盖照样该被拦住");
    }

    /// 紧凑输入框（20px 高 / 11px 字号）的光标按字号居中，不再被默认 6/6 内边距压成 8px：
    /// 光标高度 ≥ 字号，上下余量对称，并与文本绘制 `text_y = (height - font_size)/2` 同中心。
    #[test]
    fn caret_vertical_bounds_centers_on_text_for_compact_input() {
        let inp = Input {
            x: 0.0,
            y: 100.0,
            width: 46.0,
            height: 20.0,
            font_size: 11.0,
            ..Default::default()
        };
        let (y, h) = inp.caret_vertical_bounds();
        assert!(h >= inp.font_size, "光标高度不得小于字号，实得 {h}");
        assert!((y + h / 2.0 - (inp.y + inp.height / 2.0)).abs() < 0.01);
        assert_eq!((y, h), (103.5, 13.0));
        assert!(y >= inp.y && y + h <= inp.y + inp.height);

        // 常规高度（26px）同样按字号居中，与旧口径 (6, 14) 接近、零回归
        let normal = Input { height: 26.0, font_size: 11.0, ..inp };
        assert_eq!(normal.caret_vertical_bounds(), (106.5, 13.0));
    }

    /// 文本原点与光标原点共同采用 `border_width.unwrap_or(1.0)`，
    /// 自定义边框宽度时点击命中与绘制起点仍逐字一致。
    #[test]
    fn caret_text_origin_respects_border_width() {
        let inp = Input {
            x: 10.0,
            y: 0.0,
            width: 100.0,
            height: 26.0,
            border_width: Some(2.0),
            ..Default::default()
        };
        assert_eq!(inp.dnd_text_origin_x(), 10.0 + inp.padding_left + 2.0);
    }
}
