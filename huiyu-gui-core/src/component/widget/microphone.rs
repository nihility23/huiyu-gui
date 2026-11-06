//! 麦克风采集门面（非 DSL 组件）
//!
//! 与 [`Camera`](crate::component::widget::camera::Camera) 同款的「非 DSL 组件」形态：没有 widget
//! 实例、不参与布局与绘制，只有一组**静态方法** + 进程级注册表（`id` → 采集实例）。视图侧把
//! [`Microphone::level`] / [`Microphone::read_pcm`] 的结果格式化进普通 `Label` 的 `{{字段}}` 绑定
//! 即可（见 `ac/microphone.ui` 示例）。
//!
//! ## 平台后端（`sys-microphone` feature 门控）
//! - **桌面 / Android / iOS**：core 内建 [cpal] 输入流采集（Windows WASAPI、macOS/iOS CoreAudio、
//!   Linux ALSA、Android AAudio），**无需注入**；
//! - **Web**：由 `huiyu-gui-platform-web` 注入 [`MicrophoneOps`](crate::platform::MicrophoneOps)：
//!   `getUserMedia` → `AudioContext` + `ScriptProcessor` 在音频回调里把单声道 PCM 交回本模块。
//!
//! ## 契约：受理 → report → publish → close
//! [`Microphone::open`] 是**异步受理**语义：返回 `true` 只代表「请求已发出」（Web 还要弹授权框），
//! 终态由采集侧 [`Microphone::report_opened`] / [`Microphone::report_error`] 回报（首次跃变弹一条
//! 全局通知），PCM 块经 [`Microphone::publish_pcm`] 写进共享态。UI 侧只读共享态，平台无关。
//!
//! [`Microphone::close`] 只置停止标志并把 `JoinHandle` 交给独立线程回收，**绝不 join**——它跑在
//! 唯一的 UI 消息循环线程上（Web 是浏览器主线程），阻塞即整条事件循环停摆。
//!
//! ## 录音
//! [`Microphone::start_record`] 起一条**独立写盘线程**，采集回调只往无界通道 `send` 一块 PCM，
//! 文件写入与 WAV 头回填都在该线程完成（音频回调里做文件 IO 会直接造成爆音/丢帧）。
//! Web 端没有可阻塞线程，改为在内存累积、`stop_record` 时生成完整 WAV 并交平台后端下载。

use crate::app::app::Application;
use crate::common::time_compat::Instant;
use crate::component::widget::common::MessageType;
use once_cell::sync::Lazy;
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::AtomicU64;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Condvar;
use std::sync::{Arc, Mutex};

/// 一帧（一个采集缓冲块）音频数据。
#[derive(Clone)]
pub struct MicrophoneChunk {
    /// 16bit 交错 PCM 采样点（`channels` 个一组）。
    ///
    /// 已应用软静音/软件增益：静音时全 0，增益后按 dB 缩放并限幅（见
    /// [`Microphone::set_muted`] / [`Microphone::set_gain_db`]）。
    pub pcm: Arc<Vec<i16>>,
    /// 采样率（Hz）。
    pub sample_rate: u32,
    /// 声道数（电平按整块计算，不区分声道）。
    pub channels: u16,
    /// 块序号（从 1 递增；0 表示尚无数据）。
    pub seq: u64,
    /// 采集时间戳（微秒）：以实例 `open` 时刻为 0 的单调时钟。
    ///
    /// 多设备对齐时各设备各有自己的 t0，应用侧需自行对齐两个起点（见模块文档）。
    pub timestamp_us: u64,
}

impl MicrophoneChunk {
    /// 转成归一化 `f32`（-1.0~1.0，满量程 = 32767）。
    pub fn to_f32(&self) -> Vec<f32> {
        self.pcm.iter().map(|&v| v as f32 / 32767.0).collect()
    }

    /// 混成单声道（各声道取平均）。块内 `channels <= 1` 时原样拷贝。
    pub fn to_mono(&self) -> Vec<i16> {
        let ch = self.channels.max(1) as usize;
        if ch == 1 {
            return (*self.pcm).clone();
        }
        self.pcm
            .chunks_exact(ch)
            .map(|frame| {
                let sum: i32 = frame.iter().map(|&v| v as i32).sum();
                (sum / ch as i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16
            })
            .collect()
    }

    /// 把整块 PCM 打包成完整 WAV（RIFF/PCM16，44 字节头）。
    pub fn to_wav(&self) -> Vec<u8> {
        wav_bytes(&self.pcm, self.sample_rate, self.channels)
    }
}

/// 麦克风运行期权限的**预查询**状态（[`Microphone::permission`]）。
///
/// 只表示本框架此刻能确认的程度：`Prompt` = 尚无结论（首次打开会弹框）、
/// `Denied` = 本进程内请求过且未获授予。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    /// 本平台无法预查（也没有采集后端）。
    Unknown,
    /// 尚未确认授权：下次打开时由系统/浏览器确认（桌面/iOS 无法预查，归入此态）。
    Prompt,
    /// 已授予。
    Granted,
    /// 已拒绝（本进程内请求过）。
    Denied,
}

impl PermissionState {
    /// 稳定的短名称（便于日志与 UI 绑定）。
    pub fn as_str(self) -> &'static str {
        match self {
            PermissionState::Unknown => "unknown",
            PermissionState::Prompt => "prompt",
            PermissionState::Granted => "granted",
            PermissionState::Denied => "denied",
        }
    }

    /// 面向用户的中文描述。
    pub fn label(self) -> &'static str {
        match self {
            PermissionState::Unknown => "无法预查",
            PermissionState::Prompt => "待授权（打开时确认）",
            PermissionState::Granted => "已授权",
            PermissionState::Denied => "已拒绝",
        }
    }
}

/// 打开麦克风的参数（[`Microphone::open_with`]）。
///
/// 全部字段可选，`None` 表示「用后端默认值」。`echo_cancel` / `noise_suppress` /
/// `auto_gain` 目前**仅 Web 生效**（`getUserMedia` 的三个约束），原生 cpal 后端忽略；
/// 需要原生端消回声/降噪时应在系统音频设置里开或自行处理 PCM。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MicrophoneOptions {
    /// 设备序号（`None` = 系统默认输入设备；`Some(i)` = [`Microphone::list_devices`] 返回的 `index`）。
    pub index: Option<usize>,
    /// 期望采样率（`None` 或 `Some(0)` = 系统默认）。
    pub sample_rate: Option<u32>,
    /// 期望声道数（`None` = 单声道优先）。
    pub channels: Option<u16>,
    /// 回声消除（仅 Web）。
    pub echo_cancel: Option<bool>,
    /// 噪声抑制（仅 Web）。
    pub noise_suppress: Option<bool>,
    /// 自动增益（仅 Web）。
    pub auto_gain: Option<bool>,
    /// 采集缓冲帧数（原生 = `BufferSize::Fixed`；Web = `ScriptProcessor` 块大小）。
    pub buffer_frames: Option<u32>,
}

/// 推送式 PCM 消费者（[`Microphone::set_sink`]）。
///
/// 在**独立分发线程**上调用（Web 端为音频回调线程直调）。回调内不得再调
/// `Microphone::*`（会与采集/分发路径互相等待），也不得长时间阻塞。
pub type MicrophoneSink = Arc<dyn Fn(&MicrophoneChunk) + Send + Sync + 'static>;

/// 推送队列容量（块）。消费者跟不上时丢最旧并计入 [`Microphone::dropped_chunks`]。
#[cfg(not(target_arch = "wasm32"))]
const SINK_QUEUE_CAP: usize = 32;

