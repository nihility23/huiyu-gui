#[cfg(test)]
mod tests {
    use super::*;

    /// 串行：阶段是进程级单槽，并行用例会互相覆盖读数。
    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn phase_strings_are_the_log_contract() {
        assert_eq!(StallPhase::Idle.as_str(), "idle");
        assert_eq!(StallPhase::EventDispatch.as_str(), "event-dispatch");
        assert_eq!(StallPhase::ResizeRebuild.as_str(), "resize-rebuild");
        assert_eq!(StallPhase::FullDraw.as_str(), "full-draw");
        assert_eq!(StallPhase::IncrementalRender.as_str(), "incremental-render");
        assert_eq!(StallPhase::Present.as_str(), "present");
        assert!(StallPhase::FullDraw.is_render());
        assert!(StallPhase::IncrementalRender.is_render());
        assert!(!StallPhase::EventDispatch.is_render(), "非渲染档不得走渲染阈值");
    }

    /// 同阶段重复打标不重置计时；换阶段才重开；guard 在 drop 时恢复上一档。
    #[test]
    fn enter_restores_the_previous_phase_and_same_phase_keeps_the_clock() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        note_main_phase(StallPhase::Idle);

        {
            let _outer = enter(StallPhase::EventDispatch);
            let (p, _) = main_phase_snapshot();
            assert_eq!(p, StallPhase::EventDispatch);

            let before = main_phase_snapshot().1;
            std::thread::sleep(std::time::Duration::from_millis(2));
            note_main_phase(StallPhase::EventDispatch);
            assert!(
                main_phase_snapshot().1 >= before,
                "同阶段重复打标不得把停留时长清零，否则永远读不出「停了多久」"
            );

            {
                let _inner = enter(StallPhase::FullDraw);
                assert_eq!(main_phase_snapshot().0, StallPhase::FullDraw);
            }
            assert_eq!(
                main_phase_snapshot().0,
                StallPhase::EventDispatch,
                "内层 guard 退出必须回到外层阶段，而不是一步跳回 idle"
            );
        }
        assert_eq!(main_phase_snapshot().0, StallPhase::Idle, "外层退出才回到空闲");
        let line = describe_main_phase();
        assert!(line.starts_with("main=idle;main_held="), "日志契约：{line}");
    }

    /// 取证钩子：只在 `IncrementalRender` 档被消费，且一次性。
    #[test]
    fn render_hang_is_consumed_once_and_only_in_the_incremental_phase() {
        let _g = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        note_main_phase(StallPhase::EventDispatch);
        request_render_hang(7);
        assert_eq!(
            take_render_hang_ms(),
            0,
            "非增量渲染档不得消费取证忙等（否则会落在泵侧调用上，验不到渲染那一臂）"
        );
        let _p = enter(StallPhase::IncrementalRender);
        let expected = if cfg!(debug_assertions) { 7 } else { 0 };
        assert_eq!(take_render_hang_ms(), expected, "渲染档应取走一次性忙等");
        assert_eq!(take_render_hang_ms(), 0, "一次性：取走即清零");
    }
}
