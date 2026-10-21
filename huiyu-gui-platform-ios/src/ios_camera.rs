//! iOS 摄像头后端：AVFoundation 采集会话（`AVCaptureSession` + `AVCaptureVideoDataOutput`）
//!
//! 由 [`install`](crate::ios_platform::install) 注入 core 的
//! [`CameraOps`](huiyu_gui_core::platform::CameraOps) 槽，**契约与 android 后端逐条对齐**：
//! - `open` 只做**受理**：起一条 `huiyu-camera-<id>` 后台线程即刻返回（UI 线程零阻塞），
//!   终态由该线程经 `Camera::report_opened` / `Camera::report_error` 回报；
//! - `close` 只置停止标志、**绝不 join**（UI 消息循环单线程，一阻塞整条循环就停摆）；
//! - 帧经 `Camera::publish` 上屏，且先按 `Camera::preview_target` 做预降采样。
//!
//! 与 android（NDK 主动拉帧）最大的差别：AVFoundation 是**推帧**模型 ——
//! `captureOutput:didOutputSampleBuffer:fromConnection:` 在我们交给它的**串行 dispatch queue**
//! 上回调。于是「取帧循环」变成 delegate 回调里的「转 RGBA + publish」，采集线程退化为
//! 纯粹的**看门狗**（等授权 → 建会话 → 盯停帧 → 收尾）。
//!
//! ⚠ 四条决定下面形状的因素：
//! 1. **用 objc2 类型化绑定而非裸 `msg_send`**：本仓只能在 Windows 上
//!    `cargo check --target aarch64-apple-ios`，selector/参数写错在裸调用里不报错、到真机才
//!    崩（unrecognized selector）；类型化绑定把它们全部挡在编译期。
//! 2. **像素格式尽力而为**：给 output 设 `kCVPixelBufferPixelFormatTypeKey = 32BGRA`，让平台
//!    代做 YUV→RGB（我们只换通道）。但该设置可能被设备/系统忽略（iOS 模拟器上就常无效），
//!    默认落到 `420v`，所以 [`extract_rgba`] 同时保留 NV12 双平面分支——只认 BGRA 会一帧不出。
//! 3. **`startRunning` 绝不在主线程调**（Apple 明示它会阻塞调用线程）：本文件的会话操作全部
//!    发生在自己的采集线程，天然合规；授权弹窗由系统负责，`requestAccessForMediaType` 可在
//!    任意线程发起，**不需要**像 android 那样经壳 Java 桥切主线程。
//! 4. **iOS 无法指定任意分辨率**：只能挑 `AVCaptureSessionPreset` 固定档，故按请求尺寸就近
//!    选一个设备支持的档（[`pick_preset`]），拿不到就报失败——与 android 的「分辨率退化重试」
//!    等价，但候选集由系统 preset 决定。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use huiyu_gui_core::component::widget::camera::{Camera, CameraDevice};
use huiyu_gui_core::platform::CameraOps;

use block2::RcBlock;
use dispatch2::{DispatchQueue, DispatchRetained};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, ProtocolObject};
use objc2::{define_class, msg_send, AnyThread, ClassType, DefinedClass};
use objc2_av_foundation::{
    AVAuthorizationStatus, AVCaptureConnection, AVCaptureDevice, AVCaptureDeviceInput,
    AVCaptureDevicePosition, AVCaptureOutput, AVCaptureSession, AVCaptureSessionPreset, AVCaptureSessionPreset640x480,
    AVCaptureSessionPreset960x540, AVCaptureSessionPreset1280x720, AVCaptureSessionPreset1920x1080,
    AVCaptureSessionPreset3840x2160, AVCaptureSessionPresetiFrame960x540,
    AVCaptureSessionPresetiFrame1280x720, AVCaptureVideoDataOutput,
    AVCaptureVideoDataOutputSampleBufferDelegate, AVMediaType, AVMediaTypeVideo,
};
use objc2_core_media::CMSampleBuffer;
use objc2_core_video::{
    kCVPixelBufferPixelFormatTypeKey, kCVPixelFormatType_32BGRA, kCVPixelFormatType_32RGBA,
    kCVPixelFormatType_420YpCbCr8BiPlanarFullRange, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
    kCVReturnSuccess, CVPixelBuffer, CVPixelBufferGetBaseAddress,
    CVPixelBufferGetBaseAddressOfPlane, CVPixelBufferGetBytesPerRow,
    CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetDataSize, CVPixelBufferGetHeight,
    CVPixelBufferGetHeightOfPlane, CVPixelBufferGetPixelFormatType, CVPixelBufferGetPlaneCount,
    CVPixelBufferGetWidth, CVPixelBufferGetWidthOfPlane, CVPixelBufferLockBaseAddress,
    CVPixelBufferLockFlags, CVPixelBufferUnlockBaseAddress,
};
use objc2_foundation::{
    NSDictionary, NSMutableDictionary, NSCopying, NSNumber, NSObject, NSObjectProtocol, NSString,
};

