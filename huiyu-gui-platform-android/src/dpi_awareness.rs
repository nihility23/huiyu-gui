//! 进程 DPI 感知声明——Android 成员内的 no-op 占位。
//!
//! Windows 的 Per-Monitor V2 声明逻辑与 Android 无关；为与
//! huiyu-gui-platform-desktop 的 `run()` 调用点保持逐行一致，此处保留同名
//! 空实现。完整 Windows 实现见桌面成员 `src/dpi_awareness.rs`。

/// Android：无操作（Android 的 DPI 由系统按 displayMetrics 上报，winit 直接给出真实 scale_factor）。
pub fn set_process_dpi_aware() {}
