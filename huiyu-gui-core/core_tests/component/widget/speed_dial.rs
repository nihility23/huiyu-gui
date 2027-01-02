#[cfg(test)]
mod tests {
    use super::*;

    // 内容坐标：FAB 位于 (100,100)、宽高 56 → 圆心 (128,128)、触发半径 28。
    fn dial_with_items() -> SpeedDial {
        let mut d = SpeedDial::new(100.0, 100.0, 56.0);
        d.set_items(vec![
            SpeedDialItem::new("a").with_click_handler("on_a"),
            SpeedDialItem::new("b"),
        ]);
        d
    }

    /// 轻点触发器：按下登记待判定态进入 StartDrag，释放（未越过阈值）判定为纯点击 → 展开。
    #[test]
    fn tap_trigger_expands() {
        let mut d = dial_with_items();
        let a = d.handle_press(128.0, 128.0, 1);
        assert!(matches!(a, SpeedDialPressAction::StartDrag));
        assert!(d.drag_pending && !d.is_dragging);
        assert!(!d.is_open);
        let r = d.release_toggle(1);
        assert!(matches!(r, SpeedDialPressAction::Expand(_)));
        assert!(d.is_open);
        assert!(!d.drag_pending && !d.is_dragging);
    }

    /// 越过阈值：拖动平移 FAB 本体（位置 = 按下原点 + 位移），且拖动不触发展开。
    #[test]
    fn drag_moves_fab() {
        let mut d = dial_with_items();
        let _ = d.handle_press(128.0, 128.0, 1);
        // 向右移动 20px（> DRAG_THRESHOLD=4）
        assert!(d.handle_drag(148.0, 128.0));
        assert!(d.is_dragging && !d.drag_pending);
        assert!((d.x - 120.0).abs() < 0.01); // 100 + 20
        assert!((d.y - 100.0).abs() < 0.01);
        assert!(!d.is_open);
    }

    /// 未越过阈值的微小移动仍视为轻点候选：handle_drag 返回 false，释放后正常展开。
    #[test]
    fn below_threshold_still_taps() {
        let mut d = dial_with_items();
        let _ = d.handle_press(128.0, 128.0, 1);
        assert!(!d.handle_drag(130.0, 128.0)); // 位移 2 < 4
        assert!(d.drag_pending && !d.is_dragging);
        let r = d.release_toggle(1);
        assert!(matches!(r, SpeedDialPressAction::Expand(_)));
    }

    /// end_drag 复位手势态并把 FAB 夹回窗口可视范围（width=56 → max_x = 800-56 = 744）。
    #[test]
    fn end_drag_clamps_into_window() {
        let mut d = dial_with_items();
        let _ = d.handle_press(128.0, 128.0, 1);
        assert!(d.handle_drag(128.0 + 5000.0, 128.0)); // 远超窗口
        assert!(d.is_dragging);
        let changed = d.end_drag(800.0, 600.0);
        assert!(changed);
        assert!(!d.is_dragging && !d.drag_pending);
        assert!((d.x - 744.0).abs() < 0.01);
    }

    /// 展开态点选启用子项 → CollapseWith(Some(handler))，并收起菜单。
    #[test]
    fn select_enabled_item_collapses_with_handler() {
        let mut d = dial_with_items();
        d.open();
        let boxes = d.compute_item_boxes();
        let (bx, by, bw, bh) = boxes[0];
        let a = d.handle_press(bx + bw / 2.0, by + bh / 2.0, 1);
        match a {
            SpeedDialPressAction::CollapseWith(Some(h)) => assert_eq!(h, "on_a"),
            _ => panic!("expected CollapseWith(Some(handler))"),
        }
        assert!(!d.is_open);
    }
}
