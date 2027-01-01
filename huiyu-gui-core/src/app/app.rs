
//! 应用程序核心模块
//! 
//! 实现了 GUI 应用的主入口和事件循环，基于 winit 的事件驱动架构。
//! 负责窗口创建与管理、事件分发、UI 消息处理、渲染调度等核心功能。
//! 
//! 核心结构：
//! - `Application`：应用单例，管理全局状态（窗口集合、运行时、主题等）
//! - `UserEvent`：用户自定义事件类型，用于跨线程通信
//! 
//! 使用方式：通过 `Application::new()` 获取单例实例，调用 `set_start_view()` 设置起始视图后，
//! 交由平台 backend 成员启动事件循环：桌面 `huiyu-gui-platform-desktop::run()`、
//! Android `huiyu-gui-platform-android::run(app)`、Web `huiyu-gui-platform-web::start()`。
//! 本模块只保留平台无关的应用状态与异步处理逻辑（事件循环接缝已移出）。

#![allow(static_mut_refs)]
use crate::common::global::Mouse;
use crate::event::{Event, EventType, InnerEvent, KeyMods, Pos, Shortcut, ShortcutKey, UiMessage};
use crate::ui::{ViewId, WidgetFactory};
use crate::window::window::Window;
use huiyu_gui_graphics::render::StreamSurface;
use huiyu_gui_ui::tree::locate::WindowDefinition;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Once};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize};
// Web(wasm32)：把本模块（mpsc 通道 / WindowMap RwLock）的 `tokio::` 路径
// 重定向到 `tokio_with_wasm`，其 sync 原语在单线程 LocalSet 上工作。
// 原生目标下该行不编译，`tokio::` 仍指向真实 tokio，桌面行为零变化。
#[cfg(target_arch = "wasm32")]
use tokio_with_wasm as tokio;
use tokio::sync::{mpsc, RwLock};
use tracing::warn;
use winit::event_loop::EventLoopProxy;
use winit::keyboard::{Key, NamedKey, NativeKey};

static mut APP: Option<Application> = None;
static INIT: Once = Once::new();

/// 窗口映射表类型：窗口 ID → 窗口实例的线程安全引用
pub type WindowMap = Arc<RwLock<HashMap<u64, Arc<std::sync::Mutex<Window>>>>>;
/// UI 消息发送端，用于向事件循环发送 UI 消息
pub type UiSender = mpsc::UnboundedSender<UiMessage>;
/// UI 消息接收端，用于从事件通道接收 UI 消息
pub type UiReceiver = mpsc::UnboundedReceiver<UiMessage>;

/// 将 winit 功能键（NamedKey）映射为 [`ShortcutKey`] 枚举。
///
/// 组件的 `handle_key_event` 依赖 "Enter"/"Backspace"/"ArrowLeft" 等固定名称，而
/// `Key::to_text()` 对这些功能键返回控制字符（Enter→"\r"、Backspace→"\x08"）或 None
/// （方向键/Delete/Home/End），无法用于名称匹配，故需显式映射。
/// 注意：Space 不在此列——它应作为普通字符经 `to_text()`（返回 " "）走 `handle_char_input`；
/// 组合键里它会被归一成 `ShortcutKey::Space`。
fn named_shortcut_key(key: &Key) -> Option<ShortcutKey> {
    if let Key::Named(named) = key {
        let k = match named {
            NamedKey::Enter => ShortcutKey::Enter,
            NamedKey::Backspace => ShortcutKey::Backspace,
            NamedKey::Delete => ShortcutKey::Delete,
            NamedKey::ArrowLeft => ShortcutKey::ArrowLeft,
            NamedKey::ArrowRight => ShortcutKey::ArrowRight,
            NamedKey::ArrowUp => ShortcutKey::ArrowUp,
            NamedKey::ArrowDown => ShortcutKey::ArrowDown,
            NamedKey::Home => ShortcutKey::Home,
            NamedKey::End => ShortcutKey::End,
            NamedKey::Tab => ShortcutKey::Tab,
            NamedKey::Escape => ShortcutKey::Escape,
            _ => return None,
        };
        return Some(k);
    }
    None
}

/// 功能键（NamedKey::F1–F24）→ 键号，其余返回 None。供 combo_key 构造 `ShortcutKey::F`
///（to_text 对功能键返回空，named_shortcut_key 仅覆盖编辑键）。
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

/// 泵侧连续 panic 计数（任意一条消息正常处理完即清零）。
static PUMP_PANIC_STREAK: AtomicUsize = AtomicUsize::new(0);
/// 连续 panic 达到该阈值即认定界面不可恢复：panic 会把当时正持着的 `std::sync::Mutex`
/// 污染成 poisoned，之后每条消息都会在同一处再崩 —— 继续跑只是刷屏，故走终态降级拆窗。
const PUMP_PANIC_SHUTDOWN: usize = 5;
/// 终态降级只生效一次的闸门（避免拆窗失败后每条消息再拆一遍）。
static PUMP_SHUTDOWN_STARTED: AtomicBool = AtomicBool::new(false);

// 本线程最近一次 panic 的现场：`(位置, 载荷, 栈)`。
// 由 [`install_panic_scene_hook`] 在 panic 钩子里写入，由 [`Application::handle_ui_message`]
// 的拦下分支读出并落成一条 tracing `error`（钩子里直接 `tracing` 不安全：panic 可能源自
// 日志器自身，会二次 panic 而 abort）。
// ⚠ 这里必须是普通注释：文档注释挂在 `thread_local!` 宏调用上不会生成任何文档（rustc 直接告警）。
thread_local! {
    static PANIC_SCENE: std::cell::RefCell<Option<(String, String, String)>> =
        const { std::cell::RefCell::new(None) };
}

/// 安装「在 panic 现场抓栈」的钩子（幂等，且链式保留原有钩子，不抢应用侧的日志器）。
///
/// 为什么要在钩子里抓：`Backtrace::force_capture()` 只有站在 panic 发生的那一刻才看得到元凶帧；
/// 等 unwind 到 `catch_unwind` 处，那段栈已经被拆掉，当时抓到的只是「谁在兜底」。
/// 而默认钩子只在 `RUST_BACKTRACE` 开启时才打栈，绝大多数现场只有一行 `panicked at …`，
/// 等于把定位成本丢给报障的人（ 要的「至少打全栈」就是这个）。
fn install_panic_scene_hook() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let location = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
                .unwrap_or_else(|| "<未知位置>".to_string());
            let message = panic_payload_text(info.payload());
            // ⚠ 钩子内不得再 panic（二次 panic 直接 abort）；`force_capture` 是 std 自带的
            // 不 panic 路径（拿不到栈时返回占位文本），故可安全调用。
            let backtrace = std::backtrace::Backtrace::force_capture().to_string();
            PANIC_SCENE.with(|slot| *slot.borrow_mut() = Some((location, message, backtrace)));
            // 链回原钩子：默认钩子的 `panicked at …` 仍照常输出（进 stderr），应用自装的钩子也不被吞。
            previous(info);
        }));
    });
}

/// panic 载荷 → 可读文本（`&str` / `String` 之外的载荷只报类型标识，不假装能打印出来）。
fn panic_payload_text(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        format!("<非字符串 panic 载荷，type_id={:?}>", payload.type_id())
    }
}

/// 在 **poll 边界**上拦住 panic 的 future 组合子（语义等同 `futures::FutureExt::catch_unwind`；
/// core 不引 `futures` 依赖，故就地留这一份最小实现）。
///
/// 只能在 poll 上拦：`async fn` 的 panic 发生在被 poll 的期间，而 `catch_unwind` 是同步边界，
/// 直接 `catch_unwind(|| fut.await)` 写不出（闭包里不能 await）。
struct CatchPanic<F: std::future::Future> {
    inner: std::pin::Pin<Box<F>>,
}

impl<F: std::future::Future> std::future::Future for CatchPanic<F> {
    /// `Some(输出)` = 正常跑完；`None` = 本次 poll 里 panic 已被拦下（内部 future 随之丢弃，不再 poll）。
    type Output = Option<F::Output>;

    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Self::Output> {
        // `Pin<Box<F>>` 自身 `Unpin`，故 `get_mut()` 无需 unsafe 投影；`F` 也不要求 `Unpin`。
        let polled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.get_mut().inner.as_mut().poll(cx)));
        match polled {
            Ok(std::task::Poll::Ready(value)) => std::task::Poll::Ready(Some(value)),
            Ok(std::task::Poll::Pending) => std::task::Poll::Pending,
            Err(payload) => {
                // panic 过的 future 处于未定义状态（可能已 drop 借用值），故当场报 `Ready(None)`
                // 把它随组合子一起丢弃，绝不重 poll。
                log_pump_panic(&payload);
                std::task::Poll::Ready(None)
            }
        }
    }
}

/// 把 panic 现场写成一条 `error`（在 catch 点调用，现场来自 [`install_panic_scene_hook`] 的钩子）。
fn log_pump_panic(payload: &Box<dyn std::any::Any + Send>) {
    // 钩子未生效（例如 panic 来自其他线程）时退化到当场从载荷取文案，栈位空。
    let (location, message, backtrace) = PANIC_SCENE
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_else(|| ("<本线程无 panic 现场>".to_string(), panic_payload_text(payload), String::new()));
    tracing::error!(
        "UI 消息泵 panic【{}】: {}\n已就地拦下，泵继续处理后续消息。panic 现场栈:\n{}",
        location,
        message,
        backtrace
    );
}

/// 应用程序核心结构体（单例模式）
///
/// 管理整个 GUI 应用的生命周期，包括：
/// - 窗口集合管理（多窗口支持）
/// - UI 消息通道（跨线程通信）
/// - 事件循环代理（用户自定义事件注入）
/// - 鼠标状态追踪（位置、时间戳）
/// - 渲染节流控制（避免过度渲染）
///
/// 除 `cached_scale_factor`（仅供 [`read_scale_factor`](Self::read_scale_factor) 内部使用）
/// 外的字段均为 `pub`：**供平台 backend 成员**（huiyu-gui-platform-desktop / -android / -web）
/// 在事件循环接缝中直接访问；第三方应用 API 请仍经本类型的公开方法交互，勿依赖字段直改。
pub struct Application {
    /// 所有已创建窗口的映射表（窗口 ID → 窗口实例）。供平台 backend 使用
    pub windows: WindowMap,
    /// UI 消息发送端，用于向事件循环异步任务发送消息。供平台 backend 使用
    pub ui_sender: Option<UiSender>,
    /// winit 事件循环代理，用于从外部线程向事件循环注入自定义事件。供平台 backend 使用
    pub event_loop_proxy: Option<Arc<EventLoopProxy<UserEvent>>>,
    /// 上次鼠标位置记录，用于鼠标事件处理。供平台 backend 使用
    pub last_mouse_pos: Option<Pos>,
    /// 上次鼠标事件时间戳（毫秒），用于双击检测。供平台 backend 使用
    pub last_mouse_time: Option<u128>,
    /// 上次左键按下位置（逻辑像素），用于双击检测的**距离门槛**：OS 语义下双击要求
    /// 两次按下既在时间窗内、又落在同一小方块内，仅判时长会把 300ms 内两次不同位置的
    /// 独立单击误判为双击。与 last_mouse_time 同步更新/失效。供平台 backend 使用
    pub last_click_pos: Option<Pos>,
    /// 当前主手指的触点 id（多指时只跟踪首个按下未抬起的手指），无触摸时为 None。供平台 backend 使用
    pub touch_id: Option<u64>,
    /// 本次触摸起点（逻辑像素），用于抬起时判定轻点（tap）与拖动。供平台 backend 使用
    pub touch_start: Option<Pos>,
    /// 触摸上一帧位置（逻辑像素），用于 Moved 阶段合成逐帧滚轮增量（拖动即滚动）。供平台 backend 使用
    pub touch_prev: Option<Pos>,
    /// 本次触摸手势已投递的 Moved 采样点数，手势起始时清零。供平台 backend 使用
    /// （Android 据此仅在手势头几个采样点必发 MouseMoveEvent，其后按需发送）
    pub touch_move_count: u32,
    /// 触摸手势方向锁（0=未判定, 1=纵向锁定, 2=横向锁定）。供触屏 backend 使用：
    /// 整个手势一旦主轴越过判向死区后锁定方向（抑制手指斜拖时的双轴抖动串滚），
    /// 抬起/取消/新按下时清零。
    pub touch_axis_lock: u8,
    /// 起始视图名称，在应用启动时加载。供平台 backend 使用（backend 在启动时 take）
    pub start_view_name: Option<String>,
    /// 主视图 ID，对应起始窗口的视图标识。供平台 backend 使用
    pub main_view_id: Option<ViewId>,
    /// 窗口定义列表，从 UI 布局解析得到的多窗口配置。供平台 backend 使用
    pub window_definitions: Vec<WindowDefinition>,
    /// 待创建窗口的视图 ID 队列，用于动态窗口创建。供平台 backend 使用
    pub pending_create_windows: Arc<Mutex<Vec<u64>>>,
    /// 通知定时器是否激活。供平台 backend 使用（backend 创建驱动定时器）
    pub notification_timer_active: Arc<AtomicBool>,
    /// 动画/摄像头/光标闪烁定时器保活标志（LoadingTick，与 notification_timer_active
    /// 同源机制）。LoadingTick 处理内回写「当前是否仍活跃」；任何非 tick 消息置回
    /// true（交互/重建/数据推送都可能引入动画、聚焦输入或摄像头启动）。
    /// 目前仅 Web backend 据此在空闲时跳过 33ms 空投递（降后台噪声/耗电）；
    /// 原生 backend 仍无条件发送 LoadingTick，行为不变。
    pub loading_timer_active: Arc<AtomicBool>,
    /// 组件级拖拽是否进行中（Slider / Splitter / Canvas / 滚动条滑块 / 文本选区等
    /// 需要连续位置采样的交互）。由 core 处理 MouseMoveEvent 时按拖拽结果写入、
    /// MouseReleaseEvent 时清除；供触屏 backend 判定 Moved 是否仍需下发 MouseMoveEvent。
    /// 跨线程读写，故用原子量（与 notification_timer_active 同源做法）。
    pub pointer_drag_active: Arc<AtomicBool>,
    /// 当前拥有键盘焦点的窗口 ID（0 表示无焦点窗口）。由平台 backend 在
    /// `WindowEvent::Focused(f)` 回调中写入（获焦写自身 id、失焦写 0）。
    /// 用原子量而非「读 windows 表 + 逐个 lock 窗口查 has_focus」，是为了让
    /// [`Application::get_current_window_id`] 在**任意锁上下文**下都能零锁取值——
    /// 后者若在已持某窗口 Mutex 时被调用（如 draw/回调链里 request_redraw），
    /// 持 windows 读锁再 `window.lock().unwrap()` 会与「持窗口锁等 windows 写锁」形成 ABBA 死锁。
    /// 跨线程读写，故用原子量（与 pointer_drag_active / notification_timer_active 同源做法）。
    pub focused_window: Arc<AtomicU64>,
    /// 最近一次成功读取到的窗口 DPI 缩放比缓存。
    /// winit 主线程处理高频鼠标事件时需读取窗口 scale_factor 做物理→逻辑像素换算，
    /// 但 `windows` 是 tokio 异步 RwLock，导航/重排期间会被异步任务写锁占用，
    /// 此时 `try_read()` 返回 WouldBlock。用该缓存兜底可避免对 try_read().unwrap() 触发
    /// TryLockError panic（详见 read_scale_factor）。
    cached_scale_factor: f32,
    /// 最近一次修饰键状态快照（由 winit KeyboardInput 修饰键事件维护）。
    /// winit 0.30 的 KeyEvent 不携带 modifiers，需借此字段在按下键时读取当前 Ctrl/Shift/Alt。
    /// 供平台 backend 使用（backend 事件回调更新）
    pub current_modifiers: KeyMods,
    /// 当前聚焦文本输入的软键盘类型信号（供 Android backend 轮询弹/收键盘与切 inputType）：
    /// 0=无文本焦点 1=单行(Input) 2=多行(TextArea/RichEditor) 3=数字(Input number) 4=密码。
    /// core 在鼠标点击后扫描组件树写入（update_ime_mode），Android 主线程 about_to_wait
    /// 零锁读取跃迁——与 pointer_drag_active / focused_window 同源做法。
    pub ime_mode: Arc<AtomicU8>,
}

