//! Android 事件循环接缝：`impl ApplicationHandler<UserEvent>`（自桌面成员
//! huiyu-gui-platform-desktop 的 handler.rs 同步复制，回调体逐行一致）。
//!
//! orphan rule 说明：`ApplicationHandler`（winit 的 foreign trait）无法再为 core 的
//! `Application`（本 crate 的 foreign type）实现，故以本地壳 [`NativeApp`] 实现并转发到
//! `huiyu_gui_core::common::global_api::get_instance()` 单例；回调体内 `self.<应用字段>` 一律改为 `app.<字段>`，
//! `Self::<关联函数>` 改为 `Application::<关联函数>`，其余逐行保持原样。
//!
//! ⚠ 与 huiyu-gui-platform-desktop 的 handler.rs 保持同步：两成员唯一差异是壳类型名
//!   （DesktopApp/NativeApp）与 lib.rs 的事件循环构建（android 需 with_android_app），
//!   回调体一致。修改任一侧时请对照另一侧。

use crate::executor::Executor;
// 原生呈现面：直锁 ANativeWindow 写像素，替代 core 的 SoftbufferSurface（见 surface 模块注释）。
// 仅 CPU 软渲路径需要；开 `render-wgpu` 时呈现面改由 GPU 直出提供，本导入不参与（避免 unused 告警）。
#[cfg(not(feature = "render-wgpu"))]
use crate::surface::AndroidSurface;
use huiyu_gui_common::util::time_util;
use huiyu_gui_core::app::app::{Application, UserEvent};
// 主线程阶段归因。pure 原子打标，看门狗据此区分「回调停摆」与「渲染停摆」。
use huiyu_gui_core::app::main_phase::{self, StallPhase};
use huiyu_gui_core::common::global::Mouse;
use huiyu_gui_core::event::{InnerEvent, Pos, UiMessage};
use huiyu_gui_core::ui::ViewId;
use huiyu_gui_core::window::window::{Window, WindowAttr};
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::ui::WidgetFactory;
// GPU 直出建窗工厂（`create_gpu_window_parts_mobile`）返回 (Box<dyn Render>, Box<dyn PresentSurface>)，
// 本地装配助手 `make_window_parts` 的签名需命名这两个 trait（软渲分支同样构造二者，故恒需要）。
use huiyu_gui_graphics::render::{PresentSurface, Render};
// 建窗时经 core `create_render` 工厂装配渲染器（android 默认 tiny-skia）。返回的已是
// `Box<dyn Render>` 胖指针，`set_scale_factor` 等 trait 方法经 vtable 直接可调，无需引入 trait。
use std::sync::Arc;
use tracing::{debug, warn};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window as WinitWindow, WindowButtons, WindowId, WindowLevel};

/// 双击判定的位置容差（逻辑像素）：两次左键按下除时间窗外，横向/纵向偏移均需小于该值
/// 才认定为双击（对齐 OS 双击的「小方块」语义，防止 300ms 内不同位置的独立单击误触发）。
const DOUBLE_CLICK_MAX_DIST: f32 = 16.0;

/// 软键盘跃迁轮询的上次信号快照（仅 winit 主线程读写，静态存放以免 NativeApp
/// 结构与桌面 handler 分歧）。about_to_wait 比较 core 写入的 ime_mode，变化即调
/// android_ime::apply_mode 弹/收键盘（见该模块注释）。初值 0 = 键盘收起态。
static LAST_IME_MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// ime_mode 跃迁检测 → 经 HuiyuIme 桥弹/收键盘。两个调用点共用：`UserEvent::ImePoll`
///（core 每次点击聚焦输入都发，force_reshow=true）与 `about_to_wait`（兜底，只看跃迁）。
/// apply_mode 内部 JNI + Java 侧自切 UI 线程，线程安全。
/// force_reshow：信号未跃迁但 mode>0 时也重发 show——用户用返回键/手势收起键盘面板时
/// 焦点未丢、mode 停在原位，再点输入框必须重弹（HuiyuIme.show 幂等：对已显示键盘无害，
/// toggle 兜底仅在前两次 showSoftInput 均失败即确实未开时才走到）。
fn poll_ime_transition(force_reshow: bool) {
    let mode = Application::get_ime_mode();
    let last = LAST_IME_MODE.load(std::sync::atomic::Ordering::Relaxed);
    if mode != last {
        LAST_IME_MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
        crate::android_ime::apply_mode(mode);
    } else if force_reshow && mode > 0 {
        crate::android_ime::apply_mode(mode);
    }
}

/// Android ApplicationHandler 壳：仅持有原生执行器；应用状态全在 core 单例。
pub(crate) struct NativeApp {
    pub(crate) executor: Executor,
}

/// 加载起始视图：解析 UI 布局、注册视图、解析多窗口定义
/// （自 core `Application::load_ui` 迁入；`self.executor` 改为参数注入）
pub(crate) fn load_ui(app: &mut Application, executor: &Executor) {
    if let Some(ui_name) = app.start_view_name.take() {
        debug!("Attempting to create view '{}'", ui_name);
        if let Some(view) = huiyu_gui_core::common::global_api::create_view(&ui_name) {
            debug!("View '{}' created successfully, ui_name: {}", ui_name, view.get_ui_name());
            let ui_content = view.get_ui_content();
            let ui_name = view.get_ui_name().to_string();
            let (components, was_cached) = huiyu_gui_core::ui::parse_cache::parse_layout_cached(&ui_name, ui_content);
            if was_cached {
                debug!("load_ui: cache hit for '{}'", ui_name);
            }
            
            assert!(!components.is_empty(), "start_view '{}' has no components", ui_name);
    if components[0].tag != "Window" {
        tracing::warn!("start_view '{}' has layout root '{}'; using default Window", ui_name, components[0].tag);
    }
    let mut multi_result = huiyu_gui_ui::tree::locate::locate_start_windows(&components);
            // 给每条窗口定义盖印来源 `.ui` 名：它不属 DSL 内容，只有这里知道。
            // 不盖印则 resumed 建视图时只能拿窗口标题当 ui_name 登记 ⇒ 按 ui_name 生效的门控对启动页全部静默失效。
            for window_def in multi_result.windows.iter_mut() {
                window_def.ui_name = ui_name.clone();
            }
            
            debug!("Registering view from box...");
            let view_id = executor.block_on(WidgetFactory::register_startup_orphan_view(view));
            app.main_view_id = Some(view_id);
            debug!("Loading UI from View '{}' with {} windows, view_id: {}", ui_name, multi_result.windows.len(), view_id);
            app.window_definitions = multi_result.windows;

            // sync_list_data_to_cache 暂时禁用（可能导致阻塞），改用 build_widgets_for_view_sync 中的 view_ref 直接读取方案
            // executor.block_on(WidgetFactory::sync_list_data_to_cache(view_id));

            huiyu_gui_core::ui::hot_reload::start_hot_reload();
            // 热重载注册迁移至 resumed()：此处 view 尚未绑定窗口，真正在屏幕上渲染的是
            // resumed 为窗口另建、共享同一模型的视图。在其上注册 reload_view 才会重建实际存活的组件树。
        } else {
            panic!("View '{}' not found. Make sure it's registered with #[view_impl] macro.", ui_name);
        }
    } else {
        panic!("start_view is required. Call app.set_start_view() before running the application.");
    }
}

