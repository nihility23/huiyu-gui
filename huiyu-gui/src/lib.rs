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

// 平台 backend 成员（事件循环接缝）按对应 feature 转接：应用侧经门面即可拿到
// `run()`/`start()` 入口。各成员内部已按 target 短路，非匹配目标下为空壳。
#[cfg(any(feature = "windows", feature = "linux", feature = "mac"))]
pub use huiyu_gui_platform_desktop as platform_desktop;
#[cfg(feature = "android")]
pub use huiyu_gui_platform_android as platform_android;
#[cfg(feature = "web")]
pub use huiyu_gui_platform_web as platform_web;
