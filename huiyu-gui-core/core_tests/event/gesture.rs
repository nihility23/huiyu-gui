#[cfg(test)]
mod tests {
    use super::*;

    fn tap(id: u64, x: f32, y: f32, t: u64) -> TouchStamp {
        TouchStamp::new(id, x, y, t)
    }

    #[test]
    fn single_tap_emits_tap() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        let e = g.on_up(tap(1, 100.0, 100.0, 100)).unwrap();
        assert_eq!(e.event_type, EventType::Tap);
        assert_eq!(e.widget_id, 7);
        assert_eq!(g.phase(), Phase::Idle);
    }

    #[test]
    fn double_tap_within_window_emits_double_tap() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        assert_eq!(g.on_up(tap(1, 100.0, 100.0, 50)).unwrap().event_type, EventType::Tap);
        g.on_down(tap(1, 100.0, 100.0, 100), 7);
        assert_eq!(g.on_up(tap(1, 100.0, 100.0, 150)).unwrap().event_type, EventType::DoubleTap);
    }

    #[test]
    fn long_press_fires_once_and_suppresses_tap() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        let e = g.on_move(tap(1, 100.0, 100.0, 600));
        assert!(matches!(e, Some(ref ev) if ev.event_type == EventType::LongPress));
        // 后续移动不再重复触发
        assert!(g.on_move(tap(1, 100.0, 100.0, 700)).is_none());
        // 长按后抬起不再发 tap
        assert!(g.on_up(tap(1, 100.0, 100.0, 750)).is_none());
    }

    #[test]
    fn pan_over_threshold_cancels_long_press_and_emits_pan() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        // 越过阈值：进 Panning，即使时间够长也不发 LongPress
        let e = g.on_move(tap(1, 130.0, 100.0, 600)).unwrap();
        assert_eq!(e.event_type, EventType::Pan);
        assert_eq!(g.phase(), Phase::Panning);
        // 再等更久也不出长按
        assert!(g.on_move(tap(1, 131.0, 100.0, 1000)).map(|e| e.event_type == EventType::LongPress) != Some(true));
    }

    #[test]
    fn swipe_direction_is_major_axis() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_move(tap(1, 160.0, 100.0, 50));
        let e = g.on_up(tap(1, 200.0, 105.0, 100)).unwrap();
        assert_eq!(e.event_type, EventType::Swipe);
        assert_eq!(e.value, Some(huiyu_gui_common::Value::String("right".to_string())));
    }

    #[test]
    fn pinch_scale_is_monotonic_and_resets_on_release() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_second_down(tap(2, 200.0, 100.0, 10));
        assert_eq!(g.phase(), Phase::Multi);
        let e1 = g.on_multi_move(tap(2, 300.0, 100.0, 20)).unwrap();
        assert_eq!(e1.event_type, EventType::Pinch);
        assert!(g.last_scale() > 1.0, "距离变大 scale 应 > 1");
        let before = g.last_scale();
        let e2 = g.on_multi_move(tap(2, 400.0, 100.0, 30)).unwrap();
        assert_eq!(e2.event_type, EventType::Pinch);
        assert!(g.last_scale() >= before, "scale 单调不减");
        // 抬起复位：last_scale 归 1.0，不残留
        g.on_up(tap(2, 400.0, 100.0, 40));
        assert_eq!(g.last_scale(), 1.0);
    }

    #[test]
    fn two_finger_to_one_downgrades_to_pan() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_second_down(tap(2, 200.0, 100.0, 10));
        let e = g.on_up(tap(1, 100.0, 100.0, 20)).unwrap();
        assert_eq!(e.event_type, EventType::Pan, "两指→一指降级 Pan");
        assert_eq!(g.phase(), Phase::Panning);
    }

    #[test]
    fn cancel_resets_every_phase() {
        let mut g = GestureRecognizer::new();
        g.on_down(tap(1, 100.0, 100.0, 0), 7);
        g.on_move(tap(1, 130.0, 100.0, 50));
        g.on_cancel();
        assert_eq!(g.phase(), Phase::Idle);
        assert!(g.on_move(tap(1, 140.0, 100.0, 60)).is_none());
    }
}