/// 在途会话表：`id` → 停止标志。语义与 android 侧同名表一致（close 只置位，采集线程自己摘）。
fn sessions() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static SLOT: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 摄像头采集的 iOS 后端。无状态：真正的会话活在采集线程与 [`sessions`] 表里。
pub struct IosCamera;

impl CameraOps for IosCamera {
    fn open(&self, id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool {
        let stop = Arc::new(AtomicBool::new(false));
        // 同 id 若还有在途采集（理论上前一次 close 已置位，这里是竞态兜底）：先叫停
        let old = sessions()
            .lock()
            .expect("ios camera slots poisoned")
            .insert(id.to_string(), Arc::clone(&stop));
        if let Some(prev) = old {
            prev.store(true, Ordering::SeqCst);
        }
        let thread_id = id.to_string();
        let thread_stop = Arc::clone(&stop);
        let spawn = std::thread::Builder::new()
            .name(format!("huiyu-camera-{id}"))
            .spawn(move || {
                capture_thread(thread_id, thread_stop, index, width, height, fps);
            });
        match spawn {
            Ok(_) => true,
            Err(e) => {
                // 起线程都失败（极端口资源耗尽）：摘表 + 直接判终态失败
                remove_session(id, &stop);
                tracing::warn!("[IosCamera] 启动采集线程失败: {e}");
                Camera::report_error(id, &format!("启动摄像头采集线程失败：{e}"));
                false
            }
        }
    }

    /// 只置停止标志后立即返回：**绝不 join**（`stopRunning` 会等在途回调跑完，可能上百毫秒，
    /// 压在 UI 线程上就是整条循环停摆）。会话回收由采集线程自己完成。
    fn close(&self, id: &str) {
        if let Some(stop) = sessions().lock().expect("ios camera slots poisoned").get(id) {
            stop.store(true, Ordering::SeqCst);
        }
    }

    /// 枚举系统相机（转交 [`list_av_capture_devices`]）。
    ///
    /// 可在 UI 线程直调：`devicesWithMediaType` 不碰设备也不开流，且**不需要摄像头授权**
    /// （`NSCameraUsageDescription` + requestAccess 只约束 `startRunning`），不会弹系统弹窗。
    fn list_devices(&self) -> Vec<CameraDevice> {
        list_av_capture_devices()
    }
}

/// 摘除本线程登记项：仅当表里仍是自己的标志时才删（同 id 重开后表项已换新，不能误删）。
fn remove_session(id: &str, mine: &Arc<AtomicBool>) {
    let mut map = sessions().lock().expect("ios camera slots poisoned");
    if map.get(id).map(|s| Arc::ptr_eq(s, mine)).unwrap_or(false) {
        map.remove(id);
    }
}

// ---------------------------------------------------------------------------
// 跨线程状态
// ---------------------------------------------------------------------------

/// delegate 回调（dispatch queue 线程）与看门狗（采集线程）共享的状态。
///
/// 时间戳用 epoch 毫秒而非 `Instant`：`Instant` 不是 `Sync`，而这两个线程都要读同一份值。
#[derive(Default)]
struct Shared {
    /// 最近一次**收到帧**的时刻（0 = 还没收到过任何帧）
    last_frame_ms: AtomicU64,
    /// 最近一次 publish 的时刻（用于把系统推帧速率限到调用方要求的 fps）
    last_publish_ms: AtomicU64,
    /// 期望出帧间隔（毫秒）
    period_ms: AtomicU64,
    /// 已发布帧数（仅诊断）
    frames: AtomicU64,
    /// 采集线程已收尾：置位后 delegate 立即返回，不再触碰 core 状态
    finished: AtomicBool,
}

/// epoch 毫秒（跨线程可比较）。
fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// delegate 的成员变量：只放 Send + Sync 的东西（回调线程与采集线程不是同一个）。
struct FrameSinkIvars {
    id: String,
    shared: Arc<Shared>,
}

define_class! {
    // SAFETY:
    // - 父类 NSObject 无额外子类化要求；本类型不实现 Drop（ivars 由 objc2 的 dealloc 桥释放）。
    // - ivars 为 `String + Arc<原子量>`：Send + Sync，满足「回调发生在别的线程」的前提。
    #[unsafe(super(NSObject))]
    #[name = "HuiyuCameraFrameSink"]
    #[ivars = FrameSinkIvars]
    struct FrameSink;

    unsafe impl NSObjectProtocol for FrameSink {}

    unsafe impl AVCaptureVideoDataOutputSampleBufferDelegate for FrameSink {
        // 用 `method(...)` 而不用 `method_id(...)`：后者把返回值统一按 `RetainedReturnValue` 走
        // `MessageReceiveRetained`（只吃 `Retained<T>` / `Option<Retained<T>>`），void 回调编译不过。
        // `method(...)` 会按选择子前缀推导内存语义：本选择子不以 new/init/copy 开头 → 无所有权转移。
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        unsafe fn on_sample_buffer(
            &self,
            _output: &AVCaptureOutput,
            sample_buffer: &CMSampleBuffer,
            _connection: &AVCaptureConnection,
        ) {
            let ivars = self.ivars();
            let shared = &ivars.shared;
            // 收尾后才排到队的在途回调：直接丢，避免污染已关闭的 core 状态
            if shared.finished.load(Ordering::Relaxed) {
                return;
            }
            shared.last_frame_ms.store(now_ms(), Ordering::Relaxed);

            // 限流：AVFoundation 按设备帧率（常 30fps）推帧，快过调用方要求就丢帧。
            // 注意 last_frame_ms 已在上面更新——「收到过帧」是设备健在的证据，与是否上屏无关。
            let period = shared.period_ms.load(Ordering::Relaxed);
            let now = now_ms();
            if period > 0 && now.saturating_sub(shared.last_publish_ms.load(Ordering::Relaxed)) < period {
                return;
            }
            shared.last_publish_ms.store(now, Ordering::Relaxed);

            // image_buffer 返回 CFRetained<CVImageBuffer>，而 `CVPixelBuffer` 就是
            // `CVImageBuffer` 的类型别名（见 objc2-core-video），故无需 downcast 直接用。
            let Some(buffer) = (unsafe { sample_buffer.image_buffer() }) else {
                return;
            };
            let Some((rgba, w, h)) = extract_rgba(&buffer) else {
                return;
            };
            // 预降采样：按 UI 侧写入的曲面目标尺寸缩（只缩不放），让渲染侧退化为 ≈1:1 拷贝
            let (tw, th) = Camera::preview_target(&ivars.id);
            let (rgba, w, h) = downscale(rgba, w, h, tw, th);
            Camera::publish(&ivars.id, rgba, w, h);
            let n = shared.frames.fetch_add(1, Ordering::Relaxed) + 1;
            if n % 60 == 0 {
                tracing::debug!("[PERF-cam-ios] 60 帧已上屏 '{id}'，输出 {w}x{h}", id = ivars.id);
            }
        }
    }
}

/// 建 delegate 实例（`alloc` + ivars + `init`，objc2 文档给出的标准姿势）。
fn new_frame_sink(id: String, shared: Arc<Shared>) -> Retained<FrameSink> {
    let this = FrameSink::alloc().set_ivars(FrameSinkIvars { id, shared });
    // SAFETY: `init` 是 NSObject 的指定初始化器，返回自身的有效强引用；`this` 已被 super 接管。
    unsafe { msg_send![super(this), init] }
}

// ---------------------------------------------------------------------------
// 线程主体
// ---------------------------------------------------------------------------

/// 采集线程主体：等权限 → 建会话 → 看门狗 → 收尾。
fn capture_thread(
    id: String,
    stop: Arc<AtomicBool>,
    index: usize,
    width: u32,
    height: u32,
    fps: u32,
) {
    // 1) 授权（被拒/超时都要给终态，否则 UI 侧的保活 tick 会一直空转）
    if let Err((e, cancelled)) = ensure_camera_permission(&stop) {
        // 取消是用户关了/离开了本页，不是故障：不报终态，静默收尾
        if !cancelled {
            Camera::report_error(&id, &e);
        }
        remove_session(&id, &stop);
        return;
    }
    if stop.load(Ordering::SeqCst) {
        remove_session(&id, &stop);
        return;
    }

    // 2) 建会话并起流
    let running = match build_session(&id, index, width, height, fps, &stop) {
        Ok(r) => r,
        Err(SessionError::Cancelled) => {
            remove_session(&id, &stop);
            return;
        }
        Err(SessionError::Failed(e)) => {
            // 建会话期间用户已关闭：不算故障
            if !stop.load(Ordering::SeqCst) {
                Camera::report_error(&id, &e);
            }
            remove_session(&id, &stop);
            return;
        }
    };

    // 3) 走到这里 startRunning 已返回、会话在跑，宣布就绪（首帧可能还差几十毫秒）
    Camera::report_opened(&id);
    let reason = watchdog(&stop, &running.shared);

    // 4) 收尾（置 finished → stopRunning → 释放 delegate/queue），再决定是否报终态
    running.teardown();
    if let Some(msg) = reason {
        Camera::report_error(&id, msg);
    }
    remove_session(&id, &stop);
}

/// 停帧时限：设备被更高优先级客户端抢占、或会话被系统回收时 AVFoundation 不会通知我们
/// （没有设备状态回调），只能靠「长时间没收到帧」发现。
const FRAME_STALL_TIMEOUT: Duration = Duration::from_secs(10);

/// 盯授权之外的停帧检测。返回 `Some(原因)` 表示需要报终态失败；`None` 表示用户主动关闭。
fn watchdog(stop: &AtomicBool, shared: &Shared) -> Option<&'static str> {
    let t0 = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        std::thread::sleep(Duration::from_millis(250));
        let last = shared.last_frame_ms.load(Ordering::Relaxed);
        if last == 0 {
            // 一起流就再没帧进来：多为设备被别的 App 独占（被抢占时 startRunning 仍会成功）
            if t0.elapsed() >= FRAME_STALL_TIMEOUT {
                return Some("摄像头没有输出画面（设备可能正被其他应用占用）");
            }
        } else if now_ms().saturating_sub(last) >= FRAME_STALL_TIMEOUT.as_millis() as u64 {
            return Some("摄像头已停止出帧（设备可能被系统或其他应用收回）");
        }
    }
}

