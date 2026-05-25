mod view;

use huiyu_gui_core::app::app::Application;
use view::login::Login;

fn main() {
    #[cfg(debug_assertions)]
    {
        use tracing_subscriber::EnvFilter;
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env().add_directive("debug".parse().unwrap()))
            .init();
    }
    
    #[cfg(not(debug_assertions))]
    {
        use tracing_subscriber::EnvFilter;
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env().add_directive("warn".parse().unwrap()))
            .init();
    }
    
    tracing::info!("Starting Huiyu GUI Example");
    
    let mut app = Application::new();
    app.set_start_view(Login::default());
    app.run();
}
