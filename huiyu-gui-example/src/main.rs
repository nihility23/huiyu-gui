use tracing_subscriber::EnvFilter;
use huiyu_gui_core::app::app::Application;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("debug".parse().unwrap()))
        .init();
    
    tracing::info!("Starting Huiyu GUI Example");
    
    let mut app = Application::new();
    app.run();
}
