//! # HuiYu GUI Web 平台 backend
//!
//! 从 `huiyu-gui-core` 拆出的**Web(wasm32) 非阻塞事件循环接缝**：
//! - [`start`]：构建 winit `EventLoop`、UI 消息通道与三个后台任务（UI 消息循环 /
//!   通知定时器 / Loading 定时器），经 `EventLoopExtWebSys::spawn_app` 把控制权交回
//!   浏览器事件循环；异步原语由 tokio_with_wasm 直接适配 JS 事件循环（不可 `block_on`）；
//! - [`executor`]：`tokio_with_wasm` 执行器封装（spawn 经 JS 微任务队列永久存活）；
//! - [`handler`]：`impl ApplicationHandler<UserEvent>`（本地壳 `WebApp` 转发到 core 的
//!   `Application` 单例），含启动窗口两段式回投与 `create_window_wasm`。
//!
//! 使用方式（应用侧，`wasm-pack build --target web`）：
//! ```ignore
//! #[wasm_bindgen(start)]
//! pub fn main() {
//!     let app = huiyu_gui_core::app::app::Application::new();
//!     app.set_start_view("ac/launcher");
//!     huiyu_gui_platform_web::start();
//! }
//! ```
//!
//! 注：本成员仅在 wasm32 目标有实际意义。非 wasm 目标下 `lib.rs` 内容整体被
//! `#[cfg(target_arch = "wasm32")]` 门控为空壳（依赖 winit 的 platform::web 与
//! tokio_with_wasm，均仅存在于 wasm32），故 workspace 根 host 构建不受影响——
//! 该 cfg 是本成员唯一的 target cfg。

#[cfg(target_arch = "wasm32")]
mod executor;
#[cfg(target_arch = "wasm32")]
mod handler;
#[cfg(target_arch = "wasm32")]
mod web_asset;
#[cfg(target_arch = "wasm32")]
mod web_camera;
// tracing -> 浏览器 console 的桥：core 的 callback.slow / callback.stall_scale 走
// tracing，而 wasm 入口原本没有 subscriber，那些 error! 在 Web 上是空操作。
#[cfg(target_arch = "wasm32")]
mod web_kv;
#[cfg(target_arch = "wasm32")]
mod web_log;
#[cfg(target_arch = "wasm32")]
mod web_microphone;
#[cfg(target_arch = "wasm32")]
mod web_network;
#[cfg(target_arch = "wasm32")]
mod web_platform;
// WebCanvasSurface（canvas2D + present_rgba 逐脏矩形上传）仅供软渲回退（feature `soft`，或未开 `wgpu`）；
// 仅开 GPU 直出（`wgpu` 且无 `soft`，走 render-wgpu GpuPresent/WebGPU）时本模块随之 cfg 掉以免 dead_code。
// 门控条件与 handler 软渲分支严格一致（soft 优先）。
#[cfg(all(target_arch = "wasm32", any(not(feature = "wgpu"), feature = "soft")))]
mod web_surface;

#[cfg(target_arch = "wasm32")]
pub use run_pub::*;

/// 宿主页预取资源接线（`app_main!` 的 wasm 入口在内嵌资源表之后调用）。
///
/// `js_fetch_count` 为诊断探针：多窗口场景下从宿主页取字体的次数应恒为 1。
#[cfg(target_arch = "wasm32")]
pub use web_asset::{install_prefetched_assets, js_fetch_count};

#[cfg(target_arch = "wasm32")]
mod run_pub {
    use super::executor::Executor;
    use super::handler::WebApp;
    use huiyu_gui_core::app::app::{Application, UserEvent};
    use huiyu_gui_core::event::UiMessage;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    // 与 core 的 `tokio_with_wasm as tokio` 别名同源：unbounded_channel 产出的
    // Sender/Receiver 类型才能与 core 的 UiSender/UiReceiver 跨 crate 一致。
    use tokio_with_wasm as tokio;
    use winit::event_loop::EventLoop;
    use winit::platform::web::EventLoopExtWebSys;

