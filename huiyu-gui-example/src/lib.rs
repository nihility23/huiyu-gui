//! Huiyu GUI 示例库：桌面 / Web(WASM) / Android 三端共享的应用装配。
//!
//! [`view`] 模块内含各 `#[view]` 视图——宏在编译期把对应 `.ui` 内容内嵌并经注册表登记，
//! 因此三端产物都不依赖运行期的 `.ui` 文件系统。三端入口都经 [`configure`] 完成主题与
//! 起始视图设置，差异只在平台初始化部分：
//! - 桌面（[`run_desktop`]，由 `src/main.rs` 的 `main()` 调用）：初始化日志后交
//!   `huiyu-gui-platform-desktop::run()` 阻塞运行。
//! - Web（[`web`]）：`#[wasm_bindgen(start)]` 注入内嵌资源后调
//!   `huiyu-gui-platform-web::start()`（内部 `spawn_app` 非阻塞，立即返回）。
//! - Android（[`android`]）：`android_main` 把 `AndroidApp` 交给
//!   `huiyu-gui-platform-android::run()`。

pub mod view;

/// 编译期内嵌资源装配（Web / Android 共用；桌面走文件系统 provider 不需要）。
#[cfg(any(target_arch = "wasm32", target_os = "android"))]
mod assets;

use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::theme::{light_theme, register_theme, set_theme_by_type, Color, ThemeType};

/// 配置浅色主题、注册示例 "rose" 主题、设定起始视图（三端共用）。
///
/// 示例界面均为浅色设计，切到浅色主题避免 Input/Select/TextArea/滚动条沿用默认深灰
/// 而呈现近黑。"rose" 演示【Rust 侧扩展自定义主题】：以浅色为基准改几处关键色后按名注册，
/// 运行时可用 `set_theme_by_name("rose")` 切换（见 launcher 视图的主题按钮）。
fn configure(app: &mut Application) {
    set_theme_by_type(ThemeType::Light);

    let mut rose = light_theme();
    rose.primary_color = Color::rgb(233, 30, 99);
    rose.surface_color = Color::rgb(255, 245, 248);
    rose.background_color = Color::rgb(252, 228, 236);
    rose.on_surface_color = Color::rgb(60, 20, 35);
    rose.on_background_color = Color::rgb(60, 20, 35);
    rose.label_text_color = Color::rgb(60, 20, 35);
    rose.border_color = Color::rgb(240, 180, 200);
    register_theme("rose", rose);

    app.set_start_view("ac/launcher");
}

/// 桌面入口逻辑：初始化日志 → 装配应用 → 阻塞运行事件循环。
///
/// 仅原生（非 Web / 非 Android）编译——依赖 `tracing_subscriber` 与各 sys-* 后端能力。
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn run_desktop() {
    // 诊断需要：把过滤级别拉到 DEBUG（项目约定日志使用 debug! 宏，INFO 会过滤掉诊断信息）。
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    tracing::debug!("Starting Huiyu GUI Example");

    let app = Application::new();
    configure(&mut *app);
    // 事件循环接缝已拆出到平台 backend 成员（原 app.run()）。
    huiyu_gui_platform_desktop::run();
}

/// Web(WASM) 入口。
#[cfg(target_arch = "wasm32")]
pub mod web;

/// Android 入口。
#[cfg(target_os = "android")]
pub mod android;
