//! 可点击组件 trait
//! 定义了处理鼠标点击交互的接口，适用于按钮等可点击的 UI 组件

/// 可点击 trait
/// 实现此 trait 的组件可以响应鼠标点击事件
pub trait Clickable {
    /// 处理鼠标点击事件
    /// 
    /// # 参数
    /// - `mx`: 鼠标 X 坐标
    /// - `my`: 鼠标 Y 坐标
    /// 
    /// # 返回值
    /// 返回是否成功处理点击事件
    fn handle_mouse_click(&mut self, mx: f32, my: f32) -> bool;
    
    /// 处理鼠标释放事件
    fn handle_mouse_release(&mut self);
    
    /// 检查组件是否处于按下状态
    fn is_pressed(&self) -> bool;
    
    /// 点击回调（可由子类重写）
    fn on_click(&mut self, _x: f32, _y: f32) {}
    
    /// 按下回调（可由子类重写）
    fn on_press(&mut self, _x: f32, _y: f32) {}
    
    /// 释放回调（可由子类重写）
    fn on_release(&mut self) {}
}
