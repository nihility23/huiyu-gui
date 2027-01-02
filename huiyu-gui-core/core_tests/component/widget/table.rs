#[cfg(test)]
mod tests {
    use super::*;

    fn col_fields(t: &Table) -> Vec<String> {
        t.get_columns().iter().map(|c| c.field.clone()).collect()
    }

    #[test]
    fn reapply_template_styles_updates_cell_links_without_touching_text() {
        use huiyu_gui_ui::tree::style::attr_value_repr;
        let mut t = Table::new(0.0, 0.0, 300.0, 100.0);
        let mut link = Component::new("Label".into());
        link.attributes.insert("text".into(), AttrValue::String("{{op_delete}}".into()));
        link.attributes.insert("color".into(), AttrValue::String("#F56C6C".into()));
        t.add_column_with_template("op", "操作", 100.0, false, vec![link]);

        let styled = huiyu_gui_ui::tree::tokenizer::parse_layout(
            r##"Table {
                Column { field: "op" title: "操作"
                    Label { text: "{{op_delete}}" color: "#D9534F" :hover { color: "#e5736f" } }
                }
            }"##,
        )
        .remove(0);
        t.reapply_template_styles(&styled);

        let cell = &t.get_columns()[0].cell_template[0];
        assert_eq!(cell.attributes.get("color").map(attr_value_repr).as_deref(), Some("#D9534F"));
        assert_eq!(cell.attributes.get("text").map(attr_value_repr).as_deref(), Some("{{op_delete}}"));
        assert_eq!(cell.hover_attributes.get("color").map(attr_value_repr).as_deref(), Some("#e5736f"));
    }

    // ===== 行模板（TableRowLayout/HLayout）布局口径 =====

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn cell(tag: &str, width: f32) -> Component {
        let mut c = Component::new(tag.to_string());
        c.attributes.insert("width".to_string(), px(width));
        c
    }

    /// 行模板此前只认像素宽与 `match_parent`：`space` / `padding-*` / `weight` 全部静默失效。
    /// 现与 List/Tree/Tab 同口径——padding 收缩内容盒、gap 共 n-1 个、weight 吃余宽、
    /// hidden 子件不占位也不占 gap。
    #[test]
    fn row_template_honors_space_padding_weight_and_hidden() {
        let mut weight_cell = cell("Label", 0.0);
        weight_cell.attributes.insert("weight".to_string(), AttrValue::Weight(1));

        let mut hidden_cell = cell("Label", 50.0);
        hidden_cell.attributes.insert("hidden".to_string(), AttrValue::Bool(true));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("space".to_string(), px(8.0));
        row.attributes.insert("padding-left".to_string(), px(6.0));
        row.attributes.insert("padding-right".to_string(), px(4.0));
        row.children.push(cell("Label", 40.0));
        row.children.push(hidden_cell);
        row.children.push(weight_cell);
        row.children.push(cell("Label", 60.0));

        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        let pos = t.calc_hlayout_child_positions(&row, 0.0, 0.0, 400.0, 30.0);
        assert_eq!(pos.len(), 3, "hidden 单元格不参与行布局");
        // 400 - 6 - 4 - 40 - 60 - 8*2 = 274 给 weight 单元格
        assert_eq!((pos[0].0, pos[0].2), (6.0, 40.0), "首格从 padding-left 起");
        assert_eq!((pos[1].0, pos[1].2), (54.0, 274.0), "weight 格吃扣完固定宽与间距后的余宽");
        assert_eq!((pos[2].0, pos[2].2), (336.0, 60.0));
        assert_eq!(pos[2].0 + pos[2].2, 396.0, "末格右端 = 400 - padding-right");
    }

    ///  金标·Table：行模板（`TableRowLayout`）写双轴简写 `gravity: center` 必须与
    /// 逐轴 `v-align: center` 等价——40px 行内的 28px 按钮落点 y = 6，且绘制与命中同口径。
    /// 此前单元格只裸读子件自身的 `v-align`，把对齐写在行模板上属「写了不响」；简写只有
    /// 主引擎 `locate.rs::gravity_pair` 一处词表，容器侧再写一份迟早分叉。
    #[test]
    fn row_gravity_shorthand_shifts_child_cross_axis() {
        let mut button = cell("Button", 60.0);
        button.attributes.insert("height".to_string(), px(28.0));

        let mut row = Component::new("HLayout".to_string());
        row.attributes.insert("gravity".to_string(), AttrValue::String("center".to_string()));
        row.children.push(cell("Label", 40.0));
        row.children.push(button);

        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        let pos = t.calc_hlayout_child_positions(&row, 0.0, 0.0, 400.0, 40.0);
        // 未声明 height 的单元格占位高 = 行高 ⇒ 无余量可移，恒贴行顶。
        assert_eq!(pos[0].1, 0.0, "占满行高的单元格没有交叉轴余量");
        assert_eq!(pos[1].1, 6.0, "行模板 gravity: center 应把 28px 单元格在 40px 行内居中");

        // 两处都不声明 ⇒ 逐位等于改造前。
        let mut bare = Component::new("HLayout".to_string());
        let mut bare_button = cell("Button", 60.0);
        bare_button.attributes.insert("height".to_string(), px(28.0));
        bare.children.push(bare_button);
        assert_eq!(t.calc_hlayout_child_positions(&bare, 0.0, 0.0, 400.0, 40.0)[0].1, 0.0);
    }

    #[test]
    fn reorder_column_group_moves_within_scrollable_group() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 80.0, false, FixedColumn::None, vec![]);
        t.sort_column = Some(0); // 排序列 = a
        // 把 a（组内 pos=0）插到组内插入位 2（移除前）→ to=1，列序变 b,a,c。
        assert!(t.reorder_column_group(0, 2));
        assert_eq!(col_fields(&t), vec!["b".to_string(), "a".to_string(), "c".to_string()]);
        // 排序列下标随之从 0 位移到 1（仍指向被拖的 a）。
        assert_eq!(t.sort_column, Some(1));
    }

    #[test]
    fn reorder_column_group_skips_locked_columns() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.add_column_fixed("id", "ID", 60.0, false, FixedColumn::Left, vec![]);
        t.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("op", "OP", 60.0, false, FixedColumn::Right, vec![]);
        // 可滚组=[1,2,3]；把 a（real=1, pos=0）插到组内插入位 3 → to=2，得到 b,c,a；锁定列不动。
        assert!(t.reorder_column_group(1, 3));
        assert_eq!(
            col_fields(&t),
            vec!["id".to_string(), "b".to_string(), "c".to_string(), "a".to_string(), "op".to_string()]
        );
    }

    #[test]
    fn reorder_column_group_rejects_noop_and_single() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 80.0, false, FixedColumn::None, vec![]);
        // 同位（pos=0 → insert=1 移除前等价 to=0）无变化 → false。
        assert!(!t.reorder_column_group(0, 1));
        // 单列可滚组不足以重排 → false。
        let mut t1 = Table::new(0.0, 0.0, 400.0, 300.0);
        t1.add_column_fixed("a", "A", 80.0, false, FixedColumn::None, vec![]);
        assert!(!t1.reorder_column_group(0, 1));
    }

    // =====  后半：行拖到表头 = 按列分组 =====

    /// 双可滚列（field 名 `value` 才能从 String 行数据取到分组键）与三行数据 b/a/b。
    fn group_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("other", "O", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b".to_string(), "a".to_string(), "b".to_string()]);
        t
    }

    #[test]
    fn c3_hover_clip_only_for_adjacent_data_rows() {
        let mut t = group_fixture();
        t.handle_mouse_move(10.0, t.y + t.header_height + 5.0);
        assert_eq!(t.hovered_row, Some(0));
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + t.row_height + 5.0));
        let clip = t.hover_damage.get().expect("相邻行 hover 应生成一次性裁剪");
        assert_eq!(clip.0, t.x);
        assert!(clip.1 >= t.y + t.header_height, "裁剪顶缘不得侵入表头带");
        assert!((clip.3 - (t.row_height * 2.0 + 1.0)).abs() < 0.01);

        // 远距离跳行回退整控件，避免并集区过大。
        t.hovered_row = Some(0);
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + t.row_height * 2.0 + 5.0));
        assert!(t.hover_damage.get().is_none());

        // 表头 hover 不适用行裁剪。
        t.hovered_row = Some(1);
        assert!(t.handle_mouse_move_changed(10.0, t.y + 5.0));
        assert!(t.hover_damage.get().is_none());
    }

    /// 滚动后 `slot_y(0) = y + header_height - scroll_offset_y` 会落进表头带内；
    /// 若 hover 行裁剪不钳到表头下缘，增量帧会用行底色铺掉表头下半截并画上数据行，
    /// 表现为「有时候表头被盖住半截」（真机病例管理表实测）。
    #[test]
    fn c3_hover_clip_never_intrudes_header_after_scroll() {
        let mut t = group_fixture();
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.scroll_offset_y = 10.0; // 半行滚动：slot_y(0)=10 < 表头下缘 20
        t.set_render_incremental(true);
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + 5.0));
        assert_eq!(t.hovered_row, Some(0));
        assert!(t.handle_mouse_move_changed(10.0, t.y + t.header_height + 30.0));
        assert_eq!(t.hovered_row, Some(1));
        let clip = t.hover_damage.get();
        if let Some((_, cy, _, ch)) = clip {
            assert!(
                cy >= t.y + t.header_height,
                "hover 裁剪顶缘不得侵入表头带: {clip:?}"
            );
            assert!(ch > 0.0);
        }
        // dirty_region_hint 必须与消费的裁剪同源，也不得越过表头下缘。
        for r in t.dirty_region_hint().unwrap_or_default() {
            assert!(r.1 >= t.y + t.header_height, "脏区提示不得侵入表头: {r:?}");
        }
    }

    #[test]
    fn c3_full_render_discards_pending_hover_clip() {
        let mut t = group_fixture();
        t.hovered_row = Some(0);
        t.hover_damage.set(Some((0.0, 20.0, 400.0, 52.0)));
        t.set_render_incremental(false);
        assert!(t.hover_damage.get().is_none());
    }

    /// C3 通用钩子：hint 与 `render()` 将消费的 hover 裁剪同源——增量帧 + 有裁剪 + 无
    /// tooltip 时返回同一矩形；三个回退条件（非增量帧 / 无裁剪 / 带 tooltip）各自回退 None。
    #[test]
    fn c3_dirty_region_hint_matches_hover_clip_consumption() {
        let mut t = group_fixture();
        // 非增量帧：hint 必须为 None，整树帧不得被上一帧遗留区间裁掉。
        t.hover_damage.set(Some((0.0, 20.0, 400.0, 52.0)));
        assert!(t.dirty_region_hint().is_none());

        // 增量帧 + 有裁剪：返回与 hover_damage 相同的矩形。
        t.set_render_incremental(true);
        let hint = t.dirty_region_hint().expect("增量帧 + 已登记裁剪应有 hint");
        assert_eq!(hint, vec![(0.0, 20.0, 400.0, 52.0)]);

        // 带 cell tooltip：整控件重绘清除 tooltip 覆盖，回退 None。
        *t.cell_tooltip.borrow_mut() = Some(CellTooltip { text: "x".into(), x: 0.0, y: 0.0, w: 10.0, h: 10.0 });
        assert!(t.dirty_region_hint().is_none());

        // 增量帧但无裁剪（如首次 hover 进入）：整控件重画。
        *t.cell_tooltip.borrow_mut() = None;
        t.hover_damage.set(None);
        assert!(t.dirty_region_hint().is_none());
    }

    #[test]
    fn ungrouped_row_slots_are_identity() {
        let mut t = group_fixture();
        assert_eq!(t.row_slots.len(), 3);
        for i in 0..3 {
            assert_eq!(t.slot_to_data(i), Some(i), "未分组时槽位号=数据行号");
        }
        assert_eq!(t.group_column(), None);
        assert!(!t.set_group_column(None), "重复解除未分组不算变化");
    }

    #[test]
    fn group_by_column_inserts_band_slots_sorted_by_key() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        // 键升序 a,a? 实为 a(行1) / b(行0,行2)：每组的带行 + 成员 = 1+1 + 1+2 = 5 槽
        assert_eq!(t.row_slots.len(), 5);
        assert_eq!(t.slot_to_data(0), None, "槽 0 = 组带行");
        assert_eq!(t.slot_to_data(1), Some(1), "组 a 成员为数据行 1");
        assert_eq!(t.slot_to_data(2), None, "槽 2 = 组带行");
        assert_eq!(t.slot_to_data(3), Some(0), "稳定序：组 b 内保持原序 0→2");
        assert_eq!(t.slot_to_data(4), Some(2));
        // 总高按槽位计：5 槽 × 25 = 125 < 可用高 280 → 不溢出、不可滚
        assert_eq!(t.get_max_scroll_offset_y(), 0.0);
    }

    #[test]
    fn collapse_group_hides_members_and_restores() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        t.toggle_group_collapsed(0); // 折叠组 a
        assert_eq!(t.row_slots.len(), 4, "折叠后只余两条带行 + 组 b 两成员");
        assert_eq!(t.slot_to_data(0), None);
        assert_eq!(t.slot_to_data(1), None);
        t.toggle_group_collapsed(0); // 展开还原
        assert_eq!(t.row_slots.len(), 5);
    }

    #[test]
    fn drag_row_to_header_groups_then_toggles_off() {
        let t = group_fixture();
        let mut w: Box<dyn Widget> = Box::new(t);
        // 列 0（x=100）表头带（y=10）：行 0 拖上去 → 按列 0 分组（Restructured，不回写模型）
        assert_eq!(w.dnd_auto_drop(Some(0), 100.0, 10.0), DndAuto::Restructured);
        let table = w.as_any().downcast_ref::<Table>().unwrap();
        assert_eq!(table.group_column(), Some(0));
        // 分组激活时身体区落放不再行重排（跨组拖序被禁用）
        assert_eq!(w.dnd_auto_drop(Some(1), 100.0, 100.0), DndAuto::Ignored);
        // 再拖到同列表头 → 解除分组
        assert_eq!(w.dnd_auto_drop(Some(1), 100.0, 10.0), DndAuto::Restructured);
        let table = w.as_any().downcast_ref::<Table>().unwrap();
        assert_eq!(table.group_column(), None);
        // 未分组后身体区行重排照旧（零回归）
        assert_eq!(w.dnd_auto_drop(Some(0), 100.0, 100.0), DndAuto::Reordered { from: 0, to: 2 });
    }

    #[test]
    fn grouped_row_drag_source_reports_data_index_at_slot_geometry() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        // 槽 1 = 数据行 1（组 a 成员）：屏幕 y = 20(表头) + 1*25 + 5 → 命中槽 1
        let (idx, display, rect) = Widget::hit_drag_item(&t, 100.0, 50.0).expect("分组态数据行仍可起拖");
        assert_eq!(idx, 1, "起拖源按数据行号报出（与负载/回写语义一致）");
        assert_eq!(display, "a");
        assert!((rect.1 - 45.0).abs() < 0.01, "幽灵矩形按槽位几何定位");
        // 组带槽（槽 0，y=30）不起拖
        assert!(Widget::hit_drag_item(&t, 100.0, 30.0).is_none());
        // 分组态下作为落点不报插入位（插入线随之隐藏）
        assert!(Widget::drop_index_at(&t, 100.0, 100.0).is_none());
    }

    #[test]
    fn row_drag_header_preview_lights_scrollable_group_only() {
        let mut t = group_fixture();
        // 行拖悬停可滚组列表头 → 点亮预览列 1
        assert!(t.dnd_set_preview(300.0, 10.0));
        assert_eq!(t.group_preview_col.get(), Some(1));
        // 离开表头带 → 熄灭
        assert!(t.dnd_set_preview(300.0, 100.0));
        assert_eq!(t.group_preview_col.get(), None);
        // 收尾清除幂等；首次持有预览时返回 true
        assert!(t.dnd_set_preview(100.0, 5.0));
        assert!(t.dnd_clear_preview());
        assert!(!t.dnd_clear_preview());
    }

    #[test]
    fn grouping_survives_rebind_and_invalidates_dropped_column() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        // 数据换绑：分组保留并按新数据重新分桶
        t.set_data(vec!["a".to_string(), "a".to_string(), "b".to_string(), "a".to_string()]);
        assert_eq!(t.group_column(), Some(0));
        assert_eq!(t.row_slots.len(), 2 + 4, "两组带行 + 4 成员");
        assert_eq!(t.slot_to_data(1), Some(0));
        assert_eq!(t.slot_to_data(2), Some(1));
        assert_eq!(t.slot_to_data(3), Some(3));
        assert_eq!(t.slot_to_data(4), None, "b 组带行");
        assert_eq!(t.slot_to_data(5), Some(2));
    }

    // ===== 程序化滚动定位（scroll_to_* 系列）=====

    /// 纵向溢出场景：10 行 × 25px = 250px 总高 > 可视区 180px（高 200 - 表头 20）→ 最大可滚 70px。
    /// 测试统一关渐进曲线走立即贴位语义，避免断言依赖逐帧时间。
    fn v_overflow_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..10).map(|i| format!("r{i}")).collect::<Vec<_>>());
        t
    }

    /// 横向场景：左锁列 60 + 可滚 8 列 × 100（总宽 800）+ 右锁列 60；表宽 300
    /// 中部视口 180px、最大横滚 620px。
    fn h_overflow_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("id", "ID", 60.0, false, FixedColumn::Left, vec![]);
        for i in 0..8 {
            t.add_column_fixed(&format!("c{i}"), "C", 100.0, false, FixedColumn::None, vec![]);
        }
        t.add_column_fixed("op", "OP", 60.0, false, FixedColumn::Right, vec![]);
        t
    }

    #[test]
    fn scroll_to_offset_snaps_and_clamps_both_ends() {
        let mut t = v_overflow_fixture();
        assert_eq!(t.get_max_scroll_offset_y(), 70.0);
        assert!(t.scroll_to_offset(50.0));
        assert_eq!(t.scroll_offset_y, 50.0);
        // 越界钳到上下边界
        assert!(t.scroll_to_offset(999.0));
        assert_eq!(t.scroll_offset_y, 70.0);
        assert!(t.scroll_to_offset(-10.0));
        assert_eq!(t.scroll_offset_y, 0.0);
        // 已在目标位：无位移 → false（不触发重绘）
        assert!(!t.scroll_to_offset(0.0));
        // 无溢出的表格不可滚
        let mut flat = Table::new(0.0, 0.0, 400.0, 300.0);
        flat.header_height = 20.0;
        flat.row_height = 25.0;
        flat.smooth_enabled = false;
        flat.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        flat.set_data(vec!["a".to_string()]);
        assert!(!flat.scroll_to_offset(100.0));
        assert_eq!(flat.scroll_offset_y, 0.0);
    }

    #[test]
    fn scroll_to_row_snaps_last_rows_to_bottom() {
        let mut t = v_overflow_fixture();
        assert!(t.scroll_to_row(2));
        assert_eq!(t.scroll_offset_y, 50.0, "行顶缘与表头下缘对齐：2 × 25");
        // 末尾行不足一屏→ 钳到底（不强拉到顶部对齐）
        assert!(t.scroll_to_row(9));
        assert_eq!(t.scroll_offset_y, 70.0);
        assert!(!t.scroll_to_row(10), "越界行返回 false");
    }

    #[test]
    fn scroll_to_top_and_bottom_are_clamped_by_current_range() {
        let mut t = v_overflow_fixture();
        assert!(t.scroll_to_bottom());
        assert_eq!(t.scroll_offset_y, 70.0, "传 f32::MAX 由内部钳到最大可滚量");
        assert!(t.scroll_to_top());
        assert_eq!(t.scroll_offset_y, 0.0);
        assert!(!t.scroll_to_top(), "已在顶部 → 无变化");
    }

    #[test]
    fn scroll_row_into_view_uses_minimum_delta_and_skips_visible() {
        let mut t = v_overflow_fixture(); // 可视区 180px（表高 200 - 表头 20），当前 offset=0
        assert!(!t.scroll_row_into_view(0), "首行已完整可见：不动");
        assert!(!t.scroll_row_into_view(6), "行 6 下缘 175 仍在视口内：不动");
        assert!(t.scroll_row_into_view(7));
        assert_eq!(t.scroll_offset_y, 20.0, "最小滚动量上推：行 7 下缘 200 - 视口 180");
        assert!(!t.scroll_row_into_view(1), "上方行已可见：不动");
        assert!(t.scroll_row_into_view(0));
        assert_eq!(t.scroll_offset_y, 0.0, "被裁在上→ 顶缘对齐");
        assert!(t.scroll_row_into_view(9));
        assert_eq!(t.scroll_offset_y, 70.0, "末行下缘 250 → 钳到底");
        assert!(!t.scroll_row_into_view(99), "越界行返回 false");
    }

    #[test]
    fn scroll_to_row_maps_data_index_through_group_slots() {
        // 六行 b/a/b/a/b/a → 分组后槽位：0=组a带 1=行1 2=行3 3=行5 4=组b带 5=行0 6=行2 7=行4（共 8 槽）；
        // 总高 8×25=200 > 可视区 180 → 最大可滚 20px（不溢出则定位目标会被钳回 0，测不出换算）
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.smooth_enabled = false;
        t.inertia_enabled = false;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b", "a", "b", "a", "b", "a"].into_iter().map(String::from).collect::<Vec<_>>());
        assert!(t.set_group_column(Some(0)));
        assert_eq!(t.row_slots.len(), 8);
        // 数据行 0 落在槽 5（而非行号 0）：目标 125 钳到最大可滚 20px（未分组时行 0 就在顶部、不会滚）
        assert!(t.scroll_to_row(0));
        assert_eq!(t.scroll_offset_y, 20.0, "分组态按「数据行→槽位」换算定位");
        // 折叠组 b（gi=1，成员行 0/2/4 不入槽）→ 只剩组 a 带 + 行 1/3/5：行 0 不可见
        t.toggle_group_collapsed(1);
        assert_eq!(t.slot_to_data(1), Some(1), "折叠后首个可见数据行为行 1（槽 1）");
        assert!(!t.scroll_to_row(0), "折叠组成员不可见：返回 false 且不动");
        // 既有语义（非本次引入）：toggle_group_collapsed 会把滚动位钳到新范围——
        // 折叠后只余 4 槽（100px）不再溢出可视区 180px → 自动回到 0
        assert_eq!(t.scroll_offset_y, 0.0);
    }

    #[test]
    fn scroll_to_offset_with_easing_chases_and_ignores_duplicate_request() {
        let mut t = v_overflow_fixture();
        t.smooth_enabled = true;
        assert!(t.scroll_to_offset(60.0), "渐进开：启动追及动画即算有变化");
        assert_eq!(t.scroll_offset_y, 0.0, "本帧不落位，交 advance_scroll_anim 逐帧推进");
        assert!(t.scroll_anim_active(), "jump_to 应转入 Follow 且清零惯性");
        // 同一目标的重复请求：追及未完成 → 空操作（不得把未落位的 offset 硬贴到目标上）
        assert!(!t.scroll_to_offset(60.0), "目标未变 → 不重启动画、不请求重绘");
        assert!(t.scroll_anim_active(), "追及未完成，动画不得被取消");
        assert_eq!(t.scroll_offset_y, 0.0, "空操作不得改写 offset");
        // 改向新目标：同样不跳位，只重置动画目标
        assert!(t.scroll_to_offset(30.0));
        assert_eq!(t.scroll_offset_y, 0.0);
        assert_eq!(t.y_anim.get().target, 30.0);
        // 逐帧推进后应收敛到新目标并转 Idle
        for _ in 0..5000 {
            if !t.advance_scroll_anim() {
                break;
            }
        }
        assert_eq!(t.scroll_offset_y, 30.0, "渐进追及应收敛到最后一个绝对目标");
        assert!(!t.scroll_anim_active());
        assert!(!t.scroll_to_offset(30.0), "已在目标位 → 无变化");
    }

    #[test]
    fn scroll_to_offset_x_requires_horizontal_overflow() {
        let mut t = h_overflow_fixture();
        assert_eq!(t.max_scroll_x(), 620.0);
        assert!(t.scroll_to_offset_x(100.0));
        assert_eq!(t.scroll_offset_x, 100.0);
        assert!(t.scroll_to_offset_x(99999.0));
        assert_eq!(t.scroll_offset_x, 620.0, "钳到最大横滚位");
        // 无横向溢出的表格不应启动横动画
        let mut narrow = Table::new(0.0, 0.0, 400.0, 300.0);
        narrow.smooth_enabled = false;
        narrow.add_column_fixed("a", "A", 100.0, false, FixedColumn::None, vec![]);
        assert!(!narrow.scroll_to_offset_x(50.0));
        assert!(!narrow.scroll_anim_active());
    }

    /// balance_column_widths 把列宽等比拉伸到恰好铺满时，浮点残差会让 content
    /// 比 track_w 多出不足 1px，裸判定会画出一条滑块≈轨道、拖不动的假滚动条。
    /// 这里钉住：亚像素溢出不画条、不给滚动范围；真溢出仍照常画。
    #[test]
    fn subpixel_horizontal_overflow_does_not_draw_scrollbar() {
        // 视口 100px；两列 60 + 39.9999 = 99.9999，溢出不足阈值 → 无条
        let mut t = Table::new(0.0, 0.0, 100.0, 80.0);
        t.add_column_fixed("a", "A", 60.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 39.9999, false, FixedColumn::None, vec![]);
        assert!(!t.has_horizontal_overflow(), "亚像素残差不算溢出");
        assert_eq!(t.max_scroll_x(), 0.0);
        assert!(t.scrollbar_x_rect().is_none(), "不应画假滚动条");
        assert!(!t.scroll_to_offset_x(10.0));

        // 真溢出 21px → 照常画条、可滚
        let mut real = Table::new(0.0, 0.0, 100.0, 80.0);
        real.add_column_fixed("a", "A", 60.0, false, FixedColumn::None, vec![]);
        real.add_column_fixed("b", "B", 61.0, false, FixedColumn::None, vec![]);
        assert!(real.has_horizontal_overflow());
        assert!((real.max_scroll_x() - 21.0).abs() < 0.01);
        assert!(real.scrollbar_x_rect().is_some());
    }

    #[test]
    fn scroll_column_into_view_skips_locked_and_avoids_trailing_gap() {
        let mut t = h_overflow_fixture(); // 中部视口 180px；可滚列（真实下标 1..=8）局部坐标 0/100/.../700
        assert!(!t.scroll_column_into_view(0), "左锁定列恒可见");
        assert!(!t.scroll_column_into_view(9), "右锁定列恒可见");
        assert!(!t.scroll_column_into_view(99), "越界列");
        assert!(!t.scroll_column_into_view(1), "c0(0..100) 已完整可见：不动");
        assert!(t.scroll_column_into_view(3));
        // c2 右缘 300 贴视口右缘：300 - 180 = 120（而非把整列推到最左的 200）
        assert_eq!(t.scroll_offset_x, 120.0);
        assert!(!t.scroll_column_into_view(3), "c2(200..300) 此时恰填满视口右缘：不动");
        assert!(t.scroll_column_into_view(6));
        assert_eq!(t.scroll_offset_x, 420.0, "c5 右缘 600 → 600 - 180");
        // 往回定位：c3(300..400) 已整体落在视口(420..600)左侧 → 左缘对齐
        assert!(t.scroll_column_into_view(4));
        assert_eq!(t.scroll_offset_x, 300.0, "c3 左缘 300 对齐视口左缘");
        assert!(!t.scroll_column_into_view(4), "回推后 c3 已完整可见：不动");
        assert!(t.scroll_column_into_view(5));
        assert_eq!(t.scroll_offset_x, 320.0, "c4 右缘 500 → 500 - 180");
        assert!(!t.scroll_column_into_view(5), "c4(400..500) 现完整可见：不动");
        // 超出可滚范围时钳到底：c7 右缘 800 → 620，此时 c7(700..800) 完整可见
        assert!(t.scroll_column_into_view(8));
        assert_eq!(t.scroll_offset_x, 620.0);
        assert!(!t.scroll_column_into_view(8), "钳到底后 c7 已完整可见：不反复启动动画");
        // 溢出左缘 → 左缘对齐
        t.scroll_offset_x = 500.0;
        assert!(t.scroll_column_into_view(3));
        assert_eq!(t.scroll_offset_x, 200.0, "c2 左缘 200 与视口左缘对齐");
        assert!(!t.scroll_column_into_view(3), "对齐后 c2(200..300) 完整可见：不动");
    }

    #[test]
    fn rebind_to_shorter_page_clamps_residual_offset_to_top() {
        // 先置于可滚溢出态并滚到底（offset=70）
        let mut t = v_overflow_fixture();
        assert!(t.scroll_to_bottom());
        assert_eq!(t.scroll_offset_y, 70.0);
        // 翻页到不足一屏：5 行 × 25 = 125 < 可视区 180 → 最大可滚 0
        t.set_data((0..5).map(|i| format!("p{i}")).collect::<Vec<_>>());
        assert_eq!(t.get_max_scroll_offset_y(), 0.0, "末页不满一屏：不可滚");
        assert_eq!(t.scroll_offset_y, 0.0, "换绑后残留偏移钳回归零，从首行起渲染");
        assert_eq!(t.y_anim.get().target, 0.0, "旧动画目标同钳到新范围，防被继续追及回越界位");
        assert!(!t.scroll_anim_active(), "Idle 态不因换绑被复活");
        assert!(t.scrollbar_y_rect().is_none(), "不满一屏：不出现滚动条");
    }

    /// 垂直滑块封顶到轨道 1/4：内容刚过一屏时不再是一根大长条；
    /// 绘制 / 拖拽 / 跳页共用同一高度真源，内容远超一屏时仍走原比例。
    #[test]
    fn vertical_thumb_is_capped_and_shared_across_paths() {
        let t = v_overflow_fixture(); // 可视 180，内容 250（10 行 × 25）
        let available = t.height - t.header_height; // 180
        let original = available * (available / t.content_height()); // 129.6 —— 占轨道 72%，大长条
        let capped = available * Table::VERTICAL_THUMB_MAX_RATIO; // 45

        assert!(original > capped, "夹具应落在需封顶区间");
        assert_eq!(t.vertical_thumb_height(), capped, "滑块封顶到轨道 1/4");
        let (_, _, drawn_h) = t.scrollbar_y_rect().expect("溢出应画条");
        assert_eq!(drawn_h, capped, "绘制高度与真源一致");

        // 内容远超一屏：原比例低于上限时不被截断
        let mut many = v_overflow_fixture();
        many.set_data((0..60).map(|i| format!("r{i}")).collect::<Vec<_>>());
        let small_ratio = available * (available / many.content_height());
        assert!(small_ratio < capped);
        assert!((many.vertical_thumb_height() - small_ratio).abs() < 0.01, "长列表保留原比例");
    }

    /// 在范围内的 Follow 追及目标必须挺过换绑：真实链路上任一点击派发收尾都会
    /// `sync_view_data` 无条件重推绑定数据 → Table 换绑，`scroll_to_offset` 等按钮正是在
    /// 同一次点击里启动动画（渐进开、offset 本帧不落位）。若换绑复位动画，刚设的目标
    /// 当场被抹掉、offset 纹丝不动——即「纵向偏移按钮不管用」回归的防波堤。
    #[test]
    fn rebind_keeps_in_range_follow_animation() {
        let mut t = v_overflow_fixture();
        t.smooth_enabled = true;
        assert!(t.scroll_to_offset(30.0), "渐进开：启动追及即算有变化");
        assert_eq!(t.scroll_offset_y, 0.0, "本帧不落位，交逐帧推进");
        assert!(t.scroll_anim_active());
        // 模拟点击收尾的数据重推：同长数据换绑（max 仍 70，目标 30 在范围内）
        t.set_data((0..10).map(|i| format!("r{i}")).collect::<Vec<_>>());
        assert!(t.scroll_anim_active(), "范围内目标不得被换绑取消");
        assert_eq!(t.y_anim.get().target, 30.0, "目标原样保留");
        assert!(t.advance_scroll_anim(), "换绑后追及应继续推进");
        // 越界目标则钳到新 max：换绑到不足一屏后动画收敛回顶
        t.set_data((0..5).map(|i| format!("p{i}")).collect::<Vec<_>>());
        assert_eq!(t.y_anim.get().target, 0.0, "越界目标钳到 max=0");
        for _ in 0..5000 {
            if !t.advance_scroll_anim() {
                break;
            }
        }
        assert_eq!(t.scroll_offset_y, 0.0, "追及收敛到钳制后的目标：首行起渲染");
    }

    // ===== 行间距（row-gap）=====

    /// 行间距只拓宽行步进：行高不变、表体总高 = 槽位 × 步进 - gap（末行之后不留），
    /// 槽位定位与命中反算同口径（落在缝隙里仍命中上一行）。
    #[test]
    fn row_gap_widens_pitch_but_not_the_row_body() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.row_gap = 5.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..5).map(|i| format!("r{i}")).collect::<Vec<_>>());

        assert_eq!(t.row_pitch(), 30.0);
        assert_eq!(t.content_height(), 145.0, "5×30-5：末行之后不再补 gap");
        assert_eq!(t.get_max_scroll_offset_y(), 0.0, "145 < 可视区 180：不溢出");

        // 槽位顶缘按步进递进；行框高度仍是行高（不含行间距）
        for slot in 0..5 {
            assert_eq!(t.slot_y(slot), 20.0 + 30.0 * slot as f32);
        }
        let (_, _, rect) = t.hit_drag_item(10.0, t.slot_y(1) + 5.0).expect("第二行应可作为拖拽源");
        assert_eq!(rect.3, 25.0, "行框高度不随行间距拉长");

        // 命中按步进反算：缝隙（首行 45..50）算作上一行的延伸
        assert_eq!(t.y_to_slot(44.0), Some(0));
        assert_eq!(t.y_to_slot(47.0), Some(0), "缝隙归上一行");
        assert_eq!(t.y_to_slot(50.0), Some(1), "第二行顶缘在 50");
        assert_eq!(t.y_to_slot(146.0), Some(4));
        assert_eq!(t.y_to_slot(170.0), None, "越过内容底部不再命中");
        assert_eq!(t.y_to_slot(10.0), None, "表头带不算行");

        // 零间距回到逐行紧贴的旧口径
        let mut flat = Table::new(0.0, 0.0, 400.0, 200.0);
        flat.header_height = 20.0;
        flat.row_height = 25.0;
        flat.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        flat.set_data((0..5).map(|i| format!("r{i}")).collect::<Vec<_>>());
        assert_eq!(flat.content_height(), 125.0);
        assert_eq!(flat.y_to_slot(45.0), Some(1), "未配行间距时 45 已属第二行");
    }

    /// 行间距同样进滚动口径：可滚总量与程序化定位按步进算，但需要滚进视口的只是行体本身。
    #[test]
    fn row_gap_keeps_scroll_range_and_positioning_in_sync() {
        let mut t = v_overflow_fixture(); // 10 行 × 25、表头 20、可视区 180
        t.row_gap = 5.0;
        assert_eq!(t.row_pitch(), 30.0);
        assert_eq!(t.content_height(), 295.0, "10×30-5");
        assert_eq!(t.get_max_scroll_offset_y(), 115.0, "295-180");

        // 行 3 顶缘对齐表头下缘：3 × 30 = 90
        assert!(t.scroll_to_row(3));
        assert_eq!(t.scroll_offset_y, 90.0, "定位目标按步进换算");
        assert_eq!(t.slot_y(3), 20.0, "滚到位后行 3 顶缘贴表头下缘");

        // 贴底：末行**行体**下缘贴表底，末行之后的 gap 不占位
        assert!(t.scroll_to_bottom());
        assert_eq!(t.scroll_offset_y, 115.0);
        assert_eq!(t.slot_y(9) + t.row_height, 200.0);

        // 「行完整可见」以行体下缘判定：行 6 顶缘 180、下缘 205 → 上推 25
        assert!(t.scroll_to_top());
        assert!(t.scroll_row_into_view(6));
        assert_eq!(t.scroll_offset_y, 25.0);
        assert!(!t.scroll_row_into_view(5), "行 5 下缘 175 已在视口内：不动");
    }

    // ===== 外框一致性 =====

    /// 小数坐标下（比例布局 / 125% DPI 缩放）背景、裁剪区与外框必须共用同一套像素对齐
    /// 边界：若四边各自 `as i32` 截断，右边框会算到 `x + width - 1`（比裁剪区右缘多 1px）
    /// 而整条被裁掉，表现就是用户反馈的「四边不齐、有的边没了」。
    #[test]
    fn border_sides_share_pixel_aligned_rect() {
        for (x, y, w, h) in [
            (28.4f32, 100.6f32, 1123.6f32, 220.4f32),
            (0.0f32, 0.0f32, 400.0f32, 300.0f32),
        ] {
            let mut t = Table::new(x, y, w, h);
            t.border_width = Some(1.0);
            t.border_color = Some("#e4e7ed".to_string());

            let (bx, by, bw, bh) = t.pixel_rect();
            let thick = 1;
            let sides = [
                (bx, by, bw, thick),                  // 上
                (bx, by + bh - thick, bw, thick),     // 下
                (bx, by, thick, bh),                  // 左
                (bx + bw - thick, by, thick, bh),     // 右
            ];
            for (sx, sy, sw, sh) in sides {
                assert!(sx >= bx && sy >= by, "边框越出上/左边界，会被裁剪区截掉");
                assert!(sx + sw <= bx + bw, "右边框越出右边界（整条会被裁掉）");
                assert!(sy + sh <= by + bh, "下边框越出下边界（整条会被裁掉）");
            }
            // 四边首尾相接：上下铺满整宽、左右铺满整高，角上不留 1px 缺口
            assert_eq!(sides[0].2, bw);
            assert_eq!(sides[1].2, bw);
            assert_eq!(sides[2].3, bh);
            assert_eq!(sides[3].3, bh);
        }
    }

    // ===== 列宽约束 / 拖拽调宽 =====

    #[test]
    fn column_width_is_clamped_by_min_and_max() {
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.push_column(TableColumn::new("value", "V", 100.0).with_width_range(60.0, Some(160.0)));
        assert_eq!(t.column_count(), 1);
        assert_eq!(t.column_width(0), Some(100.0));
        assert!(t.set_column_width(0, 40.0));
        assert_eq!(t.column_width(0), Some(60.0), "低于 min-width 钳到下限");
        assert!(t.set_column_width(0, 999.0));
        assert_eq!(t.column_width(0), Some(160.0), "高于 max-width 钳到上限");
        assert!(!t.set_column_width(0, 160.0), "宽度未变 → false（不标脏）");
        assert!(!t.set_column_width(9, 100.0), "越界列不动作");
    }

    /// 表头列右缘 ±3.5px 热区进入调宽拖拽，按「起拖列宽 + 位移」重算并受 min/max 约束。
    #[test]
    fn header_right_edge_drag_resizes_column_within_bounds() {
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.push_column(TableColumn::new("value", "V", 100.0).with_width_range(60.0, Some(150.0)));

        // 列右缘 x=100：热区命中 → 进入调宽而非排序
        assert!(t.handle_mouse_pressed(100.5, 10.0).is_none());
        assert_eq!(t.resize_col, Some(0));
        assert!(t.is_scrollbar_dragging(), "调宽与滚动拖拽共用同一条拖拽通道");
        assert!(t.handle_mouse_drag(160.5, 10.0), "右拖 60px → 宽度变化");
        assert_eq!(t.column_width(0), Some(150.0), "超出 max-width 钳到 150");
        assert!(t.handle_mouse_drag(20.5, 10.0));
        assert_eq!(t.column_width(0), Some(60.0), "左拖到底钳到 min-width");
        t.handle_mouse_released();
        assert_eq!(t.resize_col, None, "抬起后退出调宽态");
        assert!(!t.is_scrollbar_dragging());

        // `resizable: false` 的列不产生热区（点击落到排序分支，但不进入调宽态）
        let mut fixed = Table::new(0.0, 0.0, 300.0, 200.0);
        fixed.header_height = 20.0;
        fixed.push_column(TableColumn::new("value", "V", 100.0).with_resizable(false));
        let _ = fixed.handle_mouse_pressed(100.0, 10.0);
        assert_eq!(fixed.resize_col, None);
        assert!(!fixed.is_scrollbar_dragging());
    }

    /// 调宽热区/空白区不得退化为「整块 Table 快照幽灵」；`row-draggable: false` 关行拖、
    /// 保留表头列拖换序（结果集只需要列宽拖拽 + 列头换序 + Tooltip）。
    #[test]
    fn drag_item_requires_column_header_when_row_drag_disabled() {
        use crate::component::widget::widget_trait::Widget;
        let mut t = Table::new(0.0, 0.0, 300.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.push_column(TableColumn::new("name", "NAME", 100.0));
        t.push_column(TableColumn::new("kind", "KIND", 100.0));
        t.set_data(vec!["devices".to_string(), "readings".to_string()]);
        assert!(Widget::dnd_requires_item_source(&t), "Table 内按下必须有具体可拖项");

        // 列右缘调宽热区：应拒绝起拖，避免退回整表快照幽灵
        assert!(Widget::hit_drag_item(&t, 100.0, 10.0).is_none());
        // 表头本体：列序拖拽照常
        assert!(Widget::hit_drag_item(&t, 50.0, 10.0).is_some());
        // 默认仍允许行拖（其它项目零回归）
        assert!(Widget::hit_drag_item(&t, 50.0, 35.0).is_some());

        t.set_attr("row-draggable", "false");
        assert!(!t.row_draggable);
        assert!(Widget::hit_drag_item(&t, 50.0, 35.0).is_none(), "行拖关闭后数据区不起拖");
        assert!(Widget::hit_drag_item(&t, 50.0, 10.0).is_some(), "列头换序仍保留");
        assert!(Widget::hit_drag_item(&t, 100.0, 10.0).is_none(), "调宽热区仍不起拖");
    }

    // ===== 多级表头 =====

    #[test]
    fn multi_level_header_depth_span_and_leaf_only_sort() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 60.0;
        t.row_height = 25.0;
        t.push_column(TableColumn::new("a", "A", 100.0).with_header_chain(vec!["总计".into(), "销量".into(), "A".into()]));
        t.push_column(TableColumn::new("b", "B", 100.0).with_header_chain(vec!["总计".into(), "销量".into(), "B".into()]));
        t.push_column(TableColumn::new("c", "C", 100.0).with_header_chain(vec!["备注".into()]));
        assert_eq!(t.header_depth(), 3, "表头层数取最长标题链");
        assert_eq!(t.header_level_h(), 20.0, "表头总高按层均分");
        // 长链列逐层各占一格；单层短链列由唯一节点从顶层纵向贯通到底
        assert_eq!(t.header_node_span(0, 0, 3), (0, 1));
        assert_eq!(t.header_node_span(0, 1, 3), (1, 1));
        assert_eq!(t.header_node_span(0, 2, 3), (2, 1));
        assert_eq!(t.header_node_span(2, 0, 3), (0, 3));

        // 上层分组标题带点击不排序；叶子层才排序
        assert!(t.handle_mouse_pressed(50.0, 10.0).is_none());
        assert_eq!(t.sort_column, None, "顶层分组标题不参与排序");
        assert!(t.handle_mouse_pressed(50.0, 50.0).is_some());
        assert_eq!(t.sort_column, Some(0), "叶子层点击按列排序");
    }

    /// 混合链长（三层 / 两层 / 一层并存）的多级表头：每列的各节点层区间必须不重叠地
    /// 铺满 `[0, depth)`。旧口径让短链列的上层节点向下扩层、叶子又钉在最后一层，
    /// 横向合并只能取最小层数，中间那层没人画格、也就没人画它的右缘列线与底缘行线，
    /// 表头因此出现一整片「边框消失」的空洞（合并单元格越少线）。
    #[test]
    fn multi_level_header_mixed_depth_tiles_without_holes() {
        // 与示例 ac/table.ui 同构：基本信息→身份→姓名/年龄、基本信息→部门、联系方式→电话、状态
        let mut t = Table::new(0.0, 0.0, 990.0, 300.0);
        t.header_height = 90.0;
        for chain in [
            vec!["基本信息", "身份", "姓名"],
            vec!["基本信息", "身份", "年龄"],
            vec!["基本信息", "部门"],
            vec!["联系方式", "电话"],
            vec!["状态"],
        ] {
            let mut col = TableColumn::new("f", chain[chain.len() - 1], 100.0);
            col.header_chain = chain.iter().map(|s| s.to_string()).collect();
            t.push_column(col);
        }
        let depth = t.header_depth();
        assert_eq!(depth, 3);

        // 逐列：叶子节点吃掉缺的层，各节点层区间恰好铺满表头
        for ci in 0..t.columns.len() {
            let len = t.columns[ci].header_chain.len();
            let mut covered = vec![0usize; depth];
            for k in 0..len {
                let (begin, span) = t.header_node_span(ci, k, depth);
                assert_eq!(begin, k, "列 {} 节点 {} 应起于第 {} 层", ci, k, k);
                for cell in covered.iter_mut().skip(begin).take(span) {
                    *cell += 1;
                }
            }
            assert!(
                covered.iter().all(|&n| n == 1),
                "列 {} 的表头层覆盖出现空洞/重叠: {:?}",
                ci,
                covered
            );
        }
        // 两层链（部门 / 电话）：分组格占第 0 层，叶子格纵向跨越第 1~2 层
        assert_eq!(t.header_node_span(2, 0, 3), (0, 1), "部门列的「基本信息」只占顶层");
        assert_eq!(t.header_node_span(2, 1, 3), (1, 2), "部门列的叶子格向下贯通剩余两层");
        // 第 1 层应取到叶子节点（旧口径此处仍返回上层分组节点，导致该层整格漏画）
        assert_eq!(t.header_node_at(2, 1), 1);

        // 叶子格顶缘随链长而变：两层链的叶子自第 1 层起可排序，单层链整个表头带都可排序
        assert_eq!(t.header_leaf_top(2), 30.0);
        assert_eq!(t.header_leaf_top(4), 0.0);
        assert!(t.handle_mouse_pressed(250.0, 40.0).is_some(), "两层链叶子的上沿格也应能排序");
        assert_eq!(t.sort_column, Some(2));
    }

    // ===== 单行自定义样式（row-style） =====

    fn odd_row_highlight(args: &RowStyleArgs) -> Option<TableRowStyle> {
        if args.row_index % 2 == 1 {
            Some(TableRowStyle::new(Some("#FFF7E6"), Some("#FF6600")))
        } else {
            None
        }
    }

    #[test]
    fn row_style_callback_applies_per_row() {
        register_table_row_style("unit-test-odd-row", odd_row_highlight);
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string(), "r1".to_string()]);
        t.set_row_style(Some("unit-test-odd-row".to_string()));
        assert_eq!(t.row_style.as_deref(), Some("unit-test-odd-row"));
        assert!(t.row_style_at(0).is_none(), "偶数行不命中回调 → 回退斑马纹/默认色");
        let s = t.row_style_at(1).expect("奇数行命中行样式");
        assert_eq!(s.bg.as_deref(), Some("#FFF7E6"));
        assert_eq!(s.text.as_deref(), Some("#FF6600"));
        // 关闭后不再生效
        t.set_row_style(None);
        assert!(t.row_style_at(1).is_none());
    }

    /// DSL 单行配色串的解析：`,` `;` 空格作项分隔，`=` `:` 作选择子与颜色的分隔。
    /// 渐变值里的逗号会被项分隔符拆碎，故无选择子的残段要回拼到上一条（否则整条颜色失真）。
    #[test]
    fn parse_row_color_spec_splits_items_and_rejoins_gradient_commas() {
        assert_eq!(
            Table::parse_row_color_spec("2=#FFF7E6, u4=#F0F9EB"),
            vec![
                ("2".to_string(), "#FFF7E6".to_string()),
                ("u4".to_string(), "#F0F9EB".to_string()),
            ]
        );
        // `:` 作键值分隔、`;` 作项分隔同样可用
        assert_eq!(
            Table::parse_row_color_spec("1:#ff0000;3:#0000ff"),
            vec![
                ("1".to_string(), "#ff0000".to_string()),
                ("3".to_string(), "#0000ff".to_string()),
            ]
        );
        // 渐变：逗号被当成项分隔，残段（无选择子）回拼进上一条的值
        let g = Table::parse_row_color_spec("0=linear-gradient(90deg,#ffffff,#ff0000)");
        assert_eq!(g.len(), 1, "渐变不该被拆成多条");
        assert_eq!(g[0].0, "0");
        assert_eq!(g[0].1, "linear-gradient(90deg,#ffffff,#ff0000)");
        // 无选择子 / 无颜色 → 整条丢弃（首个残段没有可回拼的上一条）
        assert!(Table::parse_row_color_spec("#FFF7E6").is_empty());
        assert!(Table::parse_row_color_spec("=red").is_empty());
        assert!(Table::parse_row_color_spec("2=").is_empty());
        assert!(Table::parse_row_color_spec("").is_empty());
    }

    /// 只回背景、不回文字色的行样式回调（用于验证与 DSL 直写的逐字段合并）。
    fn callback_bg_only(args: &RowStyleArgs) -> Option<TableRowStyle> {
        if args.row_index == 1 {
            Some(TableRowStyle::new(Some("#000000"), None))
        } else {
            None
        }
    }

    /// 回调与 DSL 直写并存时按字段合并：回调已给出的字段保持优先，回调没给的字段由直写补齐。
    #[test]
    fn row_style_callback_and_dsl_map_merge_field_wise() {
        register_table_row_style("unit-test-bg-only", callback_bg_only);
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string(), "r1".to_string(), "r2".to_string()]);
        t.set_row_style(Some("unit-test-bg-only".to_string()));
        t.set_row_color_map(
            vec![
                ("1".to_string(), "#FFF7E6".to_string()),
                ("r2".to_string(), "#F0F9EB".to_string()),
            ],
            vec![("1".to_string(), "#123456".to_string())],
        );

        let s = t.row_style_at(1).expect("回调命中行 1");
        assert_eq!(s.bg.as_deref(), Some("#000000"), "回调已给出的背景不该被 DSL 覆盖");
        assert_eq!(s.text.as_deref(), Some("#123456"), "回调未给出的文字色由 DSL 补齐");
        // 回调未命中的行仍走 DSL 直写（此处按 key 命中）
        let s2 = t.row_style_at(2).expect("DSL 命中行 2");
        assert_eq!(s2.bg.as_deref(), Some("#F0F9EB"));
        assert_eq!(s2.text, None);
        assert!(t.row_style_at(0).is_none(), "两条通道都没命中");
    }

    /// 只认 key = r1 的行样式回调（用于验证行序变化后缓存必须作废）。
    fn callback_by_key(args: &RowStyleArgs) -> Option<TableRowStyle> {
        if args.key == "r1" {
            Some(TableRowStyle::new(Some("#FFF7E6"), None))
        } else {
            None
        }
    }

    /// 行样式缓存的键只是行下标：排序换序后同一行下标对应另一条数据，
    /// 不作废就会把上一轮那行的背景色画到这一行上（换序后首个绘制行尤其明显）。
    #[test]
    fn reordering_rows_invalidates_row_style_cache() {
        register_table_row_style("unit-test-key-row", callback_by_key);
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r1".to_string(), "r0".to_string(), "r2".to_string()]);
        t.set_row_style(Some("unit-test-key-row".to_string()));

        assert!(t.row_style_at(0).is_some(), "初始首行是 r1 → 回调命中");
        t.sort_column = Some(0);
        t.sort_ascending = true;
        t.apply_sort();
        assert_eq!(t.data[t.row_proxy.view_to_source(0).unwrap()].key(), "r0", "升序后视图首行应为 r0");
        assert_eq!(t.data[0].key(), "r1", "排序不改变源数据顺序");
        assert!(t.row_style_cache.borrow().is_none(), "换序后必须作废行样式缓存");
        assert!(t.row_style_at(t.row_proxy.view_to_source(0).unwrap()).is_none(), "视图首行按源行取样式");
        assert!(t.row_style_at(t.row_proxy.view_to_source(1).unwrap()).is_some(), "r1 落到视图第 1 行，按源行取样式");
    }

    /// Table 不可 Clone（内含回调与 RefCell），故走一遍完整链路后在锁内就地断言。
    fn inspect_table(src: &str, f: &dyn Fn(&Table)) {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Table 应创建成功");
        let guard = ptr.lock().unwrap();
        f(guard.as_any().downcast_ref::<Table>().expect("应为 Table"));
    }

    /// DSL 静态通道：五族线的开关 / 色 / 宽与单行颜色直写都必须由工厂臂（`create_widget`）落到字段，
    /// 否则 `.ui` 里写了也白写（布尔与字符串属性不走运行期 `set_attr` 那条路）。
    /// 顺带钉住词法层的两个易碎点：双引号串内的 `#RRGGBB` 与逗号不被拆散、`border` 的三种写法都能吃下。
    #[test]
    fn dsl_line_family_and_row_color_attrs_reach_fields() {
        // 五族开关的多种写法：false / true / "on" / 1
        inspect_table(
            r#"Table {
                width: 400px height: 200px
                border: false
                row-line: true
                column-line: "on"
                header-row-line: 1
                header-column-line: false
                header-column-line-color: #ff0000
                header-row-line-width: 2
                row-bg-color: "1=#FFF7E6, u4=#F0F9EB"
                row-text-color: "1=#B88230"
                Column { field: "name" title: "N" width: 100 }
            }"#,
            &|t| {
                assert_eq!(t.show_border, Some(false), "border: false 应只关掉外框而不牵连内线");
                assert_eq!(t.show_row_line, Some(true));
                assert_eq!(t.show_column_line, Some(true), "字符串 on/off 形态同样可用");
                assert_eq!(t.header_row_line, Some(true), "数值 1 等价 true");
                assert_eq!(t.header_column_line, Some(false), "表头列线可单独关闭");
                assert_eq!(t.header_column_line_color.as_deref(), Some("#ff0000"));
                assert_eq!(t.header_row_line_width, Some(2.0));
                // 引号内的逗号与 `#` 未被词法层拆散，两个选择子都进了直写表
                assert_eq!(t.row_bg_map.get("1").map(String::as_str), Some("#FFF7E6"));
                assert_eq!(t.row_bg_map.get("u4").map(String::as_str), Some("#F0F9EB"));
                assert_eq!(t.row_text_map.get("1").map(String::as_str), Some("#B88230"));
            },
        );

        // 简写形态：只在未显式写单值时回填 border_width / border_color，并把开关置真
        // （词法层会把 3 位色扩成 6 位：#ccc → #cccccc）
        inspect_table(
            r#"Table { width: 400px height: 200px border: 1px solid #ccc }"#,
            &|t| {
                assert_eq!(t.show_border, Some(true));
                assert_eq!(t.border_width, Some(1.0));
                assert_eq!(t.border_color.as_deref(), Some("#cccccc"));
            },
        );

        // 单值写在前面时不被简写覆盖
        inspect_table(
            r#"Table { width: 400px height: 200px border-width: 3 border-color: #e4e7ed border: 1px solid #ccc }"#,
            &|t| {
                assert_eq!(t.border_width, Some(3.0), "显式 border-width 不该被简写回填覆盖");
                assert_eq!(t.border_color.as_deref(), Some("#e4e7ed"));
                assert_eq!(t.show_border, Some(true));
            },
        );

        // 全不写 → 五族开关维持「未表态」，观感由表级意图与默认值决定（零回归）
        inspect_table(r#"Table { width: 400px height: 200px }"#, &|t| {
            assert_eq!(t.show_border, None);
            assert_eq!(t.show_row_line, None);
            assert_eq!(t.show_column_line, None);
            assert_eq!(t.header_row_line, None);
            assert_eq!(t.header_column_line, None);
        });
    }

    /// DSL 端到端：`row-gap` 经工厂臂落到字段；负值会让行互相压盖并破坏命中反算，直接忽略。
    #[test]
    fn dsl_row_gap_reaches_field_and_ignores_negative() {
        inspect_table(r#"Table { width: 400px height: 200px row-height: 25px row-gap: 6px }"#, &|t| {
            assert_eq!(t.row_gap, 6.0);
            assert_eq!(t.row_pitch(), 31.0, "步进 = 行高 + 行间距");
        });

        inspect_table(r#"Table { width: 400px height: 200px row-height: 25px }"#, &|t| {
            assert_eq!(t.row_gap, 0.0, "未写 row-gap 时保持零间距");
            assert_eq!(t.content_height(), 0.0, "无数据时表体总高为 0");
        });

        inspect_table(r#"Table { width: 400px height: 200px row-height: 25px row-gap: -8px }"#, &|t| {
            assert_eq!(t.row_gap, 0.0, "负间距应被忽略");
        });
    }

    // ===== 多级树形数据 =====

    /// 手写 `TableItemData` 的行类型：子行字段叫 `kids` 而非 `children`，
    /// 无法被 blanket 实现自动识别，故手写本 trait 并覆写 `children`。
    /// （字段名就叫 `children: Vec<Self>` 的派生结构体走自动识别，见 `derived_children_field_is_auto_detected`。）
    #[derive(Clone)]
    struct TreeNode {
        name: String,
        kids: Vec<TreeNode>,
    }

    impl TreeNode {
        fn leaf(name: &str) -> Self {
            Self { name: name.to_string(), kids: vec![] }
        }
        fn branch(name: &str, kids: Vec<TreeNode>) -> Self {
            Self { name: name.to_string(), kids }
        }
    }

    impl TableItemData for TreeNode {
        fn key(&self) -> String { self.name.clone() }
        fn get_value(&self, field_name: &str) -> Option<String> {
            if field_name.is_empty() || field_name == "value" || field_name == "name" {
                Some(self.name.clone())
            } else {
                None
            }
        }
        fn display_value(&self) -> String { self.name.clone() }
        fn clone_any(&self) -> Box<dyn std::any::Any + Send + Sync> { Box::new(self.clone()) }
        fn clone_box(&self) -> Box<dyn TableItemData> { Box::new(self.clone()) }
        fn children(&self) -> Option<Vec<Box<dyn TableItemData>>> {
            if self.kids.is_empty() {
                None
            } else {
                Some(self.kids.iter().map(|k| Box::new(k.clone()) as Box<dyn TableItemData>).collect())
            }
        }
    }

    fn tree_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "名称", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec![
            TreeNode::branch("A", vec![TreeNode::branch("A1", vec![TreeNode::leaf("A1x")]), TreeNode::leaf("A2")]),
            TreeNode::leaf("B"),
        ]);
        t
    }

    #[test]
    fn tree_rows_flatten_by_children_and_toggle_depth() {
        let mut t = tree_fixture();
        assert!(t.tree_enabled, "数据自带 children → 自动进入树形模式");
        assert_eq!(t.data.len(), 2, "默认折叠：只显示顶层两行");
        assert_eq!(t.tree_indent_of(0), 0);
        assert!(!t.toggle_tree_row(1), "叶子行不可切换");

        assert!(t.toggle_tree_row(0));
        assert_eq!(t.data.len(), 4, "展开 A → A / A1 / A2 / B");
        assert_eq!(t.tree_indent_of(1), 1, "子行缩进一层");
        assert!(t.toggle_tree_row(1));
        assert_eq!(t.data.len(), 5, "再展开 A1 → 叶行 A1x");
        assert_eq!(t.tree_indent_of(2), 2, "孙行缩进两层");

        assert!(t.toggle_tree_row(0), "折叠 A 会一并收起其子树");
        assert_eq!(t.data.len(), 2);

        // 关闭树形模式 → 回退为顶层数据（多级子行不再展开）
        t.set_tree(false);
        assert_eq!(t.data.len(), 2);
        assert_eq!(t.tree_indent_of(0), 0);
    }

    #[test]
    fn tree_expand_all_then_collapse_all() {
        let mut t = tree_fixture();
        t.expand_all_tree_rows();
        assert_eq!(t.data.len(), 5, "expand_all 递归展开全部节点");
        t.collapse_all_tree_rows();
        assert_eq!(t.data.len(), 2, "collapse_all 只余顶层");

        // `expand-all: true` 的隐式态下，手动折叠仍应生效（首次切换物化为显式集合）
        let mut t2 = tree_fixture();
        t2.tree_default_expand_all = true;
        t2.expand_all_tree_rows();
        assert_eq!(t2.data.len(), 5);
        assert!(t2.toggle_tree_row(0));
        assert_eq!(t2.data.len(), 2, "默认全展开下也能折叠单个节点");
    }

    /// 模拟 `#[derive(FieldAccessor)]` 生成物的行类型（与示例工程的 `AcTableTreeNode` 一致）：
    /// 只实现 `FieldGettable`，`TableItemData` 全靠 blanket impl，
    /// 因此无需手写 trait —— blanket 会读 `children` 字段（`get_field_any` 返回实际类型）。
    ///
    /// 注：core 内部不能直接用 `#[derive(FieldAccessor)]`（宏生成的是 `huiyu_gui::` 路径），
    /// 故此处手写 `FieldGettable` 以等价验证。
    #[derive(Clone, Debug, Default)]
    struct DerivedNode {
        name: String,
        owner: String,
        children: Vec<DerivedNode>,
    }

    impl DerivedNode {
        fn new(name: &str, owner: &str, children: Vec<DerivedNode>) -> Self {
            Self { name: name.to_string(), owner: owner.to_string(), children }
        }
    }

    impl FieldGettable for DerivedNode {
        fn get_field_value(&self, name: &str) -> Option<huiyu_gui_common::Value> {
            match name {
                "name" => Some(huiyu_gui_common::Value::String(self.name.clone())),
                "owner" => Some(huiyu_gui_common::Value::String(self.owner.clone())),
                _ => None,
            }
        }
        fn get_field_any(&self, name: &str) -> Option<Box<dyn std::any::Any + Send + Sync>> {
            match name {
                "children" => Some(Box::new(self.children.clone())),
                _ => None,
            }
        }
    }

    #[test]
    fn derived_children_field_is_auto_detected() {
        // 叶子：children 为空 → 恒为叶子行
        let leaf = DerivedNode::new("前端组", "张三", vec![]);
        assert!(leaf.children().is_none(), "空 children 视为叶子");

        // 父节点：children 非空 → 可展开
        let root = DerivedNode::new(
            "技术中心",
            "李四",
            vec![DerivedNode::new("前端组", "张三", vec![DerivedNode::new("基础平台", "王五", vec![])])],
        );
        let kids = root.children().expect("应自动识别 children 字段");
        assert_eq!(kids.len(), 1);
        assert_eq!(kids[0].get_value("name").as_deref(), Some("前端组"));
        assert_eq!(kids[0].get_value("owner").as_deref(), Some("张三"));

        // 接入表格后按可见序展平（多级）
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("name", "名称", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec![root, DerivedNode::new("市场中心", "赵六", vec![])]);
        assert!(t.tree_enabled, "派生结构体的 children → 自动进入树形模式");
        assert_eq!(t.data.len(), 2, "默认折叠：只显顶层");
        t.expand_all_tree_rows();
        assert_eq!(t.data.len(), 4, "展开后：技术中心/前端组/基础平台/市场中心");
        assert_eq!(t.tree_indent_of(2), 2, "孙行缩进两层");
    }

    // =====  运行期态自述：排序/勾选/选中/分组/树展开必须跨过整树重建存活 =====

    /// 与 `group_fixture` 同构但 key 互不相同（按 key 寻址需 key 唯一）。
    fn check_fixture() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b".to_string(), "a".to_string(), "c".to_string()]);
        t
    }

    fn visible(t: &Table) -> Vec<String> {
        t.row_slots.iter().filter_map(|slot| match slot { RowSlot::Data(i) => Some(t.data[*i].display_value()), _ => None }).collect()
    }

    /// 动态列集（SQL 结果集等）：命令式替换列、拖拽列宽与列序后跨整树重建必须原样保留。
    #[test]
    fn runtime_columns_and_widths_survive_rebuild() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.header_height = 30.0;
        t.row_height = 30.0;
        t.set_columns(vec![
            TableColumn::new("__c0", "id", 120.0),
            TableColumn::new("__c1", "name", 260.0),
        ]);
        t.set_data(vec!["1".to_string(), "2".to_string()]);
        assert!(t.set_column_width(0, 180.0));
        assert!(t.reorder_column_group(1, 0));
        assert_eq!(t.columns().iter().map(|c| c.field.as_str()).collect::<Vec<_>>(), vec!["__c1", "__c0"]);

        let st = t.runtime_state_snapshot(&[]).expect("动态列+行集应交载荷");
        let mut fresh = Table::new(0.0, 0.0, 400.0, 200.0);
        fresh.header_height = 30.0;
        fresh.row_height = 30.0;
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.columns().iter().map(|c| c.field.as_str()).collect::<Vec<_>>(), vec!["__c1", "__c0"]);
        assert_eq!(fresh.column_widths(), vec![260.0, 180.0]);
        assert_eq!(fresh.data.len(), 2);
    }

    /// 排序后的行序与按 key 存活的勾选/选中：下标本身不入库，否则重建后与
    /// 新行序错位（高亮跑到隔壁行上）。
    #[test]
    fn sort_checked_and_selected_survive_roundtrip() {
        let mut t = check_fixture();
        // 命令式灌入的行集本身就是需要搬的态 ⇒ 有行即交载荷（旧口径「无交互态不交」已作废）。
        let st0 = t.runtime_state_snapshot(&[]).expect("命令式行集在 ⇒ 交载荷");
        assert_eq!(
            st0.downcast_ref::<TableRuntimeState>().unwrap().rows.as_ref().map(|r| r.len()),
            Some(3),
            "无交互态也要把三行搬过去"
        );
        let mut idle = check_fixture();
        idle.clear_data();
        assert!(idle.runtime_state_snapshot(&[]).is_none(), "空表且无交互态时不交载荷");

        t.sort_by_column(0); // 升序 → a/b/c
        t.toggle_row_checked(t.row_proxy.view_to_source(0).unwrap()); // 视图首行 a 对应源行 1
        t.selected_row = Some(2); // c
        let st = t.runtime_state_snapshot(&[]).expect("排序/勾选/选中任一存在即交载荷");
        let p = st.downcast_ref::<TableRuntimeState>().unwrap();
        assert_eq!(p.sort, Some((0, true)));
        assert_eq!(p.checked_keys, vec!["a".to_string()]);
        assert_eq!(p.selected_key.as_deref(), Some("c"));

        let mut fresh = check_fixture();
        assert_eq!(visible(&fresh), vec!["b".to_string(), "a".to_string(), "c".to_string()]);
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["a".to_string(), "b".to_string(), "c".to_string()], "排序应随重建落地");
        assert_eq!(fresh.checked_row_indices(), vec![1], "勾选按 key 找回源下标");
        assert_eq!(fresh.selected_row, Some(2), "选中同理，不会因行序变化错位");
    }

    /// 「已有 `{{}}` 通道者不认领」：`sort-column`/`selected-row` 属绑定宏白名单，
    /// DSL 一旦绑上就由重建时的绑定重放下发模型新值，快照再认领会用重建前的
    /// 旧值盖掉它。勾选集是 `HashSet`（宏 `_ => continue`），无通道，恒认领。
    #[test]
    fn bound_sort_and_selection_are_left_to_the_model() {
        let mut t = check_fixture();
        t.sort_by_column(0);
        t.toggle_row_checked(t.row_proxy.view_to_source(0).unwrap());
        t.selected_row = Some(1);
        let bound = vec!["sort-column".to_string(), "selected-row".to_string()];
        let st = t.runtime_state_snapshot(&bound).unwrap();
        let p = st.downcast_ref::<TableRuntimeState>().unwrap();
        assert!(p.sort.is_none(), "已绑 `sort-column` → 不得认领");
        assert!(p.selected_key.is_none(), "已绑 `selected-row` → 不得认领");
        assert_eq!(p.checked_keys, vec!["a".to_string()], "勾选集无绑定通道，恒认领");
    }

    /// 分组列与折叠组一起搬：`set_group_column` 会重建槽位，故先落列再灌折叠集。
    #[test]
    fn group_column_and_collapsed_groups_survive_roundtrip() {
        let mut t = group_fixture();
        assert!(t.set_group_column(Some(0)));
        t.toggle_group_collapsed(0); // 折叠组 a
        let st = t.runtime_state_snapshot(&[]).unwrap();
        {
            let p = st.downcast_ref::<TableRuntimeState>().unwrap();
            assert_eq!(p.group_column, Some(0));
            assert_eq!(p.collapsed_groups, vec!["a".to_string()]);
        }
        let mut fresh = group_fixture();
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.group_column(), Some(0));
        assert_eq!(fresh.row_slots.len(), 4, "折叠组 a 的成员不应重现");
    }

    /// 树展开集取「快照为准」整体替换：旧实例在 DSL `expand-all: true` 下手动折叠时
    /// 已把隐式全展开物化成显式集合，回注须同时关掉隐式标志，否则被折叠的节点会重新撑开。
    #[test]
    fn tree_expanded_set_replaces_implicit_expand_all() {
        let mut all = tree_fixture();
        all.tree_default_expand_all = true;
        all.expand_all_tree_rows();
        assert_eq!(all.data.len(), 5);
        assert!(all.toggle_tree_row(0), "折叠 A → 物化为显式集合");
        assert_eq!(all.data.len(), 2);
        let st = all.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(
            st.downcast_ref::<TableRuntimeState>().unwrap().tree_expanded,
            vec!["A1".to_string()],
            "只剩未折叠的分支"
        );

        let mut fresh = tree_fixture();
        fresh.tree_default_expand_all = true;
        fresh.expand_all_tree_rows();
        assert_eq!(fresh.data.len(), 5, "重建后的新实例仍是全展开");
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["A".to_string(), "B".to_string()], "A 已折叠 → 其子行不再可见");
        assert!(!fresh.tree_default_expand_all, "隐式全展开标志必须让位于显式集合");
        assert!(!fresh.tree_row_expanded(0), "顶层首行 A 处于折叠态");
        // 再展开 A：被记住的 A1 展开态一并回来（只交显式集不会丢中间层）
        assert!(fresh.toggle_tree_row(0));
        assert_eq!(
            visible(&fresh),
            vec!["A".to_string(), "A1".to_string(), "A1x".to_string(), "A2".to_string(), "B".to_string()],
            "A1 的展开态也被记住"
        );
    }

    /// 同 key 多行不可区分（按 key 寻址的既有口径，与 `tree_expanded`/`collapsed_groups`
    /// 同一约束）：快照去重后只交一个 key，回注只复位到首个匹配行。
    #[test]
    fn duplicate_keys_collapse_to_first_match() {
        let mut t = group_fixture(); // b / a / b
        t.toggle_row_checked(0);
        t.toggle_row_checked(2);
        let st = t.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(
            st.downcast_ref::<TableRuntimeState>().unwrap().checked_keys,
            vec!["b".to_string()],
            "同 key 去重后只交一项，不受 HashSet 迭代序影响"
        );
        let mut fresh = group_fixture();
        fresh.restore_runtime_state(st);
        assert_eq!(fresh.checked_row_indices(), vec![0]);
    }

    // ===== （真机走查发现）：命令式灌入的行集必须跨过整树重建存活 =====
    //
    // 缺陷原貌：业务在 `on_create` 里经 `with_widget_by_id::<Table, _>` 灌行（DSL 无 `data:` 绑定，
    // 模型里也没这份集合），而动态建窗路径会再走一次整树重建 ⇒ 新实例 `data` 为空、表体全白
    //（真机取证：日志 `feed rows=15 total=20 table=true` 与截图空表同时成立）。

    /// 空表夹具：列结构与 [`check_fixture`] 逐字相同、只是没灌行——模拟整树重建后的新实例。
    fn empty_like_check_fixture() -> Table {
        let mut t = check_fixture();
        t.clear_data();
        t
    }

    /// 行集本身跨重建存活（无任何交互态的普通命令式表，即消息中心那一档）。
    #[test]
    fn imperative_rows_survive_rebuild() {
        let t = check_fixture();
        let st = t.runtime_state_snapshot(&[]).expect("命令式行集在 ⇒ 交载荷");
        let mut fresh = empty_like_check_fixture();
        assert!(fresh.data.is_empty(), "重建后的新实例无行");
        fresh.restore_runtime_state(st);
        assert_eq!(
            visible(&fresh),
            vec!["b".to_string(), "a".to_string(), "c".to_string()],
            "行集按原序回来，不得停在空表"
        );
    }

    /// 行集与排序/勾选一起回注：行先落地，按 key 找回下标才有坐标系（空表上回注等于全部落空）。
    #[test]
    fn rows_and_sort_restore_together_into_empty_instance() {
        let mut t = check_fixture();
        t.sort_by_column(0);
        t.toggle_row_checked(t.row_proxy.view_to_source(0).unwrap()); // 视图首行 a 对应源行 1
        let st = t.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = empty_like_check_fixture();
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["a".to_string(), "b".to_string(), "c".to_string()]);
        assert_eq!(fresh.checked_row_indices(), vec![1], "勾选按 key 找回源下标");
    }

    /// 「已有 `{{}}` 通道者不认领」同样适用于行集；另钉住回注侧的第二道守卫：
    /// 新实例已有模型刚推下的行时，旧行不得盖掉它（本钩子跑在 RE-SYNC 与绑定重放之后）。
    #[test]
    fn bound_rows_are_left_to_the_model() {
        let t = check_fixture();
        assert!(
            t.runtime_state_snapshot(&["data".to_string()]).is_none(),
            "已绑 `data:` ⇒ 行集归模型，不认领"
        );
        let st = t.runtime_state_snapshot(&[]).unwrap();
        let mut fresh = check_fixture();
        fresh.set_data(vec!["新".to_string()]);
        fresh.restore_runtime_state(st);
        assert_eq!(visible(&fresh), vec!["新".to_string()], "模型行优先，重建前的旧行不得覆盖");
    }

    /// 树形表搬**顶层节点**而非扁平可见行：搬后者会把子行重复计入顶层，回注后行数翻倍。
    #[test]
    fn tree_rows_carry_top_level_nodes_not_flattened() {
        let mut all = tree_fixture();
        all.expand_all_tree_rows();
        assert_eq!(all.data.len(), 5);
        let st = all.runtime_state_snapshot(&[]).unwrap();
        assert_eq!(
            st.downcast_ref::<TableRuntimeState>().unwrap().rows.as_ref().map(|r| r.len()),
            Some(2),
            "只搬 A / B 两个顶层节点，不是 5 行扁平可见行"
        );
        let mut fresh = tree_fixture();
        fresh.clear_data();
        fresh.restore_runtime_state(st);
        assert_eq!(
            visible(&fresh),
            vec!["A".to_string(), "A1".to_string(), "A1x".to_string(), "A2".to_string(), "B".to_string()],
            "行集与展开集一起回来，层级不重不丢"
        );
    }
}
/// **单元格 Tag 胶囊的 `padding` 写法必须与主引擎同一口径**（ 同类收口）。
///
/// 回归点：旧实现只认单个数字 `padding`，二值/四值简写与 `padding-*` 单边全部静默落回缺省 10。
/// 末三条同时钉住零回归护栏（未声明 / 单值档逐位等于改造前）与「显式 0 不等于未声明」这条分档。
#[cfg(test)]
mod cell_tag_padding_tests {
    use super::*;