// ---------------------------------------------------------------------------
// 权限
// ---------------------------------------------------------------------------

/// 取当前摄像头授权状态；`AVMediaTypeVideo` 是 extern 常量，理论上是 Option（框架不可用时为 None）。
fn authorization() -> Option<AVAuthorizationStatus> {
    let media = unsafe { AVMediaTypeVideo }?;
    Some(unsafe { AVCaptureDevice::authorizationStatusForMediaType(media) })
}

/// 确保已授予摄像头权限：已授予直接返回；未决则发起系统弹窗并**轮询等待**（上限 30s）。
/// 弹窗与结果记录全由系统负责（不像 android 需要壳侧主线程桥），故整条等待都在采集线程里。
/// 返回 `Err((说明, 是否用户取消))`。
fn ensure_camera_permission(stop: &AtomicBool) -> Result<(), (String, bool)> {
    let media = unsafe { AVMediaTypeVideo }.ok_or_else(|| {
        ("AVFoundation 不可用（系统未提供视频媒体类型）".to_string(), false)
    })?;
    match authorization() {
        Some(AVAuthorizationStatus::Authorized) => return Ok(()),
        Some(AVAuthorizationStatus::Denied) | Some(AVAuthorizationStatus::Restricted) => {
            return Err((
                "摄像头权限已被拒绝（请到 系统设置 → 隐私与安全 → 相机 中开启）".to_string(),
                false,
            ))
        }
        _ => {}
    }
    // NotDetermined：发起授权请求。completionHandler 会在任意 dispatch queue 上回调，
    // 我们只靠轮询 `authorization()` 取终态，故 handler 什么都不做（非捕获闭包，无 Drop 跨线程问题）。
    let block = RcBlock::new(|_granted: Bool| {});
    // SAFETY: handler 会被平台 `_Block_copy` 复制持有，RcBlock 允许按引用传入；
    //   非捕获闭包不含需要析构的状态，不存在二次释放。
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(media, &block) };

    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(200));
        if stop.load(Ordering::SeqCst) {
            return Err(("已取消".to_string(), true));
        }
        match authorization() {
            Some(AVAuthorizationStatus::Authorized) => {
                tracing::debug!("[IosCamera] 摄像头权限已授予");
                return Ok(());
            }
            Some(AVAuthorizationStatus::Denied) | Some(AVAuthorizationStatus::Restricted) => {
                return Err((
                    "摄像头权限未授予（授权框被拒绝或受家长控制限制）".to_string(),
                    false,
                ))
            }
            _ => {}
        }
    }
    Err(("摄像头权限未授予（授权框超时）".to_string(), false))
}

