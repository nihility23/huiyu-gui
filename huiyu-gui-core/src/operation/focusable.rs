//! 可聚焦组件 trait
//! 定义了支持键盘焦点和键盘输入的 UI 组件接口

/// 可聚焦 trait
/// 实现此 trait 的组件可以获得键盘焦点并响应键盘事件
pub trait Focusable {
    /// 让组件获得焦点
    fn focus(&mut self);
    
    /// 让组件失去焦点
    fn unfocus(&mut self);
    
    /// 检查组件是否拥有焦点
    fn is_focused(&self) -> bool;
    
    /// 处理按键按下事件
    /// 
    /// # 参数
    /// - `key`: 按键名称字符串
    fn handle_key_press(&mut self, key: &str);
    
    /// 处理按键释放事件
    /// 
    /// # 参数
    /// - `key`: 按键名称字符串
    fn handle_key_release(&mut self, key: &str);
    
    /// 获得焦点回调（可由子类重写）
    fn on_focus(&mut self) {}
    
    /// 失去焦点回调（可由子类重写）
    fn on_unfocus(&mut self) {}
    
    /// 按键按下回调（可由子类重写）
    fn on_key_press(&mut self, _key: &str) {}
    
    /// 按键释放回调（可由子类重写）
    fn on_key_release(&mut self, _key: &str) {}
}
