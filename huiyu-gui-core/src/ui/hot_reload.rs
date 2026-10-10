//! UI 热重载模块
//! 提供文件监控和热重载功能，当 UI 布局文件被修改时自动重新加载视图
//!
//! 本模块能力依赖平台文件监听库 `notify`，因此整体受 `hot-reload` feature 门控：
//! - 开启（桌面默认）：真实启动文件监控，修改 .ui 时自动重载视图。
//! - 关闭（如 Web/Android 发布构建）：[`start_hot_reload`]/[`watch_ui_file`] 降级为空操作，
//!   对上层调用点（load_ui / resumed 等）透明，无需任何改动。

use std::path::PathBuf;

#[cfg(feature = "hot-reload")]
use std::collections::HashMap;
#[cfg(feature = "hot-reload")]
use std::sync::Arc;
#[cfg(feature = "hot-reload")]
use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
#[cfg(feature = "hot-reload")]
use once_cell::sync::Lazy;
#[cfg(feature = "hot-reload")]
use tokio::sync::mpsc;
#[cfg(feature = "hot-reload")]
use tracing::{error, debug};

use crate::ui::widget_factory::{ViewId, WidgetFactory};

#[cfg(feature = "hot-reload")]
/// UI 文件监控器结构体
/// 负责监控 UI 文件的变化并在文件修改时触发视图重载
pub struct UiFileWatcher {
    /// 文件路径到视图 ID 的映射关系
    file_to_view: Arc<std::sync::Mutex<HashMap<PathBuf, ViewId>>>,
    /// 文件系统监控器实例
    watcher: RecommendedWatcher,
}

#[cfg(feature = "hot-reload")]
impl UiFileWatcher {
    /// 创建新的 UI 文件监控器实例
    /// 
    /// 初始化时会创建后台线程用于处理文件变化事件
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
                                debug!("UI file changed: {:?}, reloading view {}", path, view_id);
                                if WidgetFactory::reload_view(view_id).await {
                                    debug!("View {} reloaded successfully", view_id);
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
            debug!("Watching UI file: {:?}", path);
            self.file_to_view.lock().unwrap().insert(path, view_id);
        }
    }
}

#[cfg(feature = "hot-reload")]
static UI_FILE_WATCHER: Lazy<Arc<std::sync::Mutex<UiFileWatcher>>> = Lazy::new(|| {
    Arc::new(std::sync::Mutex::new(UiFileWatcher::new()))
});

#[cfg(feature = "hot-reload")]
pub fn start_hot_reload() {
    Lazy::force(&UI_FILE_WATCHER);
}

#[cfg(feature = "hot-reload")]
pub fn watch_ui_file(path: PathBuf, view_id: ViewId) {
    UI_FILE_WATCHER.lock().unwrap().watch_file(path, view_id);
}

/// 未启用 `hot-reload` 时的降级：启动空操作。
#[cfg(not(feature = "hot-reload"))]
pub fn start_hot_reload() {}

/// 未启用 `hot-reload` 时的降级：监控注册空操作（参数加前缀下划线避免未使用警告）。
#[cfg(not(feature = "hot-reload"))]
pub fn watch_ui_file(_path: PathBuf, _view_id: ViewId) {}

/// 为指定视图注册热重载监控
/// 自动从视图获取 UI 文件路径并开始监控
/// 
/// # 参数
/// - `view_id`: 需要热重载的视图 ID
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
