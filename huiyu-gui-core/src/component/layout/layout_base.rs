//! 布局基础模块
//! 定义布局系统的基础类型和枚举，包括布局类型、布局节点、基础属性等核心数据结构

use huiyu_gui_ui::style::bounds::Bounds;
use huiyu_gui_ui::style::gravity::Gravity;
use huiyu_gui_ui::style::margin::Margin;
use huiyu_gui_ui::style::padding::Padding;
use huiyu_gui_ui::style::size::Size;
use crate::component::layout::absolute_layout::AbsoluteLayout;
use crate::component::layout::constraint_layout::ConstraintLayout;
use crate::component::layout::grid_layout::GridLayout;
use crate::component::layout::linear_layout::LinearLayout;
use crate::component::layout::relative_layout::RelativeLayout;
use huiyu_gui_ui::layout::layout::WidgetBase;

/// 布局类型枚举
/// 定义系统中支持的所有布局类型
pub enum Layout{
    /// 线性布局（水平或垂直方向排列子组件）
    LinearLayout(LinearLayout),
    /// 相对布局（相对于其他组件或父容器定位）
    RelativeLayout(RelativeLayout),
    /// 网格布局（按行列网格组织子组件）
    GridLayout(GridLayout),
    /// 绝对布局（使用绝对坐标定位）
    AbsoluteLayout(AbsoluteLayout),
    /// 约束布局（通过约束关系定位）
    ConstraintLayout(ConstraintLayout)
}

/// 布局节点枚举
/// 表示布局树中的一个节点，可以是子布局、控件或空节点
pub enum LayoutNode{
    /// 子布局节点
    Layout(Layout),
    /// 控件节点（使用Box包装实现动态分发）
    Widget(Box<dyn WidgetBase>),
    /// 空节点占位符
    None
}

/// 布局基础属性结构体
/// 包含所有布局共有的基础属性，如尺寸、边距、内边距等
#[derive(Default)]
pub struct LayoutBase{
    /// 布局的尺寸（宽度和高度）
    pub size: Option<Size>,
    /// 内边距（内容与边界之间的距离）
    pub padding: Option<Padding>,
    /// 外边距（与其他组件之间的距离）
    pub margin: Option<Margin>,
    /// 重力属性（控制组件在可用空间内的对齐方式）
    pub gravity: Option<Gravity>,
    /// 布局重力（控制在父布局中的对齐方式）
    pub layout_gravity: Option<Gravity>,
    /// 权重值（用于分配额外空间时的比例）
    pub weight: Option<i32>,
    /// 最小尺寸限制
    pub min_size: Option<Size>,
    /// 最大尺寸限制
    pub max_size: Option<Size>,
}


/// 布局测量模式枚举
/// 定义布局测量时使用的尺寸约束模式
pub enum LayoutMode{
    /// 精确模式：组件必须使用指定的确切尺寸
    Exactly(u32),
    /// 至多模式：组件可以使用不超过指定值的最大尺寸
    AtMost(u32),
    /// 无限制模式：组件可以根据自身需求选择尺寸
    None
}