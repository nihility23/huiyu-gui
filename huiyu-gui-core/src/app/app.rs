
//! 应用程序核心模块
//! 
//! 实现了 GUI 应用的主入口和事件循环，基于 winit 的事件驱动架构。
//! 负责窗口创建与管理、事件分发、UI 消息处理、渲染调度等核心功能。
//! 
//! 核心结构：
//! - `Application`：应用单例，管理全局状态（窗口集合、运行时、主题等）
//! - `UserEvent`：用户自定义事件类型，用于跨线程通信
//! 
//! 使用方式：通过 `Application::new()` 获取单例实例，
//! 调用 `set_start_view()` 设置起始视图后调用 `run()` 启动事件循环。

#![allow(static_mut_refs)]
use crate::common::global::Mouse;
use crate::event::{Event, EventType, InnerEvent, KeyMods, Pos, UiMessage};
use crate::ui::{ViewId, WidgetFactory};
use crate::window::window::{Window, WindowAttr};
use huiyu_gui_common::util::time_util;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_render_tiny_skia::TinySkiaRender;
use huiyu_gui_ui::tree::locate::WindowDefinition;
use softbuffer::Surface;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Once};
use std::sync::atomic::AtomicBool;
use winit::event::MouseScrollDelta;
use tokio::runtime::Runtime;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, warn};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, Ime, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey, NativeKey};
use winit::window::{Window as WinitWindow, WindowButtons, WindowLevel};
use winit::window::WindowId;

static mut APP: Option<Application> = None;
static INIT: Once = Once::new();

/// 窗口映射表类型：窗口 ID → 窗口实例的线程安全引用
pub type WindowMap = Arc<RwLock<HashMap<u64, Arc<std::sync::Mutex<Window>>>>>;
/// UI 消息发送端，用于向事件循环发送 UI 消息
pub type UiSender = mpsc::UnboundedSender<UiMessage>;
/// UI 消息接收端，用于从事件通道接收 UI 消息
pub type UiReceiver = mpsc::UnboundedReceiver<UiMessage>;

/// 将 winit 功能键（NamedKey）映射为组件层约定的按键名称字符串。
///
/// 组件的 `handle_key_event` 依赖 "Enter"/"Backspace"/"ArrowLeft" 等固定名称，而
/// `Key::to_text()` 对这些功能键返回控制字符（Enter→"\r"、Backspace→"\x08"）或 None
/// （方向键/Delete/Home/End），无法用于名称匹配，故需显式映射。
/// 注意：Space 不在此列——它应作为普通字符经 `to_text()`（返回 " "）走 `handle_char_input`。
fn named_key_to_name(key: &Key) -> Option<&'static str> {
    if let Key::Named(named) = key {
        let name = match named {
            NamedKey::Enter => "Enter",
            NamedKey::Backspace => "Backspace",
            NamedKey::Delete => "Delete",
            NamedKey::ArrowLeft => "ArrowLeft",
            NamedKey::ArrowRight => "ArrowRight",
            NamedKey::ArrowUp => "ArrowUp",
            NamedKey::ArrowDown => "ArrowDown",
            NamedKey::Home => "Home",
            NamedKey::End => "End",
            NamedKey::Tab => "Tab",
            NamedKey::Escape => "Escape",
            _ => return None,
        };
        return Some(name);
    }
    None
}

/// 功能键（NamedKey::F1–F24）→ 键号，其余返回 None。供 combo_key_label 拼接 "F2" 类键名
///（to_text 对功能键返回空，named_key_to_name 仅覆盖编辑键）。
fn function_key_number(key: &Key) -> Option<u8> {
    if let Key::Named(named) = key {
        let n = match named {
            NamedKey::F1 => 1,
            NamedKey::F2 => 2,
            NamedKey::F3 => 3,
            NamedKey::F4 => 4,
            NamedKey::F5 => 5,
            NamedKey::F6 => 6,
            NamedKey::F7 => 7,
            NamedKey::F8 => 8,
            NamedKey::F9 => 9,
            NamedKey::F10 => 10,
            NamedKey::F11 => 11,
            NamedKey::F12 => 12,
            _ => return None,
        };
        return Some(n);
    }
    None
}

/// 应用程序核心结构体（单例模式）
/// 
/// 管理整个 GUI 应用的生命周期，包括：
/// - Tokio 异步运行时（用于异步任务调度）
/// - 窗口集合管理（多窗口支持）
/// - UI 消息通道（跨线程通信）
/// - 事件循环代理（用户自定义事件注入）
/// - 鼠标状态追踪（位置、时间戳）
/// - 渲染节流控制（避免过度渲染）
pub struct Application {
    /// Tokio 异步运行时实例
    runtime: Runtime,
    /// 所有已创建窗口的映射表（窗口 ID → 窗口实例）
    windows: WindowMap,
    /// UI 消息发送端，用于向事件循环异步任务发送消息
    ui_sender: Option<UiSender>,
    /// winit 事件循环代理，用于从外部线程向事件循环注入自定义事件
    event_loop_proxy: Option<Arc<EventLoopProxy<UserEvent>>>,
    /// 上次鼠标位置记录，用于鼠标事件处理
    last_mouse_pos: Option<Pos>,
    /// 上次鼠标事件时间戳（毫秒），用于双击检测
    last_mouse_time: Option<u128>,
    /// 起始视图名称，在应用启动时加载
    start_view_name: Option<String>,
    /// 主视图 ID，对应起始窗口的视图标识
    main_view_id: Option<ViewId>,
    /// 窗口定义列表，从 UI 布局解析得到的多窗口配置
    window_definitions: Vec<WindowDefinition>,
    /// 待创建窗口的视图 ID 队列，用于动态窗口创建
    pending_create_windows: Arc<Mutex<Vec<u64>>>,
    /// 通知定时器是否激活
    notification_timer_active: Arc<AtomicBool>,
    /// 最近一次成功读取到的窗口 DPI 缩放比缓存。
    /// winit 主线程处理高频鼠标事件时需读取窗口 scale_factor 做物理→逻辑像素换算，
    /// 但 `windows` 是 tokio 异步 RwLock，导航/重排期间会被异步任务写锁占用，
    /// 此时 `try_read()` 返回 WouldBlock。用该缓存兜底可避免对 try_read().unwrap() 触发
    /// TryLockError panic（详见 read_scale_factor）。
    cached_scale_factor: f32,
    /// 最近一次修饰键状态快照（由 winit ModifierChanged 事件维护）。
    /// winit 0.30 的 KeyEvent 不携带 modifiers，需借此字段在按下键时读取当前 Ctrl/Shift/Alt。
    current_modifiers: KeyMods,
}

impl Application {
    /// 初始化应用实例，创建默认状态
    fn init() -> Self {
        Application {
            runtime: Runtime::new().unwrap(),
            windows: Arc::new(RwLock::new(HashMap::new())),
            ui_sender: None,
            event_loop_proxy: None,
            last_mouse_pos: None,
            last_mouse_time: None,
            start_view_name: None,
            main_view_id: None,
            window_definitions: Vec::new(),
            pending_create_windows: Arc::new(Mutex::new(Vec::new())),
            notification_timer_active: Arc::new(AtomicBool::new(false)),
            cached_scale_factor: 1.0,
            current_modifiers: KeyMods::default(),
        }
    }
    