// ---------------------------------------------------------------------------
// 会话建立
// ---------------------------------------------------------------------------

/// 建会话失败分两类：用户已取消（不再尝试）与真失败（要报终态）。
enum SessionError {
    Cancelled,
    Failed(String),
}

/// 起流后的会话句柄集合。均在采集线程内构造与销毁（不跨线程移动，故无需 Send）。
struct Running {
    session: Retained<AVCaptureSession>,
    /// delegate 属性在 AVFoundation 里是 **weak**：这两个字段提供强引用，让它活到
    /// `stopRunning` 返回为止（`Option` 仅为在收尾时显式放手、并表明「读过了」）。
    delegate: Option<Retained<FrameSink>>,
    queue: Option<DispatchRetained<DispatchQueue>>,
    shared: Arc<Shared>,
}

impl Running {
    /// 停止采集并释放会话。顺序要紧：先立 finished 旗（在途回调自己短路），
    /// 再 `stopRunning`（它会等在途回调跑完），最后才放手 delegate/queue 的强引用。
    fn teardown(mut self) {
        self.shared.finished.store(true, Ordering::SeqCst);
        // SAFETY: stopRunning 允许在工作线程调用（Apple 只禁止主线程），本线程正合规。
        unsafe { self.session.stopRunning() };
        self.delegate = None;
        self.queue = None;
    }
}

