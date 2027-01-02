#[cfg(test)]
mod split_tests {
    use super::{
        TabControl, TabPane, TabStripAction, DndAuto, SplitZone, Widget, WidgetPtr,
        TAB_CLOSE_W, TAB_GAP, SPLIT_BAR_PX, SPLIT_CLOSE_W, SPLIT_RATIO_MAX, SPLIT_RATIO_MIN,
        SPLIT_TAB_W,
    };

    /// 内容区落点意图几何：默认 Top 方位、tab_height=36，故 content_rect=(0,36,400,364)。
    /// 四边各 25% 判方向带、中间判 Center、区外判 None。
    #[test]
    fn drag_split_intent_geometry() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        assert_eq!(tab.drag_split_intent(10.0, 200.0), Some(super::SplitZone::Left));
        assert_eq!(tab.drag_split_intent(390.0, 200.0), Some(super::SplitZone::Right));
        assert_eq!(tab.drag_split_intent(200.0, 40.0), Some(super::SplitZone::Top));
        assert_eq!(tab.drag_split_intent(200.0, 396.0), Some(super::SplitZone::Bottom));
        assert_eq!(tab.drag_split_intent(200.0, 200.0), Some(super::SplitZone::Center));
        // 落在标签条（y<36）不算内容区落点。
        assert_eq!(tab.drag_split_intent(200.0, 10.0), None);
    }

    /// 分屏移动与往返：拆到副栏→主栏少一页、副栏持该页；合回主栏→副栏空、数据不丢。
    /// 主栏不足两页时拒绝分屏（保证两侧均非空）。
    #[test]
    fn split_move_and_roundtrip() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        assert!(!tab.has_split());

        // 把索引 1（B）拖到左缘 → 左右分栏，B 入副栏。
        assert!(tab.move_tab_to_split(1, super::SplitZone::Left));
        assert!(tab.has_split());
        assert!(tab.split_vertical);
        assert_eq!(tab.split_page_titles(), vec!["B".to_string()]);
        assert_eq!(tab.pages.borrow().len(), 2);

        // 合回主栏末尾 → 主栏 3 页、副栏空（往返不丢数据）。
        let back = tab.move_split_tab_back(0);
        assert_eq!(back, Some(2));
        assert!(!tab.has_split());
        assert_eq!(tab.pages.borrow().len(), 3);

        // 主栏减到只剩 1 页时不可再分屏。
        tab.unsplit_all();
        let mut only = TabControl::new(0.0, 0.0, 400.0, 400.0);
        only.add_page("Solo");
        assert!(!only.move_tab_to_split(0, super::SplitZone::Right));
    }

    /// 主栏页标题（断言用）。
    fn main_titles(tab: &TabControl) -> Vec<String> {
        tab.pages.borrow().iter().map(|p| p.title.clone()).collect()
    }

    /// 第 `index` 张标签卡片在主轴上的中点屏幕坐标（与 `drag_strip_drop_index` 的累加口径一致）。
    /// 落点取该中点偏左即得插入位 `index`，避免用例里硬编码字宽估算。
    fn strip_card_mid(tab: &TabControl, index: usize) -> f32 {
        let pages = tab.pages.borrow();
        let mut main_offset = tab.strip_content_main_start();
        for (i, p) in pages.iter().enumerate() {
            let (left, right) = tab.slot_bounds(p, main_offset);
            if i == index {
                return (left + right) * 0.5;
            }
            main_offset += tab.page_main_extent(p)
                + if tab.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 }
                + TAB_GAP;
        }
        tab.strip_right_edge()
    }

    /// 同源重排语义：插入位按「移除前」给出并自行换算；选中项跟着被拖页走，其余索引同步位移。
    #[test]
    fn reorder_page_moves_selected_too() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        assert_eq!(tab.selected_index, 0);

        // A 放到「B 之后」（插入位 2）→ 实际落到索引 1，选中项随之跟到 1
        assert_eq!(tab.reorder_page(0, 2), Some(1));
        assert_eq!(main_titles(&tab), vec!["B".to_string(), "A".to_string(), "C".to_string()]);
        assert_eq!(tab.selected_index, 1);

        // C 搬到最前 → 原选中项 A 由 1 位移到 2
        assert_eq!(tab.reorder_page(2, 0), Some(0));
        assert_eq!(main_titles(&tab), vec!["C".to_string(), "B".to_string(), "A".to_string()]);
        assert_eq!(tab.selected_index, 2);

        // 同位重排不动作
        assert_eq!(tab.reorder_page(1, 1), None);
    }

    /// 框架自动接管落点一：标签条内同源重排 → `Reordered{from,to}`。
    #[test]
    fn dnd_auto_drop_reorders_in_strip() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        let (_, sy, _, sh) = tab.strip_rect();
        // 落点取第三张卡片中点偏左 → 插入位 2（B 之后），A 实落索引 1
        let x = strip_card_mid(&tab, 2) - 2.0;
        let action = tab.dnd_auto_drop(Some(0), x, sy + sh * 0.5);
        assert!(matches!(action, DndAuto::Reordered { from: 0, to: 1 }), "实际: {:?}", action);
        assert_eq!(main_titles(&tab), vec!["B".to_string(), "A".to_string(), "C".to_string()]);
    }

    /// 框架自动接管落点二：内容区四缘分屏 → `Restructured`；中间区与主栏仅一页均不介入。
    #[test]
    fn dnd_auto_drop_splits_on_edge() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        // y=200 在标签条（0..36）之外 → 走分屏意图：右缘 → 左右分栏，B 入副栏
        assert!(matches!(tab.dnd_auto_drop(Some(1), 390.0, 200.0), DndAuto::Restructured));
        assert!(tab.has_split());
        assert!(tab.split_vertical);
        assert_eq!(tab.split_page_titles(), vec!["B".to_string()]);
        assert_eq!(main_titles(&tab), vec!["A".to_string(), "C".to_string()]);

        // 落在中间区：不介入，页序原样
        assert!(matches!(tab.dnd_auto_drop(Some(0), 200.0, 200.0), DndAuto::Ignored));
        assert_eq!(main_titles(&tab), vec!["A".to_string(), "C".to_string()]);

        // 无源索引（跨组件拖来）同样不介入
        assert!(matches!(tab.dnd_auto_drop(None, 390.0, 200.0), DndAuto::Ignored));
    }

    /// 自动接管的三个门禁：默认为自身落点、整块矩形内声称持有落点（外缘放行跨组件）、四缘预览只亮缘。
    #[test]
    fn dnd_takeover_gates_and_preview() {
        let mut tab = TabControl::new(10.0, 10.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        assert!(tab.dnd_self_target_default());
        // 自身矩形 (10,10,400,400) 内归自己，矩形外不声称（跨组件拖放仍交应用侧回调）
        assert!(tab.owns_drag_drop_zone(200.0, 200.0));
        assert!(tab.owns_drag_drop_zone(15.0, 15.0));
        assert!(!tab.owns_drag_drop_zone(5.0, 200.0));
        assert!(!tab.owns_drag_drop_zone(420.0, 200.0));

        // 内容区 (10,46,400,364)：x=400 落右缘带 → 预览 Right；中间区（Center）不亮任何一块
        assert!(tab.dnd_set_preview(400.0, 200.0));
        assert_eq!(tab.split_preview(), Some(SplitZone::Right));
        assert!(tab.dnd_set_preview(200.0, 200.0));
        assert_eq!(tab.split_preview(), None);
        // 已是 None 再清 → 无变化（不触发重绘）
        assert!(!tab.dnd_clear_preview());
        assert!(tab.dnd_set_preview(400.0, 200.0));
        assert!(tab.dnd_clear_preview());
        assert_eq!(tab.split_preview(), None);
    }

    /// 分隔条拖拽：按下与标签条溢出滑块共用同一条拖拽快通道（`is_strip_dragging`/`handle_strip_drag`/`end_strip_drag`），
    /// 比例按指针占比跟随并夹到 [`SPLIT_RATIO_MIN`]..=[`SPLIT_RATIO_MAX`]。
    #[test]
    fn split_bar_drag_follows_and_clamps() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        assert!(tab.move_tab_to_split(1, SplitZone::Left));
        let (bx, by, bw, _) = tab.split_bar_rect().expect("已分屏应有分隔条");
        assert_eq!(bw, SPLIT_BAR_PX);
        assert!(tab.begin_split_bar_drag(bx + bw * 0.5, by + 10.0));
        assert!(tab.is_strip_dragging());

        // 指针贴左缘 → 副栏占比拉到上限；贴右缘 → 拉到下限
        assert!(tab.handle_strip_drag(2.0, 200.0));
        assert!((tab.split_ratio - SPLIT_RATIO_MAX).abs() < 1e-3);
        assert!(tab.handle_strip_drag(398.0, 200.0));
        assert!((tab.split_ratio - SPLIT_RATIO_MIN).abs() < 1e-3);

        // 抬起收尾并复位拖拽态
        assert!(tab.end_strip_drag());
        assert!(!tab.is_strip_dragging());
    }

    /// 副栏迷你标签条：点标题切副栏当前页，点 × 把该页合回主栏末尾并选中。
    #[test]
    fn split_strip_select_and_merge_back() {
        // 800 宽使副栏迷你标签条至少露出两个槽位（SPLIT_TAB_W + SPLIT_CLOSE_W）
        let mut tab = TabControl::new(0.0, 0.0, 800.0, 600.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        assert!(tab.move_tab_to_split(1, SplitZone::Left)); // B → 副栏
        assert!(tab.move_tab_to_split(1, SplitZone::Left)); // C → 副栏首位（主栏余 A）
        assert_eq!(tab.split_page_titles(), vec!["C".to_string(), "B".to_string()]);
        assert_eq!(main_titles(&tab), vec!["A".to_string()]);

        let (ssx, ssy, ssw, ssh) = tab.split_strip_rect().expect("已分屏应有副栏标签条");
        let slot = SPLIT_TAB_W + SPLIT_CLOSE_W;
        assert!(ssw > slot * 2.0, "副栏标签条需露出两槽，实际宽 {:.1}", ssw);
        let y = ssy + ssh * 0.5;

        // 第二槽标题区 → 切副栏当前页
        let action = tab.handle_mouse_pressed(ssx + slot + SPLIT_TAB_W * 0.5, y);
        assert!(matches!(action, TabStripAction::SplitSelected(1)), "实际: {:?}", action);
        assert_eq!(tab.split_selected, 1);
        assert_eq!(tab.split_page_titles(), vec!["C".to_string(), "B".to_string()]);

        // 第一槽 × → 该页（C）合回主栏末尾并选中
        let action = tab.handle_mouse_pressed(ssx + SPLIT_TAB_W + SPLIT_CLOSE_W * 0.5, y);
        assert!(matches!(action, TabStripAction::SplitMerged(0, 1)), "实际: {:?}", action);
        assert_eq!(main_titles(&tab), vec!["A".to_string(), "C".to_string()]);
        assert_eq!(tab.split_page_titles(), vec!["B".to_string()]);
        assert_eq!(tab.selected_index, 1);
    }

    /// 取主栏标签条第 index 个槽位中心的屏幕坐标（默认横向 Top 布局，测试辅助）。
    fn strip_slot_center(tab: &TabControl, index: usize) -> (f32, f32) {
        let (srx, sry, srw, srh) = tab.strip_rect();
        let pages = tab.pages.borrow();
        let mut main = tab.strip_content_main_start();
        for (i, page) in pages.iter().enumerate() {
            let extent = tab.page_main_extent(page);
            if i == index {
                return (main + extent * 0.5 - tab.strip_scroll, sry + srh * 0.5);
            }
            main += extent + if tab.close_on_main_axis() { TAB_CLOSE_W } else { 0.0 } + TAB_GAP;
        }
        (srx + srw * 0.5, sry + srh * 0.5)
    }

    /// 锁定切换（`switchable="false"`）：点击主栏页签主体不再切换（返回 Ignored），
    /// 程序化 `select_page` 仍可切换（受控切换语义）。
    #[test]
    fn switchable_false_blocks_strip_click() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        let (x, y) = strip_slot_center(&tab, 1);

        // 默认可切换：点击页 B 命中
        let action = tab.handle_mouse_pressed(x, y);
        assert!(matches!(action, TabStripAction::Selected(1)), "实际: {:?}", action);
        assert_eq!(tab.selected_index, 1);
        tab.handle_mouse_release(x, y);

        // switchable=false：点击页签主体被拦下、选中不变；程序化切换不受影响
        tab.switchable = false;
        let action = tab.handle_mouse_pressed(x, y);
        assert!(matches!(action, TabStripAction::Ignored), "实际: {:?}", action);
        assert_eq!(tab.selected_index, 1, "锁定后点击不应切换");
        tab.select_page(0);
        assert_eq!(tab.selected_index, 0, "程序化 select_page 不受锁定影响");
    }

    /// 页签禁用（`disabled="true"`）：禁用页点击不切换（返回 Ignored）、悬停不高亮，
    /// 其余页正常切换，程序化 `select_page` 仍可进入禁用页（受控语义）。
    #[test]
    fn disabled_page_blocks_select_others_ok() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        tab.set_page_disabled(1, true);
        assert!(tab.is_page_disabled(1));
        assert!(!tab.is_page_disabled(2));

        // 点击禁用页 B：不切换
        let (xb, yb) = strip_slot_center(&tab, 1);
        let action = tab.handle_mouse_pressed(xb, yb);
        assert!(matches!(action, TabStripAction::Ignored), "实际: {:?}", action);
        assert_eq!(tab.selected_index, 0, "禁用页点击不应切换");

        // 点击非禁用页 C：正常切换
        let (xc, yc) = strip_slot_center(&tab, 2);
        let action = tab.handle_mouse_pressed(xc, yc);
        assert!(matches!(action, TabStripAction::Selected(2)), "实际: {:?}", action);
        assert_eq!(tab.selected_index, 2, "非禁用页应正常切换");

        // 程序化进入禁用页不受限
        tab.select_page(1);
        assert_eq!(tab.selected_index, 1);
    }

    /// 副栏内多页同源重排（应用侧回写原语）：选中项跟着被拖页走。
    #[test]
    fn reorder_split_page_within_pane() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        assert!(tab.move_tab_to_split(1, SplitZone::Left));
        assert!(tab.move_tab_to_split(1, SplitZone::Left));
        assert_eq!(tab.split_page_titles(), vec!["C".to_string(), "B".to_string()]);
        assert_eq!(tab.split_selected, 0);

        assert_eq!(tab.reorder_split_page(0, 2), Some(1));
        assert_eq!(tab.split_page_titles(), vec!["B".to_string(), "C".to_string()]);
        assert_eq!(tab.split_selected, 1);
        assert_eq!(tab.reorder_split_page(0, 0), None);
    }

    /// 逐栏归属：未分屏时内容区整体归主栏、标签条不算内容区；分屏后分隔条两侧各归一栏，
    /// 副栏迷你标签条带不属任何内容栏（其命中走标签条语义）。
    #[test]
    fn pane_at_content_routes_by_split() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        assert_eq!(tab.pane_at_content(200.0, 200.0), Some(TabPane::Main));
        assert_eq!(tab.pane_at_content(300.0, 200.0), Some(TabPane::Main));
        assert_eq!(tab.pane_at_content(200.0, 10.0), None);

        assert!(tab.move_tab_to_split(1, SplitZone::Left));
        assert_eq!(tab.pane_at_content(100.0, 200.0), Some(TabPane::Main));
        assert_eq!(tab.pane_at_content(300.0, 200.0), Some(TabPane::Split));
        // 副栏顶部迷你标签条带（y<62）既非副栏内容也非主栏（主栏已在分隔条左侧截断）
        assert_eq!(tab.pane_at_content(300.0, 45.0), None);
    }

    ///  应用侧配方（跨组件拖放打开）：外部源（如项目树行）落到内容型 Tab 时框架不接管，
    /// 应用侧一行「`add_page` + [`TabControl::handle_split_drop`]」即得两种语义——
    /// 落在内容区四缘=分屏打开（新页入副栏），落在标签条／中间区=仅普通打开（不动结构）。
    #[test]
    fn foreign_drop_open_and_split_recipe() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("起始页");
        tab.add_page("占位二");

        // 落在标签条（y=10 < tab_height）：无分屏意图 → 仅追加新页，页序与结构不变。
        let idx = tab.add_page("main.rs");
        assert!(!tab.handle_split_drop(idx, 100.0, 10.0));
        assert!(!tab.has_split());
        assert_eq!(
            main_titles(&tab),
            vec!["起始页".to_string(), "占位二".to_string(), "main.rs".to_string()]
        );

        // 落在内容区右缘：新页拆入副栏=分屏打开，主栏保留原有三页。
        let idx2 = tab.add_page("view.ui");
        assert!(tab.handle_split_drop(idx2, 390.0, 200.0));
        assert!(tab.has_split());
        assert!(tab.split_vertical);
        assert_eq!(tab.split_page_titles(), vec!["view.ui".to_string()]);
        assert_eq!(
            main_titles(&tab),
            vec!["起始页".to_string(), "占位二".to_string(), "main.rs".to_string()]
        );
    }

    /// 把已建好的 Splitter 当作当前页的内容子件注入（镜像 `build_page_widgets` 产出的缓存项）。
    fn inject_page_splitter(tab: &mut TabControl, template_id: u64) -> WidgetPtr {
        use std::sync::{Arc, Mutex};
        let sp: WidgetPtr = Arc::new(Mutex::new(
            Box::new(crate::component::widget::splitter::Splitter::new(0.0, 40.0, 600.0, 360.0)) as Box<dyn Widget>
        ));
        let mut pages = tab.pages.borrow_mut();
        let page = pages.first_mut().expect("需先有一个标签页");
        page.cached_widgets.push(super::CachedWidget {
            template_id,
            tag: "Splitter".to_string(),
            widget: sp.clone(),
            click_handler: None,
            dsl_id: String::new(),
            x: 0.0,
            y: 40.0,
            width: 600.0,
            height: 360.0,
        });
        sp
    }

    /// 页内 Splitter 拖条的实时 `@input` 与抬起定值 `@change` 需按子件 component.id 冒泡
    /// （Tab 作为内容宿主补上 pending_events 上抛链，语义与顶层 Splitter 逐字一致）。
    #[test]
    fn inner_splitter_bubbles_input_and_change() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        let sp = inject_page_splitter(&mut tab, 888);

        // 按下条：只起拖，不发事件（按下不派发语义）
        assert!(tab.handle_content_click(300.0, 200.0).is_some(), "应命中页内 Splitter 的条");
        assert!(tab.take_pending_events().is_empty(), "按下不应派发任何事件");

        // 拖动到 320 → 比例 0.5 → 0.5333，实时 @input（源 id = 子件 id）
        assert!(tab.handle_content_mouse_move(320.0, 200.0), "拖动应回报变化以标脏重绘");
        let evs = tab.take_pending_events();
        assert_eq!(evs.len(), 1, "拖动应上抛一条 @input，实际 {} 条", evs.len());
        assert!(matches!(evs[0].event_type, crate::event::event::EventType::Input));
        assert_eq!(evs[0].widget_id, 888);

        // 抬起定值 → @change，并退出拖拽态
        assert!(tab.handle_mouse_release(320.0, 200.0));
        let evs = tab.take_pending_events();
        assert_eq!(evs.len(), 1, "抬起应上抛一条 @change，实际 {} 条", evs.len());
        assert!(matches!(evs[0].event_type, crate::event::event::EventType::Change));
        assert_eq!(evs[0].widget_id, 888);
        {
            let mut w = sp.lock().unwrap();
            let s = w.as_any_mut().downcast_mut::<crate::component::widget::splitter::Splitter>().unwrap();
            assert!(!s.is_dragging, "抬起后应退出拖拽态");
        }
    }

    /// 页内 Splitter 的条悬停应由 TabControl 下钻表态为 col-resize；指针移到
    /// 标签条（不属任何内容栏）后页内条的陈旧悬停须归零，不得继续误报光标。
    #[test]
    fn inner_bar_hover_surfaces_cursor_through_tab() {
        use crate::operation::cursor::CursorShape;
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        inject_page_splitter(&mut tab, 888);

        // 命中页内竖直条：由 Tab 下钻表态 col-resize（注册表只见到顶层 TabControl）
        assert!(tab.handle_content_mouse_move(300.0, 200.0), "悬停条应回报变化以标脏重绘");
        assert_eq!(
            tab.cursor_shape(),
            Some(CursorShape::ColResize),
            "页内竖直条应由 Tab 下钻表态 col-resize"
        );

        // 移到标签条（y=10 不属内容栏）：内层条再也收不到移动事件 → 需归零
        tab.handle_content_mouse_move(100.0, 10.0);
        assert_eq!(tab.cursor_shape(), None, "离开内容区后不得残留光标表态");
    }

    /// 页内 Splitter 条上折叠按钮的即时 `@change` 应由 Tab 以**该子件 id** 上抛。
    /// 折叠不经历拖拽/抬起定值，故它与 ① 那条 @input/@change 链是两个独立出口。
    #[test]
    fn page_splitter_collapse_bubbles_change_through_tab() {
        use crate::component::widget::splitter::CollapseSide;
        type PageSplitter = crate::component::widget::splitter::Splitter;
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        let sp = inject_page_splitter(&mut tab, 888);
        let (cx, cy) = {
            let mut w = sp.lock().unwrap();
            let s = w.as_any_mut().downcast_mut::<PageSplitter>().unwrap();
            s.collapsible = true;
            let (rx, ry, rw, rh) = s.collapse_rect(0, CollapseSide::Prev);
            (rx + rw / 2.0, ry + rh / 2.0)
        };
        assert!(tab.handle_content_click(cx, cy).is_some(), "应命中页内 Splitter 的折叠按钮");
        let evs = tab.take_pending_events();
        assert_eq!(evs.len(), 1, "折叠应上抛一条 @change，实际 {} 条", evs.len());
        assert!(matches!(evs[0].event_type, crate::event::event::EventType::Change));
        assert_eq!(evs[0].widget_id, 888, "事件源 id 应为页内子件 id");
        {
            let w = sp.lock().unwrap();
            let s = w.as_any().downcast_ref::<PageSplitter>().unwrap();
            assert_eq!(s.collapsed_side(0), Some(CollapseSide::Prev), "页内条应记下折叠侧");
            assert!(!s.is_dragging, "点按钮不得进入拖拽态");
        }
        // 再点同一按钮 → 展开，仍按子件 id 再发一条 @change
        let (cx2, cy2) = {
            let w = sp.lock().unwrap();
            let s = w.as_any().downcast_ref::<PageSplitter>().unwrap();
            let (rx, ry, rw, rh) = s.collapse_rect(0, CollapseSide::Prev);
            (rx + rw / 2.0, ry + rh / 2.0)
        };
        assert!(tab.handle_content_click(cx2, cy2).is_some());
        let evs2 = tab.take_pending_events();
        assert_eq!(evs2.len(), 1, "展开也应上抛一条 @change，实际 {} 条", evs2.len());
        {
            let w = sp.lock().unwrap();
            let s = w.as_any().downcast_ref::<PageSplitter>().unwrap();
            assert_eq!(s.collapsed_side(0), None, "展开后应回到未折叠态");
            assert!((s.boundaries[0] - 0.5).abs() < 1e-4, "展开应回快照 0.5，实得 {}", s.boundaries[0]);
        }
    }

    /// 把编辑态 Code 当作指定页的内容子件注入（镜像 `build_page_widgets` 产出的缓存项）。
    /// 组件矩形 (0,40,600,300) 落进未分屏主栏内容区 (0,36,600,364)，按下/滚轮均可按 bounds 命中。
    fn inject_page_code(tab: &mut TabControl, page_idx: usize, template_id: u64, dsl_id: &str) -> WidgetPtr {
        use std::sync::{Arc, Mutex};
        let mut code = crate::component::widget::code::Code::new(0.0, 40.0, 600.0, 300.0);
        code.readonly = false;
        code.id = dsl_id.to_string();
        let cw: WidgetPtr = Arc::new(Mutex::new(Box::new(code) as Box<dyn Widget>));
        let mut pages = tab.pages.borrow_mut();
        let page = pages.get_mut(page_idx).expect("需先有该标签页");
        page.cached_widget_map.insert(template_id, cw.clone());
        page.cached_widgets.push(super::CachedWidget {
            template_id,
            tag: "Code".to_string(),
            widget: cw.clone(),
            click_handler: None,
            dsl_id: dsl_id.to_string(),
            x: 0.0,
            y: 40.0,
            width: 600.0,
            height: 300.0,
        });
        cw
    }

    /// 页内内容 widget 几何必须与当前栏位内容矩形同坐标：
    /// 旧实现渲染期临时平移 `dy - scroll` 后立即复原存储坐标，导致外层布局变动后
    /// 宿主作用域命中链用旧坐标、画面用新坐标，页内 Code 点击/双击光标整行错位。
    #[test]
    fn page_content_widget_geometry_stays_anchored_to_content_rect_after_tab_y_shift() {
        struct NoopRender;
        impl huiyu_gui_graphics::render::Render for NoopRender {
            fn draw_shape(&mut self, _shape: huiyu_gui_graphics::shape::Shape) {}
            fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
            fn resize(&mut self, _width: u32, _height: u32) {}
            fn set_scale_factor(&mut self, _scale_factor: f32) {}
            fn clear(&mut self) {}
            fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
            fn flush_shapes(&mut self) {}
            fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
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

        let mut tab = TabControl::new(0.0, 70.0, 600.0, 400.0);
        tab.add_page_with_template("A", super::Component::new("Code".to_string()));
        tab.ensure_pane_widgets(TabPane::Main);
        let (_, built_cy, _, _) = tab.pane_content_rect(TabPane::Main);
        assert_eq!(tab.content_rel_y.borrow()[0], vec![0.0]);
        assert!((tab.pane_page_entries(TabPane::Main)[0].1.lock().unwrap().get_position().1 - (built_cy + 8.0)).abs() < 0.5);

        // 外层布局把 Tab 下移 30px：渲染后 widget 存储位置必须同步到新内容矩形，且不再复原。
        tab.y += 30.0;
        let (_, shifted_cy, _, _) = tab.pane_content_rect(TabPane::Main);
        tab.render_pane_content(&mut NoopRender, TabPane::Main);
        let stored_y = tab.pane_page_entries(TabPane::Main)[0].1.lock().unwrap().get_position().1;
        assert!((stored_y - (shifted_cy + 8.0)).abs() < 0.5,
            "渲染后页内 widget 存储 y 应等于当前内容矩形 y+8，实得 {} vs {}", stored_y, shifted_cy + 8.0);
        assert!((shifted_cy - built_cy - 30.0).abs() < 0.01);
    }

    /// 页内 Code 双击选词：以缓存几何反算词边界，落光标到词尾并以子件 id
    /// 冒泡 @cursorchange 与 @select（状态栏行列与选中词同步）。
    #[test]
    fn inner_code_dbclick_selects_word_and_emits_cursor_and_select() {
        struct NoopRender;
        impl huiyu_gui_graphics::render::Render for NoopRender {
            fn draw_shape(&mut self, _shape: huiyu_gui_graphics::shape::Shape) {}
            fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
            fn resize(&mut self, _width: u32, _height: u32) {}
            fn set_scale_factor(&mut self, _scale_factor: f32) {}
            fn clear(&mut self) {}
            fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
            fn flush_shapes(&mut self) {}
            fn get_text_width(&self, text: &str, _font_size: f32) -> f32 { text.chars().count() as f32 * 8.0 }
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

        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        let cw = inject_page_code(&mut tab, 0, 777, "editor_code");
        {
            let mut g = cw.lock().unwrap();
            let c = g.as_any_mut().downcast_mut::<crate::component::widget::code::Code>().unwrap();
            c.set_text("pub fn greet() {}");
        }
        cw.lock().unwrap().render(&mut NoopRender); // 捕获缓存等宽几何
        let (cx, cy) = cw.lock().unwrap().get_position();
        // gutter_w = 1*8 + 14 = 22；内容起点 +4；行高 14*1.5=21；"greet" 在列 7..12
        let hit_x = cx + 22.0 + 4.0 + 9.5 * 8.0;
        let hit_y = cy + 10.0;
        assert!(tab.handle_content_dbclick(hit_x, hit_y), "hit=({},{})", hit_x, hit_y);
        let evs = tab.take_pending_events();
        assert!(evs.iter().any(|e| e.event_type == crate::event::event::EventType::CursorChange
            && e.widget_id == 777 && e.value.as_ref().and_then(|v| v.as_str()) == Some("0:12")),
            "应回报光标到词尾，实得 {evs:?}");
        assert!(evs.iter().any(|e| e.event_type == crate::event::event::EventType::Select
            && e.widget_id == 777 && e.value.as_ref().and_then(|v| v.as_str()) == Some("greet")),
            "应回报选中词，实得 {evs:?}");
        let c = cw.lock().unwrap();
        let code = c.as_any().downcast_ref::<crate::component::widget::code::Code>().unwrap();
        assert_eq!((code.cursor_line, code.cursor_col), (0, 12));
        assert_eq!(code.get_selected_text().as_deref(), Some("greet"));
    }

    /// 页内 Code 按下——聚焦并进入原生拖动扩展选区态；Tab 桥无 render，
    /// 几何未捕获时容错为「只聚焦起拖、不落点」（不 panic、不派发按下事件）。
    #[test]
    fn inner_code_press_focuses_and_starts_drag() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        let cw = inject_page_code(&mut tab, 0, 777, "editor_code");

        assert!(tab.handle_content_click(100.0, 100.0).is_some(), "应命中页内 Code");
        // 页内 Code 按下点击定位 → 以子件 id 冒泡一条 @cursorchange（与 registry 顶层按下臂同语义），
        // 仍不派 @input/@select。
        let evs = tab.take_pending_events();
        assert_eq!(evs.len(), 1, "按下应仅派发一条 @cursorchange，实际 {} 条", evs.len());
        assert!(matches!(evs[0].event_type, crate::event::event::EventType::CursorChange), "按下应派发 @cursorchange");
        assert_eq!(evs[0].widget_id, 777, "事件源 id 应为页内子件 id");
        {
            let w = cw.lock().unwrap();
            let c = w.as_any().downcast_ref::<crate::component::widget::code::Code>().unwrap();
            assert!(c.is_focused, "按下应聚焦");
            assert!(c.is_dragging, "按下应进入拖选态");
        }
        assert!(tab.is_inner_code_dragging(), "Tab 应自述页内 Code 正在拖选（registry 据此登记拖拽目标）");

        // 抬起无选区 → 退出拖选态、不发 @select
        tab.handle_mouse_release(100.0, 100.0);
        assert!(!tab.is_inner_code_dragging());
        assert!(tab.take_pending_events().is_empty(), "空选区抬起不得派发");
    }

    /// 页内 Code 的非空选区在抬起时以**子件 id** 冒泡 @select（携选中文字），
    /// 与 registry 顶层 Code 抬起臂同语义——DSL 的 @select handler 注册在子件 id 上。
    #[test]
    fn inner_code_selection_bubbles_select_by_child_id() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        let cw = inject_page_code(&mut tab, 0, 777, "");

        // 按下起拖 → reveal_range 造非空选区（无头环境等价「拖动扩展」，不依赖渲染几何）
        assert!(tab.handle_content_click(100.0, 100.0).is_some());
        {
            let mut w = cw.lock().unwrap();
            let c = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>().unwrap();
            c.text = "fn main() {}".to_string();
            c.reveal_range(0, 2);
        }
        assert!(tab.handle_mouse_release(100.0, 100.0));
        let evs = tab.take_pending_events();
        // 抬起非空选区冒泡 @select +  按下点击定位追加 @cursorchange → 共两条。
        assert_eq!(evs.len(), 2, "抬起应上抛 @select、按下应上抛 @cursorchange，实际 {} 条", evs.len());
        assert!(evs.iter().any(|e| matches!(e.event_type, crate::event::event::EventType::CursorChange)), "按下应冒泡 @cursorchange");
        let sel = evs.iter().find(|e| matches!(e.event_type, crate::event::event::EventType::Select)).expect("应有一条 @select");
        assert_eq!(sel.widget_id, 777, "事件源 id 应为页内子件 id");
        assert_eq!(sel.value.clone().map(|v| v.to_string()), Some("fn".to_string()));
    }

    /// 页内 Code 的逐字符 @input 与命名按键 @input 均按子件 id 冒泡（携实时全文）；
    /// clear_input_focus 清页内 Code 焦点后编辑链须停摆。
    #[test]
    fn inner_code_bubbles_input_by_child_id() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        inject_page_code(&mut tab, 0, 777, "");

        // 按下聚焦编辑态，逐字符输入
        assert!(tab.handle_content_click(100.0, 100.0).is_some());
        assert!(tab.handle_char_input('a'));
        assert!(tab.handle_char_input('b'));
        let evs = tab.take_pending_events();
        // 两字符各冒泡一条 @input；：按下 + 每字符再并行冒泡 @cursorchange。
        let inputs: Vec<_> = evs.iter().filter(|e| matches!(e.event_type, crate::event::event::EventType::Input)).collect();
        assert_eq!(inputs.len(), 2, "两字符应各发一条 @input");
        assert_eq!(inputs[0].widget_id, 777);
        assert_eq!(inputs[1].value.clone().map(|v| v.to_string()), Some("ab".to_string()));
        assert!(evs.iter().any(|e| matches!(e.event_type, crate::event::event::EventType::CursorChange)), "输入应冒泡 @cursorchange");

        // 命名按键（退格）同样按子件 id 冒泡
        assert!(tab.handle_key_event("Backspace", crate::event::KeyMods::default()));
        let evs = tab.take_pending_events();
        let bs_input = evs.iter().find(|e| matches!(e.event_type, crate::event::event::EventType::Input)).expect("退格应发一条 @input");
        assert_eq!(bs_input.widget_id, 777);
        assert_eq!(bs_input.value.clone().map(|v| v.to_string()), Some("a".to_string()));
        assert!(evs.iter().any(|e| matches!(e.event_type, crate::event::event::EventType::CursorChange)), "退格应冒泡 @cursorchange");

        // 失焦清除后不再吃字符
        assert!(tab.clear_input_focus(), "页内 Code 聚焦时 clear_input_focus 应报有变更");
        assert!(!tab.handle_char_input('c'), "失焦后字符输入不应被页内 Code 消费");
        assert!(tab.take_pending_events().is_empty());
    }

    /// 滚轮命中页内 Code → 滚其自身 scroll_y 并消费；未命中回退 false（调用方整页滚动）。
    #[test]
    fn page_code_wheel_consumed_and_falls_back() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        let cw = inject_page_code(&mut tab, 0, 777, "");
        {
            let mut w = cw.lock().unwrap();
            let c = w.as_any_mut().downcast_mut::<crate::component::widget::code::Code>().unwrap();
            c.text = (0..100).map(|i| format!("l{}", i)).collect::<Vec<_>>().join("\n");
            c.line_height = 20.0;
        }
        // Code bounds (0,40,600,300) 内 → 消费并滚自身（delta 正=向下，与 Code::scroll_by 同口径）
        assert!(tab.handle_content_wheel(100.0, 100.0, 30.0));
        {
            let w = cw.lock().unwrap();
            let c = w.as_any().downcast_ref::<crate::component::widget::code::Code>().unwrap();
            assert_eq!(c.scroll_y, 30.0, "页内 Code 应自身滚动 30");
        }
        // 标签条 (y=10) 不属任何内容栏 → 未消费，交回整页滚动链
        assert!(!tab.handle_content_wheel(100.0, 10.0, 30.0));
    }

    /// 同模板多页共享同一 dsl_id/template_id（`TabTemplate` 实例化保留 component.id）时，
    /// 命令寻址须**当前页优先**命中可见页实例；切页后命中另一实例。
    #[test]
    fn dsl_id_lookup_prefers_current_page() {
        use std::sync::Arc;
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        let a = inject_page_code(&mut tab, 0, 777, "editor_code");
        let b = inject_page_code(&mut tab, 1, 777, "editor_code");

        // 当前页 = 主栏 0 → 命中 A 实例（template_id 相同，按 id 寻址同样当前页优先）
        let hit = tab.find_widget_by_dsl_id("editor_code").expect("应按 dsl_id 命中页内 Code");
        assert!(Arc::ptr_eq(&hit, &a), "当前页 A 应优先命中");
        let hit2 = tab.find_widget_by_id(777).expect("应按 template_id 命中");
        assert!(Arc::ptr_eq(&hit2, &a));

        // 切到 B 页 → 同 id 解析到 B 实例
        tab.selected_index = 1;
        let hit3 = tab.find_widget_by_dsl_id("editor_code").expect("切页后仍应命中");
        assert!(Arc::ptr_eq(&hit3, &b), "当前页优先应随 selected_index 切换");

        // 空串 id 早退不命中（防误命中未设 id 的页内件）
        assert!(tab.find_widget_by_dsl_id("").is_none());
    }

    /// 应用侧模型驱动的分屏重放——`set_pages_from_data` 全量重注后，按存档标题
    /// `page_index_of_title` 反查主栏索引并 `move_tab_to_split` 即可复原副栏；
    /// 已入副栏的页不再命中主栏反查（标签条/索引映射不含它）。
    #[test]
    fn page_index_of_title_supports_split_replay() {
        use crate::component::widget::tab::TabDynamicPage;
        let mk = || {
            vec![
                TabDynamicPage { title: "a.rs".to_string(), type_key: String::new(), vars: Default::default() },
                TabDynamicPage { title: "b.rs".to_string(), type_key: String::new(), vars: Default::default() },
            ]
        };
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.set_pages_from_data(mk());
        let i = tab.page_index_of_title("b.rs").expect("应按标题反查到主栏页索引");
        assert_eq!(i, 1);
        assert!(tab.move_tab_to_split(i, SplitZone::Right));
        assert_eq!(tab.split_page_titles(), vec!["b.rs".to_string()]);
        assert!(tab.page_index_of_title("b.rs").is_none(), "副栏页不应再命中主栏反查");

        // 重放：模型全量重注后，存档的 (标题, 缘分) 仍能重建同一分屏形态
        tab.set_pages_from_data(mk());
        let j = tab.page_index_of_title("b.rs").expect("重注后按标题仍应查到主栏页");
        assert!(tab.move_tab_to_split(j, SplitZone::Right));
        assert_eq!(tab.split_page_titles(), vec!["b.rs".to_string()]);
        assert_eq!(tab.get_page_count(), 1, "主栏应仅剩 a.rs");
    }

    /// （真机回归）：分屏态须随整树重建往返存活——`data_pages_snapshot` 携带副栏标题/方向/比例，
    /// 重建后新实例经 `restore_data_pages` 自动重放分屏（无需应用侧 sync 再插一手）。
    /// 覆盖真机现象：设计器 `open_file→switch_mode` 触发重建会把已生效分屏抹平回主栏。
    #[test]
    fn split_state_survives_tree_rebuild_roundtrip() {
        use crate::component::widget::tab::TabDynamicPage;
        let mk = || {
            vec![
                TabDynamicPage { title: "a.rs".to_string(), type_key: String::new(), vars: Default::default() },
                TabDynamicPage { title: "b.rs".to_string(), type_key: String::new(), vars: Default::default() },
                TabDynamicPage { title: "c.rs".to_string(), type_key: String::new(), vars: Default::default() },
            ]
        };
        // 源实例：三页，把 b.rs 分到右副栏
        let mut src = TabControl::new(0.0, 0.0, 800.0, 500.0);
        src.set_pages_from_data(mk());
        let i = src.page_index_of_title("b.rs").unwrap();
        assert!(src.move_tab_to_split(i, SplitZone::Right));
        src.split_ratio = 0.4;
        assert!(src.has_split());
        assert_eq!(src.get_page_count(), 2, "主栏应剩 a.rs / c.rs");

        // 抓取快照 → 模拟重建后对全新实例回注
        let (pages, selected, split) = src.data_pages_snapshot().expect("data 驱动应有快照");
        assert_eq!(split.titles, vec!["b.rs".to_string()]);
        assert!(split.vertical);
        let mut fresh = TabControl::new(0.0, 0.0, 800.0, 500.0);
        fresh.restore_data_pages(pages, selected, split);

        // 回注后分屏形态自动复原
        assert!(fresh.has_split(), "重建后副栏应仍非空");
        assert_eq!(fresh.split_page_titles(), vec!["b.rs".to_string()]);
        assert_eq!(fresh.get_page_count(), 2, "主栏应仅剩 a.rs / c.rs");
        assert_eq!(fresh.page_index_of_title("b.rs"), None, "b.rs 不应在主栏");
        assert!((fresh.split_ratio - 0.4).abs() < 1e-5, "分隔条比例应回注");
        assert!(fresh.split_vertical, "方向应保持左右");
    }

    /// `detach_page` 从主栏移出指定页并回返其 [`TabDynamicPage`]（标题/模板键），
    /// 越界返 `None`；拆出后页数减一、选中索引钳制到有效区。
    #[test]
    fn detach_page_returns_data_and_clamps_selection() {
        use crate::component::widget::tab::TabDynamicPage;
        let mk = || {
            vec![
                TabDynamicPage { title: "a.rs".to_string(), type_key: "code".to_string(), vars: Default::default() },
                TabDynamicPage { title: "b.rs".to_string(), type_key: "code".to_string(), vars: Default::default() },
                TabDynamicPage { title: "c.rs".to_string(), type_key: "code".to_string(), vars: Default::default() },
            ]
        };
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.set_pages_from_data(mk());
        tab.selected_index = 2; // 选中末页 c.rs

        // 拆出中间页 b.rs → 回返其数据
        let detached = tab.detach_page(1).expect("应回返被拆页数据");
        assert_eq!(detached.title, "b.rs");
        assert_eq!(detached.type_key, "code", "应回返模板键供新窗重宿主");
        assert_eq!(tab.get_page_count(), 2, "主栏应仅剩 a.rs / c.rs");
        assert_eq!(tab.page_index_of_title("b.rs"), None, "b.rs 已不在主栏");
        assert!(tab.selected_index < tab.get_page_count(), "选中索引应钳制到有效区");

        // 越界拆出返 None（不伤既有页）
        assert!(tab.detach_page(99).is_none());
        assert_eq!(tab.get_page_count(), 2);
    }

    /// `drag_detach_intent` 与 `drag_split_intent` 互补——内容区**内**任一点都不是拆出
    /// （四缘分屏 / 中部 Center）；内容区**外**（标签条 / 上下左右越界）才是拆出意图。
    #[test]
    fn drag_detach_intent_is_complement_of_split() {
        let mut tab = TabControl::new(100.0, 50.0, 400.0, 300.0);
        tab.tab_height = 34.0;
        tab.tab_position = crate::component::widget::tab::TabPosition::Top;
        // content_rect = (100, 84, 400, 266)
        // 内容区内：左缘/中部均非拆出
        assert!(!tab.drag_detach_intent(110.0, 100.0), "内容区左缘带内 = 分屏，非拆出");
        assert!(!tab.drag_detach_intent(300.0, 200.0), "内容区中部 = Center，非拆出");
        // 标签条（内容区上方）= 拆出
        assert!(tab.drag_detach_intent(300.0, 60.0), "标签条在内容区外 = 拆出意图");
        // 内容区四向越界 = 拆出
        assert!(tab.drag_detach_intent(90.0, 200.0), "左越界");
        assert!(tab.drag_detach_intent(510.0, 200.0), "右越界");
        assert!(tab.drag_detach_intent(300.0, 360.0), "下越界");
    }

    /// 静态 DSL Tab 的选中页改由运行期态钩子搬运（取代只扫顶层的
    /// `get_all_stacked_selections`，那对嵌在 Splitter/ScrollView 里的 Tab 抓不到）。
    #[test]
    fn selected_page_survives_snapshot_restore_roundtrip() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        tab.select_page(2);
        let st = tab.runtime_state_snapshot(&[]).expect("选中页恒交载荷");

        let mut fresh = TabControl::new(0.0, 0.0, 400.0, 400.0);
        fresh.add_page("A");
        fresh.add_page("B");
        fresh.add_page("C");
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.selected_index, 2);
        assert_eq!(fresh.get_selected_title(), Some("C".to_string()));
    }

    /// 重建后页变少（热重载删页）：选中下标越界就整体不动（`select_page` 自带越界保护），
    /// 不能 panic、也不能跳到末页。
    #[test]
    fn restore_keeps_selection_when_pages_shrank() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 400.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        tab.select_page(2);
        let st = tab.runtime_state_snapshot(&[]).unwrap();

        let mut fresh = TabControl::new(0.0, 0.0, 400.0, 400.0);
        fresh.add_page("A");
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.selected_index, 0, "只剩一页时保持首页");
    }

    /// 副栏（分屏）选中页同样搬运，且只在副栏仍有该页时复位。
    #[test]
    fn split_pane_selection_is_restored_when_still_valid() {
        let mut tab = TabControl::new(0.0, 0.0, 800.0, 600.0);
        tab.add_page("A");
        tab.add_page("B");
        tab.add_page("C");
        assert!(tab.move_tab_to_split(1, SplitZone::Left));
        assert!(tab.move_tab_to_split(1, SplitZone::Left));
        assert_eq!(tab.split_page_titles(), vec!["C".to_string(), "B".to_string()]);
        tab.split_selected = 1;
        let st = tab.runtime_state_snapshot(&[]).unwrap();

        let mut fresh = TabControl::new(0.0, 0.0, 800.0, 600.0);
        fresh.add_page("A");
        fresh.add_page("B");
        fresh.add_page("C");
        assert!(fresh.move_tab_to_split(1, SplitZone::Left));
        assert!(fresh.move_tab_to_split(1, SplitZone::Left));
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.split_selected, 1, "副栏选中页应复位");

        // 副栏只剩一页 → 越界的副栏选中不动，而主栏选中仍照常回注
        let mut single = TabControl::new(0.0, 0.0, 800.0, 600.0);
        single.add_page("A");
        single.add_page("B");
        single.add_page("C");
        assert!(single.move_tab_to_split(1, SplitZone::Left));
        single.select_page(1);
        let st2 = single.runtime_state_snapshot(&[]).unwrap();
        let mut narrow = TabControl::new(0.0, 0.0, 800.0, 600.0);
        narrow.add_page("A");
        narrow.add_page("B");
        narrow.add_page("C");
        assert!(narrow.move_tab_to_split(1, SplitZone::Left));
        narrow.restore_runtime_state(st2);
        assert_eq!(narrow.split_selected, 0);
        assert_eq!(narrow.selected_index, 1);
    }

    /// `tab-width` 只收窄标签条主轴长度，内容区保持全宽；未声明时逐字回退组件尺寸（零回归）。
    #[test]
    fn tab_width_limits_strip_main_axis_only() {
        use crate::component::widget::tab::TabPosition;

        // 横向 Top：缺省 strip_rect 主轴宽 = 组件宽；声明后 = tab_width，且内容区仍占全宽。
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.tab_height = 36.0;
        tab.tab_position = TabPosition::Top;
        assert_eq!(tab.tab_width, None, "新建缺省应为 None");
        let (sx, _sy, sw, sh) = tab.strip_rect();
        assert_eq!((sx, sw, sh), (0.0, 400.0, 36.0), "缺省时标签条横跨组件全宽");

        tab.tab_width = Some(280.0);
        let (_sx, _sy, sw, _sh) = tab.strip_rect();
        assert_eq!(sw, 280.0, "tab-width 生效：标签条主轴收窄为 280");
        let (cx, _cy, cw, _ch) = tab.content_rect();
        assert_eq!((cx, cw), (0.0, 400.0), "内容区不受 tab-width 影响，仍占全宽");

        // 竖向 Left：主轴是高度，tab-width 缩短条带纵向长度，交叉轴厚度仍是 tab_height（宽）。
        let mut vtab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        vtab.tab_height = 110.0;
        vtab.tab_position = TabPosition::Left;
        vtab.tab_width = Some(150.0);
        let (vx, vy, vw, vh) = vtab.strip_rect();
        assert_eq!((vx, vy, vw, vh), (0.0, 0.0, 110.0, 150.0), "竖向：交叉轴宽=tab_height、主轴长=tab-width");
    }

    // ==================== ：页签宽策略与溢出形态 ====================

    ///  页签固有宽改按「脚本感知的字符宽」估算——全角 1.0em、半角 0.55em。
    /// 钉住业务症状的原样数字：7 个汉字（诊断工作量统计）改造前 `20 + 21字节×9 = 209`，
    /// 现在应收到 `20 + 7×13 = 111`（13 号字一个汉字实测约 13px）；纯英文页签按 0.55em 收窄。
    #[test]
    fn tab_page_width_estimates_by_script_aware_char_width() {
        let page = super::TabPage::new("诊断工作量统计");
        assert!((page.width - 111.0).abs() < 0.01, "7 个全角字 = 20 + 7×13，改造前是 209");

        let latin = super::TabPage::new("ab");
        assert!((latin.width - (20.0 + 2.0 * 13.0 * 0.55)).abs() < 0.01, "2 个半角字 = 20 + 2×7.15");

        // 全角/半角混排与空标题
        let mixed = super::TabPage::new("ab统计");
        assert!((mixed.width - (20.0 + (2.0 * 13.0 * 0.55 + 2.0 * 13.0))).abs() < 0.01);
        assert!((super::TabPage::new("").width - 28.0).abs() < 0.01, "空标题落到 28px 下限，保证可点");
    }

    ///  `tab-padding` 接通——页签宽 = 文字宽 + 2×pad，下限 [`TAB_ITEM_MIN_WIDTH`]；
    /// 未声明时沿用缺省算式（零回归）。新加的页同样吃策略。
    #[test]
    fn tab_padding_is_wired_into_page_width() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        assert_eq!(tab.tab_padding, None, "未声明时必须是 None（缺省算式，存量零回归）");
        tab.add_page("诊断工作量统计");
        assert!((tab.pages.borrow()[0].width - 111.0).abs() < 0.01, "缺省算式 = 20 + 文字宽");

        tab.tab_padding = Some(12.0);
        tab.refresh_page_widths();
        assert!((tab.pages.borrow()[0].width - (7.0 * 13.0 + 24.0)).abs() < 0.01, "文字宽 91 + 2×12");
        tab.add_page("诊断工作量统计");
        assert!((tab.pages.borrow()[1].width - (7.0 * 13.0 + 24.0)).abs() < 0.01, "add_page 也按策略折算");

        // 下限：1 个半角字 + 2×2px pad 远小于 40 ⇒ 钳到 40
        tab.tab_padding = Some(2.0);
        tab.add_page("a");
        assert_eq!(tab.pages.borrow()[2].width, super::TAB_ITEM_MIN_WIDTH, "过窄页签钳到下限");
    }

    ///  `tab-item-width` 整条等宽；`TabPage { width }` 逐枚声明且 refresh 不覆写。
    #[test]
    fn tab_item_width_and_per_page_width_are_honored() {
        // 整条等宽
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.tab_item_width = Some(96.0);
        tab.add_page("A");
        tab.add_page("很长很长的中文标题");
        tab.refresh_page_widths();
        assert!(tab.pages.borrow().iter().all(|p| (p.width - 96.0).abs() < 0.01), "等宽声明覆盖所有页");

        // 逐枚声明：refresh 保留声明值（ellipsis 除外，见下一条）
        let mut tab2 = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab2.add_page("A");
        tab2.add_page("B");
        tab2.set_page_width(1, 96.0);
        assert!(tab2.pages.borrow()[1].custom_width, "逐枚声明要置 custom_width 位");
        tab2.refresh_page_widths();
        assert!(tab2.pages.borrow()[1].width - 96.0 < 0.01, "声明宽不被策略覆写");
        assert!(tab2.pages.borrow()[0].width < 96.0, "未声明页仍走缺省算式");

        // 过小的逐枚宽钳到下限
        tab2.set_page_width(0, 5.0);
        assert_eq!(tab2.pages.borrow()[0].width, super::TAB_ITEM_MIN_WIDTH);
    }

    ///  模板估算的 Label/Text 分支优先取节点声明的 `width`，
    /// 且文字系数按脚本分开（全角 1.0em）——4 字以上中文标题不再字压字。
    #[test]
    fn template_node_width_prefers_declared_width_and_fullwidth_chars() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        // 声明了 width 的 Label：直接取声明值（改造前按 0.62 系数算成 8.06×fs）
        let mut labeled = super::Component::new("Label".to_string());
        labeled.attributes.insert("text".to_string(), super::AttrValue::String("{{title}}".to_string()));
        labeled.attributes.insert("width".to_string(), super::AttrValue::Number(120.0, Some("px".to_string())));
        assert_eq!(tab.estimate_node_width(&labeled, "诊断工作"), 120.0);

        // 未声明 width：全角按 1.0em（4 字 × 13 = 52，改造前 4×13×0.62 = 32.2）
        let mut bare = super::Component::new("Label".to_string());
        bare.attributes.insert("text".to_string(), super::AttrValue::String("{{title}}".to_string()));
        assert!((tab.estimate_node_width(&bare, "诊断工作") - 52.0).abs() < 0.01);
    }

    ///  `ellipsis` 模式——溢出页签被等分压缩回视口内 ⇒ 不再出滚动箭头、不可滚；
    /// 声明过的逐枚宽同样被压；竖向不参与（页签主轴是固定行高）。
    #[test]
    fn ellipsis_overflow_caps_pages_and_hides_arrows() {
        // 先钉住 Scroll 缺省：8 枚宽页签在 400 宽条带里溢出 ⇒ 可滚（缺省形态不变）
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        for i in 0..8 {
            tab.add_page(&format!("统计维度{}", i));
        }
        tab.refresh_page_widths();
        assert_eq!(tab.tab_overflow, super::TabOverflow::Scroll, "缺省必须仍是 scroll");
        assert!(tab.strip_can_hscroll(), "Scroll 模式下 8 枚宽页签应溢出可滚");

        // ellipsis：压缩到 (400 − 8×4)/8 = 46 ⇒ 总长收进条带，箭头消失、无可滚量
        tab.tab_overflow = super::TabOverflow::Ellipsis;
        tab.refresh_page_widths();
        assert!(!tab.strip_can_hscroll(), "ellipsis 模式不应再有可滚量");
        assert!(!tab.strip_arrows_shown(), "ellipsis 模式不应出现 < > 溢出箭头");
        for p in tab.pages.borrow().iter() {
            assert!((p.width - 46.0).abs() < 0.01, "每枚页签应被压到等分份额 46");
        }

        // 逐枚声明的宽也被压缩（宁可缩略也不出箭头的语义优先）
        let mut tab2 = TabControl::new(0.0, 0.0, 200.0, 300.0);
        tab2.add_page("A");
        tab2.add_page("B");
        tab2.set_page_width(0, 180.0);
        tab2.tab_overflow = super::TabOverflow::Ellipsis;
        tab2.refresh_page_widths();
        let cap = (200.0 - 2.0 * super::TAB_GAP) / 2.0;
        assert!(tab2.pages.borrow()[0].width <= cap, "声明宽超出等分份额时同样被压");

        // 竖向回落 Scroll：不压行高
        let mut vtab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        vtab.tab_position = super::TabPosition::Left;
        vtab.add_page("统计维度一");
        vtab.add_page("统计维度二");
        vtab.tab_overflow = super::TabOverflow::Ellipsis;
        vtab.refresh_page_widths();
        assert!(vtab.pages.borrow()[0].width > 46.0, "竖向页签的横向声明值不参与 ellipsis 压缩");
    }

    /// `set_pages_from_data`（动态页）同样吃当前页签宽策略。
    #[test]
    fn data_driven_pages_follow_the_width_policy() {
        use super::TabDynamicPage;
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.tab_item_width = Some(80.0);
        tab.set_pages_from_data(vec![
            TabDynamicPage { title: "甲".to_string(), type_key: "t".to_string(), vars: Default::default() },
            TabDynamicPage { title: "乙".to_string(), type_key: "t".to_string(), vars: Default::default() },
        ]);
        assert!(tab.pages.borrow().iter().all(|p| (p.width - 80.0).abs() < 0.01), "动态页也应整条等宽");
    }
}
#[cfg(test)]
mod template_layout_tests {
    use super::{AttrValue, Component, TabControl};

