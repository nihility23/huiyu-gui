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
//! - 本模块只**报警**、不**自愈**：合作式取消属 advice §37 建议 3。该建议已在 **M79** 落地
//!   （可唤醒的 `CancelToken` + 每轮 `select!`），因此判死时**默认**顺手取消各视图在途回调
//!   （把「卡死待重启」降级成「视图恢复可点」）；`HYGUI_CB_CANCEL_ON_STALL=0` 回到旧的「只报警」。
//!   同步死循环仍是边界：那类停摆下泵心跳也停，取消分支压根没机会被 poll。
//! - 只读一个原子计数 + 短暂锁 `STATE`；`STATE` 铁律「不跨 await 持锁」⇒ 无新增死锁面、无 ABBA。
//!
//! ## M82 · 应用层钩子（H1/H2）
//!
//! 判死与 abort 两条路都发生在本线程上——回调全死时，这里往往是**唯一**还能执行的上下文。
//! 故顺序固定为：
//! 1. 尽力取消（M79，见上）；
//! 2. 取结构化快照（[`callback_pump::stalled_heads`]）+ dump + 落盘工件；
//! 3. 发 `kind=deadlock` 的 [`StallEvent`](crate::app::stall_hook::StallEvent)；
//! 4. 若命中 `HYGUI_CB_WATCHDOG_ABORT`：先发 `kind=aborted`，再跑 abort 前钩子
//!    （硬预算缺省 500ms，`HYGUI_CB_PRE_ABORT_MS`），最后 `std::process::abort()`。
//!
//! 钩子就地在**本线程**执行（判据要求 abort 前返回），所以它们不得取 `STATE` / 窗口锁——
//! 否则看门狗自己成为下一个停摆点。约束与降级策略详见 `stall_hook` 模块头。
//! 未注册钩子时判死路径只多一次空槽读，常态（不判死）完全不碰（H3）。