/// 就近挑一个设备支持的采集档位：面积不小于请求值的最小档；面积差再按「放大代价更高」加权。
fn pick_preset(
    device: &AVCaptureDevice,
    width: u32,
    height: u32,
) -> Option<&'static AVCaptureSessionPreset> {
    let want_area = u64::from(width.max(1)) * u64::from(height.max(1));
    let candidates: [(u32, u32, &'static AVCaptureSessionPreset); 7] = unsafe {
        [
            (640, 480, AVCaptureSessionPreset640x480),
            (960, 540, AVCaptureSessionPreset960x540),
            (960, 540, AVCaptureSessionPresetiFrame960x540),
            (1280, 720, AVCaptureSessionPreset1280x720),
            (1280, 720, AVCaptureSessionPresetiFrame1280x720),
            (1920, 1080, AVCaptureSessionPreset1920x1080),
            (3840, 2160, AVCaptureSessionPreset3840x2160),
        ]
    };
    let mut chosen: Option<&'static AVCaptureSessionPreset> = None;
    let mut best = u64::MAX;
    for (w, h, preset) in candidates {
        let area = u64::from(w) * u64::from(h);
        // 低于请求值会让画面发糊（要放大），惩罚加倍
        let cost = if area >= want_area {
            area - want_area
        } else {
            (want_area - area) * 2
        };
        // SAFETY: preset 为框架常量字符串，device 由调用方持有且仍存活。
        if cost < best && unsafe { device.supportsAVCaptureSessionPreset(preset) } {
            best = cost;
            chosen = Some(preset);
        }
    }
    chosen
}

/// 枚举一次视频采集设备（与 [`pick_device`] 同源，都走 `devicesWithMediaType`）。
///
/// 序号按 AVFoundation 给的顺序从 0 编，与 `pick_device` 取第 `index` 个的口径完全一致；
/// `name` 取 `localizedName` 并括注方位，`unique_id` 取 `uniqueID`（系统内稳定标识）。
#[allow(deprecated)]
fn list_av_capture_devices() -> Vec<CameraDevice> {
    let mut out: Vec<CameraDevice> = Vec::new();
    let Some(media) = (unsafe { AVMediaTypeVideo }) else {
        tracing::warn!("[IosCamera] AVMediaTypeVideo 不可用，无法枚举摄像头");
        return out;
    };
    let list = unsafe { AVCaptureDevice::devicesWithMediaType(media) };
    for i in 0..list.count() {
        let device = list.objectAtIndex(i);
        let position = unsafe { device.position() };
        let facing = if position == AVCaptureDevicePosition::Front {
            "前置"
        } else if position == AVCaptureDevicePosition::Back {
            "后置"
        } else {
            // 外接 USB / 舞台居中等不属于机器前后面的镜头
            "外接"
        };
        let name = unsafe { device.localizedName() }.to_string();
        out.push(CameraDevice {
            index: i as usize,
            name: if name.is_empty() {
                format!("摄像头 {i}（{facing}）")
            } else {
                format!("{name}（{facing}）")
            },
            unique_id: unsafe { device.uniqueID() }.to_string(),
        });
    }
    out
}

/// 按 index 选设备；越界回落到 0 号，枚举为空再回落系统默认设备（与 android 同款处置）。
#[allow(deprecated)]
fn pick_device(media: &AVMediaType, index: usize, id: &str) -> Result<Retained<AVCaptureDevice>, SessionError> {
    // devicesWithMediaType 自 iOS 10 起弃用（推荐 AVCaptureDeviceDiscoverySession），但后者还要
    // 再组 deviceType/position 两张表，对本组件「就要第 index 个」的语义并无增益，且弃用项在
    // iOS 26 上仍可用；这里显式 allow，把复杂度留给调用点。
    let list = unsafe { AVCaptureDevice::devicesWithMediaType(media) };
    let count = list.count();
    if count > 0 {
        let picked = if index >= count {
            tracing::warn!("[IosCamera] '{id}' 请求 {index} 号设备，实际只有 {count} 个，改用 0 号");
            0
        } else {
            index
        };
        // SAFETY: picked < count，不会触发 NSRangeException；返回值为框架持有的非空元素。
        return Ok(list.objectAtIndex(picked));
    }
    // 回落：系统默认设备（前置/后置由系统定）
    unsafe { AVCaptureDevice::defaultDeviceWithMediaType(media) }.ok_or_else(|| {
        SessionError::Failed("系统上没有可用的摄像头设备（无摄像头或已被禁用）".to_string())
    })
}