    /// 页面模板里的 HLayout 与 List/Tree 行模板同口径：`padding-left/right` 收缩可用宽、
    /// `space` 只在相邻子件之间插入（共 n-1 个 gap），hidden 子件不占位。
    /// `padding-left: 6` + `padding-right: 4` + `space: 8` 下
    /// 「42 固定 / 权重 / 80 固定 / 60 固定」应铺满 400 宽，行末子件停在 padding 内侧（496）。
    #[test]
    fn hlayout_honors_space_and_padding() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);

        let mut fixed = Component::new("Label".to_string());
        fixed.attributes.insert("text".to_string(), AttrValue::String("序号".to_string()));
        fixed.attributes.insert("width".to_string(), AttrValue::Number(42.0, Some("px".to_string())));

        // hidden 子件：既不出现在结果里，也不占 gap
        let mut hidden = Component::new("Label".to_string());
        hidden.attributes.insert("text".to_string(), AttrValue::String("隐藏".to_string()));
        hidden.attributes.insert("width".to_string(), AttrValue::Number(50.0, Some("px".to_string())));
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut stretch = Component::new("Label".to_string());
        stretch.attributes.insert("text".to_string(), AttrValue::String("标题".to_string()));
        stretch.attributes.insert("width".to_string(), AttrValue::Number(0.0, Some("px".to_string())));
        stretch.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut tail = Component::new("Label".to_string());
        tail.attributes.insert("text".to_string(), AttrValue::String("说明".to_string()));
        tail.attributes.insert("width".to_string(), AttrValue::Number(80.0, Some("px".to_string())));

        let mut button = Component::new("Button".to_string());
        button.attributes.insert("text".to_string(), AttrValue::String("查看".to_string()));
        button.attributes.insert("width".to_string(), AttrValue::Number(60.0, Some("px".to_string())));
        button.attributes.insert("height".to_string(), AttrValue::Number(28.0, Some("px".to_string())));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("height".to_string(), AttrValue::Number(36.0, Some("px".to_string())));
        row.attributes.insert("space".to_string(), AttrValue::Number(8.0, Some("px".to_string())));
        row.attributes.insert("padding-left".to_string(), AttrValue::Number(6.0, Some("px".to_string())));
        row.attributes.insert("padding-right".to_string(), AttrValue::Number(4.0, Some("px".to_string())));
        row.children.push(fixed);
        row.children.push(hidden);
        row.children.push(stretch);
        row.children.push(tail);
        row.children.push(button);

        let pos = tab.calc_hlayout_child_positions(&row, 100.0, 0.0, 400.0, 36.0);
        assert_eq!(pos.len(), 4, "hidden 子件不应列入布局位置");
        // 元组是 (x, y, w, h, child)：交叉轴 y 未声明时恒等于传入的 item_y(0)。
        assert_eq!((pos[0].0, pos[0].2), (106.0, 42.0), "首个子件从 padding-left 起（100+6）");
        assert_eq!((pos[1].0, pos[1].2), (156.0, 184.0), "权重子件宽 = 400-10(padding)-182(固定)-24(三个 gap)");
        assert_eq!((pos[2].0, pos[2].2), (348.0, 80.0));
        assert_eq!((pos[3].0, pos[3].2), (436.0, 60.0));
        assert_eq!(pos[3].0 + pos[3].2, 496.0, "行末子件右端应停在 padding-right 内侧");
        assert_eq!((pos[0].1, pos[3].1), (0.0, 0.0), "未写对齐属性时子件仍贴行顶（零回归）");
    }

    /// VLayout 同口径：`padding-*` 收缩内容框、`space` 只在可见子件之间插入，
    /// hidden 子件不占位也不占 gap（旧实现 padding 全忽略、gap 还按含 hidden 的子件数算）。
    /// 400×300 内容框、padding 上 4 / 下 6 / 左 5 / 右 5、space 10 下，
    /// 「30 高 / hidden 100 / 权重 / 40 高」应纵向铺满，末子件下缘停在 padding-bottom 内侧（294）。
    #[test]
    fn vlayout_honors_space_and_padding() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);

        let mut head = Component::new("Label".to_string());
        head.attributes.insert("text".to_string(), AttrValue::String("标题".to_string()));
        head.attributes.insert("height".to_string(), AttrValue::Number(30.0, Some("px".to_string())));

        let mut hidden = Component::new("Label".to_string());
        hidden.attributes.insert("text".to_string(), AttrValue::String("隐藏".to_string()));
        hidden.attributes.insert("height".to_string(), AttrValue::Number(100.0, Some("px".to_string())));
        hidden.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut stretch = Component::new("Label".to_string());
        stretch.attributes.insert("text".to_string(), AttrValue::String("正文".to_string()));
        stretch.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut foot = Component::new("Input".to_string());
        foot.attributes.insert("height".to_string(), AttrValue::Number(40.0, Some("px".to_string())));

        let mut column = Component::new("VLayout".to_string());
        column.attributes.insert("space".to_string(), AttrValue::Number(10.0, Some("px".to_string())));
        column.attributes.insert("padding-top".to_string(), AttrValue::Number(4.0, Some("px".to_string())));
        column.attributes.insert("padding-bottom".to_string(), AttrValue::Number(6.0, Some("px".to_string())));
        column.attributes.insert("padding-left".to_string(), AttrValue::Number(5.0, Some("px".to_string())));
        column.attributes.insert("padding-right".to_string(), AttrValue::Number(5.0, Some("px".to_string())));
        column.children.push(head);
        column.children.push(hidden);
        column.children.push(stretch);
        column.children.push(foot);

        let pos = tab.calc_vlayout_child_positions(&column, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(pos.len(), 3, "hidden 子件不应列入布局位置");
        // 内容框 = 400-10 宽 × 300-10 高；权重子件高 = 290-70(固定)-20(两个 gap)
        assert_eq!((pos[0].0, pos[0].1, pos[0].2, pos[0].3), (5.0, 4.0, 390.0, 30.0), "首个子件从 padding-left/top 起");
        assert_eq!((pos[1].1, pos[1].2, pos[1].3), (44.0, 390.0, 200.0), "权重子件吃满扣掉 padding 与 gap 后的余高");
        assert_eq!((pos[2].1, pos[2].3), (254.0, 40.0));
        assert_eq!(pos[2].1 + pos[2].3, 294.0, "末子件下缘应停在 padding-bottom 内侧");

        // 未声明高度的子件填满内容框高度（旧实现填的是含 padding 的整框）
        let mut solo = Component::new("VLayout".to_string());
        solo.attributes.insert("padding-top".to_string(), AttrValue::Number(4.0, Some("px".to_string())));
        solo.attributes.insert("padding-bottom".to_string(), AttrValue::Number(6.0, Some("px".to_string())));
        let mut leaf = Component::new("Label".to_string());
        leaf.attributes.insert("text".to_string(), AttrValue::String("铺满".to_string()));
        solo.children.push(leaf);
        let pos = tab.calc_vlayout_child_positions(&solo, 0.0, 0.0, 400.0, 300.0);
        assert_eq!((pos[0].1, pos[0].3), (4.0, 290.0), "默认高度应扣掉上下 padding");
    }

    ///  金标·Tab：页模板的容器级 `gravity` 简写必须与逐轴 `v-align`/`h-align` 等价
    /// ——横排栏位里 28px 按钮在 36px 行内落到 y=4，竖排内容框里 100px 子件落到 x=150。
    /// 此前页模板只裸读子件自己的 `v-align`/`h-align`，把对齐写在容器上属「写了不响」；
    /// 简写只有主引擎 `locate.rs::gravity_pair` 一处词表，容器侧再写一份迟早分叉。
    #[test]
    fn page_template_gravity_shifts_child_cross_axis() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        let px = |v: f32| AttrValue::Number(v, Some("px".to_string()));

        let mut button = Component::new("Button".to_string());
        button.attributes.insert("width".to_string(), px(60.0));
        button.attributes.insert("height".to_string(), px(28.0));
        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        row.children.push(button);
        let pos = tab.calc_hlayout_child_positions(&row, 0.0, 0.0, 400.0, 36.0);
        assert_eq!(pos[0].1, 4.0, "页模板 gravity: center 应把 28px 按钮在 36px 栏位内居中");

        let mut leaf = Component::new("Label".to_string());
        leaf.attributes.insert("width".to_string(), px(100.0));
        leaf.attributes.insert("height".to_string(), px(30.0));
        let mut column = Component::new("VLayout".to_string());
        column.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        column.children.push(leaf);
        let pos = tab.calc_vlayout_child_positions(&column, 0.0, 0.0, 400.0, 300.0);
        assert_eq!(pos[0].0, 150.0, "400px 内容框内的 100px 子件居中 ⇒ x = (400-100)/2");

        // 两处都不声明 ⇒ 贴左/贴顶，逐位等于改造前。
        let mut bare_button = Component::new("Button".to_string());
        bare_button.attributes.insert("width".to_string(), px(60.0));
        bare_button.attributes.insert("height".to_string(), px(28.0));
        let mut bare = Component::new("HLayout".to_string());
        bare.children.push(bare_button);
        assert_eq!(tab.calc_hlayout_child_positions(&bare, 0.0, 0.0, 400.0, 36.0)[0].1, 0.0);
    }

    /// 标签条配色三属性：缺省全 None（渲染回退主题档，存量零回归）；
    /// setter 落位后渲染经 `parse_color` 消费——顺带钉住解析路径可用（改路径会在此编译失败）。
    #[test]
    fn tab_strip_colors_default_none_and_parse() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        assert!(tab.tab_bg_color.is_none(), "缺省不得带条带底色");
        assert!(tab.tab_text_color.is_none(), "缺省不得带常规文本色");
        assert!(tab.tab_text_active_color.is_none(), "缺省不得带选中文本色");

        let mut t = tab;
        t.tab_bg_color = Some("#eef2ff".to_string());
        t.tab_text_color = Some("#555555".to_string());
        t.tab_text_active_color = Some("#1d4ed8".to_string());
        for c in [t.tab_bg_color.as_deref().unwrap(), t.tab_text_color.as_deref().unwrap(), t.tab_text_active_color.as_deref().unwrap()] {
            assert!(
                crate::component::widget::widget_trait::parse_color(c).is_some(),
                "标签条配色 {c} 必须能被 parse_color 解析，否则渲染静默回退主题"
            );
        }
    }
}
/// advice §66 门禁④：页滚动过（`pane_scroll != 0`）后，页内件仍必须可按 id / DSL id 寻址。
///
/// `host_content_children` 的滚动门控是**坐标正确性保护**（滚动后子件坐标是内容空间，
/// 交给通用命中链会整体错位），本节保留不动；但「有哪些件」与滚动无关——扁平查找的下钻
/// 不能跟着门控一起失效，否则滚过一屏之后标量重放与单选广播就整体哑火。
#[cfg(test)]
mod scrolled_page_addressing_tests {
    use super::*;
    use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

