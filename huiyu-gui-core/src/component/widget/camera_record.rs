//! 摄像头录像：H.264（openh264）编码 + MP4（`avc1`）封装落盘。
//!
//! 采集侧（桌面 nokhwa worker / 平台后端 `Camera::publish`）只往 [`RecordHandle::feed`]
//! 投一帧 RGBA，**编码与写盘全在独立线程** `huiyu-camera-rec` 内完成——与
//! [`microphone`](super::microphone) 的 WAV 写盘线程同构：UI 消息循环与采集线程都不承担
//! 编码/落盘的耗时（H.264 编码单帧可达数毫秒，放在事件循环里必然掉帧）。
//!
//! 产物流向：RGBA → I420（openh264 `YUVBuffer`，SIMD 转换）→ H.264 Annex-B 码流 →
//! 按 NAL 拆包（SPS/PPS 进 `avcC`，其余改 **4 字节长度前缀**的 AVCC 样本）→
//! `mp4` crate 写 `avc1` 视频轨。产物因此是标准 H.264/MP4：Windows 双击即播，
//! 框架自带 `Video` 组件（rusty_h264 解码）也能直接回放。
//!
//! 帧时长按**采集时间戳**换算（而非请求帧率）：实际出帧率常低于请求值，按时间戳写
//! `stts` 才能保证播放进度与真实录制时长一致；计算某帧时长需要下一帧的时间戳，
//! 故写盘线程保留**一帧延迟**（收尾时最后一帧回落为标称帧间隔）。
//!
//! 门控：`sys-camera-record` + 桌面三端（openh264 是 C 源码，需本机 C 工具链）。
//! 其余目标 `start` 恒返回 `false`，预览/抓帧能力不受影响。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

/// 内建录像后端是否可用（openh264 仅桌面三端 + feature 才编译进来）。
#[cfg(all(feature = "sys-camera-record", any(windows, target_os = "macos", target_os = "linux")))]
pub(crate) const RECORD_SUPPORTED: bool = true;
#[cfg(not(all(feature = "sys-camera-record", any(windows, target_os = "macos", target_os = "linux"))))]
pub(crate) const RECORD_SUPPORTED: bool = false;

/// 采集侧投递给写盘线程的一帧（RGBA8888 非预乘，**完整采集分辨率**）
///
/// 非桌面/未开 feature 时仅有 `feed` 侧构造（写盘线程不存在），字段读不到；
/// 用 cfg_attr 局部豁免 dead_code，不掩盖真实后端的未使用告警。
#[cfg_attr(
    not(all(feature = "sys-camera-record", any(windows, target_os = "macos", target_os = "linux"))),
    allow(dead_code)
)]
pub(crate) struct RecordFrame {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    /// 采集时间戳（微秒，相对实例 open 时刻）——决定该帧在视频轨上的时长
    pub timestamp_us: u64,
}

/// 录像队列深度：编码跟不上时**丢帧而不是阻塞采集线程**。
///
/// 4 帧 ≈ 130ms 的缓冲。队列满即说明编码慢于出帧，此时宁可少写几帧（时间戳照常
/// 前进，播放端按 stts 拉长相邻帧时长，观感是丢帧而非卡顿），也不能让 `feed`
/// 阻塞采集线程/UI 线程。
///
/// 仅真实写盘后端（桌面三端 + feature）用到；其余目标随 `native` 模块一并编掉，
/// 以免在只做预览的平台上留下 dead_code 告警。
#[cfg(all(feature = "sys-camera-record", any(windows, target_os = "macos", target_os = "linux")))]
const QUEUE_DEPTH: usize = 4;