/// 装配窗口的 (render, present surface) 二元组，按 feature 择一后端：
/// - 默认（`tiny-skia`）：core `create_render` 软渲光栅 + `AndroidSurface` 直写 ANativeWindow；
/// - 开 `render-wgpu`：core `create_gpu_window_parts_mobile` 一次建成共享 `GpuContext` 的
/// `WgpuRender` + `GpuPresent`（GPU 光栅 + GPU 直出，与桌面 GPU 路径同源）。
/// 二者均返回 trait object，随 `Window.render` / `Window.surface` 存放，后续 draw/present 经 dyn 调用无差别。
/// `scale_factor` 在返回前统一写入 render（两后端同受 `Render::set_scale_factor`）。
fn make_window_parts(
    arc_win: Arc<WinitWindow>,
    physical_width: u32,
    physical_height: u32,
    scale_factor: f32,
) -> (Box<dyn Render>, Box<dyn PresentSurface>) {
    #[cfg(feature = "render-wgpu")]
    let (mut render, surface) = huiyu_gui_core::window::window::create_gpu_window_parts_mobile(
        arc_win, physical_width, physical_height,
    );
    #[cfg(not(feature = "render-wgpu"))]
    let (mut render, surface) = {
        let render = huiyu_gui_core::window::window::create_render(physical_width, physical_height);
        let surface = AndroidSurface::new(arc_win);
        (render, Box::new(surface) as Box<dyn PresentSurface>)
    };
    render.set_scale_factor(scale_factor);
    (render, surface)
}

/// ApplicationHandler trait 实现：处理 winit 事件循环的各类回调
///
/// 原生（桌面/Android）。回调为同步，内部以 `block_on`/`blocking_read` 桥接异步逻辑。
/// Web(wasm32) 走 huiyu-gui-platform-web 的独立非阻塞实现。
impl ApplicationHandler<UserEvent> for NativeApp {
    /// 事件循环恢复回调：加载 UI 并创建初始窗口（Android：首个 resumed 在 Activity
    /// 创建后进行，窗口尺寸由系统状态栏/导航栏决定）
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let app = huiyu_gui_core::common::global_api::get_instance();
        
        if app.main_view_id.is_none() {
            load_ui(app, &self.executor);
        }
        
        if app.window_definitions.is_empty() {
            debug!("No window definitions, skipping window creation");
            return;
        }
        
        let main_view_ref = if let Some(view_id) = app.main_view_id {
            global_api::get_view_ref(view_id)
        } else {
            None
        };
        
        let window_defs = std::mem::take(&mut app.window_definitions);

        // 清理启动路径产生的孤儿视图：load_ui 的 register_view_from_box 已建一棵完整 Widget 树
        // （main_view_id），但它并非任何窗口实际渲染的视图——下面为每个 window_def 另建、共享同一模型
        // view_ref 的新视图并绑定窗口。孤儿树若滞留全局注册表，会污染按 id 遍历「全部视图」的画布查找
        // API（update_all_canvases / read_canvas_by_id）：HashMap 随机序下 resize 重绘契约可能读到孤儿那棵
        // 从未随窗口 resize 的旧尺寸画布而漏判重绘，导致窗口最大化后其 Canvas 被清空 shapes 后无人补画、持续空白。
        // main_view_ref 已把模型以 Arc 克隆取出并将共享给各窗口视图，故此处可安全仅丢弃孤儿的组件树本身（不触发 on_destroy）。
        if let Some(orphan_view_id) = app.main_view_id {
            WidgetFactory::remove_orphan_view(orphan_view_id);
        }