    #[test]
    fn page_child_addressing_survives_scroll() {
        let mut label = Component::new("Label".to_string());
        label.id = 7201;
        label.attributes.insert("id".to_string(), AttrValue::String("ops_total".into()));
        label.attributes.insert("text".to_string(), AttrValue::String("x".into()));
        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 7200;
        sv.children = vec![label];

        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("A", sv);

        assert!(tab.find_widget_by_id(7201).is_some(), "未滚动时应命中 SV 孙子件");
        assert!(tab.find_widget_by_dsl_id("ops_total").is_some());

        // 滚过一屏：命中不得失效（改前靠页持件表扁平查，与本条无关；这条钉住新下钻腿的同口径）
        tab.set_pane_scroll(TabPane::Main, 120.0);
        assert!(
            tab.find_widget_by_id(7201).is_some(),
            "滚动后仍应命中——下钻走 child_widget_entries，不受 host_content_children 门控影响"
        );
        assert!(tab.find_widget_by_dsl_id("ops_total").is_some());
    }
}
/// **滚轮/悬停必须能进 Tab 宿主作用域**：`scope_host_at(content=false)` 走的是
/// `host_panel_contains`（滚轮/悬停），缺了它页内 ScrollView 收不到滚轮——统计页
/// 「拖动滚动条有效但滚轮无效」的根因。按钮按下走 content=true 的 `host_content_hit`，
/// 后者早已覆写，故按下/拖拽一直正常，掩盖了这个缺口。钉住：内容面板内命中、标签条
/// 与面板外不命中、页已滚动态退回旧链路。
#[cfg(test)]
mod host_panel_contains_tests {
    use super::*;

