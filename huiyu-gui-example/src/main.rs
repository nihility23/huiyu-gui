//! Huiyu GUI 示例——桌面可执行入口。
//!
//! 应用装配与三端入口（桌面/Web/Android）已统一收敛到门面 `app_main!` 宏，在库 crate
//! `src/lib.rs` 一次调用生成。本文件仅保留桌面 bin 无法进宏的 crate 级外壳：`main()` 转调
//! 宏生成的 [`desktop_main`]，Windows 下隐藏控制台黑窗。

// Windows GUI 子系统：双击 exe 时不弹控制台黑窗口。
// 日志仍写 stdout——调试时在终端用重定向捕获（如 `exe *> app.log`），
// 直接双击运行则静默丢弃，不影响 GUI 显示。
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    // Web/Android/iOS 不走 bin 入口（wasm 用 cdylib 的 #[wasm_bindgen(start)]，Android 用
    // android_main，iOS 由 Xcode 壳调 huiyu_ios_main，均由 lib.rs 的 app_main! 生成）。
    // 本 bin 仅在桌面目标下有效。
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    huiyu_gui_example::desktop_main();
    #[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
    {}
}
