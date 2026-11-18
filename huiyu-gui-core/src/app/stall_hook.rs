//! 停摆 / abort 的应用层钩子（M82 · A6 + A7）。
//!
//! ## 解决什么
//!
//! M71/M72/M79 把停摆做成了**可诊断**（`callback.stall` / `callback.deadlock` + 工件），但出口只有
//! 日志与 `%TEMP%` 文件：应用层既不能在判死时弹「操作超时」、上报监控，也没机会在 `abort()` 前
//! 把现场传出去（`HYGUI_CB_WATCHDOG_ABORT` 只能当「外部守护收尸」用）。本模块补两个出口：
//!
//! - [`set_stall_hook`]：判死（以及后续 M83 的定点取消、abort）时回调一次，带结构化现场；
//! - [`set_pre_abort_hook`]：`std::process::abort()` 之前的**最后一次**同步机会，带硬预算。
//!
//! ## 默认零成本（H3）
//!
//! 未注册时两个静态槽都是 `None`，代价只有一次 `RwLock::read` / `Mutex::lock` —— 而且**只发生在
//! 判死/abort 路径上**，泵的常态路径（每轮消息）一次都不碰。未注册不改变任何既有日志与工件。
//!
//! ## 线程与锁的边界（必须写清楚，否则钩子自己就是下一次停摆）
//!
//! - 停摆钩子跑在**看门狗线程**（`huiyu-cb-watchdog`）上，不是 UI 线程。它可以在回调全部卡死时
//!   照常执行，但也意味着：**不得取 `STATE`、不得取窗口锁、不得 await**（没有 runtime）。
//!   `STATE` 被泵持着不放正是常见死法，钩子里再去要它就是把看门狗也挂上去。
//! - abort 前钩子跑在**临时线程**（`huiyu-pre-abort`）上，预算见 [`PRE_ABORT_BUDGET_MS`]；超时后
//!   调用方照样 abort，该线程随进程消失。起不了线程时退化为同步执行（宁可冒风险，不静默跳过）。
//! - 两个钩子里的 panic 都被 `catch_unwind` 拦下：钩子写坏了，报警与 abort 仍要照常发生
//!   （判据 ②「钩子内 panic 不影响 abort 与后续报警」）。
//!
//! ## 与 M79 取消的关系
//!
//! 判死时看门狗仍先尽力置位各视图的取消令牌（`HYGUI_CB_CANCEL_ON_STALL`），再发本模块的事件；
//! [`StallEvent::cancelled_views`] 就是那一步的读数。取消本身是协作式的（M81 的 `CancelHandle`
//! 已交给业务），本模块只负责把「发生了什么」交给应用层。

use std::sync::{Arc, Mutex, RwLock};

use once_cell::sync::Lazy;

use crate::app::callback_pump::StallRow;
use crate::ui::widget_factory::ViewId;

/// 一次判死的类别。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StallKind {
    /// 泵/UI 线程心跳静止达阈值（M79 之后默认同时尽力取消在途回调）。
    Deadlock,
    /// 定点取消的回执（M83 落地后才产生；当前看门狗的全量取消读数在
    /// [`StallEvent::cancelled_views`] 里）。
    Cancelled,
    /// `HYGUI_CB_WATCHDOG_ABORT` 命中，进程即将 `abort()`。
    Aborted,
}

impl StallKind {
    /// 日志/上报用的稳定短名（不要改：应用侧可能按它分流）。
    pub fn as_str(self) -> &'static str {
        match self {
            StallKind::Deadlock => "deadlock",
            StallKind::Cancelled => "cancelled",
            StallKind::Aborted => "aborted",
        }
    }
}

