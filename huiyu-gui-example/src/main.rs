//! Huiyu GUI 示例应用程序入口
//! 
//! 本文件是 Huiyu GUI 框架的示例程序入口点，
//! 演示如何初始化应用程序、配置日志系统并启动主循环。
//! 
//! # 功能说明
//! - 初始化 tracing 日志订阅器，设置日志级别为 debug
//! - 创建 Application 实例并设置起始视图
//! - 启动应用程序主循环

// Windows GUI 子系统：双击 exe 时不弹控制台黑窗口。
// 日志仍写 stdout——调试时在终端用重定向捕获（如 `exe *> app.log`），
// 直接双击运行则静默丢弃，不影响 GUI 显示。
#![cfg_attr(windows, windows_subsystem = "windows")]

mod view;

use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::theme::{set_theme_by_type, register_theme, light_theme, ThemeType, Color};

/// 应用程序主函数
/// 
/// 负责初始化日志系统、创建应用实例并启动运行循环。
/// 程序启动后会显示 ac/examples_home 视图作为初始界面。
fn main() {
    // 诊断需要：临时把过滤级别拉到 DEBUG，便于看到 ScrollView 内部的
    // [SV_CLICK_*] 点击命中日志（项目约定日志使用 debug! 宏，INFO 会过滤掉所有诊断信息）。
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    tracing::debug!("Starting Huiyu GUI Example");
    
    let app = Application::new();
    // 示例界面均为浅色设计，切换到浅色主题，避免 Input/Select/TextArea/滚动条
    // 沿用默认深灰主题而呈现为深色/近黑（如 Select 下拉面板、ScrollView 滚动条）。
    set_theme_by_type(ThemeType::Light);

    // 演示【Rust 侧扩展自定义主题】：克隆浅色主题为基准，改几处关键色后按名注册为 "rose"。
    // 注册即可在运行时用 set_theme_by_name("rose") 切换（见 launcher 视图的主题按钮）。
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
    app.run();
}
