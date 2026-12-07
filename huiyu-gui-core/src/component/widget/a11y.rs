//!  无障碍**数据面**（仅树查询，不做平台桥接）。
//!
//! 提供 [`A11yNode`] 结构体——[`crate::component::widget::WidgetRegistry::query_accessibility_tree`] /
//! [`crate::common::global_api::query_accessibility_tree`] 从视图源组件树遍历产出的节点形态。
//! 消费点在 `widget_trait.rs`（遍历 builder `build_a11y_nodes`），属性口径见该处与
//! `documents/zh/accessibility.md`。
//!
//! 边界（诚实标注）：本模块**只描述**可访问性树的数据结构，不接入任何平台原生无障碍桥
//! （UIA / macOS AX / ATK 均**显式不做**，属 roadmap 边界）。故本结构体是无障碍语义的
//! **只读快照**，供无头测试断言与后续桥接层消费，不驱动屏幕阅读器。

/// 无障碍树的一个节点（源组件树的可访问性投影）。
#[derive(Clone, Debug, PartialEq)]
pub struct A11yNode {
    /// 角色：取 `accessible-role`，否则按标签默认映射（见 `default_a11y_role`），兜底 `generic`。
    pub role: String,
    /// 可访问名称：取 `accessible-name`，否则回退 `text`/`label`/`title` 属性；均无则 `None`。
    pub name: Option<String>,
    /// 是否可用：读 `enabled`（缺省 `true`）与 `disabled`（缺省 `false`）。禁用件**仍进树**、仅带此状态位。
    pub enabled: bool,
    /// 是否可见：读 `hidden`/`visible`（框架级显隐口径），仅作状态位、不剔除节点。
    pub visible: bool,
    /// 是否被 `accessible-hidden` 排除。**恒为 `false`**——命中 `accessible-hidden: true` 的
    /// 节点连同其整棵子树已在遍历阶段被剔除（判据 4），故出现在结果里的节点此位必为 `false`。
    /// 保留字段以对齐无障碍 API 语义、供后续桥接层复用，不承载独立逻辑。
    pub hidden_from_a11y: bool,
    /// 子节点（保持源树前序结构）。
    pub children: Vec<A11yNode>,
}
