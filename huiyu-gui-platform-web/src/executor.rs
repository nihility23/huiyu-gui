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

    /// Web 无阻塞驱动点：调用即 panic。事件回调一律改用 [`Executor::spawn`] 回投。
    #[allow(dead_code)] // 接口对称预留：Web handler 全程 spawn，不会走到这里。
    pub fn block_on<T>(&self, _fut: impl Future<Output = T>) -> T {
        panic!("block_on is not available on wasm; use spawn to defer the work")
    }
}
