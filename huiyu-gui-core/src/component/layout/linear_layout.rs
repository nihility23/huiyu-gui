//! 线性布局模块
//! 提供线性排列的布局功能，支持水平和垂直两个方向的子组件排列

use crate::component::layout::layout_base::{Layout, LayoutBase, LayoutMode, LayoutNode};
use huiyu_gui_ui::style::orientation::Orientation;
use huiyu_gui_ui::style::position::Position;
use huiyu_gui_ui::style::size::Size;
use crate::operation::drawable::Drawable;

/// 线性布局结构体
/// 将子组件按照水平或垂直方向依次排列
/// 是最常用的布局方式之一，适用于列表、表单等场景
pub struct LinearLayout{
    /// 布局基础属性，包含尺寸、边距、内边距等通用属性
    pub layout_base: LayoutBase,
    /// 布局方向（水平或垂直）
    pub orientation: Orientation,
    /// 存储的布局节点列表（可以包含嵌套布局或控件）
    pub layout_nodes: Vec<LayoutNode>
}

/// 为线性布局实现可绘制接口
impl Drawable for LinearLayout{
    /// 测量布局及其子组件的尺寸
    /// 根据给定的宽度和高度约束模式计算所需的尺寸
    fn measure(&mut self, width_mode: LayoutMode, height_mode: LayoutMode) -> Size {
        // 计算宽高
        
        
        return Size{}
    }

    /// 执行布局操作，确定所有子组件的位置和尺寸
    fn layout(&mut self) -> Position {
        todo!()
    }

    /// 绘制布局及其所有子组件到屏幕上
    fn draw(&mut self) {
        todo!()
    }
}

/// 线性布局的实现方法
impl LinearLayout{
    /// 创建一个新的默认线性布局实例（默认为水平方向）
    pub fn new() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Horizontal,
            layout_nodes : Vec::new(),
            layout_base: Default::default(),
        }
    }

    /// 创建一个垂直方向的线性布局
    pub fn new_vertical_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            layout_nodes : Vec::new(),
            layout_base: Default::default(),
        }
    }

    /// 创建一个水平方向的线性布局
    pub fn new_horizontal_layout() -> LinearLayout{
        LinearLayout{
            orientation: Orientation::Vertical,
            layout_nodes : Vec::new(),
            layout_base: Default::default(),
        }
    }

    /// 设置布局的方向（水平或垂直）
    pub fn set_orientation(mut self, orientation: Orientation)->Self{
        self.orientation = orientation;
        self
    }

    /// 设置布局的基础属性
    pub fn set_layout(mut self, layout_base: LayoutBase)->Self{
        self.layout_base = layout_base;
        self
    }
}