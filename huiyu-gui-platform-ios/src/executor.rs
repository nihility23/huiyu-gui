//! 原生执行器（与 huiyu-gui-platform-desktop / -android 的 executor.rs 内容一致）。
//!
//! 把「异步运行时的创建 / 任务 spawn / 阻塞驱动未来」这一**平台强相关**动作从
//! [`Application`](huiyu_gui_core::app::app::Application) 事件循环中抽离出来：
//!
//! - **原生**（桌面 Windows/Linux/macOS、Android 与 iOS）：多线程 tokio [`Runtime`]，
//!   `block_on` 合法——winit 回调运行在独立于 tokio worker 的线程上，可在回调线程内
//!   阻塞式驱动一个未来至完成。此路径与桌面/android 完全一致。
//!
//! host（非 ios）编译时本模块整体不参与（lib.rs 已按 target 门控），允许视为 dead_code。
#![allow(dead_code)]

use std::future::Future;

/// 原生执行器：持有一个多线程 tokio [`Runtime`]。
pub struct Executor {
    rt: tokio::runtime::Runtime,
}

impl Executor {
    /// 创建默认多线程运行时（等价于 `Runtime::new().unwrap()`）。
    pub fn new() -> Self {
        Self {
            rt: tokio::runtime::Runtime::new()
                .expect("failed to create tokio runtime"),
        }
    }

    /// 在运行时上后台派发一个任务（丢弃句柄）。
    pub fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let _ = self.rt.spawn(fut);
    }

    /// 在当前线程阻塞驱动一个未来直至完成。
    pub fn block_on<T>(&self, fut: impl Future<Output = T>) -> T {
        self.rt.block_on(fut)
    }
}