/// 一个摄像头实例的录像会话。
///
/// `tx` 存在即表示正在录像：取走并丢弃它 → 写盘线程的 `recv` 返回断开 → 线程收尾
/// （flush 剩余样本 + 写 moov）后自行退出。因此**停止录像不是同步操作**，文件在
/// `stop` 返回后几毫秒内才真正封盘。
#[derive(Default)]
pub(crate) struct RecordHandle {
    tx: Mutex<Option<mpsc::SyncSender<RecordFrame>>>,
    /// 本次录像的落盘路径（停止后仍保留，供 UI 常驻展示）
    path: Mutex<Option<String>>,
    /// 已写入 MP4 的帧数（录像进度）
    frames: Arc<AtomicU64>,
    /// 最近一次编码/落盘错误（编码器初始化失败、磁盘写失败等）
    error: Arc<Mutex<Option<String>>>,
}

impl RecordHandle {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// 是否正在录像
    pub(crate) fn is_recording(&self) -> bool {
        self.tx.lock().map(|g| g.is_some()).unwrap_or(false)
    }

    /// 本次（或最近一次）录像的落盘路径
    pub(crate) fn path(&self) -> Option<String> {
        self.path.lock().ok().and_then(|g| g.clone())
    }

    /// 已写入的帧数
    pub(crate) fn frames(&self) -> u64 {
        self.frames.load(Ordering::Relaxed)
    }

    /// 最近一次编码/落盘错误
    pub(crate) fn error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|g| g.clone())
    }

    /// 开始录像，落盘到 `path`（MP4）。`fps` 仅用于编码器码控与关键帧间隔。
    ///
    /// 返回 `false`：本平台无内建编码后端 / 已在录像 / 文件创建失败（目录不存在、
    /// 无写权限——错误已记入 [`Self::error`]）。
    pub(crate) fn start(&self, path: &str, fps: u32) -> bool {
        let mut slot = match self.tx.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        if slot.is_some() {
            return false;
        }
        // 清掉上一段的错误/计数，避免本轮录像读到旧状态
        *self.error.lock().unwrap() = None;
        self.frames.store(0, Ordering::Relaxed);
        *self.path.lock().unwrap() = Some(path.to_string());
        match native::start(path, fps.max(1), Arc::clone(&self.frames), Arc::clone(&self.error)) {
            Some(tx) => {
                *slot = Some(tx);
                true
            }
            None => false,
        }
    }

    /// 停止录像：摘掉发送端触发写盘线程封盘。返回本次落盘路径；未在录像返回 `None`。
    ///
    /// ⚠ 返回时文件可能尚未写入 moov（写盘线程还在收尾），紧接着就读文件请留几毫秒。
    pub(crate) fn stop(&self) -> Option<String> {
        let tx = match self.tx.lock() {
            Ok(mut g) => g.take(),
            Err(_) => None,
        };
        if tx.is_none() {
            return None;
        }
        drop(tx);
        // 路径有意不清空：UI 侧要常驻显示「录到哪儿了」
        self.path()
    }

    /// 投递一帧（非阻塞）。未录像时是零成本 no-op。
    pub(crate) fn feed(&self, rgba: &[u8], width: u32, height: u32, timestamp_us: u64) {
        let tx = match self.tx.lock() {
            Ok(g) => match g.as_ref() {
                Some(tx) => tx.clone(),
                None => return,
            },
            Err(_) => return,
        };
        // try_send：队列满即丢帧（见 QUEUE_DEPTH 说明），绝不阻塞调用线程
        let _ = tx.try_send(RecordFrame {
            rgba: rgba.to_vec(),
            width,
            height,
            timestamp_us,
        });
    }
}

/// 真实实现：H.264 编码 + MP4 写盘线程
#[cfg(all(feature = "sys-camera-record", any(windows, target_os = "macos", target_os = "linux")))]
mod native {
    use std::borrow::Cow;
    use std::fs::File;
    use std::io::BufWriter;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc::{Receiver, SyncSender};
    use std::sync::{mpsc, Arc, Mutex};

