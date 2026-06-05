//! 可触摸组件 trait
//! 定义了支持触摸屏交互的 UI 组件接口

/// 可触摸 trait
/// 实现此 trait 的组件可以响应触摸事件
pub trait Touchable{
    /// 处理触摸事件
    fn touch(&self);
}