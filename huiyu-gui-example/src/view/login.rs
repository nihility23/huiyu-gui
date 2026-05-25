use tracing::info;
use huiyu_gui_core::ui::view::View;
use huiyu_gui_core::ui::CallbackEvent;
use huiyu_gui_macros::view;

#[view("index.ui")]
pub struct Login {
    pub username: Option<String>,
    pub password: Option<String>,
}

impl View for Login {
    fn on_create(&mut self) {
        info!("Login view created with UI content length: {}", self.ui_name.len());
    }

    fn on_destroy(&mut self) {
        info!("Login view destroyed")
    }

    fn on_update(&mut self) {
        info!("Login view updated")
    }

    fn on_render(&mut self) {
        info!("Login view rendered")
    }

    fn on_leave(&mut self) {
        info!("Login view left")
    }

    fn get_ui_content(&self) -> &str {
        &self.ui_name
    }

    fn on_callback(&mut self, handler_name: &str, event: &CallbackEvent) {
        info!("on_callback called: handler={}, event={:?}", handler_name, event);

        match handler_name {
            "login" => {
                Self::login();
            }
            "on_username_changed" => {
                if let Some(value) = &event.value {
                    info!("Username value: {}", value);
                }
                Self::on_username_changed(self);
            }
            "on_password_changed" => {
                if let Some(value) = &event.value {
                    info!("Password value: {}", value);
                }
                Self::on_password_changed(self);
            }
            _ => {}
        }
    }
}

impl Login {
    pub fn login(){
        info!("Login called");
    }

    pub fn on_username_changed(&mut self) {
        info!("Username changed");
    }
    pub fn on_password_changed(&mut self) {
        info!("Password changed");
    }

}