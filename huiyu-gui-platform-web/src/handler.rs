//! Web(wasm32) 事件循环接缝：`impl ApplicationHandler<UserEvent>`（自 core `app.rs` wasm 段迁入）。
//!
//! 与原生 backend 的三处根本差异（core 拆分前 wasm 段即如此设计）：
//! 1. **非阻塞**：浏览器单线程，回调内不可 `block_on`，凡异步处一律经
//!    [`Executor::spawn`](crate::executor::Executor::spawn) 回投到 `LocalSet`；
//! 2. **启动窗口两段式**：`resumed` 只有异步注册视图（无 `ActiveEventLoop` 不能建窗），
//!    故经 [`startup_wasm`] 注册后把 `(view_id, WindowDefinition)` 暂存 thread_local，
//!    再 `send_event(UserEvent::StartupWindowsReady)` 回投，由 `user_event` 在持有
//!    `ActiveEventLoop` 时逐个 [`create_window_wasm`]；
//! 3. **建窗属性**：经 `WindowAttributesExtWebSys::with_append(true)` 把 canvas 追加到 DOM，
//!    且不支持 position/maximized/fullscreen/always_on_top/enabled_buttons 等桌面专属属性；
//! 4. **一个标签页 = 一个顶层窗口**：无系统多窗口，因此 `Window` 根视图的导航由 core 侧改走
//!    [`WindowOps`](huiyu_gui_core::platform::WindowOps) 能力槽另开标签页（见 `web_platform::WebWindow`），
//!    新标签页启动时按 URL 的 `?view=` 覆盖编译期 start_view，首帧即渲染那个视图。
//!
//! orphan rule 说明：`ApplicationHandler`（winit foreign trait）无法再为 core 的 `Application`
//! （foreign type）实现，故以本地壳 [`WebApp`] 实现，应用状态经 `huiyu_gui_core::common::global_api::get_instance()`
//! 访问；`self.<应用字段>` 一律改为 `app.<字段>`，`Self::<关联函数>` 改为 `Application::<关联函数>`。

use crate::executor::Executor;
use huiyu_gui_common::util::time_util;
use huiyu_gui_core::app::app::{Application, UserEvent};
use huiyu_gui_core::common::global::Mouse;
use huiyu_gui_core::event::{InnerEvent, Pos, UiMessage};
use huiyu_gui_core::ui::ViewId;
use huiyu_gui_core::window::window::{Window, WindowAttr};
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::ui::WidgetFactory;
use huiyu_gui_ui::tree::locate::WindowDefinition;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tracing::{debug, warn};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window as WinitWindow, WindowId};
use winit::platform::web::WindowExtWebSys;
// 软渲回退（feature `soft`，或未开 `wgpu`）才用 WebCanvasSurface 逐脏矩形 present_rgba 上传；
// 仅开 GPU 直出（`wgpu` 且无 `soft`）时走 render-wgpu GpuPresent（WebGPU 直出），本导入随之 cfg 掉。
#[cfg(any(not(feature = "wgpu"), feature = "soft"))]
use crate::web_surface::WebCanvasSurface;

thread_local! {
    /// `startup_wasm` 异步注册完成后的就绪窗口列表，等待 `StartupWindowsReady` 回投建窗。
    static WEB_STARTUP_WINDOWS: RefCell<Vec<(ViewId, WindowDefinition)>> = const { RefCell::new(Vec::new()) };
    /// 主视图 ID（load/startup 路径产出，暂存以备回投阶段读取，与原生 `app.main_view_id` 双写）。
    static WEB_MAIN_VIEW_ID: RefCell<Option<ViewId>> = const { RefCell::new(None) };
}

/// 防重入：`resumed` 在 wasm 上可能被多次触发，仅首次启动异步注册。
static WEB_RESUMED: AtomicBool = AtomicBool::new(false);

/// 是否已按下但尚未收到抬起。Web 上「按下即开新标签页」的交互（`Window` 根视图导航经
/// [`WindowOps`] 走 `window.open`）会让抬起事件落到**新**标签页，本页此后再收不到
/// `pointerup`，`Button::is_pressed` 之类的按下态便永久停在按下背景色上。
/// 故在页面被切走/失焦时据本标志补发一次抬起（见 [`release_stuck_press`]）。
static WEB_POINTER_DOWN: AtomicBool = AtomicBool::new(false);

/// 页面失焦/被切走时补发一次鼠标抬起，复位卡在按下态的组件。
///
/// 触发时机：winit 的 web 后端在 `document` 上监听 `visibilitychange` 并映射为
/// `WindowEvent::Occluded(!可见)`（见 `platform_impl/web/event_loop/runner.rs`），故新开
/// 标签页抢走前台时本页一定能收到 `Occluded(true)`；`Focused(false)`（canvas 的 `blur`）
/// 作为补充信号，覆盖「浏览器窗口失焦但页面仍可见」的同类丢抬起场景。
///
/// 仅在有按下未抬起时补发：抬起处理会遍历全部组件并做一次绑定同步 + 重绘，无按下时
/// 属纯浪费；补发坐标取最后一次已知的鼠标位置——抬起态复位与坐标无关（注册表的
/// `handle_mouse_release` 对 `is_pressed`/拖拽态是无条件全量清理），无需精确。
///
/// [`WindowOps`]: huiyu_gui_core::platform::WindowOps
fn release_stuck_press(wid: u64) {
    if !WEB_POINTER_DOWN.swap(false, Ordering::Relaxed) {
        return;
    }
    let app = huiyu_gui_core::common::global_api::get_instance();
    let pos = app.last_mouse_pos.clone().unwrap_or_else(|| Pos::new(0.0, 0.0));
    if let Some(sender) = &app.ui_sender {
        // 键位不被下游读取（`MouseReleaseEvent` 分支只用坐标），取 Left 即可。
        let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseReleaseEvent(wid, Mouse::Left, pos)));
    }
}