    use bytes::Bytes;
    use mp4::{AvcConfig, MediaConfig, Mp4Config, Mp4Sample, Mp4Writer, TrackConfig, TrackType};
    use openh264::encoder::{
        BitRate, Complexity, Encoder, EncoderConfig, FrameRate, IntraFramePeriod, RateControlMode,
    };
    use openh264::formats::{RgbaSliceU8, YUVBuffer};

    use super::{RecordFrame, QUEUE_DEPTH};

    /// 视频轨时间基：90kHz 是 MP4 视频轨惯例，30fps 恰好 3000 tick/帧，整数换算无累积误差
    const TRACK_TIMESCALE: u32 = 90_000;
    /// 影片时间基（mvhd）：只影响播放器显示的总时长精度，1ms 足够
    const MOVIE_TIMESCALE: u32 = 1000;

    /// 创建文件并起写盘线程。文件在这里同步创建（一次 O(1) 系统调用），
    /// 让 `start` 能立刻对「目录不存在/无权限」返回 false；后续所有 IO 都在线程内。
    pub(super) fn start(
        path: &str,
        fps: u32,
        frames: Arc<AtomicU64>,
        error: Arc<Mutex<Option<String>>>,
    ) -> Option<SyncSender<RecordFrame>> {
        let file = match File::create(path) {
            Ok(f) => f,
            Err(e) => {
                *error.lock().unwrap() = Some(format!("创建录像文件失败: {e}"));
                return None;
            }
        };
        // 预留 0 字节容量即可：mp4 mdat 头部由 Mp4Writer 写入，此处无需占位
        let (tx, rx) = mpsc::sync_channel::<RecordFrame>(QUEUE_DEPTH);
        let spawned = std::thread::Builder::new()
            .name("huiyu-camera-rec".to_string())
            .spawn(move || writer_loop(file, rx, frames, error, fps));
        if spawned.is_err() {
            return None;
        }
        Some(tx)
    }

    /// 写盘线程主循环：收帧 → 编码 → 拆 NAL → 写 MP4 样本；通道断开即封盘。
    fn writer_loop(
        file: File,
        rx: Receiver<RecordFrame>,
        frames: Arc<AtomicU64>,
        error: Arc<Mutex<Option<String>>>,
        fps: u32,
    ) {
        let config = Mp4Config {
            major_brand: "isom".parse().unwrap(),
            minor_version: 512,
            compatible_brands: vec![
                "isom".parse().unwrap(),
                "iso2".parse().unwrap(),
                "avc1".parse().unwrap(),
                "mp41".parse().unwrap(),
            ],
            timescale: MOVIE_TIMESCALE,
        };
        let mut writer = match Mp4Writer::write_start(BufWriter::new(file), &config) {
            Ok(w) => w,
            Err(e) => {
                set_error(&error, format!("初始化 MP4 封装失败: {e}"));
                return;
            }
        };

        let mut ctx = EncState::new(fps);
        // 待写样本（延迟一帧，用下一帧时间戳算本帧时长）
        let mut pending: Option<Sample> = None;
        while let Ok(frame) = rx.recv() {
            let Some(sample) = ctx.push(&frame, &error) else { continue };
            // 首帧（IDR）带 SPS/PPS：此刻才能建 avc1 轨（avcC 需要两者）
            if !ctx.track_added {
                let (Some(sps), Some(pps)) = (ctx.sps.clone(), ctx.pps.clone()) else { continue };
                let track = TrackConfig {
                    track_type: TrackType::Video,
                    timescale: TRACK_TIMESCALE,
                    language: "und".to_string(),
                    media_conf: MediaConfig::AvcConfig(AvcConfig {
                        width: ctx.width as u16,
                        height: ctx.height as u16,
                        seq_param_set: sps,
                        pic_param_set: pps,
                    }),
                };
                if let Err(e) = writer.add_track(&track) {
                    set_error(&error, format!("创建视频轨失败: {e}"));
                    break;
                }
                ctx.track_added = true;
            }
            if let Some(prev) = pending.take() {
                let dur = prev.ticks_until(sample.timestamp_us);
                if !write_sample(&mut writer, &prev, dur, &frames, &error) {
                    break;
                }
            }
            pending = Some(sample);
        }

        // 收尾：最后一帧没有后继时间戳，回落为标称帧间隔
        if let Some(prev) = pending {
            let dur = prev.ticks_nominal(fps);
            write_sample(&mut writer, &prev, dur, &frames, &error);
        }
        // 无任何样本也写 moov（0 轨容器），产物仍是合法 MP4，而不是半截空洞文件
        if let Err(e) = writer.write_end() {
            set_error(&error, format!("封盘失败（文件可能不可播放）: {e}"));
        }
    }

