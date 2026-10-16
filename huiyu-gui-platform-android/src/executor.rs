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
use std::sync::Arc;

/// 原生执行器：持有一个多线程 tokio [`Runtime`]。
///
/// 行为与改造前 `Application` 直接持有 `Runtime` 完全一致。
pub struct Executor {
    rt: Arc<tokio::runtime::Runtime>,
}

impl Executor {
    /// 创建默认多线程运行时（等价于原 `Runtime::new().unwrap()`）。
    pub fn new() -> Self {
        Self {
            rt: Arc::new(
                tokio::runtime::Runtime::new()
                    .expect("failed to create tokio runtime"),
            ),
        }
    }

    /// 在运行时上后台派发一个任务（丢弃句柄，与原 `runtime.spawn` 行为一致）。
    ///
    /// ⚠ 多线程 Runtime 下任务 yield 后可能被其它 worker 窃取续跑、**迁移线程**——
    /// 凡依赖 `thread_local!` 状态的长生命周期循环一律不得走本方法，改用
    /// [`runtime`](Self::runtime)() 取句柄后在专用线程 `block_on` 钉死（见 lib.rs UI 循环）。
    pub fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let _ = self.rt.spawn(fut);
    }

    /// 在当前线程阻塞驱动一个未来直至完成（等价于原 `runtime.block_on`）。
    pub fn block_on<T>(&self, fut: impl Future<Output = T>) -> T {
        self.rt.block_on(fut)
    }

    /// 运行时句柄：取 `Arc<Runtime>` 供外部**专用线程** `block_on` 持续驱动长生命周期未来。
    ///
    /// UI 消息循环必须钉死在单一线程：core 的 `scrollview` / `rich_text` 与示例视图
    /// （`evenodd_mask`、`mouse_area_demo`）均以 `thread_local!` 维护交互态，隐含
    /// 「所有回调跑在同一 UI 线程」的契约。若把循环 `spawn` 为多线程 Runtime 的任务，
    /// 其在 `recv().await` 让出后可能被别的 worker 窃取续跑，thread_local 状态随之在
    /// worker 间分裂——表现为拖拽松开回弹、滚轮时小球两位置交替跳动、悬停高亮闪没。
    /// `Runtime::block_on` 驱动的未来**永不迁移线程**，专用线程即恢复单线程契约。
    pub fn runtime(&self) -> Arc<tokio::runtime::Runtime> {
        self.rt.clone()
    }
}
