//! 桌面事件循环接缝：`impl ApplicationHandler<UserEvent>`（自 core `app.rs` native 段逐行迁入）。
//!
//! orphan rule 说明：`ApplicationHandler`（winit 的 foreign trait）无法再为 core 的
//! `Application`（本 crate 的 foreign type）实现，故以本地壳 [`DesktopApp`] 实现并转发到
//! `huiyu_gui_core::common::global_api::get_instance()` 单例；回调体内 `self.<应用字段>` 一律改为 `app.<字段>`，
//! `Self::<关联函数>` 改为 `Application::<关联函数>`，其余逐行保持原样。
//!
//! ⚠ 与 huiyu-gui-platform-android 的 handler.rs 保持同步（两成员唯一差异：本文件对应
//!   桌面目标；android 侧仅壳类型名与 lib.rs 的事件循环构建不同，回调体一致）。

use crate::executor::Executor;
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
// 建窗时经 core `create_render` 工厂装配渲染器（PC 默认 tiny-skia），返回 `Box<dyn Render>`；
// 对其调 `set_scale_factor`/`set_window_id` 等 trait 方法无需 `Render` 在 scope（dyn Trait 自带方法集）。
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

/// 是否发生过「resize 整轮让路」（`advice 10.10` ①）。
///
/// `handle_window_resize` 拿不到窗口锁时会原样保留 `pending_resize` 并返回 `false`，
/// 由 `about_to_wait` 在空闲时补一次 `request_redraw()` 把它重新送进 `RedrawRequested`。
/// 用一个自清位的原子量而不是每拍遍历窗口表：常态（从不让路）成本是一次原子读。
static RESIZE_DEFERRED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 取本次文件拖放的**落点**——当前光标在该窗口客户区内的逻辑坐标。
///
/// 存在理由：OS 跨应用文件拖放期间，鼠标被源进程（资源管理器）的 OLE 拖放循环捕获，本窗口
/// 收不到 `CursorMoved`，故 `Application::last_mouse_pos` 会停留在「拖放前鼠标离开窗口那一刻」
/// 的陈旧坐标上；拿它去命中 `drop-target` 就会第一次碰巧命中、之后每次都落空（用户反馈的
/// 「只能拖一次」）。落点只能直读 OS 当前光标（见
/// [`win_client::cursor_in_client`](huiyu_gui_core::common::win_client::cursor_in_client)），
/// 其返回物理像素，按 DPI 折算逻辑像素后与 CursorMoved 同口径。
fn os_drop_cursor_pos(app: &mut Application, window_id: WindowId) -> Option<Pos> {
    let wid: u64 = window_id.into();
    // DPI 先行求取：read_scale_factor 内部自取 windows 读锁，避免与下面的读锁嵌套。
    let scale_factor = app.read_scale_factor(wid);
    let (px, py) = {
        let windows = app.windows.blocking_read();
        let win = windows.get(&wid)?.lock().ok()?;
        huiyu_gui_core::common::win_client::cursor_in_client(
            huiyu_gui_core::common::win_client::hwnd_of(&win.winit_window),
        )?
    };
    Some(Pos::new(px / scale_factor, py / scale_factor))
}

/// 为「拖放批次结束」主动制造一个必然到来的窗口事件（详见 `DroppedFile` 分支注释）。
fn request_drop_flush_redraw(app: &Application, window_id: WindowId) {
    let wid: u64 = window_id.into();
    let windows = app.windows.blocking_read();
    if let Some(window) = windows.get(&wid)
        && let Ok(win) = window.lock() {
            win.winit_window.request_redraw();
        }
}

/// 取窗口当前**权威** DPI 缩放因子。
///
/// 存在理由：实测 winit 0.30.13 跨屏（200% 主屏 → 100% 扩展屏）拖拽时既不派发
/// `ScaleFactorChanged`、`Window::scale_factor()` 也卡在建立窗时的主屏值；若信之会把逻辑
/// 尺寸算成一半、再按该比例放大渲染，界面在 100% 屏翻倍变大且稳态不纠正。故以 OS 真实 DPI 为准。
///
/// 取源优先级（针对"拖拽期窗口 DPI 上下文滞后"这一实测时序坑专门排序）：
/// 1. **窗口当前所在显示器的 scale_factor**（`current_monitor()` → `GetDpiForMonitor`）：
///    窗口中心一越过屏幕边界，`MonitorFromWindow` 即返回新屏，其 DPI 立刻是 96——不受 PMv2
///    拖拽过程中窗口自身 DPI 上下文要等落位/松手才更新的滞后影响，是最早可用的权威信号。
/// 2. `GetDpiForWindow`（经 HWND）：落位后精确，但拖拽期可能仍返回旧屏值，作次选兜底。
/// 3. winit `scale_factor()`：前两者皆不可得（旧系统 / 非 Windows / 句柄异常）时的最终兜底。
fn live_scale(win: &WinitWindow) -> f32 {
    #[cfg(target_os = "windows")]
    {
        // 1) 所在显示器 DPI：跨屏瞬间即更新，优先采用。
        if let Some(monitor) = win.current_monitor() {
            let s = monitor.scale_factor() as f32;
            if s > 0.0 {
                return s;
            }
        }
        // 2) GetDpiForWindow(HWND)。
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(handle) = win.window_handle()
            && let RawWindowHandle::Win32(w32) = handle.as_raw()
                && let Some(s) = crate::dpi_awareness::window_dpi_scale(w32.hwnd.get() as isize) {
                    return s;
                }
    }
    win.scale_factor() as f32
}

/// 把「工作区矩形 + 窗口外框尺寸 → 居中物理原点」抽成纯函数。
///
/// 存在理由：缺口正是「按客户区尺寸算、按整屏居中、只夹左上不夹右下」。本函数钉死三件事——
/// ① 入参是**外框**尺寸（调用方传 `outer_size`，非客户区那一圈已在尺寸里，不必再估标题栏高度）；
/// ② 基准是**工作区**（`work` 由平台侧 `rcWork` 提供，已扣任务栏）；
/// ③ **双向夹取**：左上不越 `work` 原点、右下不越 `work` 边界（窗口大于工作区时贴左上原点，
/// 旧算式只有 `.max(0)` 管左上那半边，此处由 `min` 补齐右下）。纯算术、无 IO ⇒ 可直接单测换算而非结论。
pub(crate) fn centered_origin(work: (i32, i32, i32, i32), outer_w: i32, outer_h: i32) -> (i32, i32) {
    let (wl, wt, wr, wb) = work;
    let ww = (wr - wl).max(1);
    let wh = (wb - wt).max(1);
    // 居中（外框左上角）：工作区原点 + 余量一半（余量可负 ⇒ 下面夹取兜住）
    let cx = wl + (ww - outer_w) / 2;
    let cy = wt + (wh - outer_h) / 2;
    // 右下界：外框完整落进工作区内的最大原点（窗口比工作区大时退化为左上原点）
    let max_x = (wr - outer_w).max(wl);
    let max_y = (wb - outer_h).max(wt);
    (cx.clamp(wl, max_x), cy.clamp(wt, max_y))
}

/// 建窗后、置可见前对 `display-mode: centered` 校正一次落位。
///
/// 首窗与动态建窗**共用此函数**（此前两份逐字相同的算式改一处漏一处）。时间窗天然存在：两条路径都已
/// `with_visible(false)` 建窗、末尾才 `set_visible(true)` ⇒ 不需新增生命周期阶段。流程：
/// 读**外框** `outer_size()` → 取**光标所在显示器**的工作区（非 Windows / 取不到则回落
/// `current_monitor` 整屏矩形，近似不扣任务栏）→ [`centered_origin`] → `set_outer_position`。
/// 外框尺寸读到 0（极端未映射态）则不动，维持系统落位（零回归护栏）。
fn correct_centered_placement(win: &WinitWindow) {
    let outer = win.outer_size();
    let (ow, oh) = (outer.width as i32, outer.height as i32);
    if ow <= 0 || oh <= 0 {
        return;
    }
    // 工作区来源：优先光标所在显示器的 per-monitor 工作区（Windows）；取不到回落窗口 current_monitor 整屏。
    let work = huiyu_gui_core::common::win_client::cursor_screen_pos()
        .and_then(|(x, y)| huiyu_gui_core::common::win_client::work_area_at(x, y))
        .or_else(|| {
            win.current_monitor().map(|m| {
                let p = m.position();
                let s = m.size();
                (p.x, p.y, p.x + s.width as i32, p.y + s.height as i32)
            })
        });
    let Some(work) = work else { return };
    let (cx, cy) = centered_origin(work, ow, oh);
    win.set_outer_position(winit::dpi::PhysicalPosition::new(cx, cy));
}


