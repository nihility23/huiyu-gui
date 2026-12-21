//! Huiyu GUI 示例——桌面可执行入口。
//!
//! 应用装配与四端入口由门面 `app_main!` 在 `src/lib.rs` 生成 `desktop_main()`，
//! 本 bin 仅一行 `app_main_bin!` 生成 `fn main()`（含跨平台 cfg 分派）。
//! Windows 双击不弹控制台由框架托管的 build.rs 注入 `/SUBSYSTEM:WINDOWS` 实现，
//! 无需 crate 级 attribute（该 attribute 是 Rust 硬限制、无法由宏产生）。

huiyu_gui::app_main_bin!(huiyu_gui_example);
