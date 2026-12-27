//! 摄像头采集门面（非 DSL 组件，纯静态 API）
//!
//! 采集后端按平台分叉，但**帧的消费侧完全平台无关**：
//! - **桌面**（Windows=MSMF / macOS=AVFoundation / Linux=V4L2）：core 内建 `nokhwa` 采集线程，
//!   需开着 `camera` feature（默认关；关闭时与其余平台一致，只走能力槽）；
//! - **Web**：`huiyu-gui-platform-web` 注入 [`CameraOps`](crate::platform::CameraOps)，`getUserMedia`
//!   拿流后由离屏 `<canvas>` 逐帧取 RGBA；
//! - **Android**：`huiyu-gui-platform-android` 注入实现，NDK `ACameraManager` + `AImageReader` 采集；
//! - **iOS**：`huiyu-gui-platform-ios` 注入实现，`AVCaptureSession` + `AVCaptureVideoDataOutput` 取帧。
//!
//! 后端把 RGBA 帧写入 [`CameraShared`]（`frame_seq` 自增），UI 侧据此判定新帧——与
//! [`video_player`](super::video_player) 的共享帧模式同构。
//!
//! 实时预览不做独立 widget：通过 [`Camera::bind_surface`] 把逻辑 id 绑定到一个
//! DSL `Surface` 组件上，由 `LoadingTick`（33ms）驱动 [`Camera::tick_paint_all`]
//! 将最新帧以 `Shape::Image` 提交到曲面双缓冲（增量分发、只重画曲面矩形），
//! 实现摄像头画面实时上屏。
//!
//! ⚠ **打开是异步的**（三端一致）：[`Camera::open`] 只代表「请求已受理」——Web/iOS 要弹系统
//! 授权框、Android 要申请运行时权限、桌面要重开设备，都不可能在本次调用内出结果；终态由采集侧
//! 经 [`Camera::report_opened`] / [`Camera::report_error`] 回报并弹全局通知，调用方需精确状态时轮询
//! [`Camera::is_open`] / [`Camera::error`]。这样才不至于把唯一的 UI 消息循环线程堵在等待里
//! （Web 上更是根本无法阻塞浏览器主线程）。
//!
//! 三端都没有摄像头能力时（未注入后端）[`Camera::open`] 返回 `false` 并记录错误，其余查询/驱动
//! 方法安全无害。

/// `spawn_worker` 的参数包，避免长参数列表（仅桌面内建 nokhwa 采集线程使用）。
#[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
struct SpawnWorkerArgs {
    id: String,
    shared: Arc<Mutex<CameraShared>>,
    stop: Arc<AtomicBool>,
    index: usize,
    width: u32,
    height: u32,
    fps: u32,
    target: Arc<AtomicU64>,
    recorder: Arc<RecordHandle>,
    stream_layer: Arc<Mutex<Option<Arc<dyn StreamHandle>>>>,
}

#[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
struct CameraWorkerArgs {
    id: String,
    shared: Arc<Mutex<CameraShared>>,
    stop: Arc<AtomicBool>,
    index: usize,
    width: u32,
    height: u32,
    fps: u32,
    target: Arc<AtomicU64>,
    recorder: Arc<RecordHandle>,
    stream_layer: Arc<Mutex<Option<Arc<dyn StreamHandle>>>>,
}

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use once_cell::sync::Lazy;

use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::render::StreamHandle;
use huiyu_gui_graphics::shape::Shape;

use crate::app::app::Application;
// 帧时间戳（全平台）与桌面采集线程的帧率统计都靠它。
use crate::common::time_compat::Instant;
use crate::component::widget::camera_record::{RecordHandle, RECORD_SUPPORTED};
use crate::component::widget::common::MessageType;
use crate::component::widget::surface::Surface;
use crate::ui::widget_factory::WidgetFactory;

/// 供 UI 读取的一帧摄像头画面（RGBA8888，非预乘）
#[derive(Clone)]
pub struct CameraFrame {
    /// RGBA8888 像素（非预乘，alpha 恒为 255）。若已绑定预览曲面且目标尺寸小于
    /// 采集分辨率，采集线程会预降采样到预览尺寸（只缩不放），宽高随之为缩放后尺寸。
    pub rgba: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
    /// 采集时间戳（微秒）：以实例 `open` 时刻为 0 的单调时钟。
    pub timestamp_us: u64,
    /// 该帧对应的帧序号（每采集一帧自增，与 [`Camera::frame_seq`] 同源）。
    /// `capture()` 与 `capture_full()` 返回的帧都带，供应用侧对齐预览/编码两路。
    pub frame_seq: u64,
}

/// 一颗可打开的摄像头设备描述（[`Camera::list_devices`] 的返回项）。
///
/// 由平台侧的枚举接口填充：`index` 是**能原样传给 [`Camera::open`] 的序号**（各端都按自己
/// 的枚举顺序编号），`name` 给人看，`unique_id` 给需要跨启动比对同一颗镜头的调用方看。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CameraDevice {
    /// 设备序号，对应 [`Camera::open`] 的 `index` 参数（0 起）
    pub index: usize,
    /// 人类可读名称。平台不给友好名时用「摄像头 N」兜底，避免出现空白条目
    pub name: String,
    /// 平台稳定标识（Windows 符号链接 / macOS·iOS uniqueID / Android camera id / Web deviceId）。
    /// 平台不提供、或 Web 授权前只拿到临时值时可能为空串
    pub unique_id: String,
}

/// 与 UI 线程共享的摄像头状态
pub struct CameraShared {
    /// 最近一帧（采集线程覆写）。若已绑定预览曲面且被预降采样，这里存的是**预览尺寸**帧。
    pub frame: Option<CameraFrame>,
    /// S5 原始分辨率帧：采集线程在预览降采样**之前**存一份，供应用侧编码/推流取用。
    /// 与 `frame` 同一次采集、同一时间戳与帧序号，仅尺寸不同（未降采样时与 `frame` 内容一致）。
    /// 只保留最新一帧——应用侧需在下一帧到来前取走（帧序号可判新旧）。
    pub full_frame: Option<CameraFrame>,
    /// 帧序号：每产生一帧自增，UI 侧据此判定是否需要重绘
    pub frame_seq: u64,
    /// 已由 GPU 流层直传上屏的最新帧序号。采集线程 `push_frame` 成功后记这里，
    /// `tick_paint_all` 据此跳过这些帧、不再搬运到 CPU 双缓冲（避免双份显示 + 无谓 UI 脏区）。
    /// 回落 CPU 通路时不更新，新帧 frame_seq 自然大于它、tick 正常接管。
    pub gpu_painted_seq: u64,
    /// 流是否已成功打开（采集线程置位）
    pub open: bool,
    /// 最近一次错误（打开失败/持续取帧失败），成功打开时清空
    pub error: Option<String>,
    /// 实例 open 时刻：帧时间戳都相对它计时（与 MicrophoneChunk::timestamp_us 同构）。
    pub t0: Instant,
}

impl CameraShared {
    fn new() -> Self {
        Self {
            frame: None,
            full_frame: None,
            frame_seq: 0,
            gpu_painted_seq: 0,
            open: false,
            error: None,
            t0: Instant::now(),
        }
    }
}

