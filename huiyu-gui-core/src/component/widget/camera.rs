//! 摄像头采集组件（非 DSL 组件，纯静态门面）
//!
//! 基于 `nokhwa`（纯 Rust 跨平台 webcam 库，仅原生桌面平台启用）在独立采集线程中
//! 持续抓取摄像头帧，转 RGBA 后写入 [`CameraShared`] 共享状态（`frame_seq` 自增），
//! UI 侧据此判定新帧——与 [`video_player`](super::video_player) 的共享帧模式同构。
//!
//! 实时预览不做独立 widget：通过 [`Camera::bind_surface`] 把逻辑 id 绑定到一个
//! DSL `Surface` 组件上，由 `LoadingTick`（33ms）驱动 [`Camera::tick_paint_all`]
//! 将最新帧以 `Shape::Image` 提交到曲面双缓冲（增量分发、只重画曲面矩形），
//! 实现摄像头画面实时上屏。
//!
//! 平台门控：Web/Android/iOS 无 nokhwa 依赖，[`Camera::open`] 走 stub 直接失败
//! 并记录错误信息；其余查询/驱动方法安全无害。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use once_cell::sync::Lazy;

use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::shape::Shape;

use crate::common::time_compat::Instant;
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
}

/// 与 UI 线程共享的摄像头状态
pub struct CameraShared {
    /// 最近一帧（采集线程覆写）
    pub frame: Option<CameraFrame>,
    /// 帧序号：每产生一帧自增，UI 侧据此判定是否需要重绘
    pub frame_seq: u64,
    /// 流是否已成功打开（采集线程置位）
    pub open: bool,
    /// 最近一次错误（打开失败/持续取帧失败），成功打开时清空
    pub error: Option<String>,
}

