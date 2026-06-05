//! 组件操作 trait 模块
//! 定义了 UI 组件的各种交互能力 trait，包括：
//! - 可聚焦（focusable）
//! - 可悬停（hoverable）
//! - 可拖拽（dragable）
//! - 可点击（clickable）
//! - 光标操作（cursor）
//! - 可触摸（touchable）
//! - 可绘制（drawable）

pub mod focusable;
pub mod hoverable;
pub mod dragable;
pub mod clickable;
pub mod cursor;
pub mod touchable;
pub mod drawable;
