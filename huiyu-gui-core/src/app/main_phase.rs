//! UI 主线程阶段归因（M84 · B3）。
//!
//! ## 解决什么
//!
//! 停摆 dump 一直只描述**回调侧**（`view × phase × held × queued × rounds`），而用户看到的是
//! 「窗口没反应」——后者可能压根与回调无关：主线程可能正卡在 `RedrawRequested` 的整树重建、
//! 一次全量光栅、或一次 `present` 上。此前这两种停摆在外观与日志上完全一样（都只有一行
//! `callback.deadlock` + 一张只有回调探针的表），D2「渲染卡死」因此无法取证。
//!
//! 本模块只回答一问：**主线程此刻在干什么、干了多久**。载体是两个原子（阶段 `u8` + 进入时刻
//! `u64` ms），写入方只有主线程自己，读取方只有看门狗，**全程无锁**——主线程正卡死时任何锁都
//! 不能成为新的卡点（这是 `STATE` 那条铁律的同一个理由）。
//!
//! ## 怎么用
//!
//! 平台 handler 在自己的各分支上打标，成对的用 [`enter`]（返回的 guard 在 drop 时恢复上一档，
//! 因此嵌套安全：`EventDispatch → FullDraw → EventDispatch → Idle`）：
//!
//! ```ignore
//! fn window_event(...) {
//!     let _ev = main_phase::enter(StallPhase::EventDispatch);   // 整个分支链的共同外壳
//!     ...
//!     WindowEvent::RedrawRequested => {
//!         let _p = main_phase::enter(StallPhase::FullDraw);
//!         window.draw();
//!     }
//! }
//! ```
//!
//! ## 边界（如实声明）
//!
//! - 只覆盖**打了标**的区间：handler 之外的同步长活儿（例如库里自己起的忙等）仍显示 `idle`，
//!   此时按「主线程空闲」处理——它确实没停在我们知道的任何一段里。
//! - 阶段是**进程级单槽**（不区分窗口）：主线程本来就只有一条，多窗口并发的渲染也串行在它上面。
//! - Web 无看门狗（单线程结构性不可检），本模块在那里仍可编译、但无人读。

use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};

use once_cell::sync::Lazy;

use crate::common::time_compat::Instant;

/// 主线程此刻所在的阶段（`as_str` 的取值是**日志契约**，改名须同步文档与取证脚本）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StallPhase {
    /// 不在任何已知区间（空闲 / 等 OS 事件）。
    Idle,
    /// `window_event` 的分发链（输入事件 → `UiMessage` 投递、开关窗等）。
    EventDispatch,
    /// `Resized` / `RedrawRequested` 里的整树重建（`handle_window_resize` 去抖消费）。
    ResizeRebuild,
    /// 全量光栅（`Window::draw` 的整树重绘 + 提交）。
    FullDraw,
    /// 增量光栅（`render_dirty_window`）。
    IncrementalRender,
    /// 只提交不上屏重绘（`republish_existing` / `present` 本身）。
    Present,
}

impl StallPhase {
    /// 日志取值（契约）。
    pub const fn as_str(self) -> &'static str {
        match self {
            StallPhase::Idle => "idle",
            StallPhase::EventDispatch => "event-dispatch",
            StallPhase::ResizeRebuild => "resize-rebuild",
            StallPhase::FullDraw => "full-draw",
            StallPhase::IncrementalRender => "incremental-render",
            StallPhase::Present => "present",
        }
    }

    /// 是否属「渲染档」：`HYGUI_RENDER_DEADLOCK_MS` 只作用于这几档（M84·L4）。
    ///
    /// `ResizeRebuild` 一并归入：它内部含 `draw()`，且本身就是整树重建这种重活；把它排除会
    /// 让「resize 卡死」落到回调阈值上，表现为长时间无告警。
    pub const fn is_render(self) -> bool {
        matches!(
            self,
            StallPhase::ResizeRebuild
                | StallPhase::FullDraw
                | StallPhase::IncrementalRender
                | StallPhase::Present
        )
    }

    /// 由 `u8` 还原（越界按 `Idle`，绝不 panic——读取方是看门狗线程）。
    const fn from_u8(v: u8) -> Self {
        match v {
            1 => StallPhase::EventDispatch,
            2 => StallPhase::ResizeRebuild,
            3 => StallPhase::FullDraw,
            4 => StallPhase::IncrementalRender,
            5 => StallPhase::Present,
            _ => StallPhase::Idle,
        }
    }

    const fn as_u8(self) -> u8 {
        match self {
            StallPhase::Idle => 0,
            StallPhase::EventDispatch => 1,
            StallPhase::ResizeRebuild => 2,
            StallPhase::FullDraw => 3,
            StallPhase::IncrementalRender => 4,
            StallPhase::Present => 5,
        }
    }
}

/// 当前阶段（进程级单槽）。
static PHASE: AtomicU8 = AtomicU8::new(0);
/// 进入当前阶段的时刻（ms，自 [`START`]）。
static SINCE_MS: AtomicU64 = AtomicU64::new(0);

