//! 帧布局模块
//! 提供帧堆叠布局功能，所有子组件堆叠在左上角，后添加的组件覆盖前面的组件

use crate::component::layout::layout_base::{Layout, LayoutBase};

/// 帧布局结构体
/// 将所有子组件以堆叠的方式排列，每个新添加的组件都会覆盖在前一个组件之上
/// 常用于需要在同一位置显示多个组件的场景（如加载动画覆盖在内容上）
pub struct FrameLayout{
    /// 布局基础属性，包含尺寸、边距、内边距等通用属性
    pub layout_base: LayoutBase,
    /// 存储的布局元素列表
    #[allow(dead_code)]
    layout_vec: Vec<Layout>,
}