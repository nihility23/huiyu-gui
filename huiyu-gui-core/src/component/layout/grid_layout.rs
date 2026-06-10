//! 网格布局模块
//! 提供基于网格系统的布局功能，将空间划分为行和列的网格来组织子组件

use crate::component::layout::layout_base::{LayoutBase, LayoutNode};
use huiyu_gui_ui::layout::layout::WidgetBase;

/// 网格布局结构体
/// 将可用空间按照指定的行数和列数划分成网格单元
/// 子组件可以放置在特定的网格单元格中
pub struct GridLayout{
    /// 布局基础属性，包含尺寸、边距、内边距等通用属性
    pub layout_base: LayoutBase,
    /// 网格的行数
    pub rows: usize,
    /// 网格的列数
    pub cols: usize,
    /// 存储的布局节点列表（可以包含嵌套布局或控件）
    pub components: Vec<LayoutNode>,
}