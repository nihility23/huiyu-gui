//! 应用程序模块
//! 
//! 提供 GUI 应用的核心入口和生命周期管理。
//! 包含 `Application` 结构体：平台无关的应用状态与异步处理逻辑
//! （多窗口管理、UI 消息处理、渲染调度等）。
//! winit 事件循环接缝（阻塞/非阻塞回调、建窗、运行时 Executor）已拆入
//! 独立成员：`huiyu-gui-platform-desktop` / `huiyu-gui-platform-android` / `huiyu-gui-platform-web`。

pub mod app;