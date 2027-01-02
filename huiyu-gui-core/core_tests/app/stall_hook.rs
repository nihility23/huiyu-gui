#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering as AtomicOrdering};
    use std::sync::Mutex as StdMutex;

    /// 两个槽都是**进程级单槽**：并行用例会互相覆盖，故本文件内的用例统一串行。
    static TEST_LOCK: StdMutex<()> = StdMutex::new(());

    fn event(kind: StallKind) -> StallEvent {
        StallEvent {
            kind,
            idle_ms: 3_100,
            threshold_ms: 3_000,
            cancelled_views: 2,
            beat: 42,
            views: vec![
                StallView {
                    view_id: 7,
                    handler: "on_click".to_string(),
                    phase: "in-callback",
                    held_ms: 2_900,
                    queued: 3,
                    rounds: 5,
                },
                StallView {
                    view_id: 9,
                    handler: "on_load".to_string(),
                    phase: "wait-view-lock",
                    held_ms: 1_200,
                    queued: 0,
                    rounds: 1,
                },
            ],
            dump: "view=7;phase=in-callback;held=2900ms;handler=on_click;queued=3;rounds=5"
                .to_string(),
            artifact: Some("C:/temp/huiyu-cb-deadlock-1.txt".to_string()),
        }
    }

    /// 判据 ①：钩子收到的现场与日志同源（主视图 = 停留最久的那条），且每次事件各回调一次。
    #[test]
    fn stall_hook_receives_the_exact_snapshot_once_per_event() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        clear_stall_hook();

        // 未注册时 emit 必须安静返回（不 panic、不分配任何回调）。
        emit(&event(StallKind::Deadlock));

        let hits = Arc::new(AtomicUsize::new(0));
        let seen = Arc::new(StdMutex::new(None::<(StallKind, u128, usize, usize, String)>));
        let hits_in = hits.clone();
        let seen_in = seen.clone();
        set_stall_hook(move |ev: &StallEvent| {
            hits_in.fetch_add(1, AtomicOrdering::SeqCst);
            let row = (
                ev.kind,
                ev.primary().map(|v| v.held_ms).unwrap_or(0),
                ev.cancelled_views,
                ev.also_stuck(),
                ev.primary().map(|v| v.handler.clone()).unwrap_or_default(),
            );
            *seen_in.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(row);
        });

        emit(&event(StallKind::Deadlock));
        emit(&event(StallKind::Aborted));

        assert_eq!(hits.load(AtomicOrdering::SeqCst), 2, "每次 emit 一次，不合并两条事件");
        let got = seen
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
            .expect("钩子必须收到事件");
        assert_eq!(got.0, StallKind::Aborted, "最后一次应为 aborted（与看门狗顺序一致）");
        assert_eq!(got.1, 2_900, "主视图取停留最久的，和日志/工件逐字一致");
        assert_eq!(got.2, 2, "cancelled_views 原样传给应用层");
        assert_eq!(got.3, 1, "also_stuck = 除主视图外的条数");
        assert_eq!(got.4, "on_click");

        clear_stall_hook();
        emit(&event(StallKind::Deadlock));
        assert_eq!(hits.load(AtomicOrdering::SeqCst), 2, "注销后不得再回调");
    }

    /// 判据 ②：钩子里的 panic 不得把看门狗线程带走（否则后续报警全停）。
    #[test]
    fn stall_hook_panic_never_escapes_emit() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        clear_stall_hook();
        set_stall_hook(|_| panic!("钩子写坏了"));
        // 不包 catch_unwind：若 emit 没有内部拦截，这一行会让本用例直接失败。
        emit(&event(StallKind::Deadlock));
        clear_stall_hook();
    }

    /// 判据 ③：abort 前钩子在预算内返回、至多执行一次；超预算不等于不执行。
    #[test]
    fn pre_abort_hook_runs_at_most_once_within_budget() {
        let _guard = TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        clear_pre_abort_hook();

        // 未注册：立即返回（不得因为「没有钩子」而等满预算）。
        let start = std::time::Instant::now();
        run_pre_abort_budgeted(1_000);
        assert!(start.elapsed() < std::time::Duration::from_millis(200));

        let runs = Arc::new(AtomicUsize::new(0));
        let counter = runs.clone();
        set_pre_abort_hook(move || {
            counter.fetch_add(1, AtomicOrdering::SeqCst);
        });
        run_pre_abort_budgeted(1_000);
        assert_eq!(runs.load(AtomicOrdering::SeqCst), 1, "钩子必须在 abort 前真的执行到");
        run_pre_abort_budgeted(1_000);
        assert_eq!(runs.load(AtomicOrdering::SeqCst), 1, "单槽 take 后幂等：至多执行一次");

        // 超预算：调用方必须按时拿回控制权（否则 abort 被一个慢钩子拖成永久卡住）。
        let slow_runs = Arc::new(AtomicUsize::new(0));
        let slow = slow_runs.clone();
        set_pre_abort_hook(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            slow.fetch_add(1, AtomicOrdering::SeqCst);
        });
        let start = std::time::Instant::now();
        run_pre_abort_budgeted(40);
        let waited = start.elapsed();
        assert!(
            waited < std::time::Duration::from_millis(250),
            "超预算必须放弃等待，实际等了 {waited:?}"
        );
        // 等孤儿线程跑完再清槽，避免与后续用例串味；顺带证明「不等 ≠ 不执行」。
        std::thread::sleep(std::time::Duration::from_millis(350));
        assert_eq!(slow_runs.load(AtomicOrdering::SeqCst), 1, "超时只是不等它，钩子本身仍会跑完");

        clear_pre_abort_hook();
    }
}