    #[test]
    fn wheel_scope_hits_content_panel_only() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page("A");
        let (_cx, cy, _cw, ch) = tab.content_rect();
        let strip_y = tab.y + tab.tab_height * 0.5;
        let mid_y = cy + ch * 0.5;

        // 内容面板内 → 进作用域（滚轮/悬停可下钻到页内 ScrollView）
        assert!(
            tab.host_panel_contains(200.0, mid_y),
            "内容面板内必须命中，否则页内 ScrollView 收不到滚轮"
        );
        // 标签条 / 面板外 → 不进作用域（Tab 自带标签条横滚与外层判定不受干扰）
        assert!(!tab.host_panel_contains(200.0, strip_y), "标签条不属于内容面板");
        assert!(!tab.host_panel_contains(200.0, -10.0), "面板外不命中");

        // 页已滚动态 → 退回旧链路（与 host_content_children 同口径，防双路径）
        tab.set_pane_scroll(TabPane::Main, 60.0);
        assert!(
            !tab.host_panel_contains(200.0, mid_y),
            "页已滚动时子件坐标是内容空间，不得再进作用域造成错位"
        );
    }
}
/// Tab 页内 ScrollView 的滚动动画必须由宿主下钻逐帧推进：registry 的动画 tick 只扫顶层
/// widget，页内 SV 不在其中；滚轮把增量并入动画 target 后无人推进 ⇒ offset 停在 0、
/// 画面不动（统计页「拖滚动条有效但滚轮无效」的第三层根因）。钉住：页内 SV 有在跑的
/// 滚动动画时，Tab::tick_animations 必须真的把它往前推。
#[cfg(test)]
mod page_scroll_anim_tick_tests {
    use super::*;
    use crate::component::widget::scrollview::ScrollView;
    use huiyu_gui_ui::tree::tokenizer::Component;

