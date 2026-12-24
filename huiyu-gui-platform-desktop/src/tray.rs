//! M36 · 系统托盘 / 通知降级实现的**兼容重导出**（纯 Rust，不引 FFI）。
//!
//! 实现本体已上提至 `huiyu_gui_core::platform::{DegradedTray, DegradedNotification}`，
//! 供桌面 / Web / Android / iOS 四端统一注入，避免各端重复维护同一份内存态逻辑。
//! 本模块保留原公开路径，既有 `huiyu_gui_platform_desktop::tray::DegradedTray` 引用零改动。
//!
//! 约束（用户 2026-12-20 拍板）：不引入 FFI、保持纯 Rust；不接 OS 托盘外壳、不发 OS Toast：
//! - [`DegradedTray`]：内存态托盘模型（图标路径 / tooltip / 菜单 / 点击回调）。
//! - [`DegradedNotification`]：转发到已有应用内 `Notification` 浮层
//!   （`global_api::notification`），不弹系统通知中心。
//!
//! 两者都如实上报 [`CapabilityTier::Degraded`]，门面 `tray_tier()` /
//! `notification_tier()` 据此向页面暴露「降级」态，绝不冒充原生。
//!
//! [`CapabilityTier::Degraded`]: huiyu_gui_core::platform::CapabilityTier::Degraded

pub use huiyu_gui_core::platform::{DegradedNotification, DegradedTray};
