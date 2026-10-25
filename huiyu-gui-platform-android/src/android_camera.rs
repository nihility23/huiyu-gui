//! Android 摄像头后端：NDK **Camera2**（`ACameraManager`）+ `AImageReader` 纯 Rust FFI
//!
//! 由 [`install`](crate::android_platform::install) 注入 core 的
//! [`CameraOps`](huiyu_gui_core::platform::CameraOps) 槽。
//!
//! 走 NDK 而不是 JNI 反射调 `android.hardware.camera2`：Camera2 的 Java API 要在 UI 线程
//! 建 `CameraDevice` + `ImageReader` + 一堆 `ListenableFuture`，而本项目在 Android 上只有
//! NativeActivity 与一个后台 UI 消息循环线程，既没有 Java 侧回调入口，也不想往壳工程加
//! 桥类。`libcamera2ndk` 正是为此提供的 C 层入口（API 24 起，本工程 minSdk 24）。
//!
//! 取帧路线：`ACameraManager_openCamera` → `AImageReader_new(RGBA_8888)` →
//! `ACameraDevice_createCaptureSession` → `ACameraCaptureSession_setRepeatingRequest(TEMPLATE_PREVIEW)`
//! → 采集线程每帧 `AImageReader_acquireLatestImage` + `AImage_getPlaneData` 拿像素 →
//! [`Camera::publish`] 交 core 上屏。
//!
//! ⚠ 三条决定下面形状的因素：
//! 1. **像素格式直接要 RGBA_8888**：`AImageReader` 允许把 YUV_420_888 的转换交给
//!    ImageProcessor（平台侧），我们只处理可能的 rowStride 填充。比在 Rust 里手写
//!    YUV→RGB 少一层出错面（也省一次整幅重扫），代价是极老设备可能不支持该输出格式——
//!    故 `AImageReader_new` 与建会话都带**分辨率退化重试**。
//! 2. **不用 NDK 回调**：`ACameraDevice_StateCallbacks` / `_stateCallbacks` 的函数指针必须
//!    非空结构体，但 `context` 的生命周期要跨过 `openCamera` 的调用栈（平台线程随时可能回调），
//!    处理不好就是 use-after-free。这里一律传 NULL 函数指针（NDK 内部会判空），设备断开/取帧
//!    失败改由采集线程自己按「连续取帧失败」判定，少一对跨线程悬垂指针。
//! 3. **运行期权限**：Android 6+ 的 `CAMERA` 是 dangerous 权限，必须运行时申请。
//!    `checkSelfPermission` 线程安全，可在采集线程直接查；但 `Activity.requestPermissions`
//!    内部是 FragmentManager 事务（`commitNow`），**只能在主线程调**，故弹窗经壳 Activity 的
//!    静态桥 `requestCameraPermission` 切主线程投递（与 SAF `openDocument` 同款处置，
//!    见 HuiyuActivity.java）。授权结果没有 Rust 侧回调入口（NativeActivity 的
//!    `onRequestPermissionsResult` 到不了我们），故采取**轮询等授权**：整条等待都跑在采集
//!    线程里，UI 线程早就返回（core 的 open 已是异步受理语义）。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use huiyu_gui_core::component::widget::camera::{Camera, CameraDevice};
use huiyu_gui_core::platform::CameraOps;

/// 本模块用到的 NDK 符号声明（结构体布局严格照抄 NDK r27 公开头文件）。
mod ndk {
    use std::os::raw::{c_char, c_int, c_void};

    /// `camera_status_t` / `media_status_t` 都是 C 枚举（int 大小），0 为成功。
    pub type Status = c_int;
    pub const OK: Status = 0;

    /// `AIMAGE_FORMAT_RGBA_8888`（NdkImage.h）
    pub const FORMAT_RGBA_8888: c_int = 0x1;
    /// `ACameraDevice_request_template::TEMPLATE_PREVIEW`
    pub const TEMPLATE_PREVIEW: c_int = 1;

    /// `ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS`（NdkCameraMetadataTags.h）：
    /// SCALER 段（section 枚举索引 13）内偏移 10 → `(13 << 16) | 10 = 0x000D000A`。
    /// 数据为 `int32[n*4]` 元组，每 4 个一组：`(format, width, height, inputFlag)`。
    pub const TAG_SCALER_STREAM_CONFIGURATIONS: u32 = 0x000D_000A;
    /// `ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS_OUTPUT`（inputFlag==0 才是输出流）
    pub const STREAM_CONFIG_OUTPUT: i32 = 0;
    /// `ACAMERA_TYPE_INT32`（NdkCameraMetadata.h）：stream-configurations 的条目类型
    pub const TYPE_INT32: u8 = 1;

