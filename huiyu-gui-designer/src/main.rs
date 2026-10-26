//! Huiyu GUI Designer —— 桌面入口（首期：设备调试工作台）。
//!
//! 定位见 Roadmap M9·F（设备调试工作台先行批次）与实施计划：
//! 本 crate 仅桌面 bin（不进三端发布链路），启动页 `designer/main` 为设备工作台；
//! 后续 WYSIWYG 编辑器切片（项目浏览/只读预览）与打包流水线在本壳内逐批上装。
//!
//! `.ui` 资源按工程惯例统一放仓根 `assets/`（`#[view]` 宏经 CARGO_MANIFEST_DIR 父目录解析），
//! 桌面走运行期文件系统资源，无需 build.rs 内嵌。

// 消音两项必然误报：① `#[callback]` 方法由 DSL `@event` 字符串名经宏生成的分发表调用，
// 编译器看不到直接引用，dead_code 全部误报（lib crate 的 example 靠 pub 豁免，bin 无此待遇）；
// ② app_main! 展开体内的 `cfg(hygui_embedded_assets)` 由 build.rs 置位，本 crate 无 build.rs。
#![allow(dead_code, unexpected_cfgs)]

mod device;
mod view;

use huiyu_gui::core::app::app::Application;
use huiyu_gui::core::theme::{set_theme_by_type, ThemeType};

/// 装配：浅色主题（工作台卡片风格与示例中心一致）。
fn configure(_app: &mut Application) {
    set_theme_by_type(ThemeType::Light);
}

/// 桌面日志初始化：开发工具保留控制台，日志直接可见（不打 windows_subsystem）。
fn init_logging() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    tracing::info!("Starting Huiyu GUI Designer (device workbench)");
}

huiyu_gui::app_main! {
    start_view = "designer/main",
    configure = crate::configure,
    desktop_setup = crate::init_logging,
}

fn main() {
    desktop_main();
}