impl Application {
    /// 初始化应用实例，创建默认状态
    fn init() -> Self {
        Application {
            windows: Arc::new(RwLock::new(HashMap::new())),
            ui_sender: None,
            event_loop_proxy: None,
            last_mouse_pos: None,
            last_mouse_time: None,
            last_click_pos: None,
            touch_id: None,
            touch_start: None,
            touch_prev: None,
            touch_move_count: 0,
            touch_axis_lock: 0,
            start_view_name: None,
            main_view_id: None,
            window_definitions: Vec::new(),
            pending_create_windows: Arc::new(Mutex::new(Vec::new())),
            notification_timer_active: Arc::new(AtomicBool::new(false)),
            // 初值 true：启动后至少驱动一次 tick 探测，无活跃则处理内自行置回 false。
            loading_timer_active: Arc::new(AtomicBool::new(true)),
            pointer_drag_active: Arc::new(AtomicBool::new(false)),
            focused_window: Arc::new(AtomicU64::new(0)),
            ime_mode: Arc::new(AtomicU8::new(0)),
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
    pub(crate) fn get_instance() -> &'static mut Self{
        unsafe {
            APP.as_mut().unwrap()
        }
    }

    /// **零 panic** 判据：应用单例是否已 `new()` 起。headless 单测 / 无 UI 嵌入 / 采集线程
    /// 早于 `App::new()` 到达时返回 `false`，供 `Surface` / `Camera` 一类需要「有 UI 才唤醒、
    /// 无 UI 就静默」的组件路径提前判空，避免 `get_instance().unwrap()` 打死线程。
    pub fn is_up() -> bool {
        unsafe { APP.is_some() }
    }

    /// 获取窗口映射表的克隆引用
    pub fn get_windows() -> WindowMap {
        Self::get_instance().windows.clone()
    }

    /// 获取 UI 消息发送端的克隆引用。
    ///
    /// 应用尚未初始化（无 `App::new()`：单元测试、无 UI 嵌入）时返回 `None`，而不是在
    /// `get_instance()` 里解包 panic——采集线程的 `report_opened` / `report_error` 会走到
    /// 这里，无 UI 时应「静默不发通知」，不能把采集线程打死（否则流会随线程退出而中断）。
    pub fn get_ui_sender() -> Option<UiSender> {
        unsafe { APP.as_ref().and_then(|app| app.ui_sender.clone()) }
    }

    /// 安全克隆 `event_loop_proxy`。应用尚未初始化（无头单测、尚未 `new()`）时返回 `None`，
    /// 不在 [`get_instance`] 里 `unwrap` panic——供单实例 accept 等**后台线程**投递
    /// [`UserEvent::SecondaryArgs`] 等事件时「无 UI 即静默不发」，不能把后台线程打死。
    pub(crate) fn peek_event_loop_proxy() -> Option<Arc<EventLoopProxy<UserEvent>>> {
        unsafe { APP.as_ref().and_then(|app| app.event_loop_proxy.as_ref().cloned()) }
    }

    /// 读取软键盘类型信号（`ime_mode`），供 Android backend 跨线程零锁轮询。
    /// 应用未初始化时返回 0（无文本焦点）。
    pub fn get_ime_mode() -> u8 {
        unsafe { APP.as_ref().map(|app| app.ime_mode.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(0) }
    }

    /// 读取指定窗口的 DPI 缩放比，供 winit 主线程的高频鼠标事件（CursorMoved/MouseWheel）使用。
    ///
    /// `windows` 为 tokio 异步 RwLock，在导航/重排时会被异步任务写锁长时间持有（跨 `.await`），
    /// 主线程此时 `try_read()` 会得到 WouldBlock。历史实现对 `try_read().unwrap()` 直接解包，
    /// 触发 `TryLockError` panic。这里改为：能读到就刷新并返回真实值，读不到就回退到上次缓存值，
    /// 从而保证鼠标移动/滚轮事件永不 panic（缩放比在单次事件间隙基本恒定，缓存足够精确）。
    ///
    /// 供平台 backend 使用（winit 主线程高频鼠标事件回调调用）。
    pub fn read_scale_factor(&mut self, wid: u64) -> f32 {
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

    /// 高频鼠标事件**整段**合并：一次性排空队列中连续的移动/滚轮事件段，跨类型也合并。
    /// 移动只保留最新位置；滚轮累计增量、位置取最新。合并结果按「移动 → 滚轮」两段回灌，
    /// 定时器 tick 与脏渲染请求（`RenderDirtyRequest`）**不作为排序屏障**、各自折叠至多一条
    /// 排在合并输入之后；停止处遇到的真正需保序事件（点击/键盘等）保持原序落在其后，
    /// 不丢弃、不乱序。
    ///
    /// 为什么必须跨类型合并：触屏拖动（Android 合成滚轮）每个采样点会同时投递一条
    /// MouseMoveEvent 与一条 MouseWheelEvent，而鼠标滚轮/触控板同样是 move 与 wheel 交替。
    /// 旧实现只合并「连续同类型」，类型一切换就 return，于是拖动期间**完全没有合并**，
    /// 无界通道按采样率（90–240Hz）积压数百条，抬手后仍要逐条渲染，并与 winit 事件循环线程
    /// 争抢 window/registry 互斥锁，最终触发 Android 输入分发超时（“无响应”）。
    ///
    /// `pending` 非空时不排空 receiver：说明更靠前的事件尚未处理，此刻合并后置消息会打乱顺序。
    ///
    /// 供平台 backend 使用（backend 的 UI 消息循环任务调用）。
    pub fn coalesce_mouse_events(
        receiver: &mut mpsc::UnboundedReceiver<UiMessage>,
        pending: &mut std::collections::VecDeque<UiMessage>,
        msg: UiMessage,
    ) -> UiMessage {
        let mergeable = |m: &UiMessage| matches!(
            m,
            UiMessage::InnerEvent(_, InnerEvent::MouseMoveEvent(_, _))
                | UiMessage::InnerEvent(_, InnerEvent::MouseWheelEvent(_, _, _, _, _))
        );
        if !mergeable(&msg) || !pending.is_empty() {
            return msg;
        }

        // 累积器：移动位置取最新，滚轮记 (x, y, 累计 dx, 累计 dy)
        let mut move_pos: Option<Pos> = None;
        let mut wheel: Option<(f32, f32, f32, f32)> = None;
        let first_wid = match msg {
            UiMessage::InnerEvent(w, InnerEvent::MouseMoveEvent(_, pos)) => {
                move_pos = Some(pos);
                w
            }
            UiMessage::InnerEvent(w, InnerEvent::MouseWheelEvent(_, x, y, dx, dy)) => {
                wheel = Some((x, y, dx, dy));
                w
            }
            other => return other,
        };

        // 遇到跨窗口/需保序的事件即停止，保住原有的相对顺序。但周期性定时器 tick
        // （LoadingTick/NotificationTick）与输入事件没有相对顺序要求，**不作为屏障**：
        // 记录后继续排空。否则每 33ms 一发、且原生 backend 无条件投递的 LoadingTick 会把
        // 触控板滚轮的高频事件段反复截断，合并形同虚设（实测 raw:processed 仅 1.5:1、
        // 通道积压高达 300+ 条），使渲染帧远远落后于手指 → 触摸板滚动“卡”、鼠标滚轮顺滑。
        let mut stopped: Option<UiMessage> = None;
        let mut saw_loading = false;
        let mut saw_notify = false;
        // 脏渲染请求同样**不作为排序屏障**，按窗口去重后折到本段末尾（首见顺序）。
        // 为什么必须折叠：回调收尾（`app::callback_pump::run_round`）每轮都投一条
        // `RenderDirtyRequest`，它落在高频输入之间会把合并段反复截断——实测后果正是
        // 「合并形同虚设、通道积压数百条、滚动跟手变卡」。折起来既不失序（渲染的永远是
        // 处理到该处时的**当前**状态，前面的输入都已生效），又把每段的重绘次数压回一次。
        let mut dirty_redraws: Vec<u64> = Vec::new();
        while let Ok(next) = receiver.try_recv() {
            match next {
                UiMessage::InnerEvent(w, InnerEvent::MouseMoveEvent(_, pos)) if w == first_wid => {
                    move_pos = Some(pos);
                }
                UiMessage::InnerEvent(w, InnerEvent::MouseWheelEvent(_, x, y, dx, dy))
                    if w == first_wid =>
                {
                    wheel = match wheel {
                        Some((_, _, ax, ay)) => Some((x, y, ax + dx, ay + dy)),
                        None => Some((x, y, dx, dy)),
                    };
                }
                UiMessage::LoadingTick => {
                    saw_loading = true;
                }
                UiMessage::NotificationTick => {
                    saw_notify = true;
                }
                UiMessage::RenderDirtyRequest(wid) => {
                    if !dirty_redraws.contains(&wid) {
                        dirty_redraws.push(wid);
                    }
                }
                other => {
                    // 停止合并并保持原序。⚠ 新增 UiMessage 变体时**不要**顺手把它加进上面的
                    // 折叠/非屏障名单：[`UiMessage::TaskDone`]（-B 后台任务结果回投）正是
                    // 靠「落在这里 ⇒ 是排序屏障」保住语义的——每条结果都对应一次必须交付的
                    // done 回调，折叠它等于丢结果，跨过输入段重排它等于改事件时序。
                    stopped = Some(other);
                    break;
                }
            }
        }

        let mut batch: Vec<UiMessage> = Vec::with_capacity(5);
        if let Some(pos) = move_pos {
            batch.push(UiMessage::InnerEvent(
                first_wid,
                InnerEvent::MouseMoveEvent(first_wid, pos),
            ));
        }
        if let Some((x, y, dx, dy)) = wheel {
            batch.push(UiMessage::InnerEvent(
                first_wid,
                InnerEvent::MouseWheelEvent(first_wid, x, y, dx, dy),
            ));
        }
        // 定时器 tick 折叠为至多各一条，排在合并输入之后、需保序事件之前：动画/光标闪烁
        // 仍被驱动（各 tick 依墙钟自推进，丢弃中间条不影响正确性），但不再逐条占用独立循环
        // 迭代、也不再在其处截断下一轮排空。
        if saw_notify {
            batch.push(UiMessage::NotificationTick);
        }
        if saw_loading {
            batch.push(UiMessage::LoadingTick);
        }
        // 折叠的脏渲染请求排在**最后**（ ticks 之后、需保序事件之前）：此时本段合并出的输入
        // 都已处理完，这一次重绘即可覆盖它们的终态。
        for wid in dirty_redraws {
            batch.push(UiMessage::RenderDirtyRequest(wid));
        }
        if let Some(m) = stopped {
            batch.push(m);
        }

        // batch 必非空：首事件本身即可合并项，已计入 move_pos/wheel 之一
        let head = batch.remove(0);
        for m in batch.into_iter().rev() {
            pending.push_front(m);
        }
        head
    }

    /// 异步处理 UI 消息，分发到对应的处理逻辑。
    ///
    /// 供平台 backend 使用（backend 的 UI 消息循环任务调用）。
    ///
    /// 本函数是四端消息泵唯一的 panic 边界。
    /// 泵跑在 `huiyu-ui-loop` 线程上、由 `rt.block_on` 驱动，**任何**一处 panic 都会
    /// 把 `block_on` 连带打死：线程没了、进程却不退——窗口还在、标题栏还能拖、其他线程照旧
    /// 跑，但整屏不再重绘也不再响应点击（观感就是「卡住」，却没有任何崩屏提示）。更坏的是
    /// panic 会把当时正持着的 `std::sync::Mutex`（registry / `Window`）污染成 `PoisonError`，
    /// 于是现场里只剩别处 `unwrap()` 的噪声、真正的元凶被淹没。
    /// 现改成：**拦住 → 打全栈（含 panic 现场的位置）→ 泵继续跑下一条消息**；
    /// 连续 panic（阈值 `PUMP_PANIC_SHUTDOWN`）视为锁已不可恢复，走
    /// `shutdown_windows_after_panic`` 拆窗退出，
    /// 而不是留一个点不动的界面给使用者（那种「不崩屏的冻结」对排障是最坏组合）。
    pub async fn handle_ui_message(windows: &WindowMap, msg: UiMessage) {
        install_panic_scene_hook();
        if (CatchPanic { inner: Box::pin(Self::handle_ui_message_inner(windows, msg)) }).await.is_some() {
            PUMP_PANIC_STREAK.store(0, std::sync::atomic::Ordering::Relaxed);
        } else {
            let streak = PUMP_PANIC_STREAK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            if streak >= PUMP_PANIC_SHUTDOWN {
                // 兜底路径自己再过一次隔离：拆窗途中若撞上被污染的锁再 panic，不能让这条降级把线程打死。
                let _ = CatchPanic { inner: Box::pin(Self::shutdown_windows_after_panic(windows)) }.await;
            }
        }
        // 本轮收尾主动给回调任务一次 poll 窗口。
        Self::yield_to_callback_tasks().await;
        // 刷泵心跳 + 节流做一次不依赖 submit 的停摆重查 + 惰性拉起外部看门狗。
        crate::app::callback_pump::on_pump_round();
    }

    /// 泵尾让出：只在**确有回调积压**时把自己排到队尾，给 `spawn_ui` 出去的回调任务一个推进机会。
    ///
    /// 为什么要显式让出而不是继续相信「任务由泵的 await 点轮询」：Phase 2 的交替前提其实是
    /// 「泵恰好 park 在 `recv()`」。事件密集时泵几乎不 park（处理完一条立刻拿到下一条），回调
    /// 任务就得等泵自己让出——而  那个现场恰好无法排除这一维（台账取证 5 自陈的疑点）。
    /// 加上本行后，「已入队却不被跑」不再需要靠推理排除。
    ///
    /// **为什么让出不止一次**（`advice §6.1`）：一次 `yield_now` 只给回调任务**一个 poll 窗口**，
    /// 而同一拍里齐发的多条定时器回调（`Timer(10)` + `Timer(1000)`）在视图队列里排成一串——
    /// 跑完一条就回到泵，于是「这一拍跑 1 轮、下一拍空 1 轮」交替，被空掉的正是视频上屏那轮
    /// （台账实测：6061 拍里 `1 轮:5682 / 2 轮:189 / 0 轮:189`，189 个双拍**全部**含 `on_tick`）。
    /// 坑在**名额**而不在回调耗时（`on_tick` p50=1.86ms），所以优化回调体无效，必须放开每拍的
    /// 让出配额。现改成「有积压就继续让，直到排空或撞上配额」：
    /// - 配额 [`PUMP_YIELD_ROUNDS`](crate::app::callback_pump::PUMP_YIELD_ROUNDS) 有界，防「回调自灌
    ///   积压」把泵钉死在这一拍；
    /// - `HYGUI_CB_YIELD_ROUNDS` 可调档，`0` 退回旧行为（对照取证）；
    /// - 每轮先查积压，排空即回，故**常态仍是零额外成本**；`yield_now` 不睡，Runtime 手上没有
    ///   别的可跑就立刻回来，不给帧节拍加延迟。
    ///
    /// wasm 侧泵与回调本就在同一条宏任务队列上、无此问题（且 `yield_now` 走 `setTimeout(0)`，
    /// 多让一轮就是把浏览器定时器钳位请进泵循环），故整个函数在 wasm 上为空（`#[cfg]` 剔除）。
    async fn yield_to_callback_tasks() {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let limit = crate::app::callback_pump::pump_yield_rounds();
            let mut done = 0usize;
            while crate::app::callback_pump::should_yield(done, crate::app::callback_pump::has_backlog(), limit) {
                tokio::task::yield_now().await;
                done += 1;
            }
        }
    }

    /// 泵侧连续 panic 的**终态降级**：拆掉全部窗口。
    ///
    /// 走的是既有 OS 侧销毁链（`UserEvent::DestroyWindow` → 主线程 drop `winit::Window` →
    /// 末窗 `event_loop.exit()`），故本函数自己**基本不碰锁**：只取一次 `try_read` 的窗口 id 快照
    /// 再发事件，不会在「锁已被 panic 污染」的现场里二次 panic。幂等：只生效一次。
    async fn shutdown_windows_after_panic(windows: &WindowMap) {
        if PUMP_SHUTDOWN_STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let ids = Self::get_all_window_ids();
        tracing::error!(
            "UI 消息泵连续 {PUMP_PANIC_SHUTDOWN} 次 panic，界面已不可恢复：关闭全部窗口（{} 个）退出。\n\
             请按上面的现场栈修复框架/业务缺陷，不要当「闪退」重试。",
            ids.len()
        );
        for window_id in ids {
            Self::destroy_window(windows, window_id).await;
        }
    }

    /// UI 消息的逐条分发主体（被 [`handle_ui_message`](Self::handle_ui_message) 的 panic 边界包住）。
    async fn handle_ui_message_inner(windows: &WindowMap, msg: UiMessage) {
        // UI 泵单轮打点（`perf|pump.lag`；单轮超阈另有 warn 级 `perf|pump.stall`，默认可见）。
        // 句柄活到本函数末尾，故回调/渲染被 await 拖住的时长全部计入——「回调是否拖住了泵」
        // 这一问的直接读数。故意插在 `match msg` 之前：`kind_name` 需要 msg 尚未被 move。
        let _round = crate::common::perf::pump_round(msg.kind_name());
        // 动画定时器保活（Web 空闲门控，见 loading_timer_active）：任何非 tick 源消息都可能
        // 引入新动画/聚焦输入/摄像头启动，统一置回活跃；tick 消息自身不置（否则永不停止）。
        // 仅影响 Web 的发送侧门控，原生 backend 无条件发 LoadingTick 不受该标志影响。
        if !matches!(msg, UiMessage::LoadingTick | UiMessage::NotificationTick) {
            Self::get_instance()
                .loading_timer_active
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        match msg {
            UiMessage::InnerEvent(window_id, event) => {
                Self::handle_inner_event(windows, window_id, event).await;
            }
            UiMessage::RenderRequest(window_id) => {
                // 惰性构建常驻层：首次有真实窗口尺寸时按当前大小创建 RailView（已建则幂等早退）。
                // 与 `render_dirty_window` 同一条让路口径（`advice 10.10`）：整帧请求也不 park 在
                // 窗口表/窗口锁上，拿不到就登记一次补投（`full=true`），不把泵拖进主线程那一帧。
                let head = match windows.try_read() {
                    Ok(windows_read) => match windows_read.get(&window_id) {
                        Some(window) => match window.try_lock() {
                            Ok(win) => {
                                let (w, h) = win.get_size();
                                Some((w, h, win.view_id))
                            }
                            Err(_) => None,
                        },
                        // 窗口已摘表（关闭中）：本条请求作废，与改前「第二个 if let 落空」同义。
                        None => return,
                    },
                    Err(_) => None,
                };
                let Some((w, h, view_id)) = head else {
                    Self::defer_window_render(window_id, true);
                    return;
                };
                // 带上 window/内容视图两维：本窗当前界面不显示常驻层时整函数早退——rail 是
                // 按 ui_name 全局去重的进程单例，让一个不显示它的窗口抢着构建，会用该窗尺寸
                // 烘死其几何（多窗串扰的一种）。`view_id` 为 `None`（尚未绑定视图）时不设门。
                WidgetFactory::ensure_persistent_layer(Some(window_id), view_id, w, h).await;
                let Ok(windows_read) = windows.try_read() else {
                    Self::defer_window_render(window_id, true);
                    return;
                };
                if let Some(window) = windows_read.get(&window_id) {
                    let mut win = if let Ok(win) = window.try_lock() { win } else {
                        Self::defer_window_render(window_id, true);
                        return;
                    };
                    win.resize_surface();
                    // 整帧 clear 重建，旧背景快照作废：先清除，避免后续 overlay 帧 restore 回陈旧画面。
                    win.render.clear_saved_background();
                    if let Some(view_id) = win.view_id {
                        let render = win.render.as_mut();
                        render.clear();
                        WidgetFactory::render_tree_for_view_sync(render, view_id);
                        // 内容层之后叠加常驻层（布局已在左侧条带，天然互不覆盖）。
                        // 门控：按「本窗 × 内容界面」查保留策略，不显示常驻层则直接跳过叠加。
                        // 此处已持本窗口锁，故必须显式传 `Some(window_id)`（不能再反查窗口表）。
                        WidgetFactory::render_persistent_tree_sync(render, Some(window_id), view_id);
                        // Overlay 合成（与 render_dirty_window 全量分支对齐）：SpeedDial 等常驻浮层的
                        // Widget::render 为空实现，本帧不合成 overlay 就会抹掉浮层且不重画，
                        // 与相邻带 overlay 的脏渲染帧交替即表现为「悬浮按钮鼠标滑动一闪一闪」。
                        // 先 flush 再 save：避免快照到 clear 后纯色底引发整页黑屏。
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let registry = widget_registry.lock().unwrap();
                            // 整页末尾统一合成徽标标记：rail 无裁剪整带重绘会盖掉溢出标记，
                            // 在 flush/save/overlay 之前补画，令其压回内容与 rail 之上并入背景快照。
                            registry.render_badge_marks(render);
                            if registry.has_overlay() {
                                render.flush_shapes();
                                registry.save_background_smart(render);
                                registry.render_overlays(render);
                            }
                            if registry.has_notifications() {
                                registry.render_notifications(render);
                            }
                        }
                    }
                    win.present();
                }
            }
            UiMessage::RenderDirtyRequest(window_id) => {
                Self::render_dirty_window(windows, window_id).await;
            }
            // 运行期「性能档」：写入目标窗口的渲染分辨率缩放比，随后复用既有
            // RenderRequest 全量重绘路径生效（其内部 resize_surface 按新比例封顶缓冲尺寸
            // 并整树重画 + present）。非法值直接忽略——0/负值会得到 0 尺寸缓冲，>4 是超采样、
            // 软路径下会把主线程拖死。`window_id == 0` 与既有约定一致：落到第一个窗口。
            UiMessage::SetRenderScale(window_id, scale) => {
                if !(scale > 0.0 && scale <= 4.0) {
                    warn!("忽略非法 render_scale {scale}（合法区间 (0, 4]）");
                    return;
                }
                let target = if window_id == 0 {
                    windows.read().await.keys().next().copied()
                } else {
                    Some(window_id)
                };
                let Some(target) = target else { return };
                let applied = {
                    let windows_read = windows.read().await;
                    if let Some(window) = windows_read.get(&target) {
                        let mut win = window.lock().unwrap();
                        if (win.render_scale - scale).abs() > f32::EPSILON {
                            win.render_scale = scale;
                            win.needs_full_redraw = true;
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                };
                if applied {
                    // 让 OS 也排一次重绘，与既有 set_visible 后的补帧路径保持一致（桌面有效）。
                    // ⚠ 仅主线程可调：本函数跑在 UI 消息循环线程，mac 上 `request_redraw()` 会
                    // `dispatch_sync` 回主线程，而此处正持该窗口 Mutex——主线程在 window_event 里
                    // 等同一把锁即 ABBA 死锁（铁律）。非主线程直接跳过：紧随其后的 RenderRequest
                    // 会走完整重绘 + present，不依赖这次 OS 侧提示。
                    if crate::window::window::is_main_thread()
                        && let Some(window) = windows.read().await.get(&target) {
                            window.lock().unwrap().winit_window.request_redraw();
                        }
                    // 复用全量重绘路径；async fn 自递归必须装箱（否则 future 尺寸无穷）。
                    // 走 `_inner`：本就在 panic 边界内，绕外层再包一层只会把一次 panic 记成两次。
                    Box::pin(Self::handle_ui_message_inner(windows, UiMessage::RenderRequest(target))).await;
                }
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

                // 摄像头帧上屏驱动：窗循环外全局执行一次（多窗共持 painted_seq，
                // 放入窗循环会重复消耗新帧序号）；命中的曲面已在内部标脏。
                let camera_painted =
                    crate::component::widget::camera::Camera::tick_paint_all();
                // 本帧定时器活跃探测（回写 loading_timer_active，供 Web 空闲门控）：
                // 摄像头有新帧 / 存在聚焦输入 / 存在动画组件任一即为活跃。
                // 额外并入「有摄像头实例仍在等就绪」：open 改异步受理后，授权弹窗期间既无帧
                // 也无动画，不保活则 Web 侧定时器会先停发 tick，授权通过后没人驱动首帧上屏。
                let mut timer_active = camera_painted
                    || crate::component::widget::camera::Camera::has_active();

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

                    if let Some(view_id) = view_id
                        && let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            // 光标闪烁独立于动画组件：只要存在聚焦的输入控件就驱动，
                            // 且其状态变化必须触发一次重绘，否则光标不会闪烁。
                            let (has_loading, anim_events, cursor_changed, tickable_changed) = {
                                let mut registry = widget_registry.lock().unwrap();
                                let has_focus = registry.has_focused_input();
                                let cursor_changed = if has_focus {
                                    registry.tick_cursor_blink()
                                } else {
                                    false
                                };
                                // 快速检查：无动画组件时跳过动画遍历，避免 30fps 空转
                                let has_anim = registry.has_animation_widgets();
                                // 通道：自报需要逐帧驱动的组件（如波纹类自绘件）同样需保活节拍。
                                let has_tickable = registry.has_tickable_widgets();
                                if has_focus || has_anim || has_tickable {
                                    timer_active = true;
                                }
                                let (hl, ev) = if !has_anim {
                                    (false, Vec::new())
                                } else {
                                    let (hl, ev) = registry.tick_loading_widgets();
                                    (hl, ev)
                                };
                                let tickable_changed = if has_tickable {
                                    registry.tick_tickable_widgets()
                                } else {
                                    false
                                };
                                (hl, ev, cursor_changed, tickable_changed)
                            };
                            let grid_rebake = widget_registry.lock().unwrap().sync_grid_cells();
                            if !grid_rebake.is_empty() { WidgetFactory::expand_grid_content(view_id, &grid_rebake); }
                            if has_loading || cursor_changed || tickable_changed || camera_painted {
                                Self::render_dirty_window(windows, window_id).await;
                            }
                            // 处理 FrameAnimation 的 onTriggered 事件
                            if !anim_events.is_empty() {
                                for anim_event in anim_events {
                                    WidgetFactory::dispatch_event(view_id, anim_event).await;
                                }
                                // 回调可能更新了模型字段（如 frame_count）并经 apply_attr_bindings
                                // 写回内部 Label，需再重绘一次把最新文本呈现出来。
                                Self::render_dirty_window(windows, window_id).await;
                            }
                        }
                }
                // 回写定时器保活标志：Web 侧据此在空闲时停发 LoadingTick（任何真实 UI
                // 消息会重新置位）；原生侧不读该标志，行为不变。
                Application::get_instance().loading_timer_active.store(timer_active, std::sync::atomic::Ordering::Relaxed);
            }
            UiMessage::ShowNotification { title, message, message_type, duration_ms, position } => {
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
                                position,
                            );
                        }
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
            }
            UiMessage::CloseRequested(window_id) => {
                // Phase 1（统一 UI 执行上下文）：改造前这段流程整条跑在 winit 主线程的
                // `block_on` 里（`WindowEvent::CloseRequested` / `UserEvent::CloseWindow` 两处），
                // 于是用户的 `on_leave` 回调既停住 OS 事件泵、又跑在**非 UI-loop 线程**上。
                // 现在 backend 只投递本消息：回调在本（泵）线程执行，OS 级销毁回投主线程。
                let view_id = {
                    let windows_read = windows.read().await;
                    windows_read.get(&window_id).and_then(|w| w.lock().unwrap().view_id)
                };
                if let Some(vid) = view_id {
                    WidgetFactory::on_view_leave(vid).await;
                }
                // 本窗若是某条模态归属的子窗，摘出归属并把结果
                // 回抛父视图（`on_modal_result`）。摘出即失效 ⇒ 父窗输入随即恢复。OS ✕ 与
                // `Application::close_window` / `close_modal_view_with_result` 三条关闭路径汇流于此，
                // 故只需这一处钩子；用户直接 ✕（未自报结果）时 value 为空串。
                let modal_link = crate::window::modal::take_by_window(view_id);
                if let Some(link) = modal_link {
                    crate::window::modal::deliver_result(&link).await;
                }
                // 「窗口真正销毁」必须回事件循环主线程：winit `Window` 的 drop（Windows
                // DestroyWindow / UIKit 主线程约束）只能在创建线程执行，末窗 `event_loop.exit()`
                // 还需 `ActiveEventLoop` 句柄——两者泵侧都拿不到。无代理（core 单测 / headless
                // 无窗口）时才退化为就地摘表，避免窗口永留表中影响后续断言。
                Self::destroy_window(windows, window_id).await;
            }
            UiMessage::ImeCommit(window_id, text) => {
                // 桌面/Android/iOS 的 `WindowEvent::Ime(Commit)`：改造前在 winit 主线程里
                // `blocking_read` + 三连 `block_on`（编辑链 → 绑定同步 → 脏渲染 → 逐个派发回调），
                // 中文打字期间 OS 泵被完全停住、回调线程也不对。现只投递字符串，全链在此执行。
                Self::ime_event_to_window(windows, window_id, Self::IME_KIND_COMMIT, &text).await;
            }
            UiMessage::ImePreedit(window_id, text) => {
                // 合成中/合成结束（`None` = 结束）。与 `ImeCommit` 同源，只把 preedit 文本交编辑链，
                // 不产 widget 事件（`ime_event_to_window` 的 `kind=1` 分支已按此实现）。
                Self::ime_event_to_window(windows, window_id, Self::IME_KIND_PREEDIT, &text.unwrap_or_default()).await;
            }
            UiMessage::HtmlEvent(msg) => {
                // Html 组件 webview 的 `@load`/`@message`/… 回传：改造前主线程 `block_on` 直接
                // `dispatch_html_event`（即在其上跑用户回调）。现由 backend 投到本消息，派发链
                // 与点击回调走同一条泵线程；webview 自身的原生操作仍由其内部的
                // `UserEvent::HtmlOp` 回投主线程（`wry::WebView` 是 `!Send`）。
                WidgetFactory::dispatch_html_event(msg.window_id, &msg.handle, msg.kind).await;
            }
            UiMessage::UserInput(input) => {
                warn!("user input: {:?}", input);
            }
            UiMessage::PasteResult(text) => {
                // 异步剪贴板读取回投（Web 端 Ctrl+V）：送达处于认领态的 TextArea
                let windows_read = windows.read().await;
                let window_keys: Vec<u64> = windows_read.keys().copied().collect();
                drop(windows_read);
                for window_id in window_keys {
                    let view_id = {
                        let windows_read = windows.read().await;
                        windows_read.get(&window_id).and_then(|w| w.lock().unwrap().view_id)
                    };
                    if let Some(view_id) = view_id
                        && let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let applied = {
                                let mut registry = widget_registry.lock().unwrap();
                                registry.handle_paste_result(text.clone())
                            };
                            if applied {
                                Self::render_dirty_window(windows, window_id).await;
                            }
                        }
                }
            }
            UiMessage::FilePicked { token, paths } => {
                // 异步文件选择回投（四端 Upload/FileDialog 组件）：按 token 送达认领组件
                let windows_read = windows.read().await;
                let window_keys: Vec<u64> = windows_read.keys().copied().collect();
                drop(windows_read);
                // 认领痕迹：跨全部窗口都没匹配到 pick_token 在途组件时告警——回投链路与
                // 发起侧的 token 对不上（如回投时组件树已被导航重建），发起组件会永久卡在
                // 途态被幂等守卫挡住再次点击（安卓「选完图没回显、再点没反应」的候选断点）。
                let mut any_claimed = false;
                for window_id in window_keys {
                    let view_id = {
                        let windows_read = windows.read().await;
                        windows_read.get(&window_id).and_then(|w| w.lock().unwrap().view_id)
                    };
                    if let Some(view_id) = view_id
                        && let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            let (applied, picked_events) = {
                                let mut registry = widget_registry.lock().unwrap();
                                registry.handle_file_picked(token, paths.clone())
                            };
                            if applied {
                                any_claimed = true;
                                Self::render_dirty_window(windows, window_id).await;
                            }
                            // FileDialog 认领后派发 @confirm(全路径)/@close（Upload 认领不产事件，表为空）。
                            if !picked_events.is_empty() {
                                for picked_event in picked_events {
                                    WidgetFactory::dispatch_event(view_id, picked_event).await;
                                }
                            }
                        }
                }
                if !any_claimed {
                    tracing::warn!("FilePicked token={token} 无任何组件认领（在途标记未被清除，组件幂等守卫可能挡住后续点击）");
                }
            }
            UiMessage::ImeText { kind, text } => {
                // Android 软键盘文本回投（壳 Java IME 代理经 JNI 发来）：把 commit/preedit/
                // 退格/回车汇入与桌面 Ime::Commit、KeyPressEvent 相同的编辑链。
                Self::handle_ime_text(windows, kind, &text).await;
            }
            UiMessage::NavigateToView { window_id, ui_name, new_window } => {
                // 「Window 根 → 另开一个顶层窗口」这一步先交给平台后端：Web 没有系统多窗口，
                // 其注入的 [`WindowOps`](crate::platform::WindowOps) 会改为**另开一个浏览器标签页**
                // 承载该视图并返回 `true`，此时当前页面内容原地不动（新标签页是一个全新实例，
                // 不共享本页内存态）。桌面/Android/iOS 未注入该槽 → 恒 `false`，继续走下面原有的
                // `CreateWindowForView` 建窗路径（行为与改造前完全一致）。
                if new_window && crate::platform::open_view_window(&ui_name) {
                    // Web 把新窗接管成**新浏览器标签页**，两页不共享内存
                    // ⇒ 无父窗可拦截。消费掉模态意图并去重告警，不让 pending 残留到下一次导航。
                    crate::window::modal::note_in_place_modal(&ui_name, None);
                    tracing::debug!("navigate_to_view: '{ui_name}' 已由平台窗口后端接管（不建系统窗口）");
                    return;
                }
                // HYGUI_PERF 门控：导航全链耗时（原地导航含整视图重建 + 布局重排 + 首帧渲染提交）。
                let t_nav = crate::common::perf::enabled()
                    .then(crate::common::time_compat::Instant::now);
                let actual_window_id = if window_id == 0 {
                    // `window_id == 0` 语义是「由发起回调的当前窗口承接原地替换」。多窗口并存
                    // （Window 根视图按规则各自开新窗）时，固定取 `keys().next()` 会把导航打到
                    // 首个窗口而非用户正在交互的窗口，故优先「当前活跃窗口」（焦点优先）。
                    if let Some(id) = Self::get_current_window_id() { Some(id) } else {
                        let windows_read = windows.read().await;
                        windows_read.keys().next().copied()
                    }
                } else {
                    Some(window_id)
                };
                
                if let Some(actual_window_id) = actual_window_id {
                    let current_view_id = {
                        let windows_read = windows.read().await;
                        windows_read.get(&actual_window_id).and_then(|w| w.lock().unwrap().view_id)
                    };
                    
                    if let Some(current_view_id) = current_view_id {
                        // P0-3：原地切换视图前先向旧视图中仍处于按下/拖拽态的组件补发一次
                        // 收尾（@mouseup，与窗口失焦同口径），避免拖拽批次跨页残留。
                        Self::finish_dangling_gestures(actual_window_id, Some(current_view_id)).await;
                        if let Some((new_view_id, is_new_window)) = WidgetFactory::navigate_to_view(current_view_id, &ui_name, new_window).await {
                            if is_new_window {
                                // 新窗诞生即兑现模态意图——DSL
                                // `Window { modal: true, owner: "ui/xxx" }` 或 `open_modal_view` 记下的 pending。
                                // 父窗取**发起导航那一刻**的窗口（actual_window_id / current_view_id），
                                // 而不是建窗完成后的焦点窗——后者此刻已是新窗自己。
                                crate::window::modal::attach_if_modal(
                                    new_view_id,
                                    &ui_name,
                                    actual_window_id,
                                    current_view_id,
                                );
                                if let Some(sender) = Self::get_ui_sender() {
                                    let _ = sender.send(UiMessage::CreateWindowForView { view_id: new_view_id });
                                }
                            } else {
                                // 原地替换（Android 单窗口 / navigate_to_view_in_place）无「父窗」可挡：
                                // 模态声明在此忽略并去重告警一次（要模态请用页内 Dialog）。
                                crate::window::modal::note_in_place_modal(&ui_name, Some(new_view_id));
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
                                    // 门控版锚：导航后的新界面在**本窗**不保留常驻层时为空 → 内容铺满整窗、
                                    // 不让位。为空时同样**不**触发 rail 构建，避免一个不显示 rail 的窗口用
                                    // 自己的尺寸烘焙那条进程单例几何（与 resize 串扰同一治理口径）。
                                    let anchors = WidgetFactory::persistent_anchors_for(Some(actual_window_id), new_view_id);
                                    if !anchors.is_empty() {
                                        // 导航路径同样惰性确保常驻层已按真实窗口尺寸构建。
                                        WidgetFactory::ensure_persistent_layer(Some(actual_window_id), Some(new_view_id), win_w, win_h).await;
                                    }
                                    if let Some((_old_w, _old_h, mut components)) =
                                        WidgetFactory::update_view_window_size(new_view_id, win_w, win_h, win_dpi)
                                    {
                                        // 同源修复（桌面腿实测）：本路径与 resize 一样直接拿
                                        // `view_info.components` 重建，而导航而来的那份树里 `hidden: {{表达式}}`
                                        // 尚未解析回具体值 ⇒ `is_hidden_component` 判不出 ⇒ 首帧按「全可见」
                                        // 建件（现场读数：导航后立即出现 `: view=N 整树重建后仍有
                                        // 9/9 条布局绑定未解析` 告警，且 ScrollView 内 Repeater 行整块不建，
                                        // 要等紧随的 `apply_layout_bindings` 二次重建才纠正）。resize 早已在
                                        // locate 前调本函数（见 handle_inner_event 同侧注释），导航补齐同一出口。
                                        WidgetFactory::resolve_layout_bindings_for_rebuild(new_view_id, &mut components);
                                        // 有常驻层则内容按合成可用区（多带叠加）定位再平移让位，两层矩形不相交。
                                        let new_layouts = if anchors.is_empty() {
                                            huiyu_gui_ui::tree::locate::locate_with_size(&components, win_w, win_h)
                                        } else {
                                            let (dx, dy, aw, ah) =
                                                crate::ui::persistent_layer::content_area(&anchors, win_w as f32, win_h as f32);
                                            let mut l = huiyu_gui_ui::tree::locate::locate_with_size(&components, aw.max(1.0) as u32, ah.max(1.0) as u32);
                                            crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
                                            l
                                        };
                                        WidgetFactory::build_widgets_for_view_sync(new_view_id, &components, &new_layouts);
                                        // 桌面腿实测（原地导航首帧 Repeater 无行）：本分支自建一套
                                        // 全新组件后只跑 `apply_layout_bindings`，缺 `sync_view_data` 这一环
                                        // ⇒ 行数据（Select options / List / Tree / Table / **Repeater**）不回灌。
                                        // Repeater 的行不是组件自绘，而是 `expand_repeater_content` 把委托
                                        // 模板按项克隆**注入父布局 children** 后重排重建，故只有走这里的
                                        // 权威出口才会出现行；实测证据：导航后 `Creating widget: Repeater`
                                        // 恒为「1 delegate nodes」的空锚，点任意按钮（回调收尾补做三步）后
                                        // 三行才出现。必须排在上面的重建之后——本函数此刻不持任何窗口锁，
                                        // 且 `expand_repeater_content` 内部要取 VIEW_REGISTRY 读锁。
                                        WidgetFactory::sync_view_data(new_view_id).await;
                                        // 导航而来的是全新一套组件（布局属性仍为 {{}} Interpolation），
                                        // 需据模型初值写回并再重排，否则 width:{{w}} 等按默认尺寸落位。
                                        WidgetFactory::apply_layout_bindings(new_view_id).await;
                                    }
                                }

                                // 导航 fragment（`ui/settings#user`）：按业务键值直达目标 Tab 页
                                if let Some(tab_value) = crate::app::nav_context::take("__tab_active_value") {
                                    WidgetFactory::select_tab_by_value(new_view_id, &tab_value);
                                }

                                // 导航后同步常驻层高亮：把当前内容视图 ui_name 映射为 rail 上应 active 的按钮。
                                // 按窗门控：本窗不显示 rail 时不改写那条共享 rail 的高亮（否则弹层窗里的
                                // 导航会把主窗侧边栏的当前项拽走）。
                                WidgetFactory::sync_persistent_active_for(Some(actual_window_id), &ui_name);

                                {
                                    let windows_write = windows.write().await;
                                    if let Some(window) = windows_write.get(&actual_window_id) {
                                        let mut win = window.lock().unwrap();
                                        win.view_id = Some(new_view_id);
                                        // 原地导航复用同一个 OS 窗口 ⇒ 铺屏底色必须跟着新内容页的
                                        // `Window { background-color }` 走（补口）：
                                        // clear_color 只在建窗时按**启动视图**烘焙一次，不跟随则登录页（蓝底）
                                        // 原地切到主页后，根容器那块透明 padding 环仍铺登录蓝。
                                        // 根非 `Window` 的普通内容页返回 None ⇒ 保持建窗时的取值，零回归。
                                        if let Some(raw) = WidgetFactory::view_window_background_color(new_view_id) {
                                            win.apply_window_background(&raw);
                                        }
                                        win.resize_surface();
                                        // 导航后首帧同样需清除陈旧背景快照并合成 Overlay：
                                        // build 期已按 is_visible 重注册常驻浮层（如 SpeedDial），
                                        // 若不合成，切换页面后的首帧浮层缺失且无后续脏事件补画。
                                        win.render.clear_saved_background();
                                        WidgetFactory::render_tree_for_view_sync(win.render.as_mut(), new_view_id);
                                        // 内容层之后叠加常驻层（携带刚同步的 active 高亮）。
                                        WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(actual_window_id), new_view_id);
                                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(new_view_id) {
                                            let registry = widget_registry.lock().unwrap();
                                            // 整页末尾统一合成徽标标记：rail 无裁剪重绘会盖掉溢出标记，
                                            // 在 flush/save/overlay 之前补画，令其压回内容与 rail 之上。
                                            registry.render_badge_marks(win.render.as_mut());
                                            if registry.has_overlay() {
                                                win.render.flush_shapes();
                                                registry.save_background_smart(win.render.as_mut());
                                                registry.render_overlays(win.render.as_mut());
                                            }
                                        }
                                        win.present();
                                    }
                                }

                                // Html 叠加补同步：上方 L592 的 build_widgets_for_view_sync 内部虽已调
                                // sync_html_for_view(new_view_id)，但那一刻本窗口的 view_id 仍是旧视图
                                // （要到上面的写锁块才被改成 new_view_id），故 get_window_id_by_view_id
                                // 查不到绑定而早退，webview 从未创建（表现为空白）。此处于 view_id 提交、
                                // windows 写锁释放后补调一次，令 Html 组件真正叠加。新建窗口路径无此问题
                                // （insert 时 view_id 已绑定）。sync 内部只取读锁，此处无锁持有，安全。
                                WidgetFactory::sync_html_for_view(new_view_id);
                                WidgetFactory::sync_video_for_view(new_view_id);
                                
                                if let Some(vr) = WidgetFactory::get_view_ref(new_view_id) {
                                    // 归类：生命周期路径（导航后新视图的一次性 `on_render` 投递）
                                    // 继续 `lock().await`：与 `render_tree_for_view_async` 的让路版
                                    // 不同，此处没有「下一帧重投」的机制兜底，跳过即永久丢这个事件；
                                    // 而新视图的回调队列此刻必为空，等锁不会 park 泵。
                                    let mut v = vr.lock().await;
                                    v.on_render().await;
                                    WidgetFactory::set_first_render_done(new_view_id);
                                }
                            }
                        }
                    }
                }
                if let Some(t_nav) = t_nav {
                    crate::common::perf::mark(
                        "app.navigate",
                        t_nav.elapsed().as_micros(),
                        &format!("ui={},new_window={}", ui_name, new_window),
                    );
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

                    if let Some(view_id) = view_id
                        && WidgetFactory::update_region(view_id, &slot, &content) {
                            // 片段子树重建后重新推送模型数据：数据绑定字段（Select options /
                            // List / Tree / Table）与 {{}} 属性绑定，否则新组件为空壳。
                            WidgetFactory::sync_view_data(view_id).await;
                            WidgetFactory::apply_attr_bindings(view_id).await;
                            // 片段里折叠出的 `hidden`（StackLayout 绑定档 / if-else）走布局绑定通道，
                            // 须重放一次把未解析 Expression 落成显隐并重排重建；否则首帧各页同显、末页盖顶
                            // （与 SyncViewData 臂的 sync/attr/layout 三步收尾对齐）。
                            WidgetFactory::apply_layout_bindings(view_id).await;
                            // 仅重绘被标脏的插槽区域，header/左侧等不参与重绘。
                            Self::render_dirty_window(windows, actual_window_id).await;
                        }
                }
            }
            UiMessage::SyncViewData { view_id } => {
                // 显式把视图模型的行数据回推给组件：本臂跑在 UI 消息循环里，请求要经 UiMessage
                // 投递而不是在回调里直接 await，是为了不与回调持有的 `view_ref` 异步锁正面相遇
                // （见 `WidgetFactory::request_data_sync`）。
                // Phase 2 起回调改同线程并发任务，本臂被处理时该视图的回调**可能仍在途**：
                // 下面三步内部均为让路版 `try_lock`（D3），拿不到锁就跳过本次——不丢终态，因为
                // 回调任务的收尾（`app::callback_pump::run_round`）会无条件补做同一组
                // `sync_view_data` + 绑定重放 + 补投渲染。这正是「等锁」换成「下帧生效」的形态。
                WidgetFactory::sync_view_data(view_id).await;
                // 一并重放 {{}} 属性绑定与布局绑定（与回调收尾路径同三步；无布局绑定的视图在
                // apply_layout_bindings 内立即早返回，不产生整树重建）。
                WidgetFactory::apply_attr_bindings(view_id).await;
                WidgetFactory::apply_layout_bindings(view_id).await;
                // set_*_data / set_widget_attr 已把目标组件标脏（或置 needs_full_render），紧随其后
                // 的脏区渲染即上屏。视图未挂窗口（常驻层视图、导航后的残留视图）时只同步数据不渲染。
                // 定位窗口用 `windows.read().await` 而非 `get_window_id_by_view_id`（try_read 版）：
                // 后者碰上新建窗口/导航正持写锁会静默返回 None、把本次刷新整次丢弃；本臂就跑在
                // UI 循环内，等一把读锁不会与自身构成环。锁序 windows → window 与 UpdateRegion 臂同源。
                let window_id = {
                    let mut found: Option<u64> = None;
                    let windows_read = windows.read().await;
                    for (id, win) in windows_read.iter() {
                        if win.lock().unwrap().view_id == Some(view_id) {
                            found = Some(*id);
                            break;
                        }
                    }
                    found
                };
                if let Some(window_id) = window_id {
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            UiMessage::SyncViewDataFields { view_id, fields } => {
                // 高频档的增量出口：与上面全量臂同走 UI 消息循环（避开回调持有的视图锁），
                // 但只回推点名字段（sync_view_data_for → SyncPlan::Only）。空字段集直接跳过，
                // **不**退化成全量——高频路径宁可少刷一次，也不能把逐字符输入变成整表重烘。
                if !fields.is_empty() {
                    WidgetFactory::sync_view_data_for(view_id, &fields).await;
                    WidgetFactory::apply_attr_bindings(view_id).await;
                    WidgetFactory::apply_layout_bindings(view_id).await;
                    let window_id = {
                        let mut found: Option<u64> = None;
                        let windows_read = windows.read().await;
                        for (id, win) in windows_read.iter() {
                            if win.lock().unwrap().view_id == Some(view_id) {
                                found = Some(*id);
                                break;
                            }
                        }
                        found
                    };
                    if let Some(window_id) = window_id {
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
            }
            UiMessage::TaskDone { view_id, widget_id, handler, token, skip_data_sync } => {
                // -B 后台任务结果回投：本臂只做「交回该视图的回调 FIFO」，收尾三步
                // （数据回灌 / 绑定重放 / 补投渲染）由回调事务自己完成
                // （`app::callback_pump::run_round`），因此这里**不**再补一次 sync/render——
                // 在此重复就等于对同一视图做两遍全量回灌，正是 G1 之前滚动帧率砍半的形态。
                // 为什么不在后台线程直接 await 视图锁：`View` 非 `Send`，`&mut Box<dyn View>`
                // 只能来自 UI 线程的 guard。判据与代价见 `app::background_task` 模块头。
                crate::app::background_task::dispatch(view_id, widget_id, handler, token, skip_data_sync, false).await;
            }
            UiMessage::TaskCancelled { view_id, widget_id, handler, token, skip_data_sync } => {
                // 取消回投：与 TaskDone 同一条派发链，只把事件类型换成 TaskCancelled。
                // 为什么还要派发（而不是取消时直接丢掉）：done handler 是业务唯一知道「这条活儿
                // 结束了」的地方，不回投就只能等超时。载荷已在取消时丢弃，`Task::take` 返回
                // `TaskOutcome::Cancelled`，不会去碰结果表。
                crate::app::background_task::dispatch(view_id, widget_id, handler, token, skip_data_sync, true).await;
            }
            UiMessage::LoaderLoaded { view_id, loader_id, source, nodes, error } => {
                // 装载结果回投：**挂载一律在这里回到主线程**。后台段只读字节 + 解析 DSL，
                // 改组件树 / 重排 / 建件必须由 UI 线程做（`build_widgets_for_view_sync` 会 try_lock
                // 视图的 `view_ref` 做运行期回注，非 UI 线程既拿不到 guard、也不该碰）。
                // 与 TaskDone 臂同一条铁律：本臂不做数据回灌与收尾三步——`apply_loader_loaded`
                // 内部已走「重排 + 整树重建」，回调（若有）也由它直投，这里只补一次脏渲染请求。
                // 返回值区分「真挂上了」与「不期待/同源/失败」：后者连一帧都不该多请。
                let mounted = WidgetFactory::apply_loader_loaded(view_id, loader_id, source, nodes, error).await;
                if !mounted {
                    return;
                }
                // 反查窗口用 `windows.read().await` 而非 try_read 版（口径同 SyncViewData 臂：
                // 后者碰上新建窗口/导航正持写锁会静默返回 None、把这次刷新整次丢弃）。锁序
                // windows → window 与 UpdateRegion / SyncViewData 同源。
                let window_id = {
                    let mut found: Option<u64> = None;
                    let windows_read = windows.read().await;
                    for (id, win) in windows_read.iter() {
                        if win.lock().unwrap().view_id == Some(view_id) {
                            found = Some(*id);
                            break;
                        }
                    }
                    found
                };
                if let Some(window_id) = window_id {
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            UiMessage::CreateWindowForView { view_id } => {
                tracing::debug!("CreateWindowForView received for view_id={}", view_id);
                let pending = Self::get_instance().pending_create_windows.clone();
                let mut pending_guard = pending.lock().unwrap();
                pending_guard.push(view_id);
                drop(pending_guard);
                // （真机走查发现）：队列的排空点在 backend 的
                // `about_to_wait`，而 `ControlFlow::Wait` 下事件循环处理完本轮事件即休眠。
                // 泵线程入队后若不主动唤醒，新窗要等到**下一次无关 OS 事件**才出现
                // （实测：模态子窗滞留 28.8s，直到一次无关点击才建窗）。投一枚空操作唤醒事件，
                // 让 about_to_wait 立即排空；无 proxy（无头单测）时静默跳过。
                if let Some(proxy) = Self::get_instance().event_loop_proxy.as_ref() {
                    let _ = proxy.send_event(UserEvent::PendingCreateWindows);
                }
            }
        }
    }

    /// `UiMessage::ImeText` 的 kind：提交串（等价桌面/iOS 的 `Ime::Commit`）。
    pub(crate) const IME_KIND_COMMIT: i32 = 0;
    /// `UiMessage::ImeText` 的 kind：合成串（等价 `Ime::Preedit`，空串=合成结束）。
    pub(crate) const IME_KIND_PREEDIT: i32 = 1;
    /// `UiMessage::ImeText` 的 kind：删除光标前 N 个字符（`text` 为 N 的十进制串）。
    pub(crate) const IME_KIND_BACKSPACE: i32 = 2;
    /// `UiMessage::ImeText` 的 kind：键盘弹起结果上报（仅写日志，不进编辑链）。
    pub(crate) const IME_KIND_SHOWN_REPORT: i32 = 4;

    /// 把一次 IME 输入汇入**指定窗口**的编辑链：commit→`handle_ime_commit`、
    /// preedit→`handle_ime_preedit`、退格→N 次 Backspace 键事件、动作键→Enter 键事件，
    /// 随后同步绑定、标脏重绘并派发产出的组件事件。
    ///
    /// 三条入口共用本函数：桌面/iOS/Android 的 `UiMessage::ImeCommit`/`ImePreedit`（Phase 1
    /// 起自 winit 主线程迁入）与 Android JNI 的 `UiMessage::ImeText`（不带窗口 id，逐窗口尝试）。
    /// 窗口/视图缺失时静默返回（与改造前主线程分支的 `if let Some` 语义一致）。
    /// 锁序：windows(读瞬) → widget_registry → **释放后才 await**（`sync_bindings_to_view`
    /// 与 `dispatch_event` 都要跨 await，绝不能持表锁或 registry 锁进入）。
    async fn ime_event_to_window(windows: &WindowMap, window_id: u64, kind: i32, text: &str) {
        // IME 是独立于 InnerEvent 的第二条输入入口，模态拦截必须同样盖住，
        // 否则父窗被挡时软键盘/输入法仍能往其聚焦输入里灌字。
        if crate::window::modal::is_input_blocked(window_id) {
            return;
        }
        let view_id = {
            let windows_read = windows.read().await;
            windows_read.get(&window_id).and_then(|w| w.lock().unwrap().view_id)
        };
        let Some(view_id) = view_id else { return };
        let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) else { return };
        let widget_events = {
            let mut registry = widget_registry.lock().unwrap();
            match kind {
                Self::IME_KIND_COMMIT => registry.handle_ime_commit(text),
                Self::IME_KIND_PREEDIT => {
                    // preedit：空串=合成结束（None），与 winit `Ime::Preedit` 的原始处理体对齐
                    registry.handle_ime_preedit(if text.is_empty() { None } else { Some(text.to_string()) });
                    Vec::new()
                }
                Self::IME_KIND_BACKSPACE => {
                    // deleteSurroundingText(before, _)：按 before 个数连发 Backspace
                    let n = text.parse::<usize>().unwrap_or(1).min(64);
                    let mut evs = Vec::new();
                    for _ in 0..n {
                        evs.extend(registry.handle_key_event("Backspace", KeyMods::default()));
                    }
                    evs
                }
                _ => registry.handle_key_event("Enter", KeyMods::default()),
                // ↑ kind=3（回车 / 键盘动作键 send 等）与未知 kind 的兜底，行为与改造前逐字一致。
            }
        };
        WidgetFactory::sync_bindings_to_view(view_id).await;
        Self::render_dirty_window(windows, window_id).await;
        if !widget_events.is_empty() {
            for widget_event in widget_events {
                WidgetFactory::dispatch_event(view_id, widget_event).await;
            }
            Self::render_dirty_window(windows, window_id).await;
        }

        // 组字 / 提交后把聚焦单行 Input 的光标矩形上报 OS 输入法候选窗，
        // 使中文候选框跟随光标（此前全仓从未调 `set_ime_cursor_area`，候选窗恒乱飘）。
        // 锁序 window → widget_registry 与本文件其余站点一致；winit 调用为非阻塞投递，安全。
        {
            let windows_read = windows.read().await;
            let window = windows_read.get(&window_id).cloned();
            drop(windows_read);
            if let Some(window) = window {
                let win = window.lock().unwrap();
                let mut registry = widget_registry.lock().unwrap();
                registry.refresh_ime_cursor_area(win.render.as_ref(), &win);
            }
        }
    }

    /// 处理 Android 软键盘文本回投（`UiMessage::ImeText`）：kind 语义见 event.rs 变体注释。
    /// JNI 侧不带窗口 id，故逐窗口尝试（同 PasteResult 模式），每窗走 [`Self::ime_event_to_window`]
    /// 这一条与桌面/iOS 共用的编辑链。
    async fn handle_ime_text(windows: &WindowMap, kind: i32, text: &str) {
        // 键盘弹起结果上报（壳 HuiyuIme.show 三重兜底后经 nText 回投）：仅写日志取证，
        // 不进编辑链——否则上报串会被当成 Enter/文本注入聚焦输入。
        if kind == Self::IME_KIND_SHOWN_REPORT {
            tracing::warn!("android IME 弹起结果: {text}");
            return;
        }
        let windows_read = windows.read().await;
        let window_keys: Vec<u64> = windows_read.keys().copied().collect();
        drop(windows_read);
        for window_id in window_keys {
            Self::ime_event_to_window(windows, window_id, kind, text).await;
        }
    }

    /// 销毁一个窗口的**OS 侧部分**：投递 [`UserEvent::DestroyWindow`] 回事件循环主线程。
    ///
    /// 为什么泵侧不自己 `windows.remove()`：`winit::window::Window` 的 drop 必须在创建线程
    /// （Windows 侧 DestroyWindow、iOS/macOS 侧 UIKit 主线程约束），UI 线程摘表会让 OS 窗口
    /// 悬挂、末窗也永不 `event_loop.exit()`；且 `exit()` 需要 `ActiveEventLoop` 句柄，泵侧拿不到。
    /// 无 `event_loop_proxy`（core 单测、headless 无窗口）时才就地摘表兜底。
    /// Web(wasm) 的「主线程」与泵是同一条 JS 线程、且 tokio 锁的 `blocking_*` 在 wasm 不可调用，
    /// 故由 backend 自己在主线程用 `try_write` 非阻塞摘表（见 `platform-web` 的 `DestroyWindow` 臂）。
    async fn destroy_window(windows: &WindowMap, window_id: u64) {
        WidgetFactory::teardown_persistent_layers_for_window(window_id).await;
        // 常驻层的**窗口级**显示策略随窗回收：`window_id` 由 winit/OS 分配、关窗后可能被复用，
        // 不摘除条目会让下一个拿到该 id 的新窗口凭空继承旧窗的「不显示 rail」。
        // 必须在投递主线程销毁之前摘：本泵臂是该 id 生命周期上最后一个还会读该策略的站点。
        crate::ui::persistent_layer::clear_retention_for_window(window_id);
        // 运行期按页显隐覆盖同随窗回收——窗口级策略与它共用「id 会被 OS
        // 复用」这条理由；不摘则下一个拿到该 id 的新窗会凭空继承旧窗某页的「收起 rail」态。
        crate::ui::persistent_layer::clear_runtime_visibility_for_window(window_id);
        if let Some(proxy) = Self::get_instance().event_loop_proxy.as_ref() {
            let _ = proxy.send_event(UserEvent::DestroyWindow(window_id));
            return;
        }
        let mut windows_write = windows.write().await;
        windows_write.remove(&window_id);
    }

    /// 因窗口锁让路而**跳过**的一帧，登记一次延迟补投（每窗至多一个在途）。
    ///
    /// 用途（`advice 10.10`）：resize 重建 / 脏渲染两条路径原来是「阻塞等 `Mutex<Window>`」。
    /// 主线程与 UI 泵都会长时间握这把锁（整树光栅 + present，大窗上几十毫秒到数秒），于是
    /// 两边互相排队，表现为「UI 线程卡死数秒~数十秒、顶栏时钟不走、视频凝固」。改成
    /// `try_lock` + 让路后，本帧必须有一条**可重试**的路径把画面补回来，否则一次让路就永久丢帧。
    ///
    /// 为什么不在失败点直接 `send` 原消息：那会在「锁仍被占」时形成同轮紧密重投（泵忙转、
    /// 白烧 CPU）。这里挂一个 8ms 后的补投任务（跑在 UI Runtime 上，与泵同一线程驱动），
    /// 主线程那一帧通常已经 present 完；`INFLIGHT` 集合保证同一窗口同时只有一个在途补投。
    ///
    /// `full=true` 走 `RenderRequest`（整帧 clear 重建），`false` 走 `RenderDirtyRequest`
    /// （脏件增量）。让路时未改动的脏位/`needs_full_render` 仍留在注册表里，补投那一轮会照样重绘。
    pub fn defer_window_render(window_id: u64, full: bool) {
        // 仪表：让路记一笔，真机复核直接 `grep render.defer` 就能回答「到底让了几次、
        // 是整帧还是增量」——不必再靠看门狗 dump 反推。门关时零开销。
        crate::common::perf::mark(
            "render.defer",
            0,
            &format!("win={window_id},full={},reason=window_busy", full as u8),
        );
        static INFLIGHT: once_cell::sync::Lazy<std::sync::Mutex<std::collections::HashSet<u64>>> =
            once_cell::sync::Lazy::new(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        {
            let mut guard = INFLIGHT.lock().unwrap_or_else(|e| e.into_inner());
            if !guard.insert(window_id) {
                return; // 已有在途补投：叠加上去只会多打几拍空转
            }
        }
        if crate::platform::has_task_ops() {
            crate::platform::spawn_ui(Box::pin(async move {
                crate::common::task::sleep_ms(8).await;
                INFLIGHT
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&window_id);
                if let Some(sender) = Application::get_ui_sender() {
                    let msg = if full {
                        UiMessage::RenderRequest(window_id)
                    } else {
                        UiMessage::RenderDirtyRequest(window_id)
                    };
                    let _ = sender.send(msg);
                }
            }));
        } else {
            // headless（core 单测 / 无 UI 队列）：退化为就地重投，由调用方的队列自己收敛。
            INFLIGHT.lock().unwrap_or_else(|e| e.into_inner()).remove(&window_id);
            if let Some(sender) = Self::get_ui_sender() {
                let msg = if full {
                    UiMessage::RenderRequest(window_id)
                } else {
                    UiMessage::RenderDirtyRequest(window_id)
                };
                let _ = sender.send(msg);
            }
        }
    }

    /// 对指定窗口执行脏渲染：仅重新渲染标记为脏的 Widget，优化渲染性能。
    ///
    /// 供平台 backend 使用（渲染请求回调/事件处理路径调用）。
    pub async fn render_dirty_window(windows: &WindowMap, window_id: u64) {
        // S7：取「输入入队 → 本轮渲染开始」的排队延迟（含泵排队 + 让路补投）。
        // 只有 MouseMove 打过标的那轮才有值；门控关闭时 take() 恒 None、零开销。
        if let Some(queue_us) = crate::common::perf::take_input_queue_us() {
            crate::common::perf::record_input_queue_latency(queue_us);
            crate::common::perf::mark("input.queue", queue_us, "src=cursormoved");
        }
        // 取证钩子：夹具页可要求「下一次主线程增量渲染先同步忙等」，用来制造
        // D2「渲染卡死」的真实现场（心跳仍在推进、`main=incremental-render` 持续超阈）。
        // 只在 debug 构建、且当前主线程阶段确为 `IncrementalRender` 时被消费；
        // 缺省恒为 0，正常路径只多一次原子读。理由与边界见 `app::main_phase` 的钩子段。
        let hang_ms = crate::app::main_phase::take_render_hang_ms();
        if hang_ms > 0 {
            crate::app::main_phase::spin_for_ms(hang_ms);
        }
        // 让路式取窗（`advice 10.10`）：本帧**绝不 park** 在窗口表 / 窗口锁上。
        // 主线程的整树光栅 + present 会把 `Mutex<Window>` 握上几十毫秒到数秒（大窗尤甚），
        // 泵一旦排队等它，心跳连同全部定时器/输入一起停摆（实测 `pump.stall` 常态化 18s+）。
        // 拿不到 ⇒ 整帧让路 + 登记补投：脏位与 `needs_full_render` 都还留在注册表里，
        // 补投那一轮会照样把这一帧画出来，语义上只晚一拍。
        // ⚠ 只在**入口**探测：进了分支就不再让路（半途退出会留下 clear 过但未 present 的
        // 半帧）。入口探测已覆盖「主线程长时间持锁」这一唯一会致死的场景。
        let Ok(windows_read) = windows.try_read() else {
            Self::defer_window_render(window_id, false);
            return;
        };
        if let Some(window) = windows_read.get(&window_id) {
            let view_id = if let Ok(win) = window.try_lock() { win.view_id } else {
                Self::defer_window_render(window_id, false);
                return;
            };
            
            if let Some(view_id) = view_id {
                // 增量脏件、overlay、通知三条路径都不经
                // `render_tree_for_view_sync`，组件自己的 `::render` 日志因此取不到 view/window
                // 归属。在本函数入口开一段渲染作用域，使单行日志自解释（嵌套的整树/常驻层
                // 入口会自行改写并在退出时恢复到本层，不会被覆盖）。
                let _render_scope = crate::ui::widget_factory::enter_render_scope(Some(view_id), Some(window_id));
                WidgetFactory::flush_runtime_layout_attrs_for(Some(window_id), view_id);
                if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                    // 一次性读取所有渲染状态，避免多次加锁
                    // `overlay_n` 是 C8 同批补的浮层插桩列（见下方 `render.ovl_*` 四支），门关时仅一次 Vec::len。
                    let (no_dirty, no_overlay_dirty, no_overlay_change,
                         overlay_just_changed, overlay_just_removed,
                         needs_full_render, has_overlay, overlay_dirty,
                         has_notifications, dirty_count, widget_total, overlay_n) = {
                        let registry = widget_registry.lock().unwrap();
                        let no_dirty = registry.get_dirty_widgets().is_empty();
                        let no_overlay_dirty = !registry.is_overlay_dirty();
                        let no_overlay_change = !registry.overlay_just_changed() && !registry.overlay_just_removed();
                        (
                            no_dirty, no_overlay_dirty, no_overlay_change,
                            registry.overlay_just_changed(),
                            registry.overlay_just_removed(),
                            // Badge 进脏集合时折算成整帧：覆盖层标记无法在增量帧用透明/单色补底
                            // 恢复被它遮住的父容器与兄弟件（真机白框），必须 clear + 重合成。
                            registry.needs_full_render() || registry.dirty_badge_needs_full_render(),
                            registry.has_overlay(),
                            registry.is_overlay_dirty(),
                            registry.has_notifications(),
                            // 性能诊断附加指标：脏组件数 / 组件总数 / 浮层条目数（门内才组串，门关仅 len）
                            registry.get_dirty_widgets().len(),
                            registry.widget_count(),
                            registry.overlay_count(),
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
                    let (frame_reusable, stream_pending) = {
                        let win = window.lock().unwrap();
                        // 流层守卫：层里有待提交的新帧 / 新矩形时，本帧即便 UI 零脏也必须走到
                        // `present()`——否则静止页面上的视频会定格（`Window::stream_has_pending`）。
                        // 不支持流层的表面恒 false，本行的额外成本只有一次 `is_some_and`。
                        (win.render.can_reuse_frame(), win.stream_has_pending())
                    };

                    // 常驻层（Rail）为独立视图/独立 registry：其 active/hover 变更标的是 rail 自身的脏位，
                    // 内容 view 的脏渲染不会顺带重绘它。故此处单独探测 rail 脏态并纳入渲染门控：
                    // rail 脏时走全量叠加（render_persistent_tree_sync 重绘整棵 rail 树，落在与内容不相交的条带），
                    // 渲染后清 rail 自身脏位，避免门控永久 dirty 造成每帧空转重绘。
                    // 多例：逐条探测全部已构建常驻层，任一脏即纳入门控（渲染时统一叠加全部）。
                    // 保留门控：内容界面不保留常驻层时 rail 根本不叠加绘制，无需其脏态强推全量帧。
                    let rail_dirty = WidgetFactory::is_persistent_retained_for_view(Some(window_id), view_id)
                        && crate::ui::persistent_layer::built_for(Some(window_id)).into_iter().map(|l| l.view_id).collect::<Vec<_>>()
                        .iter()
                        .any(|rail_id| {
                            WidgetFactory::get_widget_registry_sync(*rail_id)
                                .map(|reg| {
                                    let r = reg.lock().unwrap();
                                    r.needs_full_render() || !r.get_dirty_widgets().is_empty()
                                })
                                .unwrap_or(false)
                        });

                    if no_dirty && no_overlay_dirty && no_overlay_change && !needs_full_render && frame_reusable && !rail_dirty && !stream_pending {
                        // tracing::debug!("No dirty widgets or overlay changes for window {}", window_id);
                        return;
                    }

                    tracing::debug!("[RENDER_DEBUG] render_dirty_window: no_dirty={}, no_overlay_dirty={}, overlay_just_changed={}, overlay_just_removed={}, needs_full_render={}, has_overlay={}",
                        no_dirty, no_overlay_dirty, overlay_just_changed, overlay_just_removed, needs_full_render, has_overlay);

                    if needs_full_render || !frame_reusable {
                        // 需要全量渲染
                        let t0 = crate::common::time_compat::Instant::now();
                        let mut win = window.lock().unwrap();
                        // 等锁与 draw_tree 分列：此前 t0 在取锁之前，窗口锁被别的线程压住时
                        // 几十毫秒会算进 draw_tree，日志里「渲染慢」与「渲染被压住」分不清。
                        let t_lock = crate::common::time_compat::Instant::now();
                        win.render.clear_saved_background();
                        // 全量清空前同步主题底色，使未绘制区域（透明 padding 环/剩余区）
                        // 以主题背景色而非渲染器硬编码近黑深灰铺底（同 draw() 路径）。
                        win.sync_theme_clear_color();
                        win.render.clear();
                        // 全量重绘同样要先同步聚焦输入组件的滚动偏移，否则该帧沿用上一帧的 scroll_y：
                        // TextArea 末尾回车新增行后光标行号已越出可视区，但未随光标下滚 → 光标被顶到
                        // 文本视口下方（贴到/越过下边框）。增量分支已在 render 前调用本函数，此处对齐。
                        {
                            let registry = widget_registry.lock().unwrap();
                            registry.update_scroll_offsets(win.render.as_mut());
                        }
                        WidgetFactory::render_tree_for_view_sync(win.render.as_mut(), view_id);
                        // 全量帧在内容之后叠加常驻层（rail 落在不相交条带，天然不覆盖内容）。
                        WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(window_id), view_id);
                        // 整页末尾统一合成徽标标记：rail 无裁剪整带重绘会盖掉溢出进条带的徽标标记，
                        // 在 flush/save/overlay 之前按主树收集表补画一次标记，令其压回内容与 rail 之上。
                        {
                            let registry = widget_registry.lock().unwrap();
                            registry.render_badge_marks(win.render.as_mut());
                        }
                        let t1 = crate::common::time_compat::Instant::now();
                        if has_overlay {
                            let registry = widget_registry.lock().unwrap();
                            // 必须先 flush 基础层再快照背景：render_tree_for_view_sync 只把控件图元缓冲进
                            // layers，尚未落到 pixmap。若不 flush 就 save_background，快照到的是 clear 后的
                            // 纯色底（30,30,35 近黑）。之后 overlay hover 走 `has_overlay && overlay_dirty`
                            // 分支的 restore_background 会把这层黑底盖回画面 → 表现为「弹出菜单/浮层能显示、
                            // 其下整页变黑」。与 overlay_just_changed / has_overlay 分支保持一致：先 flush 再存。
                            win.render.flush_shapes();
                            registry.save_background_smart(win.render.as_mut());
                            registry.render_overlays(win.render.as_mut());
                        }
                        // 渲染通知（在 overlay 之上）
                        {
                            let registry = widget_registry.lock().unwrap();
                            registry.render_notifications(win.render.as_mut());
                        }
                        let t2 = crate::common::time_compat::Instant::now();
                        win.present();
                        let t3 = crate::common::time_compat::Instant::now();
                        tracing::debug!(
                            "[PERF] full: lock_wait={}us draw_tree={}us overlay={}us present={}us total={}us",
                            (t_lock - t0).as_micros(),
                            (t1 - t_lock).as_micros(),
                            (t2 - t1).as_micros(),
                            (t3 - t2).as_micros(),
                            (t3 - t0).as_micros()
                        );
                        // HYGUI_PERF 门控诊断：全量帧耗时 + 分段（等锁单列）+ 脏占比
                        //（needs_full_render 与帧不可复用两类原因合并计数，占比高即说明增量渲染退化成全量）。
                        if crate::common::perf::enabled() {
                            crate::common::perf::mark(
                                "render.full",
                                (t3 - t0).as_micros(),
                                &format!(
                                    "lock_wait={}us,draw_tree={}us,overlay={}us,present={}us,dirty={}/{},full_flag={},ovl={}",
                                    (t_lock - t0).as_micros(),
                                    (t1 - t_lock).as_micros(),
                                    (t2 - t1).as_micros(),
                                    (t3 - t2).as_micros(),
                                    dirty_count,
                                    widget_total,
                                    needs_full_render,
                                    overlay_n,
                                ),
                            );
                        }
                    } else if overlay_just_removed && !has_overlay {
                        // Overlay 移除且无剩余 overlay → 恢复背景 + 渲染脏组件（不含 overlay）。
                        // 若同帧内既有注销又有注册/仍有其他 overlay（unregister 总会置
                        // overlay_changed，has_overlay 也仍为 true），则落入下方“新增”分支：
                        // 先恢复干净背景再叠画当前 overlay，否则悬停切换 Tooltip 或
                        // 多 overlay 共存时会漏画/残影。
                        //
                        // ── C8 同批补的插桩（补齐 overlay 分支此前零计时的可观测性缺口）──
                        // 下面四条 overlay 腿此前完全不在 `perf|render.*` 覆盖内（只有全量支与
                        // 增量支有），导致 G0 取证时 `overlay_toggle` 段 40 tick 一条 render.* 都取不到，
                        // 「浮层开合到底贵不贵」无法判读。节点名按分支语义分列，便于 grep 直接分层：
                        //   `render.ovl_removed`（本支：浮层关尽）、`render.ovl_add`（开/重注册）、
                        //   `render.ovl_only`（仅浮层脏、基础层零重画）、`render.ovl_base`（有浮层 + 基础层脏）。
                        // 三门表均用 `perf::now_opt()` + `perf::elapsed_us()`：门关时连时钟读数都不触碰，
                        // 与 `render.full` / `render.incr` 同一零开销口径（耗时列额外拆出 `present=` 以分离提交段）。
                        let g0 = crate::common::perf::now_opt();
                        let mut win = window.lock().unwrap();
                        let lock_us = crate::common::perf::elapsed_us(&g0);
                        let draw_us: u128;
                        // 本支的两条腿成本不同量级：有背景快照时只恢复 + 补画脏件；无快照时
                        // 退回整树重画（实际是一帧全量）。`path=` 列使二者不被聚合平均掉。
                        let mut path = "refull";
                        if win.render.has_saved_background() {
                            path = "restore";
                            win.render.restore_background();
                            win.render.clear_saved_background();
                            // 渲染因 overlay 移除而变脏的组件（如 Select 收起后箭头变化）
                            {
                                let registry = widget_registry.lock().unwrap();
                                registry.render_dirty_widgets_only(win.render.as_mut());
                            }
                            if rail_dirty {
                                WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(window_id), view_id);
                            }
                            // 整页末尾统一合成徽标标记 + 通知：rail 归基础层先画，通知最后画压在其上。
                            // 通知/浮层若先于 rail 画，rail 本帧整带重绘会把落在停靠条带内的气泡上半部切掉
                            //（Top rail 时通知 TopRight y=margin=16 正落 0~strip 内）——与全量/draw/overlay 各路同口径。
                            {
                                let registry = widget_registry.lock().unwrap();
                                registry.render_badge_marks(win.render.as_mut());
                                if has_notifications {
                                    registry.render_notifications(win.render.as_mut());
                                }
                            }
                            draw_us = crate::common::perf::elapsed_us(&g0).saturating_sub(lock_us);
                            win.present();
                        } else {
                            // 同全量分支：清空前同步主题底色，避免回退全量重绘帧露出近黑铺底。
                            win.sync_theme_clear_color();
                            win.render.clear();
                            {
                                let registry = widget_registry.lock().unwrap();
                                registry.update_scroll_offsets(win.render.as_mut());
                            }
                            WidgetFactory::render_tree_for_view_sync(win.render.as_mut(), view_id);
                            // rail 归基础层先画；通知最后画压在其上，避免 rail 整带重绘切掉条带内气泡。
                            WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(window_id), view_id);
                            // 整页末尾统一合成徽标标记（rail 无裁剪重绘会盖掉溢出标记；present 前压回）。
                            {
                                let registry = widget_registry.lock().unwrap();
                                registry.render_badge_marks(win.render.as_mut());
                                if has_notifications {
                                    registry.render_notifications(win.render.as_mut());
                                }
                            }
                            draw_us = crate::common::perf::elapsed_us(&g0).saturating_sub(lock_us);
                            win.present();
                        }
                        if crate::common::perf::enabled() {
                            let total_us = crate::common::perf::elapsed_us(&g0);
                            crate::common::perf::mark(
                                "render.ovl_removed",
                                total_us,
                                &format!(
                                    "lock_wait={}us,draw={}us,present={}us,path={},dirty={}/{},ovl={}",
                                    lock_us,
                                    draw_us,
                                    total_us.saturating_sub(lock_us + draw_us),
                                    path,
                                    dirty_count,
                                    widget_total,
                                    overlay_n,
                                ),
                            );
                        }
                    } else if overlay_just_changed && has_overlay {
                        // Overlay 新增 → 渲染脏组件 + flush到pixmap + 保存背景 + 渲染 overlay
                        // flush_shapes 确保脏组件已渲染到 pixmap，save_background 保存的是正确状态
                        let g0 = crate::common::perf::now_opt();
                        let mut win = window.lock().unwrap();
                        let lock_us = crate::common::perf::elapsed_us(&g0);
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
                        // R1 定案「overlay 压 rail」：rail 归入基础层，必须在 flush/save_background 之前叠加，
                        // 令背景快照含 rail、overlay 盖在 rail 之上（与全量/draw/RenderRequest/导航四路一致）。
                        // 内容已内缩、脏内容件不会画进 rail 条带，故仅 rail_dirty 时补绘即保住条带像素。
                        drop(registry);
                        if rail_dirty {
                            WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(window_id), view_id);
                        }
                        let registry = widget_registry.lock().unwrap();
                        // 整页末尾统一合成徽标标记：须在 flush/save 之前，令背景快照含标记、且压在 rail 之上。
                        registry.render_badge_marks(win.render.as_mut());
                        win.render.flush_shapes();
                        registry.save_background_smart(win.render.as_mut());
                        registry.render_overlays(win.render.as_mut());
                        if has_notifications {
                            registry.render_notifications(win.render.as_mut());
                        }
                        let draw_us = crate::common::perf::elapsed_us(&g0).saturating_sub(lock_us);
                        win.present();
                        if crate::common::perf::enabled() {
                            let total_us = crate::common::perf::elapsed_us(&g0);
                            crate::common::perf::mark(
                                "render.ovl_add",
                                total_us,
                                &format!(
                                    "lock_wait={}us,draw={}us,present={}us,dirty={}/{},ovl={}",
                                    lock_us,
                                    draw_us,
                                    total_us.saturating_sub(lock_us + draw_us),
                                    dirty_count,
                                    widget_total,
                                    overlay_n,
                                ),
                            );
                        }
                    } else if has_overlay && overlay_dirty {
                        // Overlay 层自身变化（如 hovered_index）→ 只恢复缓存背景 + 重绘 overlay
                        // 不渲染任何基础层组件，保证性能
                        let g0 = crate::common::perf::now_opt();
                        let mut win = window.lock().unwrap();
                        let lock_us = crate::common::perf::elapsed_us(&g0);
                        win.render.restore_background();
                        // R1 定案「overlay 压 rail」：restore 回的背景已含 rail（快照修复后）；若本帧 rail 有脏，
                        // 须在 render_overlays 之前补绘，rail 才不会翻到 overlay 之上（与其余帧层级一致）。
                        if rail_dirty {
                            WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(window_id), view_id);
                        }
                        let registry = widget_registry.lock().unwrap();
                        // 整页末尾统一合成徽标标记：rail 本帧若重绘会盖掉溢出标记，overlay 之前先压回内容与 rail 之上。
                        registry.render_badge_marks(win.render.as_mut());
                        registry.render_overlays(win.render.as_mut());
                        if has_notifications {
                            registry.render_notifications(win.render.as_mut());
                        }
                        let draw_us = crate::common::perf::elapsed_us(&g0).saturating_sub(lock_us);
                        win.present();
                        if crate::common::perf::enabled() {
                            let total_us = crate::common::perf::elapsed_us(&g0);
                            crate::common::perf::mark(
                                "render.ovl_only",
                                total_us,
                                &format!(
                                    // `base_redraw=false` 显式记下一笔：本支不重画任何基础层控件，
                                    // 它是「浮层 hover」理论上不比一帧增量更贵的依据。
                                    "lock_wait={}us,draw={}us,present={}us,base_redraw=false,dirty={}/{},ovl={}",
                                    lock_us,
                                    draw_us,
                                    total_us.saturating_sub(lock_us + draw_us),
                                    dirty_count,
                                    widget_total,
                                    overlay_n,
                                ),
                            );
                        }
                    } else if has_overlay {
                        // Overlay 存在 + 基础层脏组件 → 恢复背景 + 渲染脏组件 + flush到pixmap + 重新保存背景 + 渲染 overlay
                        let g0 = crate::common::perf::now_opt();
                        let mut win = window.lock().unwrap();
                        let lock_us = crate::common::perf::elapsed_us(&g0);
                        win.render.restore_background();
                        let registry = widget_registry.lock().unwrap();
                        registry.update_scroll_offsets(win.render.as_mut());
                        registry.render_dirty_widgets(win.render.as_mut());
                        // R1 定案「overlay 压 rail」：rail 须在 flush/save_background 之前并入基础层，
                        // 保证重新快照的背景含 rail、overlay 画在其上（与全量/draw/RenderRequest/导航一致）。
                        drop(registry);
                        if rail_dirty {
                            WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(window_id), view_id);
                        }
                        let registry = widget_registry.lock().unwrap();
                        // 整页末尾统一合成徽标标记：须在 flush/save 之前，令背景快照含标记、且压在 rail 之上。
                        registry.render_badge_marks(win.render.as_mut());
                        win.render.flush_shapes();
                        registry.save_background_smart(win.render.as_mut());
                        registry.render_overlays(win.render.as_mut());
                        if has_notifications {
                            registry.render_notifications(win.render.as_mut());
                        }
                        let draw_us = crate::common::perf::elapsed_us(&g0).saturating_sub(lock_us);
                        win.present();
                        if crate::common::perf::enabled() {
                            let total_us = crate::common::perf::elapsed_us(&g0);
                            crate::common::perf::mark(
                                "render.ovl_base",
                                total_us,
                                &format!(
                                    // `base_redraw=true`：本支除了浮层还要重画基础层脏件并重新快照背景，
                                    // 与 `render.ovl_only` 的差就是「快照 + 基础层重画」那一笔。
                                    "lock_wait={}us,draw={}us,present={}us,base_redraw=true,dirty={}/{},ovl={}",
                                    lock_us,
                                    draw_us,
                                    total_us.saturating_sub(lock_us + draw_us),
                                    dirty_count,
                                    widget_total,
                                    overlay_n,
                                ),
                            );
                        }
                    } else {
                        // 无 Overlay → 增量渲染
                        // 锁序必须与本函数其它分支及主线程全量 draw() 一致：window → widget_registry。
                        // 若先锁 widget_registry 再锁 window，会与「焦点恢复/任务栏还原/鼠标移入触发的
                        // 全量 draw()（持 window 等 widget_registry）」构成 ABBA 死锁，表现为切走再切回
                        // 或拖拽窗口大小时整个窗口彻底无响应（未响应）。
                        let t0 = crate::common::time_compat::Instant::now();
                        let mut win = window.lock().unwrap();
                        let registry = widget_registry.lock().unwrap();
                        // 与全量帧同口径：两把锁的等待单列，不计入 scroll_offset。
                        let t_lock = crate::common::time_compat::Instant::now();
                        registry.update_scroll_offsets(win.render.as_mut());
                        let t1 = crate::common::time_compat::Instant::now();
                        registry.render_dirty_widgets(win.render.as_mut());
                        let t2 = crate::common::time_compat::Instant::now();
                        // 释放表锁：rail 叠加与末尾徽标标记都需重新获取该锁。
                        drop(registry);
                        // 增量帧：若常驻层有脏位（rail 的 active/hover 变更），在其不相交条带上重绘整棵 rail 树。
                        if rail_dirty {
                            WidgetFactory::render_persistent_tree_sync(win.render.as_mut(), Some(window_id), view_id);
                        }
                        // 整页末尾统一合成徽标标记 + 通知：rail 归基础层先画，通知最后画压在其上。
                        // 通知原先在 rail 之前画，rail 一脏整带重绘就把条带内的气泡上半部切掉（截图现场）。
                        {
                            let registry = widget_registry.lock().unwrap();
                            registry.render_badge_marks(win.render.as_mut());
                            if has_notifications {
                                registry.render_notifications(win.render.as_mut());
                            }
                        }
                        win.present();
                        let t3 = crate::common::time_compat::Instant::now();
                        tracing::debug!(
                            "[PERF] incr: lock_wait={}us scroll_offset={}us draw={}us present={}us total={}us",
                            (t_lock - t0).as_micros(),
                            (t1 - t_lock).as_micros(),
                            (t2 - t1).as_micros(),
                            (t3 - t2).as_micros(),
                            (t3 - t0).as_micros()
                        );
                        // HYGUI_PERF 门控诊断：增量帧耗时 + 分段（等锁单列）+ 脏组件数占比。
                        if crate::common::perf::enabled() {
                            crate::common::perf::mark(
                                "render.incr",
                                (t3 - t0).as_micros(),
                                &format!(
                                    "lock_wait={}us,scroll_offset={}us,draw={}us,present={}us,dirty={}/{},ovl={}",
                                    (t_lock - t0).as_micros(),
                                    (t1 - t_lock).as_micros(),
                                    (t2 - t1).as_micros(),
                                    (t3 - t2).as_micros(),
                                    dirty_count,
                                    widget_total,
                                    overlay_n,
                                ),
                            );
                        }
                    }
                    
                    {
                        let mut registry = widget_registry.lock().unwrap();
                        registry.clear_dirty();
                    }

                    // 常驻层本次已重绘（rail_dirty 时各分支均已叠加），清其自身脏位，
                    // 避免下次门控因 rail 旧脏位持续 open 而空转重绘。
                    // 多例：逐条清除全部已构建常驻层的脏位。
                    if rail_dirty {
                        for rail_id in crate::ui::persistent_layer::built_for(Some(window_id)).into_iter().map(|l| l.view_id) {
                            if let Some(reg) = WidgetFactory::get_widget_registry_sync(rail_id) {
                                let mut r = reg.lock().unwrap();
                                r.clear_dirty();
                            }
                        }
                    }
                    
                    WidgetFactory::on_dirty_update(view_id).await;
                }
            }
        }
    }

    /// 设置起始视图名称（必须在平台 backend 启动事件循环之前调用）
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

    /// 关闭指定 ID 的窗口：投递 [`UiMessage::CloseRequested`] 给 UI 消息循环。
    ///
    /// Phase 1 起改走泵侧（改造前直投 `UserEvent::CloseWindow`，其主线程臂内联 `block_on`
    /// 跑用户 `on_view_leave`，既停住 OS 泵又跑错线程）：泵先跑完视图离开回调，再把
    /// 「OS 级销毁」（webview 清场、窗口 drop、末窗退出）经 [`UserEvent::DestroyWindow`]
    /// 回投主线程执行。发送失败（事件循环已退出等）静默忽略，不会 panic。
    pub fn close_window(window_id: u64) {
        if let Some(sender) = Self::get_ui_sender() {
            let _ = sender.send(UiMessage::CloseRequested(window_id));
            return;
        }
        // 泵尚未启动（理论上只出现在装配早期/无 UI 循环的 headless 场景）：退回事件循环代理，
        // 由 backend 的 `UserEvent::CloseWindow` 臂再转投泵侧。
        if let Some(proxy) = Self::get_instance().event_loop_proxy.as_ref() {
            let _ = proxy.send_event(UserEvent::CloseWindow(window_id));
        }
    }

    /// 关闭「当前活跃窗口」（优先焦点窗口，无焦点时回退首个窗口）。
    /// 典型用法：无边框窗口自绘标题栏内的 ✕ 按钮回调里调用。
    /// 返回是否成功解析到目标窗口并投递事件。
    pub fn close_current_window() -> bool {
        if let Some(window_id) = Self::get_current_window_id() {
            Self::close_window(window_id);
            return true;
        }
        false
    }

    /// 发起系统级窗口拖动（跟随鼠标移动窗口）：投递 [`UserEvent::DragWindow`] 回主线程，
    /// 仅对**可见且带鼠标按钮按下上下文**的窗口有效（无边框窗口自绘标题栏的 mousedown 回调）。
    /// Windows/macOS/X11 支持；Wayland 及无窗口概念的平台静默无效。发送失败静默忽略。
    pub fn drag_window(window_id: u64) {
        if let Some(proxy) = Self::get_instance().event_loop_proxy.as_ref() {
            let _ = proxy.send_event(UserEvent::DragWindow(window_id));
        }
    }

    /// 非阻塞唤醒 winit 主线程执行一次「呈现面重提交」：由 [`crate::window::window::Window::present`]
    /// 在 UI 线程检测到当前表面 `requires_main_thread_present()`（mac Metal）时调用——UI 线程已持
    /// 窗口锁把本帧绘进 pixmap，此处仅经 `event_loop_proxy` 投递 [`UserEvent::RepublishWindow`]，
    /// 主线程收到后取窗口锁走 `republish_existing()` 提交。
    ///
    /// ⚠ 切勿在此路径改用 `winit_window.request_redraw()`：macOS 上 winit 会 `dispatch_sync` 回主线程，
    /// 而调用方此刻正持有该窗口 Mutex，主线程 `window_event` 又要取同一把锁 → ABBA 死锁（首帧后冻住、
    /// 没有窗口）。`EventLoopProxy::send_event` 非阻塞、线程安全，令 UI 线程可尽快释放窗口锁。
    pub fn republish_window(window_id: u64) {
        if let Some(proxy) = Self::get_instance().event_loop_proxy.as_ref() {
            let _ = proxy.send_event(UserEvent::RepublishWindow(window_id));
        }
    }

    /// 拖动「当前活跃窗口」，目标窗口解析规则同 [`Application::close_current_window`]。
    pub fn drag_current_window() -> bool {
        if let Some(window_id) = Self::get_current_window_id() {
            Self::drag_window(window_id);
            return true;
        }
        false
    }

    /// 运行时替换指定窗口的图标（标题栏 / Windows 任务栏图标）：投递
    /// [`UserEvent::SetWindowIcon`] 回 winit 主线程执行 `set_window_icon`。
    ///
    /// `path` 为图标资源路径（同 DSL `Window { icon: "..." }`，经 `asset_image::load_rgba`
    /// 解码为 RGBA8）。桌面端即时生效；无系统窗口概念的平台（android/web）静默无效。
    /// 发送失败（事件循环已退出等）静默忽略，不会 panic。
    pub fn set_window_icon(window_id: u64, path: &str) {
        if let Some(proxy) = Self::get_instance().event_loop_proxy.as_ref() {
            let _ = proxy.send_event(UserEvent::SetWindowIcon(window_id, path.to_string()));
        }
    }

    /// 替换「当前活跃窗口」的图标，目标窗口解析规则同 [`Application::close_current_window`]。
    /// 返回是否成功解析到目标窗口并投递事件。
    pub fn set_current_window_icon(path: &str) -> bool {
        if let Some(window_id) = Self::get_current_window_id() {
            Self::set_window_icon(window_id, path);
            return true;
        }
        false
    }

    /// 运行时替换指定窗口的 **OS 标题栏 / 任务栏文本**（Web 为浏览器标签页标题）：投递
    /// [`UserEvent::SetWindowTitle`] 回 winit 主线程执行 `Window::set_title`。
    ///
    /// 补齐 `advice §11`：框架此前只有建窗期 builder `Window::with_title`，`Window` 根 DSL
    /// `title: {{x}}` 亦不被 `WindowConfig::from_component` 采纳（只认 `AttrValue::String`），
    /// 运行期无任何改 OS 标题的入口。本 API 让会议名一类的动态标题可随状态同步到系统标题栏。
    /// 桌面即时生效；Web 同步 `document.title`；无系统标题栏的 android / iOS 静默无效。
    /// 发送失败（事件循环已退出等）静默忽略，不会 panic。
    pub fn set_window_title(window_id: u64, title: &str) {
        // 走零 panic 的 [`peek_event_loop_proxy`]（非 `get_instance()`）：headless 单测 / 应用未起时
        // 取不到代理即静默丢弃，不把探测型调用打死（同 `SecondaryArgs` 后台投递口径）。
        if let Some(proxy) = Self::peek_event_loop_proxy() {
            let _ = proxy.send_event(UserEvent::SetWindowTitle(window_id, title.to_string()));
        }
    }

    /// 替换「当前活跃窗口」的标题，目标窗口解析规则同 [`Application::close_current_window`]。
    /// 返回是否成功解析到目标窗口并投递事件。
    pub fn set_current_window_title(title: &str) -> bool {
        if let Some(window_id) = Self::get_current_window_id() {
            Self::set_window_title(window_id, title);
            return true;
        }
        false
    }

    /// 设置**全局默认窗口图标**（标题栏 / Windows 任务栏图标）的资源路径。
    ///
    /// 通常在应用装配阶段（`configure`）调用一次：此后各平台建窗时，凡 DSL **未**声明
    /// `icon` 的窗口都回退使用此图标；已显式声明 `icon` 的窗口仍以自身声明为准。传空串清除。
    /// 仅桌面端有系统任务栏/标题栏图标概念（Web/Android 忽略）。
    pub fn set_default_window_icon(path: &str) {
        crate::common::global_api::set_default_window_icon(path);
    }

    /// 登记一个自定义字体别名（`font-family` 可写注册名），转发 [`global_api::register_font`](crate::common::global_api::register_font)。
    ///
    /// 通常在应用装配阶段（`configure`）调用：名称忽略 ASCII 大小写、重复登记覆盖；
    /// 路径经资源提供者解析（支持相对资源根）。返回 `Err` 为入参非法或文件不可读。
    pub fn register_font(name: &str, path: &str) -> Result<(), String> {
        crate::common::global_api::register_font(name, path)
    }

    /// 注销一个自定义字体别名（返回是否确实移除了）。
    pub fn unregister_font(name: &str) -> bool {
        crate::common::global_api::unregister_font(name)
    }

    /// 当前已登记的自定义字体（按登记顺序）。
    pub fn registered_fonts() -> Vec<crate::common::global_api::RegisteredFont> {
        crate::common::global_api::registered_fonts()
    }

    /// 导航到指定名称的视图（**目标界面是 `Window` 根则新开一个顶层窗口**）。
    ///
    /// 走哪条路径由目标视图的根标签自动判定，调用方无需区分：
    /// - 根为 `Window` → 按窗口配置新建一个顶层窗口承载该视图（多窗口导航）；
    /// - 根为非 `Window`（如 `VLayout`）→ 在当前（焦点）窗口内原地替换内容。
    ///
    /// 平台差异：「顶层窗口」的具体形态由各平台自己解释——桌面/iOS 是真实系统窗口，
    /// Web 是**一个新的浏览器标签页**（经 [`WindowOps`](crate::platform::WindowOps) 能力槽，
    /// 新页把视图名带在 URL `?view=` 上、首帧即渲染它）。**Android 单窗口**：
    /// [`supports_multi_window`](crate::platform::supports_multi_window) 为假，上述第一条
    /// 规则不成立——`Window` 根视图与普通视图一样在**当前界面原地替换**，即「根是不是
    /// `Window`」对 Android 没有区别，只保证目标界面显示出来。
    ///
    /// 要强制复用当前页面/窗口，用 [`Application::navigate_to_view_in_place`]。
    pub fn navigate_to_view(&self, ui_name: &str) {
        if let Some(sender) = Self::get_ui_sender() {
            let new_window = WidgetFactory::check_ui_is_window_root(ui_name)
                && crate::platform::supports_multi_window();
            let _ = sender.send(UiMessage::NavigateToView {
                window_id: 0,
                ui_name: ui_name.to_string(),
                new_window,
            });
        }
    }

    /// 在当前窗口内原地导航到指定视图：即使目标视图根为 `Window` 也**不新建窗口**，
    /// 而是把当前窗口的内容替换为该视图（`Window` 作为透明容器仅渲染其内部主体）。
    ///
    /// 这是对「`Window` 根 → 新开窗口」默认规则的**显式豁免**，仅在确需复用同一窗口时使用
    /// （如无边框/系统窗口属性无关紧要的「返回首页」）；常规导航请用 [`Application::navigate_to_view`]。
    pub fn navigate_to_view_in_place(&self, ui_name: &str) {
        self.send_navigate(ui_name, 0);
    }

    /// 原地导航消息的唯一构造点：`new_window: false` 恒成立，`window_id` 原值透传
    /// （`0` = 交给消息臂按「当前活跃窗」解析）。
    ///
    /// 抽成独立函数是为了让「定点窗口」这一层有单测门禁——投递本身要真实消息泵，
    /// 无头环境只能验到消息构造，验不到谁收、收到后切哪扇窗。
    fn navigate_message(ui_name: &str, window_id: u64) -> UiMessage {
        // fragment 直达：`nav("ui/settings#user")` 剥出 `user` 存入一次性上下文，
        // 导航臂在目标视图建好后按 `TabPage.value` 选中对应页（不影响 rail 高亮映射）。
        let (base, fragment) = match ui_name.split_once('#') {
            Some((b, f)) if !b.is_empty() && !f.is_empty() => (b, Some(f)),
            _ => (ui_name, None),
        };
        if let Some(f) = fragment {
            crate::app::nav_context::set("__tab_active_value", f);
        }
        UiMessage::NavigateToView {
            window_id,
            ui_name: base.to_string(),
            new_window: false,
        }
    }

    /// 投递一条原地导航消息；消息泵不可用时静默（与 [`Application::navigate_to_view_in_place`] 旧口径一致）。
    fn send_navigate(&self, ui_name: &str, window_id: u64) {
        if let Some(sender) = Self::get_ui_sender() {
            let _ = sender.send(Self::navigate_message(ui_name, window_id));
        }
    }

    /// 携带一个上下文键值后**原地**导航到指定视图：先 [`nav_context::set`](crate::app::nav_context::set)
    /// 写入 `(key, value)`，再 [`Application::navigate_to_view_in_place`]。
    ///
    /// 目标视图在 `on_create`/回调内经 [`nav_context::take`](crate::app::nav_context::take)（消费式，
    /// 一次性传参）或 [`nav_context::get`](crate::app::nav_context::get)（持久式，供视图重建后恢复态）
    /// 读回该值。用于跨视图单向传参（如首页选定工程根 → 工作台消费后打开项目），
    /// 免去应用自造进程级 `static + Mutex` 影子通道（L8）。
    pub fn navigate_to_view_in_place_with(&self, ui_name: &str, key: &str, value: &str) {
        crate::app::nav_context::set(key, value);
        self.navigate_to_view_in_place(ui_name);
    }

    /// [`Application::navigate_to_view_in_place`] 的**定点窗口版**：在 `window_id` 那扇窗口里原地切页。
    ///
    /// `navigate_to_view_in_place` 恒发 `window_id: 0`，目标窗由「当前活跃窗口」解析（焦点优先，
    /// 无焦点时退窗口表 `keys().next()`）——多窗并存时可能落到错误的窗口。本入口直接按 id 点名：
    /// 消息臂对 `window_id != 0` 原值使用；`window_id == 0` 时保持旧语义（焦点解析）。
    ///
    /// 典型场景：已知发起窗、且同一批操作还要销毁若干附属窗（摘表发生在 winit 主线程，与本消息
    /// 队列不同步），此时靠焦点解析可能把新视图切到一扇马上要销毁的窗上。
    pub fn navigate_to_view_in_window(&self, ui_name: &str, window_id: u64) {
        if window_id == 0 {
            self.navigate_to_view_in_place(ui_name);
            return;
        }
        self.send_navigate(ui_name, window_id);
    }

    /// 以**当前活跃窗口为父窗**模态打开一个视图。
    ///
    /// 与 [`Application::navigate_to_view`] 的差别只有一件事：新窗存活期间，**父窗的输入被拦截**
    /// （鼠标/键盘/滚轮/IME 全部吞掉，画面照旧渲染），直到子窗关闭。其它独立顶层窗不受影响。
    ///
    /// 目标视图根必须是 `Window`（否则只能原地替换，无父窗可挡 ⇒ 去重告警并忽略模态）。
    /// 等价于在目标 `.ui` 里写 `Window { modal: true }` 后走普通导航；两者同时存在时以本 API 为准。
    ///
    /// 结果回抛：子窗里调 [`Application::close_modal_view_with_result`]，或直接 ✕ 关窗，
    /// 父视图的 `#[callback] async fn on_modal_result(&mut self, event: &Event)` 会被触发：
    /// `event.text()` = 结果串（✕ 关窗时为 `""`）、`event.item_data` = 子视图 `ui_name`。
    ///
    /// 平台边界：Android 单窗口与 Web 新标签页无「父窗」可拦截，模态退化为普通导航并告警一次；
    /// 这两个平台要「挡住底层操作」请用页内 `Dialog { modal: true }`。本能力是**框架输入链**层面的
    /// 拦截，不做系统级 `EnableWindow(parent, FALSE)` / GTK modal hint（需求明确不要求）。
    pub fn open_modal_view(&self, ui_name: &str) {
        let owner_window = Self::get_current_window_id().unwrap_or(0);
        let owner_view = Self::get_current_view_id().unwrap_or(0);
        self.open_modal_view_from(ui_name, owner_window, owner_view);
    }

    /// [`Application::open_modal_view`] 的显式父窗版：自己给定父窗 id 与父视图 id。
    ///
    /// 用于「发起回调不在父窗上下文里」的场景（后台任务回投、全局快捷键、共享回调）。
    /// `owner_window_id == 0` 时归属仍会建立但**不拦截任何窗**（宁可漏挡也不误挡），并告警一次。
    pub fn open_modal_view_from(&self, ui_name: &str, owner_window_id: u64, owner_view_id: ViewId) {
        Self::open_modal_view_from_impl(ui_name, owner_window_id, owner_view_id);
    }

    /// [`open_modal_view_from`](Self::open_modal_view_from) 的**无 `&self` 实体**（供单测直接调用）。
    ///
    /// 方法体只用到关联函数（`get_ui_sender` / `check_ui_is_window_root` / `supports_multi_window`），
    /// 从不触碰实例字段，故可脱离单例运行；这样  的入口守卫（视图未登记 ⇒ 同步早退、
    /// 不 `request_open` 留悬挂归属）能在无头单测里被钉死，而无需 `Application::new()` 真实初始化。
    pub(crate) fn open_modal_view_from_impl(ui_name: &str, owner_window_id: u64, owner_view_id: ViewId) {
        // 目标视图根本没登记 ⇒ 在入口处同步点名并直接返回。
        // 改造前会把 `None` 透传：`request_open` 先登记一条模态意图（父窗被挡却永等不到子窗关闭），
        // 再投 `NavigateToView` → `navigate_to_view` 深处返回 `None` 早退 ⇒ 悬挂归属 + 深处静默，
        // 正是业务「点退出无反应」最难查的形态。入口判一次即可两头都免。
        if !WidgetFactory::is_view_registered(ui_name) {
            crate::ui::widget_factory::warn_unregistered_open_modal(ui_name);
            return;
        }
        if owner_window_id == 0 {
            tracing::warn!(
                "open_modal_view_from('{ui_name}') 未给定父窗 id，模态归属无从建立（输入不会被拦截）"
            );
        }
        // 意图必须在**发起这一刻**定格：等新窗建好时焦点已落到新窗上，再取「当前活跃窗口」就取错了。
        crate::window::modal::request_open(ui_name, owner_window_id, owner_view_id);
        if let Some(sender) = Self::get_ui_sender() {
            let new_window = WidgetFactory::check_ui_is_window_root(ui_name)
                && crate::platform::supports_multi_window();
            let _ = sender.send(UiMessage::NavigateToView {
                window_id: 0,
                ui_name: ui_name.to_string(),
                new_window,
            });
        }
    }

    /// 模态子窗自报结果并关窗，父视图随即收到 `on_modal_result`。
    ///
    /// 在子窗的回调里调（如「确定」按钮）：调用方视图优先取**正在跑回调的那个视图**
    /// （task-local，多窗并发时比「当前焦点窗」准），其次回退当前活跃窗口的视图。
    /// 返回 `false` = 调用方不在模态子窗里（或子窗已不绑窗），**不会**误关普通窗口。
    ///
    /// 只想关窗不带结果请直接 [`Application::close_current_window`]：父视图同样会收到
    /// `on_modal_result`，只是 `event.text()` 为空串。
    pub fn close_modal_view_with_result(value: &str) -> bool {
        let child = crate::app::callback_pump::current_callback_view()
            .or_else(Self::get_current_view_id);
        let Some(child) = child else {
            return false;
        };
        // 先定窗再写结果：定不到窗时不留下「已写结果却永不关窗」的残局（那会把父窗永久挡死）。
        let Some(window_id) = Self::try_window_id_of_view(child) else {
            tracing::debug!("close_modal_view_with_result 未反查到视图 {child} 所在窗口，本次忽略");
            return false;
        };
        if !crate::window::modal::set_result(child, value) {
            tracing::debug!("视图 {child} 不是模态子窗，close_modal_view_with_result 不关窗");
            return false;
        }
        Self::close_window(window_id);
        true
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
            // 投递到「当前活跃（拥有焦点，无则首个）窗口」，而非固定 windows.keys().next()，
            // 避免多窗口场景把重绘打到错误窗口。已知自身 view_id 的调用方应改用
            // [`Application::request_redraw_for_view`] 精确命中所属窗口。
            if let Some(window_id) = Self::get_current_window_id() {
                let _ = sender.send(UiMessage::RenderRequest(window_id));
            }
        }
    }

    /// 精确请求**指定视图所属窗口**执行一次全量重绘。
    ///
    /// 经 `view_id → window_id`（[`Application::get_window_id_by_view_id`]）定位，只向该视图当前
    /// 挂载的窗口投递 `RenderRequest`。多窗口 / 原地导航后残留视图并存时，用它替代无上下文的
    /// [`Application::request_redraw`]，根治「重绘打到别的窗口、目标窗口没刷新」的错位。
    pub(crate) fn request_redraw_for_view(view_id: ViewId) {
        if let Some(sender) = Self::get_ui_sender()
            && let Some(window_id) = Self::get_window_id_by_view_id(view_id) {
                let _ = sender.send(UiMessage::RenderRequest(window_id));
            }
    }

    /// 精确请求**指定视图所属窗口**执行一次增量（脏区）重绘（[`Application::request_redraw_for_view`]
    /// 的增量版，投递 `RenderDirtyRequest`）。
    pub(crate) fn request_redraw_dirty_for_view(view_id: ViewId) {
        if let Some(sender) = Self::get_ui_sender()
            && let Some(window_id) = Self::get_window_id_by_view_id(view_id) {
                let _ = sender.send(UiMessage::RenderDirtyRequest(window_id));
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
            // 同 request_redraw：投递到当前活跃窗口；已知 view_id 请改用
            // [`Application::request_redraw_dirty_for_view`] 精确命中所属窗口。
            if let Some(window_id) = Self::get_current_window_id() {
                let _ = sender.send(UiMessage::RenderDirtyRequest(window_id));
            }
        }
    }

    /// 取「当前活跃窗口」呈现面的**流层注册表**（高频视频 / 摄像头帧的独立呈现通道，
    /// 语义见 [`Window::stream_hub`]）。
    ///
    /// 为什么门面开在这里而不是让应用自己碰 `Window`：窗口表藏在应用单例里、`Window` 是 core
    /// 内部结构，而视频 / 推流模块通常只握着一个 `Application`；把「按锁序取窗口」这件极易写错
    /// 的事集中一次，比让每个应用抄一遍 20 行安全。
    ///
    /// 返回 `None` 的三种情形（都不算错误，调用方回退 `Surface` 组件通路即可）：应用尚未启动、
    /// 窗口表正被导航的写锁占用（故用 `try_read`，绝不 park）、当前呈现面不支持流层
    /// （非 wgpu 后端走 trait 默认实现）。
    pub fn stream_surface(&self) -> Option<Arc<dyn StreamSurface>> {
        Self::get_current_window_id().and_then(Self::stream_surface_of_window)
    }

    /// [`Application::stream_surface`] 的**静态、零 panic** 变体：不需要 `&self`、不在
    /// 应用未起时 `unwrap` 打死线程。`Surface::attach_stream` 一类组件路径每帧可能触到，
    /// 用本入口保证「无 UI 时静默返回 None、业务自动回落 CPU 通路」。
    pub fn peek_stream_surface() -> Option<Arc<dyn StreamSurface>> {
        Self::get_current_window_id().and_then(Self::stream_surface_of_window)
    }

    /// [`Application::request_redraw_dirty`] 的**静态、零 panic** 变体：headless 单测 /
    /// 应用未起时静默不发。同 [`Application::peek_stream_surface`]，供组件路径在无 `&self`
    /// 上下文里唤醒一次脏渲染（视频帧提交后的标准唤醒步骤）。
    pub fn request_redraw_dirty_static() {
        if let Some(sender) = Self::get_ui_sender()
            && let Some(window_id) = Self::get_current_window_id() {
                let _ = sender.send(UiMessage::RenderDirtyRequest(window_id));
            }
    }

    /// 取**指定窗口**呈现面的流层注册表，语义同 [`Application::stream_surface`]（多窗按 id 精确取）。
    pub fn stream_surface_of_window(window_id: u64) -> Option<Arc<dyn StreamSurface>> {
        // 锁序铁律（见 [`Application::get_window_id_by_view_id`] 注释）：持 `windows` 读锁只摘句柄、
        // 立即释放，再 lock 窗口；反过来（持读锁去 lock 窗口）会与「持窗口锁、等 windows 写锁」的
        // 渲染线程构成 ABBA 死锁。
        let windows = Self::peek_windows()?;
        let window = {
            let guard = windows.try_read().ok()?;
            guard.get(&window_id).cloned()
        }?;
        let win = window.lock().ok()?;
        win.stream_hub()
    }

    /// [`Application::stream_surface_of_window`] 的**非阻塞**变体：窗口 Mutex 正被占用时返 `None`，
    /// 绝不在重建 / 注销的收尾处 park 等锁。
    ///
    /// 存在理由：阻塞版走 `window.lock()`，而唯一的框架内调用方是流层孤儿回收
    /// （`WidgetFactory::release_orphan_stream_layers`，`advice 10.6`），它挂在整树重建与视图注销的
    /// **收尾**——那正是本文件 `handle_window_resize` 改成「让路式取窗、拿不到就返 `false`」的同一条
    /// 纪律：顺手活计不许把主线程挂在窗口锁上，否则等于把 §10.10 的数十秒卡顿从「重建中」搬到
    /// 「重建后」。拿不到的后果仅「本轮不回收」，下一轮重建自动补做，零正确性代价。
    pub(crate) fn try_stream_surface_of_window(window_id: u64) -> Option<Arc<dyn StreamSurface>> {
        // 锁序铁律同阻塞版：持 `windows` 读锁只摘出句柄、立即释放，再对窗口 `try_lock`。
        let windows = Self::peek_windows()?;
        let window = {
            let guard = windows.try_read().ok()?;
            guard.get(&window_id).cloned()
        }?;
        let win = window.try_lock().ok()?;
        win.stream_hub()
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

    /// 运行期设置**当前活跃窗口**的渲染分辨率缩放比（「性能档」）。
    ///
    /// `scale` 为相对 OS 物理像素的渲染比例：`1.0` = 逐像素（默认）；`0.5` = 只按 1/4 像素数
    /// 光栅化 + 上传，由合成器拉伸回原尺寸——Retina 高分屏软路径（tiny-skia + softbuffer）下
    /// 光栅是单帧耗时绝对大头，降到 0.5 档可把首帧/全量帧开销压到约四分之一，代价是文字略软。
    /// 合法区间 `(0, 4]`，越界忽略（见 `UiMessage::SetRenderScale` 处理臂）。
    ///
    /// 生效路径：投递 `SetRenderScale` → UI 消息循环写 `Window::render_scale` → 复用
    /// `RenderRequest` 全量重绘（`resize_surface` 按新比例封顶缓冲尺寸）。与 DSL 属性
    /// `render-scale` 同源，后者只决定初值；输入坐标换算仍用真 `scale_factor`，与本比例无关。
    pub fn set_render_scale(&self, scale: f32) {
        if let Some(window_id) = Self::get_current_window_id() {
            self.set_window_render_scale(window_id, scale);
        }
    }

    /// 运行期设置**指定窗口**的渲染分辨率缩放比，语义同 [`Application::set_render_scale`]。
    /// 多窗口场景按 id 精确投递，避免打到非活跃窗口。
    pub fn set_window_render_scale(&self, window_id: u64, scale: f32) {
        if let Some(sender) = Self::get_ui_sender() {
            let _ = sender.send(UiMessage::SetRenderScale(window_id, scale));
        }
    }

    /// 获取「当前活跃窗口」ID：优先返回拥有键盘焦点的窗口，无焦点窗口时回退首个窗口。
    ///
    /// 旧实现固定取 `windows.keys().next()`，多窗口并存（尤其原地导航后残留视图仍挂在别的窗口）
    /// 时，无上下文的手动重绘会被投递到非活跃窗口、目标窗口不刷新。改为优先焦点窗口后，
    /// [`Application::request_redraw`] / [`Application::request_redraw_dirty`] 打在用户正在交互的窗口上。
    ///
    /// **零 panic**：headless 单测 / 应用未启动时经 `Application::peek_windows` 拿 `None` 直接返回，
    /// 不再 `get_instance().unwrap()` 打死调用线程——`stream_surface()` 一类探测型入口明确
    /// 把「应用未启动」列为合法 `None` 分支，本函数与之口径一致。
    pub fn get_current_window_id() -> Option<u64> {
        Self::get_focused_window_id().or_else(|| {
            let windows = Self::peek_windows()?;
            windows.try_read().ok()?.keys().next().copied()
        })
    }

    /// 获取「当前活跃窗口所绑定的视图 ID」。
    ///
    /// 经 `get_current_window_id`（优先焦点窗口）解析出窗口后取其 `view_id`。用于把「按 id 手动
    /// 操作画布/组件」限定到**当前视图的注册表**，根治跨全部视图命中第一个同名 id 的错乱
    /// （多窗口 / 原地导航后残留视图并存时尤甚）。
    ///
    /// 遵循本仓锁序规范：**先持 `windows` 读锁 `cloned()` 出窗口句柄并立即 drop 读锁，再 `lock()`**，
    /// 避免持读锁期间锁窗口 Mutex 与 draw/resize 路径构成 ABBA 死锁。窗口表被写锁占用（导航中）
    /// 或窗口无绑定视图时返回 `None`，调用方据此回退到全局作用域即可。
    pub(crate) fn get_current_view_id() -> Option<ViewId> {
        let window_id = Self::get_current_window_id()?;
        let window = {
            let windows = Self::get_instance().windows.try_read().ok()?;
            windows.get(&window_id).cloned()
        }?;
        let win = window.lock().ok()?;
        win.view_id
    }

    /// 获取当前窗口所绑定视图的**逻辑尺寸** `(宽, 高)`。
    ///
    /// 经由 `窗口 → view_id → ViewInfo.window_width/height` 解析，只反映**当前活跃视图**，
    /// 不受导航后残留在 `VIEW_REGISTRY` 里的旧 view 尺寸污染。用 `try_read`（非阻塞）读取窗口表，
    /// 若正被导航/重排的写锁占用则返回 `None`——调用方据此跳过本次检测即可，不会死锁。
    ///
    /// 用途见 [`WidgetFactory::view_window_size`]：固定尺寸画布的应用在 `on_update` 里比对它与上次
    /// 快照，即可在窗口 resize（最大化/拖拽）导致整树重建清空画布后，精准触发一次重绘、消除白屏。
    pub(crate) fn get_current_view_size() -> Option<(f32, f32)> {
        let windows = Self::get_instance().windows.try_read().ok()?;
        let view_id = windows.values().next()?.lock().unwrap().view_id;
        drop(windows);
        view_id.and_then(WidgetFactory::view_window_size)
    }

    /// 根据视图 ID 查找对应的窗口 ID
    ///
    /// 遵循本仓锁序规范（见 [Application::focused_window] 注释与 handle_inner_event）：
    /// **先在持 `windows` 读锁时把 `Arc<Mutex<Window>>` 句柄克隆出来并立即 drop 读锁，
    /// 再逐个 `lock()` 读取 view_id**。若在持有读锁期间对窗口 Mutex 加锁，会与「持窗口锁、
    /// 等 windows 写锁」的线程（draw / resize 路径）构成 ABBA 死锁。
    pub(crate) fn get_window_id_by_view_id(view_id: ViewId) -> Option<u64> {
        if let Some(window) = crate::ui::persistent_layer::window_of(view_id) { return Some(window); }
        let handles: Vec<(u64, Arc<std::sync::Mutex<Window>>)> = {
            let windows = Self::get_instance().windows.try_read().ok()?;
            windows.iter().map(|(id, w)| (*id, w.clone())).collect()
        };
        for (window_id, window) in handles {
            if let Ok(win) = window.lock()
                && win.view_id == Some(view_id) {
                    return Some(window_id);
                }
        }
        None
    }

    /// 零 panic 取得窗口表句柄：应用尚未初始化（headless 单测、无 UI 嵌入、`new()` 之前）时返 `None`。
    ///
    /// 存在理由：[`Self::get_instance`] 对 `APP` 直接 `unwrap`，而**探测型**调用（只想知道「现在有没有
    /// 这么个窗口」）并不要求应用已启动，一旦落在单测进程里就会把 panic 打到调用栈上、把用例打死。
    /// 探测类路径一律走本函数，拿到 `None` 就按「无从判定」降级，绝不 `unwrap`。
    pub(crate) fn peek_windows() -> Option<WindowMap> {
        unsafe { APP.as_ref().map(|app| app.windows.clone()) }
    }

    /// 根据视图 ID 查找对应的窗口 ID（**非阻塞**版，可在已持窗口锁/注册表锁的上下文里调用）
    ///
    /// 与 [`Application::get_window_id_by_view_id`] 的唯一差别在取窗口 Mutex 的方式：本函数用
    /// `try_lock()`、取表用 `try_read()`，任一环拿不到就返 `None`，**绝不 park、绝不自等**。
    ///
    /// 为何需要它：常驻层的显示门控在若干站点（`update_region` 持 `VIEW_REGISTRY` 写锁、Repeater
    /// 展开、部分渲染入口）只有 `view_id`，需反查所在窗口；而阻塞版在这些站点会同线程重入已持的
    /// 窗口锁 ⇒ 自死锁（本文件  铁律）。降级后果仅「当作未知窗口、回落进程级策略」——只会让
    /// 门控变宽松，不会错乱画面。手上确有 `window_id` 的调用点请**显式传入**而非依赖本函数。
    /// 应用未启动（[`Self::peek_windows`] 返 `None`：headless 单测、无 UI 嵌入）同样按此降级，绝不 panic。
    pub(crate) fn try_window_id_of_view(view_id: ViewId) -> Option<u64> {
        // 锁序同 `get_window_id_by_view_id`：持读锁仅摘出句柄、立即释放，再逐窗 `try_lock`。
        if let Some(window) = crate::ui::persistent_layer::window_of(view_id) { return Some(window); }
        let windows = Self::peek_windows()?;
        let handles: Vec<(u64, Arc<std::sync::Mutex<Window>>)> = {
            let windows = windows.try_read().ok()?;
            windows.iter().map(|(id, w)| (*id, w.clone())).collect()
        };
        for (window_id, window) in handles {
            if let Ok(win) = window.try_lock()
                && win.view_id == Some(view_id) {
                    return Some(window_id);
                }
        }
        None
    }

    /// 根据窗口 ID 反查其绑定的视图 ID（`get_window_id_by_view_id` 的反向）。
    ///
    /// 锁序与前者同：持 `windows` 读锁仅克隆目标 `Arc<Mutex<Window>>` 后立即释放，再锁窗口读 `view_id`。
    pub(crate) fn get_view_id_by_window_id(window_id: u64) -> Option<ViewId> {
        let handle = {
            let windows = Self::get_instance().windows.try_read().ok()?;
            windows.get(&window_id).cloned()
        };
        let window = handle?;
        window.lock().ok()?.view_id
    }

    /// 获取所有窗口 ID 的列表
    pub(crate) fn get_all_window_ids() -> Vec<u64> {
        match Self::get_instance().windows.try_read() {
            Ok(windows) => windows.keys().copied().collect(),
            Err(_) => Vec::new(),
        }
    }

    /// 获取当前拥有键盘焦点的窗口 ID（0 → None）。
    ///
    /// 零锁读取 [`Application::focused_window`] 原子量，由平台 backend 在 `Focused` 事件里维护。
    /// 旧实现遍历 windows 并 `window.lock().unwrap()` 查 `has_focus()`，会在「已持该窗口 Mutex 的
    /// 同线程调用（如 draw/回调链触发 request_redraw）」时自死锁，或与他线程构成 ABBA 死锁；
    /// 改为原子量后彻底消除该锁面，任意上下文皆可直接调用。
    pub fn get_focused_window_id() -> Option<u64> {
        let id = unsafe {
            APP.as_ref()?
                .focused_window
                .load(std::sync::atomic::Ordering::Relaxed)
        };
        if id == 0 { None } else { Some(id) }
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
    pub(crate) fn notification(title: &str, message: &str, message_type: crate::component::widget::common::MessageType, duration_ms: u64) {
        // 默认右上角，兼容旧调用；需自定义位置请走 notification_with_position。
        Self::notification_with_position(
            title,
            message,
            message_type,
            duration_ms,
            crate::component::widget::notification::NotificationPosition::TopRight,
        );
    }

    /// 显示全局通知，并指定弹出位置（六向：上/下 × 左/中/右）。
    ///
    /// # 参数
    /// - `position`: 通知相对窗口的显示位置
    pub(crate) fn notification_with_position(
        title: &str,
        message: &str,
        message_type: crate::component::widget::common::MessageType,
        duration_ms: u64,
        position: crate::component::widget::notification::NotificationPosition,
    ) {
        if let Some(sender) = Self::get_ui_sender() {
            let _ = sender.send(UiMessage::ShowNotification {
                title: title.to_string(),
                message: message.to_string(),
                message_type,
                duration_ms,
                position,
            });
        }
    }

    /// 异步处理窗口大小变化事件：重新计算布局并重建 Widget 树。
    ///
    /// 供平台 backend 使用（Resized 事件路径调用）。
    /// # 返回值（`advice 10.10` ①）
    ///
    /// `false` = 本轮**因窗口锁被占而整轮让路**，什么都没改。调用方必须把这次 resize 原封不动
    /// 留在窗口的 `pending_resize` 里（不得消费），下一拍 `RedrawRequested` 再试——这条让路是
    /// 「主线程绝不 park 在窗口锁上」的落点，也是 `main=resize-rebuild` 卡死数十秒的根因面。
    pub async fn handle_window_resize(windows: &WindowMap, window_id: u64, logical_width: f32, logical_height: f32, scale_factor: f32) -> bool {
        // 让路式取窗：不再无限期 park 在 `Mutex<Window>` 上（那是主线程与泵互相排队的现场）。
        // 但 resize 的**最终尺寸不可丢**，故保留一段**有界**重试（10 × 2ms ≈ 20ms）：
        // 恰好跨过泵的一帧常驻开销就当场做完；真撞上“整帧 present 数秒”的极端情形才放弃，
        // 由调用方重挂 pending（桌面）或等下一次 Resized（移动端）。
        let mut got_view = None;
        for _ in 0..10 {
            let Ok(windows_read) = windows.try_read() else {
                crate::common::task::sleep_ms(2).await;
                continue;
            };
            let Some(window) = windows_read.get(&window_id) else {
                return true; // 窗口已摘表：没有可重建的对象，视作完成
            };
            if let Ok(win) = window.try_lock() {
                got_view = Some(win.view_id);
                break;
            }
            crate::common::task::sleep_ms(2).await;
        }
        let Some(view_id) = got_view else { return false };
        let Some(view_id) = view_id else { return true };

        let new_width = logical_width as u32;
        let new_height = logical_height as u32;
        // 尺寸/DPI 必须写入全局 VIEW_REGISTRY（见 update_view_window_size 注释）：
        // 原先经 get_view_registry() 拿到的一次性克隆里赋值，build_widgets_for_view_sync
        // 随后仍会从全局读到旧宽度并把 widget_registry.window_width 覆盖回旧值，
        // 导致最大化后滚动条“外挂”位置停在旧窗口右边缘（视觉上落在中间区域）。
        let Some((old_width, old_height, mut components)) =
            WidgetFactory::update_view_window_size(view_id, new_width, new_height, scale_factor) else { return true };

        // 窗口大小未实际变化时，跳过昂贵的整树重建，避免 TabControl 等内部状态丢失导致布局抖动。
        //
        // 但「逻辑尺寸未变」不等于「可以整体早退」：跨屏拖动触发 DPI 变化时，Windows 会按新
        // DPI 重新计算窗口物理尺寸以保持逻辑尺寸不变（如 100%→150%，逻辑宽高不变、物理宽高
        // 变大），此时 Resized 携带的 logical_width/height 与旧值相同，size_changed 判定为
        // false；但 softbuffer 的 Surface 尺寸是按物理像素申请的，若跳过 win.draw()（内部
        // resize_surface() 会用最新的物理 inner_size() 重新 resize Surface + render），缓冲区
        // 会一直停留在旧 DPI 对应的物理尺寸上，OS/DWM 只能把这块小位图拉伸铺满新物理尺寸的
        // 窗口客户区，表现为「拖到扩展屏后文字发虚、分辨率变低」。
        // 故：逻辑尺寸未变时仍需走一次 draw()（不重建 Widget 树，仅按当前物理尺寸重画），
        // 只有连物理尺寸都未变（真正无变化的重复 Resized）才可以完全跳过。
        let size_changed = (old_width as f32 - new_width as f32).abs() > 0.5
            || (old_height as f32 - new_height as f32).abs() > 0.5;

        // 按窗门控（A 档核心）：先算出「本窗 × 本窗当前界面」的常驻层锚，空集即表示这个窗口
        // 根本不显示 rail。旧实现在下面无条件遍历全局 `currents()` 重排**全部** rail，把本窗的
        // logical_width/height 写进那条进程单例的几何里——于是「拖动 B 窗会把 A 窗的 rail 搬位/
        // 压扁」。门控后：不显示 rail 的窗口既不参与构建也不参与重排，这条串扰通道被掐断。
        let anchors = WidgetFactory::persistent_anchors_for(Some(window_id), view_id);

        if size_changed {
            // resize 的整树重建从不走 `apply_layout_bindings` 那条
            // 「解析布局绑定 → 写回具体值 → 重排」的反应式通道，直接拿 `view_info.components` 重建。
            // 若上一次该通道从未跑过（或模型在两次事件之间才变），`hidden: {{表达式}}` 仍是未解析
            // `Expression`，`is_hidden_component` 判不出隐藏 ⇒ 互斥分支（四张 `hidden: {{appt_tab != N}}`
            // 的表）在最小化→还原后整屏同显。这里在 locate **之前**复用与 NavigateToView 同一套
            // RE-SYNC 清单（同 `layout_bindings` / `eval_binding_expr` / `substitute_layout_attrs`），
            // 把布局绑定按当前模型解析回具体值，隐藏件即在几何阶段被截断为零尺寸。
            WidgetFactory::resolve_layout_bindings_for_rebuild(view_id, &mut components);

            // 有常驻层：内容按合成可用区（多边/角落叠加）定位再平移让位，两层矩形不相交。
            // 改用 LayerAnchor 集合，四边条带（Edge）与占用型角落（Corner）统一内缩。
            let new_layouts = if anchors.is_empty() {
                huiyu_gui_ui::tree::locate::locate_with_size(
                    &components, logical_width as u32, logical_height as u32
                )
            } else {
                let (dx, dy, aw, ah) =
                    crate::ui::persistent_layer::content_area(&anchors, logical_width, logical_height);
                let mut l = huiyu_gui_ui::tree::locate::locate_with_size(
                    &components, aw.max(1.0) as u32, ah.max(1.0) as u32
                );
                crate::ui::persistent_layer::inset_layouts_multi(&mut l, (dx, dy));
                l
            };

            WidgetFactory::build_widgets_for_view_sync(view_id, &components, &new_layouts);

            // 以下整段只在「本窗确实显示 rail」时执行：空锚与「本窗无常驻层」同义，跳过即不会
            // 拿本窗尺寸去重排一条与本窗无关的 rail（串扰修复的落点）。
            if !anchors.is_empty() {
                // 常驻层惰性构建：首次有真实窗口尺寸时按本窗大小建 RailView（已建则幂等早退）。
                WidgetFactory::ensure_persistent_layer(Some(window_id), Some(view_id), new_width, new_height).await;
                // 常驻层随新窗重排自身条带/角落布局（不内缩，按 resolved_rect 定位）。
                // 多例：逐条按各自 anchor 落位全部已构建常驻层。
                // 落位矩形经 resolved_rect（水平带让出左右角落、角落块内移避让边带），
                // 与 ensure 构建期一致，保证 resize 后各 rail 互不相交、且与内缩后的内容矩形也不相交。
                crate::ui::persistent_layer::update_window_size(window_id, logical_width, logical_height);
                let rail_anchors = crate::ui::persistent_layer::anchors_for(Some(window_id));
                for layer in crate::ui::persistent_layer::built_for(Some(window_id)) {
                    if let Some(rail_components) = WidgetFactory::get_view_components(layer.view_id) {
                        let (rx, ry, rw, rh) =
                            crate::ui::persistent_layer::resolved_rect(&layer.anchor, &rail_anchors, logical_width, logical_height);
                        let mut rail_layouts = huiyu_gui_ui::tree::locate::locate_with_size(
                            &rail_components, rw.max(1.0) as u32, rh.max(1.0) as u32
                        );
                        crate::ui::persistent_layer::place_rail_layouts_at(&mut rail_layouts, rx, ry);
                        WidgetFactory::build_widgets_for_view_sync(layer.view_id, &rail_components, &rail_layouts);
                    }
                }

                // 与导航路径（handle_inner_event::Navigate 分支的 sync_persistent_active_for）对齐：resize 的整树
                // 重建会重置 rail 按钮的 active 高亮，而上面的 rail 重建循环只重排几何、不重落高亮。此处按
                // 当前内容视图 ui_name 补同步一次，修复「停在保留界面 A 改变窗大小后 rail 空壳（高亮丢失）」。
                // view_ui_name 仅瞬时取 VIEW_REGISTRY 读锁（此处无任何锁持有）；同步同样按窗门控，对非
                // 导航型 ui_name（rail_active_key 未命中）自动早退，零回归。
                if let Some(ui_name) = WidgetFactory::view_ui_name(view_id) {
                    WidgetFactory::sync_persistent_active_for(Some(window_id), &ui_name);
                }
            }
        }

        // 关键顺序：先让视图按新尺寸重绘自渲染画布（Canvas/Chart/Surface），再整幅 draw()/present。
        // build_widgets_for_view_sync 已清空画布 shapes；on_dirty_update → View::on_update →
        // paint_all 依据新的窗口逻辑尺寸（get_current_view_size 比对 painted_w/h 命中 canvas_resize）
        // 重新登记画布 shapes，但它只「标脏 + 登记需全量渲染」，真正的光栅化与提交仍由后续渲染完成。
        // 故必须在 win.draw() 之前调用：draw() 内的 render_tree_for_view_sync 才能把画布内容连同其余
        // 组件一并光栅化，在同一次 present 里整幅提交。若像旧写法那样放在 draw() 之后，draw() 会先
        // present 一帧「无画布内容」的白屏，画布须等下一次无关重绘（OS 事件 / 100ms 定时器）才补上，
        // 表现为最大化/还原时约 1s 的白屏闪现。
        WidgetFactory::on_dirty_update(view_id).await;

        // 收尾整幅 draw()：**让路式取窗**（`advice 10.10` ①）。
        //
        // 这里原来是 `windows.read().await` + `window.lock().unwrap()`：resize 路径因此会
        // park 在窗口锁上，而 UI 泵正为同一扇窗做脏渲染/present（大窗上单帧几十毫秒到数秒），
        // 于是主线程的 `main=resize-rebuild` 与泵的 `on_render_tick` 互相排队数秒~数十秒
        // （看门狗 11 份 dump 的共同现场）。
        //
        // 拿不到锁的正确处置不是等，而是「这一帧让给别人、自己登记补投」：本函数的重建结果
        // 已落在 `VIEW_REGISTRY`（新组件树 + 新布局），泵那一帧读到的就是新树；但它的脏判定
        // 可能早于本次重建，故补投一次**全量** `RenderRequest` 兜底，确保新树被整幅画出来。
        // 顺序上也安全：补投一定晚于本次重建。
        let drawn = match windows.try_read() {
            Ok(windows_read) => match windows_read.get(&window_id) {
                Some(window) => match window.try_lock() {
                    Ok(mut win) => {
                        // 无论逻辑尺寸是否变化，都要按当前物理 inner_size() 重新 resize_surface + draw，
                        // 保证缓冲区物理尺寸与 OS 侧窗口客户区严格一致（DPI 变化后尤为关键，见上方注释）。
                        win.draw();
                        true
                    }
                    Err(_) => false,
                },
                None => true, // 窗口已摘表：没有可画的了
            },
            Err(_) => false,
        };
        if !drawn {
            Self::defer_window_render(window_id, true);
        }
        true
    }

    /// 把 winit 按键 + 修饰键快照组装成 [`Shortcut`] 枚举：修饰键与基础键都强类型化，
    /// 前缀顺序由 `Shortcut::Display` 统一为 Ctrl+Shift+Alt+（如 `Ctrl+Shift+d`）。
    /// 无修饰键时产出 `Shortcut::Key(...)`，规范编码即纯键名，与旧行为一致。
    /// 仅用于事件通道；组件编辑命令通道（handle_key_event/handle_char_input）仍走原名。
    fn combo_key(key: &Key, mods: KeyMods) -> Option<Shortcut> {
        let base: Option<ShortcutKey> = if let Some(k) = named_shortcut_key(key) {
            Some(k)
        } else if let Some(f) = function_key_number(key) {
            // F1–F12 功能键：与 DOM keydown.key 语义对齐（to_text 对功能键返回空）
            Some(ShortcutKey::F(f))
        } else if let Some(t) = key.to_text().and_then(|t| t.chars().find(|c| !c.is_control())) {
            // 常规可打印字符（Ctrl/Shift 组合下 logical_key 仍为 Character）
            Some(ShortcutKey::Char(t.to_ascii_lowercase()))
        } else if let Key::Unidentified(NativeKey::Windows(vk)) = key {
            // AltGr(Ctrl+Alt) 会把字母/数字吞成 Unidentified，但 Windows VK 码仍在
            // NativeKey::Windows(vk)，据此还原基础键名，使 Ctrl+Alt+<字母/数字> 组合也能拼出 combo。
            Self::base_from_windows_vk(*vk as u64)
        } else {
            None
        };
        base.map(|k| Shortcut::new(k, mods.ctrl, mods.shift, mods.alt))
    }

    /// 由 Windows 虚拟键码还原基础键（覆盖 A–Z 与 0–9，其余返回 None）。
    /// 专用于 AltGr(Ctrl+Alt) 下 `logical_key` 退化为 Unidentified 时的组合键兑底还原。
    fn base_from_windows_vk(raw: u64) -> Option<ShortcutKey> {
        let ch = match raw {
            0x30..=0x39 => (b'0' + (raw - 0x30) as u8) as char,
            0x41..=0x5A => (b'a' + (raw - 0x41) as u8) as char,
            _ => return None,
        };
        Some(ShortcutKey::Char(ch))
    }

    /// 应用级全局热键派发（`advice §8.2`）：对全部存活视图里**登记了该编码**的那些逐个派发。
    ///
    /// 不按「收到按键的窗口」收窄——全局键的语义是应用级：模态子窗（设置框）开着时按键全进子窗，
    /// 若仍按窗口归属派发，父窗的 `Ctrl+M` 之类就会整条静默丢弃（run5 就据此误判「热键坏了」）。
    /// 未命中任何视图时留一条 `debug`：热键「按了没反应」时首先该能分清「没绑定」与「没派发」。
    async fn dispatch_global_key_app_level(key: &Shortcut, ty: EventType) -> usize {
        let mut fired = 0usize;
        for vid in WidgetFactory::global_key_views(key, ty) {
            let Some(registry) = WidgetFactory::get_widget_registry_sync(vid) else { continue };
            // 锁内只产事件，出锁再 `await` 派发（锁序铁律：不得持 widget 锁跨 await）。
            let events = {
                let mut reg = match registry.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                reg.dispatch_global_key(key, ty)
            };
            for ev in events {
                fired += 1;
                WidgetFactory::dispatch_event(vid, ev).await;
            }
        }
        if fired == 0 {
            tracing::debug!("全局键 {key}（{ty:?}）未在任何存活视图登记，按未绑定处理");
        }
        fired
    }

    /// 失配收尾：向窗口当前视图及收件常驻层中仍处于按下/拖拽态的组件补发一次 `@mouseup`
    /// （计划 P0-3）。正常抬起路径已复位相关状态，故不会双发。
    async fn finish_dangling_gestures(window_id: u64, view_id: Option<u64>) {
        let Some(view_id) = view_id else { return; };
        let mut targets: Vec<(u64, Vec<Event>)> = Vec::new();
        if let Some(reg) = WidgetFactory::get_widget_registry_sync(view_id) {
            let events = { reg.lock().unwrap().finish_dangling_mouse_gesture() };
            if !events.is_empty() {
                targets.push((view_id, events));
            }
        }
        for rail_id in WidgetFactory::event_recipient_ids_for(Some(window_id), view_id) {
            if rail_id == view_id {
                continue;
            }
            if let Some(reg) = WidgetFactory::get_widget_registry_sync(rail_id) {
                let events = { reg.lock().unwrap().finish_dangling_mouse_gesture() };
                if !events.is_empty() {
                    targets.push((rail_id, events));
                }
            }
        }
        for (target_view_id, events) in targets {
            for ev in events {
                WidgetFactory::dispatch_event(target_view_id, ev).await;
            }
        }
    }

    /// 异步处理内部事件（鼠标点击/释放/移动、键盘输入、滚轮等）
    async fn handle_inner_event(windows: &WindowMap, window_id: u64, event: InnerEvent) {
        // **advice §8.2**：应用级全局热键先于模态挡板处理——全局键不是「某个窗口的键盘正文输入」，
        // 挡板该拦的是落到父窗的鼠标/编辑类输入，不该把热键一并吞成静默丢弃。
        match &event {
            InnerEvent::KeyPressEvent(_, key, mods) => {
                if let Some(combo) = Self::combo_key(key, *mods) {
                    Self::dispatch_global_key_app_level(&combo, EventType::GlobalKeyDown).await;
                }
            }
            InnerEvent::KeyReleaseEvent(_, key, mods) => {
                if let Some(combo) = Self::combo_key(key, *mods) {
                    Self::dispatch_global_key_app_level(&combo, EventType::GlobalKeyUp).await;
                }
            }
            _ => {}
        }
        // 跨窗模态的**输入拦截唯一漏斗**。本窗正被某个模态子窗
        // 挡住时，鼠标/键盘/滚轮/拖拽/悬停一律吞掉（画面照旧渲染，不灰显、不弹提示）。
        // 放在 match 之前而不是逐臂加守卫：InnerEvent 有二十余个变体，逐臂漏一个就是一个洞。
        // 判据含惰性清账（子视图已注销的归属就地摘除），故父窗不会被子窗的残骸永久挡死。
        if crate::window::modal::is_input_blocked(window_id) {
            return;
        }
        match event {
            InnerEvent::MousePressedEvent(_, mouse, pos) => {
                let mut widget_events: Vec<Event> = Vec::new();
                // 常驻层（Rail）派发结果单独收集：其 @click 回调需以各自的 rail_id 作 view_id 触发。
                // 多例：以 (rail_id, Event) 形式收集，触发时按事件来源视图分发。
                let mut rail_events: Vec<(u64, Event)> = Vec::new();
                {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);
                    
                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };

                        // 双轨分派：拦截型覆盖层命中 → 只派发该层（F1 命中优先，其矩形可
                        // 与内容重叠，不能再走双发）；未命中 → 贴边/角落照旧「不相交双发」，
                        // 装饰穿透层剔除收件（F3）。
                        // 命中查询同样走**按窗门控**入口：本窗不显示常驻层时恒返 `None`，否则那条
                        // 进程单例 rail 会在「已关掉 rail 的窗口」里按绝对坐标吞掉落在其矩形内的按下。
                        let blocking_hit = WidgetFactory::blocking_overlay_hit_for(Some(window_id), view_id, pos.x, pos.y);

                        if let Some(overlay_id) = blocking_hit {
                            // F1：条带区点击只触发该覆盖层 rail，内容层与其它层收不到按下。
                            if let Some(rail_registry) = WidgetFactory::get_widget_registry_sync(overlay_id) {
                                let mut win = window.lock().unwrap();
                                let mut registry = rail_registry.lock().unwrap();
                                let evs = if mouse == Mouse::Right {
                                    registry.handle_context_menu(pos.x, pos.y)
                                } else {
                                    registry.handle_mouse_click(pos.x, pos.y, win.render.as_mut())
                                };
                                rail_events.extend(evs.into_iter().map(|ev| (overlay_id, ev)));
                            }
                            // F3 拦截副作用补齐：双发模式下内容层也收到按下、会顺带失焦；独占通道
                            // 不经过内容按下链，故此处仍清除内容聚焦输入/展开态（右键不 blur，与既有语义一致）。
                            // 锁序参照本文件 MouseClickEvent 分支：仅锁 registry、不反向拿 window。
                            if mouse != Mouse::Right
                                && let Some(view_id) = view_id
                                    && let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                        let mut registry = widget_registry.lock().unwrap();
                                        let mut blur_events = registry.blur_focus_for_overlay_press_at(pos.x, pos.y);
                                        if !blur_events.is_empty() {
                                            registry.run_form_validation(&mut blur_events);
                                            registry.update_ime_mode();
                                        }
                                        widget_events = blur_events;
                                    }
                        } else {
                        if let Some(view_id) = view_id
                            && let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                // 统一锁序为 window → widget_registry：与主线程 win.draw()/render_dirty_window
                                // 及 RenderRequest 路径一致。若先锁 widget 再锁 window，会与「焦点恢复/任务栏
                                // 还原/鼠标移入/resize 触发的全量 draw()（持 window 等 widget）」形成 ABBA 死锁，
                                // 表现为切走再回来或拖拽窗口大小时整个窗口无响应。
                                let mut win = window.lock().unwrap();
                                let mut registry = widget_registry.lock().unwrap();
                                // 右键不进左键交互链（不展开下拉/不聚焦/不按压按钮），
                                // 仅对命中组件派发 @contextmenu（value="x,y" 窗口坐标）
                                widget_events = if mouse == Mouse::Right {
                                    registry.handle_context_menu(pos.x, pos.y)
                                } else {
                                    registry.handle_mouse_click(pos.x, pos.y, win.render.as_mut())
                                };
                                // （Option C）：把本次命中事件按父链「自内向外」补齐祖先同型
                                // 事件（顶层嵌套布局容器的 @click 由此才能在后代命中时被连带派发），
                                // 途中遇 stop_propagation 或源件配了阻断即停止上抛。仅走主表父链的件
                                // 会补齐；宿主内部件（ScrollView/Dialog/Splitter 页内件）不进本表、无父链，
                                // 其冒泡仍由各自 take_pending_events 承担（无双轨）。放在表单校验之前，
                                // 使补出的祖先事件不重复参与 Blur/Change 校验；无父链页面 bubble_events 内即短路。
                                widget_events = registry.bubble_events(widget_events);
                                // 失焦触发的 Blur/Change 事件需驱动表单自动校验
                                registry.run_form_validation(&mut widget_events);
                                // 点击可能改变聚焦输入（Input/TextArea/RichEditor），重扫写入
                                // ime_mode 信号供 Android backend 弹/收软键盘（非 android 零开销）。
                                registry.update_ime_mode();
                                // 点击重定位光标后同步上报 OS 输入法候选窗
                                // （此处 window 与 registry 均已持锁，锁序 window→registry 天然满足）。
                                registry.refresh_ime_cursor_area(win.render.as_ref(), &win);
                            }

                        // 常驻层双发：与内容层用同一无符号坐标同时向 rail registry 派发。
                        // 两层 widget 矩形在停靠轴（x）严格不相交，只有真正命中的那层产事件、不会双触发。
                        // 多例：逐条向全部收件常驻层派发，事件按来源 rail_id 收集。
                        // 收件集合剔除装饰穿透型覆盖层（不吃鼠标，见 [`event_recipient_ids`]）。
                        if mouse != Mouse::Right {
                            // 门控版收件集：按「本窗 × 内容界面」保留策略剔除 rail；view_id 为 None（无内容视图）
                            // 时回退非门控全集，与引入门控前逐字节一致（零回归）。
                            let rail_recipients = view_id
                                .map(|v| WidgetFactory::event_recipient_ids_for(Some(window_id), v))
                                .unwrap_or_else(crate::ui::persistent_layer::event_recipient_ids);
                            for rail_id in rail_recipients {
                                if let Some(rail_registry) = WidgetFactory::get_widget_registry_sync(rail_id) {
                                    let mut win = window.lock().unwrap();
                                    let mut registry = rail_registry.lock().unwrap();
                                    for ev in registry.handle_mouse_click(pos.x, pos.y, win.render.as_mut()) {
                                        rail_events.push((rail_id, ev));
                                    }
                                }
                            }
                        }
                        }
                        
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
                
                let had_content_click = !widget_events.is_empty();
                if had_content_click {
                    let windows_read = windows.read().await;
                    let window = windows_read.get(&window_id).cloned();
                    drop(windows_read);

                    if let Some(window) = window {
                        let view_id = {
                            let win = window.lock().unwrap();
                            win.view_id
                        };

                        if let Some(view_id) = view_id {
                            let mut any_handler_ran_inline = false;
                            // 开链前复位「即时阻断」标志，防上一次交互的置位泄漏到本次。
                            WidgetFactory::reset_current_propagation_stop();
                            for widget_event in widget_events {
                                if matches!(
                                    WidgetFactory::dispatch_event_status(view_id, widget_event).await,
                                    crate::ui::widget_factory::DispatchOutcome::RanInline
                                ) {
                                    any_handler_ran_inline = true;
                                }
                                // 某层回调体内调用 `global_api::stop_current_propagation()`
                                // 即置位，本链剩余（更外层祖先）事件不再派发。仅串行兜底路径能即时读到
                                // （并发回调路径祖先已先行入队），确定性阻断请用配置通道（见 bubble_events）。
                                if WidgetFactory::is_current_propagation_stopped() {
                                    break;
                                }
                            }
                            // 点击回调可能增删/替换了数据绑定字段（Table/List/Tree/Cascader 的行 Vec 模型），
                            // dispatch_event 仅回推 {{}} 属性绑定（文本/值），不覆盖 `data:` 行数据，故要补
                            // 一次 sync_view_data 把最新模型行数据重新注入组件（与 UpdateRegion 路径一致）。
                            //
                            // ⚠ Phase 2 起「回调后收尾」已归回调任务自己（`callback_pump::run_round`），
                            // 本步因此**只在串行兜底路径**（无 TaskOps 槽位，回调已就地跑完）执行：事件
                            // 已入队时在此同步，做的全是「回调前」的模型——白付一次整表全量回灌，还会把
                            // 目标组件标脏、逼出紧随其后那一帧陈旧重绘（曾是点击卡顿的来源之一）。
                            if any_handler_ran_inline {
                                WidgetFactory::sync_view_data(view_id).await;
                            }
                        }
                    }
                }

                // 常驻层 @click 回调以其来源 rail_id 作 view_id 触发（回调在各 rail 的 ViewInfo.callback_handlers 内）。
                // 多例：事件已随来源 rail_id 收集，逐条按其视图触发。
                let had_rail_click = !rail_events.is_empty();
                if had_rail_click {
                    for (rail_id, rail_event) in rail_events {
                        WidgetFactory::dispatch_event(rail_id, rail_event).await;
                    }
                }

                if had_content_click || had_rail_click {
                    // 回调（含导航）可能修改了组件状态（如 show_popup/show_dialog），需要再次渲染
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            InnerEvent::MouseClickEvent(_, mouse, _pos) => {
                // 抬起后的点击提交：对本次手势中被轻点（触屏）/按下（桌面）命中的 List 项
                // 落定选中并派发 @click。List 的按下只记录 pending，真正提交在此发生——
                // 触屏拖动滚动不会产生 MouseClickEvent（Android backend 仅在总位移小于轻点
                // 阈值时才发），故滚动不会误触条目点击；桌面按下即发该事件，提交时机与新
                // 的“按下即选中”等效，行为不变。
                // 仅左键提交：List 为左键交互；右键不经按下处理、不会记录新 pending，若不
                // 限定则会提交上一次左键滚动残留的陈旧 pending（桌面右键也会发 MouseClickEvent）。
                if mouse == Mouse::Left {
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
                        if let Some(view_id) = view_id
                            && let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                // 仅锁 registry（提交不需 render/window）；guard 在本块内释放，
                                // 随后的 render_dirty_window 重新按 window→registry 锁序取锁，无 ABBA。
                                let mut registry = widget_registry.lock().unwrap();
                                widget_events = registry.commit_pending_list_clicks();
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
                            let mut any_handler_ran_inline = false;
                            for widget_event in widget_events {
                                if matches!(
                                    WidgetFactory::dispatch_event_status(view_id, widget_event).await,
                                    crate::ui::widget_factory::DispatchOutcome::RanInline
                                ) {
                                    any_handler_ran_inline = true;
                                }
                            }
                            // @click 回调可能修改 List 行数据模型，补一次 sync_view_data 重新注入。
                            // 门控理由同上（按下派发处）：已入队的事件在此同步只会同步到「回调前」的模型。
                            if any_handler_ran_inline {
                                WidgetFactory::sync_view_data(view_id).await;
                            }
                        }
                    }
                    Self::render_dirty_window(windows, window_id).await;
                }
                }
            }
            InnerEvent::MouseCancelEvent(_) => {
                // 窗口失焦/被遮挡/视图切换导致抬起丢失：清拖拽广播标志，并向当前视图与收件
                // 常驻层中仍处于按下/拖拽态的组件补发一次收尾（@mouseup），避免拖拽批次残留。
                Self::get_instance()
                    .pointer_drag_active
                    .store(false, std::sync::atomic::Ordering::Relaxed);
                let view_id = {
                    let windows_read = windows.read().await;
                    windows_read.get(&window_id).and_then(|w| w.lock().unwrap().view_id)
                };
                Self::finish_dangling_gestures(window_id, view_id).await;
                Self::render_dirty_window(windows, window_id).await;
            }
            InnerEvent::MouseReleaseEvent(_, _mouse, pos) => {
                // 一次按下-拖动-抬起序列结束，清除拖拽态广播标志
                Self::get_instance()
                    .pointer_drag_active
                    .store(false, std::sync::atomic::Ordering::Relaxed);
                let windows_read = windows.read().await;
                let window = windows_read.get(&window_id).cloned();
                drop(windows_read);
                
                if let Some(window) = window {
                    let view_id = {
                        let win = window.lock().unwrap();
                        win.view_id
                    };
                    
                    let mut widget_events = Vec::new();
                    // 框架已自动完成的同源行重排 `(组件 id, from, to)`，需在本次抬起收尾时回写模型。
                    let mut dnd_reorder: Option<(u64, usize, usize)> = None;
                    let mut cursor_applied = false;
                    if let Some(view_id) = view_id {
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            // 统一锁序 window → widget_registry，避免与全量 draw() 形成 ABBA 死锁
                            let mut win = window.lock().unwrap();
                            let mut registry = widget_registry.lock().unwrap();
                            widget_events = registry.handle_mouse_release(pos.x, pos.y, win.render.as_mut());
                            dnd_reorder = registry.take_dnd_reorder();
                            // 抬起后若无后续移动，也须把光标从 col/row-resize 恢复默认
                            if let Some(shape) = registry.take_cursor_change() {
                                win.set_cursor_shape(shape);
                                cursor_applied = true;
                            }
                        }

                        // 常驻层 release 双发：清除 rail 按钮在按下时置起的 pressed 态（矩形不相交，不会误命内容）。
                        // 常驻层自己的行重排按其来源 rail_id 回写（回调与模型都在该视图内）。
                        // 锁序铁律：不得持 rail 的 std Mutex 去拿 VIEW_REGISTRY/视图 AsyncMutex（会与
                        // sync_view_data 的 VIEW → view → widget 顺序反接），故先收集、跳出循环后再回写。
                        // 多例：向全部收件常驻层派发抬起（含拦截覆盖层——其按下独占时抬起
                        // 必须能回到该层收尾）；内容层抬起**不门控**：手势起于内容、拖入覆盖区后
                        // 仍需无条件送达结束拖拽（release 不产新按下，无双触发风险）。
                        // 装饰穿透层不收件（它从未按下/拖拽，无需收尾）。
                        let mut rail_reorders: Vec<(ViewId, u64, usize, usize)> = Vec::new();
                        // 常驻层把手：抬起时排出的「改停靠位 / 改条带厚度」请求（同样先收集后落地）。
                        let mut rail_layer_requests: Vec<crate::ui::persistent_layer::LayerDragRequest> = Vec::new();
                        for rail_id in WidgetFactory::event_recipient_ids_for(Some(window_id), view_id) {
                            if let Some(rail_registry) = WidgetFactory::get_widget_registry_sync(rail_id) {
                                let mut win = window.lock().unwrap();
                                let mut registry = rail_registry.lock().unwrap();
                                let _ = registry.handle_mouse_release(pos.x, pos.y, win.render.as_mut());
                                let rail_cursor = registry.take_cursor_change();
                                if !cursor_applied
                                    && let Some(shape) = rail_cursor {
                                        win.set_cursor_shape(shape);
                                        cursor_applied = true;
                                    }
                                if let Some((wid, from, to)) = registry.take_dnd_reorder() {
                                    rail_reorders.push((rail_id, wid, from, to));
                                }
                                if let Some(req) = registry.take_dnd_layer() {
                                    rail_layer_requests.push(req);
                                }
                            }
                        }
                        for (rail_id, wid, from, to) in rail_reorders {
                            WidgetFactory::reorder_view_bound_items(rail_id, wid, from, to).await;
                        }
                        // 把手拖放落地：先把请求写进停靠表（纯改全局 static 表，不涉锁序），
                        // 确实变了才重排——沿用 resize 那条同源通路（内容内缩 + 各 rail 落位 + 整树重建），
                        // 末尾的 render_dirty_window 因已被请过全量渲染而清掉搬家后的旧像素。
                        if !rail_layer_requests.is_empty()
                            && let Some((win_w, win_h)) = WidgetFactory::view_window_size(view_id) {
                                let mut dock_changed = false;
                                for req in &rail_layer_requests {
                                    if crate::ui::persistent_layer::apply_layer_drag_for(Some(window_id), req, win_w, win_h) {
                                        dock_changed = true;
                                    }
                                }
                                if dock_changed {
                                    // 重排带上窗口 id：本窗不显示 rail 时只重排内容，不把把手拖出的几何
                                    // 写进共享的单例 rail（与 resize 串扰同源）。
                                    WidgetFactory::relayout_persistent_layers(Some(window_id), view_id, win_w as u32, win_h as u32).await;
                                }
                            }
                        
                        WidgetFactory::sync_bindings_to_view(view_id).await;
                        
                        if !widget_events.is_empty() {
                            for widget_event in widget_events {
                                WidgetFactory::dispatch_event(view_id, widget_event).await;
                            }
                        }

                        // 同源拖拽重排回写模型：组件内已按 from→to 换序，模型同步同一步移动，
                        // 否则后续任何一次数据同步都会把视图拽回旧顺序。不重跑 sync_view_data（原因见该方法注释）。
                        if let Some((wid, from, to)) = dnd_reorder {
                            WidgetFactory::reorder_view_bound_items(view_id, wid, from, to).await;
                        }
                    }
                    
                    Self::render_dirty_window(windows, window_id).await;
                }
            }
            InnerEvent::MouseMoveEvent(_, pos) => {
                // S7：标记输入入队时刻，供本次渲染链量「入队→渲染返回」的端到端延迟。
                crate::common::perf::mark_input_enqueued();
                let windows_read = windows.read().await;
                let window = windows_read.get(&window_id).cloned();
                drop(windows_read);

                if let Some(window) = window {
                    let view_id = {
                        let win = window.lock().unwrap();
                        win.view_id
                    };

                    let mut drag_events: Vec<crate::event::event::Event> = Vec::new();
                    // 常驻层拖拽事件（按来源 rail_id 收集，与按下路径同形）。
                    let mut rail_drag_events: Vec<(ViewId, crate::event::event::Event)> = Vec::new();
                    // 本轮是否已向窗口应用过光标形状变化（内容层优先，常驻层次之）。
                    let mut cursor_applied = false;

                    // 双轨（移动路径）：拦截型覆盖层命中时悬停/拖拽只派发该层（F3 拦截下
                    // hover 不得穿透喂养被覆盖内容）。但**手势拖拽进行中不门控**：拖拽链（含 rail
                    // 把手改厚度/换边）需跨矩形边界连续喂放到抬起为止，此时走双发也不改手势提交
                    // 语义（各注册表自持拖拽态，未按下则不产拖拽）。
                    let drag_in_progress = Self::get_instance()
                        .pointer_drag_active
                        .load(std::sync::atomic::Ordering::Relaxed);
                    let blocking_hit = if drag_in_progress {
                        None
                    } else {
                        WidgetFactory::blocking_overlay_hit_for(Some(window_id), view_id, pos.x, pos.y)
                    };

                    if let Some(overlay_id) = blocking_hit {
                        // F1 命中优先：悬停/拖拽归该覆盖层 rail，内容层与其它层本轮收不到。
                        if let Some(rail_registry) = WidgetFactory::get_widget_registry_sync(overlay_id) {
                            let mut win = window.lock().unwrap();
                            let mut registry = rail_registry.lock().unwrap();
                            let (dragging, evs) = registry.handle_mouse_drag(pos.x, pos.y, win.render.as_mut());
                            rail_drag_events.extend(evs.into_iter().map(|ev| (overlay_id, ev)));
                            if !dragging {
                                rail_drag_events.extend(
                                    registry.handle_mouse_move(pos.x, pos.y)
                                        .into_iter().map(|ev| (overlay_id, ev)),
                                );
                            }
                            if let Some(shape) = registry.take_cursor_change() {
                                win.set_cursor_shape(shape);
                            }
                            // 触屏门控：覆盖层内起拖同样要放行后续 Moved（把手拖拽跨出矩形后
                            // drag_in_progress 为真，改走双发分支继续喂该层的拖拽链）。
                            if dragging {
                                Self::get_instance()
                                    .pointer_drag_active
                                    .store(true, std::sync::atomic::Ordering::Relaxed);
                            }
                        }
                    } else if let Some(view_id) = view_id {
                        // 真实件档 GridView 的注入窗口同步（拖滚动条这条腿），声明在块外
                        // 是为了让 `expand_grid_content` 落在 `win` / `registry` 两把锁都放开之后。
                        let mut grid_rebake: Vec<u64> = Vec::new();
                        if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                            // 统一锁序 window → widget_registry，避免与全量 draw() 形成 ABBA 死锁
                            let mut win = window.lock().unwrap();
                            // 合并为单次锁：同时处理 drag 和 move，避免双重锁开销
                            let mut registry = widget_registry.lock().unwrap();
                            let (dragging, evs) = registry.handle_mouse_drag(pos.x, pos.y, win.render.as_mut());
                            drag_events = evs;
                            let is_dragging = dragging;
                            // 广播拖拽态供触屏 backend 判定后续 Moved 是否仍需下发移动事件
                            //（触屏无 hover 语义，非拖拽时移动事件只用于刷 hover，可省）。
                            Self::get_instance()
                                .pointer_drag_active
                                .store(is_dragging, std::sync::atomic::Ordering::Relaxed);
                            // 拖拽滚动期间跳过 handle_mouse_move（无需更新 hover 状态）
                            if !is_dragging {
                                // 移动路径同样会上抛内容宿主子件冒泡的事件（Tab 页内 Splitter
                                // 拖条的实时 @input / 抬起 @change），与拖拽事件同路派发。
                                drag_events.extend(registry.handle_mouse_move(pos.x, pos.y));
                            }
                            // 本轮光标形状意图有变化则落给窗口（分隔条悬停/拖拽 → col/row-resize，
                            // 离开则回落默认）；去重在注册表完成，拖拽中不调移动也不改变该值。
                            if let Some(shape) = registry.take_cursor_change() {
                                win.set_cursor_shape(shape);
                                cursor_applied = true;
                            }
                            // 网格自带的滚动条滑块是在这条拖拽链上改 `scroll_offset` 的
                            //（`GridView::handle_mouse_drag`），滚轮臂看不到，故同口径再同步一次。
                            // 绝大多数页面没有真实件档网格：本调用只付一次注册表遍历，Idle 直接空表返回。
                            grid_rebake = registry.sync_grid_cells();
                            drop(registry);
                        }
                        // 同滚轮臂的锁序口径：重建要取 VIEW_REGISTRY 写锁，必须等 `win`（window 锁）
                        // 与 registry 都随上面的块结束而释放，且仍要在下面 `render_dirty_window` 之前。
                        if !grid_rebake.is_empty() {
                            WidgetFactory::expand_grid_content(view_id, &grid_rebake);
                        }

                        // 常驻层 move 双发：更新 rail 按钮 hover 态（active 优先级压过 hover，不破坏当前项高亮）。
                        // 多例：向全部收件常驻层派发移动（剔除装饰穿透层）。
                        // 常驻层同样要喂**拖拽链**——DnD 总线由注册表内部鼠标链自驱，只发 move
                        // 的话 rail 里的把手（改停靠位/改厚度）永远越不过起拖阈值，抬起时也排不出请求。
                        // 锁序同按下/抬起：window → widget_registry；拖拽进行中不再刷 hover（与内容层一致）。
                        let mut rail_dragging_now = false;
                        for rail_id in WidgetFactory::event_recipient_ids_for(Some(window_id), view_id) {
                            if let Some(rail_registry) = WidgetFactory::get_widget_registry_sync(rail_id) {
                                let mut win = window.lock().unwrap();
                                let mut registry = rail_registry.lock().unwrap();
                                let (dragging, evs) = registry.handle_mouse_drag(pos.x, pos.y, win.render.as_mut());
                                rail_dragging_now |= dragging;
                                rail_drag_events.extend(evs.into_iter().map(|ev| (rail_id, ev)));
                                if !dragging {
                                    rail_drag_events.extend(
                                        registry.handle_mouse_move(pos.x, pos.y)
                                            .into_iter().map(|ev| (rail_id, ev)),
                                    );
                                }
                                // 常驻层同样汇总光标意图（rail 里的分隔条）；无论是否应用都要取出，
                                // 以保持该注册表的去重快照与实际一致。内容层本轮有变化时内容优先。
                                let rail_cursor = registry.take_cursor_change();
                                if !cursor_applied
                                    && let Some(shape) = rail_cursor {
                                        win.set_cursor_shape(shape);
                                        cursor_applied = true;
                                    }
                            }
                        }
                        // 触屏门控：内容层或常驻层任一处于拖拽中都要放行后续 Moved（rail 内拖动/把手拖动）。
                        if rail_dragging_now {
                            Self::get_instance()
                                .pointer_drag_active
                                .store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                    }

                    // 渲染不做时间节流：render_dirty_window 内部本就按脏标记短路，
                    // 无变化时零开销返回；节流反而会在高频事件期间跳过渲染造成丢帧。
                    Self::render_dirty_window(windows, window_id).await;

                    // 派发拖拽/移动期间产生的事件（如 Slider 拖动实时 @input）
                    if !drag_events.is_empty()
                        && let Some(view_id) = view_id {
                            for widget_event in drag_events {
                                WidgetFactory::dispatch_event(view_id, widget_event).await;
                            }
                        }
                    // 常驻层拖拽事件按其来源 rail_id 触发（回调在该 rail 的 ViewInfo.callback_handlers 内）。
                    if !rail_drag_events.is_empty() {
                        for (rail_id, widget_event) in rail_drag_events {
                            WidgetFactory::dispatch_event(rail_id, widget_event).await;
                        }
                    }
                }
            }
            InnerEvent::FileDropEvent(_, pos, files) => {
                // OS 文件拖放：向落点（当前光标位置命中的 drop-target 组件）派发 @drop，
                // 携文件绝对路径列表（item_data 换行拼接 + item_data_any 为 Vec<String> 供 downcast）。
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
                        // 拦截型覆盖层命中时文件落点归上层区域，不穿透派发给被覆盖
                        // 内容的 drop-target（与按下同口径）。
                        let blocking_hit = WidgetFactory::blocking_overlay_hit_for(Some(window_id), Some(view_id), pos.x, pos.y);
                        if blocking_hit.is_none()
                            && let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                let mut registry = widget_registry.lock().unwrap();
                                widget_events = registry.handle_file_drop(pos.x, pos.y, files);
                            }

                        if !widget_events.is_empty() {
                            for widget_event in widget_events {
                                WidgetFactory::dispatch_event(view_id, widget_event).await;
                            }
                        }
                    }

                    Self::render_dirty_window(windows, window_id).await;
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
                            s.chars().next().map(|c| {
                                if c == ' ' {
                                    // 中文输入法常占用 Ctrl+Space，组件层同时接受 Ctrl+J 备用键。
                                    "Ctrl+Space".to_string()
                                } else {
                                    let base = c.to_ascii_lowercase();
                                    // Ctrl+Shift+<字母> 按规范组合串下发（如 "Ctrl+Shift+z" /
                                    // "Ctrl+Shift+u"），与 @keydown 的 Shortcut::Display 同口径；
                                    // 否则 Ctrl+Shift+Z 会被压成 "Ctrl+z" 与撤销混淆、重做无从区分。
                                    if mods.shift {
                                        format!("Ctrl+Shift+{base}")
                                    } else {
                                        format!("Ctrl+{base}")
                                    }
                                }
                            })
                        }
                        // 空格在 winit 中是 NamedKey::Space，to_text() 会返回 " "；
                        // Ctrl+Space 作为「唤出代码提示」命令下发，避免插入空格。
                        Key::Named(NamedKey::Space) => Some("Ctrl+Space".to_string()),
                        _ => None,
                    }
                } else {
                    None
                };
                // 编辑命令通道仍用规范键名字符串；与组合键枚举共用一份基础键映射。
                // 组件命令（如 Ctrl+Space 唤出提示）优先于通用键名映射：否则 Space 会先被
                // 编成 "Space" 走 named 分支，Ctrl+Space 的组合语义与字符输入双双丢失。
                let named = if ctrl_cmd.is_some() {
                    None
                } else {
                    named_shortcut_key(&key).map(|k| k.canonical())
                };
                let input_chars: Vec<char> = if named.is_some() || ctrl_cmd.is_some() {
                    Vec::new()
                } else {
                    key.to_text()
                        .map(|t| t.chars().filter(|c| !c.is_control()).collect())
                        .unwrap_or_default()
                };

                // @keydown 携带的按键名：统一组合编码（无修饰键为纯键名，行为与旧版一致；
                // 含 Ctrl/Shift/Alt 时按 "Ctrl+Shift+Alt+键" 前缀，键名匹配见 View handler）
                // Event.value 仍是规范编码字符串，View handler 的 match 不受影响。
                let key_label: Option<String> = Self::combo_key(&key, mods).map(|c| c.to_string());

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
                                    widget_events = registry.handle_key_event(&name, mods);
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
                                    // 应用内全局快捷键（`@globalkeydown` + 编程式组合）**不在此处派发**：
                                    // `advice §8.2` 已把它上提到 `handle_inner_event` 入口做应用级派发，
                                    // 在这里再来一遍会双触发，按窗口归属收窄又会丢掉模态子窗开着时的热键。
                                }
                                // 键入产生的 Change 事件需驱动表单自动校验
                                registry.run_form_validation(&mut widget_events);
                            }

                            WidgetFactory::sync_bindings_to_view(view_id).await;
                        }

                        Self::render_dirty_window(windows, window_id).await;

                        if !widget_events.is_empty()
                            && let Some(view_id) = view_id {
                                for widget_event in widget_events {
                                    WidgetFactory::dispatch_event(view_id, widget_event).await;
                                }
                            }
                    }
                }
            }
            InnerEvent::KeyReleaseEvent(_, key, mods) => {
                // 松键：向当前聚焦的文本输入组件派发 @keyup。
                // 按键名与 @keydown 同构的组合编码（含 Ctrl/Shift/Alt 前缀）。
                // Event.value 仍是规范编码字符串，View handler 的 match 不受影响。
                let key_label: Option<String> = Self::combo_key(&key, mods).map(|c| c.to_string());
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
                                // 应用内全局松键（`@globalkeyup`）同样已上提到 `handle_inner_event`
                                // 入口做应用级派发（`advice §8.2`），不在此按窗口归属重复派发。
                            }
                            WidgetFactory::sync_bindings_to_view(view_id).await;
                        }

                        if !widget_events.is_empty()
                            && let Some(view_id) = view_id {
                                for widget_event in widget_events {
                                    WidgetFactory::dispatch_event(view_id, widget_event).await;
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
                        // 拦截型覆盖层命中时吞掉滚轮（被覆盖内容滚动区不吃穿透鼠标）；
                        // 穿透型/未命中照旧派发内容层（常驻层无滚轮链路，维持既有行为）。
                        let blocking_hit = WidgetFactory::blocking_overlay_hit_for(Some(window_id), Some(view_id), x, y);
                        if blocking_hit.is_none() {
                            // 真实件档 GridView 的注入窗口同步（滚动这条腿）。声明在块外：
                            // `expand_grid_content` 要在两把锁都放开之后才调得动。
                            let mut grid_rebake: Vec<u64> = Vec::new();
                            if let Some(widget_registry) = WidgetFactory::get_widget_registry_sync(view_id) {
                                let mut registry = widget_registry.lock().unwrap();
                                widget_events = registry.handle_mouse_wheel(x, y, delta_x, delta_y);
                                // 判据与落地都在**同一把锁**内：滚轮刚改完 `scroll_offset`，此刻问
                                // `sync_action` 才拿得到本帧真正的窗口边界；出锁再问就得重开一次竞争。
                                grid_rebake = registry.sync_grid_cells();
                            }
                            // 重注（改树 + 整树重建）**必须**排在 `render_dirty_window` 之前：它取
                            // VIEW_REGISTRY 写锁，而渲染路径持着同一张表的读锁（ABBA）。
                            // 且上面那把 widget_registry 锁必须先释放——`expand_grid_content` 内部
                            // 还要取它，std Mutex 非重入，持着进来就是自锁。
                            if !grid_rebake.is_empty() {
                                WidgetFactory::expand_grid_content(view_id, &grid_rebake);
                            }
                        }
                    }

                    Self::render_dirty_window(windows, window_id).await;

                    // 派发滚动等滚轮产生的语义事件（@scroll 等），与点击/双击同经回调分发
                    if !widget_events.is_empty()
                        && let Some(view_id) = view_id {
                            for widget_event in widget_events {
                                WidgetFactory::dispatch_event(view_id, widget_event).await;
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

                    // 与 MousePressedEvent 同口径的「主视图 + 收件常驻层」双轨派发：
                    // 以常驻层挂载的工作台主 UI，其 Tab/Code 双击此前只发主视图而漏接。
                    // 拦截型覆盖层命中时仍由该层独占（不穿透误命内容）。
                    let blocking_hit = WidgetFactory::blocking_overlay_hit_for(Some(window_id), view_id, pos.x, pos.y);
                    let mut dbclick_events: Vec<(u64, Event)> = Vec::new();
                    let dispatch_to = |target_id: u64, out: &mut Vec<(u64, Event)>| {
                        if let Some(reg) = WidgetFactory::get_widget_registry_sync(target_id) {
                            let mut registry = reg.lock().unwrap();
                            out.extend(registry.handle_mouse_dbclick(pos.x, pos.y)
                                .into_iter().map(|ev| (target_id, ev)));
                        }
                    };
                    if let Some(overlay_id) = blocking_hit {
                        dispatch_to(overlay_id, &mut dbclick_events);
                    } else {
                        if let Some(vid) = view_id {
                            dispatch_to(vid, &mut dbclick_events);
                        }
                        let rail_recipients = view_id
                            .map(|v| WidgetFactory::event_recipient_ids_for(Some(window_id), v))
                            .unwrap_or_else(crate::ui::persistent_layer::event_recipient_ids);
                        for rail_id in rail_recipients {
                            dispatch_to(rail_id, &mut dbclick_events);
                        }
                    }

                    Self::render_dirty_window(windows, window_id).await;

                    if !dbclick_events.is_empty() {
                        for (target_id, widget_event) in dbclick_events {
                            WidgetFactory::dispatch_event(target_id, widget_event).await;
                        }
                        Self::render_dirty_window(windows, window_id).await;
                    }
                }
            }
            _ => {}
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
    /// **OS 级**窗口销毁（携带目标窗口 ID）：Phase 1「统一 UI 执行上下文」新增。
    ///
    /// 由 UI 泵在处理完 [`UiMessage::CloseRequested`]
    /// 的用户回调（`on_view_leave`）后投递，backend 在 `user_event`（事件循环主线程）里只做
    /// 「无 UI 逻辑」的三件事：丢弃该窗名下主线程持有的 Html WebView、从窗口表移除
    /// （`winit::window::Window` 的 drop 必须在创建线程）、末窗 `event_loop.exit()`。
    /// 这些都必须留在主线程，且**不含任何用户回调**，故不违反「回调只在 UI 线程」的契约。
    /// 取代原先 `CloseWindow` 臂里内联的 `block_on(on_view_leave)`（那正是被消灭的站点）。
    DestroyWindow(u64),
    /// 拖动窗口事件（携带目标窗口 ID）：专供无边框（borderless）窗口自绘标题栏后
    /// 发起系统级窗口移动。因 `drag_window` 需在持有窗口的 winit 主线程调用，故由各
    /// backend 的回调经 `event_loop_proxy` 投递回主线程，在 `user_event` 中释完锁后执行。
    /// 变体无条件定义（跨 target 类型一致）；无系统窗口概念的 backend（android/web）兜底忽略。
    DragWindow(u64),
    /// 替换窗口图标事件（携带目标窗口 ID 与图标资源路径）：专供运行时动态替换
    /// 标题栏 / Windows 任务栏图标。因 `set_window_icon` 需在持有窗口的 winit 主线程调用，
    /// 故由各 backend 的回调经 `event_loop_proxy` 投递回主线程，在 `user_event` 中释完锁后执行。
    /// 变体无条件定义（跨 target 类型一致）；无系统窗口概念的 backend（android/web）兜底忽略。
    SetWindowIcon(u64, String),
    /// 替换窗口标题事件（携带目标窗口 ID 与新标题串）：专供运行期把 OS 标题栏 / 任务栏文本
    /// （Web 为浏览器标签页 `document.title`）随应用状态动态更新（补齐 `advice §11`——此前
    /// Window 根 `title` 只在建窗期取 `AttrValue::String` 静态串、无运行期入口）。因
    /// `Window::set_title` 需在持有窗口的 winit 主线程调用，故经 `event_loop_proxy` 投递回主线程，
    /// 在 `user_event` 中释完锁后执行。变体无条件定义（跨 target 类型一致）；
    /// 无系统标题栏载体的 backend（android/ios）兜底忽略。
    SetWindowTitle(u64, String),
    /// Web(wasm32) 启动期异步注册完成后，回投以在持有 `ActiveEventLoop` 的回调里同步建窗。
    /// 变体无条件定义（跨 target 类型一致）；原生 backend 收到时兜底忽略。
    StartupWindowsReady,
    /// Html 组件 webview 指令：因 `wry::WebView` 是 `!Send`、只能在持有消息泵的
    /// 主线程（winit `run_app`）创建/操作，故各 backend 的 `WebviewOps` 实现把调用
    /// 打包成纯数据 `HtmlCommand` 经 `event_loop_proxy` 投递回主线程，在
    /// `ApplicationHandler::user_event` 中据命令操作真实 webview。
    /// 变体无条件定义（跨 target 类型一致）；未开 `sys-webview` 的 backend 收到时兜底忽略。
    HtmlOp(HtmlCommand),
    /// Html 组件 webview **原生侧→DSL 回调**事件：由 wry 的 `on_page_load_handler` /
    /// `document_title_changed_handler` / `ipc_handler` / `navigation_handler` /
    /// `evaluate_script_with_callback` 捕获后经 `event_loop_proxy` 投递回主线程，在 `user_event`
    /// 里按句柄解析 (view_id, widget_id) 并 `WidgetFactory::dispatch_event` 命中 DSL `@load`/`@message`/
    /// `@navigate`/`@titlechange`/`@evalresult` 回调。变体无条件定义；未开 backend 兜底忽略。
    HtmlEvent(HtmlEventMsg),
    /// 专供 Android 软键盘桥的**空操作唤醒事件**：`ime_mode` 信号由 huiyu-ui-loop 线程写入，
    /// 而跃迁轮询在 winit 主线程 `about_to_wait`。`ControlFlow::Wait` 下主线程处理完本轮触摸
    /// 事件即休眠，若不主动唤醒，键盘弹出会滞后到下一次触摸（点输入框第一次没键盘）。
    /// core 写信号发现变化时投递本事件唤醒事件循环，随即走 `about_to_wait` 检测跃迁弹/收键盘。
    /// 变体无条件定义（跨 target 类型一致）；无 IME 轮询的 backend 兜底忽略。
    ImePoll,
    /// 动态建窗队列的**空操作唤醒事件**（ 真机走查发现）：
    /// `UiMessage::CreateWindowForView` 在泵线程把 view_id 推进 `pending_create_windows`，
    /// 而排空点在 backend 的 `about_to_wait`；`ControlFlow::Wait` 下事件循环处理完本轮即休眠，
    /// 不主动唤醒则新窗滞留到下一次无关 OS 事件（实测模态子窗 28.8s 后才出现）。
    /// 各 backend 本臂均为 no-op——唤醒本身就是目的，排空仍由 `about_to_wait` 统一负责。
    /// 变体无条件定义（跨 target 类型一致）。
    PendingCreateWindows,
    /// mac Metal 事件路径的「主线程重提交」唤醒：UI 线程持窗口锁绘好 pixmap 并置
    /// `needs_full_present` 后，**绝不能在持锁态同步调用 `winit_window.request_redraw()`**——
    /// macOS 上 winit 会 `dispatch_sync` 回主线程，而主线程正欲取同一把窗口锁 → ABBA 死锁
    /// （首帧后冻住、窗口永不合成、即「没有窗口」）。改为经 `event_loop_proxy` 投递本**非阻塞**
    /// 事件唤醒主线程，主线程 `user_event` 中（无 UI 等锁阻塞下）取窗口锁走 `republish_existing()`
    /// 提交。仅 mac+Metal 触发；其它 backend 兜底忽略。变体无条件定义（跨 target 类型一致）。
    RepublishWindow(u64),
    /// 单实例 argv 转发（**桌面专属**）：首实例的 accept 线程读到次实例命令行后，经
    /// `event_loop_proxy` 投递本事件回主线程，desktop handler 据此**尽力显窗**（`set_minimized(false)`/`set_visible(true)`）。
    /// argv 同时已记入进程级观测位 [`crate::app::single_instance::last_secondary_args`] 供应用轮询。
    /// 变体无条件定义（跨 target 类型一致）；Web/Android/iOS 无单实例概念，收到时兜底忽略。
    SecondaryArgs(Vec<String>),
}

