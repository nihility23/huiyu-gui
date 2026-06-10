//! UI 模块
//! 提供用户界面的核心功能，包括：
//! - UI 构建器（builder）：解析和构建 UI 布局
//! - 组件工厂（widget_factory）：管理视图和组件的注册、创建与渲染
//! - 视图接口（view）：定义视图的生命周期回调
//! - 热重载（hot_reload）：支持 UI 文件修改时自动重新加载
//! - 解析缓存（parse_cache）：增量解析与缓存，避免重复解析

pub mod builder;
pub mod widget_factory;
pub mod view;
pub mod hot_reload;
pub mod parse_cache;

pub use builder::UiBuilder;
pub use widget_factory::WidgetFactory;
pub use widget_factory::ViewInfo;
pub use widget_factory::ViewRegistry;
pub use widget_factory::ViewId;
pub use hot_reload::{start_hot_reload, watch_ui_file, register_view_for_hot_reload};
pub use parse_cache::{parse_layout_cached, invalidate_cache, clear_cache, diff_components, compute_incremental_update};