/// 单个视图的停摆读数（字段与 `stalled_dump` 的日志正文一一对应）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StallView {
    /// 停摆的视图。
    pub view_id: ViewId,
    /// 该轮（或最后完成的那一轮）的 handler 名。
    pub handler: String,
    /// 停在哪一档（`spawned` / `wait-view-lock` / `in-callback` / … / `unknown`）。
    pub phase: &'static str,
    /// 在该阶段停留了多久（ms）。
    pub held_ms: u128,
    /// 队列里还有多少条没跑（不含正在跑的这一条）。
    pub queued: usize,
    /// 已完成轮数。
    pub rounds: u64,
}

impl StallView {
    /// 由调度器的快照行转换（字段逐字搬运，不做二次加工）。
    pub(crate) fn from_row(row: StallRow) -> Self {
        Self {
            view_id: row.view_id,
            handler: row.handler,
            phase: row.phase,
            held_ms: row.held_ms,
            queued: row.queued,
            rounds: row.rounds,
        }
    }
}

/// 一次判死/abort 的完整现场。
#[derive(Clone, Debug)]
pub struct StallEvent {
    /// 事件类别。
    pub kind: StallKind,
    /// 心跳已静止多久（ms）。
    pub idle_ms: u128,
    /// 判死阈值（ms）。
    pub threshold_ms: u128,
    /// 看门狗本次置位了多少个视图的取消令牌（0 = 未开取消 / 拿不到 `STATE` 锁）。
    pub cancelled_views: usize,
    /// 判死时刻的泵消息计数。
    pub beat: u64,
    /// 全部在途视图的探针快照，**按停留时长降序**（`views[0]` = 首个卡住的）。
    pub views: Vec<StallView>,
    /// 与 `callback.deadlock` 日志/工件正文完全相同的 dump 文本。
    pub dump: String,
    /// 工件落盘路径（`None` = 落盘失败，不影响报警）。
    pub artifact: Option<String>,
}

impl StallEvent {
    /// 停留最久的那个视图（`views` 已降序）。
    pub fn primary(&self) -> Option<&StallView> {
        self.views.first()
    }

    /// 除主视图外还有几个视图同时卡住（跨视图同灭的主要线索）。
    pub fn also_stuck(&self) -> usize {
        self.views.len().saturating_sub(1)
    }
}

type StallHook = dyn Fn(&StallEvent) + Send + Sync + 'static;

/// 已注册的停摆钩子（`None` = 未注册，判死时零动作）。
static STALL_HOOK: Lazy<RwLock<Option<Arc<StallHook>>>> = Lazy::new(|| RwLock::new(None));

/// 注册/替换停摆钩子（进程级单槽，后注册者覆盖前者）。
///
/// 钩子在**看门狗线程**上调用，每次判死一次；`Deadlock` 与随后的 `Aborted` 是两条独立事件。
/// 约束见模块头「线程与锁的边界」——尤其**不得取 `STATE` 或窗口锁**。
pub fn set_stall_hook<F>(hook: F)
where
    F: Fn(&StallEvent) + Send + Sync + 'static,
{
    let mut slot = STALL_HOOK.write().unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = Some(Arc::new(hook));
}

/// 注销停摆钩子（回到「未注册 = 零动作」）。
///
/// 主要给测试与「热替换插件」用：生产代码通常只注册一次。
pub fn clear_stall_hook() {
    let mut slot = STALL_HOOK.write().unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = None;
}

/// 把事件交给已注册的钩子（**仅 native**：wasm 没有看门狗线程，也就没有产生者）。
///
/// 未注册时只做一次 `read` 就返回；钩子的 panic 被吞掉，保证看门狗线程继续活着报警。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn emit(event: &StallEvent) {
    // 先克隆出 `Arc` 再放锁：钩子可能很慢（上报 HTTP 之类），持读锁跑它会让
    // `clear_stall_hook` 陪等——虽然只在异常路径，但没有理由把锁窗口扩大。
    let hook = STALL_HOOK
        .read()
        .map(|slot| slot.clone())
        .unwrap_or_else(|poisoned| poisoned.into_inner().clone());
    let Some(hook) = hook else { return };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| hook(event)));
}

