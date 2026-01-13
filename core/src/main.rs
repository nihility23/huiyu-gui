use crate::app::app::Application;
use crate::window::window::Window;

mod app;
mod window;
mod renderer;

mod component;
mod operation;


fn main() {

    let mut app = Application::new();
    // Window::new_with_size(800, 600).with_pos(100, 100).with_title("Rust Works!").show_center();
    app.exec();
}