/// 全局注册表中的一个摄像头实例
struct CameraInstance {
    shared: Arc<Mutex<CameraShared>>,
    /// 停止标志：置 true 后采集线程退出循环并释放设备
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    /// 绑定的 Surface 逻辑 id（DSL `Surface { id: ... }`），帧上屏目标
    surface_id: Option<String>,
    /// GPU 流层句柄缓存（高频旁路）。由 UI 线程在 `bind_surface` / `tick_paint_all` 里
    /// 挂接并填充；采集线程产帧后直接 `push_frame` + 唤醒，绕开 33ms tick 搬运。
    /// `None` = 后端不支持 / 未挂接 / 曲面尚未就绪 → 回落 CPU 双缓冲（tick 兜底）。
    /// 用 `Arc<Mutex<_>>` 是为了让采集线程（经 `spawn_worker` 传参）也能读取。
    stream_layer: Arc<Mutex<Option<Arc<dyn StreamHandle>>>>,
    /// 已上屏的最新帧序号（防重复绘制；-1 语义由 0 + 帧序从 1 起保证）
    painted_seq: u64,
    /// 预览预降采样目标尺寸，打包为 `(w << 32) | h`，0 表示未设。
    /// 由 [`Camera::tick_paint_all`] 按命中曲面的 contain 适配尺寸写入，采集线程
    /// 据此把整幅帧缩放到最终绘制尺寸，使渲染侧退化为≈1:1 拷贝——避免每帧对
    /// 整幅源图（720p 约 0.9M 像素）在 UI 线程重采样。AtomicU64 无锁，跨线程读写安全。
    target: Arc<AtomicU64>,
    /// 录像会话（H.264→MP4 写盘线程句柄）；未录像时内部的发送端为 None。
    /// 采集侧每帧经 [`RecordHandle::feed`] 分流到这里，与预览上屏互不影响。
    recorder: Arc<RecordHandle>,
    /// open 时请求的帧率：录像编码器用它做码控与关键帧间隔
    fps: u32,
}

/// 打包预览目标尺寸
fn pack_target(w: u32, h: u32) -> u64 {
    ((w as u64) << 32) | h as u64
}

/// 解包预览目标尺寸
fn unpack_target(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}

/// 全局摄像头注册表：逻辑 id -> 实例
static CAMERAS: Lazy<Mutex<HashMap<String, CameraInstance>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// 是否具备 core 内建的桌面摄像头采集后端（nokhwa）。
///
/// 需**同时**满足两个条件：桌面三端目标（其余目标不编译 nokhwa，改由
/// [`CameraOps`](crate::platform::CameraOps) 能力槽注入）**且**开着 `camera` feature
/// （默认关——未开时不引入 nokhwa，桌面同样退化为能力槽，未注入即 `supported()` 为 false）。
#[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
const BUILTIN_CAMERA: bool = true;
#[cfg(not(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux"))))]
const BUILTIN_CAMERA: bool = false;

/// 运行期总开关（`advice §1.1`）：`false` 时 [`Camera::open`] 一律拒绝受理。
///
/// 设备占用是**运行期**事实（应用自带独占采集），却只能靠编译期 `camera` feature 关——粒度太粗：
/// 一并失去预览上屏、抓帧与录像。本开关只掐「开设备」这一下，采集以外的能力全保留；
/// 已经打开着的实例不受影响（要停采集就叫 [`Camera::close`] 或停用后遍历关闭）。
static CAPTURE_ENABLED: AtomicBool = AtomicBool::new(true);

/// 最近一次因「运行期停用」被拒的 open 的可读原因（设备号一并记下，便于对日志）。
///
/// 被拒的 open **不登记实例**（保持「返回 false 即无后续回调」的契约），
/// 所以 [`Camera::error`] 在实例表里查不到时回落到这里，调用方仍拿得到「为什么没开成」。
static LAST_REFUSAL: Lazy<Mutex<Option<String>>> = Lazy::new(|| Mutex::new(None));

/// 摄像头门面（非 DSL 组件）：全部静态方法，按逻辑 id 操作全局注册表。
///
/// 典型用法（例：view/camera.rs）：
/// ```ignore
/// let cams = Camera::list_devices();              // 枚举可用摄像头（拿到可选的 index）
/// Camera::open("cam", 0, 1280, 720, 30);          // 打开 0 号摄像头
/// Camera::bind_surface("cam", "cam_surface");     // 绑定预览曲面
/// Camera::capture("cam");                         // 抓取当前帧（RGBA）
/// Camera::close("cam");                           // 关闭并释放设备
/// ```
pub struct Camera;

impl Camera {
    /// 运行期启用/停用**内建采集**（`advice §1.1`），返回停用前的档位。
    ///
    /// 典型场景：应用自己用 nokhwa/AVFoundation 独占摄像头（设备被占用时框架再开一次会报
    /// 「被占用」甚至抢走设备）——调用方在启动时 `set_enabled(false)` 即可，无需改编译期
    /// `camera` feature，也就不会连带失去预览曲面、抓帧、录像这些能力（**采集与渲染解耦**）。
    ///
    /// 停止后：
    /// - [`Camera::open`] 立即返回 `false`，原因可从 [`Camera::error`] 读到（不抛通知、不排队）；
    /// - [`Camera::supported`] 同样返 `false`（页面据此显示「本端采集由应用托管」）；
    /// - 枚举设备 [`Camera::list_devices`]、关设备 [`Camera::close`]、帧上屏（已绑定的实例）不变。
    ///
    /// 恢复用 `Camera::set_enabled(prev)`——返回值就是为了让调用方成对恢复。
    pub fn set_enabled(enabled: bool) -> bool {
        CAPTURE_ENABLED.swap(enabled, Ordering::SeqCst)
    }

    /// 内建采集当前是否允许开设备（见 [`Camera::set_enabled`]）。
    pub fn is_enabled() -> bool {
        CAPTURE_ENABLED.load(Ordering::SeqCst)
    }

