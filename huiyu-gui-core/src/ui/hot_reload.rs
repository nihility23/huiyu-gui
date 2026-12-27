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
use tracing::{error, warn, debug};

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
                                // 成功/失败各落一条日志——改造前失败完全静默，改完 .ui 无反应
                                // 时无法区分「没被 watch」「视图已注销」「reload_ui 读盘失败」三种成因。
                                if WidgetFactory::reload_view(view_id).await {
                                    debug!("View {} reloaded successfully", view_id);
                                } else {
                                    warn!("View {} 热重载未生效（视图已注销或 reload_ui 读盘失败）: {:?}", view_id, path);
                                }
                            } else {
                                // 改动落在**未被任何已注册视图引用的文件**上（如尚未导航到的页面）
                                // 时，旧实现静默丢弃、日志无从判断「是否 watch 上了」，故补一条 debug。
                                debug!("UI file changed but no live view watches it: {:?}", path);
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
impl Default for UiFileWatcher {
    fn default() -> Self {
        Self::new()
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

/// 把视图记录的 `.ui` 路径串解析为磁盘上真实存在的文件路径。
///
/// `#[view]` 宏已将编译期命中的 assets 绝对路径烤入 `ui_path`，正常情况直接命中第 1 步；
/// 若产物迁移后编译期路径失效且持的是相对串，则与桌面资源提供者（`FsAssetProvider`）
/// 同一套回退约定探路：
/// 1. 原样路径（绝对 / 相对工作目录）；
/// 2. 可执行文件目录逐级上溯拼接（target/debug → 仓根）；
/// 3. 工作区各成员 crate 的资源根（资源随 crate 归档为 `<crate>/assets/...` 的场景）。
///
/// notify 要求被监控文件必须存在，解析不出时原样返回（由 watch_file 记错降级）。
#[cfg(feature = "hot-reload")]
fn resolve_ui_path(path_str: &str) -> PathBuf {
    let p = PathBuf::from(path_str);
    if p.is_file() {
        return p;
    }
    // 相对路径：先以 exe 目录及其各级祖先为基目录拼接，再回退到各成员 crate 资源根
    if !p.is_absolute() {
        if let Some(exe) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf())) {
            for base in exe.ancestors() {
                let candidate = base.join(&p);
                if candidate.is_file() {
                    return candidate;
                }
            }
        }
        for root in huiyu_gui_common::asset::crate_asset_roots() {
            let candidate = root.join(&p);
            if candidate.is_file() {
                return candidate;
            }
        }
    }
    p
}

/// 未启用 `hot-reload` 时的降级：路径解析原样返回。
///
/// `register_view_for_hot_reload` 是跨平台恒可用函数，其体内无条件调用 `resolve_ui_path`
/// （同处调用的 `watch_ui_file` 此时已是空操作，见下），故须给出非热重载形态的实现，
/// 桌面 backend 以 `default-features = false` 引入 core（不带 `hot-reload`）时才能通过编译。
#[cfg(not(feature = "hot-reload"))]
fn resolve_ui_path(path_str: &str) -> PathBuf {
    PathBuf::from(path_str)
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
    // 直接按 view_id 回查**全局**注册表拿视图引用：旧写法先 `get_view_registry()` 整表深拷贝
    // 再从中取，而副本里的 `view_ref` 与全局本就是同一个 `Arc`，那次克隆纯属白付成本。
    let ui_path = match WidgetFactory::get_view_ref(view_id) {
        Some(vr) => {
            // 归类：注册期一次性读取（本函数只在视图刚建好时被调，其回调队列必为空）
            // 继续 `lock().await`：这里没有「下一帧补做」，try_lock 失败就等于这个视图
            // 整场会话都没挂上热重载监控。持锁区间仅一次同步 `get_ui_path()`，不跨 await。
            let view = vr.lock().await;
            view.get_ui_path().map(|p| p.to_string())
        }
        None => None,
    };

    if let Some(ui_path) = ui_path {
        // 解析为磁盘真实路径后再注册监控，避免 notify 报「既非文件也非目录」。
        // 注：本函数跨平台恒编译（非 hot-reload 配置下 `watch_ui_file` 为空调、`debug!` 亦未导入），
        // 故此处**不可**为「无 ui_path」分支补 else 日志——那会在 desktop backend
        // （以 `default-features = false` 引入 core）下报 `cannot find macro debug`。
        let path = resolve_ui_path(&ui_path);
        watch_ui_file(path, view_id);
    }
}
