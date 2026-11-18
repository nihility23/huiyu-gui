//! 回调取消的公开门面（M81 · A3 + A5 + C1 + C3）。
//!
//! ## 为什么单独开一个模块
//!
//! 取消链本身住在 `app::callback_pump`（`pub(crate)`），因为那里全是调度器私有物：队列、探针、
//! 令牌表、看门狗入口。业务能看见的只有三样东西，把它们抬到 `pub` 就等于把整个泵也邀请进
//! 公开 API，后来任何一次内部重构都成了破坏性变更。故这里只做 **re-export**：
//!
//! - [`CancelHandle`]：回调体内取到的句柄，`is_cancelled()` / `cancelled().await` / `view_id()`；
//! - [`current_cancel_handle`]：唯一取法，作用域外恒为 `None`；
//! - [`CancelScope`]：登记式清理，被 drop 时若令牌已置位就执行闭包；
//! - [`CancelReport`]（M83）：一次取消丢掉了多少积压、当时停在哪，供业务补偿。
//!
//! 前三者背后是**同一条** M79 取消链（同一个 `Arc<CancelToken>`），M81 没有新增第二套取消机制，
//! 也没有新增事件类型或消息变体——看门狗怎么触发，这里就怎么被感知。M83 只补了「取消范围」
//! 与「丢弃回执」两件事：定向取消的调用入口在 `global_api::cancel_view_callbacks`，回执的取走
//! 入口在 `global_api::take_cancel_reports`（两者都转发回本模块的同名数据）。
//!
//! ## 业务怎么用
//!
//! ```ignore
//! use huiyu_gui_core::app::cancellation::{current_cancel_handle, CancelScope};
//!
//! #[callback]
//! async fn on_import(&mut self) {
//!     // ① 登记回滚：本轮被取消就执行（正常返回则静默）
//!     let _rollback = CancelScope::new(|| reset_import_state());
//!     // ② 长活儿里在让出点上自查，尽早收摊而不是干完再被丢弃
//!     let handle = current_cancel_handle();
//!     for chunk in chunks {
//!         if handle.as_ref().is_some_and(|h| h.is_cancelled()) { return; }
//!         process(chunk).await;
//!     }
//! }
//! ```
//!
//! ## 边界（与模块头一致，不重复夸大）
//!
//! 取消是**协作式**的：句柄让业务有机会在让出点提前退出，无法打断同步死循环（那条路上
//! `select!` 的取消分支压根没机会被 poll，见 `callback_pump` 模块头 M79 边界）。
//! `CancelScope` 的清理依赖 M79·G2「取消即 drop 本轮 future」，因此闭包必须自己保证幂等与
//! 快速——它跑在回调任务的最后一个 poll 上，卡住它就是又一次停摆。

pub use super::callback_pump::{current_cancel_handle, CancelHandle, CancelReport, CancelScope};
