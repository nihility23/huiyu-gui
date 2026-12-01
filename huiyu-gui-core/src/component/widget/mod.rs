//! 控件模块
//! 提供GUI系统的各种UI控件实现，包括基础控件（按钮、标签、输入框等）
//! 和复合控件（对话框、列表、表格等），以及控件的基础trait定义

pub mod widget_trait;
pub mod button;
pub mod link;
pub mod form;
pub mod canvas;
pub mod mouse_area;
// 通用文本溢出处理：elide 省略号 + max-lines，供 Label/Button/Tab/Table/List 共用唯一实现。
pub mod text_overflow;
// 键盘焦点遍历的公共口径：可聚焦标签白名单 + 通用焦点环判定（纯标签、无依赖）。
pub mod focus_util;
// 无障碍数据面的节点结构（A11yNode，仅树查询、不做平台桥接；遍历消费点在 widget_trait）。
pub mod a11y;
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
// 自绘容器的模板布局公共口径（padding-* / space / hidden 过滤），
// 供 List/Tree/Table/Tab/ScrollView/Dialog/Drawer/FloatLayout/Splitter 复用。
pub(crate) mod layout_util;
pub mod list;
// 网格视图：模型驱动的二维单元流，与 List 共用数据 trait 与虚拟化基座
// （`visible_cell_range`）——一万张卡片只遍历屏幕上那两三行。
pub mod grid_view;
// 重复器（类 QML Repeater）：绑定视图 Vec 字段，把委托模板克隆注入父布局容器展开。
pub mod repeater;
// 动态装载器：按 active/source 在运行期装载/卸载一段 `.ui` 片段，子树挂进自身 children。
pub mod loader;
pub mod tab;
pub mod scrollview;
pub mod select;
pub mod common;
pub mod breadcrumb;
pub mod carousel;
pub mod menu_bar;
pub mod speed_dial;
// 下拉菜单组件（触发器 + 命令面板），按需 Overlay 路径（同 Select 模式）。
pub mod dropdown;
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
pub mod code;
pub mod rich_text;
pub mod sprite_animation;
pub mod frame_animation;
// 定时器组件（非可视 tick 驱动器）：支持固定频率与 crontab 两种模式，与 FrameAnimation 同族。
pub mod timer;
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
// 媒体播放类控件的宿主与平台音频后端（Audio/Video 共用）：`audio`/`video` 两项能力默认关，
// 但组件类型与工厂注册**无条件**编译——DSL 解析、布局、热重载链路不因能力裁剪而分叉。
// 关闭时内部逐个退化为空实现：audio_host 自带 `#[cfg(not(feature = "sys-audio"))]` 惰性后端，
// video_player 由下方 `#[path]` 换成 `video_player_stub.rs`。
pub mod audio_host;
// 解封装器（纯 Rust，只拆容器不解码）：被视频引擎与 AAC 音频解码共用，
// 故 `video` 与 `sys-audio` 任一开启时才编译；两者皆关时无使用方，连同模块一起摘除。
#[cfg(any(feature = "video", feature = "sys-audio"))]
pub mod mp4_demux;
// 纯 Rust Matroska/WebM EBML 抽取器，取单条视频轨（V_VP9 / V_MJPEG）逐帧块（绕开上游
// oximedia-container 的 map_codec_id 缺映射）。VP9 经 rusty_vp9、MJPEG 经 rusty_jpeg 逐帧解码。
#[cfg(any(feature = "video", feature = "sys-audio"))]
pub mod mkv_demux;
// 纯 Rust FLV(Flash Video) 解封装器：抽单条 H.264(AVC) 视频轨 + 一路 AAC 音频轨，
// 视频 AVCC 载荷/音频 ASC+裸 AU 皆与 MP4 同构，直接复用既有 rusty_h264/rusty_aac 解码链。
#[cfg(any(feature = "video", feature = "sys-audio"))]
pub mod flv_demux;
// HLS(M3U8) 远程点播子系统（feature `sys-hls` 门控，默认关，零回归）：
// 手写 HTTP/1.1(明文无 TLS, 仅 std::net) + m3u8 播放列表解析 + MPEG-TS 解封装(Annex-B H.264 + ADTS AAC)，
// 复用同款 rusty_h264/rusty_aac 解码链。依赖仅 std::net，故 wasm 目标不启用（std::net 在 wasm32 不可用）。
#[cfg(feature = "sys-hls")]
pub mod hls_http;
#[cfg(feature = "sys-hls")]
pub mod hls_playlist;
#[cfg(feature = "sys-hls")]
pub mod ts_demux;
// 视频播放引擎：真实现（解封装 + H.264/VP9/MJPEG 解码 + 播放线程）随 `video` feature 编译；
// 关闭时用同路径空实现顶替——两文件导出的 `VideoFrame`/`VideoShared`/`VideoCmd`/`VideoEngine`
// 完全同形，`video.rs` 与工厂链路无需 `#[cfg]` 分叉。
#[cfg(feature = "video")]
pub mod video_player;
#[cfg(not(feature = "video"))]
#[path = "video_player_stub.rs"]
pub mod video_player;
pub mod video;
pub mod audio;
// 文档预览后端（Preview 组件）：真实现随 `preview` feature + 桌面 target 编译（zpdf/docboss/
// betteroffice-xlsx/cosmic-text 全在内）；其余情形（未开 feature / Web/Android/iOS）用同路径桩
// `preview_backend_stub.rs` 顶替——两文件导出 API 完全同形（PreviewKind/RenderedPage/detect_kind/
// render_page/PREVIEW_ENABLED），`preview.rs` 组件与工厂链路无需任何 `#[cfg]` 分叉（对齐 video_player）。
#[cfg(all(feature = "preview", any(windows, target_os = "macos", target_os = "linux")))]
pub mod preview_backend;
#[cfg(not(all(feature = "preview", any(windows, target_os = "macos", target_os = "linux"))))]
#[path = "preview_backend_stub.rs"]
pub mod preview_backend;
// 文档预览组件本体：无条件编译（DSL 照常解析、布局照常参与、@change/@load 照常注册）；
// 是否真出图取决于上面的 preview_backend（真/桩），组件本身零 `#[cfg]` 分叉。
pub mod preview;
// 摄像头采集门面（非 DSL 组件）：无 widget 实例，按逻辑 id 全局管理 nokhwa 采集线程，
// 帧经 LoadingTick 驱动上屏到绑定的 Surface；Web/Android/iOS 下 open 走 stub 失败。
pub mod camera;
// 摄像头录像（H.264→MP4 写盘线程）：仅 `sys-camera-record` + 桌面三端编译真实后端，
// 其余目标为 `start` 恒失败的空实现（模块本身无条件编译，门控在模块内部）。
pub(crate) mod camera_record;
// 麦克风采集门面（非 DSL 组件）：与 camera 同构（静态 API + 全局注册表 + 异步受理），
// 原生端 cpal 输流采集（features `sys-microphone`），Web 端走能力槽注入。
pub mod microphone;
// 网卡枚举门面（非 DSL 组件）：原生端 if-addrs 枚举接口/地址/状态（features `sys-network`），
// Web 端走能力槽（浏览器只给在线状态与连接类型，无法枚举真实网卡）。
pub mod network;
// USB 设备接入门面（非 DSL 组件）：桌面端内建 nusb（features `sys-usb`）做枚举/描述符/
// bulk+interrupt 读写；Web/Android/iOS 未注入 UsbOps 能力槽时 supported() 恒 false。
pub mod usb;

// Scene3D 三维场景组件：组件类型仅 gpu feature 下存在（非 gpu 无此组件）；
// 模块本身无条件编译（视口收集器/全树帧标志等辅助项供 widget_factory 使用）。
pub mod scene3d;

/// 重新导出核心控件类型和函数，方便外部使用
pub use widget_trait::{Widget, WidgetRegistry, WidgetPtr, create_widget};
/// 重新导出布局容器类型
pub use layout::{Layout, LayoutType};