/// 推送式 PCM 的分发队列：采集侧只做 push，独立线程调用 sink。
#[cfg(not(target_arch = "wasm32"))]
struct SinkQueue {
    inner: Mutex<SinkInner>,
    ready: Condvar,
    dropped: AtomicU64,
}

#[cfg(not(target_arch = "wasm32"))]
struct SinkInner {
    items: VecDeque<MicrophoneChunk>,
    sink: Option<MicrophoneSink>,
    closed: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl SinkQueue {
    /// 建队列并起分发线程。线程随队列关闭（`set_sink(None)` / 实例 close）退出。
    fn spawn(sink: MicrophoneSink) -> Arc<Self> {
        let queue = Arc::new(Self {
            inner: Mutex::new(SinkInner {
                items: VecDeque::new(),
                sink: Some(sink),
                closed: false,
            }),
            ready: Condvar::new(),
            dropped: AtomicU64::new(0),
        });
        let worker = queue.clone();
        let _ = std::thread::Builder::new()
            .name("mic-sink".to_string())
            .spawn(move || worker.run());
        queue
    }

    fn run(&self) {
        loop {
            let next = {
                let mut g = self.inner.lock().unwrap();
                loop {
                    if g.closed && g.items.is_empty() {
                        return;
                    }
                    if let Some(chunk) = g.items.pop_front() {
                        break Some((chunk, g.sink.clone()));
                    }
                    g = self.ready.wait(g).unwrap();
                }
            };
            if let Some((chunk, Some(sink))) = next {
                sink(&chunk);
            }
        }
    }

    /// 入队一块；队列满时丢最旧并计数（消费慢不能拖住采集回调）。
    fn push(&self, chunk: MicrophoneChunk) {
        let mut g = self.inner.lock().unwrap();
        if g.closed || g.sink.is_none() {
            return;
        }
        if g.items.len() >= SINK_QUEUE_CAP {
            g.items.pop_front();
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
        g.items.push_back(chunk);
        self.ready.notify_one();
    }

    /// 停止分发线程：丢弃积压块并立即返回（不 join）。
    fn close(&self) {
        let mut g = self.inner.lock().unwrap();
        g.closed = true;
        g.sink = None;
        g.items.clear();
        self.ready.notify_all();
    }
}

/// 本进程是否已发起过麦克风打开请求（用于 Android 的权限预查询把「未授予」区分为
/// `Prompt` 与 `Denied`：系统 API 本身不区分「还没问」和「问过被拒」）。
static OPEN_REQUESTED: AtomicBool = AtomicBool::new(false);

/// 麦克风设备信息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MicrophoneDevice {
    /// 设备序号，可直接传给 [`Microphone::open`]。
    pub index: usize,
    /// 设备名称（Web 未授权时可能只是占位名）。
    pub name: String,
    /// 稳定的设备标识：原生端退化为设备名（cpal 无跨平台唯一 id），Web 为 `deviceId`。
    pub unique_id: String,
    /// 是否系统默认输入设备。
    pub is_default: bool,
}

/// 单个麦克风实例的共享运行态（采集侧写、UI 侧读）。
struct MicrophoneShared {
    /// 最近一块的**原始** RMS 电平，归一化 0.0~1.0（1.0 = 0 dBFS 满量程）。
    level: f32,
    /// 最近一块的**原始**峰值，归一化 0.0~1.0。
    peak: f32,
    /// 实际送出（静音/增益之后）的 RMS 电平。静音时恒 0，原始电平仍看 [`Self::level`]。
    level_out: f32,
    /// 实际送出的峰值。
    peak_out: f32,
    sample_rate: u32,
    channels: u16,
    chunk: Option<MicrophoneChunk>,
    seq: u64,
    open: bool,
    error: Option<String>,
    /// 软静音：PCM 全 0，但序号/录音帧数照常推进（与 close 的「停止采集」不同）。
    muted: bool,
    /// 软件增益（dB，0 = 不处理）。在采集回调里单点施加，限幅到 i16 范围。
    gain_db: f32,
    /// 实例 open 时刻：所有块时间戳都相对它计时。
    t0: Instant,
    /// 推送式消费者（原生端另持有 [`SinkQueue`] 做线程分发）。
    sink: Option<MicrophoneSink>,
    #[cfg(not(target_arch = "wasm32"))]
    sink_queue: Option<Arc<SinkQueue>>,
    recording: bool,
    record_path: Option<String>,
    /// 已写入的采样帧数（= 采样点总数 / 声道数）。
    recorded_frames: u64,
    /// Web 端录音缓冲：原生端由写盘线程直接落盘，不使用本字段。
    #[cfg(target_arch = "wasm32")]
    record_pcm: Vec<i16>,
}

impl MicrophoneShared {
    fn new() -> Self {
        Self {
            level: 0.0,
            peak: 0.0,
            level_out: 0.0,
            peak_out: 0.0,
            sample_rate: 0,
            channels: 0,
            chunk: None,
            seq: 0,
            open: false,
            error: None,
            muted: false,
            gain_db: 0.0,
            t0: Instant::now(),
            sink: None,
            #[cfg(not(target_arch = "wasm32"))]
            sink_queue: None,
            recording: false,
            record_path: None,
            recorded_frames: 0,
            #[cfg(target_arch = "wasm32")]
            record_pcm: Vec::new(),
        }
    }
}

/// 写盘线程的通道消息（原生）。字段只在 `sys-microphone` 的采集/写盘线程里被读取，
/// 未开该 feature 时通道照旧存在（实例结构不变）但无人消费，故按需静音 dead_code。
#[cfg(not(target_arch = "wasm32"))]
enum RecordMsg {
    #[cfg_attr(not(feature = "sys-microphone"), allow(dead_code))]
    Samples(Vec<i16>),
}

/// 录音写盘端（原生）：`tx` 存在即表示正在录音，取走并丢弃即触发线程收尾。
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct RecordHandle {
    tx: Mutex<Option<std::sync::mpsc::Sender<RecordMsg>>>,
}

/// 一个麦克风实例（注册表条目）。
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
struct MicrophoneInstance {
    shared: Arc<Mutex<MicrophoneShared>>,
    stop: Arc<AtomicBool>,
    /// 内建采集线程句柄（Web 端恒为 `None`，采集在 JS 侧）。
    handle: Option<std::thread::JoinHandle<()>>,
    #[cfg(not(target_arch = "wasm32"))]
    record: Arc<RecordHandle>,
}

static MICROPHONES: Lazy<Mutex<HashMap<String, MicrophoneInstance>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// 是否存在内建（core 内）采集后端：仅原生目标且开启 `sys-microphone`。
#[cfg(all(feature = "sys-microphone", not(target_arch = "wasm32")))]
const BUILTIN_MICROPHONE: bool = true;
#[cfg(not(all(feature = "sys-microphone", not(target_arch = "wasm32"))))]
const BUILTIN_MICROPHONE: bool = false;

/// 麦克风采集门面（非 DSL 组件，全部为静态方法）。
pub struct Microphone;

impl Microphone {
    /// 当前平台是否有可用的采集后端：原生端取决于 `sys-microphone`，Web 端取决于能力槽是否注入。
    pub fn supported() -> bool {
        BUILTIN_MICROPHONE || crate::platform::microphone_ops_available()
    }