    #[test]
    fn tick_advances_page_scrollview_offset() {
        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 8100;
        sv.children = vec![];
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("运营监控", sv);

        let ptr = tab.find_widget_by_id(8100).expect("页内 ScrollView 应可达");
        {
            let mut sv = ptr.lock().unwrap();
            let sv = sv.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            sv.content_total_height.set(1200.0);
            sv.set_size(600.0, 360.0);
            // 滚轮注入一段向下增量（并入动画 target，不即时落位）
            sv.handle_content_wheel(100.0, 100.0, 200.0);
        }
        let before = ptr.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset;

        // 宿主下钻逐帧推进（一般需数帧才接近 target；这里只要比注入前前进即可）
        let mut advanced = false;
        for _ in 0..20 {
            if tab.tick_animations() {
                advanced = true;
            }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        let after = ptr.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap().scroll_offset;
        assert!(advanced, "页内 SV 有在跑动画时 Tab::tick_animations 应返回推进过");
        assert!(after > before + 0.5, "页内 SV 偏移应被推进：before={before} after={after}");
    }

    /// 动画期间 must 让 registry 的 LoadingTick 保活，否则上面的 tick_animations 永远
    /// 不会被调用；动画结束后必须及时回落，避免空闲统计页常驻 30fps 空转。
    #[test]
    fn has_animation_tracks_page_scroll_liveness() {
        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 8101;
        sv.children = vec![];
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        tab.add_page_with_template("运营监控", sv);

        assert!(!tab.has_animation(), "空闲页内 SV 不应要求逐帧驱动");

        let ptr = tab.find_widget_by_id(8101).expect("页内 ScrollView 应可达");
        {
            let mut sv = ptr.lock().unwrap();
            let sv = sv.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            sv.content_total_height.set(1200.0);
            sv.set_size(600.0, 360.0);
            sv.handle_content_wheel(100.0, 100.0, 200.0);
        }
        assert!(tab.has_animation(), "滚轮注入动画后 Tab 必须上报有动画，保住 LoadingTick 节拍");

        // 推进到动画结束，liveness 必须回落
        for _ in 0..400 {
            if !tab.has_animation() {
                break;
            }
            tab.tick_animations();
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        assert!(!tab.has_animation(), "动画结束后应回落，避免空闲常驻空转");
    }
}
#[cfg(test)]
mod tab_option_capability_tests {
    use super::TabControl;

    #[test]
    fn page_value_and_active_value_select_stable_across_reorder() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        let names = ["日志管理", "用户管理", "设备管理", "危急值维护", "系统设置"];
        let values = ["log", "user", "device", "critical", "sys"];
        for (t, v) in names.iter().zip(values.iter()) {
            let idx = tab.add_page(t);
            tab.page_mut(idx).unwrap().value = (*v).to_string();
        }
        assert!(tab.select_page_by_value("critical"), "应按业务键值选中危急值维护");
        assert_eq!(tab.active_value().as_deref(), Some("critical"));
        assert_eq!(tab.get_selected_title().as_deref(), Some("危急值维护"));
        assert!(!tab.select_page_by_value("missing"), "未知键值不得改变选中态");
        assert_eq!(tab.active_value().as_deref(), Some("critical"));
    }

    #[test]
    fn hidden_page_is_skipped_in_hit_test_and_selection_clamps() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        let ids = ["log", "user", "device", "sys"];
        for v in ids {
            let idx = tab.add_page(v);
            tab.page_mut(idx).unwrap().value = v.to_string();
        }
        assert!(tab.select_page_by_value("device"));
        assert!(tab.set_page_hidden(2, true), "隐藏当前选中页应生效");
        assert_eq!(tab.active_value().as_deref(), Some("user"), "选中项被隐藏后应就近落到前一可见页");
        assert!(!tab.select_page_by_value("device"), "隐藏页不可被选中");
        assert_eq!(tab.get_selected_title().as_deref(), Some("user"));

        // 隐藏页不参与页签命中：点第 2 个可见页签原位置应命中原来的第 3 页（sys）
        let first_mid = tab.strip_content_main_start() + tab.item_spacing() * 0.5 + 4.0;
        let sel = tab.strip_index_at(first_mid, 10.0);
        assert_eq!(sel, Some(0), "首枚页签仍应命中 log");
        let w0 = tab.page_mut(0).unwrap().width;
        let w1 = tab.page_mut(1).unwrap().width;
        let spacing = tab.item_spacing();
        let x_sys = tab.strip_content_main_start() + w0 + spacing + w1 + spacing + 4.0;
        assert_eq!(tab.strip_index_at(x_sys, 10.0), Some(3), "隐藏页不应占命中槽位");
        tab.set_page_hidden(2, false);
        assert!(tab.select_page_by_value("device"), "恢复可见后应可再次选中");
    }

