//! Web 执行器（从 huiyu-gui-core `app/executor.rs` 的 wasm32 分支迁入）。
//!
//! 与原生成员的根本差异：浏览器单线程、JS 事件循环驱动，**任何回调线程都不可
//! `block_on`**（会冻结页面 / 直接 panic）。故本执行器：
//! - `spawn`：经 [`tokio_with_wasm::spawn`] 把未来挂到全局任务池（底层
//!   `wasm_bindgen_futures::spawn_local`，由 JS 事件循环永久驱动），定时器由 JS 唤醒；
//!   tokio_with_wasm 无自有 Runtime/LocalSet，故无需任何外层驱动上下文；
//! - `block_on`：Web 无合法阻塞点，保留同名方法仅为与原生 Executor 接口对称，
//!   调用即 panic 兜底（Web handler 全程改用 `spawn` 回投，不会走到这里）。
//!
//! 注：本文件整体仅在 wasm32 目标被编译（lib.rs 已按 target 门控 `mod executor`）。

use std::future::Future;

/// Web 执行器：无状态句柄，spawn 经 tokio_with_wasm 挂到 JS 微任务队列。
pub struct Executor;

impl Executor {
    /// 创建 Web 执行器（无需持有 Runtime——任务由 JS 事件循环直接驱动）。
    pub fn new() -> Self {
        Executor
    }

    /// 在当前 JS 任务池上后台派发一个任务（wasm 未来非 Send，故不加 Send 约束）。
    pub fn spawn(&self, fut: impl Future<Output = ()> + 'static) {
        // tokio_with_wasm 的 spawn 内部走 wasm_bindgen_futures::spawn_local，
        // 任务随页面生命周期永久存活。
        let _ = tokio_with_wasm::spawn(fut);
    }

    /// 在 UI 线程上起一个并发任务（Phase 2 · D1/D2）。
    ///
    /// wasm 与 native 的差别在这里恰好**归零**：浏览器只有一个线程，`spawn_local` 起的任务
    /// 天然跑在 UI 消息泵所在的线程上、与泵交替被 JS 事件循环轮询——既不需要（也没法）像
    /// native 那样靠 current_thread Runtime 来保证不迁移线程。故本方法与 [`spawn`](Self::spawn)
    /// 同实现，单列只为把「core 侧线程保证」的入口对齐四端。
    pub fn spawn_ui(&self, fut: impl Future<Output = ()> + 'static) {
        let _ = tokio_with_wasm::spawn(fut);
    }

    /// Web 无阻塞驱动点：调用即 panic。事件回调一律改用 [`Executor::spawn`] 回投。
    #[allow(dead_code)] // 接口对称预留：Web handler 全程 spawn，不会走到这里。
    pub fn block_on<T>(&self, _fut: impl Future<Output = T>) -> T {
        panic!("block_on is not available on wasm; use spawn to defer the work")
    }
}

/// [`TaskOps`](huiyu_gui_core::platform::TaskOps) 槽的 Web 实现（无状态：JS 事件循环无需句柄）。
///
/// core 的回调并发调度（`app::callback_pump`）经此将「起一个 UI 线程任务」落到
/// `wasm_bindgen_futures::spawn_local` 上。⚠ 本端 `BoxFuture` 不带 `Send`（web-sys 对象
/// `!Send`），而 native 端同一签名要求 `Send`——两条编译路径由 `platform::BoxFuture` 的
/// cfg 别名分别成立，core 侧代码因此四端同形。
pub struct UiTaskOps;

impl huiyu_gui_core::platform::TaskOps for UiTaskOps {
    fn spawn_ui(&self, fut: huiyu_gui_core::platform::BoxFuture<()>) {
        // 本端 Executor 无状态（`new()` 即返回单元结构，零成本、会被内联），转发过去可让
        // 「wasm 上起 UI 任务」只保留一处实现，与 handler 侧 `self.executor.spawn` 同源。
        Executor::new().spawn_ui(fut);
    }
}