/// 时间基准（与阶段同一模块，避免两次 `Instant::now()` 的调用顺序歧义）。
static START: Lazy<Instant> = Lazy::new(Instant::now);

fn now_ms() -> u64 {
    START.elapsed().as_millis() as u64
}

/// 打标：把主线程阶段置为 `phase`（**同阶段不重置计时**，否则「停留多久」永远读不出来）。
///
/// 写入是两次 `Relaxed` 原子存：主线程正卡死时这里不能有锁、不能有分配。
pub fn note_main_phase(phase: StallPhase) {
    let now = now_ms();
    // 先读后写：读取方（看门狗）容忍「阶段已换、时标还是旧的」这一瞬，那只会让读数偏大
    // 一轮采样，不会把卡死读成空闲。
    if PHASE.load(Ordering::Relaxed) != phase.as_u8() {
        SINCE_MS.store(now, Ordering::Relaxed);
        PHASE.store(phase.as_u8(), Ordering::Relaxed);
    }
}

/// 当前主线程阶段与在该阶段的停留时长（ms）。
///
/// 看门狗每轮采样读一次；拿不到锁的问题在这里不存在（纯原子）。
pub fn main_phase_snapshot() -> (StallPhase, u128) {
    let phase = StallPhase::from_u8(PHASE.load(Ordering::Relaxed));
    let since = SINCE_MS.load(Ordering::Relaxed);
    let held = now_ms().saturating_sub(since) as u128;
    (phase, held)
}

/// 一行可 grep 的读数：`main=<阶段>;main_held=<ms>ms`（M84·L2 的日志/工件契约）。
pub fn describe_main_phase() -> String {
    let (phase, held) = main_phase_snapshot();
    format!("main={};main_held={}ms", phase.as_str(), held)
}

/// 进入某阶段，返回的 guard 在 drop 时**恢复上一档**（嵌套安全，见模块头）。
///
/// 为什么用 guard 而不是「首尾各写一次」：主线程各分支里有大量 `return` / `?`，成对写入
/// 必然漏；`Drop` 是那些路径上唯一保证会跑的地方（与 `CancelScope` 同一条理由）。
pub struct MainPhaseGuard {
    /// 进入前的阶段，drop 时写回。
    prev: StallPhase,
}

impl Drop for MainPhaseGuard {
    fn drop(&mut self) {
        note_main_phase(self.prev);
    }
}

/// 进入阶段并取得恢复 guard，用法见模块头示例。
pub fn enter(phase: StallPhase) -> MainPhaseGuard {
    let (prev, _) = main_phase_snapshot();
    note_main_phase(phase);
    MainPhaseGuard { prev }
}

// ===== M84·L5 取证钩子：让下一次**主线程**增量渲染故意忙等 =====
//
// 为什么需要一个钩子：D2「渲染卡死」在真端没有任何自然的复现手段——正常的一次
// `render_dirty_window` 是毫秒级的，而夹具页里所有按钮都只能让**回调**长耗时。缺了这条
// 取证路径，`main=incremental-render` / `main=full-draw` 与「渲染停摆」措辞就只能靠读代码
// 相信。故这里给夹具一个一次性的「下一次增量渲染先忙等 N ms」开关。
//
// 边界（如实声明）：
// - **仅在 debug 构建存在动作**（release 编译出常量 0）：这是取证器材，不是生产开关。
// - **只对主线程生效**：判据是「当前阶段 == `IncrementalRender`」，而该阶段只有平台 handler
//   在调用 `render_dirty_window` 之前才打。泵侧的同一函数调用不打标，因此不会被消费——
//   否则忙等会落在 ui-loop 上，看门狗只会看到「泵停摆」，验不到渲染那一臂。
// - 一次性的：取走即清零，不会因为忘关而把后续每一帧都拖住。

/// 待消费的忙等时长（ms，0 = 无）。
static RENDER_HANG_MS: AtomicU64 = AtomicU64::new(0);

/// 请求「下一次主线程增量渲染先同步忙等 `ms` 毫秒」（夹具按钮用；0 = 撤销）。
pub fn request_render_hang(ms: u64) {
    RENDER_HANG_MS.store(ms, Ordering::Relaxed);
}

/// 取走一次性忙等时长：只有「主线程正处在 `IncrementalRender` 档」时才真的取走。
pub fn take_render_hang_ms() -> u64 {
    if !cfg!(debug_assertions) {
        return 0;
    }
    if PHASE.load(Ordering::Relaxed) != StallPhase::IncrementalRender.as_u8() {
        return 0;
    }
    RENDER_HANG_MS.swap(0, Ordering::Relaxed)
}

/// 同步忙等 `ms` 毫秒（与夹具页 ② 的忙等同一形态：不让出、不可抢占）。
pub fn spin_for_ms(ms: u64) {
    let start = Instant::now();
    let stop = std::time::Duration::from_millis(ms);
    while start.elapsed() < stop {
        std::hint::spin_loop();
    }
}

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
