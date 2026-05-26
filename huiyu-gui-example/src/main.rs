mod view;

use huiyu_gui_core::app::app::Application;

fn main() {
    {
        use tracing_subscriber::EnvFilter;
        tracing_subscriber::fmt()
            .with_env_filter(EnvFilter::from_default_env().add_directive("debug".parse().unwrap()))
            .init();
    }

    tracing::info!("Starting Huiyu GUI Example");
    
    let mut app = Application::new();
    app.set_start_view(view::label::LabelModel::default());
    app.run();
}
