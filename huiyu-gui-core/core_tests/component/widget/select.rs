#[cfg(test)]
mod tests {
    use super::*;

    // ---- 浮层宿主快照 / 回注：整树重建后下拉仍展开（10.7 关联疑点） ----

    #[test]
    fn select_expanded_state_survives_runtime_snapshot_roundtrip() {
        use crate::component::widget::widget_trait::{OverlayHostState, RuntimeState, Widget};

        let mut s = Select::new(10.0, 20.0, 100.0, 30.0);
        s.set_options(vec![SelectOption::new("A", "a"), SelectOption::new("B", "b")]);
        s.is_expanded = true;
        // 模拟注册时钉住的面板矩形（上翻场景）
        s.dropdown_placed = Some((10.0, -150.0, 100.0, 170.0));

        let snap: RuntimeState = s
            .runtime_state_snapshot(&[])
            .expect("Select 作为浮层宿主必须认领运行期态");
        assert_eq!(snap.downcast_ref::<OverlayHostState>().unwrap().kind, "Select");

        // 新实例 = 整树重建后按**当期布局**重新摆好位置的实例（未展开）
        let mut fresh = Select::new(640.0, 480.0, 100.0, 30.0);
        fresh.set_options(vec![SelectOption::new("A", "a"), SelectOption::new("B", "b")]);
        assert!(!fresh.is_expanded, "新实例默认收起");
        fresh.restore_runtime_state(snap);
        assert!(fresh.is_expanded, "回注后必须保持展开，否则表现为「刷新后自动收回」");
        // 护栏：Select 是布局驱动宿主，回注**不得**把上一帧快照的旧坐标盖回去——
        // 否则每 1s 一次的整树重建会让位置永久冻结（缩窗后组件掉出窗外、压住右邻）。
        assert_eq!(
            (fresh.x, fresh.y),
            (640.0, 480.0),
            "回注只能拾回展开态，位置必须沿用当期布局算出的新坐标"
        );
        assert_eq!(fresh.overlay_host_state().unwrap().y, 480.0);
    }

    #[test]
    fn select_snapshot_yields_to_visible_binding() {
        // `visible` 已声明 {{}} 绑定时，显隐归模型所有，控件不认领（同 Dropdown 判据）
        let s = Select::new(0.0, 0.0, 100.0, 30.0);
        assert!(s.runtime_state_snapshot(&["visible".to_string()]).is_none());
    }

    // ---- 声明式 value 回显（§28 双向绑定的模型→控件腿） ----

    #[test]
    fn set_attr_value_selects_single_by_value() {
        let mut s = Select::new(0.0, 0.0, 100.0, 30.0);
        s.set_options(vec![
            SelectOption::new("语文", "chinese"),
            SelectOption::new("数学", "math"),
        ]);
        s.set_attr("value", "math");
        assert_eq!(s.selected_index, 1, "value 应按选项值定位到第二项");
        assert_eq!(s.get_selected_value_string(), "math");
        // 不存在的 value 不改变既有选中态（回灌空值不得把已选项清成未知）
        s.set_attr("value", "not-exist");
        assert_eq!(s.get_selected_value_string(), "math");
    }

    #[test]
    fn set_attr_value_selects_multiple_by_comma_values() {
        let mut s = Select::new(0.0, 0.0, 100.0, 30.0);
        s.set_options(vec![
            SelectOption::new("A", "a"),
            SelectOption::new("B", "b"),
            SelectOption::new("C", "c"),
        ]);
        s.set_attr("multiple", "true");
        s.set_attr("value", "a,c");
        assert_eq!(s.get_selected_value_string(), "a,c", "多选 value 按逗号拆分，与回写互逆");
        // 空串清空（编辑态重置场景）
        s.set_attr("value", "");
        assert_eq!(s.get_selected_value_string(), "");
    }

    /// 空操作渲染器：只关心 chip 几何与线条数量。
    /// `get_text_width` 按每字符 8px 返回，使 chip 宽度可预期。
    struct NoopRender {
        shapes: usize,
        lines: usize,
    }
    impl NoopRender {
        fn new() -> Self {
            Self { shapes: 0, lines: 0 }
        }
    }
    impl Render for NoopRender {
        fn draw_shape(&mut self, shape: Shape) {
            self.shapes += 1;
            if let Shape::Line(_) = shape {
                self.lines += 1;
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
        fn as_any(&self) -> &dyn std::any::Any {
            self
        }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool {
            false
        }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) {
            (0.0, 0.0)
        }
    }

