//! 可悬停组件 trait
//! 定义了处理鼠标悬停交互的接口，适用于需要响应鼠标进入/离开的 UI 组件

/// 可悬停 trait
/// 实现此 trait 的组件可以响应鼠标悬停事件
pub trait Hoverable {
    /// 处理鼠标移动事件
    /// 
    /// # 参数
    /// - `mx`: 鼠标 X 坐标
    /// - `my`: 鼠标 Y 坐标
    fn handle_mouse_move(&mut self, mx: f32, my: f32);
    
    /// 检查组件是否处于悬停状态
    fn is_hovered(&self) -> bool;
    
    /// 鼠标进入组件区域回调（可由子类重写）
    fn on_hover_enter(&mut self, _x: f32, _y: f32) {}
    
    /// 鼠标离开组件区域回调（可由子类重写）
    fn on_hover_leave(&mut self) {}
    
    /// 鼠标在组件区域内移动回调（可由子类重写）
    fn on_hover_move(&mut self, _x: f32, _y: f32) {}
}