    /// 创建或获取应用单例实例（线程安全，使用 Once 保证只初始化一次）
    pub fn new() -> &'static mut Self {
        unsafe {
            INIT.call_once(|| {
                APP = Some(Self::init());
            });
            APP.as_mut().unwrap()
        }
    }
    
    /// 获取已初始化的应用单例实例（必须在 new() 之后调用）
    pub fn get_instance() -> &'static mut Self{
        unsafe {
            APP.as_mut().unwrap()
        }
    }

    /// 获取窗口映射表的克隆引用
    pub fn get_windows() -> WindowMap {
        Self::get_instance().windows.clone()
    }

    /// 获取 UI 消息发送端的克隆引用
    pub fn get_ui_sender() -> Option<UiSender> {
        Self::get_instance().ui_sender.clone()
    }

    /// 读取指定窗口的 DPI 缩放比，供 winit 主线程的高频鼠标事件（CursorMoved/MouseWheel）使用。
    ///
    /// `windows` 为 tokio 异步 RwLock，在导航/重排时会被异步任务写锁长时间持有（跨 `.await`），
    /// 主线程此时 `try_read()` 会得到 WouldBlock。历史实现对 `try_read().unwrap()` 直接解包，
    /// 触发 `TryLockError` panic。这里改为：能读到就刷新并返回真实值，读不到就回退到上次缓存值，
    /// 从而保证鼠标移动/滚轮事件永不 panic（缩放比在单次事件间隙基本恒定，缓存足够精确）。
    fn read_scale_factor(&mut self, wid: u64) -> f32 {
        let fresh = match self.windows.try_read() {
            Ok(windows) => windows
                .get(&wid)
                .and_then(|w| w.lock().ok().map(|win| win.scale_factor)),
            Err(_) => None,
        };
        match fresh {
            Some(sf) if sf > 0.0 => {
                self.cached_scale_factor = sf;
                sf
            }
            _ => self.cached_scale_factor,
        }
    }

    /// 启动应用事件循环（阻塞调用，直到所有窗口关闭）
    pub fn exec(&'static mut self){
        // DPI 感知的正式声明由 `common::dpi_awareness` 的 #[ctor] 在 CRT 启动阶段完成
        // （早于任何线程/窗口）。这里再调一次作为兜底：既覆盖极少数 ctor 未生效的链接
        // 形态，也强制引用该模块、避免其所在目标文件被链接器 dead-strip。重复声明会被
        // 系统幂等拒绝，无副作用。
        crate::common::dpi_awareness::set_process_dpi_aware();

        let event_loop = EventLoop::<UserEvent>::with_user_event().build().unwrap();
        let proxy = Arc::new(event_loop.create_proxy());
        self.event_loop_proxy = Some(proxy.clone());
        
        let (ui_sender, mut ui_receiver) = mpsc::unbounded_channel::<UiMessage>();
        self.ui_sender = Some(ui_sender.clone());
        
        let windows = self.windows.clone();
        
        self.runtime.spawn(async move {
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
                let msg = Self::coalesce_mouse_events(&mut ui_receiver, &mut pending, msg);
                Self::handle_ui_message(&windows, msg).await;
            }
        });

        // 通知更新定时器（100ms 检查通知是否到期，无淡出动画不需要高频）
        // 只在有通知时激活，避免空转影响性能
        let notification_timer_sender = ui_sender.clone();
        let notification_timer_active = self.notification_timer_active.clone();
        self.runtime.spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));
            loop {
                interval.tick().await;
                if notification_timer_active.load(std::sync::atomic::Ordering::Relaxed) {
                    let _ = notification_timer_sender.send(UiMessage::NotificationTick);
                }
            }
        });

        // Loading 动画定时器（33ms ≈ 30fps，驱动旋转动画）
        let loading_timer_sender = ui_sender.clone();
        self.runtime.spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(33));
            loop {
                interval.tick().await;
                let _ = loading_timer_sender.send(UiMessage::LoadingTick);
            }
        });
        
        event_loop.set_control_flow(ControlFlow::Wait);
        event_loop.run_app(self).unwrap();
    }

    /// 鼠标移动/滚轮事件合并：排空队列中与首事件同类且同窗口的连续高频事件。
    /// 移动事件只保留最新位置；滚轮事件累计增量、位置取最新。
    /// 不可合并的事件（点击/键盘等）放入 pending，保持 FIFO 处理顺序。
    fn coalesce_mouse_events(
        receiver: &mut mpsc::UnboundedReceiver<UiMessage>,
        pending: &mut std::collections::VecDeque<UiMessage>,
        mut msg: UiMessage,
    ) -> UiMessage {
        let mergeable = |m: &UiMessage| {
            matches!(
                m,
                UiMessage::InnerEvent(_, InnerEvent::MouseMoveEvent(_, _))
                    | UiMessage::InnerEvent(_, InnerEvent::MouseWheelEvent(_, _, _, _, _))
            )
        };
        if !mergeable(&msg) {
            return msg;
        }
        loop {
            let next = match receiver.try_recv() {
                Ok(n) => n,
                Err(_) => return msg,
            };
            if !mergeable(&next) {
                // 不可合并事件不能丢弃，暂存后按序处理
                pending.push_back(next);
                return msg;
            }
            let (w1, e1, w2, e2) = match (msg, next) {
                (UiMessage::InnerEvent(w1, e1), UiMessage::InnerEvent(w2, e2)) => (w1, e1, w2, e2),
                other => {
                    // 理论不可达：mergeable 已过滤 RenderRequest
                    let (m, n) = other;
                    pending.push_back(n);
                    msg = m;
                    return msg;
                }
            };
            if w1 != w2 {
                // 不同窗口的事件不合并，稍后处理
                pending.push_back(UiMessage::InnerEvent(w2, e2));
                msg = UiMessage::InnerEvent(w1, e1);
                return msg;
            }
            msg = match (e1, e2) {
                // 移动 + 移动：仅保留最新位置
                (InnerEvent::MouseMoveEvent(_, _), InnerEvent::MouseMoveEvent(_, pos2)) => {
                    UiMessage::InnerEvent(w1, InnerEvent::MouseMoveEvent(w1, pos2))
                }
                // 滚轮 + 滚轮：累计增量，位置取最新
                (
                    InnerEvent::MouseWheelEvent(_, _, _, dx1, dy1),
                    InnerEvent::MouseWheelEvent(_, x2, y2, dx2, dy2),
                ) => UiMessage::InnerEvent(
                    w1,
                    InnerEvent::MouseWheelEvent(w1, x2, y2, dx1 + dx2, dy1 + dy2),
                ),
                // 类型不同（移动 vs 滚轮）不合并，稍后处理后者
                (e1, e2) => {
                    pending.push_back(UiMessage::InnerEvent(w1, e2));
                    UiMessage::InnerEvent(w1, e1)
                }
            };
        }
    }

    /// 异步处理 UI 消息，分发到对应的处理逻辑
    async fn handle_ui_message(windows: &WindowMap, msg: UiMessage) {
        match msg {
            UiMessage::InnerEvent(window_id, event) => {
                Self::handle_inner_event(windows, window_id, event).await;
            }
            UiMessage::RenderRequest(window_id) => {
                let windows_read = windows.read().await;
                if let Some(window) = windows_read.get(&window_id) {
                    let mut win = window.lock().unwrap();
                    win.resize_surface();
                    if let Some(view_id) = win.view_id {
                        let render = win.render.as_mut();
                        render.clear();
                        WidgetFactory::render_tree_for_view_sync(render, view_id);
                    }
                    win.present();
                }
            }
            UiMessage::RenderDirtyRequest(window_id) => {
                Self::render_dirty_window(windows, window_id).await;
            }
            UiMessage::NotificationTick => {
                let windows_read = windows.read().await;
                let window_keys: Vec<u64> = windows_read.keys().copied().collect();
                drop(windows_read);
                
                let mut any_has_notifications = false;
                for window_id in window_keys {
                    let view_id = {
                        let windows_read = windows.read().await;
                        if let Some(window) = windows_read.get(&window_id) {
                            let win = window.lock().unwrap();
                            win.view_id
                        } else {
                            None
                        }
                    };
                    
                    if let Some(view_id) = view_id {
                        let needs_render = if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            if registry.has_notifications() {
                                any_has_notifications = true;
                                registry.update_notifications()
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        
                        if needs_render {
                            Self::render_dirty_window(windows, window_id).await;
                        }
                    }
                }
                
                // 没有通知时停止定时器
                if !any_has_notifications {
                    Application::get_instance().notification_timer_active.store(false, std::sync::atomic::Ordering::Relaxed);
                }
            }
            UiMessage::LoadingTick => {
                let windows_read = windows.read().await;
                let window_keys: Vec<u64> = windows_read.keys().copied().collect();
                drop(windows_read);

                for window_id in window_keys {
                    let view_id = {
                        let windows_read = windows.read().await;
                        if let Some(window) = windows_read.get(&window_id) {
                            let win = window.lock().unwrap();
                            win.view_id
                        } else {
                            None
                        }
                    };

                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            // 光标闪烁独立于动画组件：只要存在聚焦的输入控件就驱动，
                            // 且其状态变化必须触发一次重绘，否则光标不会闪烁。
                            let (has_loading, anim_events, cursor_changed) = {
                                let mut registry = widget_registry.lock().unwrap();
                                let cursor_changed = if registry.has_focused_input() {
                                    registry.tick_cursor_blink()
                                } else {
                                    false
                                };
                                // 快速检查：无动画组件时跳过动画遍历，避免 30fps 空转
                                if !registry.has_animation_widgets() {
                                    (false, Vec::new(), cursor_changed)
                                } else {
                                    let (hl, ev) = registry.tick_loading_widgets();
                                    (hl, ev, cursor_changed)
                                }
                            };
                            if has_loading || cursor_changed {
                                Self::render_dirty_window(windows, window_id).await;
                            }
                            // 处理 FrameAnimation 的 onTriggered 事件
                            if !anim_events.is_empty() {
                                let view_registry = WidgetFactory::get_view_registry();
                                for anim_event in anim_events {
                                    view_registry.lock().await.trigger_event_with_callback(view_id, anim_event).await;
                                }
                                // 回调可能更新了模型字段（如 frame_count）并经 apply_attr_bindings
                                // 写回内部 Label，需再重绘一次把最新文本呈现出来。
                                Self::render_dirty_window(windows, window_id).await;
                            }
                        }
                    }
                }
            }
            UiMessage::ShowNotification { title, message, message_type, duration_ms } => {
                // 激活通知定时器
                Application::get_instance().notification_timer_active.store(true, std::sync::atomic::Ordering::Relaxed);
                
                // 在当前焦点窗口（或第一个窗口）中显示通知
                let windows_read = windows.read().await;
                let target_window_id = windows_read.keys().next().copied();
                drop(windows_read);
                
                if let Some(window_id) = target_window_id {
                    let view_id = {
                        let windows_read = windows.read().await;
                        if let Some(window) = windows_read.get(&window_id) {
                            let win = window.lock().unwrap();
                            win.view_id
                        } else {
                            None
                        }
                    };
                    
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            registry.add_notification(
                                title,
                                message,
                                message_type,
                                duration_ms,
                                crate::component::widget::notification::NotificationPosition::TopRight,
                            );
                        }
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
            }
            UiMessage::CloseWindow(window_id) => {
                let mut windows_write = windows.write().await;
                windows_write.remove(&window_id);
            }
            UiMessage::UserInput(input) => {
                warn!("user input: {:?}", input);
            }
            UiMessage::NavigateToView { window_id, ui_name, new_window } => {
                let actual_window_id = if window_id == 0 {
                    let windows_read = windows.read().await;
                    windows_read.keys().next().copied()
                } else {
                    Some(window_id)
                };
                
                if let Some(actual_window_id) = actual_window_id {
                    let current_view_id = {
                        let windows_read = windows.read().await;
                        windows_read.get(&actual_window_id).and_then(|w| w.lock().unwrap().view_id)
                    };
                    
                    if let Some(current_view_id) = current_view_id {
                        if let Some((new_view_id, is_new_window)) = WidgetFactory::navigate_to_view(current_view_id, &ui_name, new_window).await {
                            if is_new_window {
                                if let Some(sender) = Self::get_ui_sender() {
                                    let _ = sender.send(UiMessage::CreateWindowForView { view_id: new_view_id });
                                }
                            } else {
                                // navigate_to_view 内部以固定 800x600 上下文布局非 Window 根视图（locate()）。
                                // 若当前窗口已被最大化/放大，直接渲染会出现：右侧/底部未绘制黑区、
                                // 滚动条“外挂”位置错位、以及 ScrollView 视口按 600 高裁剪导致内容空白。
                                // 这里先取窗口真实尺寸，按实际大小重算布局并重建 widget，再渲染。
                                let (win_w, win_h, win_dpi) = {
                                    let windows_read = windows.read().await;
                                    match windows_read.get(&actual_window_id) {
                                        Some(w) => {
                                            let win = w.lock().unwrap();
                                            let (wd, hd) = win.get_size();
                                            (wd, hd, win.scale_factor)
                                        }
                                        None => (0, 0, 1.0),
                                    }
                                };
                                if win_w > 0 && win_h > 0 {
                                    if let Some((_old_w, _old_h, components)) =
                                        WidgetFactory::update_view_window_size(new_view_id, win_w, win_h, win_dpi)
                                    {
                                        let new_layouts = huiyu_gui_ui::tree::locate::locate_with_size(&components, win_w, win_h);
                                        WidgetFactory::build_widgets_for_view_sync(new_view_id, &components, &new_layouts);
                                    }
                                }

                                {
                                    let windows_write = windows.write().await;
                                    if let Some(window) = windows_write.get(&actual_window_id) {
                                        let mut win = window.lock().unwrap();
                                        win.view_id = Some(new_view_id);
                                        win.resize_surface();
                                        WidgetFactory::render_tree_for_view_sync(win.render.as_mut(), new_view_id);
                                        win.present();
                                    }
                                }
                                
                                if let Some(vr) = WidgetFactory::get_view_ref(new_view_id) {
                                    let mut v = vr.lock().await;
                                    v.on_render().await;
                                    WidgetFactory::set_first_render_done(new_view_id);
                                }
                            }
                        }
                    }
                }
            }
            UiMessage::UpdateRegion { window_id, slot, content } => {
                let actual_window_id = if window_id == 0 {
                    let windows_read = windows.read().await;
                    windows_read.keys().next().copied()
                } else {
                    Some(window_id)
                };

                if let Some(actual_window_id) = actual_window_id {
                    let view_id = {
                        let windows_read = windows.read().await;
                        windows_read.get(&actual_window_id).and_then(|w| w.lock().unwrap().view_id)
                    };

                    if let Some(view_id) = view_id {
                        if WidgetFactory::update_region(view_id, &slot, &content) {
                            // 片段子树重建后重新推送模型数据：数据绑定字段（Select options /
                            // List / Tree / Table）与 {{}} 属性绑定，否则新组件为空壳。
                            WidgetFactory::sync_view_data(view_id).await;
                            WidgetFactory::apply_attr_bindings(view_id).await;
                            // 仅重绘被标脏的插槽区域，header/左侧等不参与重绘。
                            Self::render_dirty_window(windows, actual_window_id).await;
                        }
                    }
                }
            }
            UiMessage::CreateWindowForView { view_id } => {
                tracing::debug!("CreateWindowForView received for view_id={}", view_id);
                let pending = Self::get_instance().pending_create_windows.clone();
                let mut pending_guard = pending.lock().unwrap();
                pending_guard.push(view_id);
            }
        }
    }

    /// 对指定窗口执行脏渲染：仅重新渲染标记为脏的 Widget，优化渲染性能
    async fn render_dirty_window(windows: &WindowMap, window_id: u64) {
        let windows_read = windows.read().await;
        if let Some(window) = windows_read.get(&window_id) {
            let view_id = {
                let win = window.lock().unwrap();
                win.view_id
            };
            
            if let Some(view_id) = view_id {
                if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                    // 一次性读取所有渲染状态，避免多次加锁
                    let (no_dirty, no_overlay_dirty, no_overlay_change,
                         overlay_just_changed, overlay_just_removed,
                         needs_full_render, has_overlay, overlay_dirty,
                         has_notifications) = {
                        let registry = widget_registry.lock().unwrap();
                        let no_dirty = registry.get_dirty_widgets().is_empty();
                        let no_overlay_dirty = !registry.is_overlay_dirty();
                        let no_overlay_change = !registry.overlay_just_changed() && !registry.overlay_just_removed();
                        (
                            no_dirty, no_overlay_dirty, no_overlay_change,
                            registry.overlay_just_changed(),
                            registry.overlay_just_removed(),
                            registry.needs_full_render(),
                            registry.has_overlay(),
                            registry.is_overlay_dirty(),
                            registry.has_notifications(),
                        )
                    };

                    // frame_reusable 取自渲染器：标记 pixmap 是否仍完整保留上一帧已呈现画面。
                    // 增量分支只重绘脏控件并沿用其余像素，其前提是画面可复用；首帧、clear、
                    // resize 后 can_reuse_frame() 为 false，此时只能走全量分支重建完整帧。
                    // 注意：此处不得探测 OS 软缓冲（如调用 surface.buffer_mut() 读 age）——那会让
                    // 同一帧内出现两次 buffer_mut()（本探测 + present() 内的一次），前一次未 present
                    // 即 drop 会破坏 softbuffer 的 age/内容记账，使 present() 的 age()!=1 全量兜底失效，
                    // 表现为增量提交把脏矩形拷进一块实际已黑的 buffer → 鼠标移动时大面积黑屏。
                    // OS 屏幕面丢失（最小化/遮挡恢复）改由 WindowEvent::Occluded 触发一次全量 draw() 处理。
                    let frame_reusable = {
                        let win = window.lock().unwrap();
                        win.render.can_reuse_frame()
                    };

                    if no_dirty && no_overlay_dirty && no_overlay_change && !needs_full_render && frame_reusable {
                        // tracing::debug!("No dirty widgets or overlay changes for window {}", window_id);
                        return;
                    }

                    tracing::debug!("[RENDER_DEBUG] render_dirty_window: no_dirty={}, no_overlay_dirty={}, overlay_just_changed={}, overlay_just_removed={}, needs_full_render={}, has_overlay={}",
                        no_dirty, no_overlay_dirty, overlay_just_changed, overlay_just_removed, needs_full_render, has_overlay);

                    if needs_full_render || !frame_reusable {
                        // 需要全量渲染
                        let t0 = std::time::Instant::now();
                        let mut win = window.lock().unwrap();
                        win.render.clear_saved_background();
                        win.render.clear();
                        WidgetFactory::render_tree_for_view_sync(win.render.as_mut(), view_id);
                        let t1 = std::time::Instant::now();
                        if has_overlay {
                            let registry = widget_registry.lock().unwrap();
                            // 必须先 flush 基础层再快照背景：render_tree_for_view_sync 只把控件图元缓冲进
                            // layers，尚未落到 pixmap。若不 flush 就 save_background，快照到的是 clear 后的
                            // 纯色底（30,30,35 近黑）。之后 overlay hover 走 `has_overlay && overlay_dirty`
                            // 分支的 restore_background 会把这层黑底盖回画面 → 表现为「弹出菜单/浮层能显示、
                            // 其下整页变黑」。与 overlay_just_changed / has_overlay 分支保持一致：先 flush 再存。
                            win.render.flush_shapes();
                            win.render.save_background();
                            registry.render_overlays(win.render.as_mut());
                        }
                        // 渲染通知（在 overlay 之上）
                        {
                            let registry = widget_registry.lock().unwrap();
                            registry.render_notifications(win.render.as_mut());
                        }
                        let t2 = std::time::Instant::now();
                        win.present();
                        let t3 = std::time::Instant::now();
                        tracing::debug!(
                            "[PERF] full: draw_tree={}us overlay={}us present={}us total={}us",
                            (t1 - t0).as_micros(),
                            (t2 - t1).as_micros(),
                            (t3 - t2).as_micros(),
                            (t3 - t0).as_micros()
                        );
                    } else if overlay_just_removed && !has_overlay {
                        // Overlay 移除且无剩余 overlay → 恢复背景 + 渲染脏组件（不含 overlay）。
                        // 若同帧内既有注销又有注册/仍有其他 overlay（unregister 总会置
                        // overlay_changed，has_overlay 也仍为 true），则落入下方“新增”分支：
                        // 先恢复干净背景再叠画当前 overlay，否则悬停切换 Tooltip 或
                        // 多 overlay 共存时会漏画/残影。
                        let mut win = window.lock().unwrap();
                        if win.render.has_saved_background() {
                            win.render.restore_background();
                            win.render.clear_saved_background();
                            // 渲染因 overlay 移除而变脏的组件（如 Select 收起后箭头变化）
                            let registry = widget_registry.lock().unwrap();
                            registry.render_dirty_widgets_only(win.render.as_mut());
                            if has_notifications {
                                registry.render_notifications(win.render.as_mut());
                            }
                            win.present();
                        } else {
                            win.render.clear();
                            WidgetFactory::render_tree_for_view_sync(win.render.as_mut(), view_id);
                            if has_notifications {
                                let registry = widget_registry.lock().unwrap();
                                registry.render_notifications(win.render.as_mut());
                            }
                            win.present();
                        }
                    } else if overlay_just_changed && has_overlay {
                        // Overlay 新增 → 渲染脏组件 + flush到pixmap + 保存背景 + 渲染 overlay
                        // flush_shapes 确保脏组件已渲染到 pixmap，save_background 保存的是正确状态
                        let mut win = window.lock().unwrap();
                        // Overlay 重注册（如多选 Select 切换选项后刷新高亮）时，画布上还留着
                        // 上一帧的旧面板像素。必须先恢复干净的基础层背景再渲染，否则
                        // save_background 会把面板像素存进背景，收起后 restore_background
                        // 导致旧面板残影永远留在画面上（点击外部“关不掉”）。
                        if win.render.has_saved_background() {
                            win.render.restore_background();
                        }
                        let registry = widget_registry.lock().unwrap();
                        registry.update_scroll_offsets(win.render.as_mut());
                        registry.render_dirty_widgets(win.render.as_mut());
                        win.render.flush_shapes();
                        win.render.save_background();
                        registry.render_overlays(win.render.as_mut());
                        if has_notifications {
                            registry.render_notifications(win.render.as_mut());
                        }
                        win.present();
                    } else if has_overlay && overlay_dirty {
                        // Overlay 层自身变化（如 hovered_index）→ 只恢复缓存背景 + 重绘 overlay
                        // 不渲染任何基础层组件，保证性能
                        let mut win = window.lock().unwrap();
                        win.render.restore_background();
                        let registry = widget_registry.lock().unwrap();
                        registry.render_overlays(win.render.as_mut());
                        if has_notifications {
                            registry.render_notifications(win.render.as_mut());
                        }
                        win.present();
                    } else if has_overlay {
                        // Overlay 存在 + 基础层脏组件 → 恢复背景 + 渲染脏组件 + flush到pixmap + 重新保存背景 + 渲染 overlay
                        let mut win = window.lock().unwrap();
                        win.render.restore_background();
                        let registry = widget_registry.lock().unwrap();
                        registry.update_scroll_offsets(win.render.as_mut());
                        registry.render_dirty_widgets(win.render.as_mut());
                        win.render.flush_shapes();
                        win.render.save_background();
                        registry.render_overlays(win.render.as_mut());
                        if has_notifications {
                            registry.render_notifications(win.render.as_mut());
                        }
                        win.present();
                    } else {
                        // 无 Overlay → 增量渲染
                        let t0 = std::time::Instant::now();
                        let registry = widget_registry.lock().unwrap();
                        let mut win = window.lock().unwrap();
                        registry.update_scroll_offsets(win.render.as_mut());
                        let t1 = std::time::Instant::now();
                        registry.render_dirty_widgets(win.render.as_mut());
                        let t2 = std::time::Instant::now();
                        if has_notifications {
                            registry.render_notifications(win.render.as_mut());
                        }
                        win.present();
                        let t3 = std::time::Instant::now();
                        tracing::debug!(
                            "[PERF] incr: scroll_offset={}us draw={}us present={}us total={}us",
                            (t1 - t0).as_micros(),
                            (t2 - t1).as_micros(),
                            (t3 - t2).as_micros(),
                            (t3 - t0).as_micros()
                        );
                    }
                    
                    {
                        let mut registry = widget_registry.lock().unwrap();
                        registry.clear_dirty();
                    }
                    
                    WidgetFactory::on_dirty_update(view_id).await;
                }
            }
        }
    }

    /// 运行应用（启动事件循环的便捷方法，等同于 exec()）
    pub fn run(&'static mut self) {
        self.exec();
    }

    /// 设置起始视图名称（必须在 run() 之前调用）
    pub fn set_start_view(&mut self, ui_name: &str) {
        self.start_view_name = Some(ui_name.to_string());
    }

    /// 设置全局主题（需在 run() 之前调用）
    pub fn set_theme(&mut self, theme: crate::theme::Theme) {
        crate::theme::set_theme(theme);
    }

    /// 通过预设类型设置主题（需在 run() 之前调用）
    pub fn set_theme_type(&mut self, theme_type: crate::theme::ThemeType) {
        crate::theme::set_theme_by_type(theme_type);
    }

    /// 向事件循环发送用户自定义事件
    pub fn send_user_event(&self, user_event: UserEvent) {
        self.event_loop_proxy.as_ref().unwrap().send_event(user_event).unwrap();
    }

    /// 导航到指定名称的视图（支持在当前窗口或新窗口中打开）
    pub fn navigate_to_view(&self, ui_name: &str) {
        if let Some(sender) = Self::get_ui_sender() {
            let is_window_root = WidgetFactory::check_ui_is_window_root(ui_name);
            let _ = sender.send(UiMessage::NavigateToView {
                window_id: 0,
                ui_name: ui_name.to_string(),
                new_window: is_window_root,
            });
        }
    }

    /// 在当前窗口内原地导航到指定视图：即使目标视图根为 `Window` 也**不新建窗口**，
    /// 而是把当前窗口的内容替换为该视图（`Window` 作为透明容器仅渲染其内部主体）。
    /// 适用于「返回首页」等需要复用同一窗口的场景。
    pub fn navigate_to_view_in_place(&self, ui_name: &str) {
        if let Some(sender) = Self::get_ui_sender() {
            let _ = sender.send(UiMessage::NavigateToView {
                window_id: 0,
                ui_name: ui_name.to_string(),
                new_window: false,
            });
        }
    }

    /// 请求对当前（第一个）窗口执行一次**全量**重绘。
    ///
    /// 语义：投递 `RenderRequest`，渲染前 `render.clear()` 抹掉整帧像素，再 `render_tree` 递归
    /// 重建**所有**组件后 `present` 整帧提交。因整帧被清空重建，故**无需**任何组件处于脏态。
    ///
    /// 典型用法：在视图 `on_render` 中通过 `update_canvas_by_ui_name` 向 `Canvas` 填充
    /// 自定义绘制图元后，由于原地导航路径的 `on_render` 在 `present()` 之后才被调用，
    /// 新图元不会立刻出现在已提交的首帧上；调用本方法投递一次 `RenderRequest` 触发
    /// 下一次全量渲染，从而把 `Canvas` 图元可靠刷到屏幕。该重绘不会再次回调 `on_render`，
    /// 因此不会形成绘制循环。
    ///
    /// ⚠ 与 [`Canvas`](crate::component::widget::canvas::Canvas) 脏矩形的契约：全量路径会 `clear()`
    /// 整帧，若此时画布 `damage_rects` 非空，其 `render` 会把绘制裁剪收窄到脏区、**裁剪区外像素不再被
    /// 重画**，于是整帧清空后脏区之外将呈现空白。故凡走本方法（全量）刷新某画布前，必须先对其
    /// [`clear_damage_rects`](crate::component::widget::canvas::Canvas::clear_damage_rects)
    /// （或经 `WidgetFactory::clear_canvas_damage_rects`）复位为整画布绘制。
    pub fn request_redraw(&self) {
        if let Some(sender) = Self::get_ui_sender() {
            if let Some(window_id) = Self::get_current_window_id() {
                let _ = sender.send(UiMessage::RenderRequest(window_id));
            }
        }
    }

    /// 请求一次**增量（脏区）**重绘：不清空 pixmap，仅重绘脏组件并按脏区局部提交。
    ///
    /// 与 [`Application::request_redraw`]（全量：`render.clear()` 抹掉整帧后重建）相对，
    /// 本方法投递 `RenderDirtyRequest` 走 `render_dirty_window` 的增量分支——沿用上一帧像素、
    /// 只重绘被 `mark_dirty` 标记的组件。适用于内容局部变化、仅需刷新被标脏组件的场景，
    /// 相比全量重绘可省去未变化组件的重建开销。
    ///
    /// 语义澄清——“脏”分两级，互不等同：
    /// 1. **组件级** `dirty_widgets`：决定增量路径**重画哪些 widget**。未标脏的 widget 直接沿用
    ///    上一帧像素（不重画）。`update_all_canvases` 等会把目标画布标脏。
    /// 2. **画布级** `Canvas::damage_rects`：在被标脏的画布**内部**再把绘制裁剪收窄到脏子区，
    ///    脏子区外的画布像素同样沿用上一帧。配合 `truncate_shapes` 逐图元剔除跳过脏区外的图元。
    ///
    /// 使用契约：
    /// - 增量路径**不会**先 `clear` 整帧，故被重画的 widget 必须自行覆盖其脏区像素——
    ///   **无背景的透明组件（如 Label）在增量重绘下会与上一帧叠印成乱码**，此类场景应改用全量。
    /// - 若本次改动使画布需**整体**复原（如尺寸变化、清除选区），应在画布上
    ///   [`clear_damage_rects`](crate::component::widget::canvas::Canvas::clear_damage_rects)
    ///   复位为整画布脏，再走本方法；或直接改用 [`Application::request_redraw`] 全量兜底。
    pub fn request_redraw_dirty(&self) {
        if let Some(sender) = Self::get_ui_sender() {
            if let Some(window_id) = Self::get_current_window_id() {
                let _ = sender.send(UiMessage::RenderDirtyRequest(window_id));
            }
        }
    }

    /// 局部更新当前窗口视图中的某个插槽区域（不刷新 header/左侧等其它区域）。
    ///
    /// - `slot`：目标插槽名，对应 .ui 中某组件（推荐 ScrollView）的 `id` 属性。
    /// - `content`：替换插槽内容的新 UI 片段（作为该组件的子节点）。
    pub fn update_region(&self, slot: &str, content: &str) {
        if let Some(sender) = Self::get_ui_sender() {
            let _ = sender.send(UiMessage::UpdateRegion {
                window_id: 0,
                slot: slot.to_string(),
                content: content.to_string(),
            });
        }
    }

    /// 局部更新：使用已注册视图 `ui_name` 的 UI 内容替换指定插槽。
    /// 便于把每个区域的片段写成一个 .ui 文件，按名引用。
    pub fn update_region_from_view(&self, slot: &str, ui_name: &str) {
        if let Some(view) = WidgetFactory::create_view(ui_name) {
            let content = view.get_ui_content().to_string();
            self.update_region(slot, &content);
        } else {
            tracing::debug!("update_region_from_view: view '{}' not registered", ui_name);
        }
    }

    /// 获取当前第一个窗口的 ID（通常用于单窗口场景）
    pub fn get_current_window_id() -> Option<u64> {
        let windows = Self::get_instance().windows.try_read().ok()?;
        windows.keys().next().copied()
    }

    /// 获取当前窗口所绑定视图的**逻辑尺寸** `(宽, 高)`。
    ///
    /// 经由 `窗口 → view_id → ViewInfo.window_width/height` 解析，只反映**当前活跃视图**，
    /// 不受导航后残留在 `VIEW_REGISTRY` 里的旧 view 尺寸污染。用 `try_read`（非阻塞）读取窗口表，
    /// 若正被导航/重排的写锁占用则返回 `None`——调用方据此跳过本次检测即可，不会死锁。
    ///
    /// 用途见 [`WidgetFactory::view_window_size`]：固定尺寸画布的应用在 `on_update` 里比对它与上次
    /// 快照，即可在窗口 resize（最大化/拖拽）导致整树重建清空画布后，精准触发一次重绘、消除白屏。
    pub fn get_current_view_size() -> Option<(f32, f32)> {
        let windows = Self::get_instance().windows.try_read().ok()?;
        let view_id = windows.values().next()?.lock().unwrap().view_id;
        drop(windows);
        view_id.and_then(WidgetFactory::view_window_size)
    }

    /// 根据视图 ID 查找对应的窗口 ID
    pub fn get_window_id_by_view_id(view_id: ViewId) -> Option<u64> {
        let windows = Self::get_instance().windows.try_read().ok()?;
        for (window_id, window) in windows.iter() {
            if window.lock().unwrap().view_id == Some(view_id) {
                return Some(*window_id);
            }
        }
        None
    }

    /// 获取所有窗口 ID 的列表
    pub fn get_all_window_ids() -> Vec<u64> {
        match Self::get_instance().windows.try_read() {
            Ok(windows) => windows.keys().copied().collect(),
            Err(_) => Vec::new(),
        }
    }

    /// 获取当前拥有键盘焦点的窗口 ID
    pub fn get_focused_window_id() -> Option<u64> {
        let windows = Self::get_instance().windows.try_read().ok()?;
        for (window_id, window) in windows.iter() {
            let win = window.lock().unwrap();
            if win.winit_window.has_focus() {
                return Some(*window_id);
            }
        }
        None
    }

    /// 显示全局通知（在当前窗口的 overlay 层弹出自动消失的提示框）
    /// 
    /// # 参数
    /// - `title`: 通知标题
    /// - `message`: 通知内容
    /// - `message_type`: 消息类型 (Info/Warning/Error/Success)
    /// - `duration_ms`: 自动关闭延迟（毫秒），默认 3000
    ///
    /// # 示例
    /// ```ignore
    /// App::notification("提示", "操作成功", MessageType::Success, 3000);
    /// ```
    pub fn notification(title: &str, message: &str, message_type: crate::component::widget::common::MessageType, duration_ms: u64) {
        if let Some(sender) = Self::get_ui_sender() {
            let _ = sender.send(UiMessage::ShowNotification {
                title: title.to_string(),
                message: message.to_string(),
                message_type,
                duration_ms,
            });
        }
    }

    /// 异步处理窗口大小变化事件：重新计算布局并重建 Widget 树
    async fn handle_window_resize(windows: &WindowMap, window_id: u64, logical_width: f32, logical_height: f32, scale_factor: f32) {
        let view_id = {
            let windows_read = windows.read().await;
            match windows_read.get(&window_id) {
                Some(window) => window.lock().unwrap().view_id,
                None => return,
            }
        };
        let Some(view_id) = view_id else { return };

        let new_width = logical_width as u32;
        let new_height = logical_height as u32;

        // 尺寸/DPI 必须写入全局 VIEW_REGISTRY（见 update_view_window_size 注释）：
        // 原先经 get_view_registry() 拿到的一次性克隆里赋值，build_widgets_for_view_sync
        // 随后仍会从全局读到旧宽度并把 widget_registry.window_width 覆盖回旧值，
        // 导致最大化后滚动条“外挂”位置停在旧窗口右边缘（视觉上落在中间区域）。
        let Some((old_width, old_height, components)) =
            WidgetFactory::update_view_window_size(view_id, new_width, new_height, scale_factor) else { return };

        // 窗口大小未实际变化时，跳过重建，避免 TabControl 等内部状态丢失导致布局抖动
        let size_changed = (old_width as f32 - new_width as f32).abs() > 0.5
            || (old_height as f32 - new_height as f32).abs() > 0.5;
        if !size_changed {
            return;
        }

        let new_layouts = huiyu_gui_ui::tree::locate::locate_with_size(
            &components, logical_width as u32, logical_height as u32
        );

        WidgetFactory::build_widgets_for_view_sync(view_id, &components, &new_layouts);

        {
            let windows_read = windows.read().await;
            if let Some(window) = windows_read.get(&window_id) {
                let mut win = window.lock().unwrap();
                win.draw();
            }
        }

        // resize 走的是全量重建 + win.draw()，绕过了 render_dirty_window，因而不会触发
        // on_dirty_update → View::on_update。依赖「on_update 里检测画布尺寸变化再重绘」契约的
        // 自渲染组件（Canvas/Chart/Surface 等，如 ECG 画布）会因 build_widgets_for_view_sync 清空
        // 重建后 shapes 一直空白，直到下次交互把某组件标脏才被动复原。这里在全量 draw 后主动补一次
        // on_dirty_update，让视图按新尺寸走 on_update → repaint；on_update 内部比对 painted_w/h，
        // 仅在尺寸真正变化时重绘，无额外开销、无重绘循环。
        WidgetFactory::on_dirty_update(view_id).await;
    }

    /// 组装 @keydown/@keyup 携带的按键名：统一「修饰键前缀 + 基础键」组合编码，
    /// 前缀顺序 Ctrl+Shift+Alt+（如 "Ctrl+c"、"Shift+ArrowLeft"、"Ctrl+Alt+Delete"）。
    /// 无修饰键时返回纯键名（功能键固定名/字符本身），与旧行为一致；
    /// 带修饰键时字符取归一基础键（字母小写，符号原样取 to_text 结果）。
    /// 仅用于事件通道；组件编辑命令通道（handle_key_event/handle_char_input）仍走原名。
    fn combo_key_label(key: &Key, mods: KeyMods) -> Option<String> {
        let mut prefix = String::new();
        if mods.ctrl { prefix.push_str("Ctrl+"); }
        if mods.shift { prefix.push_str("Shift+"); }
        if mods.alt { prefix.push_str("Alt+"); }
        let base: Option<String> = if let Some(n) = named_key_to_name(key) {
            Some(n.to_string())
        } else if let Some(f) = function_key_number(key) {
            // F1–F12 功能键：与 DOM keydown.key 语义对齐（to_text 对功能键返回空）
            Some(format!("F{f}"))
        } else if let Some(t) = key.to_text().and_then(|t| t.chars().find(|c| !c.is_control())) {
            // 常规可打印字符（Ctrl/Shift 组合下 logical_key 仍为 Character）
            Some(t.to_lowercase().next().unwrap_or(t).to_string())
        } else if let Key::Unidentified(NativeKey::Windows(vk)) = key {
            // AltGr(Ctrl+Alt) 会把字母/数字吞成 Unidentified，但 Windows VK 码仍在
            // NativeKey::Windows(vk)，据此还原基础键名，使 Ctrl+Alt+<字母/数字> 组合也能拼出 combo。
            Self::base_from_windows_vk(*vk as u64)
        } else {
            None
        };
        let base = base?;
        Some(if prefix.is_empty() { base } else { format!("{prefix}{base}") })
    }

    /// 由 Windows 虚拟键码还原基础键名（覆盖 A–Z 与 0–9，其余返回 None）。
    /// 专用于 AltGr(Ctrl+Alt) 下 `logical_key` 退化为 Unidentified 时的组合键兑底还原。
    fn base_from_windows_vk(raw: u64) -> Option<String> {
        let ch = match raw {
            0x30..=0x39 => (b'0' + (raw - 0x30) as u8) as char,
            0x41..=0x5A => (b'a' + (raw - 0x41) as u8) as char,
            _ => return None,
        };
        Some(ch.to_string())
    }

    /// 异步处理内部事件（鼠标点击/释放/移动、键盘输入、滚轮等）
    async fn handle_inner_event(windows: &WindowMap, window_id: u64, event: InnerEvent) {
        match event {
            InnerEvent::MousePressedEvent(_, mouse, pos) => {
                let mut widget_events: Vec<Event> = Vec::new();
                {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);
                    
                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };
                        
                        if let Some(view_id) = view_id {
                            if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                let mut registry = widget_registry.lock().unwrap();
                                {
                                    let mut win = window.lock().unwrap();
                                    // 右键不进左键交互链（不展开下拉/不聚焦/不按压按钮），
                                    // 仅对命中组件派发 @contextmenu（value="x,y" 窗口坐标）
                                    widget_events = if mouse == Mouse::Right {
                                        registry.handle_context_menu(pos.x, pos.y)
                                    } else {
                                        registry.handle_mouse_click(pos.x, pos.y, win.render.as_mut())
                                    };
                                }
                                // 失焦触发的 Blur/Change 事件需驱动表单自动校验
                                registry.run_form_validation(&mut widget_events);
                            }
                        }
                        
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
                
                if !widget_events.is_empty() {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);

                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };

                        if let Some(view_id) = view_id {
                            let view_registry = WidgetFactory::get_view_registry();
                            for widget_event in widget_events {
                                view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                            }
                        }
                    }

                    // 回调可能修改了组件状态（如 show_popup/show_dialog），需要再次渲染
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            InnerEvent::MouseReleaseEvent(_, _mouse, pos) => {
                let windows_read = windows.read().await;
                let window = windows_read.get(&window_id).cloned();
                drop(windows_read);
                
                if let Some(window) = window {
                    let view_id = {
                        let win = window.lock().unwrap();
                        win.view_id
                    };
                    
                    let mut widget_events = Vec::new();
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            {
                                let mut win = window.lock().unwrap();
                                widget_events = registry.handle_mouse_release(pos.x, pos.y, win.render.as_mut());
                            }
                        }
                        
                        WidgetFactory::sync_bindings_to_view(view_id).await;
                        
                        if !widget_events.is_empty() {
                            let view_registry = WidgetFactory::get_view_registry();
                            for widget_event in widget_events {
                                view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                            }
                        }
                    }
                    
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            InnerEvent::MouseMoveEvent(_, pos) => {
                let windows_read = windows.read().await;
                let window = windows_read.get(&window_id).cloned();
                drop(windows_read);

                if let Some(window) = window {
                    let view_id = {
                        let win = window.lock().unwrap();
                        win.view_id
                    };

                    let mut drag_events: Vec<crate::event::event::Event> = Vec::new();
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            // 合并为单次锁：同时处理 drag 和 move，避免双重锁开销
                            let mut registry = widget_registry.lock().unwrap();
                            let is_dragging = {
                                let mut win = window.lock().unwrap();
                                let (dragging, evs) = registry.handle_mouse_drag(pos.x, pos.y, win.render.as_mut());
                                drag_events = evs;
                                dragging
                            };
                            // 拖拽滚动期间跳过 handle_mouse_move（无需更新 hover 状态）
                            if !is_dragging {
                                registry.handle_mouse_move(pos.x, pos.y);
                            }
                            drop(registry);
                        }
                    }

                    // 渲染不做时间节流：render_dirty_window 内部本就按脏标记短路，
                    // 无变化时零开销返回；节流反而会在高频事件期间跳过渲染造成丢帧。
                    Self::render_dirty_window(windows, window_id).await;

                    // 派发拖拽期间产生的事件（如 Slider 拖动实时 @input）
                    if !drag_events.is_empty() {
                        if let Some(view_id) = view_id {
                            let view_registry = WidgetFactory::get_view_registry();
                            for widget_event in drag_events {
                                view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                            }
                        }
                    }
                }
            }
            InnerEvent::KeyPressEvent(_, key, mods) => {
                // 功能键分发修正：winit 的 Key::to_text() 对 Enter 返回 "\r"、对 Delete/
                // 方向键/Home/End 返回 None，与组件层约定的 "Enter"/"ArrowLeft" 等名称永不匹配，
                // 导致回车（多行换行）及全部导航键此前被静默丢弃。故先把 NamedKey 显式映射为
                // 名称字符串走 handle_key_event；其余按键（含空格）再用 to_text 取可打印字符走
                // handle_char_input。
                //
                // Ctrl 组合键（c/v/x/a/z 等）作为命令而非文本：编码成 "Ctrl+x" 形式的名称下发，
                // 且不进入字符插入分支，避免把 'c' 当正文敲入。
                let ctrl_cmd: Option<String> = if mods.ctrl && !mods.alt {
                    match &key {
                        Key::Character(s) => {
                            s.chars().next().map(|c| format!("Ctrl+{}", c.to_ascii_lowercase()))
                        }
                        _ => None,
                    }
                } else {
                    None
                };
                let named = named_key_to_name(&key);
                let input_chars: Vec<char> = if named.is_some() || ctrl_cmd.is_some() {
                    Vec::new()
                } else {
                    key.to_text()
                        .map(|t| t.chars().filter(|c| !c.is_control()).collect())
                        .unwrap_or_default()
                };

                // @keydown 携带的按键名：统一组合编码（无修饰键为纯键名，行为与旧版一致；
                // 含 Ctrl/Shift/Alt 时按 "Ctrl+Shift+Alt+键" 前缀，键名匹配见 View handler）
                let key_label: Option<String> = Self::combo_key_label(&key, mods);

                // 功能键（F1–F12）无编辑行为但仍需进入派发块（仅发 @keydown）
                let is_fn_key = function_key_number(&key).is_some();

                if named.is_some() || ctrl_cmd.is_some() || !input_chars.is_empty() || is_fn_key || key_label.is_some() {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);

                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };

                        let mut widget_events = Vec::new();
                        if let Some(view_id) = view_id {
                            if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                let mut registry = widget_registry.lock().unwrap();
                                if let Some(name) = named {
                                    widget_events = registry.handle_key_event(name, mods);
                                } else if let Some(cmd) = &ctrl_cmd {
                                    widget_events = registry.handle_key_event(cmd, mods);
                                } else {
                                    for c in input_chars {
                                        let mut events = registry.handle_char_input(c);
                                        widget_events.append(&mut events);
                                    }
                                }
                                // 处理 Select filterable 模式下的 overlay 重注册
                                registry.process_overlay_reregister();
                                // 向聚焦的文本输入组件追加派发 @keydown（与上面的编辑处理独立，
                                // 一次按键只派发一次，不改变文本内容）
                                if let Some(kl) = &key_label {
                                    let mut kd = registry.dispatch_key_down(kl);
                                    widget_events.append(&mut kd);
                                    // 应用内全局快捷键：与是否聚焦无关，向声明 @globalkeydown 的组件
                                    // 及编程式命中的组合派发（回调内部自行 match 关心的键）。
                                    let mut gk = registry.dispatch_global_key(kl, EventType::GlobalKeyDown);
                                    widget_events.append(&mut gk);
                                }
                                // 键入产生的 Change 事件需驱动表单自动校验
                                registry.run_form_validation(&mut widget_events);
                            }

                            WidgetFactory::sync_bindings_to_view(view_id).await;
                        }

                        Self::render_dirty_window(windows, window_id).await;

                        if !widget_events.is_empty() {
                            if let Some(view_id) = view_id {
                                let view_registry = WidgetFactory::get_view_registry();
                                for widget_event in widget_events {
                                    view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                                }
                            }
                        }
                    }
                }
            }
            InnerEvent::KeyReleaseEvent(_, key, mods) => {
                // 松键：向当前聚焦的文本输入组件派发 @keyup。
                // 按键名与 @keydown 同构的组合编码（含 Ctrl/Shift/Alt 前缀）。
                let key_label: Option<String> = Self::combo_key_label(&key, mods);
                if let Some(key_name) = key_label {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);

                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };

                        let mut widget_events = Vec::new();
                        if let Some(view_id) = view_id {
                            if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                let mut registry = widget_registry.lock().unwrap();
                                widget_events = registry.dispatch_key_up(&key_name);
                                // 应用内全局松键：向声明 @globalkeyup 的组件派发（与聚焦无关）。
                                let mut gk = registry.dispatch_global_key(&key_name, EventType::GlobalKeyUp);
                                widget_events.append(&mut gk);
                            }
                            WidgetFactory::sync_bindings_to_view(view_id).await;
                        }

                        if !widget_events.is_empty() {
                            if let Some(view_id) = view_id {
                                let view_registry = WidgetFactory::get_view_registry();
                                for widget_event in widget_events {
                                    view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                                }
                            }
                        }
                    }
                }
            }
            InnerEvent::MouseWheelEvent(_, x, y, delta_x, delta_y) => {
                let windows_read = windows.read().await;
                let window = windows_read.get(&window_id).cloned();
                drop(windows_read);

                if let Some(window) = window {
                    let view_id = {
                        let win = window.lock().unwrap();
                        win.view_id
                    };

                    let mut widget_events = Vec::new();
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            widget_events = registry.handle_mouse_wheel(x, y, delta_x, delta_y);
                        }
                    }

                    Self::render_dirty_window(windows, window_id).await;

                    // 派发滚动等滚轮产生的语义事件（@scroll 等），与点击/双击同经回调分发
                    if !widget_events.is_empty() {
                        if let Some(view_id) = view_id {
                            let view_registry = WidgetFactory::get_view_registry();
                            for widget_event in widget_events {
                                view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                            }
                        }
                    }
                }
            }
            InnerEvent::MouseDbClickEvent(_, _mouse, pos) => {
                let windows_read = windows.read().await;
                let window = windows_read.get(&window_id).cloned();
                drop(windows_read);

                if let Some(window) = window {
                    let view_id = {
                        let win = window.lock().unwrap();
                        win.view_id
                    };

                    let mut widget_events = Vec::new();
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let mut registry = widget_registry.lock().unwrap();
                            widget_events = registry.handle_mouse_dbclick(pos.x, pos.y);
                        }
                    }

                    Self::render_dirty_window(windows, window_id).await;

                    if !widget_events.is_empty() {
                        if let Some(view_id) = view_id {
                            let view_registry = WidgetFactory::get_view_registry();
                            for widget_event in widget_events {
                                view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                            }
                        }
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
            }
            _ => {}
        }
    }

    /// 加载起始视图：解析 UI 布局、注册视图、解析多窗口定义
    fn load_ui(&mut self) {
        if let Some(ui_name) = self.start_view_name.take() {
            debug!("Attempting to create view '{}'", ui_name);
            if let Some(view) = WidgetFactory::create_view(&ui_name) {
                debug!("View '{}' created successfully, ui_name: {}", ui_name, view.get_ui_name());
                let ui_content = view.get_ui_content();
                let ui_name = view.get_ui_name().to_string();
                let (components, was_cached) = crate::ui::parse_cache::parse_layout_cached(&ui_name, ui_content);
                if was_cached {
                    debug!("load_ui: cache hit for '{}'", ui_name);
                }
                
                if components.is_empty() || components[0].tag != "Window" {
                    panic!("start_view root must be Window tag, but found: {}", 
                        if components.is_empty() { "empty" } else { &components[0].tag });
                }
                
                let multi_result = huiyu_gui_ui::tree::locate::locate_multi_window(&components);
                
                debug!("Registering view from box...");
                let view_id = self.runtime.block_on(WidgetFactory::register_view_from_box(view));
                self.main_view_id = Some(view_id);
                debug!("Loading UI from View '{}' with {} windows, view_id: {}", ui_name, multi_result.windows.len(), view_id);
                self.window_definitions = multi_result.windows;

                // sync_list_data_to_cache 暂时禁用（可能导致阻塞），改用 build_widgets_for_view_sync 中的 view_ref 直接读取方案
                // self.runtime.block_on(WidgetFactory::sync_list_data_to_cache(view_id));

                crate::ui::hot_reload::start_hot_reload();
                // 热重载注册迁移至 resumed()：此处 view 尚未绑定窗口，真正在屏幕上渲染的是
                // resumed 为窗口另建、共享同一模型的视图。在其上注册 reload_view 才会重建实际存活的组件树。
            } else {
                panic!("View '{}' not found. Make sure it's registered with #[view_impl] macro.", ui_name);
            }
        } else {
            panic!("start_view is required. Call app.set_start_view() before running the application.");
        }
    }
}

