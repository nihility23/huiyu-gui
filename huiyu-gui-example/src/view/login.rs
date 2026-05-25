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

    fn on_callback(&mut self, handler_name: &str) {

        match handler_name {
            "login" => {
                // 执行登录逻辑
                println!("Login button clicked!");
            }
            _ => {}
        }
    }
}

impl Login {
    pub fn login(){
        info!("Login called");
    }
}