    /// 枚举系统上的麦克风输入设备（供用户挑选 [`Microphone::open`] 的 `index`）。
    ///
    /// 原生端由 cpal 当场枚举（只读设备清单，不碰设备也不开流，不会弹授权框）；
    /// Web 端 `enumerateDevices` 只能异步，故返回后端缓存并在后台刷新，**首次调用多半为空**。
    pub fn list_devices() -> Vec<MicrophoneDevice> {
        if BUILTIN_MICROPHONE {
            #[cfg(all(feature = "sys-microphone", not(target_arch = "wasm32")))]
            return native::list_devices();
            #[cfg(not(all(feature = "sys-microphone", not(target_arch = "wasm32"))))]
            return Vec::new();
        }
        crate::platform::list_microphone_devices()
    }

    /// 打开麦克风并开始持续采集。`sample_rate` 为期望采样率（`0` = 用系统默认）。
    ///
    /// **异步受理**：返回 `true` 只表示请求已发出（Web 还要弹授权、原生还要开流），是否就绪
    /// 稍后由采集侧回报并弹全局通知；返回 `false` 才表示彻底不可用（无后端 / 参数非法），
    /// 此时可经 [`Microphone::error`] 取原因。精确状态请轮询 [`Microphone::is_open`]。
    ///
    /// 同一 `id` 重复 open 会先关闭旧实例。需要更多参数（声道/Web 约束/缓冲帧数）用
    /// [`Microphone::open_with`]。
    pub fn open(id: &str, index: usize, sample_rate: u32) -> bool {
        Self::open_with(
            id,
            &MicrophoneOptions {
                index: Some(index),
                sample_rate: Some(sample_rate),
                ..Default::default()
            },
        )
    }
    
    /// 用完整参数打开麦克风（语义同 [`Microphone::open`]）。
    ///
    /// `options.index` 缺省用系统默认输入设备；`sample_rate` 缺省（或 0）用系统默认；
    /// `channels` 缺省偏好单声道；Web 端的回声消除/降噪/自动增益与缓冲帧数在此生效，
    /// 原生端只认 index/sample_rate/channels/buffer_frames。
    pub fn open_with(id: &str, options: &MicrophoneOptions) -> bool {
        Self::close(id);
        OPEN_REQUESTED.store(true, Ordering::Relaxed);
        let index = options.index.unwrap_or(0);
        let sample_rate = options.sample_rate.unwrap_or(0);
        let shared = Arc::new(Mutex::new(MicrophoneShared::new()));
        let stop = Arc::new(AtomicBool::new(false));
        #[cfg(not(target_arch = "wasm32"))]
        let record = Arc::new(RecordHandle::default());
        // 先登记实例再发起采集：采集侧可能很快回报 opened/publish，回报必须能查到实例。
        MICROPHONES.lock().unwrap().insert(
            id.to_string(),
            MicrophoneInstance {
                shared: shared.clone(),
                stop: stop.clone(),
                handle: None,
                #[cfg(not(target_arch = "wasm32"))]
                record: record.clone(),
            },
        );

        #[cfg(all(feature = "sys-microphone", not(target_arch = "wasm32")))]
        let started = {
            // 内建后端直接从 options 取 index/rate；此处仅消除未使用告警
            let _ = (index, sample_rate);
            let handle = native::spawn_worker(
                id.to_string(),
                options.clone(),
                shared.clone(),
                stop.clone(),
            );
            if let Some(inst) = MICROPHONES.lock().unwrap().get_mut(id) {
                inst.handle = Some(handle);
            }
            true
        };
        #[cfg(not(all(feature = "sys-microphone", not(target_arch = "wasm32"))))]
        let started = crate::platform::open_microphone_view(id, index, sample_rate, options);

        if !started {
            let msg = if crate::platform::microphone_ops_available() {
                "麦克风后端拒绝了打开请求（设备参数非法，或页面不在安全上下文）"
            } else {
                "当前平台没有可用的麦克风采集后端"
            };
            if let Ok(mut s) = shared.lock() {
                s.error = Some(msg.to_string());
            }
            MICROPHONES.lock().unwrap().remove(id);
            return false;
        }
        true
    }

    /// 关闭麦克风并释放设备（同时结束进行中的录音）。返回是否实际关闭了一个实例。
    pub fn close(id: &str) -> bool {
        let inst = MICROPHONES.lock().unwrap().remove(id);
        // 无论注册表里是否有实例，都把关闭动作转交平台后端：Web 可能持有尚未回报的
        // MediaStream，而重复 close 必须安全 no-op。
        crate::platform::close_microphone_view(id);
        let Some(inst) = inst else { return false };
        inst.stop.store(true, Ordering::SeqCst);
        // 推送分发线程随实例一起停（置位 + 唤醒，不 join）
        #[cfg(not(target_arch = "wasm32"))]
        {
            let queue = inst
                .shared
                .lock()
                .ok()
                .and_then(|mut s| s.sink_queue.take());
            if let Some(q) = queue {
                q.close();
            }
        }
        // 结束录音：取走并丢弃发送端，写盘线程收到通道关闭后回填 WAV 头（不 join，避免阻塞 UI）。
        #[cfg(not(target_arch = "wasm32"))]
        {
            let tx = inst.record.tx.lock().unwrap().take();
            drop(tx);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(handle) = inst.handle {
            std::thread::spawn(move || {
                let _ = handle.join();
            });
        }
        true
    }

    /// 麦克风是否处于打开（已就绪）状态。
    pub fn is_open(id: &str) -> bool {
        with_shared(id, |s| s.open).unwrap_or(false)
    }

    /// 最近一次错误信息（打开失败/采集中断/平台不支持）。
    pub fn error(id: &str) -> Option<String> {
        with_shared(id, |s| s.error.clone()).flatten()
    }

    /// 最近一块的 RMS 电平，归一化 0.0~1.0（1.0 = 满量程）。
    pub fn level(id: &str) -> f32 {
        with_shared(id, |s| s.level).unwrap_or(0.0)
    }

    /// 最近一块的峰值，归一化 0.0~1.0。
    pub fn peak(id: &str) -> f32 {
        with_shared(id, |s| s.peak).unwrap_or(0.0)
    }

    /// 最近一块的 RMS 电平（dBFS，-120 为静音下限），便于做音量刻度。
    pub fn level_db(id: &str) -> f32 {
        let level = Self::level(id).max(1e-6);
        (20.0 * level.log10()).max(-120.0)
    }

    /// 实际采样率（Hz；0 表示尚未就绪）。
    pub fn sample_rate(id: &str) -> u32 {
        with_shared(id, |s| s.sample_rate).unwrap_or(0)
    }

    /// 实际声道数（0 表示尚未就绪）。
    pub fn channels(id: &str) -> u16 {
        with_shared(id, |s| s.channels).unwrap_or(0)
    }

    /// 当前数据块序号（0 表示尚无数据；每收到一块自增）。
    pub fn seq(id: &str) -> u64 {
        with_shared(id, |s| s.seq).unwrap_or(0)
    }

    /// 抓取最近一块 PCM（克隆 `Arc`，代价低）。无数据时返回 `None`。
    pub fn capture(id: &str) -> Option<MicrophoneChunk> {
        with_shared(id, |s| s.chunk.clone()).flatten()
    }

    /// 只读访问最近一块 PCM（避免取样点拷贝）。
    pub fn read_pcm<R>(id: &str, f: impl FnOnce(&MicrophoneChunk) -> R) -> Option<R> {
        with_shared(id, |s| s.chunk.as_ref().map(f)).flatten()
    }

    // -------------------------------------------------------------------------
    // 软静音 / 软件增益
    // -------------------------------------------------------------------------

    /// 软静音开关。返回是否命中一个存在的实例。
    ///
    /// 静音只把**送出的 PCM** 置 0：电平接口仍反映原始输入（另给
    /// [`Microphone::level_out`] 表示实际送出电平），录音照写 0 且帧数照常累加，
    /// 与 [`Microphone::close`] 的「停止采集」语义完全不同。
    pub fn set_muted(id: &str, muted: bool) -> bool {
        with_shared(id, |s| {
            s.muted = muted;
        })
        .is_some()
    }

    /// 是否处于软静音。
    pub fn is_muted(id: &str) -> bool {
        with_shared(id, |s| s.muted).unwrap_or(false)
    }

    /// 设置软件增益（dB，范围 -60~60，0 = 不处理）。返回是否命中实例。
    ///
    /// 在采集回调里对每块采样乘增益并限幅到 i16 范围（与静音同一处生效）；
    /// 电平接口返回原始值，加增益后的电平看 [`Microphone::level_out`]。
    pub fn set_gain_db(id: &str, db: f32) -> bool {
        let db = if db.is_finite() { db.clamp(-60.0, 60.0) } else { 0.0 };
        with_shared(id, |s| {
            s.gain_db = db;
        })
        .is_some()
    }

    /// 当前软件增益（dB）。
    pub fn gain_db(id: &str) -> f32 {
        with_shared(id, |s| s.gain_db).unwrap_or(0.0)
    }

    /// 实际送出（静音/增益之后）的 RMS 电平，归一化 0.0~1.0。
    pub fn level_out(id: &str) -> f32 {
        with_shared(id, |s| s.level_out).unwrap_or(0.0)
    }

    /// 实际送出的峰值，归一化 0.0~1.0。
    pub fn peak_out(id: &str) -> f32 {
        with_shared(id, |s| s.peak_out).unwrap_or(0.0)
    }

    // -------------------------------------------------------------------------
    // 推送式消费
    // -------------------------------------------------------------------------

    /// 设置推送式 PCM 消费者（`None` = 取消）。返回是否命中实例。
    ///
    /// 原生端：`publish_pcm` 只把块压进有界队列（容量 32），由独立线程调用回调；
    /// 消费慢时**丢最旧**并计入 [`Microphone::dropped_chunks`]，采集回调不被拖慢。
    /// Web 端没有可起线程的环境，回调直接在音频回调线程同步调用。
    ///
    /// 回调内不得再调 `Microphone::*`（会与采集/分发路径互相等待）。
    pub fn set_sink(id: &str, sink: Option<MicrophoneSink>) -> bool {
        let Some(shared) = shared_of(id) else { return false };
        #[cfg(not(target_arch = "wasm32"))]
        let (old_queue, new_queue) = {
            let Ok(mut s) = shared.lock() else { return false };
            let old = s.sink_queue.take();
            let queue = sink.as_ref().map(|f| SinkQueue::spawn(f.clone()));
            s.sink_queue = queue.clone();
            s.sink = sink;
            (old, queue)
        };
        #[cfg(target_arch = "wasm32")]
        let _ = {
            let Ok(mut s) = shared.lock() else { return false };
            s.sink = sink;
        };
        // 锁外关闭旧分发线程：close 只置位并唤醒，不 join
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(q) = old_queue {
                q.close();
            }
            let _ = new_queue;
        }
        true
    }