/// 用户自定义事件类型，用于从外部线程向 winit 事件循环注入事件
#[derive(Debug)]
pub enum UserEvent {
    /// 用户输入事件（携带输入内容字符串）
    UserInput(String),
    /// 关闭窗口事件（携带目标窗口 ID）
    CloseWindow(u64),
}

/// ApplicationHandler trait 实现：处理 winit 事件循环的各类回调
impl ApplicationHandler<UserEvent> for Application {
    /// 事件循环恢复回调：加载 UI 并创建初始窗口
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        
        if self.main_view_id.is_none() {
            self.load_ui();
        }
        
        if self.window_definitions.is_empty() {
            debug!("No window definitions, skipping window creation");
            return;
        }
        
        let main_view_ref = if let Some(view_id) = self.main_view_id {
            WidgetFactory::get_view_ref(view_id)
        } else {
            None
        };
        
        let window_defs = std::mem::take(&mut self.window_definitions);

        // 清理启动路径产生的孤儿视图：load_ui 的 register_view_from_box 已建一棵完整 Widget 树
        // （main_view_id），但它并非任何窗口实际渲染的视图——下面为每个 window_def 另建、共享同一模型
        // view_ref 的新视图并绑定窗口。孤儿树若滞留全局注册表，会污染按 id 遍历「全部视图」的画布查找
        // API（update_all_canvases / read_canvas_by_id）：HashMap 随机序下 resize 重绘契约可能读到孤儿那棵
        // 从未随窗口 resize 的旧尺寸画布而漏判重绘，导致窗口最大化后其 Canvas 被清空 shapes 后无人补画、持续空白。
        // main_view_ref 已把模型以 Arc 克隆取出并将共享给各窗口视图，故此处可安全仅丢弃孤儿的组件树本身（不触发 on_destroy）。
        if let Some(orphan_view_id) = self.main_view_id {
            WidgetFactory::remove_orphan_view(orphan_view_id);
        }

