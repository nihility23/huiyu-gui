//! 应用程序模块
//! 
//! 提供 GUI 应用的核心入口和生命周期管理。
//! 包含 `Application` 结构体：平台无关的应用状态与异步处理逻辑
//! （多窗口管理、UI 消息处理、渲染调度等）。
//! winit 事件循环接缝（阻塞/非阻塞回调、建窗、运行时 Executor）已拆入
//! 独立成员：`huiyu-gui-platform-desktop` / `huiyu-gui-platform-android` / `huiyu-gui-platform-web`。

pub mod app;
/// 视图导航上下文（跨视图传值基座，M17 L8）：进程级 key→value 上下文袋，
/// 供原地导航前写入、目标视图回读（消费式 `take` / 持久式 `get`）。
pub mod nav_context;