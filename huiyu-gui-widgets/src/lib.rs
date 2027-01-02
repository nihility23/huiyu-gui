//! `huiyu-gui-widgets`：内置控件工厂的唯一装配包。
//!
//! 阶段 2 按控件域把 `huiyu-gui-core` 的 `create_widget_inner` 拆出为四个域模块：
//! - [`data`]：列表 / 表格 / 树 / 网格 / 数据选择器
//! - [`container`]：布局 / 容器 / 弹层 / 导航
//! - [`text`]：文本 / 表单输入 / 交互反馈
//! - [`media`]：媒体 / 画布 / 动画 / 3D
//!
//! 各域模块只依赖 core 的公开 API，通过阶段 1 的 `register_widget_factory` 接缝登记构造函数；
//! core 不再静态引用域模块，依赖图保持单向无环：`core ← widgets ← huiyu-gui`。
//! 路线 1 将四个域包 + 装配层收敛为单一发布包，保留模块命名空间与注册接缝，
//! 避免多个空壳 crate 带来的发版与版本同步成本，后续如需深度下沉可随时再拆。
//!
//! 注册幂等：重复调用 [`register_all`] 只会覆盖同一批内置 tag 的构造函数。

pub mod container;
pub mod data;
pub mod media;
pub mod text;

use huiyu_gui_core::component::widget::widget_trait::{
    registered_widget_factory_tags, widget_factory_for, WidgetConstructor,
};

/// 将四个控件域的内置 tag 构造函数登记进 core 全局工厂表。
pub fn register_all() {
    data::register();
    container::register();
    text::register();
    media::register();
}

/// 四个域包声明的全部内置 tag（去重、排序），供 catalog 门禁与工具箱消费。
pub fn all_builtin_tags() -> Vec<&'static str> {
    let mut tags: Vec<&'static str> = data::DOMAIN_TAGS
        .iter()
        .chain(container::DOMAIN_TAGS.iter())
        .chain(text::DOMAIN_TAGS.iter())
        .chain(media::DOMAIN_TAGS.iter())
        .copied()
        .collect();
    tags.sort_unstable();
    tags.dedup();
    tags
}

/// 查询某内置 tag 的构造函数是否已登记。
pub fn has_factory(tag: &str) -> bool {
    widget_factory_for(tag).is_some()
}

/// 已登记的全部外置构造 tag（顺序不保证）。
pub fn registered_tags() -> Vec<&'static str> {
    registered_widget_factory_tags()
}

/// core 工厂表一致性自检：域包声明的每个 tag 都能查到构造函数。
pub fn verify_registered() -> Result<(), Vec<&'static str>> {
    register_all();
    let missing: Vec<&'static str> = all_builtin_tags()
        .into_iter()
        .filter(|t| widget_factory_for(t).is_none())
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

// 原生目标在 crate 加载时自动完成装配，避免只依赖 `huiyu-gui-core` 的旧入口漏注册；
// wasm 目标由门面 `app_main!` 生成入口显式调用 `register_all()`（ctor 在 wasm 不可用）。
#[cfg(not(target_arch = "wasm32"))]
#[ctor::ctor(unsafe)]
fn auto_register_builtin_widgets() {
    register_all();
}

pub type BuiltinWidgetConstructor = WidgetConstructor;
