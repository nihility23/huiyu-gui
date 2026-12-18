//! Huiyu GUI UI 模块
//! 
//! 提供用户界面的核心组件，包括布局系统、样式定义、
//! 树形结构解析和组件构建等功能。
//! 
//! # 主要子模块
//! - `layout`: 布局系统和约束管理
//! - `style`: 样式定义（颜色、边框、间距等）
//! - `tree`: UI 树形结构的解析和管理
//! - `construct`: 组件构建工具

pub mod layout;
pub mod style;
pub mod tree;
pub mod construct;
/// 统一降级诊断出口（advice §85）：把「写了 DSL 却不生效」的静默失效收敛到单一出口 + 去重。
pub mod degrade;