/// 由资源路径构造 winit 窗口图标（用于标题栏 / Windows 任务栏图标）。
///
/// 经 core 的 `asset_image::load_rgba` 解码为 straight RGBA8（走平台 `AssetProvider`，
/// 桌面读文件、Web/Android 读内嵌资源，且命中全局解码缓存），再交给 `Icon::from_rgba`。
/// 路径为空 / 加载失败 / 尺寸非法均返回 `None`（调用方据此保留系统默认图标，不阻断建窗）。
fn build_window_icon(path: &str) -> Option<winit::window::Icon> {
    if path.is_empty() {
        return None;
    }
    let rgba = huiyu_gui_core::common::asset_image::load_rgba(path)?;
    match winit::window::Icon::from_rgba(rgba.data.to_vec(), rgba.width, rgba.height) {
        Ok(icon) => Some(icon),
        Err(e) => {
            warn!("窗口图标 '{}' 构造失败: {:?}", path, e);
            None
        }
    }
}

/// 解析建窗应使用的图标路径：DSL 声明 `declared` 非空则用之，否则回退全局默认图标
/// （见 [`huiyu_gui_core::common::global_api::set_default_window_icon`]）。二者皆空返回空串（用系统默认）。
fn resolve_window_icon_path(declared: &str) -> String {
    if !declared.is_empty() {
        return declared.to_string();
    }
    huiyu_gui_core::common::global_api::get_default_window_icon()
}

/// N5 修复：macOS 上把本 App 强制激活、浮到桌面前台。
///
/// 存在理由（现场取证坐实，见 Roadmap）：裸二进制从终端/后台 shell 拉起时，winit 已建窗、
/// 已 `set_visible(true)`、首帧 present 也已提交，`resumed` 链完整跑完（**否定了嫌疑 1 的启动锁链死锁**），
/// 但 winit 0.30.13 默认**不会** `activateIgnoringOtherApps`（尊重当前前台 App 的焦点），macOS 于是把
/// 这个「非前台启动、LaunchServices 未必归类为普通 App」的进程留在后台——窗口存在却始终不浮出桌面，
/// 表现为「进程活着、屏幕无窗」。这里补上正缺失的那一步：确保激活策略为 Regular 并主动抢回前台。
///
/// 必须在 AppKit 主线程调用；winit 的事件循环（含 `resumed`/建窗回调）即跑在主线程，故 `mtm` 恒可得。
/// 非 macOS 目标此函数为空操作（不改动 android/其他 handler 的既有行为）。
#[cfg(target_os = "macos")]
#[allow(deprecated)] // activateIgnoringOtherApps 自 macOS 14 起标记弃用，但仍是「无视他 App 强抢前台」的稳妥写法
pub(crate) fn activate_app_front() {
    let Some(mtm) = objc2::MainThreadMarker::new() else {
        debug!("activate_app_front: 不在主线程，跳过前台激活（异常，应永不发生）");
        return;
    };
    // 以下三者在 objc2-app-kit 0.3 均为安全方法：sharedApplication 的底层 objc 调用由传入的
    // MainThreadMarker 证明主线程而封装为 safe，无需 unsafe 包裹。
    let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
    // Regular：确保是带 Dock 图标、可获焦的普通前台 App（裸二进制启动时可能未被这样归类）。
    let _ = app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Regular);
    // 关键：把本 App 提到最前抢回前台，让已 set_visible 的窗口真正浮到桌面上来。
    app.activateIgnoringOtherApps(true);
}

/// 非 macOS 目标：前台激活是 winit/AppKit 专有问题，此处空操作，零回归。
#[cfg(not(target_os = "macos"))]
#[inline]
pub(crate) fn activate_app_front() {}


/// 桌面 ApplicationHandler 壳：仅持有原生执行器；应用状态全在 core 单例。
pub(crate) struct DesktopApp {
    pub(crate) executor: Executor,
    /// OS 文件拖放路径缓冲。winit 每拖入一个文件发一次 `DroppedFile`，无批次结束标志，
    /// 故先在此累积，于其后首个非拖放事件合并为一个 `FileDropEvent` 派发，
    /// 使一次放下多个文件只触发一次 `@drop`。该「其后首个事件」由 `DroppedFile` 分支主动
    /// 请求的重绘保证（见 [`request_drop_flush_redraw`]），不再依赖用户把鼠标移回窗口。
    pub(crate) pending_files: Vec<String>,
    /// 本批拖放的落点（客户区逻辑坐标）。在**本批首个** `DroppedFile` 到达时经
    /// [`os_drop_cursor_pos`] 实时抓取，派发时优先用它，见该函数注释。
    pub(crate) pending_pos: Option<Pos>,
    /// Html 组件的真实 WebView 表（键 `(window_id, handle)`）。`wry::WebView` 是 `!Send`，
    /// Windows 的 WebView2 更硬性要求 controller 与父窗口同一 UI 线程；故只能由主线程
    /// （本壳各回调）直接持有并操作，随窗口关闭而 drop 销毁。仅 feature `sys-webview` 下存在。
    #[cfg(feature = "sys-webview")]
    pub(crate) webviews: std::collections::HashMap<(u64, String), (wry::WebView, huiyu_gui_core::platform::HtmlContent)>,
    /// Upsert 创建分支的重入守卫集合（#10）：`build_as_child` 内部泵 Win32 消息时可能重入本壳
    /// `user_event` 的同 key Upsert；若该 `(window_id, handle)` 正在创建中则直接跳过，避免重复建窗。
    /// 创建超时被中止的句柄也留存于此作熔断（避免每次 re-sync 重复超时），见 `webview::apply_html_command`。
    #[cfg(feature = "sys-webview")]
    pub(crate) creating: std::collections::HashSet<(u64, String)>,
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
            for window_def in &mut multi_result.windows {
                window_def.ui_name = ui_name.clone();
            }
            
            debug!("Registering view from box...");
            let view_id = executor.block_on(WidgetFactory::register_view_from_box(view));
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

/// ApplicationHandler trait 实现：处理 winit 事件循环的各类回调
///
/// 原生（桌面/Android）。回调为同步，内部以 `block_on`/`blocking_read` 桥接异步逻辑。
/// Web(wasm32) 走 huiyu-gui-platform-web 的独立非阻塞实现。
impl ApplicationHandler<UserEvent> for DesktopApp {
    /// 事件循环恢复回调：加载 UI 并创建初始窗口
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
            // `ui_name` 取来源 `.ui` 路径（与 `navigate_to_view` 同口径）——常驻层保留名单、
            // `get_id_by_ui_name`、按名开浮层、rail 高亮映射全部按后者比对，写标题会让启动页绕过这些门控。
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
            