/// 打开设备、配好会话并 `startRunning`。失败返回 [`SessionError`] 供上层决定是否报终态。
fn build_session(
    id: &str,
    index: usize,
    width: u32,
    height: u32,
    fps: u32,
    stop: &AtomicBool,
) -> Result<Running, SessionError> {
    let cancelled = || {
        if stop.load(Ordering::SeqCst) {
            Err(SessionError::Cancelled)
        } else {
            Ok(())
        }
    };
    cancelled()?;
    let media = unsafe { AVMediaTypeVideo }.ok_or_else(|| {
        SessionError::Failed("AVFoundation 不可用（系统未提供视频媒体类型）".to_string())
    })?;

    // —— 1. 设备 + 档位
    let device = pick_device(media, index, id)?;
    let preset = pick_preset(&device, width, height).ok_or_else(|| {
        SessionError::Failed("摄像头不支持任何已知采集分辨率档位".to_string())
    })?;
    let unique_id = unsafe { device.uniqueID() }.to_string();
    cancelled()?;

    // —— 2. 会话：先定档位，再 begin/commit 包住输入与输出的改动
    let session = unsafe { AVCaptureSession::new() };
    // SAFETY: preset 为框架常量；setSessionPreset 要求该档位可用（上面已 canSet 判定）
    unsafe {
        if session.canSetSessionPreset(preset) {
            session.setSessionPreset(preset);
        }
        session.beginConfiguration();
    }

    let input = unsafe { AVCaptureDeviceInput::deviceInputWithDevice_error(&device) }
        .map_err(|err| {
            SessionError::Failed(format!("创建摄像头输入失败：{}", err.localizedDescription()))
        })?;
    if !unsafe { session.canAddInput(&input) } {
        unsafe { session.commitConfiguration() };
        return Err(SessionError::Failed(format!(
            "无法把摄像头 {unique_id} 加入会话（可能正被其他应用独占）"
        )));
    }
    unsafe { session.addInput(&input) };
    cancelled().inspect_err(|_| unsafe { session.commitConfiguration() })?;

    // —— 3. 视频输出 + 串行回调队列 + delegate
    let output = unsafe { AVCaptureVideoDataOutput::new() };
    set_bgra_settings(&output);
    // 来不及处理的旧帧直接丢：预览场景宁丢帧也不让队列堆积吃内存
    unsafe { output.setAlwaysDiscardsLateVideoFrames(true) };

    let shared = Arc::new(Shared {
        period_ms: AtomicU64::new(frame_interval_ms(fps)),
        ..Default::default()
    });
    // 串行队列：默认属性即串行，保证同一时刻只有一个回调在跑，帧序不乱
    let queue = DispatchQueue::new(&format!("huiyu-camera-{id}"), None);
    let delegate = new_frame_sink(id.to_string(), Arc::clone(&shared));
    // 注意传 `&*delegate`（即 `&FrameSink`）而非 `&delegate`：后者会让泛型参数 T 取成
    // `Retained<FrameSink>`，而 `Message` / `ImplementedBy` 只对类本身成立。
    let sink: &ProtocolObject<dyn AVCaptureVideoDataOutputSampleBufferDelegate> =
        ProtocolObject::from_ref(&*delegate);
    // SAFETY: delegate 与 queue 均由本函数返回的 Running 持有强引用，存活期覆盖整个采集期；
    //   AVFoundation 对 delegate 只作弱引用，故**必须**我们自己拿着（见 Running 字段注释）。
    unsafe { output.setSampleBufferDelegate_queue(Some(sink), Some(&queue)) };

    let output_ref: &AVCaptureOutput = output.as_super();
    if !unsafe { session.canAddOutput(output_ref) } {
        unsafe { session.commitConfiguration() };
        return Err(SessionError::Failed("摄像头输出无法加入采集会话".to_string()));
    }
    unsafe { session.addOutput(output_ref) };
    unsafe { session.commitConfiguration() };
    cancelled()?;

    // —— 4. 起流（Apple：startRunning 会阻塞若干百毫秒，务必非主线程——本线程正合规）
    unsafe { session.startRunning() };
    if !unsafe { session.isRunning() } {
        return Err(SessionError::Failed(format!(
            "采集会话启动失败（摄像头 {unique_id} 可能被其他应用占用）"
        )));
    }
    tracing::debug!("[IosCamera] '{id}' 已起流：{unique_id} preset 请求 {width}x{height}");
    Ok(Running {
        session,
        delegate: Some(delegate),
        queue: Some(queue),
        shared,
    })
}

