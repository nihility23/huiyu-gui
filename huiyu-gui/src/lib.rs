//! # HuiYu GUI 库根模块
//!
//! 本模块作为 HuiYu GUI 框架的统一入口，重新导出所有子 crate 的公共 API，
//! 包括通用基础库、核心库、图形库、过程宏、渲染引擎和 UI 组件库。

pub use huiyu_gui_common;
/// 通用基础库，提供值类型、错误处理、工具函数等公共基础设施
pub use huiyu_gui_core;
/// GUI 核心库
pub use huiyu_gui_graphics;
pub use huiyu_gui_macros;
pub use huiyu_gui_render_tiny_skia;
pub use huiyu_gui_ui;