/// 双击判定的位置容差（逻辑像素）：两次左键按下除时间窗外，横向/纵向偏移均需小于该值
/// 才认定为双击（对齐 OS 双击的「小方块」语义，防止 300ms 内不同位置的独立单击误触发）。
const DOUBLE_CLICK_MAX_DIST: f32 = 16.0;

/// Web 渲染缓冲封顶的最大 devicePixelRatio：超过它的高分屏（Retina/4K/手机）按此比降采样，
/// 削减 tiny-skia 光栅化与 canvas 上传的物理像素数。取极大值 = 关闭降采样、保清晰度。
/// 仅影响 web，桌面/Android/iOS 的 `render_scale` 恒为 1.0。
const WEB_RENDER_SCALE_CAP: f32 = f32::MAX;

/// 低 DPI 屏（典型 100% 扩展屏 / 嵌入预览面板，dpr≤1.5）的整体超采样倍率。
///
/// 与桌面不同：web 的 canvas 有「后备缓冲尺寸」与「CSS 显示尺寸」两套。把渲染面（=canvas
/// backing store）放大到 2x、CSS 尺寸保持 100vw/100vh 不变，浏览器会用原生高质量滤波把
/// 2x 图降采样到 1x 显示——这正是 retina 屏文字清晰的原理。1x 光栅化下 tiny-skia 把笔画
/// 摊薄到像素之间（关子像素只让灰边更均匀、无法根治），2x 光栅化让笔画落在更细网格上。
///
/// 高 DPI 屏（dpr>1.5）本身像素充足，保持 1x，避免 2x→4x 白白翻 4 倍光栅开销。
const WEB_LOW_DPI_SUPERSAMPLE: f32 = 2.0;
/// 启用低 DPI 超采样的 dpr 上限（100% 屏 dpr=1；125% 约 1.25，均命中）。
const WEB_SUPERSAMPLE_DPR_MAX: f32 = 1.5;

/// 由真 DPR 求渲染缩放比：
/// - 低 DPI（dpr≤1.5）→ 2x 超采样（canvas 后备缓冲放大，浏览器降采样）；
/// - 高于 CAP → 按比例降采样（CAP=f32::MAX，此分支不触发）；
/// - 其余 → 1.0。
fn web_render_scale(dpr: f32) -> f32 {
    if dpr > 0.0 && dpr <= WEB_SUPERSAMPLE_DPR_MAX {
        WEB_LOW_DPI_SUPERSAMPLE
    } else if dpr > WEB_RENDER_SCALE_CAP && dpr > 0.0 {
        WEB_RENDER_SCALE_CAP / dpr
    } else {
        1.0
    }
}

/// 建窗首帧尺寸对齐（Web）：浏览器首帧布局常尚未完成，`create_window_wasm` 里 `inner_size()`
/// 返回 0，部件树遂按兜底的 config 逻辑尺寸（如 1080×720）构建；而 ResizeObserver 抛出的
/// **首个** `Resized` 事件几乎必在窗口 `insert` 进 `windows` 表之前到达，被 `Resized` 分支的
/// `ws.get(&wid)==None` 直接丢弃（见本文件 `WindowEvent::Resized` 处理）。结果：首帧停在偏小的
/// 兜底尺寸、渲染缓冲却已随 `draw()` 内的 `resize_surface` 长到真实视口大小，二者失配 →
/// 内容只占左上、右下露主题底色空带，且**不自愈**，直到用户手动 resize 才纠正。
///
/// 故窗口入表后主动按当前真实 `inner_size()` 走一次与 `Resized` 完全等价的
/// [`handle_window_resize`](Application::handle_window_resize)（逻辑尺寸换算、scale_factor 取值
/// 皆对齐 Resized 分支），保证首帧即铺满真实视口。逻辑尺寸与建树时一致则整体跳过，不多做一次
/// 昂贵的整树重建（桌面/正常时序下浏览器布局已就绪即命中此早退，零回归）。
async fn reconcile_initial_size(
    windows: &huiyu_gui_core::app::app::WindowMap,
    win: &Arc<WinitWindow>,
    window_id: u64,
    built_w: u32,
    built_h: u32,
    scale_factor: f32,
) {
    let physical = win.inner_size();
    if physical.width == 0 || physical.height == 0 {
        return;
    }
    let logical = physical.to_logical::<f32>(win.scale_factor());
    if (logical.width as u32) == built_w && (logical.height as u32) == built_h {
        return;
    }
    Application::handle_window_resize(windows, window_id, logical.width, logical.height, scale_factor).await;
}

/// Web ApplicationHandler 壳：仅持有非阻塞执行器；应用状态全在 core 单例。
pub(crate) struct WebApp {
    pub(crate) executor: Executor,
}