/// 请求 `32BGRA` 输出（让平台代做 YUV→RGB，我们只换通道）。
///
/// 尽力而为：设备/系统忽略该设置时帧会落到默认 `420v`，[`extract_rgba`] 的 NV12 分支兜住。
fn set_bgra_settings(output: &AVCaptureVideoDataOutput) {
    let dict: Retained<NSMutableDictionary<NSString, AnyObject>> = NSMutableDictionary::new();
    // CoreVideo 的键是 CFString，与 NSString  toll-free 桥接（AsRef 由 objc2-foundation 提供）
    let key: &NSString = unsafe { kCVPixelBufferPixelFormatTypeKey }.as_ref();
    let number = NSNumber::numberWithUnsignedInt(kCVPixelFormatType_32BGRA);
    let value: Retained<AnyObject> = number.into();
    // 键的参数型是 `&ProtocolObject<dyn NSCopying>`（NSString  toll-free 实现了该协议）
    let key_ref: &ProtocolObject<dyn NSCopying> = ProtocolObject::from_ref(key);
    // SAFETY: key/value 均为存活对象；NSMutableDictionary 的泛型参数与之吻合。
    unsafe { dict.setObject_forKeyedSubscript(Some(&value), key_ref) };
    let settings: &NSDictionary<NSString, AnyObject> = dict.as_super();
    // SAFETY: settings 是 dict 的父类视图（同对象），dict 在本表达式结束后仍存活到调用返回。
    unsafe { output.setVideoSettings(Some(settings)) };
}

// ---------------------------------------------------------------------------
// 像素转换
// ---------------------------------------------------------------------------

/// 把 CVPixelBuffer 摊平成紧凑 RGBA8888（BGRA 交换 / NV12 双平面两条路径）。
fn extract_rgba(buffer: &CVPixelBuffer) -> Option<(Vec<u8>, u32, u32)> {
    let w = CVPixelBufferGetWidth(buffer);
    let h = CVPixelBufferGetHeight(buffer);
    // 上限兜底：畸形尺寸（0 / 超大）直接丢帧，宁可不出也别把内存打爆
    if w == 0 || h == 0 || w > 8192 || h > 8192 {
        return None;
    }
    let format = CVPixelBufferGetPixelFormatType(buffer);
    let is_nv12 = format == kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
        || format == kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;
    // SAFETY: 只读取像素（ReadOnly 锁），缓冲在 unlock 前保持有效。
    if unsafe { CVPixelBufferLockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) }
        != kCVReturnSuccess
    {
        return None;
    }
    let out = if is_nv12 {
        nv12_to_rgba(buffer, w, h, format == kCVPixelFormatType_420YpCbCr8BiPlanarFullRange)
    } else {
        packed_to_rgba(buffer, w, h, format)
    };
    // SAFETY: 与上面的 Lock 成对，flags 相同。
    unsafe { CVPixelBufferUnlockBaseAddress(buffer, CVPixelBufferLockFlags::ReadOnly) };
    out
}

/// 打包格式（32BGRA / 32RGBA）→ RGBA8888，按 bytesPerRow 去掉行尾填充。
fn packed_to_rgba(buffer: &CVPixelBuffer, w: usize, h: usize, format: u32) -> Option<(Vec<u8>, u32, u32)> {
    let swap_rb = format == kCVPixelFormatType_32BGRA;
    if !swap_rb && format != kCVPixelFormatType_32RGBA {
        // 其余打包格式（2vuy / yuvs 等 4:2:2）本组件不支持：丢帧，由看门狗判定停帧
        return None;
    }
    let base: *mut u8 = CVPixelBufferGetBaseAddress(buffer).cast();
    if base.is_null() {
        return None;
    }
    let bpr = CVPixelBufferGetBytesPerRow(buffer);
    let size = CVPixelBufferGetDataSize(buffer);
    if bpr < w * 4 || (h - 1) * bpr + w * 4 > size {
        return None;
    }
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        // SAFETY: 上面的 bpr/size 校验保证 [y*bpr, y*bpr + w*4) 落在缓冲内
        let row = unsafe { std::slice::from_raw_parts(base.add(y * bpr), w * 4) };
        let d = y * w * 4;
        if swap_rb {
            for x in 0..w {
                let s = x * 4;
                out[d + s] = row[s + 2];
                out[d + s + 1] = row[s + 1];
                out[d + s + 2] = row[s];
                out[d + s + 3] = row[s + 3];
            }
        } else {
            out[d..d + w * 4].copy_from_slice(row);
        }
    }
    Some((out, w as u32, h as u32))
}