pub(crate) use imp::ensure_started;

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::sync::Once;
    use std::time::Duration;

    use once_cell::sync::Lazy;

    use crate::app::callback_pump;
    use crate::app::main_phase;
    use crate::app::stall_hook::{self, StallEvent, StallKind, StallView};

    /// 采样间隔（ms，M84·L3）：`HYGUI_CB_SAMPLE_MS` 可调，下限 50——再小就只是把看门狗自己也
    /// 变成一条高频线程，而心跳本身的粒度受限于泵消息（33ms `LoadingTick`）。缺省不动（500）。
    static SAMPLE_MS: Lazy<u64> = Lazy::new(|| {
        std::env::var("HYGUI_CB_SAMPLE_MS")
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .map(|ms| ms.max(50))
            .unwrap_or(500)
    });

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

    /// 渲染档专用判死阈值（M84·L4）：`HYGUI_RENDER_DEADLOCK_MS`，缺省沿用 [`DEADLOCK_MS`]。
    ///
    /// 为何要分开：回调与渲染的「正常耗时」不是一个量级——全量光栅 + 提交在高分屏上几十毫秒
    /// 起步，而回调卡死看的是「一条用户代码一直不回来」。共用一个值时，要么渲染档频繁误报，
    /// 要么回调档迟迟不报。**只**作用于 `main=resize-rebuild/full-draw/incremental-render/present`。
    static RENDER_DEADLOCK_MS: Lazy<u128> = Lazy::new(|| {
        std::env::var("HYGUI_RENDER_DEADLOCK_MS")
            .ok()
            .and_then(|s| s.trim().parse::<u128>().ok())
            .filter(|ms| *ms > 0)
            .unwrap_or(*DEADLOCK_MS)
    });

    /// `HYGUI_CB_CANCEL_ON_STALL=0`：判死时**不**取消各视图在途回调，退回 M79 之前的「只报警」。
    ///
    /// M79 之后的缺省是 **true**：令牌已经能唤醒 parked 的任务，取消才真正有效；旧缺省 false 是
    /// 因为「置位但无唤醒」时那个动作形同虚设，留着徒增风险。设 `0` 仅用于对照取证（验证
    /// 「不取消就只能重启」）。
    static CANCEL_ON_STALL: Lazy<bool> = Lazy::new(|| {
        std::env::var("HYGUI_CB_CANCEL_ON_STALL")
            .ok()
            .map(|v| {
                let v = v.trim();
                !v.is_empty() && v != "0"
            })
            .unwrap_or(true)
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
            "cb-watchdog started: sample_ms={} deadlock_ms={} render_deadlock_ms={} abort_ms={} cancel_on_stall={}",
            *SAMPLE_MS,
            *DEADLOCK_MS,
            *RENDER_DEADLOCK_MS,
            *ABORT_MS,
            *CANCEL_ON_STALL
        );
        let mut last_beat = callback_pump::heartbeat();
        // 心跳「最后一次推进」以来的累计静止时长（ms），按采样累加。
        let mut idle_ms: u128 = 0;
        // 告警冷却剩余时长（ms）：报告后要再静默这么久才允许复报。
        let mut cooldown_ms: u128 = 0;
        loop {
            std::thread::sleep(Duration::from_millis(*SAMPLE_MS));
            let now_beat = callback_pump::heartbeat();
            if now_beat != last_beat {
                // 泵仍在推进 ⇒ 存活，重置静止计时（冷却继续递减，见下）。
                last_beat = now_beat;
                idle_ms = 0;
            } else {
                idle_ms = idle_ms.saturating_add(*SAMPLE_MS as u128);
            }
            cooldown_ms = cooldown_ms.saturating_sub(*SAMPLE_MS as u128);

            // M84·L1/L4：主线程此刻在干什么、停了多久。两个原子读，不取任何锁。
            let (main, main_held) = main_phase::main_phase_snapshot();
            let threshold_ms = if main.is_render() { *RENDER_DEADLOCK_MS } else { *DEADLOCK_MS };
            // ① 泵/UI 线程整体死（心跳不推进）。
            let stalled = callback_pump::beat_is_stale(last_beat, now_beat, idle_ms, threshold_ms);
            // ② 主线程卡在渲染档：心跳仍推进（泵没事、回调照跑），但画面不再更新。
            //    D2 的可取证形态——旧版本对这一格完全盲：心跳活着就不告警。
            let render_stall = main.is_render() && main_held >= *RENDER_DEADLOCK_MS;
            if cooldown_ms > 0 || !(stalled || render_stall) {
                continue;
            }
            // 读数口径：泵死用「心跳静止多久」，渲染停摆用「主线程在这一档停了多久」。
            let held = if stalled { idle_ms } else { main_held };
            let abort_now = *ABORT_MS > 0 && held >= *ABORT_MS;
                // M83·K1：先取**取消前**的快照，再决定打谁。顺序不能反——置位后任务会在下一个
                // poll 里退出、探针被回收，之后再也分不出「谁是真卡死的那一个」。
                let heads = callback_pump::stalled_heads();
                // M79·G5 → M83·K1：定点取消真停摆者（`phase=in-callback` 且 held 最长），
                // 未命中（卡点在框架侧）才回退全量。缺省开，`HYGUI_CB_CANCEL_ON_STALL=0` 退回
                // 「只报警」。对同步死循环仍无效——那类停摆靠 `ABORT_MS` 或外部重启。
                let cancelled = if *CANCEL_ON_STALL || abort_now {
                    callback_pump::cancel_stalled_best_effort(&heads)
                } else {
                    0
                };
                let dump = callback_pump::stalled_dump();
                let views: Vec<StallView> = heads.into_iter().map(StallView::from_row).collect();
                // M84·L2：主线程读数一并进 dump ⇒ 日志、工件、钩子事件三处是**同一份**文本。
                let main_line = main_phase::describe_main_phase();
                let dump = format!("{main_line}\n{dump}");
                // 措辞分级（M84·L2）：一个回调都没取消 + 主线程停在渲染档 ⇒ 该报「渲染停摆」。
                // 两者都报成「回调停摆」会让排查方向整体跑偏（去翻回调、而实际在光栅）。
                let what =
                    if cancelled == 0 && main.is_render() { "渲染停摆" } else { "回调/泵停摆" };
                let why = if stalled {
                    format!("泵/UI 线程心跳已静止 {held}ms（≥阈值 {threshold_ms}ms）")
                } else {
                    format!(
                        "主线程停在 {} 已 {held}ms（≥渲染阈值 {}ms），心跳仍在推进",
                        main.as_str(),
                        *RENDER_DEADLOCK_MS
                    )
                };
                // P1c：报警落盘，保证线索不依赖「有没有人订阅 tracing」。
                let artifact =
                    write_artifact(held, threshold_ms, &main_line, last_beat, cancelled, &dump);
                tracing::error!(
                    "callback.deadlock: {what}：{why}。界面大概率整体卡死/不再刷新。\n\
                     主线程：{main_line}\n\
                     已取消 {cancelled} 个视图的在途回调（`perf|callback.cancel` 会逐视图报读数；\
                     对同步死循环无效）。工件：{}\n\
                     现场探针：{}",
                    artifact.as_deref().unwrap_or("<落盘失败>"),
                    dump
                );
                // M82·H1：应用层钩子。未注册时这里只有一次空槽读。
                // 事件里的 `views`/`dump` 与上面日志、工件是同一份读数（判据 ①「逐字一致」）。
                stall_hook::emit(&StallEvent {
                    kind: StallKind::Deadlock,
                    idle_ms: held,
                    threshold_ms,
                    cancelled_views: cancelled,
                    beat: last_beat,
                    views: views.clone(),
                    dump: dump.clone(),
                    artifact: artifact.clone(),
                });
                // 冷却到「阈值」量级再允许复报，避免持续死时刷屏。
                cooldown_ms = threshold_ms;

                // P2a：opt-in 快速失败——把「卡死」变成「崩溃」，交给外部守护/收集重启。
                if abort_now {
                    tracing::error!(
                        "callback.deadlock: {what} 持续 {held}ms ≥ 自愈阈值 {}ms，按 HYGUI_CB_WATCHDOG_ABORT 主动 abort",
                        *ABORT_MS
                    );
                    // M82·H1/H2：先发 `aborted` 事件，再跑 abort 前钩子（硬预算），最后才退出。
                    stall_hook::emit(&StallEvent {
                        kind: StallKind::Aborted,
                        idle_ms: held,
                        threshold_ms,
                        cancelled_views: cancelled,
                        beat: last_beat,
                        views,
                        dump,
                        artifact,
                    });
                    stall_hook::run_pre_abort();
                    std::process::abort();
                }
        }
    }

    /// 把一次判死现场写到 `%TEMP%/huiyu-cb-deadlock-<pid>.txt`（P1c），返回路径便于回填日志。
    ///
    /// 为什么落盘而不只 tracing：GUI 应用常没有日志订阅者（tracing 无订阅者 = 静默），
    /// 报警必须有一条不依赖日志器的旁路。写失败返回 `None`，绝不因落盘失败影响报警本身。
    ///
    /// M84·L2：头部单列一行 `main=`，使「事后只拿到文件的人」不依赖下方 dump 也能一眼区分
    /// 回调停摆与渲染停摆。
    fn write_artifact(
        held_ms: u128,
        threshold_ms: u128,
        main_line: &str,
        beat: u64,
        cancelled: usize,
        dump: &str,
    ) -> Option<String> {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let body = format!(
            "huiyu-gui callback deadlock dump\nunix_secs={ts}\npid={}\nheartbeat={beat}\nheld_ms={held_ms}\nthreshold_ms={threshold_ms}\n{main_line}\ncancelled_views={cancelled}\n\n{dump}\n",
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
