//! CI 硬门槛回放夹具（M72·G5）：把 `HYGUI_CALLBACK_GATE=fail` 变成**可自动连跑**的门禁。
//!
//! ## 为什么需要这一页
//!
//! `fail` 档的第一条 `callback.slow` 就直接 `std::process::exit(2)`（语义见
//! [`huiyu_gui::core::common::perf`] 模块头）。要证明它不是写着好看，必须有一份
//! **无人值守**的用例：进程能不能在「该判死」时退 2、在「不该判死」时退 0。
//!
//! 旧门禁（`scripts/verify_callback_stall.ps1`）靠 UI 自动化点按钮，坐标校准、窗口焦点、
//! 掉帧都会让读数漂；而门禁自己**绝不能**有这种不确定性（一个抖动的门禁最后一定会被人关掉）。
//! 所以这里换成「启动参数 + 帧心跳自发触发」：没有点击、没有坐标、也没有等待时序依赖。
//!
//! ## 两条腿与三道豁免
//!
//! - `--cb-gate-replay=await`：`task::sleep_ms(300)`，期间必然让出 ⇒ `yields > 0` ⇒
//!   [`perf::is_blocking_slow`] 不成立 ⇒ 门禁**必须沉默**（假阳性控制）。
//! - `--cb-gate-replay=burn`：同步忙等 [`INJECT_BURN_MS`]（≫ 16ms 阈值、≪ 3s 停摆阈值）⇒
//!   必进 L1 ⇒ `fail` 档**必须退 2**（真正拦住）。
//! - 豁免腿：预热窗（`HYGUI_CB_GATE_WARMUP_MS`）、名单（`HYGUI_CB_GATE_EXEMPT`）、
//!   一次性（`--cb-gate-once-exempt` ⇒ [`perf::exempt_once`]）都必须「不判死 + 留痕」。
//!
//! ## 判据口径（脚本只读退出码 + 日志）
//!
//! 注入的忙等写在 `on_tick` 里，因此被点名的是 `handler=on_tick`——这是**诚实**的归属：
//! 占着 UI 线程的就是这一轮心跳的 future。豁免名单腿据此写 `on_tick`。
//!
//! 退出码：`0` = 跑完且没被门禁判死；`2` = 被 `fail` 档判死（由 core 直接退，走不到这里）；
//! `5` = 回放自身超时（夹具没启动成，读数不可信——与「门禁失效」必须分开报）。

use std::time::Duration;

use huiyu_gui::core::app::argv;
use huiyu_gui::core::common::perf;
use huiyu_gui::core::common::time_compat::Instant;
use huiyu_gui::core::common::task;
use huiyu_gui::core::event::Event;
use huiyu_gui::huiyu_gui_macros::view;

/// 发起时刻（ms，自**首个帧心跳**起算）：**必须落在预热窗之外**。脚本把预热窗设成比它小的
/// 值；否则注入的忙等会被预热窗豁免，B 腿永远等不到判死——门禁就变成了聋子。
///
/// 为什么从首个心跳算而不是从 `on_create` 算：预热窗的原点是**泵起点**
/// （`perf::gate_epoch`），而 `on_create` 发生在泵跑起来之前的装配阶段。两者的差值
/// （建视图/建窗的耗时）会被算成「已经等过了」，于是发起点可能落回预热窗内。
const ARM_MS: u64 = 1_500;
/// 收尾宽限（ms）：回调返回后再跑几帧，让 `perf|callback` 的收尾与门禁判定真正跑完。
const SETTLE_MS: u64 = 600;
/// 回放自身超时（ms）：到点还没跑完说明窗口没起来/首帧卡死，用独立退出码报错，
/// 而不是让 CI 挂到全局超时（那会把「没启动」误读成「很慢」）。
const TIMEOUT_MS: u64 = 20_000;
/// 注入的忙等时长（ms）：≫ 慢回调阈值（默认 16ms）、≪ 停摆阈值（默认 3000ms），
/// 于是它稳定命中 L1/L2 而不会顺手把 L3 `callback.stall_scale` 也刷出来（那是另一条腿的事）。
const INJECT_BURN_MS: u64 = 120;
/// 「等待型」回调的 park 时长（ms）：与人工验收页 ① 同量级，让「让出」这件事确实发生。
const AWAIT_MS: u64 = 300;
/// 回放自身超时的退出码（与门禁的 `perf::GATE_FAIL_EXIT_CODE = 2` 区分开）。
const EXIT_TIMEOUT: i32 = 5;