/// 启动期异步注册（自 core `startup_wasm` 迁入）：解析起始视图 → 注册主视图 →
/// 逐窗口定义另建共享模型的视图 → 暂存 thread_local → 回投 `StartupWindowsReady`。
///
/// 无 `ActiveEventLoop` 句柄，故此处**只注册不建窗**；建窗延迟到 `user_event` 回投。
async fn startup_wasm(ui_name: String, proxy: Arc<EventLoopProxy<UserEvent>>) {
    debug!("Attempting to create view '{}' (wasm startup)", ui_name);
    let view = huiyu_gui_core::common::global_api::create_view(&ui_name)
        .unwrap_or_else(|| panic!("View '{}' not found. Make sure it's registered with #[view_impl] macro.", ui_name));
    let ui_content = view.get_ui_content();
    let resolved_name = view.get_ui_name().to_string();
    let (components, was_cached) =
        huiyu_gui_core::ui::parse_cache::parse_layout_cached(&resolved_name, ui_content);
    if was_cached {
        debug!("startup_wasm: cache hit for '{}'", resolved_name);
    }

    assert!(!components.is_empty(), "start_view '{}' has no components", resolved_name);
    if components[0].tag != "Window" {
        tracing::warn!("start_view '{}' has layout root '{}'; using default Window", resolved_name, components[0].tag);
    }
    let mut multi_result = huiyu_gui_ui::tree::locate::locate_start_windows(&components);
    // 给每条窗口定义盖印来源 `.ui` 名：它不属 DSL 内容，只有这里知道。
    // 不盖印则建视图时只能拿窗口标题当 ui_name 登记 ⇒ 按 ui_name 生效的门控对启动页全部静默失效。
    for window_def in multi_result.windows.iter_mut() {
        window_def.ui_name = resolved_name.clone();
    }

    debug!("Registering view from box... (wasm)");
    let main_view_id = WidgetFactory::register_startup_orphan_view(view).await;
    huiyu_gui_core::common::global_api::get_instance().main_view_id = Some(main_view_id);
    WEB_MAIN_VIEW_ID.with(|c| *c.borrow_mut() = Some(main_view_id));
    debug!("Loading UI from View '{}' with {} windows, view_id: {}", resolved_name, multi_result.windows.len(), main_view_id);

    let main_view_ref = global_api::get_view_ref(main_view_id);

    // 清理启动路径产生的孤儿视图（与原生 resumed 同源说明）：register_view_from_box 建的完整
    // 组件树并非任何窗口实际渲染的视图，下面为每个 window_def 另建共享同一模型的视图并绑窗。
    WidgetFactory::remove_orphan_view(main_view_id);

    let mut ready: Vec<(ViewId, WindowDefinition)> = Vec::new();
    for window_def in multi_result.windows {
        // 登记内容视图时名字分两轴：`view_name` 取窗口标题（仅供日志/反查），
        // `ui_name` 取来源 `.ui` 路径（与 `navigate_to_view` 同口径），供常驻层名单、按名开浮层等比对。
        let ui_name = window_def.view_ui_name().to_string();
        let view_id = if let Some(ref vr) = main_view_ref {
            WidgetFactory::register_view_with_components_and_view_ref(
                window_def.config.title.clone(),
                ui_name,
                window_def.components.clone(),
                window_def.layouts.clone(),
                Some(vr.clone()),
            )
            .await
        } else {
            WidgetFactory::register_view_with_components(
                window_def.config.title.clone(),
                ui_name,
                window_def.components.clone(),
                window_def.layouts.clone(),
            )
            .await
        };
        debug!("Prepared view {} for window '{}' (wasm)", view_id, window_def.config.title);
        ready.push((view_id, window_def));
    }

    WEB_STARTUP_WINDOWS.with(|c| *c.borrow_mut() = ready);
    huiyu_gui_core::ui::hot_reload::start_hot_reload();

    // 回投：把控制权交回持有 ActiveEventLoop 的 user_event 回调去真正建窗。
    let _ = proxy.send_event(UserEvent::StartupWindowsReady);
}

/// 非事件循环回调的辅助方法：建窗（被 `user_event` 回投与 `about_to_wait` 动态建窗共用）。
impl WebApp {
    /// 窗口创建（Web 版，自 core `create_window_wasm` 迁入）：`with_append` 追加 canvas、
    /// **全屏布局**（不设 inner_size，尺寸交由 CSS 决定）、0×0 物理尺寸兜底、建
    /// Surface/TinySkiaRender，注册与首帧渲染经 `spawn` 异步完成。
    fn create_window_wasm(&mut self, event_loop: &ActiveEventLoop, view_id: ViewId, window_def: WindowDefinition) {
        use winit::platform::web::WindowAttributesExtWebSys;

        let logical_width = window_def.config.width as f64;
        let logical_height = window_def.config.height as f64;

        // Web 全屏：故意**不设** `with_inner_size`，也不设 min/max。这几个接口会向
        // canvas 写入内联 `style.width/height`（px），优先级高于 index.html 中铺满视口的
        // CSS 规则（width:100vw; height:100vh），会把 canvas 锁死在 config 初始尺寸而无法
        // 铺满。不设它们，canvas 的布局尺寸就完全由 CSS 决定铺满视口，winit 的 ResizeObserver
        // 随后以真实视口尺寸抛 Resized 事件，经 handle_window_resize 重建部件树与缓冲——即真正全屏。
        let mut window_attrs = WinitWindow::default_attributes().with_append(true);

        if !window_def.config.title.is_empty() {
            window_attrs = window_attrs.with_title(&window_def.config.title);
            // 「一个标签页 = 一个窗口」下，标题是用户分辨各标签页的唯一线索；winit 的 web 后端
            // 不保证把 attributes.title 写进 document.title，此处显式补写（同值幂等，无副作用）。
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                doc.set_title(&window_def.config.title);
            }
        }
        // resizable / decorations / transparent 在 Web 后端均为 no-op（canvas 元素无窗口框架），
        // 故此处不再设置；inner_size 兜底所需的 logical_width/height 仍取自 config（仅用于首帧）。