    /// 待写样本：AVCC 字节 + 采集时刻 + 是否关键帧
    struct Sample {
        bytes: Vec<u8>,
        timestamp_us: u64,
        /// 首 NAL 是 IDR —— 写进 stss（可 seek 的关键帧表）
        sync: bool,
    }

    impl Sample {
        /// 本帧应占的时长（90kHz tick），由到下一帧的时间差决定
        fn ticks_until(&self, next_us: u64) -> u32 {
            let delta = next_us.saturating_sub(self.timestamp_us);
            us_to_ticks(delta)
        }

        /// 标称帧间隔（收尾用）
        fn ticks_nominal(&self, fps: u32) -> u32 {
            TRACK_TIMESCALE / fps.max(1)
        }
    }

    /// 微秒 → 90kHz tick（至少 1 tick；上限 1 秒，避免长时间断流把单帧拉成超长）
    fn us_to_ticks(us: u64) -> u32 {
        let ticks = (us as u128 * TRACK_TIMESCALE as u128) / 1_000_000;
        ticks.clamp(1, TRACK_TIMESCALE as u128) as u32
    }

    /// 编码状态：编码器/复用缓冲/参数集都随写盘线程私有
    struct EncState {
        fps: u32,
        width: usize,
        height: usize,
        encoder: Option<Encoder>,
        yuv: Option<YUVBuffer>,
        sps: Option<Vec<u8>>,
        pps: Option<Vec<u8>>,
        track_added: bool,
        /// 分辨率变化只提示一次，避免每帧刷日志
        warned_resize: bool,
    }

    impl EncState {
        fn new(fps: u32) -> Self {
            Self {
                fps,
                width: 0,
                height: 0,
                encoder: None,
                yuv: None,
                sps: None,
                pps: None,
                track_added: false,
                warned_resize: false,
            }
        }

