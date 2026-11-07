//! # HuiYu GUI iOS 平台 backend
//!
//! 从 `huiyu-gui-core` 拆出的 **iOS 事件循环接缝**，结构与 android/desktop 成员一致：
//! - [`run`]：构建 winit `EventLoop`、UI 消息通道与后台任务，阻塞运行 `ApplicationHandler`；
//! - `executor`：原生多线程 tokio Runtime 封装（与桌面/android 成员逐行一致）；
//! - `handler`：`impl ApplicationHandler<UserEvent>`（本地壳 `IosApp` 转发到 core 单例）；
//! - `metal_surface`：core [`PresentSurface`](huiyu_gui_core::window::window::PresentSurface)
//!   的 Metal 实现（softbuffer 无 iOS 后端）；
//! - `ios_platform`：UIPasteboard 剪贴板 / UIDocumentPicker 文件选择；
//! - `ios_camera`：Camera 组件采集后端（AVFoundation 会话 + 推帧回调）；
//! - `logging`：tracing → os_log/NSLog 桥。
//!
//! ⚠ 与 `huiyu-gui-platform-desktop` / `huiyu-gui-platform-android` 的 handler.rs/executor.rs
//!   保持同步，差异仅限：事件循环构建、建窗（iOS 全屏、无 OS 屏幕面丢失修复所需分支）、
//!   以及呈现表面（此处 Metal 而非 softbuffer）。
//!
//! 注：本成员仅在 `target_os = "ios"` 下有实际内容；其余目标 lib.rs 整体被 cfg 门控为
//! 空壳（objc2 全家桶依赖仅存在于 ios 目标），故 workspace 根 host 构建不受影响。

#[cfg(target_os = "ios")]
mod executor;
#[cfg(target_os = "ios")]
mod handler;
#[cfg(target_os = "ios")]
mod metal_surface;
#[cfg(target_os = "ios")]
mod ios_platform;
#[cfg(target_os = "ios")]
mod ios_camera;
#[cfg(target_os = "ios")]
mod logging;
#[cfg(all(target_os = "ios", feature = "sys-webview"))]
mod webview;

#[cfg(target_os = "ios")]
pub use run_pub::*;

#[cfg(target_os = "ios")]
mod run_pub {
    use super::executor::Executor;
    use super::handler::IosApp;
    use huiyu_gui_core::app::app::{Application, UserEvent};
    use huiyu_gui_core::event::UiMessage;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use tokio::sync::mpsc;
    use winit::event_loop::{ControlFlow, EventLoop};

    /// 启动 iOS 事件循环（阻塞调用）。由 `app_main!` 生成的 iOS 入口
    /// （`UIApplicationMain` 的 delegate 回调）调用。
    ///
    /// 前置条件：已调用 `Application::new()` 并完成 `set_start_view()` 等装配。
    pub fn run() {
        // 日志桥：os_log/NSLog（iOS 无控制台，不装订阅者则诊断日志全丢）。
        super::logging::init();

        let event_loop = EventLoop::<UserEvent>::with_user_event()
            .build()
            .expect("ios: EventLoop 构建失败");
        let proxy = Arc::new(event_loop.create_proxy());

        let application = huiyu_gui_core::common::global_api::get_instance();
        application.event_loop_proxy = Some(proxy.clone());

        // 注入 iOS WebView 能力槽（feature sys-webview）：IosWebview 只持 proxy、把指令
        // 投递回主线程执行，满足 core 槽的 Send + Sync 约束；core 便捷函数据此走真实叠加。
        #[cfg(feature = "sys-webview")]
        huiyu_gui_core::platform::set_webview_ops(Arc::new(webview::IosWebview::new(proxy.clone())));

        let (ui_sender, mut ui_receiver) = mpsc::unbounded_channel::<UiMessage>();
        application.ui_sender = Some(ui_sender.clone());

        // 注入 iOS 平台能力（UIPasteboard 剪贴板 / UIDocumentPicker 文件选择）；
        // 需在 ui_sender 就绪后，异步回投（PasteResult/FilePicked）经它回到主循环。
        super::ios_platform::install();

        let windows = application.windows.clone();
        let notification_timer_active = application.notification_timer_active.clone();
        let _ = application;

        let executor = Executor::new();

        // UI 消息循环：钉死在专用线程上以 block_on 驱动，**不可**改回 executor.spawn。
        // Phase 2（D2）起 UI Runtime 已是 current_thread 风味——其上 `spawn` 的任务不会迁移
        // 线程，但泵本身仍必须由本线程**独占驱动**：单线程契约的依据从「block_on 驱动的未来
        // 永不迁移」升级为「这条队列只有这一个驱动者」。core（scrollview/rich_text）与示例
        // 视图（evenodd_mask/mouse_area_demo）的交互态存于 thread_local!，前提是「所有回调在
        // 同一 UI 线程顺序执行」；泵若沦为多线程 Runtime 的任务，thread_local 会在 worker 间
        // 分裂——拖拽松开后小球回弹到拖动前位置、滚轮时两个位置交替跳动、悬停高亮一闪即没。
        // 回调改成并发任务后，「同一视图的回调不交错」由 core 的每视图 FIFO 保证
        // （见 app::callback_pump），定时器类任务无状态、照旧 spawn。
        let rt = executor.runtime();
        // Phase 2（D2）：把「起一个 UI 线程任务」的能力交给 core 的回调并发调度
        // （`app::callback_pump`）。必须在 UI 循环线程拉起**之前**注入，否则头几条消息会因
        // 槽位为空而退化回 inline await（功能正确，但等于白跑一遍并发化）。句柄与上面的 `rt`
        // 必须是同一条 Runtime——任务只有被泵的 `block_on` 轮询才推进。
        huiyu_gui_core::platform::set_task_ops(Arc::new(super::executor::UiTaskOps::new(rt.clone())));
        std::thread::Builder::new()
            .name("huiyu-ui-loop".to_string())
            .spawn(move || {
                rt.block_on(async move {
                    let mut pending: std::collections::VecDeque<UiMessage> = std::collections::VecDeque::new();
                    loop {
                        let msg = match pending.pop_front() {
                            Some(m) => m,
                            None => match ui_receiver.recv().await {
                                Some(m) => m,
                                None => break,
                            },
                        };
                        let msg = Application::coalesce_mouse_events(&mut ui_receiver, &mut pending, msg);
                        Application::handle_ui_message(&windows, msg).await;
                    }
                });
            })
            .expect("failed to spawn UI loop thread");

        // 通知更新定时器（100ms）
        let notification_timer_sender = ui_sender.clone();
        executor.spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));
            loop {
                interval.tick().await;
                if notification_timer_active.load(Ordering::Relaxed) {
                    let _ = notification_timer_sender.send(UiMessage::NotificationTick);
                }
            }
        });

        // Loading 动画定时器（33ms ≈ 30fps）
        let loading_timer_sender = ui_sender.clone();
        executor.spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(33));
            loop {
                interval.tick().await;
                let _ = loading_timer_sender.send(UiMessage::LoadingTick);
            }
        });

        event_loop.set_control_flow(ControlFlow::Wait);
        // 原生（桌面/Android/iOS）：阻塞式 run_app，回调内可 block_on。
        let mut ios = IosApp {
            executor,
            #[cfg(feature = "sys-webview")]
            webviews: std::collections::HashMap::new(),
            #[cfg(feature = "sys-webview")]
            creating: std::collections::HashSet::new(),
        };
        event_loop.run_app(&mut ios).unwrap();
    }
}