    /// 多选 + 可清除：240×32 @ (0,0)，选项 opt0..opt3（正文 12 → 行高 32；chip 字号缺省 10 → chip 高 18）。
    fn multi_select() -> Select {
        let mut s = Select::new(0.0, 0.0, 240.0, 32.0);
        s.is_multiple = true;
        s.is_clearable = true;
        s.options = (0..4)
            .map(|i| SelectOption::new(&format!("opt{}", i), &format!("v{}", i)))
            .collect();
        s.update_filtered_indices();
        s
    }

    /// chip 几何与绘制同源：自 x+8 起、宽 = 内边距 16 + 标签宽(4×8) + 删除区 16；
    /// chip 高由 chip 字号（缺省比正文小一号）决定。
    #[test]
    fn chips_geometry_matches_render_layout() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let rects = s.chip_rects.borrow().clone();
        assert_eq!(rects.len(), 2);
        assert_eq!(rects[0].orig_idx, 0);
        assert_eq!((rects[0].x, rects[0].y), (8.0, 7.0)); // 行高 32、chip 高 18 → 垂直居中
        assert_eq!((rects[0].w, rects[0].h), (64.0, 18.0));
        assert_eq!(rects[1].x, 8.0 + 64.0 + Select::CHIP_GAP);
    }

