//! # HuiYu GUI 桌面平台 backend
//!
//! 从 `huiyu-gui-core` 拆出的**桌面（Windows/Linux/macOS）事件循环接缝**：
//! - [`run`]：构建 winit `EventLoop`、创建 UI 消息通道与三个后台任务
//!   （UI 消息循环 / 通知定时器 / Loading 定时器），阻塞运行 `ApplicationHandler`；
//! - [`executor`]：原生多线程 tokio Runtime 封装（回调内 `block_on` 合法）；
//! - [`handler`]：`impl ApplicationHandler<UserEvent>`（经 orphan rule 以本地壳
//!   `DesktopApp` 转发到 core 的 `Application` 单例）；
//! - [`dpi_awareness`]：Windows 进程 DPI 感知声明（CRT 启动期 `#[ctor]`）。
//!
//! 使用方式（应用侧）：
//! ```ignore
//! let app = huiyu_gui_core::app::app::Application::new();
//! app.set_start_view("ac/launcher");
//! huiyu_gui_platform_desktop::run();
//! ```
//!
//! ⚠ 与 `huiyu-gui-platform-android` 保持同步：两成员唯一差异 = 事件循环构建
//! （android 需 `EventLoopBuilderExtAndroid::with_android_app`）与 dpi_awareness
//! （android 内为 no-op）。修改任一侧时请对照另一侧。

mod executor;
mod handler;
#[cfg(feature = "sys-webview")]
mod webview;
pub mod dpi_awareness;

use huiyu_gui_core::app::app::{Application, UserEvent};
use huiyu_gui_core::event::{InnerEvent, UiMessage};
use executor::Executor;
use handler::DesktopApp;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::sync::mpsc;
use winit::event_loop::{ControlFlow, EventLoop};