            // 位置：display-mode=centered 的居中**不在此处建窗前推算**（旧算式按客户区尺寸 + 整屏居中，
            // 标题栏没算、任务栏没扣 ⇒ 重心偏右下、底边压任务栏）；改为建窗后读外框尺寸 +
            // 工作区校正一次（见下方 `correct_centered_placement`，仍 `with_visible(false)` 时施加 ⇒ 无闪烁）。
            // 这里只处理显式 x/y；centered 与 x/y 同时声明时 **centered 优先**（建窗后的 set_outer_position
            // 覆盖建窗前的 with_position）。未写二者时逐位不变，零回归。
            if window_def.config.x >= 0 && window_def.config.y >= 0 {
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
            
            if (window_def.config.fullscreen || window_def.config.display_mode == "fullscreen")
                && let Some(monitor) = event_loop.primary_monitor() {
                    window_attrs = window_attrs.with_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(monitor))));
                }
            
            window_attrs = window_attrs.with_active(window_def.config.focused);

            // 窗口图标（标题栏 / 任务栏）：DSL 声明优先，否则回退全局默认；均空则保留系统默认图标。
            if let Some(icon) = build_window_icon(&resolve_window_icon_path(&window_def.config.icon)) {
                window_attrs = window_attrs.with_window_icon(Some(icon));
            }

            let win = event_loop.create_window(window_attrs).unwrap();
            let arc_win = Arc::new(win);
            arc_win.set_ime_allowed(true);
            // centered 建窗后校正（读外框 + 工作区 + set_outer_position），
            // 仍处 with_visible(false) ⇒ 无落位闪烁；非 Windows / 取不到工作区时回落整屏近似（文档已同步）。
            if window_def.config.display_mode == "centered" {
                correct_centered_placement(&arc_win);
            }

            let window_attr = WindowAttr::from_window_config(&window_def.config);
            
            let scale_factor = arc_win.scale_factor() as f32;
            let physical_size = arc_win.inner_size();
            let physical_width = physical_size.width;
            let physical_height = physical_size.height;

            // 先算窗口 id（与 WindowMap key / Window::get_id 同源），供下面给
            // 渲染器置 window_id——3D 视口采集（Scene3D.render 持该渲染器）与 present 侧
            // drain 以同一 id 分流，多窗口互不串扰。
            let window_id: u64 = arc_win.id().into();

            // 呈现表面 + 渲染器：core `create_window_parts` 统一装配（默认 tiny-skia+softbuffer/gpu；
            // 开 render-wgpu 时走 GPU 直出、二者共享 GpuContext）。见 core window.rs。
            let (mut render, surface) = huiyu_gui_core::window::window::create_window_parts(
                arc_win.clone(),
                physical_width,
                physical_height,
            );
            // C3「性能档」：HYGUI_RENDER_SCALE 覆盖 render_scale 初值（present 主要耗时在
            // raster_copy 段，降分辨率按像素数二次方 shrink 光栅成本）。set_scale_factor 与
            // Window.render_scale 必须同值，否则 resize_surface 封顶与渲染缩放口径分叉、
            // 封顶被抵消（见 core window.rs  实测坑注释）。输入坐标仍用真 scale_factor。
            let render_scale = huiyu_gui_core::window::window::startup_render_scale(window_def.config.render_scale);
            render.set_scale_factor(scale_factor * render_scale.max(0.01));
            render.set_window_id(window_id);
            let win = Window {
                winit_window: arc_win.clone(),
                id: window_id,
                surface,
                window_attr,
                scale_factor,
                // 读 DSL `render-scale`（缺省 1.0 → resize_surface 恒等分支，桌面数值
                // 逐位不变）；C3 性能档经 HYGUI_RENDER_SCALE 覆盖。Retina 软路径 0.5 档把光栅/
                // 上传像素数降到 1/4。
                render_scale,
                last_physical_size: (physical_width, physical_height),
                hwnd: huiyu_gui_core::common::win_client::hwnd_of(&arc_win),
                render,
                view_id: Some(view_id),
                needs_full_redraw: true,
                needs_full_present: false,
                cursor_enter_full_redraw_at: None,
                pending_resize: None,
            };
            
            let win = Arc::new(std::sync::Mutex::new(win));
            
            let logical_size = arc_win.inner_size().to_logical::<f32>(arc_win.scale_factor());
            let logical_width = logical_size.width;
            let logical_height = logical_size.height;
            tracing::debug!("Window created with ID: {}", window_id);
            tracing::debug!("Logical size: {}x{}, Physical size: {}x{}, Scale factor: {}", 
                logical_width, logical_height, physical_width, physical_height, scale_factor);
            
            WidgetFactory::set_view_window_size_and_dpi(view_id, logical_width as u32, logical_height as u32, scale_factor);

            // 初次建窗同样要让位常驻层：起始视图若按整窗定位不内缩，后续内容控件（如 List）增量重绘时
            // 会以 x=0 的底色盖住停靠侧常驻条（全量帧被常驻层叠绘掩盖，故仅在悬停/滚动时才暴露）。
            // 统一走 core 内缩构建入口（惰性构建常驻层 + 按合成可用区定位内容 + 平移让位）。
            tracing::debug!("Calculating layout for window '{}' ({}x{}) with persistent-layer inset", window_id, logical_width, logical_height);
            self.executor.block_on(WidgetFactory::build_view_content_with_persistent_inset(
                Some(window_id),
                view_id,
                logical_width as u32,
                logical_height as u32,
            ));
            // N5 取证括号：`build_view_content_with_persistent_inset` 是 resumed 链里最可能持
            // 全局注册表锁的 block_on（嫌疑 1 的候选挂死点）。打点其完成，可把「停在 Calculating
            // layout 之前 vs 之后」这两种现场在日志里直接区分开，无需 `sample` 也能定到挂死步。
            tracing::debug!("Layout built for window '{}' (view {}), drawing first frame", window_id, view_id);
            
            {
                let mut win_guard = win.lock().unwrap();
                win_guard.draw();
            }
            
            // 首次渲染完成，如果配置要求可见则将窗口设为可见，避免初始渲染前的尺寸闪烁
            if window_def.config.visible {
                arc_win.set_visible(true);
                // N5 取证括号：嫌疑 1 的表征即「窗口创建与 set_visible 排在链后、永不出窗」。
                // 打过 set_visible 的完成点，「进程活着没窗口」就能被日志切分成两段：此行之前
                // 挂死＝链上 block_on 卡在注册/构建锁；此行之后挂死＝可见性之后的收尾步骤。
                tracing::debug!("Window '{}' set_visible(true) done", window_id);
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
                // N5 修复：窗口已 set_visible 且请求了首帧重绘，但 macOS 上从终端/后台 shell 启动时
                // winit 不会把 App 带到前台，导致窗口「画好了却不浮出桌面」。此处补显式前台激活，
                // 抢回焦点把已可见的窗口 surface 到桌面上来。非 mac 目标为空操作。
                activate_app_front();
            }
            
            // 启动即最小化：winit 无建窗 minimized 属性，故建窗+首帧渲染后补一次运行期 set_minimized。
            // 置于可见性/前台激活之后，确保窗口最终停在最小化态（否则随后的 activate_app_front 会把它拉回）。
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
            // N5 取证括号：`app.windows` 写锁与 `on_render` 的模型锁都在 set_visible 之后，
            // 若挂死发生在可见性已达成、窗口却始终不上前台（嫌疑 2 与「链尾卡死」的分界），
            // 本行是否打印即判据。resumed 链到此完整走完。
            tracing::debug!("Window '{}' inserted into window map; resumed chain complete", window_id);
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
            UserEvent::CloseWindow(window_id) => {
                // 程序化关窗（Application::close_window 的泵未启动兜底路径）：Phase 1 起主线程
                // **不再 block_on 跑用户 `on_view_leave`**（改造前它在这里同步跑完回调 + 摘表 +
                // 退出判定，既停住 OS 事件泵、又让回调跑在非 UI-loop 线程上）。改投泵侧消息，
                // 回调跑完后再由下面的 `DestroyWindow` 回投主线程做纯 OS 级销毁。
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::CloseRequested(window_id));
                }
            }
            // OS 级窗口销毁（UI 泵跑完 on_view_leave 后回投）。**必须留在主线程**，且本臂只做
            // 三件无 UI 逻辑的事，故不违反「回调只在 UI 线程」的契约：
            //   1) 丢弃该窗名下全部 Html WebView——WebView2 的 controller 只能在创建线程 drop；
            //   2) 从窗口表移除——`winit::window::Window` 的 drop（DestroyWindow）必须在创建线程，
            //      泵侧摘表会让 OS 窗口悬挂、末窗永不退出；
            //   3) 末窗 `event_loop.exit()`——需要 ActiveEventLoop 句柄，泵侧拿不到。
            // 锁序：取表写锁前不持任何锁；blocking_write 只等泵侧的瞬时读锁。
            UserEvent::DestroyWindow(window_id) => {
                #[cfg(feature = "sys-webview")]
                self.webviews.retain(|(wid, _), _| *wid != window_id);
                // 该窗名下句柄的创建守卫/超时熔断一并清除。
                #[cfg(feature = "sys-webview")]
                self.creating.retain(|(wid, _)| *wid != window_id);
                let empty = {
                    let mut windows = app.windows.blocking_write();
                    windows.remove(&window_id);
                    windows.is_empty()
                };
                if empty {
                    event_loop.exit();
                }
            }
            // 无边框窗口拖动（Application::drag_window / drag_current_window）：回投主线程执行
            // winit drag_window()。锁序规范：先持窗口表读锁 clone Arc 句柄并立即释放读锁，
            // 再锁窗口 clone winit Window 指针后立刻释放窗口 Mutex——drag_window 在 Windows 上
            // 同步进入 OS modal 移动循环，持锁调用会让循环内重入的事件处理死锁。
            UserEvent::DragWindow(window_id) => {
                let handle = {
                    app.windows.blocking_read().get(&window_id).cloned()
                };
                if let Some(w) = handle {
                    let winit = { w.lock().unwrap().winit_window.clone() };
                    let _ = winit.drag_window();
                }
            }
            // 运行时替换窗口图标（Application::set_window_icon / set_current_window_icon）：回投主线程
            // 执行 winit set_window_icon()。锁序同 DragWindow：先读锁 clone 窗口句柄并释放，再锁窗口
            // clone winit 指针后释放，避免持锁调用 winit。图标解码失败（路径空 / 加载失败）则跳过。
            UserEvent::SetWindowIcon(window_id, path) => {
                let handle = {
                    app.windows.blocking_read().get(&window_id).cloned()
                };
                if let Some(w) = handle {
                    let icon = build_window_icon(&path);
                    let winit = { w.lock().unwrap().winit_window.clone() };
                    winit.set_window_icon(icon);
                }
            }
            // 运行时替换窗口标题（Application::set_window_title / global_api::set_window_title，
            // 补齐 advice §11）：回投主线程执行 winit set_title()。锁序同 SetWindowIcon：先读锁
            // clone 窗口句柄并释放，再锁窗口 clone winit 指针后立刻释放，避免持锁调用 winit。
            UserEvent::SetWindowTitle(window_id, title) => {
                let handle = {
                    app.windows.blocking_read().get(&window_id).cloned()
                };
                if let Some(w) = handle {
                    let winit = { w.lock().unwrap().winit_window.clone() };
                    winit.set_title(&title);
                }
            }
            // 仅 wasm 存在的启动回投事件；原生路径不会出现，兜底忽略（不改变既有行为）。
            UserEvent::StartupWindowsReady => {}
            // Android 软键盘唤醒专用空操作；桌面有物理键盘无 IME 轮询，兜底忽略。
            UserEvent::ImePoll => {}
            // 动态建窗队列的空操作唤醒：泵线程入队后投来，只为把事件循环
            // 从 ControlFlow::Wait 的休眠里叫醒；排空仍在 about_to_wait，本臂不做任何事。
            UserEvent::PendingCreateWindows => {}
            // mac Metal 事件路径重提交唤醒：UI 线程已持锁绘好 pixmap 并置 needs_full_present，
            // 经此非阻塞事件回投主线程。本回调运行于主线程，此刻无 UI 线程等锁阻塞，可安全取窗口锁
            // 走 republish_existing()（内部 force_full_damage + present，on_main_thread()==true 即时上屏）。
            // 锁序同 DragWindow：先释放 windows 读锁再锁窗口，避免持表锁争窗口 Mutex。
            UserEvent::RepublishWindow(window_id) => {
                let handle = {
                    app.windows.blocking_read().get(&window_id).cloned()
                };
                if let Some(w) = handle {
                    let mut win = w.lock().unwrap();
                    if win.needs_full_present {
                        win.republish_existing();
                    }
                }
            }
            // 单实例 argv 转发（**桌面专属**）：次实例已把命令行交来、自身随即退出。首实例侧
            // **尽力显窗**——遍历全部窗口 `set_minimized(false)` + `set_visible(true)`，把用户注意力带回既有窗口。
            // argv 已由 accept 线程记入观测位 `single_instance::last_secondary_args`（本臂不代跑用户回调，
            // 应用可自行轮询消费）。真正的 OS 级**前台置前**需平台焦点 API、与「零 C-FFI」铁律冲突
            // ⇒ 登记为降级不做（见 app-args 文档 / 偏差 4）。
            // 锁序同 DragWindow：先在表读锁下 clone 出各窗口句柄并立即释放读锁，再逐窗锁窗口取 winit 指针调用。
            UserEvent::SecondaryArgs(_args) => {
                let handles: Vec<_> = app.windows.blocking_read().values().cloned().collect();
                for w in handles {
                    let winit = { w.lock().unwrap().winit_window.clone() };
                    winit.set_minimized(false);
                    winit.set_visible(true);
                }
            }
            // Html 组件 webview 指令：本回调运行于主线程，直接对真实 `WebView` 增删改查。
            // WebView2 要求 controller 与父窗口同一 UI 线程创建，故 `build_as_child` 必须在此调用；
            // parent 用 winit `Window` 本体（其自身 impl `HasWindowHandle`），同线程同父合法。
            UserEvent::HtmlOp(cmd) => {
                #[cfg(feature = "sys-webview")]
                crate::webview::apply_html_command(app, &mut self.webviews, &mut self.creating, cmd);
                #[cfg(not(feature = "sys-webview"))]
                { let _ = cmd; }
            }
            // Html 原生侧→DSL 回调事件（@load/@message/@navigate/@titlechange/@evalresult）：
            // Phase 1 起主线程**不再 block_on 跑回调**（`dispatch_html_event` 内部就是
            // `dispatch_event`，即用户回调），只转投 UI 泵。webview 自身的原生操作仍走
            // `UserEvent::HtmlOp`（`wry::WebView` 是 `!Send`，只能在主线程摆弄）。
            UserEvent::HtmlEvent(msg) => {
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::HtmlEvent(msg));
                }
            }
        }
    }

    /// 窗口事件回调：处理窗口关闭、重绘、缩放、鼠标、键盘、输入法等事件
    ///
    /// `_event_loop` 加下划线：Phase 1 起本回调**不再**直接 `event_loop.exit()`——末窗退出
    /// 改由 `UserEvent::DestroyWindow`（泵跑完用户回调后回投）执行，主线程这里只投递消息。
    fn window_event(&mut self, _event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        // 整个分支链都算「事件分发」；具体分支里再用嵌套 guard 细化为
        // resize-rebuild / full-draw / incremental-render / present（guard 在 drop 时恢复上一档）。
        let _phase = main_phase::enter(StallPhase::EventDispatch);
        let app = huiyu_gui_core::common::global_api::get_instance();
        // OS 文件拖放合并派发：缓冲非空且本次不是 DroppedFile（新路径仍在到达途中）时，
        // 把已累积文件作为一个落点事件下发并清空缓冲。
        // 落点优先取本批首个 DroppedFile 时抓到的实时光标位置，仅当抓取失败才回退 last_mouse_pos
        // （拖放期间 last_mouse_pos 永不更新，回退值大概率已陈旧失配）。
        if !self.pending_files.is_empty() && !matches!(&event, WindowEvent::DroppedFile(_)) {
            let files = std::mem::take(&mut self.pending_files);
            let pos = self
                .pending_pos
                .take()
                .or_else(|| app.last_mouse_pos.clone())
                .unwrap_or_else(|| Pos::new(0.0, 0.0));
            if let Some(sender) = &app.ui_sender {
                let _ = sender.send(UiMessage::InnerEvent(
                    window_id.into(),
                    InnerEvent::FileDropEvent(window_id.into(), pos, files),
                ));
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                warn!("The close button was pressed; stopping");
                let window_id: u64 = window_id.into();
                // Phase 1（统一 UI 执行上下文）：改造前这里用两个 `block_on` 在主线程跑完
                // 「视图 on_view_leave（**用户回调**）+ 摘表 + 末窗退出」，既停住 OS 事件泵，
                // 又让回调跑在非 UI-loop 线程上——thread_local 契约当场失效。
                // 现在主线程只做「投递」：回调交给 UI 泵，泵收尾后再投 `UserEvent::DestroyWindow`
                // 回来做那三件必须在创建线程干的 OS 级动作（webview drop / Window drop / exit）。
                if let Some(sender) = &app.ui_sender {
                    let _ = sender.send(UiMessage::CloseRequested(window_id));
                }
            }
            WindowEvent::RedrawRequested => {
                let window_id: u64 = window_id.into();
                self.executor.block_on(async {
                    // 整条重绘分支先归到「整树重建」——下面两个出口（draw / 增量）
                    // 各自嵌套打标，所以它只在「连 pending_resize 都取不出来」这种真卡死里留存。
                    let _rb = main_phase::enter(StallPhase::ResizeRebuild);
                    // resize 去抖消费点（配合 Resized 注释）：取出挂起的最新尺寸并释放读锁，
                    // 再做一次整树重建。handle_window_resize 内部含 draw()；若它因 view 缺失等
                    // 早退未绘制，则 Resized 置位的 needs_full_redraw 仍为真，继续向下走常规分支
                    // 兜底 draw()，保证窗口至少被绘制一次。
                    let pending = {
                        // ⚠ 只 **peek** 不 take（`advice 10.10` ①）：让路时绝不能把这次 resize
                        // 消费掉，否则「锁被占一拍」就永久丢了一次整树重建。取窗一律非阻塞：
                        // 主线程 park 在窗口锁上，就是 `main=resize-rebuild` 卡死数十秒的现场。
                        let Ok(windows) = app.windows.try_read() else {
                            RESIZE_DEFERRED.store(true, std::sync::atomic::Ordering::Relaxed);
                            return;
                        };
                        match windows.get(&window_id) {
                            Some(window) => if let Ok(win) = window.try_lock() { win.pending_resize } else {
                                // 让路：下一拍 / `about_to_wait` 的补投重试
                                RESIZE_DEFERRED.store(true, std::sync::atomic::Ordering::Relaxed);
                                return;
                            },
                            None => None,
                        }
                    };
                    if let Some((pw, ph, psf)) = pending {
                        // 用窗口「当前真实 inner_size()/scale_factor」重新推导逻辑尺寸，替代 pending 里
                        // 可能滞后的值：最大化/拖拽动画期间 OS 持续放大窗口，而 pending 存的是较早一次
                        // Resized 的较小逻辑尺寸。handle_window_resize 按该逻辑尺寸重建 widget 树布局，
                        // draw()→resize_surface() 却按真实 inner_size() 物理尺寸调整 pixmap；两者不一致时
                        // 缓冲区比布局大，右/下新暴露区从未绘制，露出清空底色(30,30,35)→表现为「间断黑色」。
                        // 此处以实时 inner_size() 反推逻辑尺寸，令布局与缓冲区严格同尺，消除黑边。
                        let sized = match app.windows.try_read() {
                            Ok(windows) => match windows.get(&window_id) {
                                Some(window) => match window.try_lock() {
                                    Ok(win) => {
                                        let (ipw, iph) = win.physical_client_size();
                                        let inner = winit::dpi::PhysicalSize::new(ipw, iph);
                                        if inner.width == 0 || inner.height == 0 {
                                            // 最小化 / 不可见瞬间真实尺寸无效，回落到 pending 值
                                            // （handle_window_resize 内的 draw 会自行按 0 尺寸跳过）。
                                            Some((pw, ph, psf))
                                        } else {
                                            // 用 win.scale_factor（Resized 已借 GetDpiForWindow 校正），
                                            // 不用 winit 的 scale_factor()（跨屏卡在陈旧值）。
                                            let logical = inner.to_logical::<f32>(win.scale_factor as f64);
                                            Some((logical.width, logical.height, win.scale_factor))
                                        }
                                    }
                                    Err(_) => None,
                                },
                                None => Some((pw, ph, psf)),
                            },
                            Err(_) => None,
                        };
                        let Some((lw, lh, sf)) = sized else {
                            // 让路：连尺寸都读不到（窗口锁被泵占着）。挂起项保留 + 置位兜底标志，
                            // 由 `about_to_wait` 空闲时补一次 request_redraw 重试。
                            RESIZE_DEFERRED.store(true, std::sync::atomic::Ordering::Relaxed);
                            return;
                        };
                        if !Application::handle_window_resize(&app.windows, window_id, lw, lh, sf).await {
                            // handle_window_resize 整轮让路（窗口锁被泵占着）：pending 原样保留，
                            // 什么都不改，等下一拍（`about_to_wait` 会补一次 request_redraw）。
                            RESIZE_DEFERRED.store(true, std::sync::atomic::Ordering::Relaxed);
                            return;
                        }
                        // 处理成功 ⇒ 清掉挂起项。**只清掉自己消费的那一次**：重建期间 OS 可能已经
                        // 写进一个更新的尺寸，无条件清空会把它吞掉（表现为「拖到最后反而停在中间尺寸」）。
                        // 拿不到锁也无害：下一拍会再幂等重建一次。
                        if let Ok(windows) = app.windows.try_read()
                            && let Some(window) = windows.get(&window_id)
                                && let Ok(mut win) = window.try_lock()
                                    && win.pending_resize == Some((pw, ph, psf)) {
                                        win.pending_resize = None;
                                    }
                        // handle_window_resize 内部已 draw() + on_dirty_update；若它因 view 缺失等
                        // 早退未绘制，needs_full_redraw（Resized 置位）仍为真，这里兜底补一次全量
                        // draw 后**直接返回**，不再落入下方增量 render_dirty_window —— 避免 resize
                        // 帧在整树重建之外再多跑一趟重绘（on_dirty_update 刚烘焙完，无需重复）。
                        let drew = match app.windows.try_read() {
                            Ok(windows) => match windows.get(&window_id) {
                                Some(window) => match window.try_lock() {
                                    Ok(mut win) => {
                                        if win.needs_full_redraw {
                                            let _d = main_phase::enter(StallPhase::FullDraw);
                                            win.draw();
                                        }
                                        true
                                    }
                                    Err(_) => false,
                                },
                                None => true,
                            },
                            Err(_) => false,
                        };
                        if !drew {
                            // 拿不到窗口锁 ⇒ 交给补投队列（8ms 后一条 RenderRequest），主线程不 park。
                            Application::defer_window_render(window_id, true);
                        }
                        return;
                    }

                    // 常规重绘（非 resize 去抖项）：同样**不在主线程 park 窗口锁**（`advice 10.10`）。
                    // 泵的一帧（整树光栅 + present）动辄几十毫秒、大窗上可达数秒；主线程排在这把
                    // 锁后面，输入/定时器/窗口事件整条链一起停，就是「界面卡死不刷新」的读数来源。
                    // 拿不到锁 ⇒ 登记补投（全量），主线程立刻回到事件循环。
                    let mut handled = true;
                    let mut incremental = false;
                    if let Ok(windows) = app.windows.try_read() {
                        if let Some(window) = windows.get(&window_id) {
                            match window.try_lock() {
                                Ok(mut win) => {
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
                                        incremental = true;
                                    }
                                }
                                Err(_) => handled = false,
                            }
                        }
                    } else {
                        handled = false;
                    }
                    if !handled {
                        Application::defer_window_render(window_id, true);
                    } else if incremental {
                        let _r = main_phase::enter(StallPhase::IncrementalRender);
                        let _ = Application::render_dirty_window(&app.windows, window_id).await;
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
                // 另：维护焦点窗口原子 id（获焦写自身 id、失焦写 0），供 Application::get_current_window_id
                // 零锁读取，避免其遍历 windows 逐个 lock 窗口与 draw/resize 路径形成 ABBA 死锁。
                let wid: u64 = window_id.into();
                app.focused_window.store(
                    if focused { wid } else { 0 },
                    std::sync::atomic::Ordering::Relaxed,
                );
                if !focused {
                    // 失焦时鼠标抬起可能丢失（拖拽中 Alt+Tab / 切到别的窗口）：投递鼠标会话取消，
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
                //
                // M102 T1.1.3 短窗去重：本事件在两类场景会高频爆发——①真实光标不在客户区时
                // 逐条到达的合成 WM_MOUSEMOVE：每条消息 winit 判「进入」发本事件，TrackMouseEvent
                // 随即发现真实光标不在客户区补发 WM_MOUSELEAVE，下一条消息再来一轮，形成
                // entered→leave 循环（真机实测把「低频兜底」放大成 ~37fps 持续全帧 draw，
                // 26ms/帧）；②覆盖窗移开/合成器切换的连发。短窗内跳过置位（needs_full_redraw
                // 在途时 RedrawRequested 本就会消费既有置位），窗长从上次实际放行时刻计
                // （跳过不续期），持续抖动下兜底频率仍 ≤1/窗。窗长与回退见
                // `cursor_enter_dedup_ms`（HYGUI_CURSOR_ENTER_DEDUP_MS，默认 200，0=关）。
                let wid: u64 = window_id.into();
                let windows = app.windows.blocking_read();
                if let Some(window) = windows.get(&wid) {
                    let mut win = window.lock().unwrap();
                    let dedup_ms = huiyu_gui_core::window::window::cursor_enter_dedup_ms();
                    let deduped = dedup_ms > 0
                        && win
                            .cursor_enter_full_redraw_at
                            .map(|t| (t.elapsed().as_millis() as u64) < dedup_ms)
                            .unwrap_or(false);
                    if deduped {
                        debug!(
                            "CursorEntered full-redraw deduped: last grant {:.0}ms ago (<{dedup_ms}ms window)",
                            win
                                .cursor_enter_full_redraw_at
                                .map(|t| t.elapsed().as_millis())
                                .unwrap_or(0)
                        );
                        // 跳过：不置位、不 request_redraw、不续期时间戳（窗长从上次实际放行计）。
                    } else {
                        if dedup_ms > 0 {
                            win.cursor_enter_full_redraw_at = Some(huiyu_gui_core::common::time_compat::Instant::now());
                        }
                        win.needs_full_redraw = true;
                        win.winit_window.request_redraw();
                    }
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
                //
                // 跨屏 DPI 及时纠正（关键补充）：winit 0.30.13 跨屏不发 ScaleFactorChanged，其
                // scale_factor() 卡在建窗屏值；而真正伴随「窗口刚落到异 DPI 屏」的高频信号是 Moved
                // （拖动期间每帧都发，远早于/多于带尺寸变化的 Resized）。故每次 Moved 都用 live_scale
                // （GetDpiForWindow）核对权威 DPI，一旦发现与存储值不符——即窗口刚越屏、物理尺寸可能
                // 尚未通过 Resized 送达——立即按新 DPI 用当前 inner_size 反推逻辑尺寸并走与 Resized
                // 相同的去抖重排，使界面在「第一次拖过去」即刻自适应，无需等二次拖动。
                let wid: u64 = window_id.into();
                let mut dpi_reflow: Option<(f32, f32, f32, Option<ViewId>)> = None;
                {
                    let windows = app.windows.blocking_read();
                    if let Some(window) = windows.get(&wid) {
                        let mut win = window.lock().unwrap();
                        let live = live_scale(&win.winit_window);
                        let changed = (live - win.scale_factor).abs() > 1e-3;
                        if changed {
                            win.scale_factor = live;
                            // DPI 变化时回写渲染层缩放必须带上 render_scale 封顶乘数
                            // （`render_device_scale()`），否则低分辨路封顶被抹回全物理缩放，
                            // 图元按 2× 光栅化溢出封顶后的 pixmap。
                            let device = win.render_device_scale();
                            win.render.set_scale_factor(device);
                            // 用当前真实物理尺寸与新 DPI 反推逻辑尺寸（0 尺寸瞬间忽略，交后续事件）。
                            let (ipw, iph) = win.physical_client_size();
                                    let inner = winit::dpi::PhysicalSize::new(ipw, iph);
                            if inner.width != 0 && inner.height != 0 {
                                let logical = inner.to_logical::<f32>(live as f64);
                                dpi_reflow = Some((logical.width, logical.height, live, win.view_id));
                            }
                            win.needs_full_redraw = true;
                            win.winit_window.request_redraw();
                        } else {
                            win.needs_full_present = true;
                            win.winit_window.request_redraw();
                        }
                    }
                }
                if let Some((lw, lh, sf, view_id)) = dpi_reflow {
                    if let Some(view_id) = view_id {
                        WidgetFactory::set_view_dpi(view_id, sf);
                    }
                    {
                        let windows = app.windows.blocking_read();
                        if let Some(window) = windows.get(&wid) {
                            let mut win = window.lock().unwrap();
                            win.pending_resize = Some((lw, lh, sf));
                            win.sync_surface_transition();
                        }
                    }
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
                //
                // 关键修复：winit 0.30.13 跨屏拖拽时不发 ScaleFactorChanged、其 scale_factor() 卡在
                // 建窗时（主屏）值。这里改用 live_scale()（Win32 GetDpiForWindow）取权威 DPI 反推逻辑
                // 尺寸，并在 DPI 变化时就地把新值写回 win.scale_factor / 渲染层，使随后的
                // sync_surface_transition、Redraw(pending 分支)、handle_window_resize、输入坐标换算全部
                // 以正确 DPI 为准——彻底修复"主屏 200% 拖到扩展屏 100% 后界面翻倍变大且稳态不纠正"。
                let (logical_width, logical_height, scale_factor, dpi_changed, view_id_for_dpi) = {
                    let windows = app.windows.blocking_read();
                    if let Some(window) = windows.get(&wid) {
                        let mut win = window.lock().unwrap();
                        let live = live_scale(&win.winit_window);
                        let changed = (live - win.scale_factor).abs() > 1e-3;
                        let logical = physical_size.to_logical::<f32>(live as f64);
                        if changed {
                            win.scale_factor = live;
                            // DPI 变化时回写渲染层缩放必须带上 render_scale 封顶乘数
                            // （`render_device_scale()`），否则低分辨路封顶被抹回全物理缩放，
                            // 图元按 2× 光栅化溢出封顶后的 pixmap。
                            let device = win.render_device_scale();
                            win.render.set_scale_factor(device);
                        }
                        (logical.width, logical.height, live, changed, win.view_id)
                    } else {
                        return;
                    }
                };
                if dpi_changed
                    && let Some(view_id) = view_id_for_dpi {
                        WidgetFactory::set_view_dpi(view_id, scale_factor);
                    }

                
                tracing::debug!("=== Window Resized ===");
                tracing::debug!("Physical size: {}x{}, Logical size: {}x{}, Scale factor: {}", 
                    physical_size.width, physical_size.height, logical_width, logical_height, scale_factor);
                
                // resize 去抖（治成因1·性能）：原先在此 block_on 同步调用 handle_window_resize，
                // 于是一次最大化/拖拽动画期间每个 Resized 都当场做「整树重建 + 全量重烘焙」，N 帧
                // 尺寸变化 = N 次昂贵重建。现改为：Resized 只把「最新逻辑尺寸 + DPI」暂存到
                // pending_resize（O(1)，覆盖式，不做任何重建），并置 needs_full_redraw + 主动请求
                // 一次重绘；真正的重建延后到 RedrawRequested 消费 pending_resize 时进行。事件循环
                // 会先排空一段窗口消息（合并动画期间连续的 Resized）再派发一次 RedrawRequested，
                // 于是重建按「最新尺寸」只跑一次，把 N 次降到约 1 次。
                {
                    let windows = app.windows.blocking_read();
                    if let Some(window) = windows.get(&wid) {
                        let mut win = window.lock().unwrap();
                        win.pending_resize = Some((logical_width, logical_height, scale_factor));
                        // 兜底：万一随后的 handle_window_resize 因 view 缺失等早退未绘制，
                        // 此标志令 RedrawRequested 的常规分支仍会 draw()，保证至少绘制一次。
                        win.needs_full_redraw = true;
                        // 最大化/拖拽过渡黑边修复：整树重建被去抖延后到 RedrawRequested，
                        // 期间 OS 已把窗口放大而呈现表面还是旧尺寸，未覆盖区域合成上屏为纯黑。
                        // 先做一次廉价的「过渡帧跟尺」：表面即时调到窗口当前尺寸，旧内容保留、
                        // 新暴露条带铺主题底色并提交，过渡帧不再露黑；随后的重建按既有去抖进行。
                        win.sync_surface_transition();
                        win.winit_window.request_redraw();
                    }
                }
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
                                // 同 Moved/Resized 两处，封顶乘数经 `render_device_scale()`
                                // 一并乘入，避免 DPI 变化抹掉 render_scale。
                                let device = win.render_device_scale();
                                win.render.set_scale_factor(device);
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
            WindowEvent::DroppedFile(path) => {
                // OS 拖入一个文件：累积到缓冲，等待批次结束后合并派发（见函数开头）。
                //
                // 落点必须在本批第一个文件到达时实时抓取（拖放期间无 CursorMoved 可用，
                // 否则命中的是拖放前的陈旧鼠标位），后续同批文件沿用同一落点。
                if self.pending_files.is_empty() {
                    self.pending_pos = os_drop_cursor_pos(app, window_id);
                }
                self.pending_files.push(path.to_string_lossy().to_string());
                // 批次结束信号必须自己制造：winit 0.30.13 的 Windows 后端 `IDropTarget::Drop`
                // 只发 `DroppedFile`，既不发 `DragLeave` 也不发 `HoveredFileCancelled`
                // （platform_impl/windows/drop_handler.rs 的 Drop 实现），而事件循环默认
                // `ControlFlow::Wait`——松手后鼠标若不回到本窗口，就没有任何窗口事件来触发上面的
                // 合并派发，整批路径会一直悬挂到**下一次**拖放才被错发（表现为「只能拖一次」）。
                // 请求一帧重绘即以下一帧 RedrawRequested（非拖放事件）充当批次结束点。
                request_drop_flush_redraw(app, window_id);
            }
            WindowEvent::HoveredFileCancelled => {
                // 拖放被取消（文件拖离窗口）：丢弃缓冲与落点，不派发。
                self.pending_files.clear();
                self.pending_pos = None;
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
                                // 才下发移动事件，其余只发滚动增量。（与 android 成员逐行同构）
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
                                    if app.touch_axis_lock == 0
                                        && let Some(ref s) = app.touch_start {
                                            let total_dx = (pos.x - s.x).abs();
                                            let total_dy = (pos.y - s.y).abs();
                                            if total_dx.max(total_dy) >= 8.0 {
                                                app.touch_axis_lock = if total_dx > total_dy { 2 } else { 1 };
                                            }
                                        }
                                    let wheel_x = if app.touch_axis_lock == 2 { -dx } else { 0.0 };
                                    let wheel_y = if app.touch_axis_lock != 2 { dy } else { 0.0 };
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
                                    && app.touch_start.as_ref().is_some_and(|s| {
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
                        let mods = app.current_modifiers;
                        // 采集修饰键快照，随按键事件下发供快捷键判定。
                        // winit 0.30 的 KeyEvent.text 是本次按键的权威可打印文本：在 Unicode
                        // 注入、部分键盘布局与输入法路径下 logical_key 会是 Unidentified(Windows(..))
                        // 或 Named(Process)，旧实现只发 logical_key 会把字符彻底丢掉。按下有文本时
                        // 统一以 Key::Character(text) 下发，保证 to_text/编辑链拿到正确字符；
                        // 无文本（功能键、导航键、组合键）才回退 logical_key。
                        let logical_key = event.text.as_ref()
                            .filter(|t| t.chars().any(|c| !c.is_control()))
                            .map(|t| Key::Character(t.clone()))
                            .unwrap_or_else(|| event.logical_key.clone());
                        let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::KeyPressEvent(window_id.into(), logical_key, mods)));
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
                // 逐个派发 DSL 回调」，于是中文输入期间 OS 事件泵被完全停住、且用户回调
                // 跑在非 UI-loop 线程上（thread_local 契约当场失效）。
                // 现在主线程只投递文本/合成串，全链由 UI 泵的 `UiMessage::ImeCommit`/
                // `ImePreedit` 臂执行（实现见 `Application::ime_event_to_window`）。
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
        // resize 让路（`advice 10.10` ①）的兜底：`handle_window_resize` 因窗口锁被占而 bail 时
        // 挂起项仍留在窗口里，等下一拍 `RedrawRequested` 消费；但「拖拽结束那一拍」之后 OS 未必
        // 再发 WM_PAINT，光等就可能永久停在旧布局。故这里在空闲时补一次 request_redraw，
        // 让它有机会被消费。只在**确实让路过**时走一次（一个原子读，常态零成本）。
        if RESIZE_DEFERRED.swap(false, std::sync::atomic::Ordering::Relaxed)
            && let Ok(windows) = app.windows.try_read() {
                let handles: Vec<_> = windows.values().cloned().collect();
                for window in handles {
                    if let Ok(win) = window.try_lock()
                        && win.pending_resize.is_some() {
                            win.winit_window.request_redraw();
                        }
                }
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

                    // 尺寸约束 + 可拉伸性：与首窗路径保持同一口径（首窗见上方 resumed 分支）。
                    // 此前动态建窗漏掉这三项 ⇒ DSL 声明 resizable:false / min-max 的全窗子窗
                    // （如停靠厅重开的窗口）实际仍可拉伸、可缩到任意小。此处补齐，零回归：未声明
                    // 时 min/max 为 0 不施加、resizable 默认 true 不调用。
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

                    // display-mode=centered 的居中改为建窗后校正（见下方 `correct_centered_placement`），与首窗
                    // 共用同一函数（此前两份逐字相同算式改一处漏一处）；此处不再建窗前推算。
                    // 未写 centered 时维持动态窗此前的系统默认落位，零回归。

                    // 尺寸约束与可拉伸性（`advice 10.5`）：首窗臂一直有这三段，动态建窗臂整段缺失，
                    // 于是「首窗写 resizable:false / min-width」的动态窗（候播厅重开、模态子窗）建出来
                    // 可自由拖拽。此处与首窗臂（见上方 `window_def.config` 同名三段）逐条对齐，
                    // 客户端可删 `SIZE_LOCK_DONE` 那份一次性重试绕过。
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
                    
                    if (window_config.fullscreen || window_config.display_mode == "fullscreen")
                        && let Some(monitor) = event_loop.primary_monitor() {
                            window_attrs = window_attrs.with_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(monitor))));
                        }
                    
                    window_attrs = window_attrs.with_active(window_config.focused);
                    
                    // 窗口图标（标题栏 / 任务栏）：DSL 声明优先，否则回退全局默认；均空则保留系统默认图标。
                    if let Some(icon) = build_window_icon(&resolve_window_icon_path(&window_config.icon)) {
                        window_attrs = window_attrs.with_window_icon(Some(icon));
                    }
                    
                    let win = event_loop.create_window(window_attrs).unwrap();
                    let arc_win = Arc::new(win);
                    arc_win.set_ime_allowed(true);
                    // 动态建窗（navigate_to_view 与 open_modal_view 七张窗
                    // 共用此路径）同样建窗后校正 centered；仍处 with_visible(false)、末尾才 set_visible ⇒ 无闪烁。
                    if window_config.display_mode == "centered" {
                        correct_centered_placement(&arc_win);
                    }

                    let window_attr = WindowAttr::from_window_config(&window_config);
                    
                    let scale_factor = arc_win.scale_factor() as f32;
                    let physical_size = arc_win.inner_size();
                    let physical_width = physical_size.width;
                    let physical_height = physical_size.height;
                    
                    // 呈现表面 + 渲染器：core `create_window_parts` 统一装配（默认 tiny-skia+softbuffer/gpu；
                    // 开 render-wgpu 时走 GPU 直出、二者共享 GpuContext）。见 core window.rs。
                    // 先算窗口 id（与 WindowMap key / Window::get_id 同源），供下面给渲染器置
                    // window_id——动态新建窗口同样需置位，否则 3D 视口采集/合成以 id=0 分桶、多窗口互串。
                    let window_id: u64 = arc_win.id().into();
                    let (mut render, surface) = huiyu_gui_core::window::window::create_window_parts(
                        arc_win.clone(),
                        physical_width,
                        physical_height,
                    );
                    // C3「性能档」：动态建窗同样应用 HYGUI_RENDER_SCALE 覆盖；与首窗路径一致，
                    // set_scale_factor 与 Window.render_scale 必须同值（口径分叉会抵消封顶）。
                    let render_scale = huiyu_gui_core::window::window::startup_render_scale(window_config.render_scale);
                    render.set_scale_factor(scale_factor * render_scale.max(0.01));
                    render.set_window_id(window_id);
                    let win = Window {
                        winit_window: arc_win.clone(),
                        id: window_id,
                        surface,
                        window_attr,
                        scale_factor,
                        // 动态建窗同样读 DSL `render-scale`（缺省 1.0 恒等，零回归）；
                        // C3 性能档经 HYGUI_RENDER_SCALE 覆盖。下面 resize_surface() 按此封顶缓冲。
                        render_scale,
                        last_physical_size: (physical_width, physical_height),
                hwnd: huiyu_gui_core::common::win_client::hwnd_of(&arc_win),
                        render,
                        view_id: Some(view_id),
                        needs_full_redraw: true,
                        needs_full_present: false,
                        cursor_enter_full_redraw_at: None,
                        pending_resize: None,
                    };
                    
                    let win = Arc::new(std::sync::Mutex::new(win));
                    
                    self.executor.block_on(async {
                        let mut windows = app.windows.write().await;
                        windows.insert(window_id, win.clone());
                    });
                    
                    // ⚠ 锁序（治「Window 根新开窗口后整进程假死」）：下面三段必须分开持锁，
                    // 不得像旧代码那样一个 win_guard 罩住全程。
                    // 原因：本窗口此时已 insert 进 app.windows 且 view_id 已绑定，而
                    // build_widgets_for_view_sync 末尾会调 sync_html_for_view，后者经
                    // Application::get_window_id_by_view_id 回头逐个 `lock()` 窗口 Mutex；若在此
                    // 持着本窗口的 win_guard 去建树，同线程对非重入 std Mutex 二次加锁即自死锁——
                    // 主线程停在 winit 回调里不再泵消息，Windows 判定窗口「未响应」，表现为新窗口
                    // 一出现（甚至尚未画出首帧）点任何地方都卡死。与启动路径（resumed）保持一致：
                    // 逻辑尺寸先在锁外取自 winit，锁只用于 surface/render/present，建树期间不持锁。
                    let logical_size = arc_win.inner_size().to_logical::<f32>(arc_win.scale_factor());
                    let logical_width = logical_size.width;
                    let logical_height = logical_size.height;
                    tracing::debug!("Dynamic window: logical size: {}x{}, scale_factor: {}", logical_width, logical_height, scale_factor);

                    {
                        let mut win_guard = win.lock().unwrap();
                        win_guard.resize_surface();
                    }

                    WidgetFactory::set_view_window_size_and_dpi(view_id, logical_width as u32, logical_height as u32, scale_factor);
                    // 与启动路径一致：走 core 内缩构建入口，新窗口内容同样让位常驻层（无常驻层时等价于普通 locate_with_size）。
                    // 此处不持任何窗口锁：内部 sync_html_for_view 需要回锁窗口才能解析 window_id。
                    tracing::debug!("Recalculating dynamic-window layout with logical size {}x{} + persistent-layer inset", logical_width as u32, logical_height as u32);
                    self.executor.block_on(WidgetFactory::build_view_content_with_persistent_inset(
                        Some(window_id),
                        view_id,
                        logical_width as u32,
                        logical_height as u32,
                    ));

                    {
                        let mut win_guard = win.lock().unwrap();
                        WidgetFactory::render_tree_for_view_sync(win_guard.render.as_mut(), view_id);
                        win_guard.present();
                    }
                    
                    // 首次渲染完成，如果配置要求可见则将窗口设为可见，避免初始渲染前的尺寸闪烁
                    if window_config.visible {
                        arc_win.set_visible(true);
                        // 关键修复（镜像首窗路径 L293）：上面的 render_tree + present 发生在窗口
                        // 仍 with_visible(false)、尚未被 OS 映射时，对未映射窗口的 present 不会被
                        // Windows 合成器保留；窗口真正显示后画面会停留在白屏（尤其 SpeedDial 这类
                        // 无持续脏区来源的静态浮层，直到用户手动 resize 才刷新）。置位 needs_full_redraw
                        // 并主动请求重绘，让“可见且映射完成后” OS 派发的 RedrawRequested 走一次全量
                        // draw()（resize_surface→full_damage→整幅提交），可靠地把首帧刷到屏幕。
                        {
                            let mut win_guard = win.lock().unwrap();
                            win_guard.needs_full_redraw = true;
                        }
                        arc_win.request_redraw();
                        // N5 修复：运行期新开窗（导航）同样需显式前台激活，否则从终端启动的进程
                        // 后续 navigate 出的窗口也会「画好但不浮到桌面」。user_event 跑在主线程，mtm 可得。
                        activate_app_front();
                    }
                    
                    // 启动即最小化（动态建窗）：置于可见性/前台激活之后，补一次运行期 set_minimized 使其最终停在最小化态。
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

#[cfg(test)]
mod tests {
    use super::centered_origin;

    /// 门禁测**换算**而非「进了 centered 分支」这一结论。
    /// 用实测读数钉死——旧算式（客户区 + 整屏）复现残差来源，新算式（外框 + 工作区 + 双向夹取）归零。
    #[test]
    fn centered_origin_uses_outer_size_and_work_area() {
        // ① 主屏 200%：工作区 (0,0,3072,1840)、查看器外框 2986×1791 ⇒ 居中 (43,24)。
        //    底边 24+1791=1815 ≤ 1840 ⇒ 不再压任务栏（旧算式按整屏 1920 居中 ⇒ 底边越 1840 压 51px）。
        assert_eq!(centered_origin((0, 0, 3072, 1840), 2986, 1791), (43, 24));
        // ② 复现旧口径残差来源：把「整屏 + 客户区尺寸」喂进来 ⇒ (56,100)，与实测外框左上角逐位吻合。
        assert_eq!(centered_origin((0, 0, 3072, 1920), 2960, 1720), (56, 100));
        // ③ 窗口比工作区大 ⇒ 贴工作区左上原点（双向夹取的负余量分支，旧算式 `.max(0)` 只管这半边）。
        assert_eq!(centered_origin((0, 0, 1000, 1000), 2000, 2000), (0, 0));
        // ④ 负原点副屏（主屏在右、扩展屏在左）：工作区 (-1920,0,0,1080)、外框 800×600 ⇒ (-1360,240)，
        // 钉死跨屏偏移参与换算（代码里已取 `mp` 说明跨屏这条路是通的，缺的只是 monitor 来源）。
        assert_eq!(centered_origin((-1920, 0, 0, 1080), 800, 600), (-1360, 240));
        // ⑤ 右下夹取独立生效：工作区 1000×1000、外框 999×999 ⇒ 整除偏下 cx=cy=0，右下界 (1,1) 不越界。
        assert_eq!(centered_origin((0, 0, 1000, 1000), 999, 999), (0, 0));
    }
}