        /// 编码一帧 → AVCC 样本。尺寸/格式异常或编码失败返回 None（跳过该帧）。
        fn push(
            &mut self,
            frame: &RecordFrame,
            error: &Arc<Mutex<Option<String>>>,
        ) -> Option<Sample> {
            // openh264 的 I420 缓冲要求宽高为偶数：奇数尺寸按行重打包（裁掉末列/末行）。
            // 摄像头输出 1280x720 这类偶数是常态，故绝大多数帧走零拷贝分支。
            let (w, h) = ((frame.width as usize) & !1, (frame.height as usize) & !1);
            if w < 2 || h < 2 {
                return None;
            }
            if self.width != 0 && (self.width, self.height) != (w, h) {
                // 目录/预览尺寸变化会导致 SPS 变更、avcC 与后续样本不匹配，
                // 这里直接丢弃异尺寸帧（同一颗镜头输出分辨率恒定，实际极少发生）。
                if !self.warned_resize {
                    tracing::warn!(
                        "[Camera] 录像中帧尺寸变化 {}x{} -> {}x{}，忽略异尺寸帧",
                        self.width,
                        self.height,
                        w,
                        h
                    );
                    self.warned_resize = true;
                }
                return None;
            }
            let packed = pack_rgba(&frame.rgba, frame.width as usize, w, h)?;

            if self.encoder.is_none() {
                let bps = bitrate_for(w, h, self.fps);
                let cfg = EncoderConfig::new()
                    .bitrate(BitRate::from_bps(bps))
                    .max_frame_rate(FrameRate::from_hz(self.fps as f32))
                    .rate_control_mode(RateControlMode::Bitrate)
                    // 实时采集用低复杂度：Medium/High 在 720p 下编不过来（会持续丢帧）
                    .complexity(Complexity::Low)
                    // 每 2 秒一个 IDR：兼顾拖动响应与码率
                    .intra_frame_period(IntraFramePeriod::from_num_frames(self.fps * 2));
                let api = openh264::OpenH264API::from_source();
                match Encoder::with_api_config(api, cfg) {
                    Ok(enc) => {
                        self.encoder = Some(enc);
                        self.yuv = Some(YUVBuffer::new(w, h));
                        self.width = w;
                        self.height = h;
                    }
                    Err(e) => {
                        set_error(error, format!("初始化 H.264 编码器失败: {e}"));
                        // 置 0 让下一帧重试，而不是每帧都报错
                        return None;
                    }
                }
            }

            let yuv = self.yuv.as_mut()?;
            yuv.read_rgba8(RgbaSliceU8::new(&packed, (w, h)));
            let encoder = self.encoder.as_mut()?;
            let bitstream = match encoder.encode(&*yuv) {
                Ok(bs) => bs,
                Err(e) => {
                    set_error(error, format!("H.264 编码失败: {e}"));
                    return None;
                }
            };

            // Annex-B → AVCC：SPS(7)/PPS(8) 收进 avcC；VCL NAL(1/5) 改长度前缀样本
            let mut bytes = Vec::with_capacity(64 * 1024);
            let mut sync = false;
            for l in 0..bitstream.num_layers() {
                let Some(layer) = bitstream.layer(l) else { continue };
                for n in 0..layer.nal_count() {
                    let Some(nal) = layer.nal_unit(n) else { continue };
                    let payload = strip_start_code(nal);
                    let Some(&header) = payload.first() else { continue };
                    match header & 0x1f {
                        7 => {
                            if self.sps.is_none() {
                                self.sps = Some(payload.to_vec());
                            }
                        }
                        8 => {
                            if self.pps.is_none() {
                                self.pps = Some(payload.to_vec());
                            }
                        }
                        1 | 5 => {
                            if header & 0x1f == 5 {
                                sync = true;
                            }
                            bytes.extend_from_slice(&(payload.len() as u32).to_be_bytes());
                            bytes.extend_from_slice(payload);
                        }
                        // SEI(6)/AUD(9) 等辅助 NAL 不必进样本（播放器不依赖它们定位/解码）
                        _ => {}
                    }
                }
            }
            if bytes.is_empty() {
                return None;
            }
            Some(Sample {
                bytes,
                timestamp_us: frame.timestamp_us,
                sync,
            })
        }
    }

    /// 写一个 MP4 视频样本
    fn write_sample<W: std::io::Write + std::io::Seek>(
        writer: &mut Mp4Writer<W>,
        sample: &Sample,
        duration: u32,
        frames: &Arc<AtomicU64>,
        error: &Arc<Mutex<Option<String>>>,
    ) -> bool {
        let mp4_sample = Mp4Sample {
            start_time: 0, // 写端按 stts 累计排布，此字段被忽略
            duration,
            rendering_offset: 0,
            is_sync: sample.sync,
            bytes: Bytes::copy_from_slice(&sample.bytes),
        };
        match writer.write_sample(1, &mp4_sample) {
            Ok(()) => {
                frames.fetch_add(1, Ordering::Relaxed);
                true
            }
            Err(e) => {
                set_error(error, format!("写入视频样本失败: {e}"));
                false
            }
        }
    }

