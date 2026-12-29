//! 通用工具模块
//! 
//! 提供跨模块使用的通用工具和类型定义，包括：
//! - `dpi`：DPI 缩放与单位转换
//! - `global`：全局枚举类型（如鼠标按钮）
//!
//! 注：原 `dpi_awareness`（Windows 进程 DPI 感知声明，与事件循环启动强相关）
//! 已随平台化拆分移入 `huiyu-gui-platform-desktop`（Android 成员内为 no-op）。

pub mod global;
pub mod dpi;
/// 跨平台时间源（wasm 下 std::time::Instant/SystemTime 会 panic，换用 web-time）
pub mod time_compat;
/// 资源图片加载 helper（经 AssetProvider 取字节 + image 解码）
pub mod asset_image;
/// 极简 HTTP/1.1 GET 客户端（纯 std::net、无 TLS）：Image 远程图源与 Video HLS 点播共用。
pub mod http_fetch;
/// 全局静态 API 门面：收敛 WidgetFactory / Application 上无 self、操作进程级全局静态状态的
/// 静态关联函数，对外提供统一的 `pub` 入口（原方法降级为 `pub(crate)`，内部实现保持不变）。
pub mod global_api;
/// 后台任务 → 帧 tick 回投原语：起线程跑阻塞活儿、结果入 FIFO 队列、UI 逐帧取回，
/// 收敛应用层反复手写的「thread::spawn + static Mutex + 原子脏标记 + tick 取回」样板。
pub mod task;
/// 性能诊断插桩：`HYGUI_PERF` 环境变量门控的单行耗时日志（见模块头用法约定）。
pub mod perf;
/// Windows 客户区真实物理尺寸查询（winit `inner_size()` 跨屏 DPI 滞后时的权威兜底）。
pub mod win_client;
/// Overlay 整帧离屏导出（P2-10）：内容树 + 常驻层 + 全部 Overlay 合成到 RGBA / PNG。
pub mod frame_export;
/// 框架自绘图标（✓/✕/▸/▾/⌄）的几何绘制收口：不依赖字体，消除 web 缺字方框。
pub mod icon_draw;
/// 类型安全的弹窗 / 菜单句柄与编译期名称校验（advice §29）。
pub mod named_overlay;
