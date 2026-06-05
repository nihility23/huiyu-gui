//! Huiyu GUI 示例应用程序入口
//! 
//! 本文件是 Huiyu GUI 框架的示例程序入口点，
//! 演示如何初始化应用程序、配置日志系统并启动主循环。
//! 
//! # 功能说明
//! - 初始化 tracing 日志订阅器，设置日志级别为 debug
//! - 创建 Application 实例并设置起始视图
//! - 启动应用程序主循环

mod view;

use huiyu_gui_core::app::app::Application;

/// 应用程序主函数
/// 
/// 负责初始化日志系统、创建应用实例并启动运行循环。
/// 程序启动后会显示 labelw 视图作为初始界面。
fn main() {
    {
        use tracing_subscriber::EnvFilter;
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env().add_directive("debug".parse().unwrap()))
            .init();
    }

    tracing::info!("Starting Huiyu GUI Example");
    
    let app = Application::new();
    app.set_start_view("labelw");
    app.run();
}