    #[test]
    fn visual_options_default_to_legacy_and_can_be_overridden() {
        let mut tab = TabControl::new(0.0, 0.0, 600.0, 400.0);
        assert_eq!(tab.font_size(), 13.0);
        assert_eq!(tab.item_spacing(), 4.0);
        assert!(!tab.tab_active_font_weight);
        tab.tab_font_size = 14.0;
        tab.tab_item_spacing = 8.0;
        tab.tab_active_font_weight = true;
        assert_eq!(tab.font_size(), 14.0);
        assert_eq!(tab.item_spacing(), 8.0);
        assert!(tab.tab_active_font_weight);
    }

    /// 页内 Tree 点击必须以子件 id 冒泡带 `item_data` 的 Click，
    /// 否则 Splitter → Tab 里的设计器「事件 / 回调」树只高亮不触发 @click。
    #[test]
    fn inner_tree_click_bubbles_row_key() {
        use super::{TabControl, TabPane};
        use crate::component::widget::tree::Tree;
        use crate::event::event::EventType;
        use huiyu_gui_ui::tree::tokenizer::{AttrValue, Component};

        let mut tree_comp = Component::new("Tree".to_string());
        tree_comp.id = 77;
        tree_comp.attributes.insert("height".to_string(), AttrValue::Number(200.0, Some("px".to_string())));
        let mut v = Component::new("VLayout".to_string());
        v.id = 70;
        v.attributes.insert("width".to_string(), AttrValue::String("match_parent".to_string()));
        v.attributes.insert("height".to_string(), AttrValue::String("match_parent".to_string()));
        v.children.push(tree_comp);

        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page_with_template("回调", v);
        tab.ensure_pane_widgets(TabPane::Main);
        {
            let pages = tab.pane_pages(TabPane::Main).borrow();
            let tree_ptr = pages[0].cached_widgets.iter()
                .find(|c| c.template_id == 77)
                .expect("页内应建出 Tree")
                .widget.clone();
            let mut w = tree_ptr.lock().unwrap();
            let tree = w.as_any_mut().downcast_mut::<Tree>().unwrap();
            tree.set_data(vec!["12|src/main.rs:9".to_string()]);
        }
        let (tx, ty, tw) = {
            let pages = tab.pane_pages(TabPane::Main).borrow();
            let ptr = &pages[0].cached_widgets.iter()
                .find(|c| c.template_id == 77)
                .unwrap().widget;
            let w = ptr.lock().unwrap();
            (w.get_position().0, w.get_position().1, w.get_size().0)
        };
        tab.handle_content_click(tx + tw / 2.0, ty + 10.0);
        let evs = tab.take_pending_events();
        let click = evs.iter().find(|e| e.event_type == EventType::Click && e.widget_id == 77)
            .expect("页内 Tree 点击应冒泡 Click");
        assert_eq!(click.item_data.as_deref(), Some("12|src/main.rs:9"));
        assert_eq!(click.item_index, Some(0));
    }
}
#[cfg(test)]
mod item_header_template_tests {
    use super::*;

    fn badge_template() -> Component {
        let mut root = Component::new("HLayout".to_string());
        root.attributes.insert("space".into(), AttrValue::Number(6.0, Some("px".into())));
        let mut badge = Component::new("Label".to_string());
        badge.attributes.insert("text".into(), AttrValue::Interpolation("method".into()));
        badge.attributes.insert("width".into(), AttrValue::Number(40.0, Some("px".into())));
        badge.attributes.insert("background-color".into(), AttrValue::Color("var(--primary)".into()));
        let mut title = Component::new("Label".to_string());
        title.attributes.insert("text".into(), AttrValue::Interpolation("title".into()));
        root.children.push(badge);
        root.children.push(title);
        root
    }

    #[test]
    fn item_template_instantiates_per_page_vars_and_title() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page("用户列表");
        tab.add_page("订单列表");
        tab.set_tab_item_vars(0, [("method".to_string(), "GET".to_string())].into());
        tab.set_tab_item_vars(1, [("method".to_string(), "POST".to_string())].into());
        let tpl = badge_template();
        tab.set_item_template(tpl.clone());

