//! 绝对布局模块
//! 提供基于绝对坐标定位的布局功能，子组件可以通过指定精确位置进行放置

use winit::dpi::Position;
use crate::component::layout::layout_base::LayoutBase;

/// 绝对布局结构体
/// 使用绝对坐标系统来定位子组件，每个子组件需要指定具体的x、y坐标
pub struct AbsoluteLayout {
    /// 布局基础属性，包含尺寸、边距、内边距等通用属性
    pub layout_base: LayoutBase,
    /// 布局的位置坐标
    pub position: Position,
}