    /// 因消费者过慢而丢弃的块数（自最近一次 [`Microphone::set_sink`] 起）。
    pub fn dropped_chunks(id: &str) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let queue = with_shared(id, |s| s.sink_queue.clone()).flatten();
            return queue.map(|q| q.dropped.load(Ordering::Relaxed)).unwrap_or(0);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = id;
            0
        }
    }

    // -------------------------------------------------------------------------
    // 设备切换 / 权限预查询
    // -------------------------------------------------------------------------

    /// 切换到另一个设备，保留软静音/增益/推送消费者。返回是否受理成功。
    ///
    /// 实现为「校验序号 → close → 重新 open」，采样率沿用当前实例的实际值；
    /// 序号非法时不打扰现有采集，只写入 error 并返回 `false`。
    pub fn switch_device(id: &str, index: usize) -> bool {
        let devices = Self::list_devices();
        let valid = if devices.is_empty() {
            false
        } else {
            devices.iter().any(|d| d.index == index) || index < devices.len()
        };
        if !valid {
            if let Some(shared) = shared_of(id) {
                if let Ok(mut s) = shared.lock() {
                    s.error = Some(format!("麦克风设备序号 {index} 不存在"));
                }
            } else {
                tracing::warn!("[Microphone] switch_device: 实例 '{id}' 不存在");
            }
            return false;
        }
        // 跨 close 保留运行期调节与消费者
        let kept = with_shared(id, |s| (s.muted, s.gain_db, s.sink.clone()));
        let rate = Self::sample_rate(id);
        let ok = Self::open_with(
            id,
            &MicrophoneOptions {
                index: Some(index),
                sample_rate: (rate > 0).then_some(rate),
                ..Default::default()
            },
        );
        if ok {
            if let Some((muted, gain, sink)) = kept {
                Self::set_muted(id, muted);
                Self::set_gain_db(id, gain);
                if sink.is_some() {
                    Self::set_sink(id, sink);
                }
            }
        }
        ok
    }

    /// 预查询麦克风运行期权限。
    ///
    /// - Android：已授予 → `Granted`；本进程请求过仍未授予 → `Denied`；否则 `Prompt`。
    /// - Web：后端缓存（首次打开前为 `Prompt`，成功后 `Granted`，被拒后 `Denied`）。
    /// - 桌面/iOS：无法预查，返回 `Prompt`（首次开流时由系统弹框）。
    /// - 无采集后端：`Unknown`。
    pub fn permission() -> PermissionState {
        if let Some(granted) = crate::platform::microphone_permission_granted() {
            return if granted {
                PermissionState::Granted
            } else if OPEN_REQUESTED.load(Ordering::Relaxed) {
                PermissionState::Denied
            } else {
                PermissionState::Prompt
            };
        }
        if crate::platform::microphone_ops_available() {
            return crate::platform::microphone_permission_state();
        }
        if BUILTIN_MICROPHONE {
            PermissionState::Prompt
        } else {
            PermissionState::Unknown
        }
    }

    // -------------------------------------------------------------------------
    // PCM 工具（D3）
    // -------------------------------------------------------------------------

    /// 线性插值重采样（16bit 单声道/交错均可，按采样点整体缩放）。
    ///
    /// 只适合语音预览这类对音质要求不高的场景；高质量重采样请交给专业库。
    pub fn resample_i16(input: &[i16], from_rate: u32, to_rate: u32) -> Vec<i16> {
        if input.is_empty() || from_rate == 0 || to_rate == 0 || from_rate == to_rate {
            return input.to_vec();
        }
        let ratio = from_rate as f64 / to_rate as f64;
        let out_len = ((input.len() as f64) / ratio).floor().max(1.0) as usize;
        let last = input.len() - 1;
        (0..out_len)
            .map(|i| {
                let pos = i as f64 * ratio;
                let idx = pos.floor() as usize;
                let frac = pos - idx as f64;
                let a = input[idx.min(last)] as f64;
                let b = input[(idx + 1).min(last)] as f64;
                (a + (b - a) * frac).round().clamp(-32768.0, 32767.0) as i16
            })
            .collect()
    }

    /// 把任意 16bit PCM 打包成 WAV（RIFF/PCM16）。
    pub fn encode_wav(pcm: &[i16], sample_rate: u32, channels: u16) -> Vec<u8> {
        wav_bytes(pcm, sample_rate, channels)
    }

    /// 开始录音，WAV（16bit PCM）落到 `path`；返回是否成功开始。
    ///
    /// 已是录音状态时返回 `false`（先 [`Microphone::stop_record`] 收尾上一段）。
    /// 实际写入在独立线程完成：本函数返回后即可从 [`Microphone::is_recording`] /
    /// [`Microphone::recorded_frames`] 观察进度。Web 端 `path` 只作为下载文件名。
    pub fn start_record(id: &str, path: &str) -> bool {
        // 原生：占位 WAV 头 + 独立写盘线程（回调只往通道 send）
        #[cfg(all(feature = "sys-microphone", not(target_arch = "wasm32")))]
        {
            return match shared_of(id) {
                Some(shared) => native::start_record(id, path, shared),
                None => false,
            };
        }
        // Web：内存累积，stop_record 时一次性生成 WAV 交平台下载
        #[cfg(target_arch = "wasm32")]
        {
            let Some(shared) = shared_of(id) else { return false };
            let Ok(mut s) = shared.lock() else { return false };
            if s.recording {
                return false;
            }
            s.recording = true;
            s.record_path = Some(path.to_string());
            s.recorded_frames = 0;
            s.record_pcm.clear();
            true
        }
        // 原生但未开启 sys-microphone：无内建后端
        #[cfg(all(not(target_arch = "wasm32"), not(feature = "sys-microphone")))]
        {
            let _ = (id, path);
            false
        }
    }

    /// 停止录音并收尾 WAV。返回保存目标（原生为文件路径，Web 为下载文件名）；未在录音返回 `None`。
    ///
    /// 原生端写盘线程可能还要几毫秒才回填 RIFF/data 长度——若紧接着立刻读该文件，请给一点时间。
    pub fn stop_record(id: &str) -> Option<String> {
        let shared = shared_of(id)?;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let record = {
                let table = MICROPHONES.lock().unwrap();
                table.get(id)?.record.clone()
            };
            // 先摘发送端（不持有 shared 锁，避免与回调的锁序相反）
            let tx = record.tx.lock().unwrap().take();
            drop(tx);
            let Ok(mut s) = shared.lock() else { return None };
            // 未在录音：返回 None（不能把上一段留下的路径当成这次的结果）
            if !s.recording {
                return None;
            }
            s.recording = false;
            // 路径有意不清空：停止后 UI 还要常驻显示「录到哪儿了」（与 Camera 录像同语义）
            s.record_path.clone()
        }
        #[cfg(target_arch = "wasm32")]
        {
            let (pcm, rate, channels, name) = {
                let Ok(mut s) = shared.lock() else { return None };
                if !s.recording {
                    return None;
                }
                s.recording = false;
                // 同原生端：路径保留，供 UI 停止后继续展示下载文件名
                let name = s.record_path.clone().unwrap_or_else(|| "microphone.wav".to_string());
                (std::mem::take(&mut s.record_pcm), s.sample_rate, s.channels, name)
            };
            let bytes = wav_bytes(&pcm, rate, channels);
            crate::platform::save_microphone_recording(&name, &bytes);
            Some(name)
        }
    }

    /// 是否正在录音。
    pub fn is_recording(id: &str) -> bool {
        with_shared(id, |s| s.recording).unwrap_or(false)
    }

    /// 已写入的采样帧数（录音进度）。
    pub fn recorded_frames(id: &str) -> u64 {
        with_shared(id, |s| s.recorded_frames).unwrap_or(0)
    }

    /// 本次（或最近一次）录音的保存目标：原生为文件路径，Web 为下载文件名。
    ///
    /// 停止录音后**不清空**（[`Self::stop_record`] 亦返回同一值），供 UI 常驻展示。
    pub fn record_path(id: &str) -> Option<String> {
        with_shared(id, |s| s.record_path.clone()).flatten()
    }

    // -------------------------------------------------------------------------
    // 采集侧回报入口（内建 cpal 线程 / 平台后端专用）
    // -------------------------------------------------------------------------

    /// 采集侧回报「流已就绪」：置 open、清错误；首次跃变时弹一条成功通知。幂等。
    pub fn report_opened(id: &str) {
        let changed = {
            let table = MICROPHONES.lock().unwrap();
            match table.get(id) {
                Some(inst) => {
                    let mut s = inst.shared.lock().unwrap();
                    let changed = !s.open;
                    s.open = true;
                    s.error = None;
                    changed
                }
                None => false,
            }
        };
        if changed {
            tracing::debug!("[Microphone] '{id}' 已就绪，开始采集音频");
            Application::notification(
                "麦克风",
                &format!("麦克风 '{id}' 已就绪，电平与 PCM 数据开始更新"),
                MessageType::Success,
                2000,
            );
        }
    }

    /// 采集侧回报失败（授权被拒 / 设备被占 / 平台 API 不可用）：复位 open、记录错误并弹错误通知。
    ///
    /// 仅供**终态**失败使用（调用后不会再有数据）。
    pub fn report_error(id: &str, msg: impl AsRef<str>) {
        let msg = msg.as_ref();
        let changed = {
            let table = MICROPHONES.lock().unwrap();
            match table.get(id) {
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
            tracing::warn!("[Microphone] '{id}' 打开失败: {msg}");
            Application::notification(
                "麦克风",
                &format!("麦克风 '{id}' 不可用：{msg}"),
                MessageType::Error,
                3000,
            );
        }
    }

    /// 采集侧投递一块 PCM（16bit 交错）：更新电平/峰值/块序号，并在录音时分流到写盘通道。
    ///
    /// 仅在实例已就绪（open）时入库——授权前的探测块、close 后的残留回调都不应污染共享态。
    /// 软静音/软件增益在此**单点**生效：`chunk` / 录音 / sink 拿到的都是处理后的块，
    /// `level` / `peak` 仍是原始输入电平。
    pub fn publish_pcm(id: &str, samples: Vec<i16>, sample_rate: u32, channels: u16) {
        // 先取写盘发送端（短锁），再进 shared 锁：两把锁不嵌套，避免与 stop_record 交错死锁。
        #[cfg(not(target_arch = "wasm32"))]
        let rec_tx = {
            let table = MICROPHONES.lock().unwrap();
            table
                .get(id)
                .and_then(|inst| inst.record.tx.lock().ok().and_then(|g| g.clone()))
        };
        let Some(shared) = shared_of(id) else { return };
        let (level, peak) = rms_peak(&samples);
        let Ok(mut s) = shared.lock() else { return };
        if !s.open {
            return;
        }
        // 软静音 / 软件增益：唯一汇聚点，所有下游看到同一块处理后的数据
        let out: Arc<Vec<i16>> = if s.muted {
            Arc::new(vec![0i16; samples.len()])
        } else if s.gain_db.abs() > f32::EPSILON {
            let gain = 10f32.powf(s.gain_db / 20.0);
            Arc::new(
                samples
                    .iter()
                    .map(|&v| {
                        ((v as f32) * gain).clamp(i16::MIN as f32, i16::MAX as f32) as i16
                    })
                    .collect(),
            )
        } else {
            Arc::new(samples)
        };
        let (level_out, peak_out) = rms_peak(out.as_slice());
        s.level = level;
        s.peak = peak;
        s.level_out = level_out;
        s.peak_out = peak_out;
        if sample_rate > 0 {
            s.sample_rate = sample_rate;
        }
        if channels > 0 {
            s.channels = channels;
        }
        s.seq += 1;
        let timestamp_us = s.t0.elapsed().as_micros().min(u64::MAX as u128) as u64;
        let chunk = MicrophoneChunk {
            pcm: out.clone(),
            sample_rate: s.sample_rate,
            channels: s.channels,
            seq: s.seq,
            timestamp_us,
        };
        s.chunk = Some(chunk.clone());
        if s.recording {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(tx) = &rec_tx {
                let _ = tx.send(RecordMsg::Samples((*out).clone()));
            }
            #[cfg(target_arch = "wasm32")]
            {
                s.record_pcm.extend_from_slice(out.as_slice());
                s.recorded_frames += (out.len() as u64) / (s.channels.max(1) as u64);
            }
        }
        // 取出分发句柄后释放 shared 锁：sink 回调绝不在锁内执行（契约④）
        #[cfg(not(target_arch = "wasm32"))]
        let queue = s.sink_queue.clone();
        #[cfg(target_arch = "wasm32")]
        let sink = s.sink.clone();
        drop(s);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(q) = queue {
            q.push(chunk);
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(f) = sink {
            f(&chunk);
        }
    }
}

/// 按 id 取实例的共享态（克隆 `Arc`，随后可脱离注册表锁使用）。
fn shared_of(id: &str) -> Option<Arc<Mutex<MicrophoneShared>>> {
    MICROPHONES
        .lock()
        .unwrap()
        .get(id)
        .map(|i| i.shared.clone())
}

/// 在持有 shared 锁的短暂窗口内读取/修改一个字段。
fn with_shared<R>(id: &str, f: impl FnOnce(&mut MicrophoneShared) -> R) -> Option<R> {
    let shared = shared_of(id)?;
    let mut guard = shared.lock().ok()?;
    Some(f(&mut guard))
}

/// 一块 PCM 的 RMS 电平与峰值（均归一化到 0.0~1.0）。
fn rms_peak(samples: &[i16]) -> (f32, f32) {
    if samples.is_empty() {
        return (0.0, 0.0);
    }
    let mut sum_sq = 0f64;
    let mut peak = 0i32;
    for &v in samples {
        let v = v as i32;
        sum_sq += (v as f64) * (v as f64);
        let a = v.abs();
        if a > peak {
            peak = a;
        }
    }
    let rms = (sum_sq / samples.len() as f64).sqrt() / 32768.0;
    (rms as f32, peak as f32 / 32768.0)
}

/// 生成 44 字节 RIFF/WAVE（PCM 16bit）头。
fn wav_header(sample_rate: u32, channels: u16, data_bytes: u32) -> [u8; 44] {
    let channels = channels.max(1);
    let bits: u16 = 16;
    let block_align = channels * bits / 8;
    let byte_rate = sample_rate.max(1) * block_align as u32;
    let mut h = [0u8; 44];
    h[0..4].copy_from_slice(b"RIFF");
    h[4..8].copy_from_slice(&(36u32.saturating_add(data_bytes)).to_le_bytes());
    h[8..12].copy_from_slice(b"WAVE");
    h[12..16].copy_from_slice(b"fmt ");
    h[16..20].copy_from_slice(&16u32.to_le_bytes());
    h[20..22].copy_from_slice(&1u16.to_le_bytes()); // PCM
    h[22..24].copy_from_slice(&channels.to_le_bytes());
    h[24..28].copy_from_slice(&sample_rate.max(1).to_le_bytes());
    h[28..32].copy_from_slice(&byte_rate.to_le_bytes());
    h[32..34].copy_from_slice(&block_align.to_le_bytes());
    h[34..36].copy_from_slice(&bits.to_le_bytes());
    h[36..40].copy_from_slice(b"data");
    h[40..44].copy_from_slice(&data_bytes.to_le_bytes());
    h
}

/// 把整段 PCM 打包成完整 WAV（Web 端 stop_record 用：内存一次性成文）。
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn wav_bytes(pcm: &[i16], sample_rate: u32, channels: u16) -> Vec<u8> {
    let data_bytes = (pcm.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(&wav_header(sample_rate, channels, data_bytes));
    for v in pcm {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// 原生后端（cpal 输入流 + WAV 写盘线程）。
#[cfg(all(feature = "sys-microphone", not(target_arch = "wasm32")))]
mod native {
    use super::{
        wav_header, Microphone, MicrophoneDevice, MicrophoneOptions, MicrophoneShared, RecordMsg,
    };
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{SampleFormat, SizedSample, StreamConfig};
    use std::fs::File;
    use std::io::{Seek, SeekFrom, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    /// 采样点 → i16 的统一转换（cpal 各后端可能给 f32/i16/u16）。
    trait ToI16 {
        fn to_i16(self) -> i16;
    }

    impl ToI16 for f32 {
        fn to_i16(self) -> i16 {
            (self.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
        }
    }

    impl ToI16 for i16 {
        fn to_i16(self) -> i16 {
            self
        }
    }

    impl ToI16 for u16 {
        fn to_i16(self) -> i16 {
            (self as i32 - 32768) as i16
        }
    }

    pub(super) fn list_devices() -> Vec<MicrophoneDevice> {
        let host = cpal::default_host();
        // 默认设备 id 用于标记 is_default（比名字可靠：同名设备可能不止一个）
        let default_id = host.default_input_device().and_then(|d| d.id().ok());
        let Ok(devices) = host.input_devices() else {
            tracing::warn!("[Microphone] 枚举输入设备失败");
            return Vec::new();
        };
        let mut out = Vec::new();
        for (index, device) in devices.enumerate() {
            let name = device
                .description()
                .map(|d| d.name().to_string())
                .unwrap_or_else(|_| format!("麦克风 {index}"));
            let id = device.id().ok();
            let is_default = match (&default_id, &id) {
                (Some(a), Some(b)) => a.to_string() == b.to_string(),
                _ => false,
            };
            out.push(MicrophoneDevice {
                index,
                unique_id: id
                    .map(|i| i.to_string())
                    .unwrap_or_else(|| name.clone()),
                is_default,
                name,
            });
        }
        out
    }

    pub(super) fn spawn_worker(
        id: String,
        options: MicrophoneOptions,
        shared: Arc<Mutex<MicrophoneShared>>,
        stop: Arc<AtomicBool>,
    ) -> std::thread::JoinHandle<()> {
        std::thread::Builder::new()
            .name(format!("mic-{id}"))
            .spawn(move || worker(id, options, shared, stop))
            .expect("创建麦克风采集线程失败")
    }

    fn worker(
        id: String,
        options: MicrophoneOptions,
        shared: Arc<Mutex<MicrophoneShared>>,
        stop: Arc<AtomicBool>,
    ) {
        if stop.load(Ordering::SeqCst) {
            return; // close 抢在启动之前
        }
        // Android：AAudio 采集需要运行期 RECORD_AUDIO 授权（清单只声明、不授予）。
        // 授权框最多等 30s，只能在采集线程里等，绝不能回 UI 消息循环线程阻塞。
        #[cfg(target_os = "android")]
        if let Err((e, cancelled)) =
            crate::platform::ensure_permission("android.permission.RECORD_AUDIO", &stop)
        {
            if !cancelled {
                Microphone::report_error(&id, format!("麦克风权限未授予：{e}"));
            }
            return;
        }
        let host = cpal::default_host();
        let device = match pick_device(&host, options.index) {
            Ok(d) => d,
            Err(e) => return Microphone::report_error(&id, e),
        };
        // 候选档位：① 按期望参数协商出的配置（带用户指定固定缓冲）；② 系统默认配置 + 后端
        // 默认缓冲。部分设备的 supported_input_configs 只反映部分组合（或对固定缓冲报错），
        // 一档失败退下一档，而不是直接判死（Windows 实测：协商失败或格式不支持时仍需能开流）。
        let mut candidates: Vec<(StreamConfig, SampleFormat, bool)> = Vec::new();
        let mut errors: Vec<String> = Vec::new();
        match pick_config(&device, options.sample_rate.unwrap_or(0), options.channels) {
            Ok((config, format)) => candidates.push((config, format, true)),
            Err(e) => errors.push(e),
        }
        if let Ok(default) = device.default_input_config() {
            let config = default.config();
            let format = default.sample_format();
            let dup = candidates.first().is_some_and(|(c, f, _)| {
                c.sample_rate == config.sample_rate && c.channels == config.channels && *f == format
            });
            if !dup {
                candidates.push((config, format, false));
            }
        }
        let mut opened: Option<(cpal::Stream, u32, u16)> = None;
        for (mut config, format, use_fixed) in candidates {
            // 显式缓冲帧数只加在协商档：cpal 的 BufferSize::Fixed（后端不支持时开流会报错）
            if use_fixed {
                if let Some(frames) = options.buffer_frames.filter(|f| *f > 0) {
                    config.buffer_size = cpal::BufferSize::Fixed(frames);
                }
            }
            let rate = config.sample_rate;
            let channels = config.channels;
            let stream = match format {
                SampleFormat::F32 => build::<f32>(&device, &config, &id, rate, channels),
                SampleFormat::I16 => build::<i16>(&device, &config, &id, rate, channels),
                SampleFormat::U16 => build::<u16>(&device, &config, &id, rate, channels),
                other => Err(format!("不支持的输入采样格式：{other:?}")),
            };
            match stream {
                Ok(s) => match s.play() {
                    Ok(()) => {
                        opened = Some((s, rate, channels));
                        break;
                    }
                    Err(e) => errors.push(format!(
                        "启动采集流失败：{e}（{rate} Hz/{channels} 声道/{format:?}）"
                    )),
                },
                Err(e) => errors.push(format!("{e}（{rate} Hz/{channels} 声道/{format:?}）")),
            }
        }
        let Some((stream, rate, channels)) = opened else {
            return Microphone::report_error(&id, errors.join("；"));
        };
        // 实际采样率/声道数写进共享态：录音 WAV 头与 UI 展示都要用
        if let Ok(mut s) = shared.lock() {
            s.sample_rate = rate;
            s.channels = channels;
        }
        if stop.load(Ordering::SeqCst) {
            return;
        }
        Microphone::report_opened(&id);
        while !stop.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
        }
        // 显式 drop：停止流并归还设备（cpal 的 Stream 析构即停流）
        drop(stream);
        tracing::debug!("[Microphone] '{id}' 采集线程退出");
    }

    /// 取输入设备：`None` = 系统默认设备，`Some(i)` = 枚举顺序下标。
    ///
    /// 不能把 `None` 折成 0 号：Windows 的枚举顺序不等于默认设备（本机 0 号就可能是
    /// ToDesk Virtual Audio 这类虚拟声卡，采到的只是循环缓冲/静音），默认设备只能经
    /// `default_input_device` 拿到。
    fn pick_device(host: &cpal::Host, index: Option<usize>) -> Result<cpal::Device, String> {
        if let Some(index) = index {
            let devices: Vec<cpal::Device> = host
                .input_devices()
                .map_err(|e| format!("枚举输入设备失败：{e}"))?
                .collect();
            if devices.is_empty() {
                return Err("未找到任何麦克风输入设备".to_string());
            }
            return devices
                .get(index)
                .cloned()
                .ok_or_else(|| format!("麦克风设备序号 {index} 越界（共 {} 个）", devices.len()));
        }
        if let Some(device) = host.default_input_device() {
            return Ok(device);
        }
        // 未设置默认设备的环境退化到第一个可用输入设备，至少让采集能起来
        let devices: Vec<cpal::Device> = host
            .input_devices()
            .map_err(|e| format!("枚举输入设备失败：{e}"))?
            .collect();
        devices
            .into_iter()
            .next()
            .ok_or_else(|| "未找到系统默认麦克风输入设备".to_string())
    }

    /// [`build`] 能实例化的采样格式集合。
    fn buildable_format(format: SampleFormat) -> bool {
        matches!(format, SampleFormat::F32 | SampleFormat::I16 | SampleFormat::U16)
    }

    /// 采样格式偏好（越小越优先）：WASAPI 共享模式原生是 F32，其次 I16，最后 U16。
    fn format_rank(format: SampleFormat) -> u8 {
        match format {
            SampleFormat::F32 => 0,
            SampleFormat::I16 => 1,
            _ => 2,
        }
    }

    /// 选采集配置：优先「期望声道数（默认单声道）+ 期望采样率」，退化到系统默认输入配置。
    ///
    /// 只在 [`buildable_format`] 能构建的格式里挑：WASAPI 的 `supported_input_configs` 会
    /// 把 U8/I24/I32 等大量格式一并列出，若只看采样率不看格式，可能选中构建分支处理不了的
    /// 格式（Windows 实测 48kHz 首个命中就是 U8），开流前即报「不支持的输入采样格式」。
    fn pick_config(
        device: &cpal::Device,
        wanted_rate: u32,
        wanted_channels: Option<u16>,
    ) -> Result<(StreamConfig, SampleFormat), String> {
        let prefer = wanted_channels.unwrap_or(1).max(1);
        if wanted_rate > 0 {
            if let Ok(ranges) = device.supported_input_configs() {
                // 打分（越小越优先）：先看声道是否命中，再看格式档位
                let mut best: Option<(u8, u8, StreamConfig, SampleFormat)> = None;
                for range in ranges {
                    let format = range.sample_format();
                    if !buildable_format(format) {
                        continue;
                    }
                    if !(range.min_sample_rate()..=range.max_sample_rate()).contains(&wanted_rate) {
                        continue;
                    }
                    let config = range.with_sample_rate(wanted_rate).config();
                    let score = (u8::from(config.channels != prefer), format_rank(format));
                    // 逐项比较替代元组比较：语义相同，但避免部分 IDE 对元组 `<` 的误判
                    let better = match &best {
                        Some((ch, f, _, _)) => score.0 < *ch || (score.0 == *ch && score.1 < *f),
                        None => true,
                    };
                    if better {
                        best = Some((score.0, score.1, config, format));
                    }
                }
                if let Some((_, _, config, format)) = best {
                    return Ok((config, format));
                }
            }
        }
        let supported = device
            .default_input_config()
            .map_err(|e| format!("读取默认输入配置失败：{e}"))?;
        let format = supported.sample_format();
        if !buildable_format(format) {
            return Err(format!("默认输入采样格式 {format:?} 不受支持"));
        }
        Ok((supported.config(), format))
    }

    fn build<T>(
        device: &cpal::Device,
        config: &StreamConfig,
        id: &str,
        rate: u32,
        channels: u16,
    ) -> Result<cpal::Stream, String>
    where
        T: SizedSample + ToI16,
    {
        // 回调里复用同一块 Vec：避免每块都新分配（音频回调路径对分配很敏感）
        let mut buf: Vec<i16> = Vec::with_capacity(2048);
        let id = id.to_string();
        let err_id = id.clone();
        let err_fn = move |err: cpal::StreamError| {
            Microphone::report_error(&err_id, format!("采集流出错：{err}"));
        };
        device
            .build_input_stream(
                config,
                move |data: &[T], _: &cpal::InputCallbackInfo| {
                    buf.clear();
                    buf.extend(data.iter().map(|v| v.to_i16()));
                    Microphone::publish_pcm(&id, buf.clone(), rate, channels);
                },
                err_fn,
                None,
            )
            .map_err(|e| format!("打开采集流失败：{e}"))
    }

    /// 开始 WAV 录音：写占位头 → 起写盘线程 → 把发送端交给采集回调路径。
    pub(super) fn start_record(
        id: &str,
        path: &str,
        shared: Arc<Mutex<MicrophoneShared>>,
    ) -> bool {
        let record = {
            let table = super::MICROPHONES.lock().unwrap();
            match table.get(id) {
                Some(inst) => inst.record.clone(),
                None => return false,
            }
        };
        // 已在录音：拒绝重复开始（先 stop_record 收尾上一段）
        if record.tx.lock().map(|g| g.is_some()).unwrap_or(false) {
            return false;
        }
        let mut file = match File::create(path) {
            Ok(f) => f,
            Err(e) => {
                if let Ok(mut s) = shared.lock() {
                    s.error = Some(format!("创建录音文件失败：{e}"));
                }
                tracing::warn!("[Microphone] 创建录音文件 '{path}' 失败: {e}");
                return false;
            }
        };
        let (rate, channels) = {
            let Ok(s) = shared.lock() else { return false };
            (s.sample_rate, s.channels)
        };
        // 先写 44 字节占位头，收尾时回填真实长度（流式写盘不需要把 PCM 全留在内存）
        if let Err(e) = file.write_all(&wav_header(rate.max(1), channels.max(1), 0)) {
            tracing::warn!("[Microphone] 写 WAV 头失败: {e}");
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel::<RecordMsg>();
        let writer_shared = shared.clone();
        if let Err(e) = std::thread::Builder::new()
            .name(format!("mic-wav-{id}"))
            .spawn(move || writer_loop(file, rx, writer_shared))
        {
            tracing::warn!("[Microphone] 创建录音线程失败: {e}");
            return false;
        }
        *record.tx.lock().unwrap() = Some(tx);
        if let Ok(mut s) = shared.lock() {
            s.recording = true;
            s.record_path = Some(path.to_string());
            s.recorded_frames = 0;
            s.error = None;
        }
        tracing::debug!("[Microphone] '{id}' 开始录音 → {path}");
        true
    }

    /// 写盘线程：把回调送来的一块块 PCM 顺序落盘，通道关闭后回填 RIFF/data 长度。
    fn writer_loop(
        mut file: File,
        rx: std::sync::mpsc::Receiver<RecordMsg>,
        shared: Arc<Mutex<MicrophoneShared>>,
    ) {
        let mut data_bytes: u32 = 0;
        while let Ok(RecordMsg::Samples(samples)) = rx.recv() {
            let mut bytes = Vec::with_capacity(samples.len() * 2);
            for v in &samples {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            if let Err(e) = file.write_all(&bytes) {
                tracing::warn!("[Microphone] 录音写盘失败: {e}");
                break;
            }
            data_bytes = data_bytes.saturating_add(bytes.len() as u32);
            if let Ok(mut s) = shared.lock() {
                let ch = s.channels.max(1) as u64;
                s.recorded_frames += samples.len() as u64 / ch;
            }
        }
        // 通道关闭（stop_record / close）或写失败：回填长度并落盘
        let _ = file.seek(SeekFrom::Start(4)).and_then(|_| {
            file.write_all(&(36u32.saturating_add(data_bytes)).to_le_bytes())
        });
        let _ = file
            .seek(SeekFrom::Start(40))
            .and_then(|_| file.write_all(&data_bytes.to_le_bytes()));
        let _ = file.flush();
        if let Ok(mut s) = shared.lock() {
            s.recording = false;
        }
        tracing::debug!("[Microphone] 录音结束，共 {} 字节 PCM", data_bytes);
    }
}

/// A 组（软静音/增益/时间戳/推送）契约测试。
///
/// 直接向进程注册表安装一个「已就绪」实例，不碰真实设备与授权框。
#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn install(id: &str) -> Arc<Mutex<MicrophoneShared>> {
        let shared = Arc::new(Mutex::new(MicrophoneShared::new()));
        if let Ok(mut s) = shared.lock() {
            s.open = true;
            s.sample_rate = 48_000;
            s.channels = 1;
        }
        MICROPHONES.lock().unwrap().insert(
            id.to_string(),
            MicrophoneInstance {
                shared: shared.clone(),
                stop: Arc::new(AtomicBool::new(false)),
                handle: None,
                record: Arc::new(RecordHandle::default()),
            },
        );
        shared
    }

    fn collect_sink(id: &str) -> Arc<Mutex<Vec<MicrophoneChunk>>> {
        let got: Arc<Mutex<Vec<MicrophoneChunk>>> = Arc::new(Mutex::new(Vec::new()));
        let target = got.clone();
        Microphone::set_sink(
            id,
            Some(Arc::new(move |chunk: &MicrophoneChunk| {
                target.lock().unwrap().push(chunk.clone());
            })),
        );
        got
    }

    fn wait_chunks(got: &Arc<Mutex<Vec<MicrophoneChunk>>>, n: usize) -> Vec<MicrophoneChunk> {
        for _ in 0..100 {
            if got.lock().unwrap().len() >= n {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        got.lock().unwrap().clone()
    }

    #[test]
    fn muted_zeroes_pcm_but_keeps_seq_and_level() {
        let id = "test_mute";
        install(id);
        let got = collect_sink(id);
        Microphone::set_muted(id, true);
        Microphone::publish_pcm(id, vec![10_000, -20_000], 48_000, 1);
        Microphone::publish_pcm(id, vec![-5_000], 48_000, 1);
        let chunks = wait_chunks(&got, 2);
        assert_eq!(chunks.len(), 2, "sink 应收到两块");
        assert!(chunks.iter().all(|c| c.pcm.iter().all(|&v| v == 0)), "静音块必须全 0");
        assert_eq!(chunks[0].seq, 1);
        assert_eq!(chunks[1].seq, 2, "静音不得跳号");
        assert!(chunks[0].timestamp_us <= chunks[1].timestamp_us, "时间戳必须单调不减");
        // 电平仍反映原始输入，实际送出电平为 0
        assert!(Microphone::level(id) > 0.1, "原始电平不应被静音掩盖");
        assert_eq!(Microphone::level_out(id), 0.0);
        Microphone::close(id);
    }

    #[test]
    fn gain_scales_and_clamps() {
        let id = "test_gain";
        install(id);
        let got = collect_sink(id);
        Microphone::set_gain_db(id, 20.0);
        Microphone::publish_pcm(id, vec![1000, 20_000], 48_000, 1);
        let chunks = wait_chunks(&got, 1);
        assert_eq!(chunks[0].pcm[0], 10_000, "+20dB 应约为 10 倍");
        assert_eq!(chunks[0].pcm[1], i16::MAX, "超限必须限幅而不是回绕");
        Microphone::close(id);
    }

    #[test]
    fn pcm_helpers_work() {
        let chunk = MicrophoneChunk {
            pcm: Arc::new(vec![100, 200, 300, 400]),
            sample_rate: 16_000,
            channels: 2,
            seq: 1,
            timestamp_us: 0,
        };
        assert_eq!(chunk.to_mono(), vec![150, 350]);
        assert_eq!(chunk.to_f32().len(), 4);
        assert!(!chunk.to_wav().is_empty());
        // 16k → 8k：点数减半，保留端点
        let down = Microphone::resample_i16(&[100, 200, 300, 400], 16_000, 8_000);
        assert_eq!(down.len(), 2);
        assert_eq!(down[0], 100);
    }
}
