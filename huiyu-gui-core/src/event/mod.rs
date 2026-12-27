//! 事件系统模块
//! 包含 GUI 应用中使用的各种事件类型定义，包括：
//! - 键盘事件（keyboard）
//! - 鼠标事件（mouse）
//! - 触摸事件（touch）
//! - 拖拽事件（drag）
//! - 通用事件类型（event）
//! - 事件回调处理（callback）

pub mod keyboard;
pub mod mouse;
pub mod touch;
pub mod drag;
pub mod gesture;
// 保留历史公共路径，不重命名模块
#[allow(clippy::module_inception)]
pub mod event;
pub mod callback;

pub use event::*;
pub use callback::*;
/// 键盘组合键强类型：`Shortcut` / `ShortcutKey`。
pub use keyboard::{Shortcut, ShortcutKey, ShortcutParseError};
