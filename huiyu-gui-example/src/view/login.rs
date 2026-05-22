use tracing::info;
use huiyu_gui_core::ui::view::View;
use huiyu_gui_macros::view;

#[view("index.ui")]
pub struct Login {
    pub username: Option<String>,
    pub password: Option<String>,
}

impl View for Login {
    fn on_create(&mut self) {
        info!("Login view created with UI content length: {}", self.ui_name.len());
        info!("UI content preview: {}...", &self.ui_name[..self.ui_name.len().min(100)]);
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
}
