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
pub mod style_sheet;
pub mod gradient_util;
pub mod attr_parse;
pub mod diagnostics;
pub mod persistent_layer;
pub mod component_registry;
pub mod custom_widget;

pub use builder::UiBuilder;
pub use widget_factory::WidgetFactory;
pub use widget_factory::ViewInfo;
pub use widget_factory::ViewRegistry;

/// 展开 `.ui` 内容中的 `Include` 标签（复用其它 .ui 文件内容）。
///
/// 包装 [`huiyu_gui_ui::tree::include::expand_includes`]，供 `#[view]` 宏生成的
/// `reload_ui`（热重载）经 `::huiyu_gui_core::ui::expand_ui_includes` 调用，
/// 无需下游 crate 直接依赖 `huiyu-gui-ui`。
pub fn expand_ui_includes(content: &str, base_dir: &std::path::Path) -> Result<String, String> {
    huiyu_gui_ui::tree::include::expand_includes(content, base_dir)
}
pub use widget_factory::ViewId;
pub use hot_reload::{start_hot_reload, watch_ui_file, register_view_for_hot_reload};
pub use parse_cache::{parse_layout_cached, invalidate_cache, clear_cache, diff_components, compute_incremental_update};
// 自定义组件 DSL 声明式通道底座（模板注册表 + 解析期提取）。
pub use component_registry::{
    expand_custom_components, extract_dsl_component_defs, is_registered_custom, list_component_defs,
    lookup_component_def, register_component_def, ComponentDef,
};
// 组 自定义组件源码实现通道（标记 trait + 工厂注册表，`_` 分支收口）。
pub use custom_widget::{
    custom_widget_attrs, describe_custom_widget, is_registered_custom_widget, list_custom_widgets,
    lookup_custom_widget_factory, register_custom_widget, CustomWidget, CustomWidgetFactory,
};
