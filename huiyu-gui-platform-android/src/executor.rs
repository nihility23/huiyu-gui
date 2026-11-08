//! 原生执行器（从 huiyu-gui-core `app/executor.rs` 的 native 分支逐行迁入）。
//!
//! 把「异步运行时的创建 / 任务 spawn / 阻塞驱动未来」这一**平台强相关**动作从
//! [`Application`](huiyu_gui_core::app::app::Application) 事件循环中抽离出来：
//!
//! - **原生**（桌面 Windows/Linux/macOS 与 Android）：winit 回调运行在独立于 tokio worker
//!   的平台上，可在回调线程内阻塞式驱动一个未来至完成，故 `block_on` 合法。
//!
//! ## Phase 2（D2）：一个执行器、两条 Runtime
//!
//! | 句柄 | 风味 | 由谁驱动 | 承载 |
//! |---|---|---|---|
//! | [`rt`](Executor::rt) | `Builder::new_current_thread()` | **仅** `huiyu-ui-loop` 线程的 `block_on` | UI 消息泵、回调并发任务（[`UiTaskOps::spawn_ui`](UiTaskOps)）、定时器循环（[`spawn`](Executor::spawn)） |
//! | [`bridge`](Executor::block_on) | 多线程（等价改造前的 `Runtime::new()`） | winit 主线程 handler 内的 `block_on` 站点 | 建窗 / 布局重建等「必须在 OS 线程同步做完」的桥接调用 |
//!
//! 为什么 UI Runtime 要换成 current_thread：多线程 Runtime 下 `spawn` 出的任务在 `await`
//! 让出后**可能被别的 worker 窃取、迁移线程**，而 core 仍有交互态存于 `thread_local!`
//! （`scrollview` 的嵌套滚动标志、`rich_text` / `platform` 的剪贴板句柄缓存），前提是「所有回调在
//! 同一 UI 线程顺序执行」。current_thread 下 `rt.spawn` 的任务**保证在驱动线程执行**——thread_local
//! 契约从「注释里的约定」升级为运行时保证（并由此让 Phase 2 的「回调改并发任务」不再破坏视图态；
//! Phase 4 起示例视图的交互态已改由 `#[state]` 视图字段承载，不再依赖本保证）。
//!
//! 为什么不干脆只用一个 current_thread Runtime：`Runtime::block_on` 在 current_thread 风味下
//! 需要独占驱动线程，与 UI 循环那个永不停歇的 `block_on` 争抢同一条队列既语义不明，也会让
//! 主线程的建窗路径挂到 UI 队列上等调度。故主线程 handler 的桥接调用继续走多线程 `bridge`，
//! 行为与改造前逐字一致（`Runtime::new()` + `block_on`），零回归。至于 Phase 3
//! 「UI 之外的同步重活」，走的是 Runtime 自带的 blocking 线程池，不占用本表两列。
//!
//! ⚠ 与 huiyu-gui-platform-desktop 的 executor.rs 保持同步（内容完全一致）。
//!
//! host（非 android）编译时本模块整体不参与事件循环（lib.rs 已按 target 门控），
//! 保留供 android 目标使用，故允许 host 下视为 dead_code。
#![allow(dead_code)]

use std::future::Future;
use std::sync::Arc;

/// 原生执行器：一条 current_thread UI Runtime（`rt`）+ 一条多线程桥接 Runtime（`bridge`）。
pub struct Executor {
    /// UI Runtime：单线程风味，由 `huiyu-ui-loop` 线程独占 `block_on` 驱动；
    /// 本 Runtime 上 `spawn` 的任务永不迁移线程（见模块头 D2 说明）。
    rt: Arc<tokio::runtime::Runtime>,
    /// 桥接 Runtime：多线程风味，仅供 winit 主线程 handler 里的 `block_on` 站点使用。
    bridge: Arc<tokio::runtime::Runtime>,
}

impl Executor {
    /// 创建两条运行时：UI 用 current_thread（D2），桥接沿用默认多线程（与改造前一致）。
    pub fn new() -> Self {
        Self {
            rt: Arc::new(
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("failed to create current-thread tokio runtime"),
            ),
            bridge: Arc::new(
                tokio::runtime::Runtime::new()
                    .expect("failed to create tokio runtime"),
            ),
        }
    }

    /// 在 **UI Runtime** 上后台派发一个任务（丢弃句柄，与原 `runtime.spawn` 行为一致）。
    ///
    /// Phase 2 起本方法与 core 侧的 `spawn_ui`（见 [`UiTaskOps`]）落在**同一条** Runtime 上：
    /// 定时器循环与回调任务都跑在 `huiyu-ui-loop` 线程，`await` 让出时由 UI 循环的 `block_on`
    /// 轮询驱动，且同样享受「不迁移线程」保证。回调入口之所以另立 [`UiTaskOps`]，只是因为
    /// core 拿不到 `Executor` 实例、只能经由注入的槽位调用。
    pub fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let _ = self.rt.spawn(fut);
    }

    /// 在**桥接 Runtime** 上阻塞驱动一个未来直至完成（等价于改造前的 `runtime.block_on`）。
    ///
    /// 调用方是 winit 主线程（建窗 / resize 重建等必须同步做完的站点）。⚠ 不得在 UI 循环线程
    /// 调用：那会让 `huiyu-ui-loop` 卡在桥接队列里，UI Runtime 上的回调任务随之停摆。
    pub fn block_on<T>(&self, fut: impl Future<Output = T>) -> T {
        self.bridge.block_on(fut)
    }

    /// 运行时句柄：取 `Arc<Runtime>` 供外部**专用线程** `block_on` 持续驱动长生命周期未来。
    ///
    /// 返回的是 UI Runtime（current_thread）。UI 消息循环必须钉死在单一线程上以 `block_on`
    /// 驱动：core 残留的 `thread_local!` 交互态（`scrollview` 的嵌套滚动标志、`rich_text` /
    /// `platform` 的剪贴板句柄缓存）隐含「所有回调跑在同一 UI 线程」的契约；换了风味，
    /// 该契约即由 Runtime 保证（见模块头）。句柄同时交给 [`UiTaskOps`] 作为 core 侧
    /// `spawn_ui` 的实现，两者必须是**同一条** Runtime，否则回调会被没人驱动的队列饿死。
    pub fn runtime(&self) -> Arc<tokio::runtime::Runtime> {
        self.rt.clone()
    }
}

/// [`TaskOps`](huiyu_gui_core::platform::TaskOps) 槽的原生实现：只持 UI Runtime 句柄。
///
/// core 的回调并发调度（`app::callback_pump`）需要「起任务但不换线程」的能力，而 Runtime
/// 句柄只存在于平台 backend，故经本适配器注入。`spawn` 的是 UI Runtime（[`Executor::runtime`]），
/// 与消息泵 `block_on` 驱动的是**同一条**——任务由泵的 await 点轮询，天然与渲染交替。
pub struct UiTaskOps {
    rt: Arc<tokio::runtime::Runtime>,
}

impl UiTaskOps {
    /// 以 UI Runtime 句柄构造（各平台 `run()` 启动时注入槽位）。
    pub fn new(rt: Arc<tokio::runtime::Runtime>) -> Self {
        Self { rt }
    }
}

impl huiyu_gui_core::platform::TaskOps for UiTaskOps {
    fn spawn_ui(&self, fut: huiyu_gui_core::platform::BoxFuture<()>) {
        let _ = self.rt.spawn(fut);
    }
}
