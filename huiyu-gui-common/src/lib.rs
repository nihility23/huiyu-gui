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
/// 国际化翻译表（M36·N1：源串即 key + 回退链 + 极简 flat-TOML 解析）
pub mod i18n;
/// 应用设置持久化（M36·N2：进程级 typed flat-TOML 存储 + 原子写 + 节流；桌面落盘、其它端内存降级）
pub mod settings;

/// 导出 Value 类型供外部使用
pub use value::Value;