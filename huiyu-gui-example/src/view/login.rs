use tracing::info;
use huiyu_gui_core::ui::view::View;
use huiyu_gui_core::event::Event;
use huiyu_gui_macros::view;
use async_trait::async_trait;

#[view("index.ui")]
pub struct Login {
    pub username: Option<String>,
    pub password: Option<String>,
}

#[async_trait]
impl View for Login {
    async fn on_create(&mut self) {
        info!("Login view created with UI content length: {}", self.ui_name.len());
    }

    async fn on_destroy(&mut self) {
        info!("Login view destroyed")
    }

    async fn on_update(&mut self) {
        info!("Login view updated")
    }

    async fn on_render(&mut self) {
        info!("Login view rendered")
    }

    async fn on_leave(&mut self) {
        info!("Login view left")
    }

    fn get_ui_content(&self) -> &str {
        &self.ui_name
    }
}

#[huiyu_gui_macros::view_impl]
impl Login {
    /// Login callback - no event parameter needed
    #[callback]
    pub async fn login(&mut self) {
        info!("Login called");
    }

    /// Username changed callback - auto-detects &Event from signature
    #[callback]
    pub async fn on_username_changed(&mut self, _event: &Event) {
        info!("Username changed");
    }
    
    /// Password changed callback - auto-detects &Event from signature
    #[callback]
    pub async fn on_password_changed(&mut self, _event: &Event) {
        info!("Password changed");
    }
}
