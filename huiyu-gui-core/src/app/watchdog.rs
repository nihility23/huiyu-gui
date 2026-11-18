//! 回调泵停摆看门狗（advice §37 建议 1，关缺口 1b：「泵/UI 线程整体死」当前完全静默）。
//!
//! ## 为什么必须是一条**独立 OS 线程**而不是定时器
//! 泵内探针重查（[`crate::app::callback_pump`] 的 `probe_stall_tick`）能治「用户停点后免检」，
//! 但它本身跑在泵里——泵整体死（同步死循环 / `block_on` 被打死 / panic 逃逸）时它根本不跑。
//! 唯一能在泵死时还活着的观察者，只有一条**不依附 UI Runtime** 的 OS 线程。
//!
//! ## 心跳为什么可靠
//! [`callback_pump::heartbeat`] 由泵每轮消息自增；native 恒有 33ms `LoadingTick`（与泵同
//! Runtime、由同一 `block_on` 轮询）⇒ 只要泵活着，计数就推进；泵一死，tick 与计数同停。
//! 故「计数静止达阈值」= 泵/UI 线程整体死。
//!
//! ## 边界（如实声明，不假装兜住）
//! - **web**：单线程，同步死循环连浏览器一起冻，本线程无从存在 ⇒ 结构性不可检，
//!   [`ensure_started`] 在 wasm 下为空实现。
//! - 本模块只**报警**、不**自愈**：合作式取消/收割属 advice §37 建议 3，是后续独立一刀（P2）。
//! - 只读一个原子计数 + 短暂锁 `STATE`；`STATE` 铁律「不跨 await 持锁」⇒ 无新增死锁面、无 ABBA。

