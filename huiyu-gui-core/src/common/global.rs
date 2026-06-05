//! 全局状态与枚举定义模块
//! 
//! 定义了跨模块共享的全局类型，如鼠标按钮枚举等。

/// 鼠标按钮类型枚举
/// 
/// 对应 winit 的 MouseButton，用于事件系统中标识鼠标按键。
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Mouse{
    /// 鼠标左键
    Left,
    /// 鼠标右键
    Right,
    /// 鼠标中键（滚轮按键）
    Middle,
    /// 浏览器前进按钮（部分设备支持）
    Forward,
    /// 浏览器后退按钮（部分设备支持）
    Back,
    /// 其他/未知鼠标按钮
    Other,
}