/// Html 原生侧回投的 DSL 事件载荷（纯 owned、可跨线程经 `event_loop_proxy` 投递）。
#[derive(Clone, Debug)]
pub struct HtmlEventMsg {
    /// 事件所属窗口 id（据此解析绑定视图）。
    pub window_id: u64,
    /// Html 组件句柄（= DSL 的 `id`），据此在视图内定位组件数字 id。
    pub handle: String,
    /// 事件种类与载荷。
    pub kind: HtmlEventKind,
}

/// Html 回投事件的具体种类，`String` 为其携带载荷（URL / 标题 / ipc 消息 / 加载态 / 求值结果 JSON）。
#[derive(Clone, Debug)]
pub enum HtmlEventKind {
    Load(String),
    Message(String),
    Navigate(String),
    TitleChange(String),
    EvalResult(String),
    /// 导航历史状态查询结果（payload = "can_back=true,can_forward=false"）。
    HistoryState(String),
}

impl HtmlEventKind {
    /// 映射为 (DSL 事件类型, 载荷字符串)，供主线程构造 [`crate::event::event::Event`] 派发。
    pub fn to_event(&self) -> (crate::event::event::EventType, String) {
        use crate::event::event::EventType;
        match self {
            HtmlEventKind::Load(s) => (EventType::HtmlLoad, s.clone()),
            HtmlEventKind::Message(s) => (EventType::HtmlMessage, s.clone()),
            HtmlEventKind::Navigate(s) => (EventType::HtmlNavigate, s.clone()),
            HtmlEventKind::TitleChange(s) => (EventType::HtmlTitleChange, s.clone()),
            HtmlEventKind::EvalResult(s) => (EventType::HtmlEvalResult, s.clone()),
            HtmlEventKind::HistoryState(s) => (EventType::HtmlHistoryState, s.clone()),
        }
    }
}