    /// 不透明句柄类型：NDK 头里也是 `typedef struct X X;` 的前向声明，只取指针。
    #[repr(C)]
    pub struct ACameraManager {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct ACameraDevice {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct ACameraCaptureSession {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct ACaptureRequest {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct ACaptureSessionOutput {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct ACaptureSessionOutputContainer {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct ACameraOutputTarget {
        _unused: [u8; 0],
    }
    /// `ACameraWindowType` 是 `ANativeWindow` 的别名（NdkCameraWindowType.h）
    #[repr(C)]
    pub struct ANativeWindow {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct AImageReader {
        _unused: [u8; 0],
    }
    #[repr(C)]
    pub struct AImage {
        _unused: [u8; 0],
    }
    /// `ACameraMetadata`（NdkCameraMetadata.h）：不透明句柄，getCameraCharacteristics 返回它。
    #[repr(C)]
    pub struct ACameraMetadata {
        _unused: [u8; 0],
    }

    /// `ACameraMetadata_const_entry`（NdkCameraMetadata.h）：静态元数据条目查询结果。
    /// C 布局 `{uint32 tag; uint8 type; uint32 count; union{..指针..} data;}`——`repr(C)`
    /// 下 Rust 依同样的对齐规则排布（tag@0 type@4 count@8 data@16），与 C 逐字节一致；
    /// data 是指针联合体，本模块只读 int32 数组，故按 `*const i32` 取。
    #[repr(C)]
    pub struct ACameraMetadataConstEntry {
        pub tag: u32,
        pub entry_type: u8,
        pub count: u32,
        pub data_i32: *const i32,
    }

    /// `ACameraIdList`（NdkCameraDevice.h）：平台持有的 id 字符串数组，用完必须交回。
    #[repr(C)]
    pub struct ACameraIdList {
        pub num_cameras: c_int,
        pub camera_ids: *mut *const c_char,
    }

    /// `ACameraDevice_StateCallbacks`：注意 NDK r27 起**没有** `size` 字段（首版有），
    /// 照抄本地头文件即可——字段顺序错了会踩到平台内部解析，属未定义行为。
    #[repr(C)]
    pub struct ACameraDeviceStateCallbacks {
        pub context: *mut c_void,
        pub on_disconnected: Option<unsafe extern "C" fn(*mut c_void, *mut ACameraDevice)>,
        pub on_error: Option<unsafe extern "C" fn(*mut c_void, *mut ACameraDevice, c_int)>,
    }

    /// `ACameraCaptureSession_stateCallbacks`（顺序为 onClosed / onReady / onActive）
    #[repr(C)]
    pub struct ACaptureSessionStateCallbacks {
        pub context: *mut c_void,
        pub on_closed: Option<unsafe extern "C" fn(*mut c_void, *mut ACameraCaptureSession)>,
        pub on_ready: Option<unsafe extern "C" fn(*mut c_void, *mut ACameraCaptureSession)>,
        pub on_active: Option<unsafe extern "C" fn(*mut c_void, *mut ACameraCaptureSession)>,
    }

    #[link(name = "camera2ndk")]
    unsafe extern "C" {
        pub fn ACameraManager_create() -> *mut ACameraManager;
        pub fn ACameraManager_delete(manager: *mut ACameraManager);
        pub fn ACameraManager_getCameraIdList(
            manager: *mut ACameraManager,
            out: *mut *mut ACameraIdList,
        ) -> Status;
        pub fn ACameraManager_deleteCameraIdList(list: *mut ACameraIdList);
        pub fn ACameraManager_getCameraCharacteristics(
            manager: *mut ACameraManager,
            camera_id: *const c_char,
            out: *mut *mut ACameraMetadata,
        ) -> Status;
        pub fn ACameraMetadata_getConstEntry(
            metadata: *const ACameraMetadata,
            tag: u32,
            entry: *mut ACameraMetadataConstEntry,
        ) -> Status;
        pub fn ACameraMetadata_free(metadata: *mut ACameraMetadata);
        pub fn ACameraManager_openCamera(
            manager: *mut ACameraManager,
            camera_id: *const c_char,
            callbacks: *mut ACameraDeviceStateCallbacks,
            out: *mut *mut ACameraDevice,
        ) -> Status;
        pub fn ACameraDevice_close(device: *mut ACameraDevice) -> Status;
        pub fn ACameraDevice_createCaptureRequest(
            device: *const ACameraDevice,
            template: c_int,
            out: *mut *mut ACaptureRequest,
        ) -> Status;
        pub fn ACameraDevice_createCaptureSession(
            device: *mut ACameraDevice,
            outputs: *const ACaptureSessionOutputContainer,
            callbacks: *const ACaptureSessionStateCallbacks,
            out: *mut *mut ACameraCaptureSession,
        ) -> Status;
        pub fn ACaptureSessionOutputContainer_create(
            out: *mut *mut ACaptureSessionOutputContainer,
        ) -> Status;
        pub fn ACaptureSessionOutputContainer_free(container: *mut ACaptureSessionOutputContainer);
        pub fn ACaptureSessionOutputContainer_add(
            container: *mut ACaptureSessionOutputContainer,
            output: *const ACaptureSessionOutput,
        ) -> Status;
        pub fn ACaptureSessionOutput_create(
            window: *mut ANativeWindow,
            out: *mut *mut ACaptureSessionOutput,
        ) -> Status;
        pub fn ACaptureSessionOutput_free(output: *mut ACaptureSessionOutput);
        pub fn ACameraOutputTarget_create(
            window: *mut ANativeWindow,
            out: *mut *mut ACameraOutputTarget,
        ) -> Status;
        pub fn ACameraOutputTarget_free(target: *mut ACameraOutputTarget);
        pub fn ACaptureRequest_addTarget(
            request: *mut ACaptureRequest,
            target: *const ACameraOutputTarget,
        ) -> Status;
        pub fn ACaptureRequest_free(request: *mut ACaptureRequest);
        pub fn ACameraCaptureSession_setRepeatingRequest(
            session: *mut ACameraCaptureSession,
            callbacks: *mut c_void,
            num_requests: c_int,
            requests: *mut *mut ACaptureRequest,
            out_sequence_id: *mut c_int,
        ) -> Status;
        pub fn ACameraCaptureSession_stopRepeating(session: *mut ACameraCaptureSession) -> Status;
        pub fn ACameraCaptureSession_close(session: *mut ACameraCaptureSession);
    }

