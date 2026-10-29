//! 光标操作（cursor）
//!
//! M16·②：**光标形状通道**。组件按自身悬停/拖拽态**自述**希望呈现的鼠标指针形状，
//! 注册表在一轮鼠标移动派发末尾汇总（首个表态者生效），窗口层再映射到平台光标。
//!
//! 为什么不由窗口层自己做命中测试：分隔条悬停态（`Splitter::hovered_bar`、
//! `TabControl::split_bar_hover`）已在事件派发中算好，复用同一几何真源可避免第二套
//! 命中判定漂移；容器（Splitter / ScrollView / Tab）再下钻子件，嵌套分隔条与页内
//! 分隔条因此无需注册表感知层级。

/// 组件希望窗口呈现的光标形状（与平台无关的意图枚举）。
///
/// 只收录框架当前确有需求的形状；新增时需同步窗口层到平台光标（winit `CursorIcon`）的映射。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorShape {
    /// 系统默认箭头。
    Default,
    /// 手型（可点击项）。
    Pointer,
    /// 文本 I-beam。
    Text,
    /// 左右调整：竖直分隔条（ [`SplitDirection::Horizontal`](crate::component::widget::splitter::SplitDirection)
    /// 布局下的条、Tab 左右分栏的条）。
    ColResize,
    /// 上下调整：水平分隔条（垂直布局下的条、Tab 上下分栏的条）。
    RowResize,
    /// 四向移动：可拖拽平移的物件。
    Move,
}

impl CursorShape {
    /// 映射为 winit 平台光标图标（桌面 / Web 经 `Window::set_cursor_shape` 使用）。
    ///
    /// 集中一处映射表：新增变体时只需在此补一行，未补者回退 `Default`。
    pub fn to_winit_icon(self) -> winit::window::CursorIcon {
        use winit::window::CursorIcon;
        match self {
            CursorShape::Default => CursorIcon::Default,
            CursorShape::Pointer => CursorIcon::Pointer,
            CursorShape::Text => CursorIcon::Text,
            CursorShape::ColResize => CursorIcon::ColResize,
            CursorShape::RowResize => CursorIcon::RowResize,
            CursorShape::Move => CursorIcon::Move,
        }
    }
}