/// 启动桌面事件循环（阻塞调用，直到所有窗口关闭）。
///
/// 前置条件：已调用 `Application::new()` 并完成 `set_start_view()` 等装配。
/// 自 core 的 `Application::exec()` native 分支逐行迁入，逻辑不变。
pub fn run() {
    // DPI 感知的正式声明由 `dpi_awareness` 的 #[ctor] 在 CRT 启动阶段完成
    // （早于任何线程/窗口）。这里再调一次作为兜底：既覆盖极少数 ctor 未生效的链接
    // 形态，也强制引用该模块、避免其所在目标文件被链接器 dead-strip。重复声明会被
    // 系统幂等拒绝，无副作用。
    dpi_awareness::set_process_dpi_aware();

    // N5 修复（时序）：非 .app bundle 的裸二进制从 IDE / 终端拉起时，进程是否被 WindowServer 归类为
    // 「前台 Regular App」存在竞态——漏赢即表现为「进程常驻、无 Dock 图标、cmd+Tab 找不到、窗口时出时不出」
    // （用户 2026-11-01 现场三特征全中）。故在事件循环构建、任何窗口创建**之前**，就主动把激活策略钉为
    // Regular 并申请前台，让进程从与 WindowServer 首次握手起即以前台 App 身份注册。resumed 内 set_visible
    // 之后仍再调一次做兜底（见 handler.rs）。非 macOS 目标此调用为空操作。
    handler::activate_app_front();

    let event_loop = EventLoop::<UserEvent>::with_user_event().build().unwrap();
    let proxy = Arc::new(event_loop.create_proxy());

    let app = huiyu_gui_core::common::global_api::get_instance();
    app.event_loop_proxy = Some(proxy.clone());

    // 注入桌面 WebView 能力槽（feature sys-webview）：`DesktopWebview` 只持 proxy，把指令投递
    // 回主线程；真正的 `wry::WebView` 由主线程 `DesktopApp::webviews` 持有与操作（WebView2 硬性
    // 要求 controller 与父窗口同一 UI 线程创建）。core 便捷函据此走真实叠加。
    #[cfg(feature = "sys-webview")]
    huiyu_gui_core::platform::set_webview_ops(Arc::new(webview::DesktopWebview::new(proxy.clone())));

    let (ui_sender, mut ui_receiver) = mpsc::unbounded_channel::<UiMessage>();
    app.ui_sender = Some(ui_sender.clone());

    let windows = app.windows.clone();
    let notification_timer_active = app.notification_timer_active.clone();
    // app 为 &'static 引用，无需（也无法）提前释放借用；原逐行迁移的 drop(app)
    // 实为 no-op，改显式 let _ 消警。
    let _ = app;

    let executor = Executor::new();

    // UI 消息循环：钉死在专用线程上以 block_on 驱动，**不可**改回 executor.spawn。
    // 多线程 Runtime 下 spawn 的任务在 recv().await 让出后可能被其它 worker 窃取
    // 续跑而迁移线程；而 core（scrollview/rich_text）与示例视图（evenodd_mask/
    // mouse_area_demo）的交互态都存于 thread_local!，前提是「所有回调在同一 UI 线程
    // 顺序执行」。任务漂移会使 thread_local 在 worker 间分裂：拖拽松开后小球回弹到
    // 拖动前位置、滚轮时两个位置交替跳动、悬停高亮一闪即没。Runtime::block_on 驱动
    // 的未来永不迁移线程，专用线程即恢复该单线程契约；定时器类任务无状态、仍可 spawn。
    let rt = executor.runtime();
    std::thread::Builder::new()
        .name("huiyu-ui-loop".to_string())
        .spawn(move || {
            rt.block_on(async move {
                let mut pending: std::collections::VecDeque<UiMessage> = std::collections::VecDeque::new();
                // 滚动诊断（HYGUI_WHEEL_DIAG，默认关）：原始轮=winit 线程收到的滚轮数,
                // 处理轮=合并后 UI 循环真正处理的滚轮数,队列=合并前排队的消息数。
                // raw≫processed 且队列持续增长 → coalescer 对触控板未生效/循环跟不上。
                let diag = std::env::var("HYGUI_WHEEL_DIAG").is_ok();
                let mut processed_wheels: u64 = 0;
                let mut max_queue: usize = 0;
                let mut last_log = std::time::Instant::now();
                loop {
                    let msg = match pending.pop_front() {
                        Some(m) => m,
                        None => match ui_receiver.recv().await {
                            Some(m) => m,
                            None => break,
                        },
                    };
                    let queue_len = ui_receiver.len();
                    let is_wheel = matches!(msg, UiMessage::InnerEvent(_, InnerEvent::MouseWheelEvent(..)));
                    // 鼠标移动/滚轮事件合并：高频事件连续到达时排空队列中同类事件，
                    // 移动取最新位置、滚轮累计增量，一次处理 + 一次渲染。此前逐事件
                    // 处理+渲染会造成排队延迟，8ms 节流跳过渲染则直接丢帧。
                    let msg = Application::coalesce_mouse_events(&mut ui_receiver, &mut pending, msg);
                    if is_wheel {
                        processed_wheels += 1;
                        if queue_len > max_queue {
                            max_queue = queue_len;
                        }
                    }
                    if diag && last_log.elapsed().as_millis() >= 500 {
                        use std::io::Write;
                        let raw = handler::WHEEL_RAW.load(std::sync::atomic::Ordering::Relaxed);
                        if let Ok(mut f) = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open("/tmp/hy_wheel.log")
                        {
                            let _ = writeln!(
                                f,
                                "raw={} processed_wheels={} queue_now={} max_queue={} pending={}",
                                raw,
                                processed_wheels,
                                queue_len,
                                max_queue,
                                pending.len()
                            );
                        }
                        last_log = std::time::Instant::now();
                        max_queue = 0;
                    }
                    Application::handle_ui_message(&windows, msg).await;
                }
            });
        })
        .expect("failed to spawn UI loop thread");

    // 通知更新定时器（100ms 检查通知是否到期，无淡出动画不需要高频）
    // 只在有通知时激活，避免空转影响性能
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

    // Loading 动画定时器（33ms ≈ 30fps，驱动旋转动画）
    let loading_timer_sender = ui_sender.clone();
    executor.spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(33));
        loop {
            interval.tick().await;
            let _ = loading_timer_sender.send(UiMessage::LoadingTick);
        }
    });

    event_loop.set_control_flow(ControlFlow::Wait);
    // 原生（桌面/Android）：阻塞式 run_app，回调内可 block_on（独立于 tokio worker 的线程）。
    let mut desktop = DesktopApp {
        executor,
        pending_files: Vec::new(),
        #[cfg(feature = "sys-webview")]
        webviews: std::collections::HashMap::new(),
        #[cfg(feature = "sys-webview")]
        creating: std::collections::HashSet::new(),
    };
    event_loop.run_app(&mut desktop).unwrap();
}