pub(crate) use imp::ensure_started;

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::sync::Once;
    use std::time::Duration;

    use once_cell::sync::Lazy;

    use crate::app::callback_pump;

    /// 采样间隔（ms）。
    const SAMPLE_MS: u64 = 500;

    static START: Once = Once::new();

    /// 判死阈值读定一次（env `HYGUI_CB_DEADLOCK_MS` 优先，缺省 `stall_callback_ms() × 6`）。
    static DEADLOCK_MS: Lazy<u128> = Lazy::new(|| {
        std::env::var("HYGUI_CB_DEADLOCK_MS")
            .ok()
            .and_then(|s| s.trim().parse::<u128>().ok())
            .filter(|ms| *ms > 0)
            .unwrap_or_else(|| crate::common::perf::stall_callback_ms() * 6)
    });

    /// `HYGUI_CB_WATCHDOG_ABORT=<ms>`：**快速失败自愈**（P2a）。idle 达此值 → 落盘后 abort。
    /// 缺省 0 = 关闭。取值应 ≥ [`DEADLOCK_MS`]（建议约 3×），否则等于「一判死就崩」。
    static ABORT_MS: Lazy<u128> = Lazy::new(|| {
        std::env::var("HYGUI_CB_WATCHDOG_ABORT")
            .ok()
            .and_then(|s| s.trim().parse::<u128>().ok())
            .unwrap_or(0)
    });

    /// `HYGUI_CB_CANCEL_ON_STALL=1`：判死时尽力取消各视图后续积压（P2b，破坏性，默认关）。
    static CANCEL_ON_STALL: Lazy<bool> = Lazy::new(|| {
        std::env::var("HYGUI_CB_CANCEL_ON_STALL")
            .ok()
            .map(|v| {
                let v = v.trim();
                !v.is_empty() && v != "0"
            })
            .unwrap_or(false)
    });

    /// 惰性拉起看门狗线程（首个泵轮调用；`Once` 保证只起一次）。
    ///
    /// 必须在**泵已存活**之后调用（首个 `on_pump_round`）：线程只观察后续心跳，早起无意义。
    pub(crate) fn ensure_started() {
        START.call_once(|| {
            let _ = std::thread::Builder::new()
                .name("huiyu-cb-watchdog".to_string())
                .spawn(watch_loop);
        });
    }

    /// 看门狗线程主体：每 [`SAMPLE_MS`] 采样一次心跳，静止达 [`DEADLOCK_MS`] 即打一条
    /// `callback.deadlock` 并随附当前探针快照，然后进入冷却（避免持续死时刷屏）。
    fn watch_loop() {
        tracing::debug!(
            "cb-watchdog started: deadlock_ms={} abort_ms={} cancel_on_stall={}",
            *DEADLOCK_MS,
            *ABORT_MS,
            *CANCEL_ON_STALL
        );
        let mut last_beat = callback_pump::heartbeat();
        // 心跳「最后一次推进」以来的累计静止时长（ms），按采样累加。
        let mut idle_ms: u128 = 0;
        // 告警冷却剩余时长（ms）：报告后要再静默这么久才允许复报。
        let mut cooldown_ms: u128 = 0;
        loop {
            std::thread::sleep(Duration::from_millis(SAMPLE_MS));
            let now_beat = callback_pump::heartbeat();
            if now_beat != last_beat {
                // 泵仍在推进 ⇒ 存活，重置静止计时与冷却。
                last_beat = now_beat;
                idle_ms = 0;
                cooldown_ms = 0;
                continue;
            }
            idle_ms = idle_ms.saturating_add(SAMPLE_MS as u128);
            cooldown_ms = cooldown_ms.saturating_sub(SAMPLE_MS as u128);
            if cooldown_ms == 0
                && callback_pump::beat_is_stale(last_beat, now_beat, idle_ms, *DEADLOCK_MS)
            {
                let abort_now = *ABORT_MS > 0 && idle_ms >= *ABORT_MS;
                // P2b：尽力取消后续积压（对同步死循环无效，只止损可回头的停摆）。
                // 破坏性动作，默认关；仅显式开启 `HYGUI_CB_CANCEL_ON_STALL` 或即将 abort 时执行。
                let cancelled = if *CANCEL_ON_STALL || abort_now {
                    callback_pump::cancel_all_best_effort()
                } else {
                    0
                };
                let dump = callback_pump::stalled_dump();
                // P1c：报警落盘，保证线索不依赖「有没有人订阅 tracing」。
                let artifact = write_artifact(idle_ms, *DEADLOCK_MS, last_beat, cancelled, &dump);
                tracing::error!(
                    "callback.deadlock: 泵/UI 线程心跳已静止 {idle_ms}ms（≥阈值 {}ms），界面大概率整体卡死。\n\
                     已尽力取消 {cancelled} 个视图的后续积压（对同步死循环无效）。工件：{}\n\
                     现场探针：{}",
                    *DEADLOCK_MS,
                    artifact.as_deref().unwrap_or("<落盘失败>"),
                    dump
                );
                // 冷却到「阈值」量级再允许复报，避免持续死时每 500ms 刷屏。
                cooldown_ms = *DEADLOCK_MS;

                // P2a：opt-in 快速失败——把「卡死」变成「崩溃」，交给外部守护/收集重启。
                if abort_now {
                    tracing::error!(
                        "callback.deadlock: 静止 {idle_ms}ms ≥ 自愈阈值 {}ms，按 HYGUI_CB_WATCHDOG_ABORT 主动 abort",
                        *ABORT_MS
                    );
                    std::process::abort();
                }
            }
        }
    }

    /// 把一次判死现场写到 `%TEMP%/huiyu-cb-deadlock-<pid>.txt`（P1c），返回路径便于回填日志。
    ///
    /// 为什么落盘而不只 tracing：GUI 应用常没有日志订阅者（tracing 无订阅者 = 静默），
    /// 报警必须有一条不依赖日志器的旁路。写失败返回 `None`，绝不因落盘失败影响报警本身。
    fn write_artifact(
        idle_ms: u128,
        threshold_ms: u128,
        beat: u64,
        cancelled: usize,
        dump: &str,
    ) -> Option<String> {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let body = format!(
            "huiyu-gui callback deadlock dump\nunix_secs={ts}\npid={}\nheartbeat={beat}\nidle_ms={idle_ms}\nthreshold_ms={threshold_ms}\ncancelled_views={cancelled}\n\n{dump}\n",
            std::process::id()
        );
        let path = std::env::temp_dir().join(format!("huiyu-cb-deadlock-{}.txt", std::process::id()));
        std::fs::write(&path, body).ok()?;
        Some(path.display().to_string())
    }
}

/// wasm：结构性不可检（单线程，同步死循环连浏览器一起冻），空实现。
#[cfg(target_arch = "wasm32")]
mod imp {
    pub(crate) fn ensure_started() {}
}
