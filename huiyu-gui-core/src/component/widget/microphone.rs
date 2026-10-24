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
use crate::component::widget::common::MessageType;
use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// 一帧（一个采集缓冲块）音频数据。
#[derive(Clone)]
pub struct MicrophoneChunk {
    /// 16bit 交错 PCM 采样点（`channels` 个一组）。
    pub pcm: Arc<Vec<i16>>,
    /// 采样率（Hz）。
    pub sample_rate: u32,
    /// 声道数（电平按整块计算，不区分声道）。
    pub channels: u16,
    /// 块序号（从 1 递增；0 表示尚无数据）。
    pub seq: u64,
}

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
    /// 最近一块的 RMS 电平，归一化 0.0~1.0（1.0 = 0 dBFS 满量程）。
    level: f32,
    /// 最近一块的峰值，归一化 0.0~1.0。
    peak: f32,
    sample_rate: u32,
    channels: u16,
    chunk: Option<MicrophoneChunk>,
    seq: u64,
    open: bool,
    error: Option<String>,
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
            sample_rate: 0,
            channels: 0,
            chunk: None,
            seq: 0,
            open: false,
            error: None,
            recording: false,
            record_path: None,
            recorded_frames: 0,
            #[cfg(target_arch = "wasm32")]
            record_pcm: Vec::new(),
        }
    }
}

/// 写盘线程的通道消息（原生）。
#[cfg(not(target_arch = "wasm32"))]
enum RecordMsg {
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
    /// 同一 `id` 重复 open 会先关闭旧实例。
    pub fn open(id: &str, index: usize, sample_rate: u32) -> bool {
        Self::close(id);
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
            let handle = native::spawn_worker(
                id.to_string(),
                index,
                sample_rate,
                shared.clone(),
                stop.clone(),
            );
            if let Some(inst) = MICROPHONES.lock().unwrap().get_mut(id) {
                inst.handle = Some(handle);
            }
            true
        };
        #[cfg(not(all(feature = "sys-microphone", not(target_arch = "wasm32"))))]
        let started = crate::platform::open_microphone_view(id, index, sample_rate);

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
            s.recording = false;
            s.record_path.take()
        }
        #[cfg(target_arch = "wasm32")]
        {
            let (pcm, rate, channels, name) = {
                let Ok(mut s) = shared.lock() else { return None };
                if !s.recording {
                    return None;
                }
                s.recording = false;
                let name = s.record_path.take().unwrap_or_else(|| "microphone.wav".to_string());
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
        let chunk = Arc::new(samples);
        let Ok(mut s) = shared.lock() else { return };
        if !s.open {
            return;
        }
        s.level = level;
        s.peak = peak;
        if sample_rate > 0 {
            s.sample_rate = sample_rate;
        }
        if channels > 0 {
            s.channels = channels;
        }
        s.seq += 1;
        let seq = s.seq;
        s.chunk = Some(MicrophoneChunk {
            pcm: chunk.clone(),
            sample_rate: s.sample_rate,
            channels: s.channels,
            seq,
        });
        if s.recording {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(tx) = &rec_tx {
                let _ = tx.send(RecordMsg::Samples((*chunk).clone()));
            }
            #[cfg(target_arch = "wasm32")]
            {
                s.record_pcm.extend_from_slice(&chunk);
                s.recorded_frames += (chunk.len() as u64) / (s.channels.max(1) as u64);
            }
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
    use super::{wav_header, Microphone, MicrophoneDevice, MicrophoneShared, RecordMsg};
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
        index: usize,
        sample_rate: u32,
        shared: Arc<Mutex<MicrophoneShared>>,
        stop: Arc<AtomicBool>,
    ) -> std::thread::JoinHandle<()> {
        std::thread::Builder::new()
            .name(format!("mic-{id}"))
            .spawn(move || worker(id, index, sample_rate, shared, stop))
            .expect("创建麦克风采集线程失败")
    }

    fn worker(
        id: String,
        index: usize,
        sample_rate: u32,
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
        let device = match pick_device(&host, index) {
            Ok(d) => d,
            Err(e) => return Microphone::report_error(&id, e),
        };
        let (config, format) = match pick_config(&device, sample_rate) {
            Ok(c) => c,
            Err(e) => return Microphone::report_error(&id, e),
        };
        // 先把实际采样率/声道数写进共享态：录音 WAV 头与 UI 展示都要用
        if let Ok(mut s) = shared.lock() {
            s.sample_rate = config.sample_rate;
            s.channels = config.channels;
        }
        let rate = config.sample_rate;
        let channels = config.channels;
        let err_id = id.clone();
        let err_fn = move |err: cpal::StreamError| {
            Microphone::report_error(&err_id, format!("采集流出错：{err}"));
        };
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, &config, &id, rate, channels, err_fn),
            SampleFormat::I16 => build::<i16>(&device, &config, &id, rate, channels, err_fn),
            SampleFormat::U16 => build::<u16>(&device, &config, &id, rate, channels, err_fn),
            other => Err(format!("不支持的输入采样格式：{other:?}")),
        };
        let stream = match stream {
            Ok(s) => s,
            Err(e) => return Microphone::report_error(&id, e),
        };
        if let Err(e) = stream.play() {
            return Microphone::report_error(&id, format!("启动采集流失败：{e}"));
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

    fn pick_device(host: &cpal::Host, index: usize) -> Result<cpal::Device, String> {
        let devices: Vec<cpal::Device> = host
            .input_devices()
            .map_err(|e| format!("枚举输入设备失败：{e}"))?
            .collect();
        if devices.is_empty() {
            return Err("未找到任何麦克风输入设备".to_string());
        }
        devices
            .get(index)
            .cloned()
            .ok_or_else(|| format!("麦克风设备序号 {index} 越界（共 {} 个）", devices.len()))
    }

    /// 选采集配置：优先「单声道 + 期望采样率」，退化到系统默认输入配置。
    fn pick_config(
        device: &cpal::Device,
        wanted_rate: u32,
    ) -> Result<(StreamConfig, SampleFormat), String> {
        if wanted_rate > 0 {
            if let Ok(ranges) = device.supported_input_configs() {
                let mut stereo: Option<(StreamConfig, SampleFormat)> = None;
                for range in ranges {
                    let min = range.min_sample_rate();
                    let max = range.max_sample_rate();
                    if !(min..=max).contains(&wanted_rate) {
                        continue;
                    }
                    let supported = range.with_sample_rate(wanted_rate);
                    let (config, format) = (supported.config(), supported.sample_format());
                    if config.channels == 1 {
                        return Ok((config, format));
                    }
                    if stereo.is_none() {
                        stereo = Some((config, format));
                    }
                }
                if let Some(c) = stereo {
                    return Ok(c);
                }
            }
        }
        let supported = device
            .default_input_config()
            .map_err(|e| format!("读取默认输入配置失败：{e}"))?;
        Ok((supported.config(), supported.sample_format()))
    }

    fn build<T>(
        device: &cpal::Device,
        config: &StreamConfig,
        id: &str,
        rate: u32,
        channels: u16,
        err_fn: impl FnMut(cpal::StreamError) + Send + 'static,
    ) -> Result<cpal::Stream, String>
    where
        T: SizedSample + ToI16,
    {
        // 回调里复用同一块 Vec：避免每块都新分配（音频回调路径对分配很敏感）
        let mut buf: Vec<i16> = Vec::with_capacity(2048);
        let id = id.to_string();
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