    /// 打开摄像头并开始持续采集（**异步受理**：返回 true 只代表请求已发出，不代表已就绪）。
    ///
    /// - `id`：逻辑 id（全局唯一，重复 open 会先关闭旧实例）；
    /// - `index`：设备序号（可用 [`Camera::list_devices`] 先枚举再选；桌面按系统枚举顺序从 0 起；
    ///   iOS 用作前置/后置切换；Web 按 `enumerate_devices` 的 videoinput 顺序选设备，0 走浏览器默认设备）；
    /// - `width/height`：期望分辨率（取该分辨率下可用最高帧率格式）；
    /// - `fps`：期望帧率；>0 时在流打开后尝试 `set_frame_rate` 微调（失败忽略）。
    ///
    /// 终态（就绪/授权被拒/设备被占）稍后由采集侧经 [`Camera::report_opened`] /
    /// [`Camera::report_error`] 回报，并弹一条全局通知让用户知道结果；需要精确状态的调用方
    /// 轮询 [`Camera::is_open`] / [`Camera::error`] 即可。
    ///
    /// 返回 `false` 仅表示「本次平台没有可用后端或请求根本发不出去」——此时错误已记入
    /// [`Camera::error`]，不会有任何后续回报。
    ///
    /// ⚠ 本函数**不再同步等采集线程就绪**（旧实现 sleep 轮询上限 3s）：UI 消息循环是单线程
    /// 顺序消费，回调里任何长等待都会冻结整条循环——点击/悬停排队无人处理，而主线程仍在重绘
    /// 旧帧，表现为「点了没反应」；Web 端更是不可能阻塞浏览器主线程。同 [`Camera::close`] 不 join。
    pub fn open(id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool {
        // **advice §1.1**：运行期停用档——直接拒受理，不登记实例（不留下“半开”记录，
        // 否则下一次 open 的“先关旧实例”会去关一个从未开的空壳）。
        if !Self::is_enabled() {
            let msg = format!(
                "摄像头采集已被应用运行期停用（Camera::set_enabled(false)，逻辑 id='{id}'，设备序号={index}）"
            );
            tracing::debug!("[Camera] open 被拒：{msg}");
            *LAST_REFUSAL.lock().unwrap_or_else(|p| p.into_inner()) = Some(msg);
            return false;
        }
        // 重复打开：先关闭旧实例（停线程 + 释放设备）
        if CAMERAS.lock().unwrap().contains_key(id) {
            Self::close(id);
        }

        let shared = Arc::new(Mutex::new(CameraShared::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let target = Arc::new(AtomicU64::new(0));
        let recorder = Arc::new(RecordHandle::new());
        let stream_layer: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> =
            Arc::new(Mutex::new(None));

        // 先登记实例再发起采集：后端的回报可能在其内部线程/回调里立刻发生，
        // 若注册表还是空的，report/publish 会因命中不了 id 而丢状态。
        {
            let mut reg = CAMERAS.lock().unwrap();
            reg.insert(
                id.to_string(),
                CameraInstance {
                    shared: Arc::clone(&shared),
                    stop: Arc::clone(&stop),
                    handle: None,
                    surface_id: None,
                    stream_layer: Arc::clone(&stream_layer),
                    painted_seq: 0,
                    target: Arc::clone(&target),
                    recorder: Arc::clone(&recorder),
                    fps,
                },
            );
        }

        // 桌面走内建 nokhwa 采集线程（句柄回填到实例上，close 时交后台回收）；
        // 其余平台（以及未开 `camera` feature 的桌面构建）转交注入的 CameraOps 后端，
        // 未注入则确实不支持。
        #[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
        let started = {
            let handle = Self::spawn_worker(SpawnWorkerArgs { id: id.to_string(), shared: Arc::clone(&shared), stop: Arc::clone(&stop), index, width, height, fps, target: Arc::clone(&target), recorder: Arc::clone(&recorder), stream_layer: Arc::clone(&stream_layer) });
            if let Some(inst) = CAMERAS.lock().unwrap().get_mut(id) {
                inst.handle = Some(handle);
            }
            true
        };
        #[cfg(not(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux"))))]
        let started = crate::platform::open_camera_view(id, index, width, height, fps);

        if started {
            return true;
        }

        // 没有后端/请求发不出去：记错误后回收实例，保持「open 返回 false 即无后续回调」的契约。
        // 措辞分两种：已注入后端却被拒（Web 非安全上下文拿不到 mediaDevices）不是「平台不支持」，
        // 归因错了用户会以为设备有问题，故按是否注入给出可操作的那一条。
        let msg = if crate::platform::camera_ops_available() {
            "摄像头后端拒绝受理：平台未提供摄像头接口（Web 需 HTTPS 或 localhost 安全上下文）"
                .to_string()
        } else {
            "当前平台不支持摄像头采集（未注入 CameraOps 后端，且非 Windows/macOS/Linux）"
                .to_string()
        };
        shared.lock().unwrap().error = Some(msg);
        CAMERAS.lock().unwrap().remove(id);
        false
    }

    /// 关闭摄像头：通知采集侧退出并**立即返回**，不阻塞调用线程。
    /// 返回是否实际关闭了一个实例。
    ///
    /// ⚠ 采集线程的回收（`handle.join()`）改交由**独立回收线程**执行，绝不能在调用
    /// 线程（尤其桌面/Android/iOS 上唯一的 UI 消息循环线程）上同步 join：nokhwa 后端的
    /// `frame()`/`stop_stream()` 可能长时间阻塞，若在事件循环线程里 join 等待采集线程退出，
    /// 会冻结整条 UI 消息循环——所有点击/悬停事件排队无人处理，而 winit 主线程仍在重绘
    /// 静态帧，表现为「打开摄像头后，关闭/返回按钮点了没反应」。此处先置 `stop` 令采集线程
    /// 自行退出并释放设备，再把 JoinHandle 交给后台线程回收，调用方即时返回。
    pub fn close(id: &str) -> bool {
        let inst = CAMERAS.lock().unwrap().remove(id);
        // 无论注册表里是否有实例，都把关闭动作转交平台后端：后端可能持有尚未回报的资源
        // （如 Web 已拿到的 MediaStream），而重复 close 必须安全 no-op。
        crate::platform::close_camera_view(id);
        if let Some(inst) = inst {
            // 录像中则先停录：摘掉发送端让写盘线程收尾封盘，否则文件停在半截（无 moov 不可播）。
            // stop 只做一次通道断开，不阻塞，符合本函数「立即返回」的约束。
            inst.recorder.stop();
            inst.stop.store(true, Ordering::SeqCst);
            if let Some(handle) = inst.handle {
                std::thread::spawn(move || {
                    let _ = handle.join();
                });
            }
            true
        } else {
            false
        }
    }

    /// 摄像头是否处于打开状态
    pub fn is_open(id: &str) -> bool {
        CAMERAS
            .lock()
            .unwrap()
            .get(id)
            .map(|i| i.shared.lock().unwrap().open)
            .unwrap_or(false)
    }

    /// 最近一次错误信息（打开失败/取帧失败/平台不支持/运行期停用被拒）
    pub fn error(id: &str) -> Option<String> {
        let from_instance = CAMERAS
            .lock()
            .unwrap()
            .get(id)
            .and_then(|i| i.shared.lock().unwrap().error.clone());
        // 被运行期开关拒的 open 不登记实例 ⇒ 原因落在 `LAST_REFUSAL`（`advice §1.1`）。
        from_instance.or_else(|| LAST_REFUSAL.lock().unwrap_or_else(|p| p.into_inner()).clone())
    }

    /// 把帧上屏目标绑定到指定 Surface（DSL 组件的字符串 id）。
    ///
    /// **不要求摄像头已就绪**：`open` 改异步受理后，调用方紧接着就要绑定（此刻设备往往还在
    /// 授权/开流中），这里只登记关系，真正消费由 [`Camera::tick_paint_all`] 在有帧时完成。
    /// 返回是否存在该实例（`false` 表示 id 尚未 open 或已 close）。
    pub fn bind_surface(id: &str, surface_id: &str) -> bool {
        let mut reg = CAMERAS.lock().unwrap();
        let Some(inst) = reg.get_mut(id) else { return false };
        inst.surface_id = Some(surface_id.to_string());
        let stream_layer = Arc::clone(&inst.stream_layer);
        drop(reg);
        // A3：绑定即尝试挂 GPU 流层。此刻曲面可能尚未布局完（尺寸/id 未就绪），
        // attach 会保留意图、由 Surface::set_size 自动重试；tick_paint_all 每拍也会补挂。
        Self::try_attach_stream(surface_id, &stream_layer);
        true
    }

    /// 尝试为目标曲面挂接 GPU 流层并缓存句柄到 `slot`（幂等，可每拍安全调用）。
    ///
    /// - 后端不支持 / 曲面未就绪 → `attach` 返回 false，slot 保持 None，CPU 兜底不变；
    /// - 已挂接 → `surface_stream_handle` 用 `peek_widget_by_id_try` 取句柄（非阻塞、不标脏），
    ///   填入 slot 后采集线程即可在 `deliver_frame` 里直传，绕开 33ms tick。
    fn try_attach_stream(surface_id: &str, slot: &Mutex<Option<Arc<dyn StreamHandle>>>) {
        if slot.lock().unwrap().is_some() {
            return; // 已缓存，避免每拍查注册表
        }
        WidgetFactory::attach_surface_stream(surface_id);
        if let Some(handle) = WidgetFactory::surface_stream_handle(surface_id) {
            *slot.lock().unwrap() = Some(handle);
            tracing::debug!("[Camera] 曲面 '{surface_id}' GPU 流层已挂接，高频帧走直传通道");
        }
    }

    /// 抓取当前最新帧（克隆 Arc，代价低）。无帧/未打开时返回 None。
    /// 注意：帧可能已被采集线程预降采样到预览尺寸（见 [`CameraFrame::rgba`]）。
    pub fn capture(id: &str) -> Option<CameraFrame> {
        let reg = CAMERAS.lock().unwrap();
        let inst = reg.get(id)?;
        inst.shared.lock().unwrap().frame.clone()
    }

    /// 抓取**原始分辨率**帧（S5）：采集线程在预览降采样之前存的一份，供应用侧编码/推流取用。
    ///
    /// 与 [`Camera::capture`] 同源、同时间戳、同帧序号，区别只在尺寸——`capture()` 可能已被
    /// 预降采样到预览曲面尺寸，本函数始终是设备原始采集分辨率。未绑定预览曲面时两者一致。
    /// 克隆廉价（Arc 像素），但只保留最新一帧：应用侧应在下一帧到来前取走，靠 `frame_seq` 判新旧。
    pub fn capture_full(id: &str) -> Option<CameraFrame> {
        let reg = CAMERAS.lock().unwrap();
        let inst = reg.get(id)?;
        inst.shared.lock().unwrap().full_frame.clone()
    }

    /// 只读访问最新帧（避免大帧数据拷贝的场景）。
    pub fn read<R>(id: &str, f: impl FnMut(&CameraFrame) -> R) -> Option<R> {
        let reg = CAMERAS.lock().unwrap();
        let inst = reg.get(id)?;
        let s = inst.shared.lock().unwrap();
        s.frame.as_ref().map(f)
    }

    /// 当前帧序号（0 表示尚无帧；每采集一帧自增）
    pub fn frame_seq(id: &str) -> Option<u64> {
        let reg = CAMERAS.lock().unwrap();
        reg.get(id).map(|i| i.shared.lock().unwrap().frame_seq)
    }

    // -------------------------------------------------------------------------
    // 录像（H.264 → MP4）
    //
    // 采集/预览/抓帧不依赖这些 API；录像失败也绝不影响画面。
    // -------------------------------------------------------------------------

    /// 本平台是否具备录像后端（`sys-camera-record` + 桌面三端）。
    /// 供示例/业务页提前给出「本平台不支持录像」文案，而不是等 [`Camera::start_record`] 失败。
    pub fn record_supported() -> bool {
        RECORD_SUPPORTED
    }

    /// 开始录像，落盘到 `path`（H.264 / MP4）。返回是否成功开始。
    ///
    /// 前置条件：该 id 已 [`Camera::open`] 且已就绪（`is_open`）——未就绪时可能迟迟等不到帧，
    /// 只会留下一个空文件，故直接返回 `false`。已在录像时也返回 `false`（先
    /// [`Camera::stop_record`] 收尾上一段）。
    ///
    /// 返回 `true` 只代表写盘线程已起、文件已创建；实际编码进度看
    /// [`Camera::recorded_frames`]，编码/落盘错误看 [`Camera::record_error`]。
    ///
    /// ⚠ 录像帧取自**完整采集分辨率**（不被预览曲面尺寸拖低）；编码与写盘在独立线程
    /// `huiyu-camera-rec` 完成，本函数与采集线程都不承担编码耗时。
    pub fn start_record(id: &str, path: &str) -> bool {
        if !RECORD_SUPPORTED {
            return false;
        }
        let (recorder, fps, open) = {
            let reg = CAMERAS.lock().unwrap();
            match reg.get(id) {
                Some(inst) => (Arc::clone(&inst.recorder), inst.fps, inst.shared.lock().unwrap().open),
                None => return false,
            }
        };
        if !open {
            return false;
        }
        recorder.start(path, fps)
    }

    /// 停止录像并封盘，返回本次落盘路径；未在录像返回 `None`。
    ///
    /// ⚠ 写盘线程还需几毫秒收尾（flush 末帧 + 写 moov）——若紧接着立刻读该文件，请给一点时间。
    /// 另外：关闭摄像头（[`Camera::close`]）会自动结束进行中的录像。
    pub fn stop_record(id: &str) -> Option<String> {
        let recorder = {
            let reg = CAMERAS.lock().unwrap();
            Arc::clone(&reg.get(id)?.recorder)
        };
        recorder.stop()
    }

    /// 是否正在录像
    pub fn is_recording(id: &str) -> bool {
        let recorder = {
            let reg = CAMERAS.lock().unwrap();
            match reg.get(id) {
                Some(inst) => Arc::clone(&inst.recorder),
                None => return false,
            }
        };
        recorder.is_recording()
    }

    /// 已写入 MP4 的帧数（录像进度）
    pub fn recorded_frames(id: &str) -> u64 {
        let recorder = {
            let reg = CAMERAS.lock().unwrap();
            match reg.get(id) {
                Some(inst) => Arc::clone(&inst.recorder),
                None => return 0,
            }
        };
        recorder.frames()
    }

    /// 本次（或最近一次）录像的落盘路径（停止后仍保留，供 UI 常驻展示）
    pub fn record_path(id: &str) -> Option<String> {
        let recorder = {
            let reg = CAMERAS.lock().unwrap();
            Arc::clone(&reg.get(id)?.recorder)
        };
        recorder.path()
    }

    /// 最近一次录像错误（编码器初始化/编码/落盘失败）
    pub fn record_error(id: &str) -> Option<String> {
        let recorder = {
            let reg = CAMERAS.lock().unwrap();
            Arc::clone(&reg.get(id)?.recorder)
        };
        recorder.error()
    }

    /// 当前平台是否有可用的摄像头采集后端（桌面内建 nokhwa，或已注入 [`CameraOps`](crate::platform::CameraOps)）。
    /// 供示例/业务页提前给出「本平台不支持」文案，而不是等 open 失败。
    ///
    /// **advice §1.1**：运行期停用（[`Camera::set_enabled(false)`](Camera::set_enabled)）同样报
    /// `false`——页面据此把「本端采集由应用托管」写清楚，而不是等到 open 静默失败再查。
    pub fn supported() -> bool {
        Self::is_enabled() && (BUILTIN_CAMERA || crate::platform::camera_ops_available())
    }

    /// 枚举系统上可用的摄像头设备（供用户挑选 [`Camera::open`] 要用的 `index`）。
    ///
    /// 四端的时延与完整度不同，这不是实现偷懒，而是各平台枚举接口本身的形态决定的：
    /// - **桌面**：当场向系统查询（Windows MSMF / macOS AVFoundation / Linux V4L2），数十毫秒级，
    ///   名称与标识齐全。本函数会同步等它返回——枚举只问设备清单、不碰设备也不开流，
    ///   与 [`Camera::open`] 不同，不会把 UI 循环堵在设备握手或系统授权上；
    /// - **Android**：NDK `ACameraIdList`，无需 CAMERA 运行时权限（权限只约束开流）即可拿到设备 id，
    ///   但 NDK 不提供友好名称，`name` 形如「摄像头 1（系统 id 1）」；
    /// - **iOS**：`AVCaptureDevice.devicesWithMediaType`，同样无需授权，`name` 括注「前置/后置」；
    /// - **Web**：浏览器的 `enumerateDevices` 只能异步（同步等就是冻住浏览器主线程），且**授权前
    ///   label 为空、deviceId 可能只是临时值**，故本函数立即返回后端缓存、同时让后端在后台刷新
    ///   一次：首次调用多半是空表或只有占位名，成功开过一次摄像头之后再调用才是完整信息。
    ///
    /// 无摄像头后端（或枚举失败）时返回空表，不报错。
    pub fn list_devices() -> Vec<CameraDevice> {
        // 与 open 同款分叉：桌面（且开了 `camera`）用内建后端，其余转交注入的 CameraOps。
        #[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
        let list = Self::query_builtin_devices();
        #[cfg(not(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux"))))]
        let list = crate::platform::list_camera_devices();
        list
    }

    // -------------------------------------------------------------------------
    // 采集侧回报入口（平台后端 / 桌面采集线程专用）
    //
    // 设计要旨：帧与状态都只往 core 的共享注册表里写，消费侧（tick_paint_all / capture /
    // frame_seq）完全不知道后端是谁。平台实现只需遵守「受理→report→持续 publish→close」。
    // -------------------------------------------------------------------------

    /// 采集侧回报「流已就绪」：置 open、清错误；首次跃变时弹一条成功通知。
    ///
    /// 幂等：重复回报不会重复弹窗（Web 授权后首帧、Android 重试成功等路径都可能多次进入）。
    pub fn report_opened(id: &str) {
        let changed = {
            let reg = CAMERAS.lock().unwrap();
            match reg.get(id) {
                Some(inst) => {
                    let mut s = inst.shared.lock().unwrap();
                    let changed = !s.open;
                    s.open = true;
                    s.error = None;
                    changed
                }
                // 已被 close（或从未 open）：回报迟到，直接丢弃
                None => false,
            }
        };
        if changed {
            tracing::debug!("[Camera] '{id}' 已就绪，帧流开始上屏");
            Application::notification(
                "摄像头",
                &format!("摄像头 '{id}' 已就绪，画面开始上屏"),
                MessageType::Success,
                2000,
            );
        }
    }

    /// 采集侧回报失败（授权被拒 / 设备被占 / 平台 API 不可用）：复位 open、记录错误并弹错误通知。
    ///
    /// 仅供**终态**失败使用（调用后不会再有帧）；中途偶发取帧失败且仍在重试的，请直接写
    /// 共享状态而不走本函数，以免把 open 误清掉。
    pub fn report_error(id: &str, msg: impl AsRef<str>) {
        let msg = msg.as_ref();
        let changed = {
            let reg = CAMERAS.lock().unwrap();
            match reg.get(id) {
                Some(inst) => {
                    let mut s = inst.shared.lock().unwrap();
                    let changed = s.open || s.error.as_deref() != Some(msg);
                    s.open = false;
                    s.error = Some(msg.to_string());
                    changed
                }
                None => false,
            }
        };
        if changed {
            tracing::warn!("[Camera] '{id}' 打开失败: {msg}");
            Application::notification(
                "摄像头",
                &format!("摄像头 '{id}' 不可用：{msg}"),
                MessageType::Error,
                3000,
            );
        }
    }

    /// 采集侧投递一帧（RGBA8888 非预乘，alpha 恒 255）。
    ///
    /// 仅在实例处于 open 时入库并自增帧号——授权前的探测帧、close 后的残留回调都不应污染预览。
    /// 平台后端专用；桌面 nokhwa worker 直写共享状态（免每帧抢注册表锁），语义与本函数相同。
    pub fn publish(id: &str, rgba: Vec<u8>, width: u32, height: u32) {
        let reg = CAMERAS.lock().unwrap();
        let Some(inst) = reg.get(id) else { return };
        let timestamp_us = inst
            .shared
            .lock()
            .unwrap()
            .t0
            .elapsed()
            .as_micros()
            .min(u64::MAX as u128) as u64;
        // 录像分流：与预览共用同一份像素；未录像时 feed 是零成本 no-op。
        // 必须在 deliver_frame 之前——它内部会把 rgba 移进 Arc，这里先借原 Vec 喂编码器。
        inst.recorder.feed(&rgba, width, height, timestamp_us);
        // S3/A3：与桌面 worker 同一出口——GPU 直传优先，CPU 兜底。
        // 这些平台后端（Web/Android/iOS）不做 core 层降采样，投递的即是原始帧，
        // 故 capture() 与 capture_full() 内容一致（同帧号同尺寸），共用同一个 Arc。
        let frame = Arc::new(rgba);
        deliver_frame(
            &inst.shared,
            &inst.stream_layer,
            frame.clone(),
            width,
            height,
            timestamp_us,
            Some((frame, width, height)),
        );
    }

    /// 预览目标尺寸 `(宽, 高)`：由 [`Camera::tick_paint_all`] 按绑定曲面的 contain 适配尺寸写入，
    /// 采集侧可据此把帧**预降采样**（只缩不放），使渲染侧退化为≈1:1 拷贝。
    ///
    /// 返回 `(0, 0)` 表示尚未确定（还未绑曲面/未跑过 tick）。桌面在采集线程里消费；Web 直接
    /// 把它当离屏 canvas 尺寸（`drawImage` 天然缩放，零额外代价）；Android/iOS 用它选最接近的
    /// 输出分辨率。返回值的意义是「建议」：后端可以忽略，只是预览帧率会低。
    pub fn preview_target(id: &str) -> (u32, u32) {
        let reg = CAMERAS.lock().unwrap();
        match reg.get(id) {
            Some(inst) => unpack_target(inst.target.load(Ordering::Relaxed)),
            None => (0, 0),
        }
    }

    /// 是否存在「活跃」的摄像头实例（已受理等待就绪，或正在出帧）。
    ///
    /// 供 `LoadingTick` 保持定时器活跃：Web 侧空闲即停发 tick，而权限弹窗期间的等待既无帧
    /// 也无动画，若不为 pending 保活，授权通过后没人驱动首帧上屏（画面永远出不来）。出错后
    /// （`error` 已置且未 open）不算活跃，避免通知风暴之外再多一轮空转。
    pub fn has_active() -> bool {
        let reg = CAMERAS.lock().unwrap();
        reg.values().any(|inst| {
            let s = inst.shared.lock().unwrap();
            s.open || s.error.is_none()
        })
    }

    /// 帧上屏驱动：由 `LoadingTick`（33ms）周期调用。
    /// 把所有「已绑定曲面且产生了新帧」的摄像头帧提交到对应 Surface 双缓冲，
    /// 返回是否有曲面实际被绘制（供上层并入重绘条件）。
    pub fn tick_paint_all() -> bool {
        // A3 补挂层（锁外）：tick 是 UI 线程，可安全访问 widget 注册表。若实例已绑曲面
        // 但句柄槽仍空（bind_surface 早于曲面布局完成 / 整树重建后句柄失效），这里每拍
        // 重试一次幂等挂接。必须**先释放 CAMERAS 锁再挂**——try_attach_stream 会访问
        // widget 注册表，在 CAMERAS 持锁期间调用会形成 CAMERAS→注册表 嵌套锁（与阶段1
        // 「锁内只取数据」的约定相悖）。只收集 (sid, slot)，挂接在锁外做。
        type CameraStreamAttach = (String, Arc<Mutex<Option<Arc<dyn StreamHandle>>>>);
        let need_attach: Vec<CameraStreamAttach> = {
            let reg = CAMERAS.lock().unwrap();
            reg.values()
                .filter_map(|inst| {
                    let sid = inst.surface_id.clone()?;
                    if inst.stream_layer.lock().unwrap().is_some() {
                        return None;
                    }
                    let s = inst.shared.lock().unwrap();
                    let has_frame = s.open && s.frame_seq > 0;
                    drop(s);
                    if has_frame {
                        Some((sid, Arc::clone(&inst.stream_layer)))
                    } else {
                        None
                    }
                })
                .collect()
        };
        for (sid, slot) in need_attach {
            Self::try_attach_stream(&sid, &slot);
        }

        // 阶段1：快照待上屏帧（锁内只取数据，不做曲面分发，避免 CAMERAS->注册表 嵌套锁）
        type Pending = (String, String, Arc<Vec<u8>>, u32, u32, u64);
        let pending: Vec<Pending> = {
            let reg = CAMERAS.lock().unwrap();
            reg.iter()
                .filter_map(|(key, inst)| {
                    let sid = inst.surface_id.clone()?;
                    let s = inst.shared.lock().unwrap();
                    if !s.open || s.frame_seq <= inst.painted_seq {
                        return None;
                    }
                    // 已由 GPU 直传上屏的帧：capture() 仍可读，但 tick 不再搬运到 CPU
                    // 双缓冲（否则双份显示 + 每帧一次无谓 UI 脏区）。
                    if s.frame_seq <= s.gpu_painted_seq {
                        return None;
                    }
                    let frame = s.frame.as_ref()?;
                    Some((
                        key.clone(),
                        sid,
                        Arc::clone(&frame.rgba),
                        frame.width,
                        frame.height,
                        s.frame_seq,
                    ))
                })
                .collect()
        };
        if pending.is_empty() {
            return false;
        }

        // 阶段2：遍历全部视图的 Surface，按字符串 id 命中并绘制。走增量分发
        // paint_surfaces_matching（仅命中曲面标脏、不登记全量渲染）：摄像头连续帧若每帧
        // 强制全量重渲整窗（含全部文本/背景）会拖垮帧率，增量路径只重画曲面矩形；
        // Surface::render 每帧先铺自身背景再裁剪输出前台缓冲，letterbox 区无残影。
        // 同时按 contain 适配尺寸收集预览目标尺寸，供采集侧下一帧预降采样。
        let mut painted: HashMap<String, u64> = HashMap::new();
        let mut targets: HashMap<String, (u32, u32)> = HashMap::new();
        WidgetFactory::paint_surfaces_matching(|surface| {
            let mut hit = false;
            for (key, sid, rgba, fw, fh, seq) in &pending {
                if sid == &surface.id {
                    if surface.width > 0.0 && surface.height > 0.0 && *fw > 0 && *fh > 0 {
                        let scale =
                            (surface.width / (*fw) as f32).min(surface.height / (*fh) as f32);
                        let tw = ((*fw) as f32 * scale).floor().max(1.0) as u32;
                        let th = ((*fh) as f32 * scale).floor().max(1.0) as u32;
                        targets.insert(key.clone(), (tw, th));
                    }
                    paint_frame_to_surface(surface, rgba, *fw, *fh);
                    painted.insert(key.clone(), *seq);
                    hit = true;
                }
            }
            hit
        });

        // 阶段3：回写已上屏序号与预览目标尺寸（仅命中的实例）
        if !painted.is_empty() || !targets.is_empty() {
            let mut reg = CAMERAS.lock().unwrap();
            for (key, seq) in &painted {
                if let Some(inst) = reg.get_mut(key) {
                    inst.painted_seq = *seq;
                }
            }
            for (key, (tw, th)) in &targets {
                if let Some(inst) = reg.get_mut(key) {
                    inst.target.store(pack_target(*tw, *th), Ordering::Relaxed);
                }
            }
        }
        !painted.is_empty()
    }

    /// 桌面内建枚举（nokhwa）：一次系统级设备查询，不打开任何设备。
    #[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
    fn query_builtin_devices() -> Vec<CameraDevice> {
        use nokhwa::utils::ApiBackend;

        // `ApiBackend::Auto` 由 nokhwa 按编译进来的原生后端分派（本仓开的是 `input-native`，
        // 即 Windows=MSMF / macOS=AVFoundation / Linux=V4L2），调用方不必关心平台差异。
        let infos = match nokhwa::query(ApiBackend::Auto) {
            Ok(infos) => infos,
            Err(e) => {
                // 枚举失败多半是该平台后端本身起不来（缺库/环境异常），不等同「没有摄像头」：
                // 记一条 warn 供排查，对外仍只给空表，与其余各端口径一致。
                tracing::warn!("[Camera] 枚举摄像头失败: {e}");
                return Vec::new();
            }
        };
        infos
            .iter()
            .enumerate()
            .map(|(pos, info)| {
                // 序号优先取平台给的数字索引：`Camera::open` 内部正是按 `CameraIndex::Index(index)`
                // 打开的，两者必须同一口径；拿不到（索引是字符串路径）才退回列表位次。
                let index = info.index().as_index().unwrap_or(pos as u32) as usize;
                let name = info.human_name();
                let unique_id = info.misc();
                CameraDevice {
                    index,
                    name: if name.is_empty() {
                        format!("摄像头 {index}")
                    } else {
                        name
                    },
                    // misc 是平台侧的补充标识（Windows 的符号链接、macOS 的 device id）；
                    // 为空时退化成 nokhwa 的索引字符串，至少保证 unique_id 有区分度。
                    unique_id: if unique_id.is_empty() {
                        info.index().as_string()
                    } else {
                        unique_id
                    },
                }
            })
            .collect()
    }

    /// 原生桌面采集线程：打开流 -> 循环取帧 -> 按源像素格式转 RGBA -> 预降采样 -> 写共享状态。
    #[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
    fn spawn_worker(args: SpawnWorkerArgs) -> JoinHandle<()> {
    let SpawnWorkerArgs { id, shared, stop, index, width, height, fps, target, recorder, stream_layer } = args;
        std::thread::Builder::new()
            .name(format!("huiyu-camera-{id}"))
            .spawn(move || {
                camera_worker(CameraWorkerArgs { id, shared, stop, index, width, height, fps, target, recorder, stream_layer })
            })
            .expect("spawn camera worker thread")
    }
}

/// 把一帧 RGBA 画面绘制到曲面：contain 等比缩放、居中，写入后备缓冲并提交。
/// 绘制坐标遵循 Surface 契约——使用含曲面原点的**绝对坐标**。
fn paint_frame_to_surface(surface: &mut Surface, rgba: &Arc<Vec<u8>>, fw: u32, fh: u32) {
    if !surface.lock_canvas() {
        return;
    }
    surface.clear();
    if surface.width > 0.0 && surface.height > 0.0 && fw > 0 && fh > 0 {
        let scale = (surface.width / fw as f32).min(surface.height / fh as f32);
        let dw = fw as f32 * scale;
        let dh = fh as f32 * scale;
        let dx = surface.x + (surface.width - dw) / 2.0;
        let dy = surface.y + (surface.height - dh) / 2.0;
        // 摄像头帧 alpha 恒为 255（buffer_to_rgba 生成），非预乘值与预乘值完全相同，
        // 故标记为已预乘让渲染后端跳过每帧整幅（可达数 MB）的逐像素转换——与 Video 同理。
        surface.add_shape(Shape::Image(ImageData::new_premultiplied(
            Arc::clone(rgba),
            fw,
            fh,
            dx,
            dy,
            dw,
            dh,
        )));
    }
    surface.unlock_canvas_and_post();
}

/// 一帧的**上屏投递出口**：GPU 流层直传优先，未挂接/被拒则回落 CPU 双缓冲。
///
/// 这是 S3「交帧即刷」与 A3「高频接 GPU」的汇合点，桌面 worker 与平台后端
/// `Camera::publish` 共用同一口径：
///
/// - **GPU 直传**（`stream_layer` 已挂接）：`push_frame` 直接把像素送进层纹理（不触碰
///   widget 锁、不进 UI 光栅），随后 `request_redraw_dirty_static()` 唤醒一次脏渲染——
///   渲染门 `stream_has_pending` 在 UI 零脏时也放行 present，帧率由产帧节拍 + vsync 决定，
///   **不再受 33ms tick 压顶**。同时把帧号记进 `gpu_painted_seq`，让 `tick_paint_all` 跳过
///   这些帧、不搬运到 CPU 双缓冲（避免双份显示和无谓 UI 脏区）。
/// - **CPU 兜底**：只写 `shared.frame` / `frame_seq`，维持原语义——由 `tick_paint_all`
///   在 33ms tick 里搬运到曲面双缓冲。此路径与改造前逐位一致。
///
/// 摄像头帧 alpha 恒为 255（非预乘 == 预乘），故可直接当预乘像素交层，省掉整幅转换。
/// 返回值：`true` = 本帧走了 GPU 直传（调用方据此记性能/日志）。
fn deliver_frame(
    shared: &Mutex<CameraShared>,
    stream_layer: &Mutex<Option<Arc<dyn StreamHandle>>>,
    rgba: Arc<Vec<u8>>,
    fw: u32,
    fh: u32,
    timestamp_us: u64,
    // S5 原始分辨率帧（降采样前的一份），与预览帧同帧号同时间戳；None = 无独立原始帧。
    full: Option<(Arc<Vec<u8>>, u32, u32)>,
) -> bool {
    // 先取流层句柄的快照：锁只在 UI 线程填充时短暂持有，采集线程只读一个 Arc clone，
    // 不在持锁期间 push_frame（push_frame 契约不阻塞、不触碰 GPU，但也不该占着共享锁）。
    let layer = stream_layer.lock().unwrap().clone();
    if let Some(layer) = layer
        && layer.push_frame(&rgba, fw, fh) {
            let mut s = shared.lock().unwrap();
            if s.open {
                s.frame_seq += 1;
                s.frame = Some(CameraFrame {
                    rgba,
                    width: fw,
                    height: fh,
                    timestamp_us,
                    frame_seq: s.frame_seq,
                });
                if let Some((full_rgba, ffw, ffh)) = full {
                    s.full_frame = Some(CameraFrame {
                        rgba: full_rgba,
                        width: ffw,
                        height: ffh,
                        timestamp_us,
                        frame_seq: s.frame_seq,
                    });
                }
                // 标记已由 GPU 上屏：capture() 仍拿到最新帧，但 tick 不再搬运这份像素。
                s.gpu_painted_seq = s.frame_seq;
                drop(s);
                // 交帧 + 显式唤醒两步缺一不可（m105_stream_probe 已验证的契约）：
                // 少唤醒则画面等到下次 UI 变动才动（像卡死）。
                Application::request_redraw_dirty_static();
                return true;
            }
        }
        // 层被拒（尺寸非法/已释放）：静默回落 CPU，记录可观测的帧号不动。

    // CPU 兜底：维持原语义，写共享状态等 tick 搬运。
    let mut s = shared.lock().unwrap();
    if s.open {
        s.frame_seq += 1;
        s.frame = Some(CameraFrame {
            rgba,
            width: fw,
            height: fh,
            timestamp_us,
            frame_seq: s.frame_seq,
        });
        if let Some((full_rgba, ffw, ffh)) = full {
            s.full_frame = Some(CameraFrame {
                rgba: full_rgba,
                width: ffw,
                height: ffh,
                timestamp_us,
                frame_seq: s.frame_seq,
            });
        }
    }
    false
}

/// 原生摄像头采集主循环（nokhwa）。线程私有，不跨线程持有 Camera 对象。
#[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
fn camera_worker(args: CameraWorkerArgs) {
    let CameraWorkerArgs { id, shared, stop, index, width, height, fps, target, recorder, stream_layer } = args;
    use nokhwa::pixel_format::RgbAFormat;
    use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution};
    use nokhwa::Camera as NokhwaCamera;

    // 失败回报统一走 Camera::report_error：它把状态写回注册表并弹一条通知——open 已改
    // 为异步受理，调用方拿不到本处的错误串，只能靠这条通路告知用户。
    let fail = |msg: String| Camera::report_error(&id, msg);

    // 请求 RGBA 解码格式 + 该分辨率下最高帧率（MJPEG/YUYV 源帧在下方手工转 RGBA）。
    // 设备打开/开流有限次重试：`close` 改为异步回收后，紧随其后的重新 `open` 可能撞上
    // 旧采集线程尚未 `stop_stream`/释放设备的短暂窗口（尤其 Windows MSMF 设备独占），
    // 单次尝试会误报“打开失败”。每次退避 ~120ms、累计 ~1s；本重试完全跑在采集线程里，
    // UI 线程早已返回（open 不再同步等待），所以不会拖住点击响应。stop 置位则立即放弃。
    let mut retries: u32 = 0;
    let mut cam = loop {
        let requested = RequestedFormat::new::<RgbAFormat>(RequestedFormatType::HighestResolution(
            Resolution::new(width, height),
        ));
        let opened = NokhwaCamera::new(CameraIndex::Index(index as u32), requested)
            .and_then(|mut c| {
                // 期望帧率微调：部分后端支持在开流前设置帧率，失败静默忽略
                if fps > 0 {
                    let _ = c.set_frame_rate(fps);
                }
                c.open_stream().map(|_| c)
            });
        match opened {
            Ok(c) => break c,
            Err(e) => {
                retries += 1;
                if stop.load(Ordering::SeqCst) || retries >= 9 {
                    fail(format!("打开摄像头失败: {e}"));
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
        }
    };
    Camera::report_opened(&id);

    let mut consec_err: u32 = 0;
    // 性能取证：每 30 帧采样一次采集侧实际帧率/帧尺寸/源格式（RUST_LOG=debug）。
    let mut cam_frames: u64 = 0;
    let mut t_last = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        match cam.frame() {
            Ok(buffer) => {
                consec_err = 0;
                let res = buffer.resolution();
                let src_fmt = buffer.source_frame_format();
                let mut fw = res.width();
                let mut fh = res.height();
                let rgba = match buffer_to_rgba(src_fmt, res, buffer.buffer()) {
                    Some(v) => v,
                    None => continue, // 未知源格式：跳过该帧
                };
                // 时间戳只取一次：预览帧与录像样本共用同一个时刻，两者进度才对得上
                let timestamp_us = shared
                    .lock()
                    .unwrap()
                    .t0
                    .elapsed()
                    .as_micros()
                    .min(u64::MAX as u128) as u64;
                // 录像分流：必须在预览降采样**之前**投递——否则录像分辨率会被曲面尺寸
                // （可能只有几百像素宽）拖低；未录像时 feed 是零成本 no-op。
                recorder.feed(&rgba, fw, fh, timestamp_us);
                // S5 原始帧出口：在预览降采样之前留一份原始分辨率像素（Arc 克隆廉价），
                // 与录像同源；未绑定/未取用时也只是多一次 Arc 引用、不额外拷贝像素。
                let full_rgba = Arc::new(rgba);
                let full = Some((full_rgba.clone(), fw, fh));
                // 预览预降采样（只缩不放，尺寸差要求明显，避免同尺寸往返）：在采集线程
                // 把整幅帧缩到 UI 侧写入的曲面目标尺寸，渲染侧随后退化为≈1:1 拷贝，
                // 避免每帧在 UI 线程对整幅源图（可达 0.9M 像素）重采样。
                let (tw, th) = unpack_target(target.load(Ordering::Relaxed));
                let mut rgba = full_rgba;
                if tw > 2 && th > 2 && tw < fw && th < fh {
                    let (small, sw, sh) = downsample_rgba((*rgba).clone(), fw, fh, tw, th);
                    rgba = Arc::new(small);
                    fw = sw;
                    fh = sh;
                }
                cam_frames += 1;
                if cam_frames.is_multiple_of(30) {
                    let el = t_last.elapsed();
                    t_last = Instant::now();
                    tracing::debug!(
                        "[PERF-cam] 30 frames in {:.0}ms (~{:.1} fps), out {}x{}, src_fmt={:?}",
                        el.as_secs_f64() * 1000.0,
                        30.0 / el.as_secs_f64(),
                        fw,
                        fh,
                        src_fmt
                    );
                }
                // S3/A3：统一投递出口——GPU 直传优先（绕开 33ms tick），CPU 兜底。
                // `rgba` 已从 Vec 交给这里，deliver_frame 内部按需 Arc 包装。
                deliver_frame(
                    &shared,
                    &stream_layer,
                    rgba,
                    fw,
                    fh,
                    timestamp_us,
                    full,
                );
            }
            Err(e) => {
                consec_err += 1;
                if consec_err == 30 {
                    // 连续失败到一定量才记录（单帧抖动/丢帧属正常）
                    let mut s = shared.lock().unwrap();
                    s.error = Some(format!("取帧失败: {e}"));
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    }

    // 退出前释放设备并复位状态
    let _ = cam.stop_stream();
    let mut s = shared.lock().unwrap();
    s.open = false;
}

/// 把整幅 RGBA 预降采样到预览目标尺寸（image crate 双线性 Triangle，采集线程执行）。
/// 数据/尺寸不符时原样返回（保留整幅帧），成功时返回缩放后数据与尺寸。
#[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
fn downsample_rgba(
    rgba: Vec<u8>,
    fw: u32,
    fh: u32,
    tw: u32,
    th: u32,
) -> (Vec<u8>, u32, u32) {
    if rgba.len() != (fw as usize) * (fh as usize) * 4 {
        return (rgba, fw, fh);
    }
    let src = image::RgbaImage::from_raw(fw, fh, rgba).expect("len checked");
    let dst = image::imageops::resize(&src, tw, th, image::imageops::FilterType::Triangle);
    (dst.into_raw(), tw, th)
}

/// 源帧格式 -> RGBA8888（非预乘，alpha=255）。
#[cfg(all(feature = "camera", any(windows, target_os = "macos", target_os = "linux")))]
fn buffer_to_rgba(
    format: nokhwa::utils::FrameFormat,
    res: nokhwa::utils::Resolution,
    data: &[u8],
) -> Option<Vec<u8>> {
    use nokhwa::utils::{mjpeg_to_rgb, nv12_to_rgb, yuyv422_to_rgb, FrameFormat};
    match format {
        FrameFormat::RAWRGB => {
            let n = (res.width() as usize) * (res.height() as usize);
            if data.len() < n * 3 {
                return None;
            }
            let mut out = Vec::with_capacity(n * 4);
            for px in data.as_chunks::<3>().0.iter().take(n) {
                out.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
            Some(out)
        }
        FrameFormat::RAWBGR => {
            let n = (res.width() as usize) * (res.height() as usize);
            if data.len() < n * 3 {
                return None;
            }
            // nokhwa 的 BGR 转换按 2x2 宏像素处理且要求偶数分辨率，这里直接三通道交换
            let mut out = Vec::with_capacity(n * 4);
            for px in data.as_chunks::<3>().0.iter().take(n) {
                out.extend_from_slice(&[px[2], px[1], px[0], 255]);
            }
            Some(out)
        }
        FrameFormat::YUYV => yuyv422_to_rgb(data, true).ok(),
        FrameFormat::NV12 => nv12_to_rgb(res, data, true).ok(),
        FrameFormat::MJPEG => mjpeg_to_rgb(data, true).ok(),
        FrameFormat::GRAY => {
            let n = (res.width() as usize) * (res.height() as usize);
            if data.len() < n {
                return None;
            }
            let mut out = Vec::with_capacity(n * 4);
            for &g in data.iter().take(n) {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            Some(out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **advice §1.1 门禁**：运行期停用后 `open` 必须拒受理并给出可读原因，恢复后档位还原。
    ///
    /// 判据选「拒受理 + 原因可读」而不是「设备没被打开」：单测环境无摄像头，后者无法区分
    /// 「被开关拦下」与「本来就没设备」；而 `supported()`/`error()` 两个读数足以钉住开关生效。
    #[test]
    fn runtime_switch_refuses_open_and_reports_reason() {
        let prev = Camera::set_enabled(false);
        assert!(!Camera::is_enabled());
        // 停用期：先拿到读数，再立刻恢复档位（不让全局开关在并行测试里多停留一瞬）。
        let refused = Camera::open("__advice_1_1", 0, 640, 480, 30);
        let reason = Camera::error("__advice_1_1");
        let supported_while_off = Camera::supported();
        Camera::set_enabled(prev);

        assert!(!refused, "停用期 open 必须拒受理");
        assert!(!supported_while_off, "停用期 supported 必须报 false（页面据此给文案）");
        let msg = reason.unwrap_or_default();
        assert!(msg.contains("停用"), "被拒原因要能直接读懂，实际：{msg}");
        assert!(
            !CAMERAS.lock().unwrap().contains_key("__advice_1_1"),
            "被拒的 open 不得在实例表里留半开记录"
        );
        assert!(Camera::is_enabled(), "恢复后档位必须还原");
        Camera::close("__advice_1_1");
    }

    /// 记录交帧的流层句柄 mock（A3/S3 门禁）。
    struct RecordingLayer {
        pushed: Mutex<Vec<(u32, u32)>>,
        accept: bool,
    }
    impl StreamHandle for RecordingLayer {
        fn push_frame(&self, _rgba: &[u8], w: u32, h: u32) -> bool {
            if self.accept {
                self.pushed.lock().unwrap().push((w, h));
            }
            self.accept
        }
        fn set_rect(&self, _x: f32, _y: f32, _w: f32, _h: f32) {}
        fn seq(&self) -> u64 { self.pushed.lock().unwrap().len() as u64 }
    }

    /// **A3 门禁**：挂了流层后 `deliver_frame` 必须走 GPU 直传——帧进层纹理、
    /// `gpu_painted_seq` 追平 frame_seq（tick 据此跳过搬运，避免双份显示），且 capture 仍可读。
    #[test]
    fn deliver_frame_uses_gpu_stream_and_marks_gpu_painted_seq() {
        let shared = Arc::new(Mutex::new(CameraShared::new()));
        shared.lock().unwrap().open = true;
        let layer = Arc::new(RecordingLayer { pushed: Mutex::new(Vec::new()), accept: true });
        let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> =
            Arc::new(Mutex::new(Some(layer.clone() as Arc<dyn StreamHandle>)));

        let used_gpu = deliver_frame(&shared, &slot, Arc::new(vec![255u8; 4 * 4]), 2, 2, 123, None);

        assert!(used_gpu, "已挂流层应走 GPU 直传");
        assert_eq!(layer.pushed.lock().unwrap().as_slice(), &[(2, 2)], "帧应送进层纹理");
        let s = shared.lock().unwrap();
        assert_eq!(s.frame_seq, 1);
        assert_eq!(s.gpu_painted_seq, 1, "GPU 帧必须标记，tick 才不会重复搬运");
        assert!(s.frame.is_some(), "capture() 仍须能读到最新帧");
    }

    /// **CPU 兜底门禁**：未挂流层 / 层拒绝时 `deliver_frame` 只写共享状态，
    /// `gpu_painted_seq` 保持 0（帧留给 tick 搬运），与改造前语义逐位一致。
    #[test]
    fn deliver_frame_falls_back_to_cpu_when_no_stream() {
        for with_rejecting_layer in [false, true] {
            let shared = Arc::new(Mutex::new(CameraShared::new()));
            shared.lock().unwrap().open = true;
            let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> = Arc::new(Mutex::new(None));
            if with_rejecting_layer {
                let rejecting = Arc::new(RecordingLayer { pushed: Mutex::new(Vec::new()), accept: false });
                *slot.lock().unwrap() = Some(rejecting as Arc<dyn StreamHandle>);
            }

            let used_gpu = deliver_frame(&shared, &slot, Arc::new(vec![255u8; 4]), 1, 1, 7, None);

            assert!(!used_gpu, "无流层/层拒绝应回落 CPU");
            let s = shared.lock().unwrap();
            assert_eq!(s.frame_seq, 1, "CPU 兜底仍须写帧序号供 tick 消费");
            assert_eq!(s.gpu_painted_seq, 0, "CPU 帧不得标记 GPU，否则 tick 跳过搬运画面停旧帧");
        }
    }

    /// **S5 门禁**：原始分辨率帧与预览帧同帧号、同时间戳，尺寸各自保留。
    /// 采集线程预降采样到预览尺寸（2x2）后，capture_full 仍应拿到原始 4x4 与全量像素。
    #[test]
    fn capture_full_keeps_original_size_and_shares_frame_seq() {
        let shared = Arc::new(Mutex::new(CameraShared::new()));
        shared.lock().unwrap().open = true;
        let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> = Arc::new(Mutex::new(None));

        let preview = Arc::new(vec![9u8; 4 * 2 * 2]); // 2x2 预览帧
        let original = (Arc::new(vec![7u8; 4 * 4 * 4]), 4u32, 4u32); // 4x4 原始帧
        deliver_frame(&shared, &slot, preview, 2, 2, 555, Some(original));

        let s = shared.lock().unwrap();
        let prev = s.frame.as_ref().unwrap();
        let full = s.full_frame.as_ref().unwrap();
        assert_eq!((prev.width, prev.height), (2, 2), "预览帧是降采样尺寸");
        assert_eq!((full.width, full.height), (4, 4), "原始帧保留采集分辨率");
        assert_eq!(full.rgba.len(), 4 * 4 * 4, "原始帧是全量像素");
        assert_eq!(prev.frame_seq, full.frame_seq, "两路必须同帧号，供应用侧对齐");
        assert_eq!(prev.frame_seq, s.frame_seq);
        assert_eq!(prev.timestamp_us, full.timestamp_us);
        assert_eq!(full.timestamp_us, 555);
    }

    /// **S5 门禁**：无原始帧传入时 full_frame 保持 None（未绑定采集路径零副作用）。
    #[test]
    fn capture_full_stays_none_without_full_frame() {
        let shared = Arc::new(Mutex::new(CameraShared::new()));
        shared.lock().unwrap().open = true;
        let slot: Arc<Mutex<Option<Arc<dyn StreamHandle>>>> = Arc::new(Mutex::new(None));
        deliver_frame(&shared, &slot, Arc::new(vec![255u8; 4]), 1, 1, 0, None);
        assert!(shared.lock().unwrap().full_frame.is_none());
    }
}