        let pages = tab.pages.borrow();
        let inst0 = tab.instantiate_item_template(&tpl, &pages[0].title, &pages[0].header_vars);
        let inst1 = tab.instantiate_item_template(&tpl, &pages[1].title, &pages[1].header_vars);
        assert_eq!(inst0.children[0].attributes.get("text").and_then(|v| v.keyword()).as_deref(), Some("GET"));
        assert_eq!(inst1.children[0].attributes.get("text").and_then(|v| v.keyword()).as_deref(), Some("POST"));
        assert_eq!(inst0.children[0].attributes.get("background-color").and_then(|v| v.keyword()).as_deref(),
            Some("var(--primary)"));
        assert_eq!(inst0.children[1].attributes.get("text").and_then(|v| v.keyword()).as_deref(), Some("用户列表"));
        assert_eq!(inst1.children[1].attributes.get("text").and_then(|v| v.keyword()).as_deref(), Some("订单列表"));
        // 逐页 vars 参与页宽估算（请求徽标 40+6+标题宽，两页标题同长则等宽，远大于无模板默认宽）
        assert!(pages[0].width >= 40.0 + 6.0 + estimate_text_width("用户列表", tab.font_size()));
    }

    #[test]
    fn header_vars_support_dollar_and_row_dot_forms() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        let vars: HashMap<String, String> = [("method".into(), "DELETE".into())].into();
        assert_eq!(tab.resolve_item_vars("{{method}} {{title}}", "T", &vars), "DELETE T");
        assert_eq!(tab.resolve_item_vars("$row.method / ${method}", "T", &vars), "DELETE / DELETE");
        assert_eq!(tab.resolve_item_vars("{{unknown}}", "T", &vars), "{{unknown}}");
    }

    #[test]
    fn data_dynamic_pages_carry_vars_to_header() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.set_pages_from_data(vec![TabDynamicPage {
            title: "GET /users".into(),
            type_key: "req".into(),
            vars: [("method".into(), "GET".into())].into(),
        }]);
        assert_eq!(tab.pages.borrow()[0].header_vars.get("method").map(String::as_str), Some("GET"));
    }

    /// advice #33：TabItemLayout 子件按逐页 header_vars 求值 `hidden` / `visible` 条件表达式，
    /// 隐藏节点既不渲染也不占页宽（dirty 圆点、计数 pill 等原型视觉元素的落地前提）。
    #[test]
    fn item_template_hidden_and_visible_expressions_follow_page_vars() {
        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        let mut root = Component::new("HLayout".to_string());
        root.attributes.insert("space".into(), AttrValue::Number(6.0, Some("px".into())));
        let mut dot = Component::new("Label".to_string());
        dot.attributes.insert("text".into(), AttrValue::String("●".into()));
        dot.attributes.insert("width".into(), AttrValue::Number(6.0, Some("px".into())));
        dot.attributes.insert("hidden".into(), AttrValue::Expression("dirty == 0".into()));
        let mut pill = Component::new("Label".to_string());
        pill.attributes.insert("text".into(), AttrValue::Interpolation("count".into()));
        pill.attributes.insert("visible".into(), AttrValue::Expression("count > 0".into()));
        root.children.push(dot.clone());
        root.children.push(pill.clone());

        let clean: HashMap<String, String> = [("dirty".into(), "0".into()), ("count".into(), "0".into())].into();
        let dirty: HashMap<String, String> = [("dirty".into(), "1".into()), ("count".into(), "3".into())].into();
        assert!(tab.item_node_hidden(&dot, "T", &clean), "dirty=0 应隐藏圆点");
        assert!(!tab.item_node_hidden(&dot, "T", &dirty), "dirty=1 应显示圆点");
        assert!(tab.item_node_hidden(&pill, "T", &clean), "count=0 应隐藏 pill");
        assert!(!tab.item_node_hidden(&pill, "T", &dirty), "count>0 应显示 pill");
        assert_eq!(tab.estimate_node_width_with_vars(&root, "T", &clean), 0.0,
            "两子件全隐藏时模板不应占宽");
        assert!(tab.estimate_node_width_with_vars(&root, "T", &dirty) >= 18.0,
            "两子件均显示时应占 6 + 6(space) + pill 宽");
        let empty: HashMap<String, String> = HashMap::new();
        assert!(tab.item_node_hidden(&dot, "T", &empty), "缺省 dirty 视为 0，圆点隐藏");
        assert!(tab.item_node_hidden(&pill, "T", &empty), "缺省 count 视为 0，pill 隐藏");
    }

    /// advice #39：模板 Label 的显式 `text: ""` 不得回退页标题；节点自身 height / border-radius
    /// 必须作用于背景盒，否则 dirty 圆点与计数 pill 会被拉成整条页签高的竖条并压字。
    #[test]
    fn item_template_decorative_label_keeps_own_box_and_empty_text() {
        struct Probe {
            rects: Vec<(i32, i32, i32, i32, i32)>,
            texts: Vec<String>,
        }
        impl Render for Probe {
            fn draw_shape(&mut self, shape: Shape) {
                match shape {
                    Shape::Rectangle(ShapeAttr(rect, _)) => {
                        let r = rect.radius.map(|rad| match rad.top_left {
                            Unit::Px(v) => v,
                            _ => -1,
                        }).unwrap_or(0);
                        self.rects.push((rect.x, rect.y, rect.width, rect.height, r));
                    }
                    Shape::Text(ShapeAttr(t, _)) => self.texts.push(t.content),
                    _ => {}
                }
            }
            fn draw_image(&mut self, _: &[u8], _: u32, _: u32, _: f32, _: f32, _: f32, _: f32) {}
            fn resize(&mut self, _: u32, _: u32) {}
            fn set_scale_factor(&mut self, _: f32) {}
            fn clear(&mut self) {}
            fn clear_rect(&mut self, _: i32, _: i32, _: u32, _: u32) {}
            fn flush_shapes(&mut self) {}
            fn get_text_width(&self, text: &str, _: f32) -> f32 {
                text.chars().count() as f32 * 12.0
            }
            fn render_to_buffer(&mut self, _: &mut [u32]) {}
            fn push_clip(&mut self, _: i32, _: i32, _: u32, _: u32) {}
            fn pop_clip(&mut self) {}
            fn as_any(&self) -> &dyn std::any::Any { self }
            fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
            fn save_background(&mut self) {}
            fn restore_background(&mut self) {}
            fn has_saved_background(&self) -> bool { false }
            fn clear_saved_background(&mut self) {}
            fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
        }

        let tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        let vars: HashMap<String, String> = HashMap::new();
        let mut root = Component::new("HLayout".into());
        root.attributes.insert("space".into(), AttrValue::Number(6.0, Some("px".into())));
        let mut title = Component::new("Label".into());
        title.attributes.insert("text".into(), AttrValue::Interpolation("title".into()));
        let mut dot = Component::new("Label".into());
        dot.attributes.insert("text".into(), AttrValue::String(String::new()));
        dot.attributes.insert("width".into(), AttrValue::Number(5.0, Some("px".into())));
        dot.attributes.insert("height".into(), AttrValue::Number(5.0, Some("px".into())));
        dot.attributes.insert("border-radius".into(), AttrValue::Number(3.0, Some("px".into())));
        dot.attributes.insert("background-color".into(), AttrValue::Color("#ff9800".into()));
        root.children.push(title.clone());
        root.children.push(dot.clone());

        assert_eq!(tab.resolve_item_text_with_vars(&dot, "获取用户列表", &vars), "");
        assert_eq!(tab.resolve_item_text_with_vars(&title, "获取用户列表", &vars), "获取用户列表");
        let no_text = Component::new("Label".into());
        assert_eq!(tab.resolve_item_text_with_vars(&no_text, "获取用户列表", &vars), "获取用户列表");

        let inst = tab.instantiate_item_template(&root, "获取用户列表", &vars);
        let mut probe = Probe { rects: vec![], texts: vec![] };
        tab.render_tab_item(RenderTabItemArgs {
            render: &mut probe, comp: &inst, x: 0.0, y: 0.0, w: 200.0, h: 38.0,
            title: "获取用户列表", vars: &vars, selected: true,
        });
        assert_eq!(probe.texts, vec!["获取用户列表".to_string()], "装饰圆点不应重绘页标题");
        let dot_rect = probe.rects.iter().find(|r| r.2 == 5 && r.3 == 5)
            .expect("圆点应按节点 height 画 5x5 背景，而非 38px 竖条");
        assert_eq!(dot_rect.4, 2, "border-radius 按短边一半钳制为 2px");
    }
}
#[cfg(test)]
mod slot_tests {
    use super::*;

    fn trailing_slot() -> Component {
        let mut slot = Component::new("TabTrailing".to_string());
        slot.attributes.insert("width".into(), AttrValue::Number(120.0, Some("px".into())));
        let mut raw = Component::new("Button".to_string());
        raw.attributes.insert("width".into(), AttrValue::Number(50.0, Some("px".into())));
        raw.attributes.insert("text".into(), AttrValue::String("原始".into()));
        raw.attributes.insert("@click".into(), AttrValue::String("on_raw".into()));
        let mut pretty = Component::new("Button".to_string());
        pretty.attributes.insert("width".into(), AttrValue::Number(50.0, Some("px".into())));
        pretty.attributes.insert("text".into(), AttrValue::String("美化".into()));
        pretty.attributes.insert("@click".into(), AttrValue::String("on_pretty".into()));
        slot.children.push(raw);
        slot.children.push(pretty);
        slot
    }

    #[test]
    fn trailing_slot_reserves_strip_space_and_hits_child_handlers() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page("响应头");
        assert_eq!(tab.strip_rect(), (0.0, 0.0, 400.0, tab.tab_height));
        tab.set_trailing_slot(trailing_slot());
        // 右缘让出 120px 给插槽，页签可用区 280px；完整条带仍覆盖 400px。
        assert_eq!(tab.strip_rect(), (0.0, 0.0, 280.0, tab.tab_height));
        assert_eq!(tab.strip_full_rect(), (0.0, 0.0, 400.0, tab.tab_height));
        assert_eq!(tab.slot_rect(true), Some((280.0, 0.0, 120.0, tab.tab_height)));
        assert_eq!(tab.slot_click_handler_at(300.0, 10.0).as_deref(), Some("on_raw"));
        assert_eq!(tab.slot_click_handler_at(360.0, 10.0).as_deref(), Some("on_pretty"));
        assert_eq!(tab.slot_click_handler_at(100.0, 10.0), None, "页签区不得命中插槽");
    }

    #[test]
    fn leading_slot_offsets_page_strip_and_hits_handler() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page("A");
        let mut lead = Component::new("TabLeading".to_string());
        lead.attributes.insert("width".into(), AttrValue::Number(40.0, Some("px".into())));
        let mut btn = Component::new("Button".to_string());
        btn.attributes.insert("@click".into(), AttrValue::String("on_lead".into()));
        lead.children.push(btn);
        tab.set_leading_slot(lead);
        assert_eq!(tab.strip_rect(), (40.0, 0.0, 360.0, tab.tab_height));
        assert_eq!(tab.slot_rect(false), Some((0.0, 0.0, 40.0, tab.tab_height)));
        assert_eq!(tab.slot_click_handler_at(20.0, 10.0).as_deref(), Some("on_lead"));
    }
}
/// **advice #40：Tab 页内 Input/TextArea 缺失按下聚焦与 @input 冒泡**。
/// `Splitter → Tab → ScrollView → Repeater → Input` 的参数/请求头输入框此前既不聚焦也不回写模型：
/// 按下链路 `TabControl::handle_content_click` 无 Input 臂，字符链路 `handle_char_input` 吞掉文本不冒泡事件。
/// 钉住：点击页内 Input 聚焦、逐字输入以子件 id 冒泡 Input 事件、点击另一个 Input 互斥失焦。
#[cfg(test)]
mod tab_content_input_tests {
    use super::*;
    use crate::component::widget::input::Input;
    use crate::event::event::EventType;

    fn input_component(id: u64) -> Component {
        let mut c = Component::new("Input".to_string());
        c.id = id;
        c.attributes.insert("width".into(), AttrValue::Number(140.0, Some("px".into())));
        c.attributes.insert("height".into(), AttrValue::Number(30.0, Some("px".into())));
        c
    }

    #[test]
    fn page_input_click_focuses_bubbles_input_and_excludes_sibling() {
        let mut tpl = Component::new("VLayout".to_string());
        tpl.id = 8200;
        tpl.children = vec![input_component(8201), input_component(8202)];
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page_with_template("Params", tpl);

        let (cx, cy, _, _) = tab.content_rect();
        let ptr1 = tab.find_widget_by_id(8201).expect("页内 Input 应可达");
        let ptr2 = tab.find_widget_by_id(8202).expect("页内 Input 应可达");
        ptr1.lock().unwrap().set_position(cx + 10.0, cy + 10.0);
        ptr1.lock().unwrap().set_size(140.0, 30.0);
        ptr2.lock().unwrap().set_position(cx + 10.0, cy + 50.0);
        ptr2.lock().unwrap().set_size(140.0, 30.0);

        assert_eq!(tab.handle_content_click(cx + 30.0, cy + 25.0), Some(String::new()));
        assert!(
            ptr1.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().is_focused,
            "点击页内 Input 必须聚焦，否则收不到字符"
        );
        assert!(tab.handle_char_input('A'));
        assert_eq!(ptr1.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "A");
        let evs = tab.take_pending_events();
        assert!(
            evs.iter().any(|e| e.event_type == EventType::Input && e.widget_id == 8201),
            "@input 须以页内子件 id 冒泡，否则 View 模型收不到编辑值"
        );

        assert_eq!(tab.handle_content_click(cx + 30.0, cy + 65.0), Some(String::new()));
        assert!(!ptr1.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().is_focused);
        assert!(ptr2.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().is_focused);
    }

    /// 真实嵌套形态：`Tab → ScrollView → VLayout → Input`（Repeater 展开的 KV 行）。
    /// ScrollView 不在交互白名单，必须由 `handle_content_click` / `handle_char_input` /
    /// `handle_key_event` / `has_focused_input` 四处显式下钻，否则点得到却打不进字。
    #[test]
    fn page_scrollview_input_downlink_supports_click_char_and_key() {
        use crate::component::widget::scrollview::ScrollView;

        let mut inner = Component::new("VLayout".to_string());
        inner.id = 8301;
        inner.attributes.insert("padding".into(), AttrValue::Number(8.0, Some("px".into())));
        let mut inp = input_component(8302);
        inp.attributes.insert("@input".into(), AttrValue::String("on_kv_key".into()));
        inner.children.push(inp);

        let mut sv = Component::new("ScrollView".to_string());
        sv.id = 8300;
        sv.children = vec![inner.clone()];

        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page_with_template("Params", sv);
        let (cx, cy, _, _) = tab.content_rect();
        let sv_ptr = tab.find_widget_by_id(8300).expect("页内 ScrollView 应可达");
        {
            let mut guard = sv_ptr.lock().unwrap();
            let scroll = guard.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            scroll.set_position(cx + 10.0, cy + 10.0);
            scroll.set_size(240.0, 140.0);
            scroll.set_content_template(Some(inner));
            let _ = scroll.inner_widget_entries();
        }
        let input_ptr = sv_ptr.lock().unwrap().as_any().downcast_ref::<ScrollView>().unwrap()
            .find_widget_by_id(8302).expect("ScrollView 内层 Input 应可达");

        assert_eq!(tab.handle_content_click(cx + 60.0, cy + 40.0), Some(String::new()));
        assert!(tab.has_focused_input(), "页内 SV 的子件聚焦时 Tab 亦应报告有聚焦输入");
        assert!(input_ptr.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().is_focused);

        assert!(tab.handle_char_input('K'));
        assert_eq!(input_ptr.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "K");
        assert!(tab.take_pending_events().iter().any(|e| e.event_type == EventType::Input && e.widget_id == 8302));

        assert!(tab.handle_key_event("Backspace", crate::event::KeyMods::default()));
        assert_eq!(input_ptr.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().text, "");
    }

