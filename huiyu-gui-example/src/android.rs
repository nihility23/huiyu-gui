//! Android 入口。
//!
//! `android-activity`（native-activity 模式）把 Rust `cdylib` 装进 APK 后，由系统回调
//! 导出的 [`android_main`]。流程与桌面一致，差异仅在事件循环构建经平台 backend 成员：
//! 1. `android_main` 收到的 [`AndroidApp`] 直接交给 [`huiyu_gui_platform_android::run`]
//!    （其内部用 `EventLoopBuilderExtAndroid::with_android_app` 构建事件循环，替代原
//!    core 的 `set_android_app` + `ANDROID_APP` static）；
//! 2. 无文件系统工作目录概念，资源同 Web 走编译期 `include_bytes!` 内嵌（见 `crate::assets`）。
//!
//! ✅ 已通过 `cargo check -p huiyu-gui-example --target aarch64-linux-android` 编译验证；
//!   本机无 NDK，未做真实链接与设备运行。构建配方见仓库根 `ReadMe.md` 的「§10.3 Android」。

use android_activity::AndroidApp;
use huiyu_gui_core::app::app::Application;

/// Android 程序入口：由 `android-activity` 的 native-activity 胶水在进程启动时调用。
/// （edition 2024 要求 `#[unsafe(no_mangle)]`；android-activity 0.6 官方范式即导出
/// 名为 `android_main` 的符号并接收类型化 `AndroidApp`。）
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    crate::assets::install_embedded_assets();

    let application = Application::new();
    super::configure(&mut *application);
    // 把 AndroidApp 交给平台 backend 构建事件循环并阻塞运行（替代原 set_android_app + run）。
    huiyu_gui_platform_android::run(app);
}