    #[link(name = "mediandk")]
    unsafe extern "C" {
        pub fn AImageReader_new(
            width: c_int,
            height: c_int,
            format: c_int,
            max_images: c_int,
            out: *mut *mut AImageReader,
        ) -> Status;
        pub fn AImageReader_getWindow(
            reader: *mut AImageReader,
            out: *mut *mut ANativeWindow,
        ) -> Status;
        pub fn AImageReader_acquireLatestImage(
            reader: *mut AImageReader,
            out: *mut *mut AImage,
        ) -> Status;
        pub fn AImageReader_delete(reader: *mut AImageReader);
        pub fn AImage_getWidth(image: *const AImage, out: *mut c_int) -> Status;
        pub fn AImage_getHeight(image: *const AImage, out: *mut c_int) -> Status;
        pub fn AImage_getPlaneRowStride(
            image: *const AImage,
            plane_idx: c_int,
            out: *mut c_int,
        ) -> Status;
        pub fn AImage_getPlanePixelStride(
            image: *const AImage,
            plane_idx: c_int,
            out: *mut c_int,
        ) -> Status;
        pub fn AImage_getPlaneData(
            image: *const AImage,
            plane_idx: c_int,
            out_data: *mut *mut u8,
            out_len: *mut c_int,
        ) -> Status;
        pub fn AImage_delete(image: *mut AImage);
    }
}

/// 采集会话的全部平台句柄（只在采集线程内访问，故不必 `Send` 到别处）。
struct Session {
    manager: *mut ndk::ACameraManager,
    device: *mut ndk::ACameraDevice,
    session: *mut ndk::ACameraCaptureSession,
    request: *mut ndk::ACaptureRequest,
    target: *mut ndk::ACameraOutputTarget,
    output: *mut ndk::ACaptureSessionOutput,
    container: *mut ndk::ACaptureSessionOutputContainer,
    reader: *mut ndk::AImageReader,
}

// 句柄是裸指针：采集线程整体拥有并在退出时逐一释放，不跨线程共享。
// 本 impl 的安全性由「Session 只在其创建线程内被解引用、`Drop` 后不再使用」保证。
unsafe impl Send for Session {}

/// 采集线程退出时按 NDK 文档要求的顺序反向释放（先停重复请求，再关会话，最后关设备）。
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            if !self.session.is_null() {
                let _ = ndk::ACameraCaptureSession_stopRepeating(self.session);
                ndk::ACameraCaptureSession_close(self.session);
            }
            if !self.request.is_null() {
                ndk::ACaptureRequest_free(self.request);
            }
            if !self.target.is_null() {
                ndk::ACameraOutputTarget_free(self.target);
            }
            if !self.output.is_null() {
                ndk::ACaptureSessionOutput_free(self.output);
            }
            if !self.container.is_null() {
                ndk::ACaptureSessionOutputContainer_free(self.container);
            }
            if !self.reader.is_null() {
                ndk::AImageReader_delete(self.reader);
            }
            // device_close 是同步的且阻塞至在途请求结束：本函数只在采集线程里跑
            // （core 的 close 不 join，见 c729c3ac 教训），故不会冻住 UI 线程。
            if !self.device.is_null() {
                let _ = ndk::ACameraDevice_close(self.device);
            }
            if !self.manager.is_null() {
                ndk::ACameraManager_delete(self.manager);
            }
        }
    }
}

/// 在途采集：id → 停止标志。`close` 置位后采集线程自行收尾并摘除本表项。
fn sessions() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static SLOT: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 摄像头采集的 Android 后端。无状态：真正的会话活在采集线程与 [`sessions`] 表里。
pub struct AndroidCamera;

impl CameraOps for AndroidCamera {
    fn open(&self, id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool {
        let stop = Arc::new(AtomicBool::new(false));
        // 同 id 若还有在途采集（理论上前一次 close 已置位，这里是竞态兜底）：先叫停
        let old = sessions().lock().expect("android camera slots poisoned").insert(id.to_string(), Arc::clone(&stop));
        if let Some(prev) = old {
            prev.store(true, Ordering::SeqCst);
        }
        let thread_id = id.to_string();
        // 采集线程拿副本：本函数 Err 分支还要用 `stop` 摘自己的表项
        let thread_stop = Arc::clone(&stop);
        let spawn = std::thread::Builder::new().name(format!("huiyu-camera-{id}")).spawn(move || {
            capture_thread(thread_id, thread_stop, index, width, height, fps);
        });
        match spawn {
            Ok(_) => true,
            Err(e) => {
                // 起线程都失败（极端口资源耗尽）：摘表 + 直接判终态失败
                remove_session(id, &stop);
                tracing::warn!("[AndroidCamera] 启动采集线程失败: {e}");
                Camera::report_error(id, &format!("启动摄像头采集线程失败：{e}"));
                false
            }
        }
    }

    /// 只置停止标志后立即返回：**绝不 join**（UI 消息循环线程一阻塞整条循环就停摆，
    /// 且 `ACameraDevice_close` 会等在途请求结束）。设备回收由采集线程自己完成。
    fn close(&self, id: &str) {
        if let Some(stop) = sessions().lock().expect("android camera slots poisoned").get(id) {
            stop.store(true, Ordering::SeqCst);
        }
    }

    /// 向 NDK 枚举一次相机 id。
    ///
    /// 可在 UI 线程直调：`getCameraIdList` 只是一次轻量的系统查询，且 **不需要 CAMERA 运行时
    /// 权限**（权限只约束开流，不约束“有哪些设备”）。NDK 不提供友好名称，故 `name` 里直接
    /// 带上系统 id，便于与 `adb shell dumpsys media.camera` 对照。
    fn list_devices(&self) -> Vec<CameraDevice> {
        let mut out: Vec<CameraDevice> = Vec::new();
        let manager = unsafe { ndk::ACameraManager_create() };
        if manager.is_null() {
            tracing::warn!("[AndroidCamera] 创建 ACameraManager 失败，无法枚举摄像头");
            return out;
        }
        let mut id_list: *mut ndk::ACameraIdList = std::ptr::null_mut();
        let status = unsafe { ndk::ACameraManager_getCameraIdList(manager, &mut id_list) };
        if status != ndk::OK || id_list.is_null() {
            // 无权限/系统服务未起都会走到这里：不报错，只给空表（与其余各端口径一致）
            tracing::warn!("[AndroidCamera] 枚举摄像头失败（状态码 {status}）");
        } else {
            let count = unsafe { (*id_list).num_cameras };
            let ids = unsafe { (*id_list).camera_ids };
            if count <= 0 || ids.is_null() {
                tracing::debug!("[AndroidCamera] 系统未报告任何相机设备");
            } else {
                for i in 0..count as usize {
                    // camera_ids 是 `char**`：先偏移二级指针，再解一层取 `char*`（同 open 处注释）
                    let raw = unsafe { *ids.add(i) };
                    if raw.is_null() {
                        continue;
                    }
                    let cpid = unsafe { std::ffi::CStr::from_ptr(raw) }
                        .to_string_lossy()
                        .into_owned();
                    out.push(CameraDevice {
                        index: i,
                        name: format!("摄像头 {i}（系统 id {cpid}）"),
                        unique_id: cpid,
                    });
                }
            }
            // 列表由平台持有，必须交回（与 open_session 里的处置成对）
            unsafe { ndk::ACameraManager_deleteCameraIdList(id_list) };
        }
        unsafe { ndk::ACameraManager_delete(manager) };
        out
    }
}

/// 摘除本线程登记项：仅当表里仍是自己的标志时才删（同 id 重开后表项已换新，不能误删）。
fn remove_session(id: &str, mine: &Arc<AtomicBool>) {
    let mut map = sessions().lock().expect("android camera slots poisoned");
    if map.get(id).map(|s| Arc::ptr_eq(s, mine)).unwrap_or(false) {
        map.remove(id);
    }
}

/// 采集线程主体：等权限 → 开设备 → 建会话 → 取帧回报 → 出错/停止即收尾。
/// 表键与回报键都是同一个 `id`（core 侧注册表也以它为准）。
fn capture_thread(
    id: String,
    stop: Arc<AtomicBool>,
    index: usize,
    width: u32,
    height: u32,
    fps: u32,
) {
    // 1) 运行期权限（被拒/超时都要给终态，否则 UI 侧的保活 tick 会一直空转）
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

    // 2) 开设备 + 建会话。分辨率候选：先按调用方期望值，失败退到 640x480
    //    （NDK 的 AImageReader 输出格式/尺寸必须在设备支持列表内，超限直接建会话失败）
    let mut last_err = String::from("未知失败");
    for (w, h) in candidate_sizes(width, height) {
        match open_session(&id, index, w, h, &stop) {
            Ok(session) => {
                run_capture(&id, &stop, session, fps);
                remove_session(&id, &stop);
                return;
            }
            Err(SessionError::Cancelled) => {
                remove_session(&id, &stop);
                return;
            }
            Err(SessionError::Failed(e)) => {
                tracing::debug!("[AndroidCamera] {w}x{h} 建会话失败: {e}");
                last_err = e;
            }
        }
    }
    // 所有候选尺寸都建不起会话：若期间用户已关闭，则不是故障
    if !stop.load(Ordering::SeqCst) {
        Camera::report_error(&id, &last_err);
    }
    remove_session(&id, &stop);
}

// ---------------------------------------------------------------------------
// 权限
// ---------------------------------------------------------------------------

/// 摄像头权限（CAMERA）统一走 [`crate::permissions`]：JNI 查询 + 弹框 + 轮询一套实现，
/// 权限名参数化（与麦克风的 `RECORD_AUDIO` 共用）。
///
/// 调用方只关心语义：`Err((_, false))` = 真失败（需报终态），`Err((_, true))` = 用户已取消（静默）。
fn ensure_camera_permission(stop: &AtomicBool) -> Result<(), (String, bool)> {
    crate::permissions::ensure("android.permission.CAMERA", stop)
}

// ---------------------------------------------------------------------------
// 会话建立
// ---------------------------------------------------------------------------

/// 建会话失败分两类：用户已取消（不再尝试其他分辨率）与真失败（可退分辨率重试）。
enum SessionError {
    Cancelled,
    Failed(String),
}

/// 查询设备支持的 RGBA_8888 输出尺寸，选「面积最接近期望值」的一档。
///
/// 关键：AImageReader 的 (尺寸, 格式) 组合必须在设备
/// `ACAMERA_SCALER_AVAILABLE_STREAM_CONFIGURATIONS` 声明的列表内（该 tag 为
/// `int32[n*4]` 元组，每 4 个一组 `(format, width, height, inputFlag)`），否则
/// `ACameraDevice_createCaptureSession` 会直接拒绝——即「建立采集会话失败」的根因。
/// 查询失败（拿不到 characteristics / 无该 tag / 无任何 RGBA 输出档）时返回 `None`，
/// 由调用方回退到硬编码候选尺寸。
fn pick_rgba_size(
    manager: *mut ndk::ACameraManager,
    camera_id: &std::ffi::CStr,
    want_w: i32,
    want_h: i32,
) -> Option<(i32, i32)> {
    let mut metadata: *mut ndk::ACameraMetadata = std::ptr::null_mut();
    let st = unsafe {
        ndk::ACameraManager_getCameraCharacteristics(manager, camera_id.as_ptr(), &mut metadata)
    };
    if st != ndk::OK || metadata.is_null() {
        return None;
    }
    let mut entry = ndk::ACameraMetadataConstEntry {
        tag: 0,
        entry_type: 0,
        count: 0,
        data_i32: std::ptr::null(),
    };
    let gst = unsafe {
        ndk::ACameraMetadata_getConstEntry(metadata, ndk::TAG_SCALER_STREAM_CONFIGURATIONS, &mut entry)
    };
    let picked = if gst != ndk::OK
        || entry.entry_type != ndk::TYPE_INT32
        || entry.data_i32.is_null()
        || (entry.count as usize) < 4
    {
        None
    } else {
        // stream-configurations 以 4 个 int32 为一组：(format, width, height, inputFlag)
        let groups = (entry.count as usize) / 4;
        let want_area = (want_w as i64) * (want_h as i64);
        let mut best: Option<(i32, i32, i64)> = None;
        for i in 0..groups {
            let base = i * 4;
            let format = unsafe { *entry.data_i32.add(base) };
            let w = unsafe { *entry.data_i32.add(base + 1) };
            let h = unsafe { *entry.data_i32.add(base + 2) };
            let input = unsafe { *entry.data_i32.add(base + 3) };
            // 只认「RGBA_8888 + 输出流（inputFlag==0）+ 有效尺寸」
            if format != ndk::FORMAT_RGBA_8888 || input != ndk::STREAM_CONFIG_OUTPUT || w <= 0 || h <= 0 {
                continue;
            }
            let diff = ((w as i64 * h as i64) - want_area).abs();
            if best.is_none() || diff < best.unwrap().2 {
                best = Some((w, h, diff));
            }
        }
        best.map(|(w, h, _)| (w, h))
    };
    // characteristics 由本函数取出，用完必须交回（无对应的 deleteCameraCharacteristics，用 free）
    unsafe { ndk::ACameraMetadata_free(metadata) };
    picked
}

/// 分辨率候选：期望值优先，再退到 VGA。去重后返回，避免同一尺寸白试两遍。
fn candidate_sizes(width: u32, height: u32) -> Vec<(i32, i32)> {
    let mut v: Vec<(i32, i32)> = Vec::new();
    for (w, h) in [(width, height), (640, 480)] {
        if w == 0 || h == 0 {
            continue;
        }
        let pair = (w as i32, h as i32);
        if !v.contains(&pair) {
            v.push(pair);
        }
    }
    v
}

/// 打开设备并按 RGBA_8888 建好重复预览请求。返回的 [`Session`] 由调用线程独占。
fn open_session(
    id: &str,
    index: usize,
    width: i32,
    height: i32,
    stop: &Arc<AtomicBool>,
) -> Result<Session, SessionError> {
    let cancelled = || stop.load(Ordering::SeqCst);
    if cancelled() {
        return Err(SessionError::Cancelled);
    }
    let manager = unsafe { ndk::ACameraManager_create() };
    if manager.is_null() {
        return Err(SessionError::Failed("创建 ACameraManager 失败".to_string()));
    }
    // 用 defer 语义手工组织：任何一步失败都走同一个清理路径，避免半初始化的句柄泄漏
    let mut session = Session {
        manager,
        device: std::ptr::null_mut(),
        session: std::ptr::null_mut(),
        request: std::ptr::null_mut(),
        target: std::ptr::null_mut(),
        output: std::ptr::null_mut(),
        container: std::ptr::null_mut(),
        reader: std::ptr::null_mut(),
    };
    match open_session_inner(id, index, width, height, cancelled, &mut session) {
        Ok(()) => Ok(session),
        Err(e) => {
            // session 在这里被 drop（Drop 实现逐一判空释放），调用方拿到 Err 无需再管
            drop(session);
            Err(e)
        }
    }
}

#[allow(clippy::result_large_err)]
fn open_session_inner(
    id: &str,
    index: usize,
    width: i32,
    height: i32,
    cancelled: impl Fn() -> bool,
    s: &mut Session,
) -> Result<(), SessionError> {
    let fail = |msg: String| SessionError::Failed(msg);

    // —— 1. 枚举设备 id（平台持有，用完 deleteCameraIdList 交回）
    let mut id_list: *mut ndk::ACameraIdList = std::ptr::null_mut();
    if unsafe { ndk::ACameraManager_getCameraIdList(s.manager, &mut id_list) } != ndk::OK || id_list.is_null() {
        return Err(fail("枚举摄像头失败：系统未返回设备列表".to_string()));
    }
    let count = unsafe { (*id_list).num_cameras };
    if count <= 0 || unsafe { (*id_list).camera_ids }.is_null() {
        unsafe { ndk::ACameraManager_deleteCameraIdList(id_list) };
        return Err(fail("系统未报告任何摄像头设备（可能被禁用或无摄像头）".to_string()));
    }
    let picked = if index as i32 >= count {
        // index 越界（例如单摄设备请求 1 号）：退回 0 号，至少给用户一个能动的画面
        tracing::warn!("[AndroidCamera] '{id}' 请求 {index} 号设备，实际只有 {count} 个，改用 0 号");
        0
    } else {
        index as i32
    };
    // camera_ids 是 `char**`：先对二级指针本身 add，再解一层取 `char*`
    // （写成 `(*arr).add(n)` 相当于对 `char*` 做偏移，类型与地址都错）。
    let camera_id: *const std::os::raw::c_char =
        unsafe { *(*id_list).camera_ids.add(picked as usize) };
    let cpid: String = unsafe { std::ffi::CStr::from_ptr(camera_id) }.to_string_lossy().into_owned();
    unsafe { ndk::ACameraManager_deleteCameraIdList(id_list) };

    // —— 2. 打开设备。回调结构体只填 context（函数指针全 NULL，见模块头第 2 点）
    let mut dev_cb = ndk::ACameraDeviceStateCallbacks {
        context: std::ptr::null_mut(),
        on_disconnected: None,
        on_error: None,
    };
    let cstring = std::ffi::CString::new(cpid.as_str()).map_err(|e| fail(format!("设备 id 非法：{e}")))?;
    let mut tries = 0u32;
    let dev = loop {
        let mut dev: *mut ndk::ACameraDevice = std::ptr::null_mut();
        let st = unsafe {
            ndk::ACameraManager_openCamera(s.manager, cstring.as_ptr(), &mut dev_cb, &mut dev)
        };
        if st == ndk::OK && !dev.is_null() {
            break dev;
        }
        // 被占用/刚释放的竞态：有限退避重试（完全在本线程内，UI 早已返回），
        // 与桌面 worker 的同款处置（close 改异步回收后，紧随的 open 会撞上旧会话收尾）
        tries += 1;
        if cancelled() || tries >= 9 {
            return Err(SessionError::Failed(format!(
                "打开摄像头 {cpid} 失败（状态码 {st}，可能被其他应用占用）"
            )));
        }
        std::thread::sleep(Duration::from_millis(120));
    };
    s.device = dev;

    // —— 2.5 分辨率自适应：查询设备真正支持的 RGBA 输出档，把期望尺寸就近吸附到受支持值。
    // 直接 shadow width/height，下游 AImageReader_new 与失败信息都用校正后的尺寸。
    let (width, height) = match pick_rgba_size(s.manager, &cstring, width, height) {
        Some(sz) if sz != (width, height) => {
            tracing::debug!("[AndroidCamera] '{id}' 请求分辨率 {width}x{height} 不被支持，改用设备支持的 {}x{}", sz.0, sz.1);
            sz
        }
        _ => (width, height),
    };

    // —— 3. RGBA 输出缓冲：maxImages=4 给平台一点排队余量，也让 acquireLatest 有意义
    if cancelled() {
        return Err(SessionError::Cancelled);
    }
    let mut reader: *mut ndk::AImageReader = std::ptr::null_mut();
    let st = unsafe { ndk::AImageReader_new(width, height, ndk::FORMAT_RGBA_8888, 4, &mut reader) };
    if st != ndk::OK || reader.is_null() {
        return Err(fail(format!("创建图像读取器失败（{width}x{height}，状态码 {st}）")));
    }
    s.reader = reader;
    let mut window: *mut ndk::ANativeWindow = std::ptr::null_mut();
    if unsafe { ndk::AImageReader_getWindow(reader, &mut window) } != ndk::OK || window.is_null() {
        return Err(fail("取图像输出窗口失败".to_string()));
    }
    // 注：window 由 reader 持有，**不要** ANativeWindow_release——AImageReader_delete 负责

    // —— 4. 会话输出（window → output → container）
    let mut output: *mut ndk::ACaptureSessionOutput = std::ptr::null_mut();
    if unsafe { ndk::ACaptureSessionOutput_create(window, &mut output) } != ndk::OK || output.is_null() {
        return Err(fail("创建会话输出失败".to_string()));
    }
    s.output = output;
    let mut container: *mut ndk::ACaptureSessionOutputContainer = std::ptr::null_mut();
    if unsafe { ndk::ACaptureSessionOutputContainer_create(&mut container) } != ndk::OK
        || container.is_null()
    {
        return Err(fail("创建输出容器失败".to_string()));
    }
    s.container = container;
    if unsafe { ndk::ACaptureSessionOutputContainer_add(container, output) } != ndk::OK {
        return Err(fail("登记输出失败".to_string()));
    }

    // —— 5. 建会话 + 预览模板请求 + 挂目标 + 起重复请求
    let session_cb = ndk::ACaptureSessionStateCallbacks {
        context: std::ptr::null_mut(),
        on_closed: None,
        on_ready: None,
        on_active: None,
    };
    let mut cap_session: *mut ndk::ACameraCaptureSession = std::ptr::null_mut();
    let st = unsafe {
        ndk::ACameraDevice_createCaptureSession(s.device, container, &session_cb, &mut cap_session)
    };
    if st != ndk::OK || cap_session.is_null() {
        return Err(fail(format!(
            "建立采集会话失败（{width}x{h}，状态码 {st}）",
            h = height
        )));
    }
    s.session = cap_session;

    let mut request: *mut ndk::ACaptureRequest = std::ptr::null_mut();
    let st = unsafe { ndk::ACameraDevice_createCaptureRequest(s.device, ndk::TEMPLATE_PREVIEW, &mut request) };
    if st != ndk::OK || request.is_null() {
        return Err(fail(format!("创建预览请求失败（状态码 {st}）")));
    }
    s.request = request;
    let mut target: *mut ndk::ACameraOutputTarget = std::ptr::null_mut();
    if unsafe { ndk::ACameraOutputTarget_create(window, &mut target) } != ndk::OK || target.is_null() {
        return Err(fail("创建输出目标失败".to_string()));
    }
    s.target = target;
    if unsafe { ndk::ACaptureRequest_addTarget(request, target) } != ndk::OK {
        return Err(fail("挂载输出目标失败".to_string()));
    }

    let mut seq = 0i32;
    let st = unsafe {
        ndk::ACameraCaptureSession_setRepeatingRequest(
            cap_session,
            std::ptr::null_mut(),
            1,
            &mut request,
            &mut seq,
        )
    };
    if st != ndk::OK {
        return Err(fail(format!("启动重复采集失败（状态码 {st}）")));
    }
    tracing::debug!("[AndroidCamera] '{id}' 已起流：{cpid} {width}x{height} seq={seq}");
    Ok(())
}

// ---------------------------------------------------------------------------
// 取帧主循环
// ---------------------------------------------------------------------------

/// 停止出帧的时限（秒）：设备被更高优先级客户端抢占、或会话被系统回收时，
/// NDK 不会回调我们（见模块头第 2 点），只能靠“长时间没拿到新帧”发现。
/// 用时长而不是连续失败计数：`acquireLatestImage` 返回“暂无新帧”与真失败的状态码
/// 在不同厂商固件上不可靠区分，计数法会在低 fps 预览下误杀。
const FRAME_STALL_TIMEOUT: Duration = Duration::from_secs(10);

fn run_capture(id: &str, stop: &AtomicBool, session: Session, fps: u32) {
    // 走到这里说明重复请求已在跑，可以宣布就绪（首帧可能还差几十毫秒）
    Camera::report_opened(id);
    let period = Duration::from_millis(frame_interval_ms(fps));
    let mut last_ok = Instant::now();
    let mut frames: u64 = 0;
    let mut t_last = Instant::now();
    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        match grab_frame(&session) {
            FrameResult::Ok((rgba, w, h)) => {
                last_ok = Instant::now();
                // 预降采样：按 UI 侧写入的曲面目标尺寸缩（只缩不放），让渲染侧退化为
                // ≈1:1 拷贝——移动端 CPU 弱，每帧在 UI 线程重采样整幅 720p 会直接掉帧。
                let (tw, th) = Camera::preview_target(id);
                let (rgba, w, h) = downscale(rgba, w, h, tw, th);
                Camera::publish(id, rgba, w, h);
                frames += 1;
                if frames % 60 == 0 {
                    let el = t_last.elapsed();
                    t_last = Instant::now();
                    tracing::debug!(
                        "[PERF-cam-android] 60 frames in {:.0}ms (~{:.1} fps), out {}x{}",
                        el.as_secs_f64() * 1000.0,
                        60.0 / el.as_secs_f64(),
                        w,
                        h
                    );
                }
            }
            FrameResult::NoFrame => {
                // 没有新帧（acquireLatest 返回 AGAIN / 帧未就绪）不计入错误：正常抖动
            }
            FrameResult::Err => {
                if last_ok.elapsed() >= FRAME_STALL_TIMEOUT {
                    tracing::warn!(
                        "[AndroidCamera] '{id}' 已 {:?} 未成功取帧，结束采集",
                        last_ok.elapsed()
                    );
                    Camera::report_error(id, "摄像头已停止出帧（设备可能被系统或其他应用收回）");
                    break;
                }
            }
        }
        std::thread::sleep(period);
    }
}

enum FrameResult {
    Ok((Vec<u8>, u32, u32)),
    NoFrame,
    Err,
}

/// 取一帧并摊平为紧凑 RGBA8888（处理 rowStride 填充与 pixelStride≠4 的少数设备）。
fn grab_frame(session: &Session) -> FrameResult {
    let mut image: *mut ndk::AImage = std::ptr::null_mut();
    let st = unsafe { ndk::AImageReader_acquireLatestImage(session.reader, &mut image) };
    if st != ndk::OK {
        // AMEDIA_IMAGEERRUPTED/AGAIN 属「暂时没帧」；其他非 OK 状态码交由调用侧计数
        return if image.is_null() {
            FrameResult::NoFrame
        } else {
            FrameResult::Err
        };
    }
    if image.is_null() {
        return FrameResult::NoFrame;
    }
    let out = unsafe { extract_rgba(image) };
    unsafe { ndk::AImage_delete(image) };
    match out {
        Some(v) => FrameResult::Ok(v),
        None => FrameResult::Err,
    }
}

/// SAFETY：image 必须是一个有效的 RGBA_8888 `AImage`，且指针在 `AImage_delete` 前有效。
unsafe fn extract_rgba(image: *const ndk::AImage) -> Option<(Vec<u8>, u32, u32)> {
    let mut w = 0i32;
    let mut h = 0i32;
    let mut row_stride = 0i32;
    let mut pixel_stride = 0i32;
    let mut data: *mut u8 = std::ptr::null_mut();
    let mut len = 0i32;
    if unsafe { ndk::AImage_getWidth(image, &mut w) } != ndk::OK
        || unsafe { ndk::AImage_getHeight(image, &mut h) } != ndk::OK
    {
        return None;
    }
    if w <= 0 || h <= 0 {
        return None;
    }
    if unsafe { ndk::AImage_getPlaneRowStride(image, 0, &mut row_stride) } != ndk::OK
        || unsafe { ndk::AImage_getPlanePixelStride(image, 0, &mut pixel_stride) } != ndk::OK
        || unsafe { ndk::AImage_getPlaneData(image, 0, &mut data, &mut len) } != ndk::OK
        || data.is_null()
        || len <= 0
    {
        return None;
    }
    let (w, h) = (w as usize, h as usize);
    let row_stride = row_stride.max(0) as usize;
    let src = unsafe { std::slice::from_raw_parts(data, len as usize) };
    // 快路径：行内 4 字节间隔且行无填充 → 整段搬走（绝大多数设备走这里）
    if pixel_stride == 4 && row_stride == w * 4 && src.len() >= w * h * 4 {
        return Some((src[..w * h * 4].to_vec(), w as u32, h as u32));
    }
    // 慢路径：逐像素按 stride 取样，越界补 0（宁可丢一帧也别 panic）
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        let row_base = y * row_stride;
        for x in 0..w {
            let off = row_base + x * (pixel_stride.max(1) as usize);
            if off + 3 >= src.len() {
                break;
            }
            let d = (y * w + x) * 4;
            out[d] = src[off];
            out[d + 1] = src[off + 1];
            out[d + 2] = src[off + 2];
            out[d + 3] = src[off + 3];
        }
    }
    Some((out, w as u32, h as u32))
}

/// 最近邻预降采样（只缩不放）。移动端不做双线性：预览尺寸下观感差异极小，
/// 而省掉的是一次整幅加权扫描，采集线程能多留点余量给取帧本身。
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

/// 取帧间隔（毫秒）：下限 8ms 防止空转烧 CPU，上限 200ms 保证画面不至于卡死。
fn frame_interval_ms(fps: u32) -> u64 {
    if fps == 0 {
        return 33;
    }
    (1000 / fps as u64).clamp(8, 200)
}
