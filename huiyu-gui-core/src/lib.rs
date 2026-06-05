//! huiyu-gui 核心库
//! 
//! 本库是辉宇 GUI 框架的核心模块，提供了应用生命周期管理、窗口管理、
//! 事件系统、组件系统、UI 渲染、主题管理等基础功能。
//! 
//! 主要模块包括：
//! - `app`：应用程序入口与主循环管理
//! - `window`：窗口创建与管理
//! - `event`：事件类型定义与分发
//! - `component`：UI 组件体系
//! - `ui`：视图树构建与 Widget 工厂
//! - `theme`：全局主题配置与管理
//! - `common`：通用工具（DPI、布局、全局状态等）
//! - `operation`：操作指令定义

pub use async_trait;
pub use ctor;
pub mod window;
pub mod common;
pub mod operation;
pub mod app;
pub mod event;
pub mod component;
pub mod ui;
pub mod theme;