    /// 按目标码率换算：≈0.125 bit/像素（720p30 ≈ 3.5Mbps），并夹到 [1, 8] Mbps
    fn bitrate_for(w: usize, h: usize, fps: u32) -> u32 {
        let bps = (w as u64 * h as u64 * fps as u64) / 8;
        bps.clamp(1_000_000, 8_000_000) as u32
    }

    /// RGBA 规整到偶数宽高：尺寸已是偶数且数据长度匹配时零拷贝返回。
    fn pack_rgba(data: &[u8], stride_px: usize, w: usize, h: usize) -> Option<Cow<'_, [u8]>> {
        let need = w * h * 4;
        if stride_px == w {
            if data.len() < need {
                return None;
            }
            return Some(Cow::Borrowed(&data[..need]));
        }
        // 奇数尺寸：逐行拷出偶数列（保留原 stride）
        let mut out = Vec::with_capacity(need);
        let stride = stride_px * 4;
        if data.len() < stride * h {
            return None;
        }
        for y in 0..h {
            let start = y * stride;
            out.extend_from_slice(&data[start..start + w * 4]);
        }
        Some(Cow::Owned(out))
    }

    /// 剥掉 Annex-B 起始码（`00 00 01` / `00 00 00 01`）——openh264 长度已含起始码
    fn strip_start_code(nal: &[u8]) -> &[u8] {
        if nal.len() >= 4 && nal[..4] == [0, 0, 0, 1] {
            &nal[4..]
        } else if nal.len() >= 3 && nal[..3] == [0, 0, 1] {
            &nal[3..]
        } else {
            nal
        }
    }

    fn set_error(error: &Arc<Mutex<Option<String>>>, msg: String) {
        tracing::warn!("[Camera] 录像失败: {msg}");
        if let Ok(mut g) = error.lock() {
            *g = Some(msg);
        }
    }
}

/// 无内建编码后端时的空实现：`start` 恒失败，其余方法不受影响
#[cfg(not(all(feature = "sys-camera-record", any(windows, target_os = "macos", target_os = "linux"))))]
mod native {
    use std::sync::atomic::AtomicU64;
    use std::sync::mpsc::SyncSender;
    use std::sync::{Arc, Mutex};

    use super::RecordFrame;

    pub(super) fn start(
        _path: &str,
        _fps: u32,
        _frames: Arc<AtomicU64>,
        _error: Arc<Mutex<Option<String>>>,
    ) -> Option<SyncSender<RecordFrame>> {
        None
    }
}

/// 端到端验收：合成 20 帧 RGBA → 录像 → 解包检查 MP4 容器与 AVCC 样本。
///
/// 只验容器层（轨存在、样本数、`avcC` 带 SPS/PPS、每个样本是长度前缀的 VCL NAL）——
/// 像素正确性由上层相机实测覆盖；编码器换实现时这些断言依旧成立。
#[cfg(all(
    feature = "sys-camera-record",
    any(windows, target_os = "macos", target_os = "linux"),
    test
))]
mod tests {
    use std::time::{Duration, Instant};

    use mp4::Mp4Reader;

    use super::RecordHandle;