        let win = event_loop.create_window(window_attrs).expect("wasm: create_window failed");
        let arc_win = Arc::new(win);
        arc_win.set_ime_allowed(true);
        // canvas：软渲（feature `soft`，优先级高于 `wgpu`）交 WebCanvasSurface 逐脏矩形上传；
        // GPU 直出（仅 `wgpu`）交 render-wgpu 的 WebGPU 呈现面。surface/render 的创建按 feature
        // 分两路（见下方 cfg 块）；门面 `web`+`tiny-skia` 双开时 soft 胜出（软渲回退）。
        let canvas = arc_win.canvas().expect("wasm: 窗口未附带 canvas 元素");

        let window_attr = WindowAttr::from_window_config(&window_def.config);
        let scale_factor = arc_win.scale_factor() as f32;
        // 封顶渲染分辨率（见 WEB_RENDER_SCALE_CAP）：输入坐标换算仍用真 scale_factor，
        // render_scale 仅缩渲染缓冲尺寸与上传像素数（由 core resize_surface 应用）。
        let render_scale = web_render_scale(scale_factor);
        let physical_size = arc_win.inner_size();
        let mut physical_width = physical_size.width;
        let mut physical_height = physical_size.height;
        // 0×0 兜底：浏览器首帧布局可能尚未完成，inner_size 返回 0；此时按逻辑尺寸×DPI 估算
        // 至少 1px 的物理缓冲，避免 Surface/渲染 buffer 尺寸为 0 导致创建 panic 或空白。
        if physical_width == 0 || physical_height == 0 {
            physical_width = (logical_width as f32 * scale_factor).round().max(1.0) as u32;
            physical_height = (logical_height as f32 * scale_factor).round().max(1.0) as u32;
        }

        let window_id: u64 = arc_win.id().into();

        // 逻辑尺寸兜底：同样防 inner_size().to_logical() 得 0（首帧布局未完成）。
        let logical = arc_win.inner_size().to_logical::<f32>(arc_win.scale_factor());
        let mut lw = logical.width;
        let mut lh = logical.height;
        if lw <= 0.0 || lh <= 0.0 {
            lw = logical_width as f32;
            lh = logical_height as f32;
        }
        let (lw, lh) = (lw as u32, lh as u32);

        let app = huiyu_gui_core::common::global_api::get_instance();
        let windows = app.windows.clone();
        let ui_sender = app.ui_sender.clone();
        let visible = window_def.config.visible;

        // soft 优先：双开（门面 web+tiny-skia 转发 wgpu+soft）时走下方软渲分支，GPU 路径整体 cfg 掉。
        #[cfg(all(feature = "wgpu", not(feature = "soft")))]
        {
            // GPU 直出：device/adapter 获取是**异步**（浏览器单线程不可 block_on），故把
            // 「建渲染器+呈现面 → 装 Window → 建 widget → 首帧 draw → 插窗口表 → on_render」整段
            // 放进 executor.spawn 的异步任务里 await，与本成员的非阻塞事件循环时序适配。
            let target = wgpu::SurfaceTarget::Canvas(canvas);
            let arc_win2 = arc_win.clone();
            self.executor.spawn(async move {
                let (mut render, surface) =
                    huiyu_gui_render_wgpu::window_parts::create_gpu_window_parts_wasm(
                        target, physical_width, physical_height,
                    )
                    .await;
                // 建窗同源置真实 id + DPI（与桌面建窗站点一致；window_id 供 3D 采集/合成分桶）。
                render.set_scale_factor(scale_factor);
                render.set_window_id(window_id);
                let win = Window {
                    winit_window: arc_win2.clone(),
                    id: window_id,
                    surface,
                    render,
                    window_attr,
                    scale_factor,
                    render_scale,
                    last_physical_size: (physical_width, physical_height),
                hwnd: 0,
                    view_id: Some(view_id),
                    needs_full_redraw: true,
                    needs_full_present: false,
                    cursor_enter_full_redraw_at: None,
                    pending_resize: None,
                };
                let win = Arc::new(std::sync::Mutex::new(win));

                WidgetFactory::set_view_window_size_and_dpi(view_id, lw, lh, scale_factor);
                if let Some(components) = global_api::get_view_components(view_id) {
                    let locate_result =
                        huiyu_gui_ui::tree::locate::locate_with_window_config_and_size(&components, lw, lh);
                    WidgetFactory::build_widgets_for_view_sync(view_id, &components, &locate_result.layouts);
                }
                // 首帧整幅绘制（含 present 到 WebGPU swapchain），随后异步插窗口表 + 触发后续渲染。
                {
                    let mut win_guard = win.lock().unwrap();
                    win_guard.draw();
                }

                {
                    let mut ws = windows.write().await;
                    ws.insert(window_id, win.clone());
                }
                // 入表后按当前真实 inner_size 对齐一次（修复首帧停在兜底尺寸、右下露主题底色
                // 空带且不自愈；正常时序下尺寸已一致则函数内早退，零开销）。见函数注释。
                reconcile_initial_size(&windows, &arc_win2, window_id, lw, lh, scale_factor).await;
                if visible {
                    arc_win2.set_visible(true);
                    {
                        let mut win_guard = win.lock().unwrap();
                        win_guard.needs_full_redraw = true;
                    }
                    arc_win2.request_redraw();
                }
                if let Some(sender) = &ui_sender {
                    let _ = sender.send(UiMessage::RenderRequest(window_id));
                }
                if let Some(vr) = global_api::get_view_ref(view_id) {
                    let mut v = vr.lock().await;
                    v.on_render().await;
                }
                global_api::set_first_render_done(view_id);
            });
        }

