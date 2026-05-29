use tracing::info;
use huiyu_gui_core::app::app::Application;
use huiyu_gui_core::event::{Event, EventValue};
use huiyu_gui_macros::view;

#[view("login.ui")]
pub struct Login {
    pub username: Option<String>,
    pub password: Option<String>,
}

#[huiyu_gui_macros::view_impl]
impl Login {
    async fn on_create(&mut self) {
        info!("Login view created with UI name: {}", self.ui_name);
    }

    async fn on_destroy(&mut self) {
        info!("Login view destroyed")
    }

    async fn on_update(&mut self) {
        info!("Login view updated username:{} password:{}", self.username.as_ref().unwrap_or(&"".to_string()), self.password.as_ref().unwrap_or(&"".to_string()))
    }

    async fn on_render(&mut self) {
        info!("Login view rendered")
    }

    async fn on_leave(&mut self) {
        info!("Login view left")
    }

    #[callback]
    pub async fn login(&mut self) {
        info!("Login called");
        // Application::get_instance().navigate_to_view("label1");
    }

    #[callback]
    pub async fn on_username_changed(&mut self, _event: &Event) {
        info!("Username changed");
    }
    
    #[callback]
    pub async fn on_password_changed(&mut self, _event: &Event) {
        info!("Password changed");
    }

    #[callback]
    pub async fn on_remember_password_changed(&mut self, _event: &Event) {
        info!("Login view on_remember_password_changed: {}", _event.value.clone().unwrap_or(EventValue::from(false)).as_bool().unwrap());
    }
}
