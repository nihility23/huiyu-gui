//! # HuiYu GUI Android 平台 backend
//!
//! 从 `huiyu-gui-core` 拆出的**Android 事件循环接缝**，结构与桌面成员
//! `huiyu-gui-platform-desktop` 一致（回调体逐行同步）：
//! - [`run`]：接收 `android_main` 传入的 `AndroidApp`，经
//!   `EventLoopBuilderExtAndroid::with_android_app` 构建事件循环后阻塞运行
//!   `ApplicationHandler`（替代原 core 内的 `ANDROID_APP` static 与 `set_android_app`）；
//! - [`executor`]：原生多线程 tokio Runtime 封装（与桌面成员一致）；
//! - [`handler`]：`impl ApplicationHandler<UserEvent>`（本地壳 `NativeApp` 转发到
//!   core 的 `Application` 单例）；
//! - [`surface`]：原生呈现面 `AndroidSurface`（直接锁 `ANativeWindow` 缓冲写像素，
//!   替代 core 的 `SoftbufferSurface`——其 android 后端每帧整幅转换/分配/逐字节重排）；
//! - [`dpi_awareness`]：no-op（Windows API 与 Android 无关）；
//! - [`logging`]：tracing → logcat 桥，使 `[PERF]`/`[SV_SCROLL]` 等诊断日志在
//!   `adb logcat -s HuiyuGui` 中可见（Android 无控制台，不装订阅者则全部丢弃）；
//! - `android_camera`：Camera 组件的 NDK Camera2 真采集后端（`ACameraManager` +
//!   `AImageReader` 纯 Rust FFI），`install()` 注入 core 的 CameraOps 能力槽。
//!
//! 使用方式（应用侧，android-activity native-activity 模式）：
//! ```ignore
//! #[unsafe(no_mangle)]
//! pub fn android_main(app: android_activity::AndroidApp) {
//!     let application = huiyu_gui_core::app::app::Application::new();
//!     application.set_start_view("ac/launcher");
//!     huiyu_gui_platform_android::run(app);
//! }
//! ```
//!
//! ⚠ 与 `huiyu-gui-platform-desktop` 保持同步：两成员唯一差异 = 事件循环构建
//! （本成员需 with_android_app）与 dpi_awareness（本成员 no-op）。
//! 注：本成员仅在 android 目标上有实际意义；非 android 目标下 lib.rs 整体不编译
//! （winit 的 platform::android 模块仅在 android 目标导出），故 workspace 根构建
//! 对本成员按 target 短路为空壳——该 cfg 仅存在于 lib.rs 顶部两行。

mod executor;
#[cfg(target_os = "android")]
mod android_platform;
#[cfg(target_os = "android")]
mod handler;
#[cfg(target_os = "android")]
mod logging;
// 原生呈现面（ANativeWindow 直写）：替代 core 的 SoftbufferSurface（见模块注释）。
#[cfg(target_os = "android")]
mod surface;
// Html 组件 JNI 真嵌 WebView 后端（feature 门控；未开启时由 android_platform 注入 no-op 桩）。
#[cfg(all(target_os = "android", feature = "sys-webview"))]
mod webview;
// Camera 组件的 NDK Camera2 采集后端（android_camera.rs）：由 android_platform::install 注入。
#[cfg(all(target_os = "android", feature = "sys-camera"))]
mod android_camera;
// 运行期 hazardous 权限桥（JNI 查询 + 壳 Activity 弹框）：cameras/microphone 共用。
#[cfg(target_os = "android")]
mod permissions;
// 软键盘桥（JNI 弹/收 + HuiyuIme 文本回传）：core ime_mode 信号 → about_to_wait 轮询跃迁，
// 见模块注释。
#[cfg(target_os = "android")]
mod android_ime;
#[cfg(target_os = "android")]
pub mod dpi_awareness;

#[cfg(target_os = "android")]
pub use run_pub::*;

#[cfg(target_os = "android")]
mod run_pub {
    use super::executor::Executor;
    use super::handler::NativeApp;
    use huiyu_gui_core::app::app::{Application, UserEvent};
    use huiyu_gui_core::event::UiMessage;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use tokio::sync::mpsc;
    use winit::event_loop::{ControlFlow, EventLoop};
    use winit::platform::android::activity::AndroidApp;
    use winit::platform::android::EventLoopBuilderExtAndroid;

    /// 启动 Android 事件循环（阻塞调用，直到所有窗口关闭）。
    ///
    /// 前置条件：已调用 `Application::new()` 并完成 `set_start_view()` 等装配。
    /// `app` 为 `android_main` 入口收到的 `AndroidApp`（原 core `set_android_app` +
    /// `ANDROID_APP` static 的职责：直接交给 winit 构建事件循环，不再全局暂存）。
    pub fn run(app: AndroidApp) {
        // 日志桥：装 tracing → logcat 订阅者（幂等）。Android 无控制台，不装则所有
        // `tracing` 诊断输出被丢弃，真机卡顿/渲染耗时无从定位。
        super::logging::init();

        // 临时目录归位：Android 上 `std::env::temp_dir()` 缺省指向 `/data/local/tmp` 之类的
        // 应用无权写入的路径，任何「落盘旁路」（如看门狗 `huiyu-cb-deadlock-<pid>.txt`）都会
        // 静默写失败（日志只剩 `<落盘失败>`）。这里把 `TMPDIR` 指到应用私有可写目录，
        // 令 `temp_dir()` 在有 JNI 上下文之前就可用；必须早于事件循环构建。
        if let Some(dir) = app.internal_data_path() {
            let dir = dir.join("tmp");
            if std::fs::create_dir_all(&dir).is_ok() {
                // SAFETY: 启动装配期，事件循环与 UI 线程尚未起，无并发读写 env。
                unsafe { std::env::set_var("TMPDIR", &dir) };
                tracing::info!("android tmpdir -> {}", dir.display());
            } else {
                tracing::warn!("android tmpdir unavailable: {}", dir.display());
            }
        }

        // DPI 声明：Android 由系统上报真实 scale_factor，此调用为 no-op（保持与
        // 桌面成员调用点逐行同构）。
        super::dpi_awareness::set_process_dpi_aware();

        // 事件循环构建：Android 必须把 `android_main` 传入的 `AndroidApp` 交给 winit
        // （`EventLoopBuilderExtAndroid::with_android_app`），否则后端拿不到 Activity 上下文。
        // 移交前先把 Activity 存成自有全局引用：JNI 桥（SAF/摄像头/WebView）要的是 **Activity**，
        // 而 ndk-context 里存的是 Application（详见 android_platform::install_activity）。
        super::android_platform::install_activity(&app);
        let event_loop = EventLoop::<UserEvent>::with_user_event()
            .with_android_app(app)
            .build()
            .unwrap();
        let proxy = Arc::new(event_loop.create_proxy());

        let application = huiyu_gui_core::common::global_api::get_instance();
        application.event_loop_proxy = Some(proxy.clone());

        let (ui_sender, mut ui_receiver) = mpsc::unbounded_channel::<UiMessage>();
        application.ui_sender = Some(ui_sender.clone());

        // 注入 Android 平台能力（JNI 剪贴板 / SAF 文件选择）；需在 ui_sender 就绪后，
        // 异步回投（FilePicked）经它回到主循环。
        super::android_platform::install();

        let windows = application.windows.clone();
        let notification_timer_active = application.notification_timer_active.clone();
        // 引用上的 drop 实为 no-op（与桌面/Web 成员同源写法），改显式 let _ 消警。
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
        let mut native = NativeApp { executor };
        event_loop.run_app(&mut native).unwrap();
    }
}
