use crate::app::app::Application;
use crate::window::window::Window;

mod app;
mod window;
fn main() {

    let mut app = Application::new();
    let window = Window::new(800,600);
    window.show();
    app.exec();
}
