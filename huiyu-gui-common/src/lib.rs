//! # huiyu-gui-common 通用基础库
//!
//! 提供 GUI 框架所需的公共基础设施，包括：
//! - **Value**：统一的动态值类型系统
//! - **error**：错误类型定义与处理
//! - **util**：工具函数集合（字符串、时间、字体加载等）

/// 错误处理模块
pub mod error;
/// 工具函数模块（包含字符串、时间、字体等工具）
pub mod util;
/// 统一的动态值类型定义
pub mod value;
/// 资源提供者抽象（跨平台字体/图片/资源加载）
pub mod asset;

/// 导出 Value 类型供外部使用
pub use value::Value;