use crate::app::app::Application;
use crate::window::window::Window;

mod app;
mod window;
mod renderer;

mod component;
mod operation;


fn main() {

    let app = Application::new();
    app.exec();
}
