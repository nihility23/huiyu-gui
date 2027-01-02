//! huiyu-gui 核心库
//! 
//! 本库是辉宇 GUI 框架的核心模块，提供了应用生命周期管理、窗口管理、
//! 事件系统、组件系统、UI 渲染、主题管理等基础功能。
//! 
//! 主要模块包括：
//! - `app`：应用程序入口与主循环管理
//! - `window`：窗口创建与管理
//! - `event`：事件类型定义与分发
//! - `component`：UI 组件体系
//! - `ui`：视图树构建与 Widget 工厂
//! - `theme`：全局主题配置与管理
//! - `common`：通用工具（DPI、布局、全局状态等）
//! - `operation`：操作指令定义
//! - `platform`：平台能力槽（剪贴板/文件选择的 Web/Android 注入）

// wasm（浏览器）事件循环的非阻塞适配：`app` 模块在其文件内以 `#[cfg(target_arch = "wasm32")]
// use tokio_with_wasm as tokio;` 把该模块（持有定时器 / spawn / 通道 / WindowMap）的 `tokio::`
// 路径重定向到 `tokio_with_wasm`，由 JS 事件循环（web-time）驱动。原生目标下该行不编译，
// 真实 tokio 原样保留，桌面行为零变化。其余模块的 `tokio::` 类型（runtime-agnostic 的 sync 原语）
// 无需重定向即可在 wasm32 编译并被 `tokio_with_wasm::spawn` 驱动。

// 让 `BindableWidget` 等派生宏在本 crate 内部展开时，其生成的 `::huiyu_gui_core::..`
// 全路径能解析到自身（下游 crate 使用同一宏时该路径本就有效）。
extern crate self as huiyu_gui_core;

pub use async_trait;
pub use ctor;
// 供 `#[view_impl]` 生成代码使用全限定路径（用户工程无须额外声明 tracing 依赖）。
pub use tracing;
pub mod window;
pub mod common;
/// 交互能力 trait（focusable/hoverable/clickable/cursor/touchable）已外迁至
/// `huiyu-gui-operation`，此处重导出保持 `crate::operation::…` 旧路径兼容。
pub use huiyu_gui_operation as operation;
pub mod app;
pub mod event;
pub mod component;
pub mod ui;
/// 媒体容器解封装器（MP4/MKV/FLV，纯 Rust）：已外迁至 `huiyu-gui-media`，此处重导出保持
/// `crate::media::…` 路径兼容；仅在 `video` 或 `sys-audio` 开启时对 core 有消费方。
#[cfg(any(feature = "video", feature = "sys-audio"))]
pub use huiyu_gui_media as media;
pub mod theme;
pub mod platform;
///  组件元数据注册表（catalog）：工具箱/属性面板派生元数据 + 一致性门禁。
pub mod catalog;

// 3D 渲染子系统与视口收集器已外迁至 render-wgpu 后端（feature "3d" 透传开 render-wgpu/3d）；
// 此处重导出保持 `crate::render3d::…` 旧路径可用（Scene3D 组件 / GpuPresent 接线点）。
#[cfg(feature = "3d")]
pub use huiyu_gui_render_wgpu::render3d;

// 阶段2：cargo test --lib 将 core 编为独立 harness，与 dev-dependency 装配层链接的 core rlib
// 拥有不同的 WIDGET_CONSTRUCTORS 静态表。故仅在 test cfg 下把四域包源码直接编入本 crate，
// 让域包 register_widget_factory 写入与 create_widget 查询完全相同的构造表（零发布影响）。
#[cfg(test)]
mod test_domain_widgets {
    #![allow(dead_code)] // 域包源码作为独立 crate 时 pub 常量对外可见，编入私有测试模块时按需允许未用
    #[path = "../../../huiyu-gui-widgets-data/src/lib.rs"]
    pub mod data;
    #[path = "../../../huiyu-gui-widgets-container/src/lib.rs"]
    pub mod container;
    #[path = "../../../huiyu-gui-widgets-text/src/lib.rs"]
    pub mod text;
    #[path = "../../../huiyu-gui-widgets-media/src/lib.rs"]
    pub mod media;

    pub fn register_all() {
        data::register();
        container::register();
        text::register();
        media::register();
    }
}