    /// 合成一帧渐变色 RGBA（尺寸固定、偶数，避开编码器的偶数约束分支）
    fn frame_rgba(w: u32, h: u32, t: u32) -> Vec<u8> {
        let mut v = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                v.push(((x + t) % 256) as u8);
                v.push(((y + t) % 256) as u8);
                v.push(((x ^ y) % 256) as u8);
                v.push(255);
            }
        }
        v
    }

    #[test]
    fn record_produces_playable_mp4() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../target/test-camera-record.mp4");
        let _ = std::fs::remove_file(&path);
        let path_s = path.to_string_lossy().to_string();

        let rec = RecordHandle::new();
        assert!(!rec.is_recording());
        assert!(rec.stop().is_none(), "未录时 stop 应返回 None");
        assert!(rec.start(&path_s, 30), "start 应成功（路径可写）");
        assert!(rec.is_recording());
        assert!(!rec.start(&path_s, 30), "已在录时重复 start 应失败");

        // 33ms 一帧 ≈ 30fps；首帧为 IDR（含 SPS/PPS）。
        // 逐帧小睡再投递：队列只有 4 帧深（编码跟不上时故意丢帧），瞬间灌 20 帧必然被丢，
        // 那是设计行为而不是缺陷，故此处的节奏要略快于实时又不能让队列爆掉。
        let (w, h) = (320u32, 240u32);
        for i in 0..20u32 {
            let rgba = frame_rgba(w, h, i * 8);
            rec.feed(&rgba, w, h, i as u64 * 33_000);
            std::thread::sleep(Duration::from_millis(5));
        }
        // 等编码线程把已入队的帧吃干净
        let deadline = Instant::now() + Duration::from_secs(5);
        while rec.frames() < 18 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        let saved = rec.stop().expect("stop 应返回落盘路径");
        assert_eq!(saved, path_s);
        assert!(!rec.is_recording());
        assert!(rec.path().is_some(), "停录后路径必须保留");
        assert_eq!(rec.error(), None, "不应有编码/落盘错误: {:?}", rec.error());
        // 注意：此时写盘线程可能仍在收尾（末帧 + moov），帧计数还会再涨一两帧，
        // 故只先确认「已写了不少」，精确一致性留到封盘后比对。
        assert!(rec.frames() >= 18, "应写入足够多的帧，实际 {}", rec.frames());

        // 封盘是异步的（写盘线程收尾末帧 + 写 moov），轮询到能解析为止
        let mut reader = loop {
            match std::fs::File::open(&path) {
                Ok(f) => {
                    let size = f.metadata().unwrap().len();
                    if let Ok(r) = Mp4Reader::read_header(std::io::BufReader::new(f), size) {
                        break r;
                    }
                }
                Err(e) => panic!("录像文件不存在: {e}"),
            }
            assert!(Instant::now() < deadline, "超时：MP4 未完成封盘");
            std::thread::sleep(Duration::from_millis(20));
        };

        // 先拷出轨信息（`tracks()` 是不可变借用，下面还要 `&mut reader` 读样本）
        let (kind, tw, th, count, has_sps, has_pps, dur_ms) = {
            let track = reader.tracks().get(&1).expect("缺少 1 号视频轨");
            (
                track.track_type().unwrap(),
                track.width(),
                track.height(),
                track.sample_count(),
                !track.sequence_parameter_set().unwrap().is_empty(),
                !track.picture_parameter_set().unwrap().is_empty(),
                track.duration().as_millis(),
            )
        };
        assert_eq!(kind, mp4::TrackType::Video);
        assert_eq!(tw, w as u16);
        assert_eq!(th, h as u16);
        // 封盘完成后帧计数不再变化，此时两边的样本数必须严格一致
        let written = rec.frames();
        assert_eq!(count, written as u32, "样本数应与写入帧数一致");
        assert!(has_sps, "avcC 缺 SPS");
        assert!(has_pps, "avcC 缺 PPS");
        // 时长≈ 帧数 × 33ms（首帧延迟一帧写入，末帧用标称间隔）
        assert!((400..=900).contains(&dur_ms), "总时长应在 0.4~0.9s，实际 {dur_ms}ms");

        // 每个样本应是 4 字节长度前缀 + VCL NAL（1=非关键帧 / 5=IDR）
        for id in 1..=count {
            let s = reader.read_sample(1, id).unwrap().expect("样本缺失");
            let bytes = s.bytes.as_ref();
            assert!(bytes.len() > 5, "样本 {id} 过短");
            let len = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
            assert_eq!(len, bytes.len() - 4, "样本 {id} 长度前缀与实长不符");
            let nal_type = bytes[4] & 0x1f;
            assert!(nal_type == 1 || nal_type == 5, "样本 {id} NAL 类型异常: {nal_type}");
        }
        let _ = std::fs::remove_file(&path);
    }
}
