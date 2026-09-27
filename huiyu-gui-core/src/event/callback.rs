//! 回调处理模块
//! 提供 UI 事件回调的处理 trait，用于处理来自 UI 组件的事件回调

use async_trait::async_trait;
use crate::event::Event;

/// UI 事件回调处理器 trait
/// 用于处理来自 UI 事件系统的回调
/// `#[view_impl]` 宏会基于 `#[callback]` 方法注解自动生成实现
#[async_trait]
pub trait CallbackHandler: Send {
    /// 处理回调事件
    /// 
    /// # 参数
    /// - `handler_name`: 回调处理器的名称
    /// - `event`: 触发的事件对象
    async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
        tracing::debug!("Unhandled callback: {}", handler_name);
    }
}
