//! 回调处理模块
//! 提供 UI 事件回调的处理 trait，用于处理来自 UI 组件的事件回调

use async_trait::async_trait;
use crate::event::Event;

/// UI 事件回调处理器 trait
/// 用于处理来自 UI 事件系统的回调
/// `#[view_impl]` 宏会基于 `#[callback]` 方法注解自动生成实现
///
/// wasm 下用 `?Send`：Web 端回调可 await web-sys 的 !Send future（剪贴板/文件
/// 选择 Promise），单线程世界无需 Send；调用链（tokio_with_wasm LocalSet）不要求。
/// 原生目标保持 `Send` box（多线程 Runtime spawn 需要）。
#[cfg_attr(target_arch = "wasm32", async_trait(?Send))]
#[cfg_attr(not(target_arch = "wasm32"), async_trait)]
pub trait CallbackHandler: Send {
    /// 处理回调事件
    /// 
    /// # 参数
    /// - `handler_name`: 回调处理器的名称
    /// - `event`: 触发的事件对象
    async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
        // 视图未声明任何 `#[callback]` 方法时走本默认实现：同样是「路由命中了名字、却没人处理」。
        // 门控计数与宏生成的 fallback 分支保持一致，见 [`crate::common::perf::unhandled_callback`]。
        crate::common::perf::unhandled_callback(handler_name);
        tracing::debug!("Unhandled callback: {}", handler_name);
    }
}