    fn px(v: f32) -> AttrValue {
        AttrValue::Number(v, Some("px".to_string()))
    }

    fn label(attrs: &[(&str, AttrValue)]) -> Component {
        let mut c = Component::new("Label".to_string());
        for (k, v) in attrs {
            c.attributes.insert(k.to_string(), v.clone());
        }
        c
    }

    #[test]
    fn tag_hpad_reads_every_padding_spelling_like_the_main_engine() {
        // 未声明 ⇒ 历史缺省（既有页面逐像素不变）
        assert_eq!(Table::cell_tag_hpad(&label(&[])), (10.0, 10.0));
        // 单值数字：改造前后同解
        assert_eq!(Table::cell_tag_hpad(&label(&[("padding", px(4.0))])), (4.0, 4.0));
        // 显式 0 是「声明了 0」，不是「没声明」——否则胶囊会凭空加宽 20px
        assert_eq!(Table::cell_tag_hpad(&label(&[("padding", px(0.0))])), (0.0, 0.0));
        // 二值简写 [垂直, 水平] ⇒ 取水平档（旧实现读不到，退成 10/10）
        assert_eq!(
            Table::cell_tag_hpad(&label(&[("padding", AttrValue::Values(vec![px(8.0), px(16.0)]))])),
            (16.0, 16.0)
        );
        // 四值简写 [上, 右, 下, 左] ⇒ 左右可非对称（旧实现只会两侧等宽）
        assert_eq!(
            Table::cell_tag_hpad(&label(&[("padding", AttrValue::Values(vec![px(8.0), px(20.0), px(8.0), px(30.0)]))])),
            (30.0, 20.0)
        );
        // 单边声明只推左
        assert_eq!(Table::cell_tag_hpad(&label(&[("padding-left", px(6.0))])), (6.0, 0.0));
    }
}
#[cfg(test)]
mod selected_row_tests {
    use super::*;