        let mut first_window_view_id: Option<ViewId> = None;
        for window_def in window_defs {
            // 登记内容视图时名字分两轴：`view_name` 取窗口标题（仅供日志/反查），
            // `ui_name` 取来源 `.ui` 路径（与 `navigate_to_view` 同口径）——常驻层保留名单、按名开浮层、
            // rail 高亮映射全部按后者比对，写标题会让启动页绕过这些门控。
            let ui_name = window_def.view_ui_name().to_string();
            let view_id = if let Some(ref vr) = main_view_ref {
                self.executor.block_on(
                    WidgetFactory::register_view_with_components_and_view_ref(
                        window_def.config.title.clone(),
                        ui_name,
                        window_def.components.clone(),
                        window_def.layouts.clone(),
                        Some(vr.clone())
                    )
                )
            } else {
                self.executor.block_on(
                    WidgetFactory::register_view_with_components(
                        window_def.config.title.clone(),
                        ui_name,
                        window_def.components.clone(),
                        window_def.layouts.clone()
                    )
                )
            };
            debug!("Created view {} for window '{}'", view_id, window_def.config.title);
            if first_window_view_id.is_none() {
                first_window_view_id = Some(view_id);
            }
            
            // 使用逻辑像素创建窗口，winit自动处理DPI缩放
            let logical_width = window_def.config.width as f64;
            let logical_height = window_def.config.height as f64;
            
            tracing::debug!("=== Creating window ===");
            tracing::debug!("Logical size: {}x{}", logical_width, logical_height);

            // 创建窗口时先设为不可见，避免初始渲染前出现尺寸闪烁
            let mut window_attrs = WinitWindow::default_attributes()
                .with_inner_size(winit::dpi::LogicalSize::new(logical_width, logical_height))
                .with_visible(false);

            if !window_def.config.title.is_empty() {
                window_attrs = window_attrs.with_title(&window_def.config.title);
            }
            
            // 位置：display-mode=centered 时按主显示器尺寸算出居中物理偏移（winit 0.30.13 无建窗
            // 居中枚举、也无运行期 set_position，故只能建窗前据 primary_monitor 推算）；否则沿用
            // 既有 x/y 偏移（未写 centered 时逐位不变，零回归）。移动端 primary_monitor 即全屏，
            // 居中偏移≈0，无副作用。
            if window_def.config.display_mode == "centered" {
                if let Some(monitor) = event_loop.primary_monitor() {
                    let ms = monitor.size();
                    let mp = monitor.position();
                    let scale = monitor.scale_factor();
                    let pw = (logical_width * scale) as i32;
                    let ph = (logical_height * scale) as i32;
                    let cx = mp.x + ((ms.width as i32 - pw) / 2).max(0);
                    let cy = mp.y + ((ms.height as i32 - ph) / 2).max(0);
                    window_attrs = window_attrs.with_position(winit::dpi::PhysicalPosition::new(cx, cy));
                }
            } else if window_def.config.x >= 0 && window_def.config.y >= 0 {
                window_attrs = window_attrs.with_position(winit::dpi::PhysicalPosition::new(
                    window_def.config.x,
                    window_def.config.y
                ));
            }
            
            if window_def.config.min_width > 0 || window_def.config.min_height > 0 {
                let min_w = if window_def.config.min_width > 0 { window_def.config.min_width } else { 1 };
                let min_h = if window_def.config.min_height > 0 { window_def.config.min_height } else { 1 };
                window_attrs = window_attrs.with_min_inner_size(winit::dpi::LogicalSize::new(min_w as f64, min_h as f64));
            }
            
            if window_def.config.max_width > 0 && window_def.config.max_height > 0 {
                window_attrs = window_attrs.with_max_inner_size(winit::dpi::LogicalSize::new(window_def.config.max_width as f64, window_def.config.max_height as f64));
            }
            
            if !window_def.config.resizable {
                window_attrs = window_attrs.with_resizable(false);
            }
            
            let mut buttons = WindowButtons::empty();
            if window_def.config.minimizable {
                buttons |= WindowButtons::MINIMIZE;
            }
            if window_def.config.maximizable {
                buttons |= WindowButtons::MAXIMIZE;
            }
            if window_def.config.closeable {
                buttons |= WindowButtons::CLOSE;
            }
            window_attrs = window_attrs.with_enabled_buttons(buttons);
            
            if !window_def.config.decorations {
                window_attrs = window_attrs.with_decorations(false);
            }
            
            if window_def.config.transparent {
                window_attrs = window_attrs.with_transparent(true);
            }
            
            // 窗口层级：新 window-level 枚举优先；normal/未识别时回落旧 always-on-top bool（零回归）。
            match window_def.config.window_level.as_str() {
                "always-on-top" => window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnTop),
                "always-on-bottom" => window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnBottom),
                _ => if window_def.config.always_on_top {
                    window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnTop);
                }
            }
            
            if window_def.config.maximized || window_def.config.display_mode == "maximized" {
                window_attrs = window_attrs.with_maximized(true);
            }
            
            if window_def.config.fullscreen || window_def.config.display_mode == "fullscreen" {
                if let Some(monitor) = event_loop.primary_monitor() {
                    window_attrs = window_attrs.with_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(monitor))));
                }
            }
            
            window_attrs = window_attrs.with_active(window_def.config.focused);

            let win = event_loop.create_window(window_attrs).unwrap();
            let arc_win = Arc::new(win);
            arc_win.set_ime_allowed(true);

            let window_attr = WindowAttr::from_window_config(&window_def.config);
            
            let scale_factor = arc_win.scale_factor() as f32;
            let physical_size = arc_win.inner_size();
            let physical_width = physical_size.width;
            let physical_height = physical_size.height;

            let (render, surface) = make_window_parts(arc_win.clone(), physical_width, physical_height, scale_factor);
            let win = Window {
                winit_window: arc_win.clone(),
                id: arc_win.id().into(),
                surface,
                window_attr,
                scale_factor,
                render_scale: 1.0,
                last_physical_size: (physical_width, physical_height),
                hwnd: 0,
                render,
                view_id: Some(view_id),
                needs_full_redraw: true,
                needs_full_present: false,
                cursor_enter_full_redraw_at: None,
                pending_resize: None,
            };
            
            let window_id: u64 = arc_win.id().into();
            let win = Arc::new(std::sync::Mutex::new(win));
            
            let logical_size = arc_win.inner_size().to_logical::<f32>(arc_win.scale_factor());
            let logical_width = logical_size.width;
            let logical_height = logical_size.height;
            tracing::debug!("Window created with ID: {}", window_id);
            tracing::debug!("Logical size: {}x{}, Physical size: {}x{}, Scale factor: {}", 
                logical_width, logical_height, physical_width, physical_height, scale_factor);
            
            WidgetFactory::set_view_window_size_and_dpi(view_id, logical_width as u32, logical_height as u32, scale_factor);
            
            let components = global_api::get_view_components(view_id);
            if let Some(components) = components {
                tracing::debug!("Calculating layout for {} components", components.len());
                let locate_result = huiyu_gui_ui::tree::locate::locate_with_window_config_and_size(&components, logical_width as u32, logical_height as u32);
                tracing::debug!("Layout result: {} layouts", locate_result.layouts.len());
                WidgetFactory::build_widgets_for_view_sync(view_id, &components, &locate_result.layouts);
            }
            
            {
                let mut win_guard = win.lock().unwrap();
                win_guard.draw();
            }
            
            // 首次渲染完成，如果配置要求可见则将窗口设为可见，避免初始渲染前的尺寸闪烁
            if window_def.config.visible {
                arc_win.set_visible(true);
                // 关键修复：上面那次 draw() 是在窗口尚不可见时提交的，而对未映射
                // 窗口的 present 不会被 Windows 合成器保留；窗口真正显示后画面会停留在
                // 白屏（尤其无脏区来源的静态视图，如纯展示型登录页，直到用户手动 resize 才刷新）。
                // 置位 needs_full_redraw 并主动请求重绘，让“可见且映射完成后” OS 派发的
                // RedrawRequested 走一次全量 draw()（resize_surface→full_damage→整幅提交），
                // 从而可靠地把首帧刷到屏幕上。
                {
                    let mut win_guard = win.lock().unwrap();
                    win_guard.needs_full_redraw = true;
                }
                arc_win.request_redraw();
            }
            
            // 启动即最小化：winit 无建窗 minimized 属性，建窗+首帧后补一次运行期 set_minimized
            // （Android 上 winit 不支持，set_minimized 为空操作，无害）。
            if window_def.config.display_mode == "minimized" {
                arc_win.set_minimized(true);
            }
            
            if let Some(sender) = &app.ui_sender {
                let _ = sender.send(UiMessage::RenderRequest(window_id));
            }
            
            self.executor.block_on(async {
                if let Some(vr) = global_api::get_view_ref(view_id) {
                    let mut v = vr.lock().await;
                    v.on_render().await;
                }
                
                global_api::set_first_render_done(view_id);
            });
            
            self.executor.block_on(async {
                let mut windows = app.windows.write().await;
                windows.insert(window_id, win);
            });
        }

        // 为首个窗口视图注册热重载：编辑 .ui 时 reload_view 重建的应是屏幕上实际存活的组件树，
        // 而非 load_ui 那棵已被清理的孤儿视图（两者共享同一模型，但只有窗口视图会真正渲染）。
        if let Some(vid) = first_window_view_id {
            self.executor.block_on(huiyu_gui_core::ui::hot_reload::register_view_for_hot_reload(vid));
        }
    }

    /// 用户自定义事件回调：处理从外部线程注入的事件
    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        let app = huiyu_gui_core::common::global_api::get_instance();
        match event {
            UserEvent::UserInput(input) => {
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::UserInput(input));
                }
            }
            // 无边框窗口拖动为桌面概念；Android 无系统窗口可拖，兜底忽略。
            UserEvent::DragWindow(_) => {}
            // 运行时替换窗口图标为桌面概念；Android 无系统任务栏图标可换，兜底忽略。
            UserEvent::SetWindowIcon(_, _) => {}
            // 运行时替换窗口标题为桌面/网页概念；Android 单 Activity 无系统标题栏载体，兜底忽略。
            UserEvent::SetWindowTitle(_, _) => {}
            UserEvent::CloseWindow(window_id) => {
                // 程序化关窗：Phase 1 起主线程不再跑用户回调，转投 UI 泵（见 DestroyWindow 臂注释）。
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::CloseRequested(window_id));
                }
            }
            // OS 级窗口销毁（UI 泵跑完 `on_view_leave` 后回投）。**必须留在主线程**且不含任何
            // 用户回调，故不违反「回调只在 UI 线程」的契约，做的事只有三件：
            //   1) 按 key 前缀销毁该窗名下 Java 侧 WebView（与桌面 webviews.retain 同位，防泄漏）；
            //   2) 从窗口表移除——`winit::window::Window` 的 drop 必须在创建线程；
            //   3) 末窗 `event_loop.exit()`——需要 ActiveEventLoop 句柄，泵侧拿不到。
            // Android 单 Activity 正常只有 1 个窗口，本臂主要服务于「关末窗即退出」的兜底语义。
            UserEvent::DestroyWindow(window_id) => {
                #[cfg(feature = "sys-webview")]
                crate::webview::close_window(window_id);
                let empty = {
                    let mut windows = app.windows.blocking_write();
                    windows.remove(&window_id);
                    windows.is_empty()
                };
                if empty {
                    event_loop.exit();
                }
            }
            // 仅 wasm 存在的启动回投事件；原生路径不会出现，兜底忽略（不改变既有行为）。
            UserEvent::StartupWindowsReady => {}
            // 软键盘跃迁：core 写完 ime_mode 信号后发来。必须在此直接处理而非只当唤醒空操作：
            // about_to_wait 只在 looper 真空闲时回调，ColorOS 等系统向主 looper 常驻注入消息时
            // 永不空闲，轮询死锁（实证：真机跃迁日志有、show/hide 无；AOSP 模拟器正常）。
            UserEvent::ImePoll => {
                poll_ime_transition(true);
            }
            // 动态建窗队列的空操作唤醒：只为叫醒事件循环，排空仍在
            // about_to_wait；Android 单窗口下模态退化为普通导航，本唤醒同样适用。
            UserEvent::PendingCreateWindows => {}
            // mac Metal 主线程重提交唤醒为桌面专属路径；Android 呈现面同步落屏，
            // requires_main_thread_present()==false 永不投递本事件，兜底忽略。
            UserEvent::RepublishWindow(_) => {}
            // 单实例 argv 转发为桌面专属：Android 无单实例锁概念（`SUPPORTED=false`、
            // 永不投递本事件），兜底忽略。
            UserEvent::SecondaryArgs(_) => {}
            // Html 组件 webview 指令：本回调运行于 winit 主循环线程（android_native_app_glue 线程，
            // 非 Java UI 线程），据命令调 Java 桥 HuiyuWebview；桥内 runOnUiThread 落 UI 线程操作
            // 真实 WebView（桌面同位置直接操作主线程持有的 wry::WebView，Android 句柄全在 Java 侧）。
            UserEvent::HtmlOp(cmd) => {
                #[cfg(feature = "sys-webview")]
                crate::webview::apply_html_command(app, cmd);
                #[cfg(not(feature = "sys-webview"))]
                { let _ = cmd; }
            }
            // Html 原生侧→DSL 回调事件（@load/@message/@navigate/@titlechange/@evalresult/@historystate）：
            // 由 Java 桥 nEvent 回投。Phase 1 起主线程**不再 block_on 跑 DSL 回调**
            // （`dispatch_html_event` 内部即 `dispatch_event`），只转投 UI 泵，与桌面逐行同构；
            // WebView 本体操作仍留在主线程（`UserEvent::HtmlOp` → Java 桥 runOnUiThread）。
            UserEvent::HtmlEvent(msg) => {
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::HtmlEvent(msg));
                }
            }
        }
    }

    /// 窗口事件回调：处理窗口关闭、重绘、缩放、鼠标、键盘、输入法等事件
    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        // 整个分支链算「事件分发」，具体分支里再用嵌套 guard 细化。
        let _phase = main_phase::enter(StallPhase::EventDispatch);
        let app = huiyu_gui_core::common::global_api::get_instance();
        match event {
            WindowEvent::CloseRequested => {
                warn!("The close button was pressed; stopping");
                let window_id: u64 = window_id.into();
                // Phase 1（统一 UI 执行上下文）：改造前这里用两个 `block_on` 在主线程跑完
                // 「视图 on_view_leave（**用户回调**）+ 摘表 + 末窗退出」，既停住 OS 事件泵、
                // 又让回调跑在非 UI-loop 线程上（thread_local 契约当场失效）。现在只投递，
                // WebView 清场与 OS 销毁由泵收尾后回投的 `UserEvent::DestroyWindow` 在主线程执行。
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::CloseRequested(window_id));
                }
            }
            WindowEvent::RedrawRequested => {
                let window_id: u64 = window_id.into();
                self.executor.block_on(async {
                    let windows = app.windows.read().await;
                    if let Some(window) = windows.get(&window_id) {
                        let mut win = window.lock().unwrap();
                        // 仅在首次创建/resize/DPI 变化等需要全量重绘时走昂贵的 draw() 路径；
                        // 拖动移动（尺寸未变）只需把已渲染画面整幅重新上传（轻量 present），
                        // 其余 OS 自发重绘请求走增量脏渲染，无变化时直接返回，避免每帧全量重建导致卡顿
                        if win.needs_full_redraw {
                            let _d = main_phase::enter(StallPhase::FullDraw);
                            win.draw();
                        } else if win.needs_full_present {
                            let _s = main_phase::enter(StallPhase::Present);
                            win.republish_existing();
                        } else {
                            drop(win);
                            drop(windows);
                            let _r = main_phase::enter(StallPhase::IncrementalRender);
                            let _ = Application::render_dirty_window(&app.windows, window_id).await;
                        }
                    }
                });
            }
            WindowEvent::Occluded(occluded) => {
                // 窗口从最小化 / 被完全遮挡中恢复显示（Windows 上 minimize→true、restore→false）。
                // 关键：此时 OS 已丢弃窗口的屏幕后备面，但框架 CPU 侧 pixmap 仍完好，
                // 增量重绘路径 render_dirty_window 会因「无脏组件 + can_reuse_frame=true」在 present
                // 之前直接 return，丢失区域永不被重新上传 → 恢复后局部/整片黑屏。
                // 置位 needs_full_redraw 并主动请求重绘，令下一次 RedrawRequested 走全量 draw()
                // （clear + 重绘整树 + 全幅提交），可靠复原画面。与初始显示修复同源。
                if !occluded {
                    let wid: u64 = window_id.into();
                    let windows = app.windows.blocking_read();
                    if let Some(window) = windows.get(&wid) {
                        let mut win = window.lock().unwrap();
                        win.needs_full_redraw = true;
                        win.winit_window.request_redraw();
                    }
                } else if let Some(sender) = &app.ui_sender {
                    // 窗口被遮挡/最小化：拖拽中的抬起可能丢失，投递鼠标会话取消，由 UI 泵补发 @mouseup 收尾。
                    let wid: u64 = window_id.into();
                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseCancelEvent(wid)));
                }
            }
            WindowEvent::Focused(focused) => {
                // Windows 补充路径：winit 0.30 的 Windows 后端不发送 WindowEvent::Occluded
                // （该事件仅 macOS / Linux-X11 / iOS / Web 产生），故上面 Occluded(false) 的全量重绘
                // 在 Windows 上永不触发。最小化 → 任务栏恢复时 OS 已丢弃窗口屏幕面，而 softbuffer 仍
                // 报 age()==1，增量 present 只做局部上传 → 恢复后大面积黑屏（仅少数脏组件被重绘）。
                // 恢复显示必然伴随重新获得焦点（WM_SETFOCUS），故在获得焦点时强制一次全量 draw()，
                // 与 Occluded(false) 同源，补齐 Windows 缺失的通知。焦点变化为用户级低频动作，全量重绘开销可接受。
                // 另：维护焦点窗口原子 id（获焦写自身 id、失焦写 0），供 Application::get_current_window_id 零锁读取。
                let wid: u64 = window_id.into();
                app.focused_window.store(
                    if focused { wid } else { 0 },
                    std::sync::atomic::Ordering::Relaxed,
                );
                if !focused {
                    // 失焦时鼠标抬起可能丢失（拖拽中切到别的应用/窗口）：投递鼠标会话取消，
                    // 由 UI 泵向仍处于按下/拖拽态的组件补发 @mouseup 收尾。
                    if let Some(sender) = &app.ui_sender {
                        let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseCancelEvent(wid)));
                    }
                }
                if focused {
                    let windows = app.windows.blocking_read();
                    if let Some(window) = windows.get(&wid) {
                        let mut win = window.lock().unwrap();
                        win.needs_full_redraw = true;
                        win.winit_window.request_redraw();
                    }
                }
            }
            WindowEvent::CursorEntered { device_id: _ } => {
                // 光标从窗口客户区外移入。Windows 上若窗口一直持有焦点、但其 OS 屏幕后备面
                // 已被丢弃（如覆盖本窗口的另一窗口被移开、系统合成本区域失效），则既收不到
                // Occluded（Windows 后端不发）也收不到 Focused(true)（焦点未变）→ 无人触发重绘。
                // 增量路径 render_dirty_window 因「CPU pixmap 完好 → can_reuse_frame=true 且无脏组件」
                // 在 present() 之前提前 return，丢失区域永不被重新上传 → 移入后出现留白，必须再滑动
                // 鼠标让某控件变脏、走到 present() 才借 age()!=1 兜底整幅上传（即用户所述“只有鼠标滑动后才加载”）。
                // 在光标进入这一低频时刻主动强制一次全量 draw()，即时补齐画面，语义与 Focused/Occluded 同源。
                let wid: u64 = window_id.into();
                let windows = app.windows.blocking_read();
                if let Some(window) = windows.get(&wid) {
                    let mut win = window.lock().unwrap();
                    win.needs_full_redraw = true;
                    win.winit_window.request_redraw();
                }
            }
            WindowEvent::Moved(_position) => {
                // Windows 补充路径：窗口一部分处于屏幕外时，最小化 → 任务栏恢复 → 再拖拽把原屏幕外
                // 区域移入可视范围，该区域显示黑色。恢复瞬间 Focused(true) 虽走过一次全量 draw()，但
                // 那时该区域仍在屏幕外、其像素未被上传到可见屏幕后备面；随后拖拽仅改变窗口位置，OS 不再
                // 另发 Occluded(Windows 后端不发)/Focused(焦点未变)/CursorEntered(鼠标始终在客户区内)，
                // 缺失触发点。OS 为新暴露区域派发的 RedrawRequested 落入增量 render_dirty_window，因
                // 「CPU pixmap 完好 + 无脏组件」在 present() 前早退，新暴露区永不上传 → 黑。
                // 拖动只改变窗口位置、客户区尺寸未变，CPU 侧 pixmap 已是完整有效的一帧（屏幕外部分
                // 亦已渲染在内），无需重跑渲染树。故仅置 needs_full_present，令随后 RedrawRequested
                // 走轻量 republish_existing()（force_full_damage + present 整幅上传）补齐新暴露区，
                // 相比旧的 needs_full_redraw 全量 draw() 省去每帧 clear + 整树重建的开销。
                let wid: u64 = window_id.into();
                let windows = app.windows.blocking_read();
                if let Some(window) = windows.get(&wid) {
                    let mut win = window.lock().unwrap();
                    win.needs_full_present = true;
                    win.winit_window.request_redraw();
                }
            }
            WindowEvent::Resized(physical_size) => {
                if physical_size.width == 0 || physical_size.height == 0 {
                    return;
                }
                
                let wid: u64 = window_id.into();
                
                // 获取逻辑尺寸用于布局计算
                // resize 为离散事件且最终尺寸不可丢弃（否则布局停留旧大小），此处在 winit 主线程
                // （非 tokio 异步上下文）用 blocking_read 阻塞等待写锁释放，替代会 panic 的 try_read().unwrap()
                let (logical_width, logical_height, scale_factor) = {
                    let windows = app.windows.blocking_read();
                    if let Some(window) = windows.get(&wid) {
                        let win = window.lock().unwrap();
                        let logical = physical_size.to_logical::<f32>(win.winit_window.scale_factor());
                        (logical.width, logical.height, win.scale_factor)
                    } else {
                        return;
                    }
                };
                
                tracing::debug!("=== Window Resized ===");
                tracing::debug!("Physical size: {}x{}, Logical size: {}x{}, Scale factor: {}", 
                    physical_size.width, physical_size.height, logical_width, logical_height, scale_factor);
                
                // Android 的 resize 不走去抖：当场重建（故这里直接标到 resize-rebuild）。
                let _rb = main_phase::enter(StallPhase::ResizeRebuild);
                self.executor.block_on(Application::handle_window_resize(&app.windows, wid, logical_width, logical_height, scale_factor));
            }
            WindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer: _ } => {
                let wid: u64 = window_id.into();
                tracing::debug!("=== Scale factor changed to {} for window {} ===", scale_factor, wid);
                
                let new_scale = scale_factor as f32;
                
                self.executor.block_on(async {
                    let windows = app.windows.read().await;
                    if let Some(window) = windows.get(&wid) {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };
                        
                        if let Some(view_id) = view_id {
                            tracing::debug!("Processing scale factor change for view {} (defer to Resized)", view_id);
                            
                            // 关键时序：ScaleFactorChanged 触发时，winit 尚未把窗口 resize 到 OS
                            // 建议的新物理尺寸——此刻 inner_size() 仍是旧 DPI 对应的旧物理值，而
                            // scale_factor() 已更新为新值。若在此用 inner_size()/新scale 反推逻辑
                            // 尺寸会得到错误值（如 200%→100% 时把旧物理 2160x1440 ÷ 1.0 当成逻辑
                            // 尺寸），据此重建出一帧错误布局，随后还要被 Resized 再纠正一次（双重
                            // 重建 + 一帧闪烁）。
                            // 而逻辑尺寸在纯 DPI 变化下本应保持不变（PerMonitorV2 契约），真正携带
                            // 正确物理尺寸的是紧随其后的 Resized 事件。故这里只更新缩放因子（供渲染
                            // 层按新 DPI 光栅化文本/图元）并同步注册表 DPI，把布局重算与绘制全部
                            // 推迟到随后的 Resized→handle_window_resize 统一处理。
                            // 同时置位 needs_full_redraw 兜底：万一某些平台未派发 Resized，下一次
                            // RedrawRequested 仍会按稳定后的物理尺寸全量 draw()（含 resize_surface）。
                            {
                                let mut win = window.lock().unwrap();
                                win.scale_factor = new_scale;
                                win.render.set_scale_factor(new_scale);
                                win.needs_full_redraw = true;
                                win.winit_window.request_redraw();
                            }
                            WidgetFactory::set_view_dpi(view_id, new_scale);
                        } else {
                            tracing::warn!("No view_id for window {}", wid);
                        }
                    } else {
                        tracing::warn!("Window {} not found", wid);
                    }
                });
            }
            WindowEvent::CursorMoved { device_id: _, position } => {
                // position是物理像素，需要转为逻辑像素以匹配组件坐标
                let wid: u64 = window_id.into();
                let scale_factor = app.read_scale_factor(wid);
                let logical_x = position.x as f32 / scale_factor;
                let logical_y = position.y as f32 / scale_factor;
                let pos = Pos::new(logical_x, logical_y);
                app.last_mouse_pos = Some(pos.clone());
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseMoveEvent(window_id.into(), pos)));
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
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MousePressedEvent(window_id.into(), mouse, pos.clone())));
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseClickEvent(window_id.into(), mouse, pos.clone())));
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
                                    let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseDbClickEvent(window_id.into(), mouse, pos.clone())));
                                }
                                app.last_mouse_time = Some(now);
                                app.last_click_pos = Some(pos);
                            } else {
                                app.last_mouse_time = None;
                                app.last_click_pos = None;
                            }
                        }
                        ElementState::Released => {
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseReleaseEvent(window_id.into(), mouse, pos)));
                        }
                    }
                }
            }
            WindowEvent::Touch(touch) => {
                // 触屏设备 winit 只派发 Touch（无 CursorMoved/MouseInput），此处合成鼠标语义：
                // Started → 移动+按下，Moved → 移动 + 逐帧合成滚轮增量（拖动即滚动：触屏上
                //   没有滚轮事件源，这是内容区唯一的滚动入口，ScrollView/List/Table 的滚轮链直接复用），
                // Ended/Cancelled → 释放，且仅当总位移小于轻点阈值才派发点击（拖动滚动不误触按钮）。
                // location 是物理像素，与 CursorMoved 同款按 scale_factor 转逻辑像素以匹配组件坐标。
                let wid: u64 = window_id.into();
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
                            // 多指时只跟踪首个按下未抬起的主手指，其余手势忽略，避免互相踩 touch_prev
                            if app.touch_id.is_none() {
                                app.touch_id = Some(touch.id);
                                app.touch_start = Some(pos.clone());
                                app.touch_prev = Some(pos.clone());
                                app.touch_move_count = 0;
                                app.touch_axis_lock = 0;
                                let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseMoveEvent(wid, pos.clone())));
                                let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MousePressedEvent(wid, mouse, pos)));
                            }
                        }
                        TouchPhase::Moved => {
                            if app.touch_id == Some(touch.id) {
                                // 事件瘦身（拖动巨卡/无响应的直接成因）：触屏无 hover 语义，每个
                                // 采样点同时投递 MouseMoveEvent + 合成 MouseWheelEvent 会把消息量与
                                // 渲染次数双双翻倍；手指快速拖动时按采样率（90–240Hz）在无界通道
                                // 积压，抬手后仍要逐条渲染并长时间独占 window/registry 互斥锁，
                                // 事件循环线程等锁超时即被系统判定「无响应」。
                                // 故仅在手势起始的几个采样点（拖拽态尚未及建立）或组件级拖拽
                                // 进行中（Slider/Splitter/Canvas/滚动条滑块/文本选区需连续位置）
                                // 才下发移动事件，其余只发滚动增量。
                                let drag_active =
                                    app.pointer_drag_active.load(std::sync::atomic::Ordering::Relaxed);
                                let want_move = app.touch_move_count <= 2 || drag_active;
                                app.touch_move_count = app.touch_move_count.saturating_add(1);
                                if want_move {
                                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseMoveEvent(wid, pos.clone())));
                                }
                                // 拖动逐帧增量 → 滚轮（winit 约定正值=向上）。方向锁定（axis_lock）：
                                // 累计位移超过 8px 后判定主轴，整个手势只滚动该轴；未判定前默认竖向。
                                // 横向增量取反：手指右移(dx>0)内容跟手右移 = offset_x 减小，
                                // 下游约定正值向右推（增大偏移），故需 -dx。
                                if let Some(prev) = app.touch_prev.clone() {
                                    let dx = pos.x - prev.x;
                                    let dy = pos.y - prev.y;
                                    // 判向锁轴：累计位移超过死区时一次性确定主轴（0=未判定，1=纵，2=横）
                                    if app.touch_axis_lock == 0 {
                                        if let Some(ref s) = app.touch_start {
                                            let total_dx = (pos.x - s.x).abs();
                                            let total_dy = (pos.y - s.y).abs();
                                            if total_dx.max(total_dy) >= 8.0 {
                                                app.touch_axis_lock = if total_dx > total_dy { 2 } else { 1 };
                                            }
                                        }
                                    }
                                    // 按锁轴方向派发：未锁或未判定 → 竖向（与旧行为一致）
                                    let wheel_x = if app.touch_axis_lock == 2 { -dx } else { 0.0 };
                                    let wheel_y = if app.touch_axis_lock != 2 { dy } else { 0.0 };
                                    // 2px 防抖：只发绝对值超过阈值的增量
                                    if wheel_x.abs() >= 2.0 || wheel_y.abs() >= 2.0 {
                                        let _ = sender.send(UiMessage::InnerEvent(wid,
                                            InnerEvent::MouseWheelEvent(wid, pos.x, pos.y, wheel_x, wheel_y)));
                                    }
                                    app.touch_prev = Some(pos);
                                }
                            }
                        }
                        TouchPhase::Ended | TouchPhase::Cancelled => {
                            if app.touch_id == Some(touch.id) {
                                // 手势收尾：拖动期间被省略的移动事件在此补发一次，把 hover 落到
                                // 抬起位置的组件上（否则起始位置命中的组件会长期停留在悬停高亮态）。
                                if app.touch_move_count > 2 {
                                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseMoveEvent(wid, pos.clone())));
                                }
                                let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseReleaseEvent(wid, mouse, pos.clone())));
                                // 轻点（tap）：起点到抬起总位移小于 12 逻辑像素才派发点击+双击判定，
                                // 与桌面 MouseInput 的按下即点击等效，但拖动滚动不会误触按钮。
                                let tapped = touch.phase == TouchPhase::Ended
                                    && app.touch_start.as_ref().map_or(false, |s| {
                                        (pos.x - s.x).abs() < 12.0 && (pos.y - s.y).abs() < 12.0
                                    });
                                if tapped {
                                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseClickEvent(wid, mouse, pos.clone())));
                                    // 双击判定同 MouseInput 左键路径：时间窗 + 距离窗缺一不可，
                                    // 两次不同位置的独立轻点不误判为双击。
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
                                app.touch_id = None;
                                app.touch_start = None;
                                app.touch_prev = None;
                                app.touch_move_count = 0;
                                app.touch_axis_lock = 0;
                            }
                        }
                    }
                }
            }
            WindowEvent::KeyboardInput { device_id: _, event, is_synthetic: _ } => {
                // winit 0.30 的 KeyEvent 不携带 modifiers，也无 ModifierChanged 事件可用；
                // 改为从修饰键自身的按下/释放 KeyboardInput 维护 current_modifiers 快照。
                let pressed = event.state == ElementState::Pressed;
                match event.logical_key {
                    Key::Named(NamedKey::Control) => {
                        app.current_modifiers.ctrl = pressed;
                    }
                    Key::Named(NamedKey::Shift) => {
                        app.current_modifiers.shift = pressed;
                    }
                    Key::Named(NamedKey::Alt) => {
                        app.current_modifiers.alt = pressed;
                    }
                    // macOS Command(Meta) 视作 Ctrl
                    Key::Named(NamedKey::Meta) => {
                        app.current_modifiers.ctrl = pressed;
                    }
                    _ => {}
                }
                if pressed {
                    if let Some(sender) = &app.ui_sender {
                        // 采集修饰键快照，随按键事件下发供快捷键判定
                        let mods = app.current_modifiers;
                        let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::KeyPressEvent(window_id.into(), event.logical_key, mods)));
                    }
                } else {
                    // 松键：下发 KeyReleaseEvent 供聚焦输入组件派发 @keyup（携带修饰键快照，
                    // 与 @keydown 对称支持 Ctrl/Shift/Alt 组合键判定）
                    if let Some(sender) = &app.ui_sender {
                        let mods = app.current_modifiers;
                        let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::KeyReleaseEvent(window_id.into(), event.logical_key, mods)));
                    }
                }
            }
            WindowEvent::MouseWheel { delta, phase: _, device_id: _ } => {
                let wid: u64 = window_id.into();
                // 滚轮增量在入口就统一换算成「逻辑像素」，符号沿用 winit 约定（正值=向上）。
                // 一格 LineDelta 按系统默认的 3 行 × 每行 30px 折算 = 90px；PixelDelta 是物理
                // 像素，需除以 DPI。下游组件必须直接使用，不得再次缩放——历史上 app 层乘 30、
                // registry 层又乘 30，导致一格滚轮滚动 900 逻辑像素、内容瞬间冲到底。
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
            WindowEvent::Ime(ime_event) => {
                // Phase 1（统一 UI 执行上下文）：改造前 Commit 分支在**本线程**（winit 主线程）
                // 用 `blocking_read` + 三连 `block_on` 跑完「编辑链 → 绑定同步 → 脏渲染 →
                // 逐个派发 DSL 回调」，中文输入期间 OS 事件泵被完全停住、回调又跑错线程。
                // 现在主线程只投递文本/合成串，全链交 UI 泵（`Application::ime_event_to_window`），
                // 与桌面/iOS 逐行同构。物理键盘仍走 `WindowEvent::KeyboardInput` → UiMessage。
                match ime_event {
                    Ime::Commit(text) => {
                        if let Some(sender) = &app.ui_sender {
                            let _ = sender.send(UiMessage::ImeCommit(window_id.into(), text));
                        }
                    }
                    Ime::Preedit(text, _cursor) => {
                        if let Some(sender) = &app.ui_sender {
                            // 空串 = 合成结束，语义在泵侧统一折成 `None`。
                            let _ = sender.send(UiMessage::ImePreedit(
                                window_id.into(),
                                if text.is_empty() { None } else { Some(text) },
                            ));
                        }
                    }
                    // Ime::Enabled/Disabled 只影响 OS 候选窗，框架无对应 UI 逻辑，维持忽略。
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// 空闲等待回调：处理动态创建窗口的请求
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let app = huiyu_gui_core::common::global_api::get_instance();
        // 软键盘跃迁兜底轮询：主路径已在 UserEvent::ImePoll 事件处理里直接检测（不依赖 looper
        // 空闲）；此处保留一份幂等兜底，覆盖 ROM 上 ImePoll 之外可能的信号变化。
        {
            // 兜底轮询（主路径在 ImePoll 事件处理，见 poll_ime_transition 注释）。
            poll_ime_transition(false);
        }
        let pending_view_ids: Vec<u64> = {
            let mut pending = app.pending_create_windows.lock().unwrap();
            pending.drain(..).collect()
        };
        
        for view_id in pending_view_ids {
            tracing::debug!("Creating window for view_id={}", view_id);
            if let Some(components) = global_api::get_view_components(view_id) {
                let locate_result = huiyu_gui_ui::tree::locate::locate_with_window_config(&components);
                
                if let Some(window_config) = locate_result.window_config {
                    // 使用逻辑像素创建窗口，winit自动处理DPI缩放
                    let logical_width = window_config.width as f64;
                    let logical_height = window_config.height as f64;
                    
                    tracing::debug!("Dynamic window creation: Logical size: {}x{}", 
                        logical_width, logical_height);
                    
                    let mut window_attrs = WinitWindow::default_attributes()
                        .with_title(&window_config.title)
                        .with_inner_size(winit::dpi::LogicalSize::new(logical_width, logical_height))
                        .with_visible(false);

                    // 尺寸约束 + 可拉伸性：与首窗路径同一口径，动态建窗此前漏掉这三项。
                    if window_config.min_width > 0 || window_config.min_height > 0 {
                        let min_w = if window_config.min_width > 0 { window_config.min_width } else { 1 };
                        let min_h = if window_config.min_height > 0 { window_config.min_height } else { 1 };
                        window_attrs = window_attrs.with_min_inner_size(winit::dpi::LogicalSize::new(min_w as f64, min_h as f64));
                    }
                    if window_config.max_width > 0 && window_config.max_height > 0 {
                        window_attrs = window_attrs.with_max_inner_size(winit::dpi::LogicalSize::new(window_config.max_width as f64, window_config.max_height as f64));
                    }
                    if !window_config.resizable {
                        window_attrs = window_attrs.with_resizable(false);
                    }

                    // display-mode=centered：动态建窗同样按主显示器尺寸推算居中物理偏移施加
                    // （未写 centered 时不改动，维持动态窗此前的系统默认落位，零回归）。
                    if window_config.display_mode == "centered" {
                        if let Some(monitor) = event_loop.primary_monitor() {
                            let ms = monitor.size();
                            let mp = monitor.position();
                            let scale = monitor.scale_factor();
                            let pw = (logical_width * scale) as i32;
                            let ph = (logical_height * scale) as i32;
                            let cx = mp.x + ((ms.width as i32 - pw) / 2).max(0);
                            let cy = mp.y + ((ms.height as i32 - ph) / 2).max(0);
                            window_attrs = window_attrs.with_position(winit::dpi::PhysicalPosition::new(cx, cy));
                        }
                    }
                    
                    let mut buttons = WindowButtons::empty();
                    if window_config.minimizable {
                        buttons |= WindowButtons::MINIMIZE;
                    }
                    if window_config.maximizable {
                        buttons |= WindowButtons::MAXIMIZE;
                    }
                    if window_config.closeable {
                        buttons |= WindowButtons::CLOSE;
                    }
                    window_attrs = window_attrs.with_enabled_buttons(buttons);
                    
                    if !window_config.decorations {
                        window_attrs = window_attrs.with_decorations(false);
                    }
                    
                    if window_config.transparent {
                        window_attrs = window_attrs.with_transparent(true);
                    }
                    
                    // 窗口层级：新 window-level 枚举优先；normal/未识别时回落旧 always-on-top bool（零回归）。
                    match window_config.window_level.as_str() {
                        "always-on-top" => window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnTop),
                        "always-on-bottom" => window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnBottom),
                        _ => if window_config.always_on_top {
                            window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnTop);
                        }
                    }
                    
                    if window_config.maximized || window_config.display_mode == "maximized" {
                        window_attrs = window_attrs.with_maximized(true);
                    }
                    
                    if window_config.fullscreen || window_config.display_mode == "fullscreen" {
                        if let Some(monitor) = event_loop.primary_monitor() {
                            window_attrs = window_attrs.with_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(monitor))));
                        }
                    }
                    
                    window_attrs = window_attrs.with_active(window_config.focused);
                    
                    let win = event_loop.create_window(window_attrs).unwrap();
                    let arc_win = Arc::new(win);
                    arc_win.set_ime_allowed(true);

                    let window_attr = WindowAttr::from_window_config(&window_config);
                    
                    let scale_factor = arc_win.scale_factor() as f32;
                    let physical_size = arc_win.inner_size();
                    let physical_width = physical_size.width;
                    let physical_height = physical_size.height;
                    
                    let (render, surface) = make_window_parts(arc_win.clone(), physical_width, physical_height, scale_factor);
                    let win = Window {
                        winit_window: arc_win.clone(),
                        id: arc_win.id().into(),
                        surface,
                        window_attr,
                        scale_factor,
                        render_scale: 1.0,
                        last_physical_size: (physical_width, physical_height),
                hwnd: 0,
                        render,
                        view_id: Some(view_id),
                        needs_full_redraw: true,
                        needs_full_present: false,
                        cursor_enter_full_redraw_at: None,
                        pending_resize: None,
                    };
                    
                    let window_id: u64 = arc_win.id().into();
                    let win = Arc::new(std::sync::Mutex::new(win));
                    
                    self.executor.block_on(async {
                        let mut windows = app.windows.write().await;
                        windows.insert(window_id, win.clone());
                    });
                    
                    {
                        let mut win_guard = win.lock().unwrap();
                        win_guard.resize_surface();
                        if let Some(vid) = win_guard.view_id {
                            let logical_size = arc_win.inner_size().to_logical::<f32>(arc_win.scale_factor());
                            let logical_width = logical_size.width;
                            let logical_height = logical_size.height;
                            tracing::debug!("Dynamic window: logical size: {}x{}, scale_factor: {}", logical_width, logical_height, scale_factor);
                            WidgetFactory::set_view_window_size_and_dpi(vid, logical_width as u32, logical_height as u32, scale_factor);
                            let components = global_api::get_view_components(vid);
                            if let Some(components) = components {
                                tracing::debug!("Recalculating layout with logical size {}x{}", logical_width as u32, logical_height as u32);
                                let new_layouts = huiyu_gui_ui::tree::locate::locate_with_size(
                                    &components, logical_width as u32, logical_height as u32
                                );
                                WidgetFactory::build_widgets_for_view_sync(vid, &components, &new_layouts);
                            }
                            WidgetFactory::render_tree_for_view_sync(win_guard.render.as_mut(), vid);
                        }
                        win_guard.present();
                    }
                    
                    // 首次渲染完成，如果配置要求可见则将窗口设为可见，避免初始渲染前的尺寸闪烁
                    if window_config.visible {
                        arc_win.set_visible(true);
                    }
                    
                    // 启动即最小化（动态建窗）：可见性之后补一次运行期 set_minimized（Android 上为空操作，无害）。
                    if window_config.display_mode == "minimized" {
                        arc_win.set_minimized(true);
                    }
                    
                    if let Some(sender) = &app.ui_sender {
                        let _ = sender.send(UiMessage::RenderRequest(window_id));
                    }
                    
                    self.executor.block_on(async {
                        if let Some(vr) = global_api::get_view_ref(view_id) {
                            let mut v = vr.lock().await;
                            v.on_render().await;
                        }
                        
                        global_api::set_first_render_done(view_id);
                    });
                }
            }
        }
    }

    /// 应用退出回调：清理所有视图和窗口资源
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        warn!("Application exiting, calling on_destroy for all views");
        let app = huiyu_gui_core::common::global_api::get_instance();
        self.executor.block_on(async {
            let view_ids: Vec<ViewId> = {
                let windows = app.windows.read().await;
                windows.values()
                    .filter_map(|w| w.lock().unwrap().view_id)
                    .collect()
            };
            
            for view_id in view_ids {
                WidgetFactory::unregister_view(view_id).await;
            }
            
            let mut windows = app.windows.write().await;
            windows.clear();
        });
    }
}
