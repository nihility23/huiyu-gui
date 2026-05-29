use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use once_cell::sync::Lazy;
use tokio::sync::mpsc;
use tracing::{error, info};

use crate::ui::widget_factory::{ViewId, WidgetFactory};

pub struct UiFileWatcher {
    file_to_view: Arc<std::sync::Mutex<HashMap<PathBuf, ViewId>>>,
    watcher: RecommendedWatcher,
}

impl UiFileWatcher {
    pub fn new() -> Self {
        let file_to_view: Arc<std::sync::Mutex<HashMap<PathBuf, ViewId>>> = Arc::new(std::sync::Mutex::new(HashMap::new()));
        let file_to_view_clone = file_to_view.clone();
        
        let (tx, mut rx) = mpsc::channel(100);
        
        let watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let _ = tx.blocking_send(event);
                }
            },
            Config::default(),
        ).expect("Failed to create file watcher");
        
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("Failed to create tokio runtime for file watcher");
            
            rt.block_on(async {
                while let Some(event) = rx.recv().await {
                    if let EventKind::Modify(_) = event.kind {
                        for path in &event.paths {
                            let view_id = {
                                let map = file_to_view_clone.lock().unwrap();
                                map.get(path).copied()
                            };
                            
                            if let Some(view_id) = view_id {
                                info!("UI file changed: {:?}, reloading view {}", path, view_id);
                                if WidgetFactory::reload_view(view_id).await {
                                    info!("View {} reloaded successfully", view_id);
                                }
                            }
                        }
                    }
                }
            });
        });
        
        Self {
            file_to_view,
            watcher,
        }
    }
    
    pub fn watch_file(&mut self, path: PathBuf, view_id: ViewId) {
        if let Err(e) = self.watcher.watch(&path, RecursiveMode::NonRecursive) {
            error!("Failed to watch file {:?}: {}", path, e);
        } else {
            info!("Watching UI file: {:?}", path);
            self.file_to_view.lock().unwrap().insert(path, view_id);
        }
    }
}

static UI_FILE_WATCHER: Lazy<Arc<std::sync::Mutex<UiFileWatcher>>> = Lazy::new(|| {
    Arc::new(std::sync::Mutex::new(UiFileWatcher::new()))
});

pub fn start_hot_reload() {
    Lazy::force(&UI_FILE_WATCHER);
}

pub fn watch_ui_file(path: PathBuf, view_id: ViewId) {
    UI_FILE_WATCHER.lock().unwrap().watch_file(path, view_id);
}

pub async fn register_view_for_hot_reload(view_id: ViewId) {
    let ui_path = {
        let view_registry = WidgetFactory::get_view_registry();
        let registry = view_registry.lock().await;
        registry.get(view_id).and_then(|v| {
            v.get_view_ref().and_then(|vr| {
                Some(async move {
                    let v = vr.lock().await;
                    v.get_ui_path().map(|p| p.to_string())
                })
            })
        })
    };
    
    if let Some(fut) = ui_path {
        if let Some(ui_path) = fut.await {
            let path = PathBuf::from(ui_path);
            watch_ui_file(path, view_id);
        }
    }
}