    /// chip 字号：缺省比正文小一号（`font-size - 2`，保底 10px），`chip-font-size` 可覆盖；
    /// 尺寸变化只影响 chip 自身高度，命中几何仍与绘制同源。
    #[test]
    fn chip_font_defaults_smaller_and_is_configurable() {
        let mut s = multi_select(); // font_size = 12
        assert_eq!(s.chip_font(), 10.0, "缺省比正文小一号");
        s.font_size = 8.0;
        assert_eq!(s.chip_font(), 10.0, "过小时保底 10px");
        s.font_size = 18.0;
        assert_eq!(s.chip_font(), 16.0);

        // DSL 属性经派生宏回填（可带 px）。
        assert!(s.set_bound_attr("chip-font-size", "13px"));
        assert_eq!(s.chip_font_size, Some(13.0));
        assert_eq!(s.chip_font(), 13.0, "显式值优先于推导");

        s.set_selected_indices(vec![0]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[0];
        assert_eq!(c.h, 21.0, "chip 高 = chip 字号 + 8");
        assert_eq!(c.y, (s.wrap_content_height() - 21.0) / 2.0, "chip 仍在行内垂直居中");
    }

    /// `create_widget` 应消费 `chip-font-size`；未声明时由 `font-size - 2` 推导（字段保持 None）。
    #[test]
    fn dsl_chip_font_size_is_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let build = |src: &str| {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Select 应创建成功")
        };

        let ptr = build(
            r#"Select { multiple: true clearable: true font-size: 16px chip-font-size: 13px width: 240px height: 32px }"#,
        );
        {
            let mut guard = ptr.lock().unwrap();
            let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");
            assert!(s.is_multiple && s.is_clearable);
            assert_eq!(s.chip_font_size, Some(13.0), "DSL `chip-font-size` 应落到字段");
            assert_eq!(s.chip_font(), 13.0);
        }

        // 未声明 chip-font-size：按正文小一号推导。
        let ptr = build(r#"Select { multiple: true font-size: 16px width: 240px height: 32px }"#);
        let mut guard = ptr.lock().unwrap();
        let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");
        assert_eq!(s.chip_font_size, None);
        assert_eq!(s.chip_font(), 14.0, "16 - 2");
    }

    /// 缺陷 A 护栏：显式声明的 `height` 必须成为主体盒高，未声明时才按字号推导。
    /// 落笔矩形、鼠标命中、清除按钮、chip 居中、弹层锚点共用同一口径（量到 = 画到 = 点中）。
    #[test]
    fn explicit_height_drives_body_geometry() {
        let mut s = Select::new(0.0, 0.0, 240.0, 24.0);
        s.options = vec![SelectOption::new("a", "a"), SelectOption::new("b", "b")];
        s.update_filtered_indices();
        assert!(!s.height_explicit, "裸构造不算显式声明");
        assert_eq!(s.body_height(), 32.0, "未声明 height 时保持 wrap 口径（12 + 10*2）");

        s.height_explicit = true;
        assert_eq!(s.body_height(), 24.0);
        assert_eq!(s.get_size(), (240.0, 24.0), "get_size 得回吐声明高，否则外层仍按推导值排布");
        // 面板锚在主体下沿 ⇒ 锚点随声明盒一起上移（旧实现恒按 32 算，面板与主体之间空一截）
        let (_px, py, _pw, _ph) = s.dropdown_rect_in(None);
        assert_eq!(py, 24.0);

        // chip 与整体清除按钮的行内居中同样改用声明高
        s.is_multiple = true;
        s.is_clearable = true;
        s.set_selected_indices(vec![0]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        assert_eq!(s.chip_rects.borrow()[0].y, (24.0 - 18.0) / 2.0, "chip 按声明盒高居中");
        s.is_hovered = true;
        assert_eq!(
            s.clear_button_rect().map(|(_, by)| by),
            Some((24.0 - Select::CLEAR_BTN_SIZE) / 2.0),
            "清除按钮居中基准也得跟着盒高，否则压出框外"
        );
    }

    /// 建件期口径：DSL 写了 `height` ⇒ 主体采信布局盒高；写 `wrap_content` 或未写才按字号推导。
    #[test]
    fn dsl_height_declaration_is_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let probe = |src: &str| -> (bool, f32) {
            let comps = parse_layout(src);
            let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
            let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
                .expect("Select 应创建成功");
            let mut guard = ptr.lock().unwrap();
            let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");
            (s.height_explicit, s.body_height())
        };

        // 实测场景：`font-size: 11px` + `height: 24px`，旧实现画成 11 + 20 = 31，把 24 的行顶穿
        let (explicit, h) = probe(r#"Select { font-size: 11px width: 120px height: 24px }"#);
        assert!(explicit, "DSL 写了 height 应被承认为显式声明");
        assert_eq!(h, 24.0, "主体应按声明的 24px 落笔");

        // 显式 wrap_content：高度交回组件推导
        let (explicit, h) = probe(r#"Select { font-size: 11px width: 120px height: wrap_content }"#);
        assert!(!explicit, "wrap_content 不是显式盒高");
        assert_eq!(h, 31.0, "11 + 10*2");

        // 干脆没写 height：同样按推导（布局那侧给的是另一套估算值，不可采信）
        let (explicit, _) = probe(r#"Select { font-size: 11px width: 120px }"#);
        assert!(!explicit);
    }

    /// 溢出裁剪：放不下的 chip 不画，避免压到右侧清除按钮/下拉箭头。
    #[test]
    fn chips_beyond_limit_are_skipped() {
        let mut s = multi_select();
        s.width = 120.0; // 右界 = 120 - 26 - 14 - 4 = 76，第二个 chip 起点 78 已越界
        s.set_selected_indices(vec![0, 1, 2]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        assert_eq!(s.chip_rects.borrow().len(), 1, "仅第一个 chip 放得下");
    }

    /// 整体清除：清空 selected_set 并登记空串 @change（只登记一次）。
    #[test]
    fn clear_selection_empties_set_and_queues_empty_change() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 2]);
        assert!(s.clear_selection());
        assert!(s.selected_set.is_empty());
        assert_eq!(s.take_pending_change().as_deref(), Some(""));
        assert!(s.take_pending_change().is_none(), "@change 只登记一次");
        assert!(!s.clear_selection(), "已空再清为 no-op");
    }

    /// 单选/无选中值时整体清除不生效（防误清单选的 selected_index）。
    #[test]
    fn clear_selection_noop_for_single_or_empty() {
        let mut single = Select::new(0.0, 0.0, 240.0, 32.0);
        single.options = vec![SelectOption::new("a", "a")];
        single.set_selected_indices(vec![0]);
        assert!(!single.clear_selection(), "单选不支持清除");
        assert_eq!(single.selected_index, 0);

        let mut empty = multi_select();
        assert!(!empty.clear_selection());
        assert!(empty.take_pending_change().is_none(), "无选中不派发 @change");
    }

    /// 删单个 chip：@change 为剩余项逗号拼接；未选中的索引不移除。
    #[test]
    fn remove_selected_drops_one_and_queues_remaining() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 2]);
        assert!(s.remove_selected(0));
        assert_eq!(s.selected_set, vec![2]);
        assert_eq!(s.take_pending_change().as_deref(), Some("v2"));
        assert!(!s.remove_selected(1), "未选中的索引不移除");
        assert!(s.take_pending_change().is_none());
    }

    /// chip 上的 × 只认右侧 CHIP_DEL_W 区，点标签本身不删。
    #[test]
    fn chip_delete_hit_only_covers_x_zone() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[1];
        let y = c.y + c.h / 2.0;
        assert_eq!(s.chip_delete_hit(c.x + c.w - Select::CHIP_DEL_W / 2.0, y), Some(1));
        assert_eq!(s.chip_delete_hit(c.x + c.w - Select::CHIP_DEL_W - 1.0, y), None, "标签区不删");
        assert_eq!(s.chip_delete_hit(c.x + c.w + 1.0, y), None, "chip 外不删");
        assert_eq!(s.chip_delete_hit(c.x + c.w - 2.0, c.y - 1.0), None, "行外不删");
    }

    /// 点 chip × → 删该项、不翻转展开态，并派发剩余项 @change。
    #[test]
    fn chip_delete_click_removes_without_toggling_expanded() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[1];
        let (mx, my) = (c.x + c.w - Select::CHIP_DEL_W / 2.0, c.y + c.h / 2.0);
        let expanded_before = s.is_expanded;
        assert!(s.handle_mouse_click(mx, my));
        assert_eq!(s.selected_set, vec![0]);
        assert_eq!(s.is_expanded, expanded_before, "删 chip 不翻转下拉展开态");
        assert_eq!(s.take_pending_change().as_deref(), Some("v0"));
    }

    /// 整体清除按钮：悬停/聚焦/展开时才出现；点击清空且不展开下拉。
    #[test]
    fn clear_button_click_clears_all() {
        let mut s = multi_select();
        s.set_selected_indices(vec![0, 1]);
        assert!(s.clear_button_rect().is_none(), "静默态不显示清除按钮");

        s.is_hovered = true;
        let (bx, by) = s.clear_button_rect().expect("悬停时应出现清除按钮");
        let (mx, my) = (bx + Select::CLEAR_BTN_SIZE / 2.0, by + Select::CLEAR_BTN_SIZE / 2.0);
        assert!(s.handle_mouse_click(mx, my));
        assert!(s.selected_set.is_empty());
        assert!(!s.is_expanded, "点整体清除不应展开下拉");
        assert_eq!(s.take_pending_change().as_deref(), Some(""));
    }

    /// 未开 clearable：chip 不画 ×（宽度也不算删除区），清除点击不生效，落在主体仍只切展开态。
    #[test]
    fn clearable_off_disables_clear_ui_and_hits() {
        let mut s = multi_select();
        s.is_clearable = false;
        s.is_hovered = true;
        s.set_selected_indices(vec![0, 1]);
        let mut r = NoopRender::new();
        s.render(&mut r);
        let c = s.chip_rects.borrow()[0];
        assert_eq!(c.w, 48.0, "无 × 时 chip 宽 = 内边距 16 + 标签 32");
        assert!(s.clear_button_rect().is_none(), "未开 clearable 不画整体清除按钮");

        let (mx, my) = (c.x + c.w - 4.0, c.y + c.h / 2.0);
        assert!(s.handle_mouse_click(mx, my));
        assert_eq!(s.selected_set, vec![0, 1], "无 clearable 不删项");
        assert!(s.is_expanded, "点击落入主体 toggle");
        assert!(s.take_pending_change().is_none());
    }

    /// 展开即聚焦：可搜索 Select 展开后即使文本为空也绘制光标线（不靠先点输入区）。
    /// 折叠态只有下拉箭头的 2 条线，展开态多出光标 1 条。
    #[test]
    fn expanded_filterable_draws_caret() {
        let mut s = Select::new(0.0, 0.0, 240.0, 32.0);
        s.is_filterable = true;
        s.options = vec![SelectOption::new("a", "a")];
        let mut collapsed = NoopRender::new();
        s.render(&mut collapsed);

        s.is_expanded = true;
        s.reset_filter_state();
        let mut expanded = NoopRender::new();
        s.render(&mut expanded);
        assert_eq!(collapsed.lines, 2, "折叠态仅箭头");
        assert_eq!(expanded.lines, 3, "展开态 = 箭头 + 光标");
        assert!(expanded.shapes > collapsed.shapes);
    }

    // ---------- 选项级可用/不可用 ----------

    /// 单选 + 4 个选项（索引 1、3 置为禁用）：240×32 @ (0,0)
    fn select_with_disabled() -> Select {
        let mut s = Select::new(0.0, 0.0, 240.0, 32.0);
        s.options = (0..4)
            .map(|i| SelectOption::with_disabled(
                &format!("opt{}", i),
                &format!("v{}", i),
                i == 1 || i == 3,
            ))
            .collect();
        s.update_filtered_indices();
        s
    }

    /// 下拉列表第 `display_idx` 行的命中 y（未滚动、主体顶在 y=0）
    fn option_hit_y(s: &Select, display_idx: usize) -> f32 {
        let item_h = s.dropdown_item_height();
        s.wrap_content_height() + (display_idx as f32) * item_h + item_h / 2.0
    }

    /// 单选：点禁用项吞掉点击（不选中也不收起），点可用项照旧选中并收起。
    #[test]
    fn click_on_disabled_option_is_swallowed() {
        let mut s = select_with_disabled();
        s.is_expanded = true;

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 1)), "禁用项仍应吃掉该次点击");
        assert_eq!(s.selected_index, 0, "禁用项不应被选中");
        assert!(s.is_expanded, "点禁用项不应收起下拉");

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 2)));
        assert_eq!(s.selected_index, 2);
        assert!(!s.is_expanded, "点可用项应选中并收起");
    }

    /// 多选：禁用项既切不动也不派发 @change；可用项正常切换。命令式 `toggle_option` 一并拦住。
    #[test]
    fn disabled_option_cannot_be_toggled_in_multiple() {
        let mut s = multi_select();
        s.options[1].disabled = true;
        s.is_expanded = true;

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 1)));
        assert!(s.selected_set.is_empty(), "禁用项不应进入 selected_set");
        assert!(s.take_pending_change().is_none(), "不应登记 @change");
        assert!(s.is_expanded, "多选切项不收起，点禁用项也不应收起");

        assert!(s.handle_mouse_click(100.0, option_hit_y(&s, 0)));
        assert_eq!(s.selected_set, vec![0]);
        assert!(s.take_pending_change().is_some());

        s.toggle_option(1);
        assert_eq!(s.selected_set, vec![0], "命令式切换也不应落到禁用项");
        assert!(s.take_pending_change().is_none());
    }

    /// hover：禁用项不登记（不画高亮底），可用项照旧。
    #[test]
    fn hover_skips_disabled_option() {
        let mut s = select_with_disabled();
        s.is_expanded = true;

        s.handle_mouse_move(100.0, option_hit_y(&s, 1));
        assert_eq!(s.get_hovered_index(), None, "禁用项不应登记 hover");
        assert!(s.is_hovered, "仍在下拉范围内，主体应算 hover");

        s.handle_mouse_move(100.0, option_hit_y(&s, 2));
        assert_eq!(s.get_hovered_index(), Some(2));
    }

    /// 键盘导航：方向键跳过禁用项、首尾不循环；Enter 取当前 hover，无 hover 则取第一个可用项。
    #[test]
    fn keyboard_navigation_skips_disabled_options() {
        let mut s = select_with_disabled(); // 1、3 禁用
        s.is_expanded = true;

        assert!(s.move_hover_by(1), "无 hover 向下→第一个可用项");
        assert_eq!(s.get_hovered_index(), Some(0));
        assert_eq!(s.enter_target(), Some(0));

        assert!(s.move_hover_by(1), "向后一格跳过禁用的 1");
        assert_eq!(s.get_hovered_index(), Some(2));

        assert!(!s.move_hover_by(1), "末尾 3 禁用且再往后越界→保持不动");
        assert_eq!(s.get_hovered_index(), Some(2));

        assert!(s.move_hover_by(-1), "向前一格跳过禁用的 1 → 0");
        assert_eq!(s.get_hovered_index(), Some(0));
        assert!(!s.move_hover_by(-1), "首项不循环");

        s.set_hovered_index(Some(1));
        assert_eq!(s.enter_target(), Some(0), "hover 落在禁用项时退到第一个可用项");
        s.set_hovered_index(None);
        assert_eq!(s.enter_target(), Some(0));

        // 全部禁用：无落点、不位移（由调用方 Enter 分支决定收起）
        for opt in &mut s.options {
            opt.disabled = true;
        }
        assert_eq!(s.enter_target(), None);
        assert!(!s.move_hover_by(-1));
        assert_eq!(s.get_hovered_index(), None);
    }

    /// `is_option_disabled`/`set_option_disabled` 语义：越界视为不可用、置禁用不清已选。
    #[test]
    fn option_disabled_accessors_are_bounded() {
        let mut s = select_with_disabled();
        assert!(s.is_option_disabled(1) && s.is_option_disabled(3));
        assert!(!s.is_option_disabled(0));
        assert!(s.is_option_disabled(99), "越界视为不可用");

        assert!(s.set_option_disabled(1, false));
        assert!(!s.is_option_disabled(1));
        assert!(!s.set_option_disabled(99, true), "越界忽略");

        // 回显不受禁用影响：先选中再把该项置为禁用，值仍在
        s.select_by_index(0);
        s.set_option_disabled(0, true);
        assert_eq!(s.get_selected_value(), Some("v0"));
    }

    /// 控件级 `disabled`：点不开下拉、不聚焦、不 hover，也不画/不响应整体清除按钮。
    #[test]
    fn disabled_control_ignores_click_and_hover() {
        let mut s = select_with_disabled();
        s.set_attr("disabled", "true");
        assert!(s.is_disabled, "运行期 set_attr 应能写入 disabled");

        assert!(!s.handle_mouse_click(100.0, 10.0), "禁用后主体点击不消费");
        assert!(!s.is_expanded);
        assert!(!s.is_focused);
        s.handle_mouse_move(100.0, 10.0);
        assert!(!s.is_hovered, "禁用不应亮 hover 底色");

        let mut m = multi_select();
        m.set_attr("disabled", "true");
        m.is_hovered = true;
        m.set_selected_indices(vec![0]);
        assert!(m.clear_button_rect().is_none(), "禁用不应出现整体清除按钮");
        assert!(!m.handle_mouse_click(m.width - 40.0, 16.0));
        assert_eq!(m.selected_set, vec![0], "禁用不应清空已选");
    }

    /// `create_widget` 应消费 `Option` 子节点的 `disabled` 与控件级 `disabled`。
    #[test]
    fn dsl_option_disabled_is_consumed_by_factory() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Select { width: 240px height: 32px multiple: true disabled: true
            Option { label: "一线" value: "1" }
            Option { label: "二线" value: "2" disabled: true }
            Option { label: "三线" value: "3" }
        }"#;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Select 应创建成功");
        let mut guard = ptr.lock().unwrap();
        let s = guard.as_any_mut().downcast_mut::<Select>().expect("应为 Select");

        assert!(s.is_disabled, "控件级 disabled 应落到字段");
        assert!(s.is_multiple);
        assert_eq!(s.options.len(), 3);
        assert!(!s.options[0].disabled, "未声明即可用");
        assert!(s.options[1].disabled, "Option 的 disabled: true 应生效");
        assert!(!s.options[2].disabled);
        // 禁用项仍在可见列表里（只是点不动），不过滤掉
        assert_eq!(s.filtered_indices, vec![0, 1, 2]);
    }

    // ---- Overlay 下拉的视口翻转（贴窗口底不再掉出客户区） ----

    /// 造一个 `n` 项单选下拉：主体左上 `(20, y)`、宽 160，已置为展开
    fn select_with_n_options(y: f32, n: usize) -> Select {
        let mut s = Select::new(20.0, y, 160.0, 32.0);
        s.set_options((0..n)
            .map(|i| SelectOption::new(&format!("opt{}", i), &format!("v{}", i)))
            .collect());
        s.is_expanded = true;
        s
    }

    /// 下方放得下时维持向下展开（存量行为不得改变）
    #[test]
    fn dropdown_keeps_downward_when_room_below() {
        let mut s = select_with_n_options(100.0, 4);
        let entry = s.create_overlay_entry(1, 800.0, 600.0);
        let body_bottom = s.y + s.wrap_content_height();
        let (px, py, _, ph) = s.dropdown_panel_rect();

        assert_eq!((px, py), (20.0, body_bottom), "空间充足时应仍挂在主体下沿");
        assert_eq!(ph, s.dropdown_full_height(), "不触发收缩");
        // bounds 从主体顶起、cover 到面板下缘（点击主体也要被 overlay 拦到）
        assert_eq!(entry.bounds.1, s.y);
        assert_eq!(entry.bounds.1 + entry.bounds.3, py + ph);
    }

    /// 控件贴在窗口底部：整块面板翻到主体上方，且不越出窗口上下缘
    #[test]
    fn dropdown_flips_above_when_no_room_below() {
        let mut s = select_with_n_options(540.0, 5);
        let body_top = s.y;
        let body_bottom = s.y + s.wrap_content_height();
        let full_h = s.dropdown_visible_height();

        // 旧口径（恒挂下沿）在本场景把面板推到窗口外 —— 这才是翻转的前提
        assert!(body_bottom + full_h > 600.0, "本场景下方确实放不下");

        let entry = s.create_overlay_entry(1, 800.0, 600.0);
        let (_, py, _, ph) = s.dropdown_panel_rect();
        assert_eq!(py + ph, body_top, "上翻后面板下缘应贴主体上沿");
        assert!(py >= 0.0, "上翻不得顶出窗口上缘");
        assert_eq!(ph, full_h, "上方空间足够，高度不收缩");
        // 命中/bounds 与绘制同源：面板整块落在 bounds 内
        assert!(entry.bounds.1 <= py && entry.bounds.1 + entry.bounds.3 >= py + ph);
    }

    /// 上下都不够（窗口被压得很矮）：面板收进更宽裕的一侧，余下选项靠内滚
    #[test]
    fn dropdown_shrinks_into_viewport_when_both_sides_tight() {
        let mut s = select_with_n_options(60.0, 8);
        let full_h = s.dropdown_visible_height();
        let item_h = s.dropdown_item_height();
        assert!(full_h > 60.0, "本场景下方确实放不下");

        let entry = s.create_overlay_entry(1, 800.0, 100.0);
        let (_, py, _, ph) = s.dropdown_panel_rect();
        assert!(ph < full_h, "上下都不够时必须收缩面板高度");
        assert!(py >= 0.0 && py + ph <= 100.0, "收缩后面板整体落在视口内");
        assert!(ph >= item_h - 0.01, "至少保住一行，不能缩成一条缝");
        assert!(s.dropdown_scroll_max() > 0.0, "收缩后的余项应可内滚查看");
        assert!(entry.bounds.1 >= 0.0);
    }

    /// 视口未知（0）：退回旧口径，不翻转也不夹取
    #[test]
    fn dropdown_keeps_legacy_anchor_when_viewport_unknown() {
        let mut s = select_with_n_options(540.0, 5);
        let body_bottom = s.y + s.wrap_content_height();
        let entry = s.create_overlay_entry(1, 0.0, 0.0);
        let (_, py, _, ph) = s.dropdown_panel_rect();

        assert_eq!(py, body_bottom, "尺寸未知时锚主体下沿");
        assert_eq!(ph, s.dropdown_visible_height());
        assert_eq!(entry.bounds.1, 540.0);
    }

    /// 翻转后的几何钉住后，命中（内容坐标）必须落在同一块面板上：
    /// 点上翻面板的行应命中对应选项，而不是被当作「点外部收起」。
    #[test]
    fn flipped_panel_option_still_hittable() {
        let mut s = select_with_n_options(540.0, 5);
        s.create_overlay_entry(1, 800.0, 600.0);
        let (px, py, _, _) = s.dropdown_panel_hit_rect();
        let item_h = s.dropdown_item_height();

        s.handle_mouse_move(px + 10.0, py + item_h * 2.5);
        assert_eq!(s.get_hovered_index(), Some(2), "上翻后 hover 仍按面板内行号命中");

        assert!(s.handle_mouse_click(px + 10.0, py + item_h * 3.5));
        assert_eq!(s.selected_index, 3, "上翻后点第四行应选中第 3 项");
        assert!(!s.is_expanded);
        assert!(s.dropdown_placed.is_none(), "收起应清掉定锚，下次展开重算");
    }
}