/// NV12（Y 平面 + 交错 UV 双平面，4:2:0）→ RGBA8888，BT.601 整数近似。
fn nv12_to_rgba(buffer: &CVPixelBuffer, w: usize, h: usize, full_range: bool) -> Option<(Vec<u8>, u32, u32)> {
    if CVPixelBufferGetPlaneCount(buffer) < 2 {
        return None;
    }
    let y_base: *mut u8 = CVPixelBufferGetBaseAddressOfPlane(buffer, 0).cast();
    let uv_base: *mut u8 = CVPixelBufferGetBaseAddressOfPlane(buffer, 1).cast();
    if y_base.is_null() || uv_base.is_null() {
        return None;
    }
    let y_bpr = CVPixelBufferGetBytesPerRowOfPlane(buffer, 0);
    let uv_bpr = CVPixelBufferGetBytesPerRowOfPlane(buffer, 1);
    let uv_w = CVPixelBufferGetWidthOfPlane(buffer, 1);
    let uv_h = CVPixelBufferGetHeightOfPlane(buffer, 1);
    // 行内可读、色度平面够用的最小校验（越界只会出脏图，宁可丢帧）
    if y_bpr < w || uv_bpr < uv_w * 2 || uv_w < (w + 1) / 2 || uv_h < (h + 1) / 2 {
        return None;
    }
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        // SAFETY: y_bpr >= w 且 plane 至少 h 行（上面已校验 uv_h），故 [y*y_bpr, +w) 有效
        let yrow = unsafe { std::slice::from_raw_parts(y_base.add(y * y_bpr), w) };
        let crow = (y >> 1).min(uv_h - 1);
        // SAFETY: uv_bpr >= uv_w*2 且 crow < uv_h，故 [crow*uv_bpr, +uv_w*2) 有效
        let uvrow = unsafe { std::slice::from_raw_parts(uv_base.add(crow * uv_bpr), uv_w * 2) };
        for x in 0..w {
            let cx = ((x >> 1).min(uv_w - 1)) * 2;
            let u = uvrow[cx] as i32 - 128;
            let v = uvrow[cx + 1] as i32 - 128;
            // 有限范围(16-235/224)先扩到全范围，再定点上转（系数 ×256 取整）
            let (yy, u, v) = if full_range {
                (yrow[x] as i32, u, v)
            } else {
                (
                    (yrow[x] as i32 - 16) * 255 / 219,
                    u * 255 / 224,
                    v * 255 / 224,
                )
            };
            let d = (y * w + x) * 4;
            out[d] = clamp255(yy + (359 * v >> 8));
            out[d + 1] = clamp255(yy - (88 * u + 183 * v >> 8));
            out[d + 2] = clamp255(yy + (454 * u >> 8));
            out[d + 3] = 255;
        }
    }
    Some((out, w as u32, h as u32))
}

/// 限幅到 0..=255（转成 u8）。
fn clamp255(v: i32) -> u8 {
    v.clamp(0, 255) as u8
}

// ---------------------------------------------------------------------------
// 与 android 后端逐行一致的通用件
// ---------------------------------------------------------------------------

/// 最近邻预降采样（只缩不放）。移动端不做双线性：预览尺寸下观感差异极小，
/// 而省掉的是一次整幅加权扫描。
fn downscale(rgba: Vec<u8>, fw: u32, fh: u32, tw: u32, th: u32) -> (Vec<u8>, u32, u32) {
    if tw < 2 || th < 2 || tw >= fw || th >= fh {
        return (rgba, fw, fh);
    }
    let (fw, fh) = (fw as usize, fh as usize);
    if rgba.len() < fw * fh * 4 {
        return (rgba, fw as u32, fh as u32);
    }
    let (tw, th) = (tw as usize, th as usize);
    let mut out = vec![0u8; tw * th * 4];
    let x_step = fw as f32 / tw as f32;
    let y_step = fh as f32 / th as f32;
    for ty in 0..th {
        let sy = ((ty as f32 * y_step) as usize).min(fh - 1);
        for tx in 0..tw {
            let sx = ((tx as f32 * x_step) as usize).min(fw - 1);
            let s = (sy * fw + sx) * 4;
            let d = (ty * tw + tx) * 4;
            out[d..d + 4].copy_from_slice(&rgba[s..s + 4]);
        }
    }
    (out, tw as u32, th as u32)
}

/// 期望出帧间隔（毫秒）：下限 8ms 防止空转烧 CPU，上限 200ms 保证画面不至于卡死。
fn frame_interval_ms(fps: u32) -> u64 {
    if fps == 0 {
        return 33;
    }
    (1000 / fps as u64).clamp(8, 200)
}