        #[cfg(any(not(feature = "wgpu"), feature = "soft"))]
        {
            // 软渲回退（feature `soft`，或未开 `wgpu`）：WebCanvasSurface + create_render（tiny-skia），
            // 维持既有同步建窗流程。
            let surface = WebCanvasSurface::new(canvas, render_scale);
            let win = Window {
                winit_window: arc_win.clone(),
                id: window_id,
                surface: Box::new(surface),
                window_attr,
                scale_factor,
                render_scale,
                last_physical_size: (physical_width, physical_height),
                hwnd: 0,
                render: {
                    let mut r = huiyu_gui_core::window::window::create_render(physical_width, physical_height);
                    r.set_scale_factor(scale_factor);
                    r
                },
                view_id: Some(view_id),
                needs_full_redraw: true,
                needs_full_present: false,
                cursor_enter_full_redraw_at: None,
                pending_resize: None,
            };
            let win = Arc::new(std::sync::Mutex::new(win));

            WidgetFactory::set_view_window_size_and_dpi(view_id, lw, lh, scale_factor);
            if let Some(components) = global_api::get_view_components(view_id) {
                let locate_result =
                    huiyu_gui_ui::tree::locate::locate_with_window_config_and_size(&components, lw, lh);
                WidgetFactory::build_widgets_for_view_sync(view_id, &components, &locate_result.layouts);
            }

            // 同步首帧绘制（CPU 侧，无阻塞），随后异步插入窗口表 + 触发渲染。
            {
                let mut win_guard = win.lock().unwrap();
                win_guard.draw();
            }

            let arc_win2 = arc_win.clone();
            self.executor.spawn(async move {
                {
                    let mut ws = windows.write().await;
                    ws.insert(window_id, win.clone());
                }
                // 入表后按当前真实 inner_size 对齐一次（修复首帧停在兜底尺寸、右下露主题底色
                // 空带且不自愈；正常时序下尺寸已一致则函数内早退，零开销）。见函数注释。
                reconcile_initial_size(&windows, &arc_win2, window_id, lw, lh, scale_factor).await;
                if visible {
                    arc_win2.set_visible(true);
                    {
                        let mut win_guard = win.lock().unwrap();
                        win_guard.needs_full_redraw = true;
                    }
                    arc_win2.request_redraw();
                }
                if let Some(sender) = &ui_sender {
                    let _ = sender.send(UiMessage::RenderRequest(window_id));
                }
                if let Some(vr) = global_api::get_view_ref(view_id) {
                    let mut v = vr.lock().await;
                    v.on_render().await;
                }
                global_api::set_first_render_done(view_id);
            });
        }
    }
}

impl ApplicationHandler<UserEvent> for WebApp {
    /// 事件循环恢复回调：首次触发时异步启动注册（不在此建窗）。
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        if WEB_RESUMED.swap(true, Ordering::SeqCst) {
            // 已启动过：浏览器可见性切换可能重复触发 resumed，忽略。
            return;
        }

