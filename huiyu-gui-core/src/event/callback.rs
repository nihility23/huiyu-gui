use async_trait::async_trait;
use crate::event::Event;

/// Trait for handling callbacks from UI events.
/// The `#[view_impl]` macro auto-generates an impl based on `#[callback]` method annotations.
#[async_trait]
pub trait CallbackHandler: Send {
    async fn handle_callback(&mut self, handler_name: &str, _event: &Event) {
        tracing::info!("Unhandled callback: {}", handler_name);
    }
}
