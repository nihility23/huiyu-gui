//! 控件模块
//! 提供GUI系统的各种UI控件实现，包括基础控件（按钮、标签、输入框等）
//! 和复合控件（对话框、列表、表格等），以及控件的基础trait定义

pub mod widget_trait;
pub mod button;
pub mod link;
pub mod form;
pub mod canvas;
pub mod mouse_area;
pub mod surface;
pub mod mask;
pub mod chart;
pub mod label;
pub mod input;
pub mod check_box;
pub mod radio;
pub mod image;
pub mod switch;
pub mod slider;
pub mod dialog;
pub mod drawer;
pub mod float_layout;
pub mod list;
pub mod tab;
pub mod scrollview;
pub mod select;
pub mod common;
pub mod breadcrumb;
pub mod carousel;
pub mod menu_bar;
pub mod speed_dial;
pub mod message_dialog;
pub mod popup;
pub mod context_menu;
pub mod progress_dialog;
pub mod progress;
pub mod loading;
pub mod notification;
pub mod divider;
pub mod calendar;
pub mod collapse;
pub mod steps;
pub mod pagination;
pub mod table;
pub mod tool_bar;
pub mod tooltip;
pub mod tree;
pub mod upload;
pub mod file_dialog;
pub mod animal_dialog;
pub mod layout;
pub mod splitter;
pub mod date_picker;
pub mod color_picker;
pub mod cascader;
pub mod tree_select;
pub mod textarea;
pub mod rich_text;
pub mod sprite_animation;
pub mod frame_animation;
pub mod property_animation;
pub mod path_geom;
pub mod path_animation;
pub mod path_layout;
pub mod swipe_layout;
pub mod behavior_animation;
pub mod badge;
pub mod qr_code;
pub mod barcode;
pub mod html;
// 媒体播放类控件（audio / video / video_player 及其宿主 audio_host）依赖 rodio/cpal，
// 其类型以全路径 downcast 织入了 widget_trait 的通用 tick 分发链，无法在此阶段以单模块
// `#[cfg]` 干净摘除。`sys-audio` feature 目前仅作 Cargo 层骨架，真正的源码级门控随
// 阶段 2「媒体/tick 分发的平台化重构」一并落地（届时把分发点收敛为可 cfg 的门控辅助函数）。
pub mod audio_host;
pub mod mp4_demux;
pub mod video_player;
pub mod video;
pub mod audio;
// 摄像头采集门面（非 DSL 组件）：无 widget 实例，按逻辑 id 全局管理 nokhwa 采集线程，
// 帧经 LoadingTick 驱动上屏到绑定的 Surface；Web/Android/iOS 下 open 走 stub 失败。
pub mod camera;

// Scene3D 三维场景组件：组件类型仅 gpu feature 下存在（非 gpu 无此组件）；
// 模块本身无条件编译（视口收集器/全树帧标志等辅助项供 widget_factory 使用）。
pub mod scene3d;

/// 重新导出核心控件类型和函数，方便外部使用
pub use widget_trait::{Widget, WidgetRegistry, WidgetPtr, create_widget};
/// 重新导出布局容器类型
pub use layout::{Layout, LayoutType};
