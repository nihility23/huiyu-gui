/// **日历控件的清除能力（`clearable`）**：opt-in、头部 × 只在有选中日期时出现，
/// 命中走 `HIT_CLEAR` 哨兵（与翻月的 0/32 同机制），清除后必须经 `take_pending_change`
/// 冒泡一次空值 @change——否则界面清空了而绑定与业务侧毫无察觉。
#[cfg(test)]
mod tests {
    use super::*;

    const CAL_W: f32 = 320.0;
    const CAL_H: f32 = 300.0;
    const HEADER_H: f32 = 28.0;

    /// 头部 × 的中心（与 `clear_rect` 同源：位「下一月」按钮带左侧 4px，边长 16）
    fn clear_center() -> (f32, f32) {
        let cell_width = CAL_W / 7.0;
        let x = CAL_W - cell_width - 4.0 - 16.0;
        (x + 8.0, (HEADER_H - 16.0) / 2.0 + 8.0)
    }

    /// 「下一月」按钮带中心（用于确认 × 不抢占翻月命中）
    fn next_center() -> (f32, f32) {
        let cell_width = CAL_W / 7.0;
        (CAL_W - cell_width / 2.0, HEADER_H / 2.0)
    }

    /// 已选中 2026-09-29 的日历
    fn calendar() -> Calendar {
        let mut c = Calendar::new(0.0, 0.0, CAL_W, CAL_H);
        c.year = 2026;
        c.month = 9;
        c.selected_day = Some(29);
        c
    }

    /// 默认关闭：该点仍只是头部空白区，不产生任何清除副作用。
    #[test]
    fn clearable_off_leaves_header_untouched() {
        let mut c = calendar();
        assert!(!c.clearable, "clearable 应为 opt-in");
        let (mx, my) = clear_center();
        assert!(!c.is_clear_button_clicked(mx, my));
        assert!(c.hit_test(mx, my).is_none(), "未开启清除时该点应仍是头部空白区");
        assert!(c.handle_click(mx, my).is_none());
        assert_eq!(c.selected_day, Some(29), "不应误清");
        assert_eq!(c.take_pending_change(), None);
    }

    /// × 命中走哨兵 33，且不抢占 prev/next 两带的既有命中（0 / 32）。
    #[test]
    fn clear_button_uses_sentinel_and_does_not_steal_month_nav() {
        let mut c = calendar();
        c.clearable = true;
        let (mx, my) = clear_center();
        assert_eq!(c.hit_test(mx, my), Some((2026, 9, HIT_CLEAR)), "× 应命中清除哨兵");
        let (nx, ny) = next_center();
        assert_eq!(c.hit_test(nx, ny), Some((2026, 9, HIT_NEXT_MONTH)), "下一月带不应被抢占");
        assert_eq!(c.hit_test(10.0, 14.0), Some((2026, 9, 0)), "上一月带不应被抢占");
    }

    /// 点 × 后：选中清空、月份不动，并恰好好冒泡一次空值 @change（pending 为一次性）。
    #[test]
    fn clicking_clear_empties_selection_and_bubbles_once() {
        let mut c = calendar();
        c.clearable = true;
        let (mx, my) = clear_center();
        assert!(c.handle_click(mx, my).is_none(), "清除不是选中，不应返回日期元组");
        assert_eq!(c.selected_day, None);
        assert_eq!((c.year, c.month), (2026, 9), "清除不应顺带翻月");
        assert!(c.get_selected_date().is_none());
        assert_eq!(c.take_pending_change(), Some(String::new()), "应冒泡一次空值 @change");
        assert_eq!(c.take_pending_change(), None, "pending 为一次性，不得重复派发");
    }

    /// 无选中值时不给清除入口（避免点空白处误触发一次空 @change）。
    #[test]
    fn no_clear_entry_without_selection() {
        let mut c = calendar();
        c.clearable = true;
        c.selected_day = None;
        let (mx, my) = clear_center();
        assert!(!c.is_clear_button_clicked(mx, my), "无选中值时不应出现清除入口");
        assert!(c.handle_click(mx, my).is_none());
        assert_eq!(c.take_pending_change(), None);
    }

    /// 正常选中不走 pending 通道；程序化 `clear()` 也不补发事件（否则会形同回调重入）。
    #[test]
    fn normal_selection_and_programmatic_clear_are_not_pendings() {
        let mut c = calendar();
        c.clearable = true;
        c.select_day(15);
        assert_eq!(c.get_selected_date(), Some((2026, 9, 15)));
        assert_eq!(c.take_pending_change(), None, "选中不经 pending 通道");
        c.clear();
        assert!(c.selected_day.is_none());
        assert_eq!((c.year, c.month), (2026, 9), "clear() 只清值不翻月");
        assert_eq!(c.take_pending_change(), None, "程序化 clear() 不应补发 @change");
    }

    /// 翻月本就清空选中（既有语义），但不算用户清除，不应误发空值 @change。
    #[test]
    fn month_nav_still_drops_selection_without_clear_pending() {
        let mut c = calendar();
        c.clearable = true;
        let (nx, ny) = next_center();
        assert!(c.handle_click(nx, ny).is_none());
        assert_eq!((c.year, c.month), (2026, 10));
        assert_eq!(c.selected_day, None, "翻月本就清空选中");
        assert_eq!(c.take_pending_change(), None, "翻月不算用户清除");
    }

    /// DSL 静态写法经工厂臂落字段，`{{}}` 绑定与设计器实时编辑走手写的 `Widget::set_attr`。
    #[test]
    fn dsl_clearable_reaches_field_via_factory_and_set_attr() {
        use huiyu_gui_ui::tree::tokenizer::parse_layout;

        let src = r#"Calendar { clearable: true width: 320px height: 300px year: 2026 month: 9 selected-day: 29 }"#;
        let comps = parse_layout(src);
        let layouts = huiyu_gui_ui::tree::locate::locate(&comps);
        let ptr = crate::component::widget::widget_trait::create_widget(&comps[0], &layouts[0], 1.0)
            .expect("Calendar 应创建成功");
        {
            let guard = ptr.lock().unwrap();
            let c = guard.as_any().downcast_ref::<Calendar>().unwrap();
            assert!(c.clearable, "`clearable: true` 应经工厂臂落字段");
            assert_eq!(c.selected_day, Some(29));
        }

        let plain = parse_layout(r#"Calendar { width: 320px height: 300px }"#);
        let plain_layouts = huiyu_gui_ui::tree::locate::locate(&plain);
        let pptr = crate::component::widget::widget_trait::create_widget(&plain[0], &plain_layouts[0], 1.0)
            .expect("Calendar 应创建成功");
        let mut guard = pptr.lock().unwrap();
        assert!(
            !guard.as_any().downcast_ref::<Calendar>().unwrap().clearable,
            "未写 clearable 时应默认关闭"
        );
        guard.set_attr("clearable", "true");
        assert!(guard.as_any().downcast_ref::<Calendar>().unwrap().clearable, "set_attr 应能开启清除能力");
        guard.set_attr("clearable", "false");
        assert!(!guard.as_any().downcast_ref::<Calendar>().unwrap().clearable);
    }
}