        let app = huiyu_gui_core::common::global_api::get_instance();
        // 「一个标签页 = 一个顶层窗口」：由 window.open 打开的标签页把目标视图带在 URL `?view=` 上，
        // 据此覆盖编译期 start_view，使本标签页首帧即渲染该 Window 根视图（参数缺失/非法则为 None，
        // 沿用宏里写死的启动页）。放在此处而非 `start()`：视图工厂经 ctor 注册，`start()` 同帧内
        // 不能保证已就绪，而 resumed 已晚于模块实例化，校验用的 `check_ui_is_window_root` 才能命中。
        if let Some(view) = crate::web_platform::startup_view_from_url() {
            tracing::debug!("wasm: 按 URL 参数覆盖启动视图 -> {view}");
            app.set_start_view(&view);
        }
        let Some(ui_name) = app.start_view_name.take() else {
            warn!("start_view is required for wasm startup. Call app.set_start_view() before start().");
            return;
        };
        let proxy = match &app.event_loop_proxy {
            Some(p) => p.clone(),
            None => {
                warn!("event_loop_proxy not set; wasm startup cannot proceed");
                return;
            }
        };
        // 非阻塞：把耗时的视图注册放到 LocalSet 上跑，完成后回投事件。
        self.executor.spawn(startup_wasm(ui_name, proxy));
    }

    /// 用户自定义事件回调：处理启动回投建窗，以及外部线程注入的输入/关闭事件。
    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        // 启动窗口就绪回投：此时持有 ActiveEventLoop，逐个建窗。
        if matches!(event, UserEvent::StartupWindowsReady) {
            let ready = WEB_STARTUP_WINDOWS.with(|c| std::mem::take(&mut *c.borrow_mut()));
            for (view_id, window_def) in ready {
                self.create_window_wasm(event_loop, view_id, window_def);
            }
            return;
        }

        let app = huiyu_gui_core::common::global_api::get_instance();
        match event {
            UserEvent::UserInput(input) => {
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::UserInput(input));
                }
            }
            // 无边框窗口拖动为桌面概念；Web 页面窗口由浏览器管理，兜底忽略。
            UserEvent::DragWindow(_) => {}
            // 运行时替换窗口图标为桌面概念；Web 页面图标由浏览器/标签管理，兜底忽略。
            UserEvent::SetWindowIcon(_, _) => {}
            // 运行时替换窗口标题（advice §11）：Web「一个标签页 = 一个窗口」，标题载体是
            // document.title（建窗处已显式补写同一入口）。winit web 后端不保证把 set_title 写进
            // document.title，故此处直写 document.title（同值幂等、无副作用），不看 window_id。
            UserEvent::SetWindowTitle(_window_id, title) => {
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    doc.set_title(&title);
                }
            }
            UserEvent::CloseWindow(window_id) => {
                // 程序化关窗（Application::close_window 的泵未启动兜底路径）：Phase 1 起统一
                // 走泵侧 `UiMessage::CloseRequested`——先跑视图 `on_view_leave` 回调，再由
                // 下面的 `DestroyWindow` 臂回投主线程做摘表 + 末窗退出。
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::CloseRequested(window_id));
                }
            }
            // OS 级窗口销毁（UI 泵跑完 `on_view_leave` 后回投，Phase 1）。留在主线程的理由是
            // 「末窗 `event_loop.exit()` 需要 ActiveEventLoop 句柄」，与原生三平台同源。
            //
            // ⚠ Web 特例：JS 只有一条线程，「主线程」与 UI 泵**是同一条线程**，故 tokio 锁的
            // `blocking_*` / `block_on` 在这里一律不可用（会当场 panic 或把页面永久卡住），
            // 本臂只用 `try_write` / `try_read` 非阻塞版。另外 Web 的「窗口」是一个 DOM 容器，
            // 没有必须在创建线程释放的 OS 句柄，所以摘表可以在此做、也可以说无所谓线程。
            // 争锁失败（泵正持写锁跨 await 做导航/重排）时**不丢弃关窗**：记 warn 后经代理
            // 重投本事件，下一轮事件循环再试（`send_event` 非阻塞）。
            UserEvent::DestroyWindow(window_id) => {
                let removed = match app.windows.try_write() {
                    Ok(mut windows) => {
                        windows.remove(&window_id);
                        true
                    }
                    Err(_) => {
                        warn!("wasm: 窗口表写锁被占，DestroyWindow({window_id}) 顺延重试");
                        false
                    }
                };
                if removed {
                    let empty = matches!(app.windows.try_read(), Ok(ws) if ws.is_empty());
                    if empty {
                        event_loop.exit();
                    }
                } else if let Some(proxy) = app.event_loop_proxy.as_ref() {
                    let _ = proxy.send_event(UserEvent::DestroyWindow(window_id));
                }
            }
            UserEvent::StartupWindowsReady => {}
            // Android 软键盘唤醒专用空操作；Web 软键盘由浏览器聚焦自动弹，兜底忽略。
            UserEvent::ImePoll => {}
            // 动态建窗队列的空操作唤醒：只为叫醒事件循环，排空仍在
            // about_to_wait；Web 新标签页下模态退化为普通导航，本唤醒同样适用。
            UserEvent::PendingCreateWindows => {}
            // mac Metal 主线程重提交唤醒为桌面专属路径；Web 呈现面同步落屏，
            // requires_main_thread_present()==false 永不投递本事件，兜底忽略。
            UserEvent::RepublishWindow(_) => {}
            // 单实例 argv 转发为桌面专属：Web 无单实例锁概念（`SUPPORTED=false`、永不投递），兜底忽略。
            UserEvent::SecondaryArgs(_) => {}
            // Web 的 Html 叠加由 `WebWebview` 直接操作 DOM（单线程），不经事件循环代理投递，
            // 故正常不会收到此事件；为跨 target 类型一致保留变体，兜底忽略。
            UserEvent::HtmlOp(_) => {}
            // Web 的 Html 事件回传需 iframe 监听器→DSL 专用通道，本迭代未接线；为穷尽匹配兑底忽略。
            UserEvent::HtmlEvent(_) => {}
        }
    }


    /// 窗口事件回调（Web 非阻塞版）：异步处经 spawn 回投，无 block_on / blocking_read。
    ///
    /// `_event_loop` 加下划线：Phase 1 起本回调**不再**直接 `event_loop.exit()`——关窗只投递
    /// `UiMessage::CloseRequested`，末窗退出改由泵回投的 `UserEvent::DestroyWindow` 臂执行。
    fn window_event(&mut self, _event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        let app = huiyu_gui_core::common::global_api::get_instance();
        let wid: u64 = window_id.into();
        match event {
            WindowEvent::CloseRequested => {
                warn!("The close button was pressed (wasm); window id {}", wid);
                // Phase 1（统一 UI 执行上下文）：与原生三平台同构——本回调只投递消息，
                // 「视图 on_view_leave 回调」交 UI 泵执行，摘表 + 末窗退出由泵回投的
                // `UserEvent::DestroyWindow` 臂完成（那里同样不 block_on，见其注释）。
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::CloseRequested(wid));
                }
            }
            WindowEvent::RedrawRequested => {
                let windows = app.windows.clone();
                self.executor.spawn(async move {
                    let window = {
                        let ws = windows.read().await;
                        ws.get(&wid).cloned()
                    };
                    if let Some(window) = window {
                        let mut win = window.lock().unwrap();
                        if win.needs_full_redraw {
                            win.draw();
                        } else if win.needs_full_present {
                            win.republish_existing();
                        } else {
                            drop(win);
                            Application::render_dirty_window(&windows, wid).await;
                        }
                    }
                });
            }
            // 浏览器无 OS 层屏幕面丢失（遮挡/焦点/光标进出/移动都不丢弃 canvas 后备面），
            // 原生侧为修复最小化恢复黑屏而设的强制全量重绘在 Web 上无意义，故留空。
            // 例外是「页面切走/失焦」：此刻抬起会落在别的标签页上，本页再也等不到
            // pointerup，需补发一次抬起把按钮等组件从按下态放回去。
            WindowEvent::Occluded(true) | WindowEvent::Focused(false) => {
                release_stuck_press(wid);
                // 统一失配收尾（P0-3）：向仍处于按下/拖拽态的 MouseArea/Canvas 补发 @mouseup，
                // 并清掉在途拖拽会话（release_stuck_press 已覆盖的按下态此臂为空操作、不会双发）。
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseCancelEvent(wid)));
                }
            }
            WindowEvent::Occluded(false)
            | WindowEvent::Focused(true)
            | WindowEvent::CursorEntered { .. }
            | WindowEvent::Moved(_) => {}
            WindowEvent::Resized(physical_size) => {
                if physical_size.width == 0 || physical_size.height == 0 {
                    return;
                }
                let (logical_width, logical_height, scale_factor) = match app.windows.try_read() {
                    Ok(ws) => match ws.get(&wid) {
                        Some(window) => {
                            let win = window.lock().unwrap();
                            let logical = physical_size.to_logical::<f32>(win.winit_window.scale_factor());
                            (logical.width, logical.height, win.scale_factor)
                        }
                        None => return,
                    },
                    // 写锁被占（导航/重排跨 await）：resize 会被随后事件补偿，这里非阻塞跳过。
                    Err(_) => return,
                };
                let windows = app.windows.clone();
                self.executor.spawn(async move {
                    Application::handle_window_resize(&windows, wid, logical_width, logical_height, scale_factor).await;
                });
            }
            WindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer: _ } => {
                let new_scale = scale_factor as f32;
                let windows = app.windows.clone();
                self.executor.spawn(async move {
                    let ws = windows.read().await;
                    if let Some(window) = ws.get(&wid) {
                        let view_id = {
                            let mut win = window.lock().unwrap();
                            win.scale_factor = new_scale;
                            // DPR 变化时同步重算封顶缩放比（否则高分→低分切换会停在旧的降采样比）。
                            let rs = web_render_scale(new_scale);
                            win.render_scale = rs;
                            win.render.set_scale_factor(new_scale * rs);
                            win.needs_full_redraw = true;
                            win.winit_window.request_redraw();
                            win.view_id
                        };
                        if let Some(view_id) = view_id {
                            WidgetFactory::set_view_dpi(view_id, new_scale);
                        } else {
                            warn!("No view_id for window {}", wid);
                        }
                    } else {
                        warn!("Window {} not found (wasm ScaleFactorChanged)", wid);
                    }
                });
            }
            WindowEvent::CursorMoved { device_id: _, position } => {
                let scale_factor = app.read_scale_factor(wid);
                let logical_x = position.x as f32 / scale_factor;
                let logical_y = position.y as f32 / scale_factor;
                let pos = Pos::new(logical_x, logical_y);
                app.last_mouse_pos = Some(pos.clone());
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseMoveEvent(wid, pos)));
                }
            }
            WindowEvent::MouseInput { device_id: _, state, button } => {
                let mut mouse = Mouse::Other;
                match button {
                    MouseButton::Left => { mouse = Mouse::Left; }
                    MouseButton::Middle => { mouse = Mouse::Middle; }
                    MouseButton::Right => { mouse = Mouse::Right; }
                    MouseButton::Forward => { mouse = Mouse::Forward; }
                    MouseButton::Back => { mouse = Mouse::Back; }
                    _ => {}
                }
                let pos = app.last_mouse_pos.clone().unwrap_or(Pos::new(0.0, 0.0));
                if let Some(sender) = &app.ui_sender {
                    match state {
                        ElementState::Pressed => {
                            WEB_POINTER_DOWN.store(true, Ordering::Relaxed);
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MousePressedEvent(wid, mouse, pos.clone())));
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseClickEvent(wid, mouse, pos.clone())));
                            // 双击判定（对齐 OS 语义）：仅【左键】、两次按下间隔 <300ms、且两次按下
                            // 位置落在 DOUBLE_CLICK_MAX_DIST 小方块内才合成 MouseDbClickEvent。
                            // 旧实现只判时长、不判键位与距离，300ms 内两次不同位置的独立单击
                            // （甚至右键+左键）会把第二次误判为双击。非左键按下打断双击链。
                            if matches!(mouse, Mouse::Left) {
                                let now = time_util::get_current_time_millis();
                                let dbl = app.last_mouse_time.is_some_and(|last| now - last < 300)
                                    && app.last_click_pos.as_ref().is_some_and(|p| {
                                        (pos.x - p.x).abs() < DOUBLE_CLICK_MAX_DIST
                                            && (pos.y - p.y).abs() < DOUBLE_CLICK_MAX_DIST
                                    });
                                if dbl {
                                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseDbClickEvent(wid, mouse, pos.clone())));
                                }
                                app.last_mouse_time = Some(now);
                                app.last_click_pos = Some(pos);
                            } else {
                                app.last_mouse_time = None;
                                app.last_click_pos = None;
                            }
                        }
                        ElementState::Released => {
                            WEB_POINTER_DOWN.store(false, Ordering::Relaxed);
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseReleaseEvent(wid, mouse, pos)));
                        }
                    }
                }
            }
            WindowEvent::Touch(touch) => {
                // 手机浏览器触屏：winit Web 后端经 Pointer Events 只派发 Touch（pointerType 非
                // mouse 不产生 MouseInput/CursorMoved），此处与原生侧同步合成鼠标语义：
                // Started → 移动+按下+点击，Moved → 移动，Ended/Cancelled → 释放。
                // location 是物理像素，与 CursorMoved 同款按 scale_factor 转逻辑像素。
                // 桌面浏览器无 Touch 事件，行为不变；index.html 已给 canvas 设
                // touch-action:none，阻断浏览器手势与触控后的兼容鼠标事件重复派发。
                let scale_factor = app.read_scale_factor(wid);
                let pos = Pos::new(
                    touch.location.x as f32 / scale_factor,
                    touch.location.y as f32 / scale_factor,
                );
                app.last_mouse_pos = Some(pos.clone());
                if let Some(sender) = &app.ui_sender {
                    let mouse = Mouse::Left;
                    match touch.phase {
                        TouchPhase::Started => {
                            WEB_POINTER_DOWN.store(true, Ordering::Relaxed);
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseMoveEvent(wid, pos.clone())));
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MousePressedEvent(wid, mouse, pos.clone())));
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseClickEvent(wid, mouse, pos.clone())));
                            // 双击判定同桌面侧：时间窗 + 距离窗缺一不可，两次不同位置的独立轻点不误判。
                            let now = time_util::get_current_time_millis();
                            let dbl = app.last_mouse_time.is_some_and(|last| now - last < 300)
                                && app.last_click_pos.as_ref().is_some_and(|p| {
                                    (pos.x - p.x).abs() < DOUBLE_CLICK_MAX_DIST
                                        && (pos.y - p.y).abs() < DOUBLE_CLICK_MAX_DIST
                                });
                            if dbl {
                                let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseDbClickEvent(wid, mouse, pos.clone())));
                            }
                            app.last_mouse_time = Some(now);
                            app.last_click_pos = Some(pos);
                        }
                        TouchPhase::Moved => {
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseMoveEvent(wid, pos)));
                        }
                        TouchPhase::Ended | TouchPhase::Cancelled => {
                            WEB_POINTER_DOWN.store(false, Ordering::Relaxed);
                            let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseReleaseEvent(wid, mouse, pos)));
                        }
                    }
                }
            }
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                let pressed = event.state == ElementState::Pressed;
                match event.logical_key {
                    Key::Named(NamedKey::Control) => { app.current_modifiers.ctrl = pressed; }
                    Key::Named(NamedKey::Shift) => { app.current_modifiers.shift = pressed; }
                    Key::Named(NamedKey::Alt) => { app.current_modifiers.alt = pressed; }
                    // macOS Command(Meta) 视作 Ctrl
                    Key::Named(NamedKey::Meta) => { app.current_modifiers.ctrl = pressed; }
                    _ => {}
                }
                if let Some(sender) = &app.ui_sender {
                    let mods = app.current_modifiers;
                    if pressed {
                        let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::KeyPressEvent(wid, event.logical_key, mods)));
                    } else {
                        let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::KeyReleaseEvent(wid, event.logical_key, mods)));
                    }
                }
            }
            WindowEvent::MouseWheel { delta, phase: _, device_id: _ } => {
                let scale_factor = app.read_scale_factor(wid);
                let (delta_x, delta_y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x * 90.0, y * 90.0),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x as f32 / scale_factor, pos.y as f32 / scale_factor),
                };
                let pos = app.last_mouse_pos.clone().unwrap_or(Pos::new(0.0, 0.0));
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseWheelEvent(wid, pos.x, pos.y, delta_x, delta_y)));
                }
            }
            _ => {}
        }
    }

    /// 空闲等待回调：处理动态创建窗口的请求（Web 版，建窗走 create_window_wasm）。
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let pending_view_ids: Vec<u64> = {
            let app = huiyu_gui_core::common::global_api::get_instance();
            let mut pending = app.pending_create_windows.lock().unwrap();
            pending.drain(..).collect()
        };

        for view_id in pending_view_ids {
            debug!("Creating window for view_id={} (wasm dynamic)", view_id);
            if let Some(components) = global_api::get_view_components(view_id) {
                let locate_result = huiyu_gui_ui::tree::locate::locate_with_window_config(&components);
                if let Some(window_config) = locate_result.window_config {
                    let window_def = WindowDefinition {
                        config: window_config,
                        components,
                        layouts: locate_result.layouts,
                        // 动态建窗的视图早已由导航链路按真 `.ui` 名登记，这里只把同一名字带上。
                        ui_name: WidgetFactory::view_ui_name(view_id).unwrap_or_default(),
                    };
                    self.create_window_wasm(event_loop, view_id, window_def);
                }
            }
        }
    }

    /// 应用退出回调：清理所有视图和窗口资源（Web 版经 spawn 异步执行）。
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        warn!("Application exiting (wasm), calling on_destroy for all views");
        let app = huiyu_gui_core::common::global_api::get_instance();
        let windows = app.windows.clone();
        self.executor.spawn(async move {
            let view_ids: Vec<ViewId> = {
                let ws = windows.read().await;
                ws.values().filter_map(|w| w.lock().unwrap().view_id).collect()
            };
            for view_id in view_ids {
                WidgetFactory::unregister_view(view_id).await;
            }
            let mut ws = windows.write().await;
            ws.clear();
        });
    }
}