impl CameraShared {
    fn new() -> Self {
        Self {
            frame: None,
            frame_seq: 0,
            open: false,
            error: None,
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
    /// 已上屏的最新帧序号（防重复绘制；-1 语义由 0 + 帧序从 1 起保证）
    painted_seq: u64,
    /// 预览预降采样目标尺寸，打包为 `(w << 32) | h`，0 表示未设。
    /// 由 [`Camera::tick_paint_all`] 按命中曲面的 contain 适配尺寸写入，采集线程
    /// 据此把整幅帧缩放到最终绘制尺寸，使渲染侧退化为≈1:1 拷贝——避免每帧对
    /// 整幅源图（720p 约 0.9M 像素）在 UI 线程重采样。AtomicU64 无锁，跨线程读写安全。
    target: Arc<AtomicU64>,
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

/// 原生桌面平台（Windows=MSMF / macOS=AVFoundation / Linux=V4L2）
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const NATIVE_CAMERA: bool = true;
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
const NATIVE_CAMERA: bool = false;

/// 摄像头门面（非 DSL 组件）：全部静态方法，按逻辑 id 操作全局注册表。
///
/// 典型用法（例：view/camera.rs）：
/// ```ignore
/// Camera::open("cam", 0, 1280, 720, 30);          // 打开 0 号摄像头
/// Camera::bind_surface("cam", "cam_surface");     // 绑定预览曲面
/// Camera::capture("cam");                         // 抓取当前帧（RGBA）
/// Camera::close("cam");                           // 关闭并释放设备
/// ```
pub struct Camera;

impl Camera {
    /// 打开摄像头并开始持续采集。
    ///
    /// - `id`：逻辑 id（全局唯一，重复 open 会先关闭旧实例）；
    /// - `index`：设备序号（0 起，对应系统枚举顺序）；
    /// - `width/height`：期望分辨率（取该分辨率下可用最高帧率格式）；
    /// - `fps`：期望帧率；>0 时在流打开后尝试 `set_frame_rate` 微调（失败忽略）。
    ///
    /// 返回是否成功打开（内部同步等待采集线程就绪，上限约 3 秒）。
    pub fn open(id: &str, index: usize, width: u32, height: u32, fps: u32) -> bool {
        // 重复打开：先关闭旧实例（停线程 + 释放设备）
        if CAMERAS.lock().unwrap().contains_key(id) {
            Self::close(id);
        }

        let shared = Arc::new(Mutex::new(CameraShared::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let target = Arc::new(AtomicU64::new(0));

        if NATIVE_CAMERA {
            let handle = Self::spawn_worker(
                id.to_string(),
                Arc::clone(&shared),
                Arc::clone(&stop),
                index,
                width,
                height,
                fps,
                Arc::clone(&target),
            );
            let mut reg = CAMERAS.lock().unwrap();
            reg.insert(
                id.to_string(),
                CameraInstance {
                    shared: Arc::clone(&shared),
                    stop,
                    handle: Some(handle),
                    surface_id: None,
                    painted_seq: 0,
                    target,
                },
            );
        } else {
            // 非原生桌面平台：不引入 nokhwa，直接失败并记录原因
            shared.lock().unwrap().error =
                Some("当前平台不支持摄像头采集（仅 Windows/macOS/Linux）".to_string());
            let mut reg = CAMERAS.lock().unwrap();
            reg.insert(
                id.to_string(),
                CameraInstance {
                    shared: Arc::clone(&shared),
                    stop,
                    handle: None,
                    surface_id: None,
                    painted_seq: 0,
                    target,
                },
            );
            return false;
        }

        // 同步等待采集线程完成 open_stream（或报错），避免回调侧「先成功后失败」的假象
        let deadline = Instant::now() + std::time::Duration::from_secs(3);
        loop {
            {
                let s = shared.lock().unwrap();
                if s.open || s.error.is_some() {
                    return s.open;
                }
            }
            if Instant::now() >= deadline {
                let mut s = shared.lock().unwrap();
                s.error = Some("摄像头打开超时".to_string());
                drop(s);
                Self::close(id);
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// 关闭摄像头：通知采集线程退出并**立即返回**，不阻塞调用线程。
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
        if let Some(inst) = inst {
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

    /// 最近一次错误信息（打开失败/取帧失败/平台不支持）
    pub fn error(id: &str) -> Option<String> {
        CAMERAS
            .lock()
            .unwrap()
            .get(id)
            .and_then(|i| i.shared.lock().unwrap().error.clone())
    }

    /// 把帧上屏目标绑定到指定 Surface（DSL 组件的字符串 id）。
    /// 返回是否成功设置（实例存在且摄像头处于打开状态）。
    pub fn bind_surface(id: &str, surface_id: &str) -> bool {
        let mut reg = CAMERAS.lock().unwrap();
        if let Some(inst) = reg.get_mut(id) {
            let open = inst.shared.lock().unwrap().open;
            if open {
                inst.surface_id = Some(surface_id.to_string());
                return true;
            }
        }
        false
    }

    /// 抓取当前最新帧（克隆 Arc，代价低）。无帧/未打开时返回 None。
    /// 注意：帧可能已被采集线程预降采样到预览尺寸（见 [`CameraFrame::rgba`]）。
    pub fn capture(id: &str) -> Option<CameraFrame> {
        let reg = CAMERAS.lock().unwrap();
        let inst = reg.get(id)?;
        inst.shared.lock().unwrap().frame.clone()
    }

    /// 只读访问最新帧（避免大帧数据拷贝的场景）。
    pub fn read<R>(id: &str, mut f: impl FnMut(&CameraFrame) -> R) -> Option<R> {
        let reg = CAMERAS.lock().unwrap();
        let inst = reg.get(id)?;
        let s = inst.shared.lock().unwrap();
        s.frame.as_ref().map(|frame| f(frame))
    }

    /// 当前帧序号（0 表示尚无帧；每采集一帧自增）
    pub fn frame_seq(id: &str) -> Option<u64> {
        let reg = CAMERAS.lock().unwrap();
        reg.get(id).map(|i| i.shared.lock().unwrap().frame_seq)
    }

    /// 帧上屏驱动：由 `LoadingTick`（33ms）周期调用。
    /// 把所有「已绑定曲面且产生了新帧」的摄像头帧提交到对应 Surface 双缓冲，
    /// 返回是否有曲面实际被绘制（供上层并入重绘条件）。
    pub fn tick_paint_all() -> bool {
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

    /// 原生桌面采集线程：打开流 -> 循环取帧 -> 按源像素格式转 RGBA -> 预降采样 -> 写共享状态。
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    fn spawn_worker(
        id: String,
        shared: Arc<Mutex<CameraShared>>,
        stop: Arc<AtomicBool>,
        index: usize,
        width: u32,
        height: u32,
        fps: u32,
        target: Arc<AtomicU64>,
    ) -> JoinHandle<()> {
        std::thread::Builder::new()
            .name(format!("huiyu-camera-{id}"))
            .spawn(move || camera_worker(shared, stop, index, width, height, fps, target))
            .expect("spawn camera worker thread")
    }

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    fn spawn_worker(
        _id: String,
        _shared: Arc<Mutex<CameraShared>>,
        _stop: Arc<AtomicBool>,
        _index: usize,
        _width: u32,
        _height: u32,
        _fps: u32,
        _target: Arc<AtomicU64>,
    ) -> JoinHandle<()> {
        // 非原生平台不会走到这里（open 已提前 stub 返回）
        unreachable!()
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

/// 原生摄像头采集主循环（nokhwa）。线程私有，不跨线程持有 Camera 对象。
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
fn camera_worker(
    shared: Arc<Mutex<CameraShared>>,
    stop: Arc<AtomicBool>,
    index: usize,
    width: u32,
    height: u32,
    fps: u32,
    target: Arc<AtomicU64>,
) {
    use nokhwa::pixel_format::RgbAFormat;
    use nokhwa::utils::{CameraIndex, RequestedFormat, RequestedFormatType, Resolution};
    use nokhwa::Camera as NokhwaCamera;

    let fail = |msg: String| {
        let mut s = shared.lock().unwrap();
        s.open = false;
        s.error = Some(msg);
    };

    // 请求 RGBA 解码格式 + 该分辨率下最高帧率（MJPEG/YUYV 源帧在下方手工转 RGBA）。
    // 设备打开/开流有限次重试：`close` 改为异步回收后，紧随其后的重新 `open` 可能撞上
    // 旧采集线程尚未 `stop_stream`/释放设备的短暂窗口（尤其 Windows MSMF 设备独占），
    // 单次尝试会误报“打开失败”。每次退避 ~120ms、累计 ~1s；UI 侧 `open` 的同步等待
    // 上限为 3s，足以覆盖本重试窗口。stop 置位则立即放弃（关闭正在进行的打开）。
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
    {
        let mut s = shared.lock().unwrap();
        s.open = true;
        s.error = None;
    }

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
                let mut rgba = match buffer_to_rgba(src_fmt, res, buffer.buffer()) {
                    Some(v) => v,
                    None => continue, // 未知源格式：跳过该帧
                };
                // 预览预降采样（只缩不放，尺寸差要求明显，避免同尺寸往返）：在采集线程
                // 把整幅帧缩到 UI 侧写入的曲面目标尺寸，渲染侧随后退化为≈1:1 拷贝，
                // 避免每帧在 UI 线程对整幅源图（可达 0.9M 像素）重采样。
                let (tw, th) = unpack_target(target.load(Ordering::Relaxed));
                if tw > 2 && th > 2 && tw < fw && th < fh {
                    let (small, sw, sh) = downsample_rgba(rgba, fw, fh, tw, th);
                    rgba = small;
                    fw = sw;
                    fh = sh;
                }
                cam_frames += 1;
                if cam_frames % 30 == 0 {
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
                let mut s = shared.lock().unwrap();
                if s.open {
                    s.frame_seq += 1;
                    s.frame = Some(CameraFrame {
                        rgba: Arc::new(rgba),
                        width: fw,
                        height: fh,
                    });
                }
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
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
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
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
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
            for px in data.chunks_exact(3).take(n) {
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
            for px in data.chunks_exact(3).take(n) {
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