type PreAbortHook = dyn FnOnce() + Send + 'static;

/// 已注册的 abort 前钩子（`take()` 后即空，保证至多执行一次）。
static PRE_ABORT_HOOK: Lazy<Mutex<Option<Box<PreAbortHook>>>> = Lazy::new(|| Mutex::new(None));

/// abort 前钩子的硬预算（ms，缺省 500，env `HYGUI_CB_PRE_ABORT_MS`）。
///
/// 预算是**硬上限**：钩子超时后调用方照样 abort。没有它，一个卡住的钩子会把「快速失败」
/// 变成「永久卡住」——正好是本框架在治的病。
static PRE_ABORT_BUDGET_MS: Lazy<u64> = Lazy::new(|| {
    std::env::var("HYGUI_CB_PRE_ABORT_MS")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|ms| *ms > 0)
        .unwrap_or(500)
});

/// 注册 abort 前钩子（进程级单槽，后注册者覆盖前者；只执行一次）。
///
/// 在 `std::process::abort()` **之前**同步执行，跑在临时线程上，预算见
/// [`PRE_ABORT_BUDGET_MS`]。适合「把工件上传/落盘到应用自己的目录」这类最后一搏；
/// 不适合任何可能长时间阻塞的 IO。
pub fn set_pre_abort_hook<F>(hook: F)
where
    F: FnOnce() + Send + 'static,
{
    let mut slot = PRE_ABORT_HOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = Some(Box::new(hook));
}

/// 注销 abort 前钩子。
pub fn clear_pre_abort_hook() {
    let mut slot = PRE_ABORT_HOOK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = None;
}

/// 执行 abort 前钩子（带缺省预算）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_pre_abort() {
    run_pre_abort_budgeted(*PRE_ABORT_BUDGET_MS);
}

/// [`run_pre_abort`] 的可测形态：预算由调用方给，单测不必读 env。
///
/// 语义三选一，全部**不向调用方传播 panic**：
/// 1. 无钩子 ⇒ 立即返回；
/// 2. 钩子在预算内完成 ⇒ 等它完成再返回（判据 ③「钩子在 abort 前返回」）；
/// 3. 超预算 ⇒ 放弃等待，调用方继续 abort（钩子线程随进程消失）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_pre_abort_budgeted(budget_ms: u64) {
    let hook = PRE_ABORT_HOOK
        .lock()
        .map(|mut slot| slot.take())
        .unwrap_or_else(|poisoned| poisoned.into_inner().take());
    let Some(hook) = hook else { return };

    // 钩子先放进共享槽：线程起不来时同一个槽还能把它拿回来在本线程跑（不静默跳过）。
    let slot = Arc::new(Mutex::new(Some(hook)));
    let worker = slot.clone();
    let (done_tx, done_rx) = std::sync::mpsc::channel::<()>();
    let spawned = std::thread::Builder::new()
        .name("huiyu-pre-abort".to_string())
        .spawn(move || {
            let hook = worker
                .lock()
                .map(|mut slot| slot.take())
                .unwrap_or_else(|poisoned| poisoned.into_inner().take());
            if let Some(hook) = hook {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(hook));
            }
            // 发送结果无所谓：接收方可能已因超时离开。
            let _ = done_tx.send(());
        });
    if spawned.is_err() {
        // 退化为同步执行：应用依赖这个钩子做最后一次取证，跳过它比慢一点更糟。
        let hook = slot
            .lock()
            .map(|mut slot| slot.take())
            .unwrap_or_else(|poisoned| poisoned.into_inner().take());
        if let Some(hook) = hook {
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(hook));
        }
        return;
    }
    let _ = done_rx.recv_timeout(std::time::Duration::from_millis(budget_ms));
}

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

        // H3：未注册时 emit 必须安静返回（不 panic、不分配任何回调）。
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
