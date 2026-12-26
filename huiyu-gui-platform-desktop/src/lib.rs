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
mod tray;
#[cfg(feature = "sys-webview")]
mod webview;
pub mod dpi_awareness;

use huiyu_gui_core::app::app::{Application, UserEvent};
use huiyu_gui_core::event::UiMessage;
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
    // Git Bash / MSYS 环境规整（仅 Windows + sys-webview）：必须在任何子线程与 WebView2 创建之前完成。
    #[cfg(all(windows, feature = "sys-webview"))]
    webview::sanitize_msys_env();

    // macOS 渲染线程死锁修复：登记当前（winit 主）线程 id，供 core 判定「几何 getter 可否实时调
    // winit」。UI 消息循环线程随后从本线程 spawn 出去，据此识别为非主线程，渲染路径改走缓存几何，
    // 避免持窗口锁时 `inner_size()` dispatch 回本线程、与本线程争锁死锁（见 core window.rs on_main_thread）。
    huiyu_gui_core::window::window::register_main_thread();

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

    // 单实例：`event_loop_proxy` 就绪后启动 accept 监听线程（仅当本进程为首实例、进程守卫
    // 持有 listener 时才真正起线程；次实例早已在 `desktop_main` 转发并 exit，不会走到这里）。收到的
    // 次实例 argv 经 proxy 投回主线程 `user_event` 做尽力显窗。非首实例守卫为空 ⇒ 本步 no-op。
    huiyu_gui_core::app::single_instance::start_server();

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
    // Phase 2（D2）起 UI Runtime 已是 current_thread 风味——其上 `spawn` 的任务不会迁移线程，
    // 但泵本身仍必须由本线程**独占驱动**：单线程契约的依据从「block_on 驱动的未来永不迁移」
    // 升级为「这条队列只有这一个驱动者」。core（scrollview/rich_text）与示例视图
    // （evenodd_mask/mouse_area_demo）的交互态存于 thread_local!，前提是「所有回调在同一 UI
    // 线程顺序执行」；泵若沦为多线程 Runtime 的任务，thread_local 会在 worker 间分裂——
    // 拖拽松开后小球回弹到拖动前位置、滚轮时两个位置交替跳动、悬停高亮一闪即没。
    // 回调改成并发任务后，「同一视图的回调不交错」由 core 的每视图 FIFO 保证
    // （见 app::callback_pump），定时器类任务无状态、照旧 spawn。
    let rt = executor.runtime();
    // Phase 2（D2）：把「起一个 UI 线程任务」的能力交给 core 的回调并发调度
    // （`app::callback_pump`）。必须在 UI 循环线程拉起**之前**注入，否则头几条消息会因
    // 槽位为空而退化回 inline await（功能正确，但等于白跑一遍并发化）。句柄与下面的 `rt`
    // 必须是同一条 Runtime——任务只有被泵的 `block_on` 轮询才推进。
    huiyu_gui_core::platform::set_task_ops(Arc::new(executor::UiTaskOps::new(rt.clone())));

    // M36：注入**降级**托盘 / 通知后端（与 Web / Android / iOS 同款，纯 Rust，不引 FFI）。
    // 二者都如实上报 `CapabilityTier::Degraded`；真 OS 托盘图标 / Toast 未接，门面据档位向页面暴露降级态。
    // 放在 UI 循环线程拉起前注入，与其余能力槽同款时序（槽位先于第一条业务消息就绪）。
    huiyu_gui_core::platform::set_tray_ops(Arc::new(tray::DegradedTray::new()));
    huiyu_gui_core::platform::set_notification_ops(Arc::new(tray::DegradedNotification));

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
                    // 鼠标移动/滚轮事件合并：高频事件连续到达时排空队列中同类事件，
                    // 移动取最新位置、滚轮累计增量，一次处理 + 一次渲染。此前逐事件
                    // 处理+渲染会造成排队延迟，8ms 节流跳过渲染则直接丢帧。
                    let msg = Application::coalesce_mouse_events(&mut ui_receiver, &mut pending, msg);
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
        pending_pos: None,
        #[cfg(feature = "sys-webview")]
        webviews: std::collections::HashMap::new(),
        #[cfg(feature = "sys-webview")]
        creating: std::collections::HashSet::new(),
    };
    event_loop.run_app(&mut desktop).unwrap();
}
