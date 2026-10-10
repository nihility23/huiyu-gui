//! 跨平台时间源。
//!
//! `std::time::Instant` / `SystemTime` 在 `wasm32-unknown-unknown` 上**一调用即 panic**
//! （"time not implemented on this platform"）。而 Web 侧的动画调度（carousel/notification/
//! tooltip/video）、滚动惯性、事件节流、present 耗时测量与日期组件的"今天"都依赖这些 API，
//! 任何一处漏换都会在第一帧打死事件循环。故 wasm 目标统一改用 `web-time`
//! （基于 `performance.now()` / `Date.now()` 的 drop-in 同型替代，含 `UNIX_EPOCH`）；
//! 原生目标维持 `std::time`，行为零变化。
//!
//! 用法：需要 `Instant`/`SystemTime`/`UNIX_EPOCH` 的模块不要直接 `use std::time::…`，
//! 一律 `use crate::common::time_compat::…`（`Duration` 为纯算术，wasm 可安全使用 std）。

#[cfg(not(target_arch = "wasm32"))]
pub use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[cfg(target_arch = "wasm32")]
pub use web_time::{Instant, SystemTime, UNIX_EPOCH};
