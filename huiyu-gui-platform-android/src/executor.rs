//! 原生执行器（从 huiyu-gui-core `app/executor.rs` 的 native 分支逐行迁入）。
//!
//! 把「异步运行时的创建 / 任务 spawn / 阻塞驱动未来」这一**平台强相关**动作从
//! [`Application`](huiyu_gui_core::app::app::Application) 事件循环中抽离出来：
//!
//! - **原生**（桌面 Windows/Linux/macOS 与 Android）：多线程 tokio [`Runtime`]，
//!   `block_on` 合法——winit 回调运行在独立于 tokio worker 的平台上，可在回调线程内
//!   阻塞式驱动一个未来至完成。此路径与改造前行为完全一致（`Runtime::new()` + `spawn` + `block_on`）。
//!
//! ⚠ 与 huiyu-gui-platform-desktop 的 executor.rs 保持同步（内容完全一致）。
//!
//! host（非 android）编译时本模块整体不参与事件循环（lib.rs 已按 target 门控），
//! 保留供 android 目标使用，故允许 host 下视为 dead_code。
#![allow(dead_code)]

use std::future::Future;

/// 原生执行器：持有一个多线程 tokio [`Runtime`]。
///
/// 行为与改造前 `Application` 直接持有 `Runtime` 完全一致。
pub struct Executor {
    rt: tokio::runtime::Runtime,
}

impl Executor {
    /// 创建默认多线程运行时（等价于原 `Runtime::new().unwrap()`）。
    pub fn new() -> Self {
        Self {
            rt: tokio::runtime::Runtime::new()
                .expect("failed to create tokio runtime"),
        }
    }

    /// 在运行时上后台派发一个任务（丢弃句柄，与原 `runtime.spawn` 行为一致）。
    pub fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let _ = self.rt.spawn(fut);
    }

    /// 在当前线程阻塞驱动一个未来直至完成（等价于原 `runtime.block_on`）。
    pub fn block_on<T>(&self, fut: impl Future<Output = T>) -> T {
        self.rt.block_on(fut)
    }
}