    /// 启动 Web 事件循环（**非阻塞**：立即返回，控制权交回浏览器事件循环）。
    ///
    /// 前置条件：已调用 `Application::new()` 并完成 `set_start_view()` 等装配。
    /// 自 core 的 `Application::exec()` wasm32 分支迁入，逻辑不变。tokio_with_wasm
    /// 自带 JS 事件循环适配（无自有 Runtime/LocalSet）：`spawn` 出的任务经
    /// `wasm_bindgen_futures::spawn_local` 在微任务队列上永久存活，定时器由 JS 唤醒。
    pub fn start() {
        // 最先装两件事，二者都必须早于泵/回调产生任何事件：
        //   1) tracing 全局 subscriber（否则 callback.stall_scale 等 error 在 Web 上静默）；
        //   2) panic 原文输出到浏览器 console（自 example web.rs 入口移入此处统一装配）。
        super::web_log::install();
        console_error_panic_hook::set_once();

        let event_loop = EventLoop::<UserEvent>::with_user_event()
            .build()
            .expect("wasm: EventLoop 构建失败");
        let proxy = Arc::new(event_loop.create_proxy());

        let app = huiyu_gui_core::common::global_api::get_instance();
        app.event_loop_proxy = Some(proxy.clone());

        let (ui_sender, mut ui_receiver) = tokio::sync::mpsc::unbounded_channel::<UiMessage>();
        app.ui_sender = Some(ui_sender.clone());

        // 注入 Web 平台能力（剪贴板 navigator.clipboard / 文件选择 FSA+input 回退）；
        // 需在 ui_sender 就绪后，异步回投（PasteResult/FilePicked）经它回到主循环。
        super::web_platform::install();

        let windows = app.windows.clone();
        let notification_timer_active = app.notification_timer_active.clone();
        let loading_timer_active = app.loading_timer_active.clone();
        // app 为 &'static 引用，drop 实为 no-op（与桌面成员同源写法），改显式 let _ 消警。
        let _ = app;

        let executor = Executor::new();

        // Phase 2（D2）：注入「起一个 UI 线程任务」的能力，供 core 的回调并发调度使用。
        // wasm 无需 Runtime 句柄（JS 事件循环即驱动者），但**注入动作不可省**——槽位为空时
        // `platform::spawn_ui` 返回 false，回调会退化回 inline await（等于白跑一遍并发化）。
        // 下面那条泵任务与本槽用的是同一个 `tokio_with_wasm::spawn`，任务由 JS 微任务队列
        // 与泵交替推进，这正是「回调不冻结画面」在 Web 端的物理形态。
        huiyu_gui_core::platform::set_task_ops(Arc::new(super::executor::UiTaskOps));

        executor.spawn(async move {
            let mut pending: std::collections::VecDeque<UiMessage> = std::collections::VecDeque::new();
            loop {
                let msg = match pending.pop_front() {
                    Some(m) => m,
                    None => match ui_receiver.recv().await {
                        Some(m) => m,
                        None => break,
                    },
                };
                // 鼠标移动/滚轮事件合并：与桌面成员逐行一致（详见 core coalesce_mouse_events）。
                let msg = Application::coalesce_mouse_events(&mut ui_receiver, &mut pending, msg);
                Application::handle_ui_message(&windows, msg).await;
            }
        });

        // 通知更新定时器（100ms 检查通知是否到期，无淡出动画不需要高频）
        // 注：Duration 取 std 路径——tokio_with_wasm 0.9 的 time 模块未重导出该类型（仅内部 use）。
        let notification_timer_sender = ui_sender.clone();
        executor.spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_millis(100));
            loop {
                interval.tick().await;
                if notification_timer_active.load(Ordering::Relaxed) {
                    let _ = notification_timer_sender.send(UiMessage::NotificationTick);
                }
            }
        });

        // Loading 动画定时器（33ms ≈ 30fps，驱动旋转动画/光标闪烁/摄像头帧）。
        // 空闲门控：无动画/聚焦输入/摄像头时不投递消息，避免每秒 30 次唤醒事件循环
        // 与 future 调度的后台噪声（JS 定时器本身仍在，回调仅一次原子 load，开销近零）。
        // 标志由 core 在 LoadingTick 内回写、任何真实 UI 消息重新置位（见 loading_timer_active）。
        // 桌面/Android/iOS 不做此门控：原生事件循环本就被 OS 消息驱动，保持既有行为。
        let loading_timer_sender = ui_sender.clone();
        executor.spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_millis(33));
            loop {
                interval.tick().await;
                if loading_timer_active.load(Ordering::Relaxed) {
                    let _ = loading_timer_sender.send(UiMessage::LoadingTick);
                }
            }
        });

        // Web：spawn_app 非阻塞地把事件循环交给浏览器（立即返回）。
        event_loop.spawn_app(WebApp { executor });
    }
}
