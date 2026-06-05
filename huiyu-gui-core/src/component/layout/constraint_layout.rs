//! 约束布局模块
//! 提供基于约束条件的布局功能，允许子组件之间建立相对位置关系

use crate::component::layout::layout_base::LayoutBase;

/// 约束布局结构体
/// 通过定义组件之间的约束关系来实现灵活的布局方式
pub struct ConstraintLayout {
    /// 布局基础属性，包含尺寸、边距、内边距等通用属性
    pub layout_base: LayoutBase,
}