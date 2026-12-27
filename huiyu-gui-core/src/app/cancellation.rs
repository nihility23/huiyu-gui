//! 回调取消的公开门面（+ A5 + C1 + C3）。
//!
//! ## 为什么单独开一个模块
//!
//! 取消链本身住在 `app::callback_pump`（`pub(crate)`），因为那里全是调度器私有物：队列、探针、
//! 令牌表、看门狗入口。业务能看见的只有列在下面这几样东西，把它们抬到 `pub` 就等于把整个泵也邀请进
//! 公开 API，后来任何一次内部重构都成了破坏性变更。故这里只做 **re-export**：
//!
//! - [`CancelHandle`]：回调体内取到的句柄，`is_cancelled()` / `cancelled().await` / `view_id()`，
//!   以及  的现场回传 `last_cancel()` / `last_phase()` / `rounds()`；
//! - [`current_cancel_handle`]：唯一取法，作用域外恒为 `None`；
//! - [`CancelScope`]：登记式清理，被 drop 时若令牌已置位就执行闭包； 起它还能挂
//!   **超时预算**（[`CancelScope::deadline`] 只挂预算、[`CancelScope::arm_deadline`] 追加/续期）；
//! - [`CancelReport`]：一次取消丢掉了多少积压、当时停在哪，供业务补偿。
//!
//! 四者背后是**同一条**  取消链（同一个 `Arc<CancelToken>`）， 没有新增第二套取消机制，
//! 也没有新增事件类型或消息变体——看门狗怎么触发，这里就怎么被感知；G4 的预算到点也只是把
//! 同一个令牌置位一次，于是 `Drop` / `is_cancelled()` / 泵的 `select!` 三侧读到同一个事实。
//!  补了「取消范围」与「丢弃回执」，G5 则把同一份回执队列开了第二个读取口（peek）。定向取消
//! 的调用入口在 `global_api::cancel_view_callbacks`，回执的取走入口在 `global_api::take_cancel_reports`
//! （两者都转发回本模块的同名数据）。
//!
//! ## 业务怎么用
//!
//! ```ignore
//! use huiyu_gui_core::app::cancellation::{current_cancel_handle, CancelScope};
//!
//! #[callback]
//! async fn on_import(&mut self) {
//!     // ① 登记回滚 + 本轮超时预算：正常返回两者都静默，超预算或被取消才回滚
//!     let mut scope = CancelScope::new(|| reset_import_state()).expect("在回调体内一定拿得到");
//!     scope.arm_deadline(2_000); // 「这次导入最多值 2 秒」，不必等看门狗的全局阈值
//!     // ② 长活儿里在让出点上自查，尽早收摊而不是干完再被丢弃
//!     let handle = current_cancel_handle();
//!     for chunk in chunks {
//!         if handle.as_ref().is_some_and(|h| h.is_cancelled()) { return; }
//!         process(chunk).await;
//!     }
//! }
//!
//! #[callback]
//! async fn on_next_click(&mut self) {
//!     // ③ 下一轮开头回读「上一轮我断在哪」：补偿策略按档位与轮数分岔（G5）
//!     if let Some(handle) = current_cancel_handle() {
//!         match (handle.last_phase(), handle.rounds()) {
//!             (Some("in-callback"), Some(0)) => restart_from_scratch(),
//!             (Some(_), Some(rounds)) => resume_after(rounds),
//!             _ => {}
//!         }
//!     }
//! }
//! ```
//!
//! ## 边界（与模块头一致，不重复夸大）
//!
//! 取消是**协作式**的：句柄让业务有机会在让出点提前退出，无法打断同步死循环（那条路上
//! `select!` 的取消分支压根没机会被 poll，见 `callback_pump` 模块头  边界）。超时预算同理——
//! 到点只是把令牌置位，**仍要一个让出点**才真的丢弃本轮；全程不 await 的活儿只有看门狗的
//! `HYGUI_CB_WATCHDOG_ABORT` 能收尾。
//! `CancelScope` 的清理依赖 「取消即 drop 本轮 future」，因此闭包必须自己保证幂等与
//! 快速——它跑在回调任务的最后一个 poll 上，卡住它就是又一次停摆。
//! G5 的现场回传与 `take_cancel_reports` 是**同一条回执队列的两个消费口**：业务若已把线索 drain
//! 走，`last_cancel()` 就读不到那条现场了（框架不为此另存一份重复数据）。

pub use super::callback_pump::{
    begin_external_wait, current_cancel_handle, CancelHandle, CancelReport, CancelScope,
    ExternalWaitGuard,
};