/// Html 组件的 webview 操作指令（纯数据、全 owned，可跨线程经 `UserEvent::HtmlOp` 投递）。
///
/// `x/y/w/h` 为窗口客户区**逻辑像素**，主线程实现按该窗口 `scale_factor` 换算物理像素。
#[derive(Clone, Debug)]
pub enum HtmlCommand {
    /// 幂等：句柄不存在则创建 child webview，已存在则更新内容与位置尺寸。
    /// `new_window` 为 `target="_blank"`/`window.open` 处置策略（`same`=当前窗内打开，`deny`=忽略）；
    /// `hosts` 为逗号分隔的导航主机白名单（空=不限制），非空时经 `navigation_handler` 拦截越界导航。
    Upsert {
        handle: String,
        window_id: u64,
        content: crate::platform::HtmlContent,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        new_window: String,
        hosts: String,
    },
    /// 仅更新既有 webview 的位置尺寸（widget/窗口/DPI 变化时）。
    SetBounds {
        handle: String,
        window_id: u64,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
    /// 显示/隐藏 webview（widget 不可见时隐藏，避免叠加层残留）。
    SetVisible {
        handle: String,
        window_id: u64,
        visible: bool,
    },
    /// 在 webview 内执行一段 JS。
    Evaluate {
        handle: String,
        window_id: u64,
        js: String,
    },
    /// 销毁 webview（视图移除/窗口关闭时调用，防原生子窗口泄漏）。
    Close {
        handle: String,
        window_id: u64,
    },
    /// 让既有 webview 导航到新 URL。专用于拦截页面内 `target="_blank"` / `window.open` 的
    /// 新窗口请求：单 webview 叠加模型没有独立新窗口，故把新窗口 URL 改为在当前 webview 内加载。
    Navigate {
        handle: String,
        window_id: u64,
        url: String,
    },
    /// 后退到上一条历史（wry `go_back`）。
    GoBack { handle: String, window_id: u64 },
    /// 前进到下一条历史（wry `go_forward`）。
    GoForward { handle: String, window_id: u64 },
    /// 重新加载当前页面（wry `reload`，不重置内容基线）。
    Reload { handle: String, window_id: u64 },
    /// 在 webview 内执行 JS 并把结果经 `@evalresult` 事件回传（wry `evaluate_script_with_callback`）。
    EvaluateResult {
        handle: String,
        window_id: u64,
        js: String,
    },
    /// 查询 webview 导航历史状态，结果经 `@historystate` 事件回传。
    QueryHistory {
        handle: String,
        window_id: u64,
    },
}

#[cfg(test)]
mod navigate_message_tests {
    use super::*;