    fn table_with(rows: usize) -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.add_column_fixed("value", "A", 200.0, false, FixedColumn::None, vec![]);
        t.set_data((0..rows).map(|i| format!("u{i}")).collect::<Vec<String>>());
        t
    }

    /// 三档返回值必须能分辨「没写/乱码」与「写了但表示无选中」——把空串并进 `None`
    /// 会让 `selected-row: {{x}}` 在 x 暂时无值时静默保住上一轮的选中行。
    #[test]
    fn parse_separates_unknown_from_an_explicit_clear() {
        assert_eq!(Table::parse_selected_row(""), Some(None));
        assert_eq!(Table::parse_selected_row("  "), Some(None));
        assert_eq!(Table::parse_selected_row("none"), Some(None));
        assert_eq!(Table::parse_selected_row("OFF"), Some(None));
        assert_eq!(Table::parse_selected_row("false"), Some(None));
        assert_eq!(Table::parse_selected_row("2"), Some(Some(2)));
        assert_eq!(Table::parse_selected_row(" 7 "), Some(Some(7)));
        // 带单位取前导数字（与 `row-bg-color` 选择子同宽容度）
        assert_eq!(Table::parse_selected_row("2px"), Some(Some(2)));
        // 0 是合法行号，不得与「关闭」混为一谈
        assert_eq!(Table::parse_selected_row("0"), Some(Some(0)));
        // 认不出：负数、纯文本、以非数字开头
        assert_eq!(Table::parse_selected_row("-1"), None);
        assert_eq!(Table::parse_selected_row("abc"), None);
        assert_eq!(Table::parse_selected_row("px2"), None);
    }

    /// 绑定/DSL 入口越界**照写**（意图留给后到的行集），命令式入口越界忽略（与
    /// [`List::set_selected_index`](crate::component::widget::list::List::set_selected_index) 对齐）。
    /// 两条时序各有各的理由，这里把差异钉死，避免有人「顺手统一」成夹取或清空。
    #[test]
    fn imperative_bounds_like_list_while_the_dsl_channel_keeps_the_intent() {
        let mut t = table_with(3);
        t.set_selected_row(2);
        assert_eq!(t.selected_row, Some(2), "末行下标 = len-1 应命中");
        // 越界：不夹取、也不清空既有选中
        t.set_selected_row(9);
        assert_eq!(t.selected_row, Some(2), "命令式越界应整条忽略");
        t.clear_selected_row();
        assert_eq!(t.selected_row, None);

        let mut d = Table::new(0.0, 0.0, 400.0, 200.0);
        assert!(d.apply_selected_row("2"), "空表上写 2 仍是状态变化");
        assert_eq!(d.selected_row, Some(2), "构建期数据未到，越界也必须留住意图");
        // 重复下发同值不再报变化（调用方据此决定标脏）
        assert!(!d.apply_selected_row("2"));
        // 认不出 ⇒ 原状
        assert!(!d.apply_selected_row("abc"));
        assert_eq!(d.selected_row, Some(2));
        // 显式清空
        assert!(d.apply_selected_row("none"));
        assert_eq!(d.selected_row, None);
    }

    /// DSL 初值能活过数据下发：`set_data_from_items` 只复位编辑/勾选/划选态，不碰选中行。
    /// 这条时序是「首屏默认选中行天然有底色」成立的前提（另一半）。
    #[test]
    fn dsl_initial_selection_survives_a_late_data_push() {
        let mut t = Table::new(0.0, 0.0, 400.0, 200.0);
        t.add_column_fixed("value", "A", 200.0, false, FixedColumn::None, vec![]);
        t.apply_selected_row("1");
        t.set_data(vec!["u0".to_string(), "u1".to_string(), "u2".to_string()]);
        assert_eq!(t.selected_row, Some(1), "数据推下后 DSL 初值不该被抹掉");

        // 而 `clear_data` 是「整表作废」语义，选中行一并清掉
        t.clear_data();
        assert_eq!(t.selected_row, None, "clear_data 应连带清选中");
    }

    /// `set_attr` 通道真的接上了（此前 Table 完全没覆写该钩子，`{{}}` 绑定被静默吞掉），
    /// 且未识别属性仍走公共几何兜底——覆写不得把 `width`/`height` 弄丢。
    #[test]
    fn set_attr_routes_selected_row_without_shadowing_the_common_fallback() {
        let mut t = table_with(3);
        Widget::set_attr(&mut t, "selected-row", "2");
        assert_eq!(t.selected_row, Some(2));
        Widget::set_attr(&mut t, "selected-row", "none");
        assert_eq!(t.selected_row, None);
        Widget::set_attr(&mut t, "width", "320");
        assert_eq!(Widget::get_size(&t).0, 320.0, "未识别项应继续交 widget_common_attr");
    }

    ///  那条「`selected-row` 有绑定通道者不认领」的注释从此才成立：
    /// 绑过 `{{}}` 时快照必须撒手（由绑定重放下发），没绑时才按 key 认领带走。
    #[test]
    fn runtime_state_claims_the_selection_only_when_unbound() {
        let mut t = table_with(3);
        t.selected_row = Some(1);
        let taken = Widget::runtime_state_snapshot(&t, &[])
            .and_then(|s| s.downcast::<TableRuntimeState>().ok())
            .expect("有选中行就该交载荷");
        assert_eq!(taken.selected_key.as_deref(), Some("u1"));

        let ignored = Widget::runtime_state_snapshot(&t, &["selected-row".to_string()])
            .and_then(|s| s.downcast::<TableRuntimeState>().ok())
            .expect("行集仍归命令式持有，快照照样要搬");
        assert_eq!(ignored.selected_key, None, "已绑 selected-row 时不得用旧值盖掉绑定下发");
    }
}
#[cfg(test)]
mod cell_geometry_tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    /// 左锁 1 列 + 可滚 3 列（总宽 420 > 中部视口 360，必有横向溢出）+ 右锁 1 列，
    /// 原点非零（10,20）、带 `row-gap`（24+6=30 步进）、4 行数据。
    fn scrolled_fixture() -> Table {
        let mut t = Table::new(10.0, 20.0, 500.0, 260.0);
        t.header_height = 30.0;
        t.row_height = 24.0;
        t.row_gap = 6.0;
        t.add_column_fixed("l0", "L", 80.0, false, FixedColumn::Left, vec![]);
        t.add_column_fixed("s1", "A", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("s2", "B", 120.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("s3", "C", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("r4", "R", 60.0, false, FixedColumn::Right, vec![]);
        t.set_data(vec![
            "r0".to_string(),
            "r1".to_string(),
            "r2".to_string(),
            "r3".to_string(),
        ]);
        t
    }

    #[test]
    fn fixed_column_line_geometry_is_scroll_invariant_and_style_inherits() {
        let mut t = scrolled_fixture();
        // 默认关闭（旧行为零回归）；边界 x 取固定几何：mid_x0 = x+gutter+左锁宽，右缘 = x+width-右锁宽。
        assert!(!t.fixed_column_line_on(), "未写 DSL 时默认关闭");
        assert!(close(t.mid_x0(), 90.0), "左锁带右缘 = 10+80");
        assert!(close(t.x + t.width - t.fixed_right_width(), 450.0), "右锁带左缘 = 10+500-60");

        t.show_fixed_column_line = Some(true);
        t.scroll_offset_x = 99.0;
        assert!(t.fixed_column_line_on());
        // 普通列线跟随可滚列：group_origin_x(None) 随横滚左移；锁带边界线取 mid_x0 不受影响。
        assert!(close(t.group_origin_x(FixedColumn::None), 90.0 - 99.0));
        assert!(close(t.mid_x0(), 90.0), "锁带边界不随横滚移动");
        assert!(close(t.x + t.width - t.fixed_right_width(), 450.0), "右锁带边界不随横滚移动");

        // 样式回退：专属色/宽缺失时继承 column-line 一族。
        t.column_line_color = Some("#ff0000".to_string());
        t.column_line_width = Some(3.0);
        let (w, _) = t.fixed_column_line_attrs();
        assert!(close(w, 3.0), "宽度继承 column-line-width");
        t.fixed_column_line_width = Some(5.0);
        let (w, _) = t.fixed_column_line_attrs();
        assert!(close(w, 5.0), "专属宽度优先");

        // 无锁带的一侧不画：移除右锁列后右锁带宽为 0。
        t.columns[4].fixed = FixedColumn::None;
        assert_eq!(t.fixed_right_width(), 0.0);
    }

    /// 两列 × 三行（键 b/a/b）的分组用表：行高 25、表头 20、原点在 (0,0)。
    fn group_table() -> Table {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.row_height = 25.0;
        t.add_column_fixed("value", "V", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("other", "O", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["b".to_string(), "a".to_string(), "b".to_string()]);
        t
    }

    #[test]
    fn cell_rect_reuses_the_render_chain_geometry() {
        let t = scrolled_fixture();
        // 逐格与渲染链出口比对：任何人换算法都会在这里分叉
        for row in 0..4 {
            for col in 0..5 {
                let r = t.cell_rect(row, col).unwrap_or_else(|| panic!("({row},{col}) 应有矩形"));
                assert!(close(r.x, t.col_x(col)), "({row},{col}) x 与 col_x 不一致");
                assert!(close(r.y, t.slot_y(row)), "({row},{col}) y 与 slot_y 不一致");
                assert!(close(r.height, t.row_height), "({row},{col}) 非合并格高应= 行高");
                assert!(close(r.column_width, t.column_width(col).unwrap()));
            }
        }
        // 手算落点：锁定带与可滚带各自的起点
        let a = t.cell_rect(0, 0).unwrap();
        assert!(close(a.x, 10.0) && close(a.y, 50.0) && close(a.width, 80.0), "左锁列起点");
        let b = t.cell_rect(0, 1).unwrap();
        assert!(close(b.x, 90.0), "可滚带首列 = x + 左锁总宽");
        assert!(close(t.cell_rect(0, 2).unwrap().x, 190.0));
        assert!(close(t.cell_rect(0, 3).unwrap().x, 310.0));
        assert!(close(t.cell_rect(0, 4).unwrap().x, 450.0), "右锁列贴右缘");
        // 行步进含 row_gap：第 3 行顶缘 = 表头下 50 + 3×(24+6)
        assert!(close(t.cell_rect(3, 1).unwrap().y, 140.0), "row_gap 必须计入行步进");
        assert!(close(t.row_pitch(), 30.0));
    }

    #[test]
    fn cell_rect_follows_both_scroll_axes_and_keeps_locked_columns() {
        let mut t = scrolled_fixture();
        t.scroll_offset_x = 25.0;
        t.scroll_offset_y = 45.0;
        // 可滚带整体左移、表体整体上移
        assert!(close(t.cell_rect(0, 1).unwrap().x, 65.0), "可滚列应随 scroll_offset_x 左移");
        assert!(close(t.cell_rect(3, 2).unwrap().y, 95.0), "行应随 scroll_offset_y 上移");
        // 锁定列不随横向滚动位移（这正是业务按字面列宽算 x 点不中的原因之一）
        assert!(close(t.cell_rect(0, 0).unwrap().x, 10.0), "左锁列不随横滚位移");
        assert!(close(t.cell_rect(0, 4).unwrap().x, 450.0), "右锁列不随横滚位移");
    }

    #[test]
    fn cell_rect_none_means_not_visible() {
        let t = scrolled_fixture();
        assert!(t.cell_rect(4, 0).is_none(), "行越界");
        assert!(t.cell_rect(0, 5).is_none(), "列越界");

        let mut g = group_table();
        assert!(g.set_group_column(Some(0)));
        // 分组后「数据行号 ≠ 槽位号」：行 0 属组 b，被排到组 a 之后
        // 槽位 = [带, 1, 带, 0, 2] ⇒ 行 0 的顶缘在槽 3
        assert!(close(g.row_y(0).unwrap(), 20.0 + 3.0 * 25.0), "分组态 y 必须按槽位算");
        assert!(close(g.cell_rect(0, 0).unwrap().y, 95.0));
        assert_eq!(g.visible_row_count(), 5, "两条组带行也占槽位");
        // 折叠组 a（下标 0）：成员不入槽 ⇒ 不可见，而不是「坐标为 0」
        g.toggle_group_collapsed(0);
        assert!(g.row_y(1).is_none(), "折叠组成员没有可见矩形");
        assert!(g.cell_rect(1, 0).is_none(), "折叠组成员的 cell_rect 应返回 None");
        assert_eq!(g.visible_row_count(), 4);
        assert!(close(g.row_y(0).unwrap(), 70.0), "折叠后槽位前移，y 随之变化");
    }

    /// DSL `Column width` 是**比例**：列总宽 < 表宽时等比拉伸并逐列 clamp，
    /// 富余不再二次分摊。业务照字面值算命中点必然偏，故把语义钉死在这里。
    #[test]
    fn balance_scales_declared_widths_and_cell_rect_reports_the_effective_ones() {
        let mut t = Table::new(0.0, 0.0, 500.0, 300.0);
        t.header_height = 30.0;
        t.row_height = 20.0;
        t.add_column_fixed("a", "A", 50.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 150.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string()]);
        assert!(close(t.cell_rect(0, 0).unwrap().width, 50.0), "未拉伸前列宽照字面");

        t.balance_column_widths(500.0);
        let w = t.column_widths();
        assert!(close(w[0], 50.0 * 5.0 / 3.0) && close(w[1], 100.0 * 5.0 / 3.0) && close(w[2], 250.0),
            "按 avail/total 等比拉伸: {w:?}");
        assert!(close(w.iter().sum::<f32>(), 500.0), "拉伸后恰好铺满表宽");
        // 查询出口给的是拉伸后的实际宽度，累加即第 3 列起点
        let c = t.cell_rect(0, 2).unwrap();
        assert!(close(c.x, w[0] + w[1]) && close(c.width, w[2]), "cell_rect 应反映拉伸结果");
    }

    #[test]
    fn balance_respects_max_width_without_second_pass() {
        let mut t = Table::new(0.0, 0.0, 500.0, 300.0);
        let mut c3 = TableColumn::new("c", "C", 150.0);
        c3.max_width = Some(200.0);
        t.add_column_fixed("a", "A", 50.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 100.0, false, FixedColumn::None, vec![]);
        t.push_column(c3);
        t.set_data(vec!["r0".to_string()]);

        t.balance_column_widths(500.0);
        let w = t.column_widths();
        assert!(close(w[2], 200.0), "max-width 不得被自适应突破");
        // 单轮分摊：被 clamp 掉的富余不回头补给别的列（当前口径，写进文档以免误解）
        assert!(close(w[0], 50.0 * 5.0 / 3.0) && close(w[1], 100.0 * 5.0 / 3.0));
        assert!(w.iter().sum::<f32>() < 500.0, "夹取后右侧仍留空白，属已知行为");
    }

    /// 选择列 gutter 从可用宽里扣除，且列起点整体右移——业务算命中点时两处都要带上。
    #[test]
    fn selectable_gutter_shrinks_avail_and_shifts_first_column() {
        let mut t = Table::new(0.0, 0.0, 500.0, 300.0);
        t.set_selectable(true);
        t.add_column_fixed("a", "A", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 100.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string()]);
        t.balance_column_widths(500.0);

        let scale = (500.0 - t.gutter()) / 200.0;
        assert!(close(t.column_widths()[0], 100.0 * scale), "拉伸基数应扣掉选择列");
        assert!(close(t.cell_rect(0, 0).unwrap().x, t.gutter()), "首列从 gutter 之后起");
    }

    /// 列总宽 ≥ 表宽时不拉伸，交由横向滚动（否则会把 min-width 挤没、字号挤压）。
    #[test]
    fn balance_leaves_overflowing_columns_to_horizontal_scroll() {
        let mut t = Table::new(0.0, 0.0, 300.0, 300.0);
        t.add_column_fixed("a", "A", 200.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string()]);
        t.balance_column_widths(300.0);
        assert_eq!(t.column_widths(), vec![200.0, 200.0], "溢出时保持声明值");
        assert!(close(t.max_scroll_x(), 100.0), "溢出部分转为可滚范围");
    }

    /// 锚点 (0,0) 占 2×2；其余格 1×1。
    fn merge_top_left(args: &SpanArgs) -> (usize, usize) {
        if args.row_index == 0 && args.col_index == 0 {
            (2, 2)
        } else {
            (1, 1)
        }
    }

    /// 三列（100/120/140）× 三行、行高 20 + 行间距 5 的合并用表（已挂 span-method）。
    fn span_table() -> Table {
        register_table_span_method("cell-geom-merge-2x2", merge_top_left);
        let mut t = Table::new(0.0, 0.0, 360.0, 300.0);
        t.row_height = 20.0;
        t.row_gap = 5.0;
        t.add_column_fixed("a", "A", 100.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("b", "B", 120.0, false, FixedColumn::None, vec![]);
        t.add_column_fixed("c", "C", 140.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["r0".to_string(), "r1".to_string(), "r2".to_string()]);
        t.set_span_method(Some("cell-geom-merge-2x2".to_string()));
        t
    }

    #[test]
    fn sorted_merged_cell_edits_source_anchor() {
        let mut t = span_table();
        t.set_data(vec!["z".to_string(), "a".to_string(), "m".to_string()]);
        t.columns[0].editable = true;
        t.columns[0].field = "value".into();
        t.sort_by_column(0);
        assert_eq!(t.slot_to_data(0), Some(1));
        let y = t.y + t.header_height + t.row_pitch() + 5.0;
        t.handle_mouse_dbclick(10.0, y);
        assert_eq!(t.editing_row, Some(1));
        assert_eq!(t.editing_col, Some(0));
        let covered = t.cell_rect(2, 0).unwrap();
        assert!(covered.covered);
        assert_eq!(covered.anchor_row, 1);
        assert_eq!(covered.y, t.y + t.header_height);
        t.editing_text = "edited".into();
        t.commit_edit();
        assert_eq!(t.take_last_committed().unwrap().0, 1);
        assert_eq!(t.cell_text(1, "value", &*t.data[1]), "edited");
        assert_eq!(t.data[0].display_value(), "z");
    }

    /// 合并格的矩形必须等于 `render_merged_anchor` 的算式；被覆盖格回退到锚点矩形并标 `covered`。
    #[test]
    fn cell_rect_matches_merged_anchor_formula_for_spans() {
        let t = span_table();

        let m = t.cell_rect(0, 0).unwrap();
        // 宽 = col_x(0+2) - col_x(0)；高 = rs×pitch - 末尾那段 gap
        assert!(close(m.width, 220.0), "跨 2 列宽 = 前两列之和: {:.1}", m.width);
        assert!(close(m.height, 2.0 * 25.0 - 5.0), "跨 2 行高 = 步进和减 gap");
        assert_eq!((m.row_span, m.col_span, m.anchor_row, m.anchor_col), (2, 2, 0, 0));
        assert!(!m.covered);

        let cov = t.cell_rect(1, 1).unwrap();
        assert!(cov.covered, "(1,1) 被锚点覆盖");
        assert_eq!((cov.anchor_row, cov.anchor_col), (0, 0), "覆盖格回退到锚点坐标");
        assert!(close(cov.x, m.x) && close(cov.y, m.y) && close(cov.width, m.width) && close(cov.height, m.height));

        // 锚点区域之外的普通格保持 1×1
        let plain = t.cell_rect(2, 2).unwrap();
        assert_eq!((plain.row_span, plain.col_span), (1, 1));
        assert!(close(plain.width, 140.0) && close(plain.height, 20.0));

        // 与渲染链同一门控：分组（或树形）激活时不合并，几何退回逐格 1×1
        let mut g = span_table();
        g.set_group_column(Some(0));
        let gated = g.cell_rect(0, 0).unwrap();
        assert_eq!((gated.row_span, gated.col_span), (1, 1), "分组态 span 应失效");
        assert!(close(gated.width, 100.0) && close(gated.height, 20.0));
    }
}
#[cfg(test)]
mod multiline_cell_tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    /// 定宽渲染器：每字符恒 8px（与字号无关），让换行/截断断言完全确定。
    struct FixedRender;
    impl Render for FixedRender {
        fn draw_shape(&mut self, _shape: Shape) {}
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

    /// 列宽 100 ⇒ 可用宽 = 100 - 10 - 10 = 80px ⇒ 每行至多 10 个字符。
    fn fixture() -> (Table, TableColumn) {
        let t = Table::new(0.0, 0.0, 400.0, 300.0);
        (t, TableColumn::new("d", "D", 100.0))
    }

    /// ① 未声明 `max-lines`：仍是一个 `display`，且**只画首个 `\n` 段**（渲染层位图高度现已按
    /// 实际行数算，整串含 `\n` 交下去会把后几段真的画出来、越过行带压到下一行），
    /// 被藏的后段由 `truncated` 交给悬停浮层。
    #[test]
    fn undelcared_max_lines_keeps_single_line() {
        let r = FixedRender;
        let (t, col) = fixture();
        assert_eq!(t.max_lines, 0, "默认必须为 0");
        let geo = t.cell_text_geometry_of(&r, "aa\nbb", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.lines.len(), 1, "未开多行 ⇒ 仍单行绘制");
        assert_eq!(geo.display, "aa\u{2026}", "只画首段，并标出后面还有内容");
        assert_eq!(geo.cell_text, "aa", "划选副本只取看得见的那段");
        assert!(geo.truncated, "被 `\\n` 藏起来的部分算看不全（浮层据此弹出）");
        assert!(close(geo.line_step, 15.6));
        // 垂直落位与旧式逐字相同：y + (row_height - font_size) / 2
        assert!(close(geo.y, (t.row_height - 13.0) / 2.0));
    }

    /// ①b 数据本身没有硬换行时逐字等于旧口径（不补省略号、也不算看不全）。
    #[test]
    fn single_line_without_newline_stays_untouched() {
        let r = FixedRender;
        let (t, col) = fixture();
        let geo = t.cell_text_geometry_of(&r, "hello", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.display, "hello");
        assert_eq!(geo.lines.len(), 1);
        assert!(!geo.truncated, "没超宽也没后段 ⇒ 不算看不全");
    }

    /// ② 声明后按硬换行分段；行高抬到 `max-lines × 行距 + 4`。
    #[test]
    fn max_lines_splits_hard_newlines_and_raises_row_height() {
        let r = FixedRender;
        let (mut t, col) = fixture();
        t.row_height = 30.0;
        t.set_max_lines(2);
        assert!(close(t.row_height, 2.0 * 13.0 * 1.2 + 4.0), "行高要被抬到容得下两行: {}", t.row_height);

        let geo = t.cell_text_geometry_of(&r, "aa\nbb", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.lines, vec!["aa".to_string(), "bb".to_string()]);
        assert!(!geo.truncated, "两行都在上限内且未超宽 ⇒ 不算看不全");
        // 逐行步进 = 行距；第二行比第一行低一个 line_step
        assert!(close(geo.line_step, 15.6));
        // 垂直居中：块高 31.2 < 行高 35.2 ⇒ 上下留白均分
        assert!(close(geo.y, (35.2 - 31.2) / 2.0 + (15.6 - 13.0) / 2.0));
    }

    /// ③ 段数超上限：砍尾，且末行补 `…` 告诉用户「下面还有」。
    #[test]
    fn max_lines_truncates_tail_with_ellipsis() {
        let r = FixedRender;
        let (mut t, col) = fixture();
        t.set_max_lines(2);
        let geo = t.cell_text_geometry_of(&r, "aa\nbb\ncc", &col, 0.0, 0.0, 0.0);
        assert_eq!(geo.lines.len(), 2, "最多画 2 行");
        assert_eq!(geo.lines[1], "bb\u{2026}", "末行要带省略号标出还有内容");
        assert!(geo.truncated, "行数被砍也算看不全（浮层据此弹出）");
    }

    /// ④ 某一段自身超列宽：只截该段（不再把整串当单行截），其余行原样。
    #[test]
    fn max_lines_truncates_each_segment_independently() {
        let r = FixedRender;
        let (mut t, col) = fixture();
        t.set_max_lines(2);
        let geo = t.cell_text_geometry_of(&r, "0123456789abcdef\nok", &col, 0.0, 0.0, 0.0);
        assert!(geo.lines[0].ends_with('\u{2026}'), "超宽那段要自己截: {:?}", geo.lines[0]);
        assert!(geo.lines[0].chars().count() <= 10, "截后不得超可用宽");
        assert_eq!(geo.lines[1], "ok", "没超宽的段不动");
        assert!(geo.truncated);
    }

    /// ⑤ 多行格不参与划选（选区几何仍是单行口径，硬划会与画面错位）。
    #[test]
    fn multiline_cell_is_not_text_selectable() {
        let mut t = Table::new(0.0, 0.0, 400.0, 300.0);
        t.header_height = 20.0;
        t.add_column_fixed("d", "D", 200.0, false, FixedColumn::None, vec![]);
        t.set_data(vec!["aa\nbb".to_string()]);
        // 未开多行：仍可划选（旧口径）
        assert!(t.text_cell_at(20.0, 30.0).is_some(), "单行格应可划选");
        t.set_max_lines(2);
        assert!(t.text_cell_at(20.0, 30.0).is_none(), "多行格暂不参与划选");
    }

    /// 列级表头配色：`with_header_colors` 落位 + 缺省 None（缺省时渲染回退表级/主题，零回归）。
    /// DSL `Column { header-text-color / header-bg-color }` 经 widget_trait 解析落到这两个字段。
    #[test]
    fn column_header_colors_default_none_and_builder_applies() {
        let plain = TableColumn::new("a", "甲", 100.0);
        assert!(plain.header_text_color.is_none(), "缺省列不得带表头文本色（回退表级配置）");
        assert!(plain.header_bg_color.is_none(), "缺省列不得带表头背景色（回退表级配置）");

        let styled = TableColumn::new("b", "乙", 100.0)
            .with_header_colors(Some("#ff0000".into()), Some("gradient:...".into()));
        assert_eq!(styled.header_text_color.as_deref(), Some("#ff0000"));
        assert!(styled.header_bg_color.is_some());
    }

    /// 「跟随表级」的默认值语义：`inherit` / `auto` / `default` / 空白串在构建期即归一为 `None`，
    /// 渲染层据此回退表级配置——列级不会因为写了个关键字（或复制来的残留值）把表级色打掉。
    #[test]
    fn column_header_colors_inherit_keywords_fall_back_to_table_level() {
        for kw in ["inherit", "INHERIT", "auto", "default", "  ", ""] {
            let col = TableColumn::new("c", "丙", 80.0)
                .with_header_colors(Some(kw.into()), Some(kw.into()));
            assert!(
                col.header_text_color.is_none(),
                "`{kw}` 应归一为 None（跟随表级），实得 {:?}",
                col.header_text_color
            );
            assert!(
                col.header_bg_color.is_none(),
                "`{kw}` 应归一为 None（跟随表级），实得 {:?}",
                col.header_bg_color
            );
        }

        // 非法颜色串不归一（字段保留原样），渲染层靠「解析成功才覆盖」回退表级——
        // 此处钉住解析判定本身：非法串解析不出样式 ⇒ 渲染必走表级分支。
        let bad = TableColumn::new("d", "丁", 80.0)
            .with_header_colors(Some("not-a-color".into()), Some("not-a-color".into()));
        assert!(
            crate::ui::gradient_util::parse_color_style(bad.header_text_color.as_deref().unwrap()).is_none(),
            "非法串不应解析出样式——渲染层据此回退表级而非主题色"
        );
    }
}
