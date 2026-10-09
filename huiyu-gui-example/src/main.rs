//! Huiyu GUI 示例——桌面可执行入口。
//!
//! 应用装配逻辑（视图注册 / 主题 / 起始视图 / 事件循环）已收敛到库 crate
//! [`huiyu_gui_example`](huiyu_gui_example) 的 `run_desktop`，Web / Android 入口复用同一库。
//! 本文件只保留桌面 bin 需要的可执行外壳。

// Windows GUI 子系统：双击 exe 时不弹控制台黑窗口。
// 日志仍写 stdout——调试时在终端用重定向捕获（如 `exe *> app.log`），
// 直接双击运行则静默丢弃，不影响 GUI 显示。
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    // Web/Android 不走 bin 入口（wasm 用 cdylib 的 #[wasm_bindgen(start)]，
    // Android 用 android_main），此时本 bin 仅为空壳，不参与实际构建产物。
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    huiyu_gui_example::run_desktop();
    #[cfg(any(target_arch = "wasm32", target_os = "android"))]
    {}
}
