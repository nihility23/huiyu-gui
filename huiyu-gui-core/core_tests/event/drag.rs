#[cfg(test)]
mod tests {
    use super::*;

    /// 事件时序：慢点（位移未越阈值）不进入拖拽，抬起视作点击（无 DnD 事件）。
    #[test]
    fn slow_click_does_not_start_drag() {
        let mut c = DragCoordinator::new();
        c.on_press(100.0, 100.0, 7);
        assert!(c.is_pending());
        // 移动 3px（< 阈值）不触发
        assert!(c.on_move(102.0, 101.0).is_none());
        assert!(c.is_pending());
        // 抬起：非 Active → None（普通点击）
        assert!(c.on_release(102.0, 101.0, false).is_none());
        assert_eq!(c.phase(), DragPhase::Idle);
    }

    /// 快拖：DragStart → DragOver×N → Drop（命中落点抬起），并复位。
    #[test]
    fn fast_drag_emits_start_over_drop() {
        let mut c = DragCoordinator::new();
        c.on_press(100.0, 100.0, 7);
        let e1 = c.on_move(120.0, 100.0).unwrap();
        assert_eq!(e1.event_type, EventType::DragStart);
        assert_eq!(e1.widget_id, 7);
        assert!(c.is_active());
        assert_eq!(c.on_move(140.0, 150.0).unwrap().event_type, EventType::DragOver);
        assert_eq!(c.on_move(160.0, 200.0).unwrap().event_type, EventType::DragOver);
        let e4 = c.on_release(160.0, 200.0, true).unwrap();
        assert_eq!(e4.event_type, EventType::Drop);
        assert_eq!(c.phase(), DragPhase::Idle);
    }

    /// 未命中落点抬起 → DragEnd。
    #[test]
    fn drag_release_without_target_emits_dragend() {
        let mut c = DragCoordinator::new();
        c.on_press(0.0, 0.0, 1);
        assert_eq!(c.on_move(50.0, 0.0).unwrap().event_type, EventType::DragStart);
        let e = c.on_release(50.0, 0.0, false).unwrap();
        assert_eq!(e.event_type, EventType::DragEnd);
        assert_eq!(c.phase(), DragPhase::Idle);
    }

    /// 拖拽中取消 → DragEnd 并复位，复位后移动不再产事件。
    #[test]
    fn cancel_mid_drag_emits_dragend_and_resets() {
        let mut c = DragCoordinator::new();
        c.on_press(10.0, 10.0, 5);
        c.on_move(80.0, 10.0); // → Active
        assert!(c.is_active());
        let e = c.on_cancel().unwrap();
        assert_eq!(e.event_type, EventType::DragEnd);
        assert_eq!(c.phase(), DragPhase::Idle);
        assert!(c.on_move(90.0, 90.0).is_none());
    }

    /// 空闲态的移动 / 抬起 / 取消均为 no-op。
    #[test]
    fn idle_move_and_release_are_noop() {
        let mut c = DragCoordinator::new();
        assert!(c.on_move(10.0, 10.0).is_none());
        assert!(c.on_release(10.0, 10.0, true).is_none());
        assert!(c.on_cancel().is_none());
    }

    /// 阈值边界：恰好等于阈值不起拖（严格大于才起拖）。
    #[test]
    fn threshold_boundary_exact_is_not_drag() {
        let mut c = DragCoordinator::new();
        c.on_press(0.0, 0.0, 3);
        assert!(c.on_move(4.0, 0.0).is_none());
        assert!(c.is_pending());
        assert_eq!(c.on_move(4.1, 0.0).unwrap().event_type, EventType::DragStart);
    }

    /// 载荷透传：按下时记录的行索引 / 数据随后续事件带出。
    #[test]
    fn item_payload_propagates_to_events() {
        let mut c = DragCoordinator::new();
        c.on_press_with_item(0.0, 0.0, 9, Some(2), Some("row-2".to_string()));
        let e = c.on_move(100.0, 0.0).unwrap();
        assert_eq!(e.item_index, Some(2));
        assert_eq!(e.item_data.as_deref(), Some("row-2"));
    }

    /// DSL `@drag*` 名经 from_str 映射到事件族。
    #[test]
    fn from_str_maps_drag_family() {
        assert_eq!(EventType::from_dsl("dragstart"), Some(EventType::DragStart));
        assert_eq!(EventType::from_dsl("dragover"), Some(EventType::DragOver));
        assert_eq!(EventType::from_dsl("drop"), Some(EventType::Drop));
        assert_eq!(EventType::from_dsl("dragend"), Some(EventType::DragEnd));
    }
}