        let mut first_window_view_id: Option<ViewId> = None;
        for window_def in window_defs {
            let view_id = if let Some(ref vr) = main_view_ref {
                self.runtime.block_on(
                    WidgetFactory::register_view_with_components_and_view_ref(
                        window_def.config.title.clone(),
                        window_def.config.title.clone(),
                        window_def.components.clone(),
                        window_def.layouts.clone(),
                        Some(vr.clone())
                    )
                )
            } else {
                self.runtime.block_on(
                    WidgetFactory::register_view_with_components(
                        window_def.config.title.clone(),
                        window_def.config.title.clone(),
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
            
            if window_def.config.always_on_top {
                window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnTop);
            }
            
            if window_def.config.maximized {
                window_attrs = window_attrs.with_maximized(true);
            }
            
            if window_def.config.fullscreen {
                if let Some(monitor) = event_loop.primary_monitor() {
                    window_attrs = window_attrs.with_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(monitor))));
                }
            }
            
            window_attrs = window_attrs.with_active(window_def.config.focused);

            let win = event_loop.create_window(window_attrs).unwrap();
            let arc_win = Arc::new(win);
            arc_win.set_ime_allowed(true);
            let ctx = softbuffer::Context::new(arc_win.clone()).unwrap();
            
            let window_attr = WindowAttr::from_window_config(&window_def.config);
            
