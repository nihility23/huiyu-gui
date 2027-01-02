//! 停摆 / abort 的应用层钩子。
//!
//! ## 解决什么
//!
//! 停摆检测此前已做成**可诊断**（`callback.stall` / `callback.deadlock` + 工件），但出口只有
//! 日志与 `%TEMP%` 文件：应用层既不能在判死时弹「操作超时」、上报监控，也没机会在 `abort()` 前
//! 把现场传出去（`HYGUI_CB_WATCHDOG_ABORT` 只能当「外部守护收尸」用）。本模块补两个出口：
//!
//! - `set_stall_hook`：判死（以及后续的定点取消、abort）时回调一次，带结构化现场；
//! - `set_pre_abort_hook`：`std::process::abort()` 之前的**最后一次**同步机会，带硬预算。
//!
//! ## 默认零成本
//!
//! 未注册时两个静态槽都是 `None`，代价只有一次 `RwLock::read` / `Mutex::lock` —— 而且**只发生在
//! 判死/abort 路径上**，泵的常态路径（每轮消息）一次都不碰。未注册不改变任何既有日志与工件。
//!
//! ## 线程与锁的边界（必须写清楚，否则钩子自己就是下一次停摆）
//!
//! - 停摆钩子跑在**看门狗线程**（`huiyu-cb-watchdog`）上，不是 UI 线程。它可以在回调全部卡死时
//!   照常执行，但也意味着：**不得取 `STATE`、不得取窗口锁、不得 await**（没有 runtime）。
//!   `STATE` 被泵持着不放正是常见死法，钩子里再去要它就是把看门狗也挂上去。
//! - abort 前钩子跑在**临时线程**（`huiyu-pre-abort`）上，预算见 `PRE_ABORT_BUDGET_MS`；超时后
//!   调用方照样 abort，该线程随进程消失。起不了线程时退化为同步执行（宁可冒风险，不静默跳过）。
//! - 两个钩子里的 panic 都被 `catch_unwind` 拦下：钩子写坏了，报警与 abort 仍要照常发生
//!   （判据 ②「钩子内 panic 不影响 abort 与后续报警」）。
//!
//! ## 与  取消的关系
//!
//! 判死时看门狗仍先尽力置位各视图的取消令牌（判死取消恒开，原 `HYGUI_CB_CANCEL_ON_STALL`
//! 环境变量开关已删除），再发本模块的事件；
//! `StallEvent::cancelled_views` 就是那一步的读数。取消本身是协作式的（ `CancelHandle`
//! 已交给业务），本模块只负责把「发生了什么」交给应用层。

use std::sync::{Arc, Mutex, RwLock};

use once_cell::sync::Lazy;

use crate::app::callback_pump::StallRow;
use crate::ui::widget_factory::ViewId;

/// 一次判死的类别。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StallKind {
    /// 泵/UI 线程心跳静止达阈值（之后默认同时尽力取消在途回调）。
    Deadlock,
    /// 定点取消的回执（落地后才产生；当前看门狗的全量取消读数在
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
    huiyu_gui_common::knob::env_parsed::<u64>("HYGUI_CB_PRE_ABORT_MS")
        .filter(|ms| *ms > 0)
        .unwrap_or(500)
});

/// 注册 abort 前钩子（进程级单槽，后注册者覆盖前者；只执行一次）。
///
/// 在 `std::process::abort()` **之前**同步执行，跑在临时线程上，预算见
/// `PRE_ABORT_BUDGET_MS`。适合「把工件上传/落盘到应用自己的目录」这类最后一搏；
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
include!("../../core_tests/app/stall_hook.rs");
