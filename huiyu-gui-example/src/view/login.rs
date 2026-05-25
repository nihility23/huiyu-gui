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

    async fn on_callback(&mut self, handler_name: &str, event: &Event) {
        info!("on_callback called: handler={}, event={:?}", handler_name, event);

        match handler_name {
            "login" => {
                Self::login().await;
            }
            "on_username_changed" => {
                if let Some(value) = &event.value {
                    info!("Username value: {}", value);
                }
                Self::on_username_changed(self).await;
            }
            "on_password_changed" => {
                if let Some(value) = &event.value {
                    info!("Password value: {}", value);
                }
                Self::on_password_changed(self).await;
            }
            _ => {}
        }
    }
}

impl Login {
    pub async fn login() {
        info!("Login called");
    }

    pub async fn on_username_changed(&mut self) {
        info!("Username changed");
    }
    
    pub async fn on_password_changed(&mut self) {
        info!("Password changed");
    }
}