/// 回放计划：由 `--cb-gate-replay=<await|burn>` 装配（args 见 [`plan_from_args`]）。
pub struct ReplayPlan {
    /// true = 注入同步忙等（期望被判死）；false = 跑等待型回调（期望沉默）。
    inject_burn: bool,
    /// 首个帧心跳的时刻（驱动与超时都从它起算，见 [`ARM_MS`]）。`None` = 心跳还没跑过。
    started: Option<Instant>,
    /// 注入回调**返回**的时刻（`None` = 还没发起）。
    fired_at: Option<Instant>,
    /// 回放自身超时（ms）。
    timeout_ms: u64,
}

/// 本页的执行档（从 [`ReplayPlan`] 的纯函数化判定结果，便于单测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// 还没到发起时刻。
    Wait,
    /// 到点：注入忙等。
    FireBurn,
    /// 到点：跑等待型回调。
    FireAwait,
    /// 回调已返回且过了宽限：可以收尾退出。
    Settle,
    /// 超过自身超时：夹具没启动成。
    Timeout,
}

/// 回放页视图模型。
#[view("ui/ac/cb_gate_replay.ui")]
pub struct CbGateReplay {
    /// 页面上唯一的一行读数（人看 / 日志比对都用它）。
    pub status: String,
    /// 回放计划（`None` = 没有回放参数，本页就只是一张空页）。
    #[state]
    pub replay: Option<ReplayPlan>,
    /// 已跑过的帧心跳数（写进收尾日志，证明心跳真的在走）。
    #[state]
    pub ticks: usize,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CbGateReplay {
    /// 装配回放计划（早于首帧心跳；argv 已由桌面入口预解析）。
    async fn on_create(&mut self) {
        self.replay = plan_from_args();
        // 一次性豁免必须早于注入点申请，且只会被消费一次。
        if argv::app_args().iter().any(|a| a == "--cb-gate-once-exempt") {
            perf::exempt_once("cb-gate-replay");
        }
        if let Some(plan) = &self.replay {
            self.status = format!("回放已装配：inject_burn={}", plan.inject_burn);
            tracing::info!(
                "cb-gate-replay: armed mode={} timeout_ms={}",
                if plan.inject_burn { "burn" } else { "await" },
                plan.timeout_ms
            );
        } else {
            self.status = "无回放参数（本页仅用于 M72·G5 门禁）".to_string();
        }
    }

    /// 帧心跳：回放的唯一驱动器（到点发起 → 宽限 → 退出）。
    #[callback]
    async fn on_tick(&mut self, _event: &Event) {
        self.ticks += 1;
        // 首个心跳才是时计原点（见 [`ARM_MS`]：与预热窗同源）。只取一次，不重复赋值。
        if self.replay.as_ref().is_some_and(|p| p.started.is_none()) {
            if let Some(p) = self.replay.as_mut() {
                p.started = Some(Instant::now());
            }
            return;
        }
        let Some((step, inject_burn)) = self.replay.as_ref().map(|p| (p.step(), p.inject_burn)) else {
            return;
        };
        match step {
            Step::Wait | Step::Settle => {}
            Step::Timeout => {
                replay_exit(EXIT_TIMEOUT, "timeout（夹具没启动成，读数不可信）");
            }
            Step::FireBurn | Step::FireAwait => {
                tracing::info!("cb-gate-replay: fire inject_burn={inject_burn}");
                if inject_burn {
                    // 自查一遍「这段忙等确实超过了判据阈值」：注入腿的价值全在这一句成立上，
                    // 阈值被人调大（如 `HYGUI_PERF_SLOW_CB=500`）时必须当场喊出来，
                    // 而不是静默地「跑完了没违规」——那是门禁最坏的失效形态。
                    let t0 = Instant::now();
                    let stop = Duration::from_millis(INJECT_BURN_MS);
                    while t0.elapsed() < stop {
                        std::hint::spin_loop();
                    }
                    let wall_us = t0.elapsed().as_micros();
                    if !perf::is_blocking_slow(wall_us, 0) {
                        tracing::error!(
                            "cb-gate-replay: 注入忙等只有 {wall_us}us，未越过 slow 阈值 {}us \
                             （HYGUI_PERF_SLOW_CB 被调大了？），本次读数无效",
                            perf::slow_callback_us()
                        );
                    }
                    self.status = format!("已注入忙等 {}ms", wall_us / 1_000);
                } else {
                    task::sleep_ms(AWAIT_MS).await;
                    self.status = format!("已跑等待型回调 {AWAIT_MS}ms（应沉默）");
                }
                if let Some(p) = self.replay.as_mut() {
                    p.fired_at = Some(Instant::now());
                }
            }
        }
        if self.replay.as_ref().is_some_and(|p| p.step() == Step::Settle) {
            replay_exit(
                0,
                &format!("clean inject_burn={inject_burn} ticks={}", self.ticks),
            );
        }
    }
}

impl ReplayPlan {
    /// 本次心跳该做什么（纯判定：只读计划与时钟，不产生副作用）。
    ///
    /// 之所以把它从 `on_tick` 里拆出来：门禁的**时序**（发起点、宽限、超时）本身就是判据，
    /// 必须能被单测钉住——否则某天有人把 `ARM_MS` 调进预热窗内，B 腿会静默变成「永远 PASS」。
    fn step(&self) -> Step {
        let Some(started) = self.started else {
            return Step::Wait;
        };
        let elapsed = started.elapsed().as_millis() as u64;
        if let Some(fired) = self.fired_at {
            return if fired.elapsed().as_millis() as u64 >= SETTLE_MS {
                Step::Settle
            } else {
                Step::Wait
            };
        }
        if elapsed > self.timeout_ms {
            return Step::Timeout;
        }
        if elapsed < ARM_MS {
            return Step::Wait;
        }
        if self.inject_burn {
            Step::FireBurn
        } else {
            Step::FireAwait
        }
    }
}

/// 从应用可读 argv 表装配回放计划：`--cb-gate-replay=<await|burn>` 与
/// `--cb-gate-timeout-ms=<ms>`。未给回放参数 ⇒ `None`。
///
/// Web/Android/iOS 不调 `argv::pre_parse` ⇒ 表恒空 ⇒ 回放不生效（Web 侧门禁腿只做
/// console 断言，见 `scripts/verify_web_cb_hang.mjs`）。
fn plan_from_args() -> Option<ReplayPlan> {
    let mut inject_burn = None;
    let mut timeout_ms = TIMEOUT_MS;
    for arg in argv::app_args() {
        if let Some(mode) = arg.strip_prefix("--cb-gate-replay=") {
            match mode.trim() {
                "await" => inject_burn = Some(false),
                "burn" => inject_burn = Some(true),
                // 拼错时不降级成「另一个档」，直接不回放并报错：静默降级会让门禁报出一个
                // 看起来很像成功的结果（跑完了、没违规），那是门禁最坏的失效形态。
                other => tracing::error!(
                    "cb-gate-replay: unknown mode '{other}'（只认 await / burn），本次不回放"
                ),
            }
        } else if let Some(ms) = arg.strip_prefix("--cb-gate-timeout-ms=") {
            if let Ok(ms) = ms.trim().parse::<u64>() {
                timeout_ms = ms.max(1_000);
            }
        }
    }
    inject_burn.map(|inject_burn| ReplayPlan {
        inject_burn,
        started: None,
        fired_at: None,
        timeout_ms,
    })
}

/// 回放收尾：落退出码（脚本只读它 + 日志）。
fn replay_exit(code: i32, why: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        tracing::info!("cb-gate-replay: exit code={code} ({why})");
        std::process::exit(code);
    }
    #[cfg(target_arch = "wasm32")]
    {
        // wasm 无进程可退：留一行收据即可（Web 不做回放，本分支实际不可达）。
        tracing::info!("cb-gate-replay: finished code={code} ({why})");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(inject_burn: bool, started_ms_ago: u64, fired_ms_ago: Option<u64>) -> ReplayPlan {
        let started = Started::ago(started_ms_ago);
        ReplayPlan {
            inject_burn,
            started,
            fired_at: fired_ms_ago.map(|ms| {
                Instant::now()
                    .checked_sub(Duration::from_millis(ms))
                    .expect("同上")
            }),
            timeout_ms: TIMEOUT_MS,
        }
    }

    /// 测试辅助：把「多少 ms 之前」折成 `Option<Instant>`。
    struct Started;
    impl Started {
        fn ago(ms: u64) -> Option<Instant> {
            Instant::now().checked_sub(Duration::from_millis(ms))
        }
    }

    /// 时序判据：未到点只等；到点按档发起；返回后过宽限才收尾；超时单独一档。
    #[test]
    fn replay_timing_is_pinned_by_pure_step() {
        assert_eq!(plan(true, 0, None).step(), Step::Wait, "刚建计划不能立刻注入");
        // 心跳还没跑过（`started == None`）时一律只等：时计原点在首个心跳。
        assert_eq!(
            ReplayPlan { inject_burn: true, started: None, fired_at: None, timeout_ms: TIMEOUT_MS }
                .step(),
            Step::Wait
        );
        assert_eq!(plan(true, ARM_MS - 1, None).step(), Step::Wait);
        assert_eq!(plan(true, ARM_MS, None).step(), Step::FireBurn);
        assert_eq!(plan(false, ARM_MS, None).step(), Step::FireAwait);
        assert_eq!(plan(true, ARM_MS, Some(0)).step(), Step::Wait, "刚返回还不能退出");
        assert_eq!(plan(true, ARM_MS, Some(SETTLE_MS)).step(), Step::Settle);
        assert_eq!(plan(true, TIMEOUT_MS + 1, None).step(), Step::Timeout);
        // 超时优先于「到点发起」：否则一个卡住的夹具会在超时后仍去注入，报出假读数。
        assert_eq!(plan(false, TIMEOUT_MS + 1, None).step(), Step::Timeout);
    }

    /// 发起点必须严格落在预热窗之外（脚本用 [`ARM_MS`] 与预热窗的**大小关系**做判据）。
    #[test]
    fn arm_point_is_after_the_default_warmup() {
        assert_eq!(perf::GATE_WARMUP_MS, 3_000, "默认预热窗变了，脚本的 1200ms 配置要一起改");
        assert!(
            ARM_MS as u128 > 1_200,
            "脚本把预热窗压到 1200ms 以覆盖首帧建页开销，发起点必须在其之后"
        );
    }

    /// 注入的忙等必须同时满足「越过 L1 阈值」与「不触发 L3 停摆」两条。
    #[test]
    fn inject_burn_sits_between_l1_and_l3() {
        let wall_us = INJECT_BURN_MS as u128 * 1_000;
        assert!(perf::is_blocking_slow(wall_us, 0), "注入腿必须真的能命中 L1");
        assert!(!perf::is_stall_scale(wall_us), "注入腿不负责 L3，别把两条读数混在一起");
    }

    /// 回放页必须注册、根必须是 `Window`：桌面 `load_ui` 对非 Window 根直接 panic，
    /// 这条断言把「哪天有人把根换掉」挡在 CI 里而不是挡在运行时。
    #[test]
    fn replay_view_is_a_window_root_with_frame_tick() {
        let v = huiyu_gui::core::common::global_api::create_view("ui/ac/cb_gate_replay")
            .expect("view 'ui/ac/cb_gate_replay' not registered");
        let ui = v.get_ui_content();
        assert!(
            huiyu_gui::core::common::global_api::check_ui_is_window_root("ui/ac/cb_gate_replay"),
            "回放页根必须是 Window（否则 --hy-start-view 直接 panic）"
        );
        assert!(ui.contains("FrameAnimation"), "缺少帧心跳 ⇒ 回放永远不会被驱动");
        assert!(ui.contains("\"on_tick\""), "帧心跳必须挂在 on_tick 上");
        assert!(ui.contains("{{status}}"), "DSL 与视图字段的绑定不能丢");
    }
}
