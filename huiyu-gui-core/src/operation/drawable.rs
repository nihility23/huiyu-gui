//! 可绘制组件 trait
//! 定义了 UI 组件的绘制生命周期：测量、布局、绘制三步骤

use huiyu_gui_ui::style::position::Position;
use huiyu_gui_ui::style::size::Size;
use crate::component::layout::layout_base::LayoutMode;

/// 可绘制 trait
/// 定义了 UI 组件的核心绘制接口，遵循测量-布局-绘制的流程
pub trait Drawable{
    /// 测量阶段：计算组件所需的尺寸
    /// 
    /// # 参数
    /// - `width_mode`: 宽度约束模式
    /// - `height_mode`: 高度约束模式
    /// 
    /// # 返回值
    /// 返回计算得到的组件尺寸
    // 绘图三部曲
    fn measure(&mut self, width_mode: LayoutMode, height_mode: LayoutMode)->Size;

    /// 布局阶段：确定组件的位置
    /// 
    /// # 返回值
    /// 返回组件的布局位置
    fn layout(&mut self)->Position;

    /// 绘制阶段：将组件渲染到屏幕上
    fn draw(&mut self);
}