            let scale_factor = arc_win.scale_factor() as f32;
            let physical_size = arc_win.inner_size();
            let physical_width = physical_size.width;
            let physical_height = physical_size.height;

            let win = Window {
                winit_window: arc_win.clone(),
                surface: Surface::new(&ctx, arc_win.clone()).unwrap(),
                window_attr,
                scale_factor,
                render: {
                    let mut r = Box::new(TinySkiaRender::new(physical_width, physical_height));
                    r.set_scale_factor(scale_factor);
                    r
                },
                view_id: Some(view_id),
                needs_full_redraw: true,
                needs_full_present: false,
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
            
            let components = WidgetFactory::get_view_components(view_id);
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
            
            if let Some(sender) = &self.ui_sender {
                let _ = sender.send(UiMessage::RenderRequest(window_id));
            }
            
            self.runtime.block_on(async {
                if let Some(vr) = WidgetFactory::get_view_ref(view_id) {
                    let mut v = vr.lock().await;
                    v.on_render().await;
                }
                
                WidgetFactory::set_first_render_done(view_id);
            });
            
            self.runtime.block_on(async {
                let mut windows = self.windows.write().await;
                windows.insert(window_id, win);
            });
        }

        // 为首个窗口视图注册热重载：编辑 .ui 时 reload_view 重建的应是屏幕上实际存活的组件树，
        // 而非 load_ui 那棵已被清理的孤儿视图（两者共享同一模型，但只有窗口视图会真正渲染）。
        if let Some(vid) = first_window_view_id {
            self.runtime.block_on(crate::ui::hot_reload::register_view_for_hot_reload(vid));
        }
    }

    /// 用户自定义事件回调：处理从外部线程注入的事件
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::UserInput(input) => {
                if let Some(sender) = &self.ui_sender {
                    let _ = sender.send(UiMessage::UserInput(input));
                }
            }
            UserEvent::CloseWindow(window_id) => {
                if let Some(sender) = &self.ui_sender {
                    let _ = sender.send(UiMessage::CloseWindow(window_id));
                }
            }
        }
    }

    /// 窗口事件回调：处理窗口关闭、重绘、缩放、鼠标、键盘、输入法等事件
    fn window_event(&mut self, event_loop: &ActiveEventLoop, window_id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                warn!("The close button was pressed; stopping");
                let window_id: u64 = window_id.into();
                self.runtime.block_on(async {
                    let view_id = {
                        let windows = self.windows.read().await;
                        windows.get(&window_id).and_then(|w| w.lock().unwrap().view_id)
                    };
                    
                    if let Some(vid) = view_id {
                        WidgetFactory::on_view_leave(vid).await;
                    }
                    
                    let mut windows = self.windows.write().await;
                    windows.remove(&window_id);
                });
                if self.runtime.block_on(async {
                    let windows = self.windows.read().await;
                    windows.is_empty()
                }) {
                    event_loop.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                let window_id: u64 = window_id.into();
                self.runtime.block_on(async {
                    let windows = self.windows.read().await;
                    if let Some(window) = windows.get(&window_id) {
                        let mut win = window.lock().unwrap();
                        // 仅在首次创建/resize/DPI 变化等需要全量重绘时走昂贵的 draw() 路径；
                        // 拖动移动（尺寸未变）只需把已渲染画面整幅重新上传（轻量 present），
                        // 其余 OS 自发重绘请求走增量脏渲染，无变化时直接返回，避免每帧全量重建导致卡顿
                        if win.needs_full_redraw {
                            win.draw();
                        } else if win.needs_full_present {
                            win.republish_existing();
                        } else {
                            drop(win);
                            drop(windows);
                            let _ = Self::render_dirty_window(&self.windows, window_id).await;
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
                // （clear + 重绘整树 + 全幅 present），可靠复原画面。与初始显示修复同源。
                if !occluded {
                    let wid: u64 = window_id.into();
                    let windows = self.windows.blocking_read();
                    if let Some(window) = windows.get(&wid) {
                        let mut win = window.lock().unwrap();
                        win.needs_full_redraw = true;
                        win.winit_window.request_redraw();
                    }
                }
            }
            WindowEvent::Focused(focused) => {
                // Windows 补充路径：winit 0.30 的 Windows 后端不发送 WindowEvent::Occluded
                // （该事件仅 macOS / Linux-X11 / iOS / Web 产生），故上面 Occluded(false) 的全量重绘
                // 在 Windows 上永不触发。最小化 → 任务栏恢复时 OS 已丢弃窗口屏幕面，而 softbuffer 仍
                // 报 age()==1，增量 present 只做局部上传 → 恢复后大面积黑屏（仅少数脏组件被重绘）。
                // 恢复显示必然伴随重新获得焦点（WM_SETFOCUS），故在获得焦点时强制一次全量 draw()，
                // 与 Occluded(false) 同源，补齐 Windows 缺失的通知。焦点变化为用户级低频动作，全量重绘开销可接受。
                if focused {
                    let wid: u64 = window_id.into();
                    let windows = self.windows.blocking_read();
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
                let windows = self.windows.blocking_read();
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
                let windows = self.windows.blocking_read();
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
                    let windows = self.windows.blocking_read();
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
                
                self.runtime.block_on(Self::handle_window_resize(&self.windows, wid, logical_width, logical_height, scale_factor));
            }
            WindowEvent::ScaleFactorChanged { scale_factor, inner_size_writer: _ } => {
                let wid: u64 = window_id.into();
                tracing::debug!("=== Scale factor changed to {} for window {} ===", scale_factor, wid);
                
                let new_scale = scale_factor as f32;
                
                self.runtime.block_on(async {
                    let windows = self.windows.read().await;
                    if let Some(window) = windows.get(&wid) {
                        let (view_id, old_scale) = {
                            let win = window.lock().unwrap();
                            (win.view_id, win.scale_factor)
                        };
                        
                        // 不再调整窗口物理尺寸，因为 winit 会自动处理
                        // 只需要重新计算布局（逻辑像素不变）和更新 scale_factor
                        
                        if let Some(view_id) = view_id {
                            tracing::debug!("Processing scale factor change for view {}", view_id);
                            
                            // 获取逻辑尺寸（scale factor变化后逻辑尺寸不变）
                            let (logical_width, logical_height) = {
                                let win = window.lock().unwrap();
                                let logical_size = win.winit_window.inner_size().to_logical::<f32>(win.winit_window.scale_factor());
                                (logical_size.width as u32, logical_size.height as u32)
                            };
                            
                            // 尺寸/DPI 写入全局注册表（与 resize 同源，避免写入一次性克隆
                            // 导致 build_widgets_for_view_sync 读到陈旧宽高）
                            tracing::debug!("Updating view scale from {} to {}", old_scale, new_scale);
                            let components = match WidgetFactory::update_view_window_size(
                                view_id, logical_width, logical_height, new_scale) {
                                Some((_, _, components)) => components,
                                None => {
                                    tracing::warn!("View {} not found in registry", view_id);
                                    return;
                                }
                            };
                            
                            // 更新窗口的 scale_factor
                            {
                                let windows = self.windows.read().await;
                                if let Some(window) = windows.get(&wid) {
                                    let mut win = window.lock().unwrap();
                                    win.scale_factor = new_scale;
                                    win.render.set_scale_factor(new_scale);
                                }
                            }
                            
                            tracing::debug!("Recalculating layout with scale {} for logical {}x{}", new_scale, logical_width, logical_height);
                            let new_layouts = huiyu_gui_ui::tree::locate::locate_with_size(
                                &components, logical_width, logical_height
                            );
                            
                            tracing::debug!("Rebuilding widgets with new layout");
                            WidgetFactory::build_widgets_for_view_sync(view_id, &components, &new_layouts);
                            
                            {
                                let windows = self.windows.read().await;
                                if let Some(window) = windows.get(&wid) {
                                    let mut win = window.lock().unwrap();
                                    win.draw();
                                    tracing::debug!("Window redrawn with new scale factor");
                                }
                            }

                            // 与 Resized 路径同理：DPI 变化后的全量重建 + win.draw() 绕过了
                            // render_dirty_window，不会触发 on_update。补一次 on_dirty_update，让依赖
                            // 「检测尺寸变化再重绘」契约的自渲染组件（Canvas/Chart/Surface 等）按新尺寸 repaint。
                            WidgetFactory::on_dirty_update(view_id).await;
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
                let scale_factor = self.read_scale_factor(wid);
                let logical_x = position.x as f32 / scale_factor;
                let logical_y = position.y as f32 / scale_factor;
                let pos = Pos::new(logical_x, logical_y);
                self.last_mouse_pos = Some(pos.clone());
                if let Some(sender) = &self.ui_sender {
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
                let pos = self.last_mouse_pos.clone().unwrap_or(Pos::new(0.0, 0.0));
                if let Some(sender) = &self.ui_sender {
                    match state {
                        ElementState::Pressed => {
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MousePressedEvent(window_id.into(), mouse, pos.clone())));
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseClickEvent(window_id.into(), mouse, pos.clone())));
                            let now = time_util::get_current_time_millis();
                            if let Some(last) = self.last_mouse_time {
                                if now - last < 300 {
                                    let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseDbClickEvent(window_id.into(), mouse, pos)));
                                }
                            }
                            self.last_mouse_time = Some(now);
                        }
                        ElementState::Released => {
                            let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::MouseReleaseEvent(window_id.into(), mouse, pos)));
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
                        self.current_modifiers.ctrl = pressed;
                    }
                    Key::Named(NamedKey::Shift) => {
                        self.current_modifiers.shift = pressed;
                    }
                    Key::Named(NamedKey::Alt) => {
                        self.current_modifiers.alt = pressed;
                    }
                    // macOS Command(Meta) 视作 Ctrl
                    Key::Named(NamedKey::Meta) => {
                        self.current_modifiers.ctrl = pressed;
                    }
                    _ => {}
                }
                if pressed {
                    if let Some(sender) = &self.ui_sender {
                        // 采集修饰键快照，随按键事件下发供快捷键判定
                        let mods = self.current_modifiers;
                        let _ = sender.send(UiMessage::InnerEvent(window_id.into(), InnerEvent::KeyPressEvent(window_id.into(), event.logical_key, mods)));
                    }
                } else {
                    // 松键：下发 KeyReleaseEvent 供聚焦输入组件派发 @keyup（携带修饰键快照，
                    // 与 @keydown 对称支持 Ctrl/Shift/Alt 组合键判定）
                    if let Some(sender) = &self.ui_sender {
                        let mods = self.current_modifiers;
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
                let scale_factor = self.read_scale_factor(wid);
                let (delta_x, delta_y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (x * 90.0, y * 90.0),
                    MouseScrollDelta::PixelDelta(pos) => (pos.x as f32 / scale_factor, pos.y as f32 / scale_factor),
                };
                let pos = self.last_mouse_pos.clone().unwrap_or(Pos::new(0.0, 0.0));
                if let Some(sender) = &self.ui_sender {
                    let _ = sender.send(UiMessage::InnerEvent(wid, InnerEvent::MouseWheelEvent(wid, pos.x, pos.y, delta_x, delta_y)));
                }
            }
            WindowEvent::Ime(ime_event) => {
                match ime_event {
                    Ime::Commit(text) => {
                        let window_id: u64 = window_id.into();
                        let windows = self.windows.blocking_read();
                        if let Some(window) = windows.get(&window_id) {
                            let view_id = {
                                let win = window.lock().unwrap();
                                win.view_id
                            };
                            let mut widget_events = Vec::new();
                            if let Some(view_id) = view_id {
                                if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                    let mut registry = widget_registry.lock().unwrap();
                                    widget_events = registry.handle_ime_commit(&text);
                                }
                            }
                            drop(windows);
                            if let Some(view_id) = view_id {
                                self.runtime.block_on(WidgetFactory::sync_bindings_to_view(view_id));
                            }
                            self.runtime.block_on(Self::render_dirty_window(&self.windows, window_id));
                            
                            if !widget_events.is_empty() {
                                if let Some(view_id) = view_id {
                                    let view_registry = WidgetFactory::get_view_registry();
                                    for widget_event in widget_events {
                                        self.runtime.block_on(async {
                                            view_registry.lock().await.trigger_event_with_callback(view_id, widget_event).await;
                                        });
                                    }
                                }
                            }
                        }
                    }
                    Ime::Preedit(text, _cursor) => {
                        let window_id: u64 = window_id.into();
                        let windows = self.windows.blocking_read();
                        if let Some(window) = windows.get(&window_id) {
                            {
                                let win = window.lock().unwrap();
                                if let Some(view_id) = win.view_id {
                                    if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                        let mut registry = widget_registry.lock().unwrap();
                                        registry.handle_ime_preedit(if text.is_empty() { None } else { Some(text.clone()) });
                                    }
                                }
                            }
                            drop(windows);
                            self.runtime.block_on(Self::render_dirty_window(&self.windows, window_id));
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// 空闲等待回调：处理动态创建窗口的请求
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let pending_view_ids: Vec<u64> = {
            let mut pending = self.pending_create_windows.lock().unwrap();
            pending.drain(..).collect()
        };
        
        for view_id in pending_view_ids {
            tracing::debug!("Creating window for view_id={}", view_id);
            if let Some(components) = WidgetFactory::get_view_components(view_id) {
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
                    
                    if window_config.always_on_top {
                        window_attrs = window_attrs.with_window_level(WindowLevel::AlwaysOnTop);
                    }
                    
                    if window_config.maximized {
                        window_attrs = window_attrs.with_maximized(true);
                    }
                    
                    if window_config.fullscreen {
                        if let Some(monitor) = event_loop.primary_monitor() {
                            window_attrs = window_attrs.with_fullscreen(Some(winit::window::Fullscreen::Borderless(Some(monitor))));
                        }
                    }
                    
                    window_attrs = window_attrs.with_active(window_config.focused);
                    
                    let win = event_loop.create_window(window_attrs).unwrap();
                    let arc_win = Arc::new(win);
                    arc_win.set_ime_allowed(true);
                    let ctx = softbuffer::Context::new(arc_win.clone()).unwrap();
                    
                    let window_attr = WindowAttr::from_window_config(&window_config);
                    
                    let scale_factor = arc_win.scale_factor() as f32;
                    let physical_size = arc_win.inner_size();
                    let physical_width = physical_size.width;
                    let physical_height = physical_size.height;
                    
                    let win = Window {
                        winit_window: arc_win.clone(),
                        surface: Surface::new(&ctx, arc_win.clone()).unwrap(),
                        window_attr,
                        scale_factor,
                        render: {
                            let mut r = Box::new(TinySkiaRender::new(physical_width, physical_height));
                            r.set_scale_factor(scale_factor);
                            r
                        },
                        view_id: Some(view_id),
                        needs_full_redraw: true,
                        needs_full_present: false,
                    };
                    
                    let window_id: u64 = arc_win.id().into();
                    let win = Arc::new(std::sync::Mutex::new(win));
                    
                    self.runtime.block_on(async {
                        let mut windows = self.windows.write().await;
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
                            let components = WidgetFactory::get_view_components(vid);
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
                    
                    if let Some(sender) = &self.ui_sender {
                        let _ = sender.send(UiMessage::RenderRequest(window_id));
                    }
                    
                    self.runtime.block_on(async {
                        if let Some(vr) = WidgetFactory::get_view_ref(view_id) {
                            let mut v = vr.lock().await;
                            v.on_render().await;
                        }
                        
                        WidgetFactory::set_first_render_done(view_id);
                    });
                }
            }
        }
    }

    /// 应用退出回调：清理所有视图和窗口资源
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        warn!("Application exiting, calling on_destroy for all views");
        self.runtime.block_on(async {
            let view_ids: Vec<ViewId> = {
                let windows = self.windows.read().await;
                windows.values()
                    .filter_map(|w| w.lock().unwrap().view_id)
                    .collect()
            };
            
            for view_id in view_ids {
                WidgetFactory::unregister_view(view_id).await;
            }
            
            let mut windows = self.windows.write().await;
            windows.clear();
        });
    }
}