    /// 只验到「消息怎么造」这一层：投递要真实消息泵、切页要真实窗口，无头环境都不成立。
    /// 但「`window_id` 被谁改写」恰恰是这条链路唯一出过错的地方（恒发 0 ⇒ 靠焦点解析切错窗），
    /// 所以定点透传与 `new_window` 恒假必须钉死。
    fn unpack(msg: UiMessage) -> (crate::event::WindowId, String, bool) {
        match msg {
            UiMessage::NavigateToView { window_id, ui_name, new_window } => (window_id, ui_name, new_window),
            other => panic!("原地导航不该造出别的消息变体：{other:?}"),
        }
    }

    #[test]
    fn window_id_is_carried_through_verbatim() {
        let (window_id, ui_name, new_window) = unpack(Application::navigate_message("ui/login", 42));
        assert_eq!(window_id, 42, "定点投递把窗口 id 弄丢了，等于退回焦点解析");
        assert_eq!(ui_name, "ui/login");
        assert!(!new_window, "定点导航必须原地切页，不能另开窗");
    }

    #[test]
    fn zero_keeps_active_window_resolution() {
        let (window_id, _, new_window) = unpack(Application::navigate_message("ui/login", 0));
        assert_eq!(window_id, 0, "0 是「按当前活跃窗解析」的约定值，不能被替换成别的");
        assert!(!new_window);
    }
}

#[cfg(test)]
mod window_title_tests {
    use super::*;

    /// §11 运行期改标题链路上唯一会写错的地方，是把 `(window_id, title)` 带进 `UserEvent` 时丢了
    /// id（改到别的窗）或改了串（标题残缺）。真正投递要事件循环、`set_title` 要真实窗口，无头都不
    /// 成立，故只钉「变体原样携带两个字段」这一层契约。
    #[test]
    fn set_window_title_event_carries_payload_verbatim() {
        let ev = UserEvent::SetWindowTitle(7, "产品与设计周会".to_string());
        match ev {
            UserEvent::SetWindowTitle(id, title) => {
                assert_eq!(id, 7, "窗口 id 必须原样携带，否则改到别的窗");
                assert_eq!(title, "产品与设计周会", "标题串不得被截断或改写");
            }
            other => panic!("窗口标题事件构造出了别的变体：{other:?}"),
        }
    }

    /// 无头 / 无事件循环时两个入口都须安全 no-op、不 panic（`event_loop_proxy` 取不到即静默丢弃）。
    #[test]
    fn set_window_title_is_headless_safe_noop() {
        Application::set_window_title(1, "无事件循环不应 panic");
        let _ = Application::set_current_window_title("同上");
    }
}
