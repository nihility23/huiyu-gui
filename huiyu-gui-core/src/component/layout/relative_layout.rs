//! 相对布局模块
//! 提供基于相对位置关系的布局功能，子组件可以相对于父容器或其他子组件进行定位

use crate::component::layout::layout_base::LayoutBase;

/// 相对布局结构体
/// 允许子组件指定相对于父容器边界或其他兄弟组件的位置
/// 提供灵活的定位方式，适合复杂界面的构建
pub struct RelativeLayout{
    /// 布局基础属性，包含尺寸、边距、内边距等通用属性
    pub layout_base: LayoutBase,
}