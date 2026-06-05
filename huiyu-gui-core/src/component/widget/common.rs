//! 通用类型定义模块
//! 提供GUI组件常用的通用枚举类型定义，包括布局方向、动画类型、消息类型和对齐方式

/// 布局方向枚举
/// 定义组件排列的方向
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LayoutDirection {
    /// 垂直方向（从上到下）
    Vertical,
    /// 水平方向（从左到右）
    Horizontal,
}

/// 动画类型枚举
/// 定义支持的动画效果类型
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AnimationType {
    /// 无动画
    None,
    /// 淡入效果
    FadeIn,
    /// 淡出效果
    FadeOut,
    /// 缩放进入效果
    ScaleIn,
    /// 缩放退出效果
    ScaleOut,
    /// 向下滑动效果
    SlideDown,
    /// 向上滑动效果
    SlideUp,
    /// 弹跳效果
    Bounce,
}

/// 消息类型枚举
/// 定义消息提示的类型，用于区分不同重要程度的消息
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MessageType {
    /// 信息提示
    Info,
    /// 警告提示
    Warning,
    /// 错误提示
    Error,
    /// 成功提示
    Success,
}

/// 对齐方式枚举
/// 定义组件在容器中的对齐方式
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alignment {
    /// 起始位置对齐（左侧或顶部）
    Start,
    /// 居中对齐
    Center,
    /// 结束位置对齐（右侧或底部）
    End,
    /// 拉伸填充
    Stretch,
}

