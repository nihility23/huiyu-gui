//! Huiyu GUI Designer —— 桌面入口（首期：设备调试工作台）。
//!
//! 定位见 Roadmap M9·F（设备调试工作台先行批次）与实施计划：
//! 本 crate 仅桌面 bin（不进三端发布链路），启动页 `ui/main` 为设备工作台；
//! 后续 WYSIWYG 编辑器切片（项目浏览/只读预览）与打包流水线在本壳内逐批上装。
//!
//! `.ui` 资源随本 crate 归档于 `assets/ui/`（`#[view]` 宏经 CARGO_MANIFEST_DIR 父目录未命中时
//! 回退 crate 自身 `assets/` 解析），桌面走运行期文件系统资源，无需 build.rs 内嵌。

// `#[callback]` 方法由 DSL `@event` 字符串名经宏生成的分发表调用，编译器看不到直接引用，
// dead_code 全部误报（lib crate 的 example 靠 pub 豁免，bin 无此待遇）。
// 至于 app_main! 展开体内的 `cfg(hygui_embedded_assets)`：已由本 crate 的 build.rs 调
// `huiyu_gui_build::register_embedded_asset_cfg()` 登记（advice §11），无需再 allow 该 lint。
#![allow(dead_code)]

mod device;
mod design;
mod canvas;
mod project;
mod i18n_extract;
mod runner;
mod view;

use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::theme::{set_theme_by_type, ThemeType};

/// 装配：深色主题（IDE 工作台风格）+ 声明框架常驻导航层（左侧 48px Activity Bar）。
fn configure(_app: &mut Application) {
    set_theme_by_type(ThemeType::DarkGray);
    // 常驻导航层（Rail）：由框架独占、跨导航不销毁，停靠左侧 48px 条带；
    // 首次有真实窗口尺寸时框架按此规格惰性构建 `ui/rail` 视图并自动让内容内缩。
    global_api::set_persistent_layer("ui/rail", global_api::Dock::Left(48.0));
    // rail 高亮映射（本应用业务约定，框架不内置）：导航到某内容视图时点亮 Activity Bar 对应按钮。
    global_api::register_rail_active_key("ui/welcome", "welcome");
    global_api::register_rail_active_key("ui/main", "edit");
    global_api::register_rail_active_key("ui/designer", "designer");
    global_api::register_rail_active_key("ui/wizard", "wizard");
}

/// 桌面日志初始化：开发工具保留控制台，日志直接可见（不打 windows_subsystem）。
fn init_logging() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    tracing::info!("Starting Huiyu Studio (IDE workbench)");
}

huiyu_gui::app_main! {
    start_view = "ui/welcome",
    configure = crate::configure,
    desktop_setup = crate::init_logging,
}

fn main() {
    desktop_main();
}