    /// advice #44：Tab 页内 Select 点击应展开并冒泡 Overlay 注册/注销，且内层指针可解析。
    #[test]
    fn page_select_expands_bubbles_overlay_and_change() {
        use crate::component::widget::scrollview::InnerSelectOverlayReq;
        use crate::component::widget::select::Select;

        let mut sel = Component::new("Select".to_string());
        sel.id = 8401;
        sel.attributes.insert("width".into(), AttrValue::Number(120.0, Some("px".into())));
        sel.attributes.insert("height".into(), AttrValue::Number(36.0, Some("px".into())));
        for (label, value) in [("GET", "GET"), ("POST", "POST")] {
            let mut opt = Component::new("Option".to_string());
            opt.attributes.insert("label".into(), AttrValue::String(label.into()));
            opt.attributes.insert("value".into(), AttrValue::String(value.into()));
            sel.children.push(opt);
        }
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.viewport_width = 400.0;
        tab.viewport_height = 300.0;
        tab.add_page_with_template("Request", sel);
        let (cx, cy, _, _) = tab.content_rect();
        let ptr = tab.find_widget_by_id(8401).expect("页内 Select 应可达");
        {
            let mut g = ptr.lock().unwrap();
            let s = g.as_any_mut().downcast_mut::<Select>().unwrap();
            s.set_position(cx + 10.0, cy + 10.0);
            s.set_size(120.0, 36.0);
        }

        assert_eq!(tab.handle_content_click(cx + 60.0, cy + 28.0), Some(String::new()));
        {
            let g = ptr.lock().unwrap();
            let s = g.as_any().downcast_ref::<Select>().unwrap();
            assert!(s.is_expanded);
            // advice #50：视口足够高时下拉须向下展开，不得误用 Tab 自身高度上翻
            assert!(s.dropdown_panel_rect().1 >= s.y + s.body_height() - 0.5);
        }
        assert!(matches!(tab.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Register(_)]));

        // Overlay 命中需能反查到页内 Select 指针（registry 的 overlay_inner_sources 入口）
        assert!(tab.find_widget_by_id(8401).is_some());

        {
            let mut g = ptr.lock().unwrap();
            let s = g.as_any_mut().downcast_mut::<Select>().unwrap();
            assert!(s.select_by_value("POST"));
            s.is_expanded = false;
        }
        assert_eq!(tab.handle_content_click(cx + 60.0, cy + 28.0), Some(String::new()));
        assert!(matches!(tab.take_pending_overlay().as_slice(), [InnerSelectOverlayReq::Register(_)]));
    }

    /// advice #52：声明式 `current: {{idx}}` 先于 `pages: {{list}}` 下发时，
    /// 页集合重注不得把选中页压回旧索引（顶部请求标签新增并切换页签场景）。
    #[test]
    fn bound_current_survives_pages_reinjection() {
        use crate::component::widget::tab::TabDynamicPage;
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 36.0);
        let page = |title: &str| TabDynamicPage {
            title: title.into(), type_key: String::new(), vars: Default::default(),
        };
        tab.set_pages_from_data(vec![page("A")]);
        tab.set_attr("current", "1");
        let (_, selected, split) = tab.data_pages_snapshot().unwrap();
        tab.restore_data_pages(vec![page("A"), page("B")], selected, split);
        assert_eq!(tab.selected_index, 1, "current 绑定须高于页集合快照的旧选中态");
    }
}
#[cfg(test)]
mod advice_59_60_61_tests {
    use super::*;
    use crate::component::widget::input::Input;
    use crate::component::widget::scrollview::ScrollView;
    use crate::component::widget::widget_trait::{WidgetRegistry, create_widget, refresh_inherited_bg};
    use huiyu_gui_ui::tree::locate::LayoutResult;

    fn layout(id: u64, tag: &str, w: f32, h: f32) -> LayoutResult {
        LayoutResult {
            id, name: tag.to_string(), x: 0.0, y: 0.0, width: w, height: h, children: Vec::new(),
        }
    }

    /// advice #59：焦点落在 Tab 页内 ScrollView 自持的 Input 时，
    /// tick_cursor 与 clear_input_focus 必须下钻，否则光标常亮且失焦残影不消失。
    #[test]
    fn page_scrollview_input_blinks_and_loses_focus_via_tab() {
        let mut inp_comp = Component::new("Input".to_string());
        inp_comp.id = 8602;
        inp_comp.attributes.insert("width".into(), AttrValue::Number(140.0, Some("px".into())));
        inp_comp.attributes.insert("height".into(), AttrValue::Number(30.0, Some("px".into())));
        let mut root = Component::new("VLayout".to_string());
        root.id = 8601;
        root.children.push(inp_comp);

        let mut sv_comp = Component::new("ScrollView".to_string());
        sv_comp.id = 8600;
        let sv_ptr = create_widget(&sv_comp, &layout(8600, "ScrollView", 400.0, 300.0), 1.0).unwrap();
        {
            let mut g = sv_ptr.lock().unwrap();
            let sv = g.as_any_mut().downcast_mut::<ScrollView>().unwrap();
            sv.set_content_template(Some(root));
            // 走与真实点击相同的 handle_content_click 链路建立 focused_child 与 Input 焦点
            sv.handle_content_click(20.0, 15.0, &std::collections::HashSet::new(), &mut TabNoopRender);
        }

        let mut tab = TabControl::new(0.0, 0.0, 400.0, 300.0);
        tab.add_page("Env");
        // 容器模板（VLayout）页的子件走 cached_widgets，ScrollView 作为叶子被 Tab 自持
        tab.pages.borrow_mut()[0].cached_widgets.push(CachedWidget {
            template_id: 8600,
            tag: "ScrollView".to_string(),
            widget: sv_ptr.clone(),
            click_handler: None,
            dsl_id: String::new(),
            x: 0.0,
            y: 0.0,
            width: 400.0,
            height: 300.0,
        });

        assert!(tab.has_focused_input(), "页内 ScrollView 聚焦时 Tab 应报告有聚焦输入");
        let input_ptr = {
            let g = sv_ptr.lock().unwrap();
            let sv = g.as_any().downcast_ref::<ScrollView>().unwrap();
            sv.find_widget_by_id(8602).unwrap()
        };
        let visible_before = input_ptr.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().is_cursor_visible();
        let mut flipped = false;
        for _ in 0..10 {
            if tab.tick_cursor() {
                flipped = true;
            }
        }
        assert!(flipped, "Tab 必须下钻 tick_cursor，否则光标常亮不闪烁");
        let visible_after = input_ptr.lock().unwrap().as_any().downcast_ref::<Input>().unwrap().is_cursor_visible();
        assert_ne!(visible_before, visible_after, "10 帧后光标可见性应翻转一次（~530ms）");

        assert!(tab.clear_input_focus(), "失焦应报告有状态跃变以触发重绘擦除旧光标");
        assert!(!tab.has_focused_input(), "失焦后 Tab 不应再报告聚焦输入");
        {
            let inp = input_ptr.lock().unwrap();
            let inp = inp.as_any().downcast_ref::<Input>().unwrap();
            assert!(!inp.is_focused, "页内 Input 应被 set_focused(false)");
            assert!(!inp.is_cursor_visible(), "页内光标应隐藏，不留残影");
        }
    }

    /// advice #60：换肤重算整棵组件树的继承底色时，Tab 页内自持子件的
    /// inherited_bg 必须从旧皮肤 Explicit 同步到新皮肤，不能永久停在旧色块。
    #[test]
    fn skin_replay_refreshes_inner_inherited_bg_of_hosted_children() {
        use crate::component::widget::label::{BgSource, Label};
        use crate::ui::style_sheet::{apply_to_tree, set_style_tokens};
        use huiyu_gui_ui::tree::style::StyleTokens;

        let _g = crate::ui::style_sheet::TEST_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        set_style_tokens(StyleTokens::from([("panel-bg".into(), "#f7f9fd".into())]));

        let mut child = Component::new("Label".to_string());
        child.id = 8612;
        let mut parent = Component::new("VLayout".to_string());
        parent.id = 8611;
        parent.attributes.insert("background-color".into(), AttrValue::String("var(--panel-bg)".into()));
        let mut child2 = child.clone();
        child2.id = 8614;
        let mut child3 = child.clone();
        child3.id = 8615;
        parent.children.extend([child.clone(), child2.clone(), child3.clone()]);
        let mut root = Component::new("Window".to_string());
        root.id = 8610;
        root.children.push(parent);

        let mut blue = vec![root.clone()];
        apply_to_tree(&mut blue);
        let mut old_map = HashMap::new();
        crate::component::widget::widget_trait::compute_inherited_bg_map(&blue, None, &mut old_map);
        assert!(matches!(old_map.get(&8612), Some(BgSource::Explicit(c)) if c.red == 0xf7 && c.blue == 0xfd));

        let lbl_ptr = create_widget(&child, &layout(8612, "Label", 100.0, 20.0), 1.0).unwrap();
        crate::component::widget::widget_trait::apply_inherited_bg(&lbl_ptr, &child, &old_map);
        assert!(matches!(lbl_ptr.lock().unwrap().as_any().downcast_ref::<Label>().unwrap().inherited_bg,
            Some(BgSource::Explicit(c)) if c.red == 0xf7));

        // 再建两只同样烘焙了旧蓝底色的 Label，分别放进非容器页 content_widgets 与分屏副栏
        let lbl2_ptr = create_widget(&child2, &layout(8614, "Label", 100.0, 20.0), 1.0).unwrap();
        crate::component::widget::widget_trait::apply_inherited_bg(&lbl2_ptr, &child2, &old_map);
        let lbl3_ptr = create_widget(&child3, &layout(8615, "Label", 100.0, 20.0), 1.0).unwrap();
        crate::component::widget::widget_trait::apply_inherited_bg(&lbl3_ptr, &child3, &old_map);

        let mut tab_comp = Component::new("Tab".to_string());
        tab_comp.id = 8613;
        let tab_ptr = create_widget(&tab_comp, &layout(8613, "Tab", 400.0, 300.0), 1.0).unwrap();
        {
            let mut g = tab_ptr.lock().unwrap();
            let tab = g.as_any_mut().downcast_mut::<TabControl>().unwrap();
            tab.add_page("P");
            tab.pages.borrow_mut()[0].cached_widgets.push(CachedWidget {
                template_id: 8612,
                tag: "Label".to_string(),
                widget: lbl_ptr.clone(),
                click_handler: None,
                dsl_id: String::new(),
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 20.0,
            });
            let page = &mut tab.pages.borrow_mut()[0];
            page.content_widgets.push(lbl2_ptr.clone());
            page.content_widget_ids.push(8614);
            tab.split_pages.borrow_mut().push(TabPage::new("S"));
            tab.split_pages.borrow_mut()[0].cached_widgets.push(CachedWidget {
                template_id: 8615,
                tag: "Label".to_string(),
                widget: lbl3_ptr.clone(),
                click_handler: None,
                dsl_id: String::new(),
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 20.0,
            });
        }

        let mut reg = WidgetRegistry::new();
        reg.insert(8613, tab_ptr);
        set_style_tokens(StyleTokens::from([("panel-bg".into(), "#111827".into())]));
        let mut dark = vec![root];
        apply_to_tree(&mut dark);
        refresh_inherited_bg(&reg, &dark);
        for (name, ptr) in [("cached_widgets", &lbl_ptr), ("content_widgets", &lbl2_ptr), ("split_pages", &lbl3_ptr)] {
            assert!(matches!(ptr.lock().unwrap().as_any().downcast_ref::<Label>().unwrap().inherited_bg,
                Some(BgSource::Explicit(c)) if c.red == 0x11 && c.green == 0x18 && c.blue == 0x27),
                "换肤后 {name} 中自持 Label 的继承底色应同步为暗色板");
        }
        set_style_tokens(StyleTokens::new());
    }

    /// advice #61：Tab 条带左内边距须同时作用于页签排布、指示条起点与点击命中。
    #[test]
    fn strip_padding_left_shifts_start_viewport_and_hit() {
        let mut comp = Component::new("Tab".to_string());
        comp.id = 8620;
        comp.attributes.insert("padding-left".into(), AttrValue::String("16px".into()));
        let tab_ptr = create_widget(&comp, &layout(8620, "Tab", 400.0, 36.0), 1.0).unwrap();
        {
            let mut g = tab_ptr.lock().unwrap();
            let tab = g.as_any_mut().downcast_mut::<TabControl>().unwrap();
            assert_eq!(tab.strip_padding_left, 16.0);
            assert_eq!(tab.strip_content_main_start(), 16.0, "首个页签与选中指示条须从 padding-left 起");
            assert_eq!(tab.strip_viewport_main(), 384.0, "可视主轴长应同步扣掉左内边距");
            tab.add_page("Params");
            assert!(matches!(tab.handle_mouse_pressed(16.0 + 8.0, 10.0), TabStripAction::Selected(0)),
                "左内边距之后的页签应可命中（返回 Selected(0) 而非箭头/加号等动作）");
            assert_eq!(tab.pressed_tab, Some(0), "首个页签须被按下");
            tab.set_attr("tab-strip-padding-left", "24");
            assert_eq!(tab.strip_content_main_start(), 24.0, "运行期属性同样生效");
        }
    }

    #[test]
    fn inline_edit_rect_for_index_starts_at_title_label_and_covers_tab_slot() {
        let mut tab = TabControl::new(0.0, 0.0, 400.0, 38.0);
        tab.tab_height = 38.0;
        tab.add_page("获取短信验证码");

        let mut method = Component::new("Label".to_string());
        method.attributes.insert("text".into(), AttrValue::String("POST".into()));
        method.attributes.insert("width".into(), AttrValue::Number(36.0, Some("px".into())));
        let mut title = Component::new("Label".to_string());
        title.attributes.insert("text".into(), AttrValue::Interpolation("title".into()));
        title.attributes.insert("inline-edit".into(), AttrValue::String("true".into()));
        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("height".into(), AttrValue::Number(38.0, Some("px".into())));
        row.attributes.insert("space".into(), AttrValue::Number(6.0, Some("px".into())));
        row.children.push(method);
        row.children.push(title);
        tab.set_item_template(row);

        let slot = tab.pages.borrow()[0].width;
        // 槽位起点 = item_spacing/2 (TAB_GAP=4 ⇒ 2)，标题 Label 左缘 = 2 + 36 + 6 = 44。
        assert_eq!(
            tab.inline_edit_rect_for_index(0),
            Some((44.0, 0.0, slot - 42.0, 38.0)),
            "原位编辑框应从标题 Label 左缘起，铺满页签内容区且不覆盖关闭 ×"
        );
        assert_eq!(tab.inline_edit_rect_for_index(1), None);
    }
}
