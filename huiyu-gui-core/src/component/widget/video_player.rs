//! 视频播放引擎（纯 Rust）
//!
//! 组合 `mp4_demux`(解封装) + `rusty_h264`(H.264 解码) + `rodio`(音频输出/时钟)，
//! 在一个独立的工作线程里按 PTS 节奏解码视频帧、转 RGBA、与音频时钟同步，
//! 通过共享状态把最新一帧交给 UI 渲染线程。不做任何控制条绘制，仅暴露帧/状态。
//!
//! 支持多种输入：
//! - 非分片 MP4(H.264/AVC，含 AAC 音轨)：从容器读取真实 PTS、关键帧表，音视频同步播放；
//! - FLV(H.264/AVC + AAC)：`flv_demux` 解封装，视频/音频皆与 MP4 同构，复用同一 H.264+AAC 解码链；
//! - 裸 H.264(Annex-B，`.h264`/`.264`/`.avc`)：无容器无音轨，按固定帧率播放。
//! - HLS(M3U8)：仅 `sys-hls` feature 下（默认关）——`hls_http`/`hls_playlist`/`ts_demux` 一次性预取
//!   并解封装远程 VOD 分片为 Annex-B H.264(等价裸流解码) + ADTS AAC，仅明文 http、不含直播/加密。
//!
//! MKV/WebM 容器（`mkv_demux` 抽轨）内的 VP9 由常驻 `rusty_vp9`、MJPEG 由常驻 `rusty_jpeg`
//! 解码；三者（H.264/MJPEG/VP9）皆纯 Rust「rusty」家系，默认构建即可播放（已无 oximedia）。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::common::time_compat::Instant;

use rusty_h264::{Decoder, YuvFrame};

use crate::component::widget::audio_host::{AudioDecoder, AudioPlayer};
use crate::component::widget::mp4_demux::{self, Mp4Sample};
use crate::component::widget::flv_demux::FlvSample;

/// rusty_vp9 纯 Rust VP9 解码（常驻，接管原 oximedia VP9 路径）。
use rusty_vp9::{DecodedFrame, Vp9Decoder};

/// 供 UI 读取的一帧
pub struct VideoFrame {
    /// RGBA8888 像素
    pub rgba: Arc<Vec<u8>>,
    pub width: u32,
    pub height: u32,
}

/// 与 UI 线程共享的视频状态
pub struct VideoShared {
    pub frame: Option<VideoFrame>,
    /// 帧序号：每产生一帧自增，UI 侧据此判定是否需要重绘
    pub frame_seq: u64,
    pub duration_secs: f64,
    pub position_secs: f64,
    pub playing: bool,
    pub ready: bool,
    pub ended: bool,
    pub error: Option<String>,
}

impl VideoShared {
    fn new() -> Self {
        Self {
            frame: None,
            frame_seq: 0,
            duration_secs: 0.0,
            position_secs: 0.0,
            playing: false,
            ready: false,
            ended: false,
            error: None,
        }
    }
}

/// 发给工作线程的控制命令
pub enum VideoCmd {
    Load {
        data: Arc<Vec<u8>>,
        r#loop: bool,
        volume: f32,
        auto_play: bool,
        fps: f64,
        /// 音频输出句柄；无音频设备时为 None（此时仅播放画面、按墙钟同步）
        player: Option<Arc<AudioPlayer>>,
    },
    /// HLS(M3U8) 远程点播：在工作线程内同步取流(fetch playlist + 逐分片)并一次性解封装
    /// 建表（避免阻塞 UI 线程）。仅 `sys-hls` feature 下存在。
    #[cfg(feature = "sys-hls")]
    LoadUrl {
        url: String,
        r#loop: bool,
        volume: f32,
        auto_play: bool,
        /// 音频输出句柄；无音频设备时为 None
        player: Option<Arc<AudioPlayer>>,
    },
    Play,
    Pause,
    Stop,
    Seek(f64),
    SetVolume(f32),
    SetLoop(bool),
}

/// 引擎句柄
pub struct VideoEngine {
    shared: Arc<Mutex<VideoShared>>,
    cmd_tx: Sender<VideoCmd>,
    #[allow(dead_code)]
    handle: Option<JoinHandle<()>>,
    quit: Arc<AtomicBool>,
}

impl VideoEngine {
    pub fn new() -> Self {
        let shared = Arc::new(Mutex::new(VideoShared::new()));
        let (cmd_tx, cmd_rx) = mpsc::channel::<VideoCmd>();
        let quit = Arc::new(AtomicBool::new(false));
        let worker_shared = Arc::clone(&shared);
        let worker_quit = Arc::clone(&quit);
        let handle = std::thread::spawn(move || {
            worker_loop(worker_shared, cmd_rx, worker_quit);
        });
        Self { shared, cmd_tx, handle: Some(handle), quit }
    }

    pub fn shared(&self) -> Arc<Mutex<VideoShared>> {
        Arc::clone(&self.shared)
    }

    pub fn send(&self, cmd: VideoCmd) {
        let _ = self.cmd_tx.send(cmd);
    }
}

impl Drop for VideoEngine {
    fn drop(&mut self) {
        self.quit.store(true, Ordering::SeqCst);
        let _ = self.cmd_tx.send(VideoCmd::Stop);
    }
}

/// 裸 H.264 单 NAL 拆包后的一个可馈单元（rusty_h264 按 Annex-B 访问单元解码）。
/// `au` 为带 4 字节起始码的完整 NAL；`is_slice` 标记是否为 VCL 切片（否则为参数集/SEI）。
struct RawNal {
    au: Vec<u8>,
    is_slice: bool,
}

/// 播放模式
enum Mode {
    Empty,
    /// MP4：持有文件字节、sample 表、长度前缀
    Mp4 {
        data: Arc<Vec<u8>>,
        samples: Vec<Mp4Sample>,
        length_size: usize,
        has_audio: bool,
        avcc: Vec<u8>,
    },
    /// FLV(H.264+AAC)：`flv_demux::demux` 抽出的 avcC + AVCC 视频 sample 序列（与 MP4 同构，
    /// 复用 `avcc_to_annexb` + `rusty_h264`）。音频不在此持，`attach_audio` 经 `load_data` 走
    /// `decode_aac_to_pcm` 的 FLV 支路复用 rusty_aac；`has_audio` = 有 ASC 且音频 AU 非空。
    Flv {
        avcc: Vec<u8>,
        length_size: usize,
        samples: Vec<FlvSample>,
        has_audio: bool,
    },
    /// 裸流
    Raw {
        nals: Vec<RawNal>,
        fps: f64,
    },
    /// VP9（WebM/MKV）：常驻 `mkv_demux::demux_vp9` 抽 V_VP9 轨后的 (pts, VP9 块) 序列，经 `rusty_vp9` 解码。
    /// 仅视频、无音轨挂接；PTS 取自容器 sample，seek/restart 从头重解（VP9 帧间依赖、无关键帧随机定位）。
    Vp9 {
        blocks: Vec<(i64, Vec<u8>)>,
    },
    /// MJPEG（自写 `mkv_demux` 抽 V_MJPEG 轨）：逐帧自包含 JPEG + pts，经 `rusty_jpeg` 无状态解码。
    /// **不依赖 oximedia**（默认构建即可放）；MJPEG 无帧间依赖，seek/restart 从头重解丢弃（等价 Raw）。
    Mjpeg {
        frames: Vec<(i64, Vec<u8>)>,
    },
    /// HLS(M3U8) 远程点播（仅 `sys-hls`）：一次性预取各 TS 分片 → `ts_demux` 拼接为整段 Annex-B
    /// H.264 视频 sample 序列（pts 毫秒，in-band SPS/PPS，直喂 `rusty_h264` 的 Annex-B 路径，等价 `Raw`）。
    /// 音频为一路连续 ADTS AAC，存于 `pb.load_data`，`attach_audio` 经 `decode_aac_to_pcm` 的 ADTS 支路复用 rusty_aac。
    #[cfg(feature = "sys-hls")]
    Hls {
        samples: Vec<(i64, Vec<u8>)>,
        has_audio: bool,
    },
}

/// 解码后帧的统一封装：rusty_h264 帧 + rusty_vp9 帧 + rusty_jpeg(MJPEG) 帧。
/// 让重排缓冲/呈现链路对各解码器保持同一类型，present_frame 按变体分派。
enum Decoded {
    H264(Arc<YuvFrame>),
    /// VP9：`rusty_vp9` 解出的平面帧，呈现时经 `vp9_frame_to_rgba` 转色。
    Vp9(Arc<DecodedFrame>),
    /// MJPEG：`rusty_jpeg` 已解好的 RGBA 像素（alpha 恒 255）+ 宽高，呈现时无需再转色。
    Jpeg(Arc<Vec<u8>>, u32, u32),
}

/// 工作线程私有状态
struct Playback {
    mode: Mode,
    decoder: Option<Decoder>,
    feed_idx: usize,
    pending_pts: VecDeque<i64>,
    reorder: VecDeque<(i64, Decoded)>,
    timescale: i64,
    base_pts: i64,
    end_pts: i64,
    emitted: u64,
    finished: bool,
    playing: bool,
    r#loop: bool,
    play_instant: Instant,
    seek_offset_secs: f64,
    last_present_secs: f64,
    volume: f32,
    player: Option<Arc<AudioPlayer>>,
    audio_attached: bool,
    keyframes: Vec<usize>,
    /// 最近一次 Load 的字节，供播放/循环重挂音频
    load_data: Option<Arc<Vec<u8>>>,
    /// rusty_vp9 解码器句柄（常驻）；与 rusty_h264 `decoder` 互斥使用，按 mode 分派
    vp9_decoder: Option<Vp9Decoder>,
}

impl Playback {
    fn new() -> Self {
        Self {
            mode: Mode::Empty,
            decoder: None,
            feed_idx: 0,
            pending_pts: VecDeque::new(),
            reorder: VecDeque::new(),
            timescale: 1,
            base_pts: 0,
            end_pts: 0,
            emitted: 0,
            finished: true,
            playing: false,
            r#loop: false,
            play_instant: Instant::now(),
            seek_offset_secs: 0.0,
            last_present_secs: 0.0,
            volume: 1.0,
            player: None,
            audio_attached: false,
            keyframes: Vec::new(),
            load_data: None,
            vp9_decoder: None,
        }
    }

    fn duration_secs(&self) -> f64 {
        if self.timescale <= 0 {
            0.0
        } else {
            (self.end_pts - self.base_pts).max(0) as f64 / self.timescale as f64
        }
    }

    fn clock_secs(&self) -> f64 {
        // 墙钟：自 play/seek 起算的真实经过时间（暂停时冻结在 seek_offset，不计暂停时长）。
        let wall = if self.playing {
            self.seek_offset_secs + self.play_instant.elapsed().as_secs_f64()
        } else {
            self.seek_offset_secs
        };
        if let (Some(p), true) = (&self.player, self.audio_attached) {
            // 音频主时钟优先：音轨仍在播放（队列未排空）时以其播放位置为准，保证音画同步。
            if !p.empty() {
                return p.get_pos().as_secs_f64();
            }
            // 停摆兜底：音轨已排空——音频比视频短提前结束 / symphonia 解码中途报错终止 /
            // 设备欠载使 get_pos 冻结。此前若无条件以 get_pos 为主时钟，视频会永久冻结在
            // 音频停摆点。回退墙钟（其值与音频停摆位置基本重合，故平滑续算）让视频继续播完。
            wall.max(p.get_pos().as_secs_f64())
        } else {
            wall
        }
    }
}

fn worker_loop(
    shared: Arc<Mutex<VideoShared>>,
    cmd_rx: mpsc::Receiver<VideoCmd>,
    quit: Arc<AtomicBool>,
) {
    let mut pb = Playback::new();

    loop {
        if quit.load(Ordering::SeqCst) {
            break;
        }
        loop {
            match cmd_rx.try_recv() {
                Ok(cmd) => apply_cmd(&cmd, &mut pb, &shared),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    quit.store(true, Ordering::SeqCst);
                    break;
                }
            }
        }
        if quit.load(Ordering::SeqCst) {
            break;
        }

        if pb.playing && !matches!(pb.mode, Mode::Empty) {
            advance(&mut pb, &shared);
        }

        std::thread::sleep(Duration::from_millis(15));
    }

    if let Some(p) = &pb.player {
        p.stop();
    }
}

fn apply_cmd(cmd: &VideoCmd, pb: &mut Playback, shared: &Arc<Mutex<VideoShared>>) {
    match cmd {
        VideoCmd::Load { data, r#loop, volume, auto_play, fps, player } => {
            pb.player = player.clone();
            pb.r#loop = *r#loop;
            pb.volume = *volume;
            pb.audio_attached = false;
            pb.load_data = Some(Arc::clone(data));
            load_source(pb, data, *fps, shared);
            if *auto_play {
                pb.playing = true;
                pb.play_instant = Instant::now();
                pb.seek_offset_secs = 0.0;
                attach_audio(pb);
                let mut s = shared.lock().unwrap();
                s.playing = true;
            }
        }
        #[cfg(feature = "sys-hls")]
        VideoCmd::LoadUrl { url, r#loop, volume, auto_play, player } => {
            pb.player = player.clone();
            pb.r#loop = *r#loop;
            pb.volume = *volume;
            pb.audio_attached = false;
            pb.load_data = None;
            load_hls(pb, url, shared);
            if *auto_play {
                pb.playing = true;
                pb.play_instant = Instant::now();
                pb.seek_offset_secs = 0.0;
                attach_audio(pb);
                let mut s = shared.lock().unwrap();
                s.playing = true;
            }
        }
        VideoCmd::Play => {
            if !pb.playing {
                pb.playing = true;
                pb.play_instant = Instant::now();
                if !pb.audio_attached {
                    attach_audio(pb);
                } else if let Some(p) = &pb.player {
                    p.play();
                }
                let mut s = shared.lock().unwrap();
                s.playing = true;
                s.ended = false;
            }
        }
        VideoCmd::Pause => {
            pb.seek_offset_secs = pb.clock_secs();
            pb.playing = false;
            if let Some(p) = &pb.player {
                p.pause();
            }
            shared.lock().unwrap().playing = false;
        }
        VideoCmd::Stop => {
            pb.playing = false;
            pb.seek_offset_secs = 0.0;
            pb.last_present_secs = 0.0;
            reset_stream(pb);
            if let Some(p) = &pb.player {
                p.stop();
            }
            pb.audio_attached = false;
            let mut s = shared.lock().unwrap();
            s.playing = false;
            s.position_secs = 0.0;
            s.ended = false;
        }
        VideoCmd::Seek(secs) => {
            seek_to(pb, *secs);
            if let Some(p) = &pb.player {
                let _ = p.try_seek(Duration::from_secs_f64(secs.max(0.0)));
            }
        }
        VideoCmd::SetVolume(v) => {
            pb.volume = *v;
            if let Some(p) = &pb.player {
                p.set_volume(*v);
            }
        }
        VideoCmd::SetLoop(l) => {
            pb.r#loop = *l;
        }
    }
}

/// 解析字节流，填充 mode/timescale/pts/keyframes，并复位解码游标
fn load_source(pb: &mut Playback, data: &[u8], raw_fps: f64, shared: &Arc<Mutex<VideoShared>>) {
    {
        let mut s = shared.lock().unwrap();
        s.ready = false;
        s.error = None;
        s.ended = false;
        s.position_secs = 0.0;
        s.duration_secs = 0.0;
    }
    pb.decoder = Some(Decoder::new());
    reset_stream(pb);

    // FLV 容器：按 magic 'FLV'(0..3) 识别，命中即走与 MP4 同构的 H.264(AVCC)+AAC 链，随后返回。
    if data.len() >= 3 && &data[0..3] == b"FLV" {
        match crate::component::widget::flv_demux::demux(data) {
            Ok(track) => match parse_avc_config(&track.avcc) {
                Some((length_size, sps_pps)) => {
                    // 预喂参数集：把 avcC 内嵌 SPS/PPS 拼成 Annex-B AU 解一次(仅入参数集表)。
                    if let Some(dec) = &mut pb.decoder {
                        let _ = dec.decode(&sps_pps);
                    }
                    pb.timescale = 1000; // FLV pts 单位毫秒
                    pb.base_pts = track.video.iter().map(|s| s.pts).min().unwrap_or(0);
                    pb.end_pts = track.video.iter().map(|s| s.pts).max().unwrap_or(0);
                    pb.keyframes = track
                        .video
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| s.is_keyframe)
                        .map(|(i, _)| i)
                        .collect();
                    let has_audio = track.asc.is_some() && !track.audio.is_empty();
                    pb.mode = Mode::Flv {
                        avcc: track.avcc,
                        length_size,
                        samples: track.video,
                        has_audio,
                    };
                    let dur = pb.duration_secs();
                    shared.lock().unwrap().duration_secs = dur;
                }
                None => {
                    shared.lock().unwrap().error = Some("FLV avcC 解析失败".into());
                }
            },
            Err(e) => {
                shared.lock().unwrap().error = Some(format!("FLV 解封装失败: {e}"));
            }
        }
        return;
    }

    // 容器路径：按 EBML magic(1A 45 DF A3) 常驻识别 Matroska/WebM（H.264 MP4 走下方既有链）。
    // VP9 优先（常驻 mkv_demux::demux_vp9 + rusty_vp9），无 V_VP9 轨则回退 MJPEG（常驻 rusty_jpeg）。
    if data.len() >= 4 && &data[0..4] == &[0x1A, 0x45, 0xDF, 0xA3] {
        // 1) 优先尝试 VP9 解封装（WebM/MKV）；命中 V_VP9 轨即走常驻 rusty_vp9 的 Mode::Vp9。
        if let Ok(tr) = crate::component::widget::mkv_demux::demux_vp9(data) {
            let base = tr.frames.iter().map(|(t, _)| *t).min().unwrap_or(0);
            let end = tr.frames.iter().map(|(t, _)| *t).max().unwrap_or(0);
            pb.vp9_decoder = Some(Vp9Decoder::new());
            pb.timescale = tr.timescale;
            pb.base_pts = base;
            pb.end_pts = end;
            pb.mode = Mode::Vp9 { blocks: tr.frames };
            let dur = pb.duration_secs();
            shared.lock().unwrap().duration_secs = dur;
            return;
        }

        // 2) 无 V_VP9 轨 → 回退 MJPEG（mkv_demux 抽 V_MJPEG 轨，逐帧无状态 rusty_jpeg 解码）。
        match crate::component::widget::mkv_demux::demux_mjpeg(data) {
            Ok(tr) => {
                let base = tr.frames.iter().map(|(t, _)| *t).min().unwrap_or(0);
                let end = tr.frames.iter().map(|(t, _)| *t).max().unwrap_or(0);
                pb.timescale = tr.timescale;
                pb.base_pts = base;
                pb.end_pts = end;
                pb.mode = Mode::Mjpeg { frames: tr.frames };
                let dur = pb.duration_secs();
                shared.lock().unwrap().duration_secs = dur;
            }
            // 非 VP9 亦非 MJPEG（或容器损坏）：诚实报错，避免落入裸流分支按 Annex-B 误解码花屏。
            Err(e) => {
                shared.lock().unwrap().error =
                    Some(format!("Matroska/WebM 解码失败(非 VP9/MJPEG 或容器异常): {e}"));
            }
        }
        return;
    }

    let is_mp4 = data.len() > 12 && &data[4..8] == b"ftyp";
    if is_mp4 {
        match mp4_demux::demux(data) {
            Ok(track) => {
                match parse_avc_config(&track.avcc) {
                    Some((length_size, sps_pps)) => {
                        // 预喂参数集：把 avcC 内嵌 SPS/PPS 拼成 Annex-B AU 解一次(仅入参数集表)
                        if let Some(dec) = &mut pb.decoder {
                            let _ = dec.decode(&sps_pps);
                        }
                        let ts = track.timescale.max(1) as i64;
                        pb.base_pts = track.samples.iter().map(|s| s.pts).min().unwrap_or(0);
                        pb.end_pts = track.samples.iter().map(|s| s.pts).max().unwrap_or(0);
                        pb.timescale = ts;
                        pb.keyframes = track
                            .samples
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| s.is_keyframe)
                            .map(|(i, _)| i)
                            .collect();
                        pb.mode = Mode::Mp4 {
                            data: Arc::new(data.to_vec()),
                            samples: track.samples,
                            length_size,
                            has_audio: track.has_audio,
                            avcc: track.avcc,
                        };
                        let dur = pb.duration_secs();
                        shared.lock().unwrap().duration_secs = dur;
                    }
                    None => {
                        shared.lock().unwrap().error = Some("avcC 解析失败".into());
                    }
                }
            }
            Err(e) => {
                shared.lock().unwrap().error = Some(format!("MP4 解封装失败: {e}"));
            }
        }
    } else {
        let nals = split_annexb(data);
        let fps = if raw_fps > 0.0 { raw_fps } else { 25.0 };
        let slice_count = nals.iter().filter(|n| n.is_slice).count();
        pb.timescale = 1_000_000;
        pb.base_pts = 0;
        pb.end_pts = if slice_count > 0 {
            ((slice_count - 1) as f64 * (1_000_000.0 / fps)) as i64
        } else {
            0
        };
        pb.keyframes.clear();
        pb.mode = Mode::Raw { nals, fps };
        let dur = slice_count as f64 / fps;
        shared.lock().unwrap().duration_secs = dur;
    }
}

/// HLS(M3U8) 远程点播加载（仅 `sys-hls`）：在工作线程内同步完成「取播放列表 → 逐分片取流 →
/// 一次性 TS 解封装」，落入 `Mode::Hls`。**VOD 一次性预取**（需 #EXT-X-ENDLIST）；直播、https、
/// 加密分片一律诚实报错降级。任一步失败即置 `shared.error` 并返回（上层黑底显示错误文字）。
#[cfg(feature = "sys-hls")]
fn load_hls(pb: &mut Playback, url: &str, shared: &Arc<Mutex<VideoShared>>) {
    use crate::component::widget::{hls_http, hls_playlist, ts_demux};
    let fail = |msg: String| {
        let mut s = shared.lock().unwrap();
        s.ready = false;
        s.error = Some(msg);
    };
    {
        let mut s = shared.lock().unwrap();
        s.ready = false;
        s.error = None;
        s.ended = false;
        s.position_secs = 0.0;
        s.duration_secs = 0.0;
    }
    pb.decoder = Some(Decoder::new());
    reset_stream(pb);
    pb.keyframes.clear();

    // 1) 取并解析最外层 playlist。
    let bytes = match hls_http::http_get(url) {
        Ok(b) => b,
        Err(e) => return fail(format!("HLS 取列表失败: {e}")),
    };
    let text = String::from_utf8_lossy(&bytes).to_string();
    let playlist = match hls_playlist::parse(&text, url) {
        Ok(p) => p,
        Err(e) => return fail(format!("m3u8 解析失败: {e}")),
    };

    // 2) 归一为媒体列表：master → 取最高带宽变体再 fetch+parse 一层。
    let (segments, is_vod) = match playlist {
        hls_playlist::Playlist::Media { segments, is_vod, .. } => (segments, is_vod),
        hls_playlist::Playlist::Master(variants) => {
            let (_, media_url) = variants.into_iter().next().unwrap();
            let mb = match hls_http::http_get(&media_url) {
                Ok(b) => b,
                Err(e) => return fail(format!("HLS 取变体列表失败: {e}")),
            };
            let mtext = String::from_utf8_lossy(&mb).to_string();
            match hls_playlist::parse(&mtext, &media_url) {
                Ok(hls_playlist::Playlist::Media { segments, is_vod, .. }) => (segments, is_vod),
                Ok(hls_playlist::Playlist::Master(_)) => {
                    return fail("不支持嵌套主播放列表".to_string())
                }
                Err(e) => return fail(format!("m3u8 变体解析失败: {e}")),
            }
        }
    };
    if !is_vod {
        return fail("暂不支持直播流（无 #EXT-X-ENDLIST）".to_string());
    }
    if segments.is_empty() {
        return fail("HLS 媒体列表无分片".to_string());
    }

    // 3) 逐分片取流，拼接为单一连续 TS 缓冲（188B 定长包直接相连即为合法 TS）。
    let mut ts: Vec<u8> = Vec::new();
    for seg in &segments {
        match hls_http::http_get(seg) {
            Ok(b) => ts.extend_from_slice(&b),
            Err(e) => return fail(format!("HLS 分片取流失败({seg}): {e}")),
        }
    }

    // 4) 一次性解封装：单一 PTS 归一器跨段给出单调递增时间线。
    let track = match ts_demux::demux_ts(&ts) {
        Ok(t) => t,
        Err(e) => return fail(format!("MPEG-TS 解封装失败: {e}")),
    };
    let ts_demux::TsTrack { video, audio_adts } = track;

    let has_audio = !audio_adts.is_empty();
    pb.load_data = Some(Arc::new(audio_adts));
    pb.timescale = 1000; // TS pts 归一后为毫秒
    pb.base_pts = video.iter().map(|a| a.pts_ms).min().unwrap_or(0);
    pb.end_pts = video.iter().map(|a| a.pts_ms).max().unwrap_or(0);
    pb.keyframes = video.iter().enumerate().filter(|(_, a)| a.is_key).map(|(i, _)| i).collect();
    let samples: Vec<(i64, Vec<u8>)> = video.into_iter().map(|a| (a.pts_ms, a.annexb)).collect();
    pb.mode = Mode::Hls { samples, has_audio };
    let dur = pb.duration_secs();
    shared.lock().unwrap().duration_secs = dur;
}

/// 解析 avcC(AVCDecoderConfigurationRecord, ISO 14496-15) 盒 payload：
/// 返回 (NAL 长度前缀字节数, 由内嵌 SPS/PPS 拼成的 Annex-B 参数集流)；结构非法返回 None。
/// rusty_h264 facade 不含 nal 解析器，故此处自写(仅取长度前缀与参数集)。
fn parse_avc_config(avcc: &[u8]) -> Option<(usize, Vec<u8>)> {
    // 布局：[0]version [1]profile [2]compat [3]level
    //       [4]=11111100|lengthSizeMinusOne  [5]=11100000|numSPS
    //       每 SPS: u16BE 长度 + NAL(含 1 字节头)；随后 1 字节 numPPS，每 PPS 同结构。
    if avcc.len() < 8 {
        return None;
    }
    let length_size = (avcc[4] & 0x03) as usize + 1;
    let num_sps = (avcc[5] & 0x1F) as usize;
    let mut pos = 6usize;
    let mut out = Vec::new();
    for _ in 0..num_sps {
        let lb = avcc.get(pos..pos + 2)?;
        let len = u16::from_be_bytes([lb[0], lb[1]]) as usize;
        pos += 2;
        let nal = avcc.get(pos..pos + len)?;
        out.extend_from_slice(&[0, 0, 0, 1]);
        out.extend_from_slice(nal);
        pos += len;
    }
    let num_pps = *avcc.get(pos)? as usize;
    pos += 1;
    for _ in 0..num_pps {
        let lb = avcc.get(pos..pos + 2)?;
        let len = u16::from_be_bytes([lb[0], lb[1]]) as usize;
        pos += 2;
        let nal = avcc.get(pos..pos + len)?;
        out.extend_from_slice(&[0, 0, 0, 1]);
        out.extend_from_slice(nal);
        pos += len;
    }
    Some((length_size, out))
}

/// 把一个 AVCC(长度前缀)sample 转成带 4 字节起始码的 Annex-B 访问单元，供 `Decoder::decode` 解码。
fn avcc_to_annexb(sample: &[u8], length_size: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(sample.len() + 8);
    let mut pos = 0usize;
    while pos + length_size <= sample.len() {
        let mut len = 0usize;
        for k in 0..length_size {
            len = (len << 8) | sample[pos + k] as usize;
        }
        pos += length_size;
        let end = pos + len;
        if end > sample.len() {
            break;
        }
        out.extend_from_slice(&[0, 0, 0, 1]);
        out.extend_from_slice(&sample[pos..end]);
        pos = end;
    }
    out
}

/// 把一段裸 Annex-B 流按起始码(`00 00 01`，容 4 字节码前导 0)切为逐个 NAL，
/// 各重建 4 字节起始码；`is_slice` = NAL 头 `nal_unit_type`(低 5 位) 属 1..=5(VCL 切片)。
fn split_annexb(data: &[u8]) -> Vec<RawNal> {
    // 收集每个 `00 00 01` 三元组首字节位置(4 字节码的前导 0 落在其前一字节)
    let mut sc: Vec<usize> = Vec::new();
    let mut i = 0usize;
    while i + 2 < data.len() {
        if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1 {
            sc.push(i);
            i += 3;
        } else {
            i += 1;
        }
    }
    let mut nals = Vec::with_capacity(sc.len());
    for (idx, &s) in sc.iter().enumerate() {
        let content_start = s + 3;
        let mut content_end = if idx + 1 < sc.len() { sc[idx + 1] } else { data.len() };
        // 裁掉属于下一(可能 4 字节)起始码的前导 0
        while content_end > content_start && data[content_end - 1] == 0 {
            content_end -= 1;
        }
        if content_end <= content_start {
            continue;
        }
        let nal = &data[content_start..content_end];
        let is_slice = (1..=5).contains(&(nal[0] & 0x1F));
        let mut au = Vec::with_capacity(nal.len() + 4);
        au.extend_from_slice(&[0, 0, 0, 1]);
        au.extend_from_slice(nal);
        nals.push(RawNal { au, is_slice });
    }
    nals
}

fn reset_stream(pb: &mut Playback) {
    pb.feed_idx = 0;
    pb.pending_pts.clear();
    pb.reorder.clear();
    pb.emitted = 0;
    pb.finished = false;
}

/// 尝试用 rodio 解码并 append 该文件音轨到 Player
fn attach_audio(pb: &mut Playback) {
    let has_audio = match &pb.mode {
        Mode::Mp4 { has_audio, .. } => *has_audio,
        Mode::Flv { has_audio, .. } => *has_audio,
        #[cfg(feature = "sys-hls")]
        Mode::Hls { has_audio, .. } => *has_audio,
        _ => false,
    };
    let Some(player) = pb.player.clone() else { return };
    player.set_volume(pb.volume);
    if !has_audio {
        pb.audio_attached = false;
        return;
    }
    let Some(data) = pb.load_data.clone() else { return };
    match AudioDecoder::new((*data).clone()) {
        Ok(dec) => {
            player.append(dec);
            player.play();
            pb.audio_attached = true;
        }
        Err(e) => {
            tracing::debug!("Video: 音轨解码失败(仅播放画面): {e}");
            pb.audio_attached = false;
        }
    }
}

fn seek_to(pb: &mut Playback, secs: f64) {
    let dur = pb.duration_secs();
    let secs = secs.clamp(0.0, dur.max(0.0));
    pb.seek_offset_secs = secs;
    pb.last_present_secs = secs;
    pb.play_instant = Instant::now();

    // 阶段一：不可变借用 mode，取出所需副本
    enum SeekPlan {
        Mp4 { start: usize, avcc: Vec<u8> },
        Flv { start: usize, avcc: Vec<u8> },
        Raw,
        Vp9,
        Mjpeg,
        #[cfg(feature = "sys-hls")]
        Hls { start: usize },
        None,
    }
    let plan = match &pb.mode {
        Mode::Mp4 { samples, avcc, .. } => {
            let target_pts = pb.base_pts + (secs * pb.timescale as f64) as i64;
            let mut start = 0usize;
            for &kf in &pb.keyframes {
                if samples[kf].pts <= target_pts {
                    start = kf;
                } else {
                    break;
                }
            }
            SeekPlan::Mp4 { start, avcc: avcc.clone() }
        }
        Mode::Flv { samples, avcc, .. } => {
            let target_pts = pb.base_pts + (secs * pb.timescale as f64) as i64;
            let mut start = 0usize;
            for &kf in &pb.keyframes {
                if samples[kf].pts <= target_pts {
                    start = kf;
                } else {
                    break;
                }
            }
            SeekPlan::Flv { start, avcc: avcc.clone() }
        }
        Mode::Raw { .. } => SeekPlan::Raw,
        Mode::Vp9 { .. } => SeekPlan::Vp9,
        Mode::Mjpeg { .. } => SeekPlan::Mjpeg,
        #[cfg(feature = "sys-hls")]
        Mode::Hls { samples, .. } => {
            let target_pts = pb.base_pts + (secs * pb.timescale as f64) as i64;
            let mut start = 0usize;
            for &kf in &pb.keyframes {
                if samples[kf].0 <= target_pts {
                    start = kf;
                } else {
                    break;
                }
            }
            SeekPlan::Hls { start }
        }
        Mode::Empty => SeekPlan::None,
    };

    // 阶段二：变更
    match plan {
        SeekPlan::Mp4 { start, avcc } | SeekPlan::Flv { start, avcc } => {
            let mut dec = Decoder::new();
            if let Some((_, sps_pps)) = parse_avc_config(&avcc) {
                let _ = dec.decode(&sps_pps);
            }
            pb.decoder = Some(dec);
            reset_stream(pb);
            pb.feed_idx = start;
        }
        SeekPlan::Raw => {
            pb.decoder = Some(Decoder::new());
            reset_stream(pb);
            // 裸流难随机定位：从头重解，丢弃目标时间之前的帧
            discard_before(pb, secs);
        }
        // VP9 帧间依赖、无随机定位（demux 不辨关键帧）：同 Raw，重建解码器从头重解丢弃。
        SeekPlan::Vp9 => {
            pb.vp9_decoder = Some(Vp9Decoder::new());
            reset_stream(pb);
            discard_before(pb, secs);
        }
        // MJPEG 无状态、逐帧自包含：从头重解丢弃目标时间前的帧（feed_idx 由 reset_stream 归零）。
        SeekPlan::Mjpeg => {
            reset_stream(pb);
            discard_before(pb, secs);
        }
        // HLS：Annex-B 且 in-band SPS/PPS（每个 IDR AU 自带参数集），故 seek 到关键帧只需
        // 重建解码器、定位 feed_idx 到最近关键帧，无需预喂 avcc。
        #[cfg(feature = "sys-hls")]
        SeekPlan::Hls { start } => {
            pb.decoder = Some(Decoder::new());
            reset_stream(pb);
            pb.feed_idx = start;
        }
        SeekPlan::None => {}
    }

    if let Some(p) = &pb.player {
        let _ = p.try_seek(Duration::from_secs_f64(secs));
        if pb.audio_attached {
            p.play();
        }
    }
}

/// 从头重解并丢弃 pts 早于 `secs` 的帧（裸流/VP9/MJPEG 无随机定位能力时的 seek 回退）。
/// 依赖 `feed_one` 持续产出、`reorder` 按 pts 升序：front 达 `secs` 即停。
fn discard_before(pb: &mut Playback, secs: f64) {
    let mut guard = 0usize;
    while !pb.finished && guard < 200_000 {
        feed_one(pb);
        guard += 1;
        while let Some(&(p, _)) = pb.reorder.front() {
            if ((p - pb.base_pts) as f64 / pb.timescale as f64) < secs {
                pb.reorder.pop_front();
            } else {
                break;
            }
        }
        if pb
            .reorder
            .front()
            .map(|(p, _)| (*p - pb.base_pts) as f64 / pb.timescale as f64 >= secs)
            .unwrap_or(false)
        {
            break;
        }
    }
}

fn advance(pb: &mut Playback, shared: &Arc<Mutex<VideoShared>>) {
    let look_ahead = 6usize;
    let mut spins = 0;
    while pb.reorder.len() < look_ahead && !pb.finished && spins < 512 {
        if !feed_one(pb) {
            break;
        }
        spins += 1;
    }

    let clk = pb.clock_secs();
    // 逐出所有到期帧，但只对最后一帧做 YUV→RGBA 转换与呈现：落后于时钟（解码跟不上
    // 实时）时，中间到期帧本就不会被 UI 渲染线程看到，跳过其昂贵的逐像素色彩转换可显著
    // 降低 CPU 占用、缓解卡顿。呈现位置仍取最后到期帧的时间戳，进度/事件语义不变。
    let mut due: Option<(f64, Decoded)> = None;
    while let Some(&(pts, _)) = pb.reorder.front() {
        let t = (pts - pb.base_pts) as f64 / pb.timescale as f64;
        if t <= clk || (pb.finished && pb.reorder.len() <= 1) {
            let (_, frame) = pb.reorder.pop_front().unwrap();
            due = Some((t, frame));
        } else {
            break;
        }
    }
    let presented = due.is_some();
    if let Some((t, frame)) = &due {
        present_frame(shared, frame);
        pb.last_present_secs = t.max(0.0);
    }
    if presented {
        let mut s = shared.lock().unwrap();
        s.position_secs = pb.last_present_secs;
        s.ready = true;
        s.ended = false;
    }

    if pb.finished && pb.reorder.is_empty() {
        if pb.r#loop {
            restart(pb);
        } else {
            pb.playing = false;
            if let Some(p) = &pb.player {
                p.pause();
            }
            let mut s = shared.lock().unwrap();
            s.playing = false;
            s.ended = true;
            s.position_secs = pb.duration_secs();
        }
    }
}

fn restart(pb: &mut Playback) {
    pb.seek_offset_secs = 0.0;
    pb.last_present_secs = 0.0;
    pb.play_instant = Instant::now();
    reset_stream(pb);
    // VP9：重建解码器后从头重播（无音轨），VP9 帧间依赖需重解。
    if matches!(pb.mode, Mode::Vp9 { .. }) {
        pb.vp9_decoder = Some(Vp9Decoder::new());
        if let Some(p) = &pb.player {
            let _ = p.try_seek(Duration::ZERO);
        }
        return;
    }
    // MJPEG：无状态逐帧解码，reset_stream 已把 feed_idx 归零，从头重播即可（无解码器状态需重建）。
    if matches!(pb.mode, Mode::Mjpeg { .. }) {
        return;
    }
    // 重建解码器并预喂参数集
    let avcc = match &pb.mode {
        Mode::Mp4 { avcc, .. } => Some(avcc.clone()),
        Mode::Flv { avcc, .. } => Some(avcc.clone()),
        _ => None,
    };
    let mut dec = Decoder::new();
    if let Some(bytes) = &avcc {
        if let Some((_, sps_pps)) = parse_avc_config(bytes) {
            let _ = dec.decode(&sps_pps);
        }
    }
    pb.decoder = Some(dec);
    if let Some(p) = &pb.player {
        let _ = p.try_seek(Duration::ZERO);
    }
    pb.audio_attached = false;
    attach_audio(pb);
}

/// 向重排缓冲插入帧，保持按 pts 升序（接受局部可变借用，避免整 &mut pb 与 mode 借用冲突）
fn insert_reorder(
    reorder: &mut VecDeque<(i64, Decoded)>,
    end_pts: &mut i64,
    pts: i64,
    frame: Decoded,
) {
    let pos = reorder.iter().position(|(p, _)| *p > pts).unwrap_or(reorder.len());
    reorder.insert(pos, (pts, frame));
    if pts > *end_pts {
        *end_pts = pts;
    }
}

/// MJPEG 单帧解码（常驻，不依赖 oximedia）：输入一帧完整 JPEG 字节，用 `rusty_jpeg` 无状态
/// 解码为 interleaved RGB（恒 3 字节/像素，内部已做 chroma 上采样 + 色彩转换），展开为 RGBA
/// (alpha=255)，返回 (width, height, RGBA)。灰度(1)/RGB(A)(3/4) 长度皆兜底；坏帧返回 None 跳过。
fn decode_mjpeg_rgba(payload: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = rusty_jpeg::Decoder::new(payload);
    // MJPEG 逐帧为小图：关闭 >128×128 时按行派发 worker 线程 mpsc 的并发开销（无状态单帧反得不偿失）。
    dec.set_single_threaded(true);
    let rgb = dec.decode().ok()?;
    let info = dec.info()?;
    let (w, h) = (info.width as u32, info.height as u32);
    let npix = (w as usize) * (h as usize);
    if npix == 0 {
        return None;
    }
    let rgba = match rgb.len() {
        // 常态：interleaved RGB → 补 alpha。`rusty_jpeg::Decoder::decode` 恒返回此形态（含灰度已复制为 RGB）。
        n if n == npix * 3 => {
            let mut buf = Vec::with_capacity(npix * 4);
            for px in rgb.chunks_exact(3) {
                buf.extend_from_slice(&[px[0], px[1], px[2], 255]);
            }
            buf
        }
        // 已是 RGBA（4 通道分量）：直接采用。
        n if n == npix * 4 => rgb,
        // 灰度（1 通道/像素）：复制到 RGB。
        n if n == npix => {
            let mut buf = Vec::with_capacity(npix * 4);
            for &g in rgb.iter() {
                buf.extend_from_slice(&[g, g, g, 255]);
            }
            buf
        }
        _ => return None,
    };
    Some((w, h, rgba))
}

/// 喂入下一个解码单元；返回是否仍有数据（false 表示已 finished/flush）
fn feed_one(pb: &mut Playback) -> bool {
    if pb.decoder.is_none() {
        pb.decoder = Some(Decoder::new());
    }

    // 只不可变借用 pb.mode；其余字段(disjoint)直接可变访问
    match &pb.mode {
        Mode::Mp4 { data, samples, length_size, .. } => {
            if pb.feed_idx >= samples.len() {
                // rusty_h264 按解码序每 AU 同步出帧(1:1、无内部输出延迟)，故无需 flush 尾帧
                pb.finished = true;
                return false;
            }
            let sample = samples[pb.feed_idx];
            pb.feed_idx += 1;
            let ls = *length_size;
            let start = sample.offset as usize;
            let end = start + sample.size as usize;
            if end > data.len() {
                return true;
            }
            let au = avcc_to_annexb(&data[start..end], ls);
            pb.pending_pts.push_back(sample.pts);
            if let Some(dec) = &mut pb.decoder {
                if let Ok(Some(frame)) = dec.decode(&au) {
                    if let Some(pts) = pb.pending_pts.pop_front() {
                        insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, Decoded::H264(Arc::new(frame)));
                    }
                }
            }
            true
        }
        Mode::Flv { samples, length_size, .. } => {
            if pb.feed_idx >= samples.len() {
                // rusty_h264 按解码序每 AU 同步出帧(1:1、无内部输出延迟)，无需 flush 尾帧
                pb.finished = true;
                return false;
            }
            let ls = *length_size;
            let pts = samples[pb.feed_idx].pts;
            // FLV 的 AVC NALU 载荷即 AVCC(4 字节大端长度前缀)，与 MP4 sample 同构。
            let au = avcc_to_annexb(&samples[pb.feed_idx].data, ls);
            pb.feed_idx += 1;
            pb.pending_pts.push_back(pts);
            if let Some(dec) = &mut pb.decoder {
                if let Ok(Some(frame)) = dec.decode(&au) {
                    if let Some(pts) = pb.pending_pts.pop_front() {
                        insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, Decoded::H264(Arc::new(frame)));
                    }
                }
            }
            true
        }
        Mode::Raw { nals, fps } => {
            let fps = *fps;
            if pb.feed_idx >= nals.len() {
                pb.finished = true;
                return false;
            }
            let idx = pb.feed_idx;
            pb.feed_idx += 1;
            let nal = &nals[idx];
            let slice = nal.is_slice;
            let au = nal.au.clone();
            if slice {
                let pts = (pb.emitted as f64 * (1_000_000.0 / fps)) as i64;
                if let Some(dec) = &mut pb.decoder {
                    if let Ok(Some(frame)) = dec.decode(&au) {
                        pb.emitted += 1;
                        insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, Decoded::H264(Arc::new(frame)));
                    }
                }
            } else if let Some(dec) = &mut pb.decoder {
                let _ = dec.decode(&au);
            }
            true
        }
        // VP9：有状态 rusty_vp9 解码，push 一帧块后抽取可用帧；末尾 flush 排空内部延迟帧。
        Mode::Vp9 { blocks } => {
            if pb.feed_idx >= blocks.len() {
                if let Some(dec) = &mut pb.vp9_decoder {
                    dec.flush();
                    drain_vp9(dec, &mut pb.reorder, &mut pb.end_pts);
                }
                pb.finished = true;
                return false;
            }
            let (pts, payload) = &blocks[pb.feed_idx];
            let pts = *pts;
            pb.feed_idx += 1;
            if let Some(dec) = &mut pb.vp9_decoder {
                // WebM 中 VP9 块直接以 uncompressed header 起始（无额外 tag 字节），直传完整 payload。
                let _ = dec.push(payload, Some(pts));
                drain_vp9(dec, &mut pb.reorder, &mut pb.end_pts);
            }
            true
        }
        // MJPEG：无状态逐帧解码（rusty_jpeg），解出即 RGBA；无解码器内部延迟，故无需 flush。
        Mode::Mjpeg { frames } => {
            if pb.feed_idx >= frames.len() {
                pb.finished = true;
                return false;
            }
            let idx = pb.feed_idx;
            let (pts, payload) = &frames[idx];
            let pts = *pts;
            // 先拿到拥有所有权的解码结果（payload 借用于 pb.mode，此处后即结束），再变更 feed_idx/reorder。
            let decoded = decode_mjpeg_rgba(payload);
            pb.feed_idx += 1;
            if let Some((w, h, rgba)) = decoded {
                insert_reorder(
                    &mut pb.reorder,
                    &mut pb.end_pts,
                    pts,
                    Decoded::Jpeg(Arc::new(rgba), w, h),
                );
            }
            true
        }
        // HLS：视频 sample 已是完整 Annex-B AU（含 in-band SPS/PPS），直喂 rusty_h264（等价 Mp4 出帧、无 avcc 预喂）。
        #[cfg(feature = "sys-hls")]
        Mode::Hls { samples, .. } => {
            if pb.feed_idx >= samples.len() {
                // rusty_h264 按解码序每 AU 同步出帧(1:1、无内部输出延迟)，无需 flush 尾帧
                pb.finished = true;
                return false;
            }
            let pts = samples[pb.feed_idx].0;
            let au = samples[pb.feed_idx].1.clone();
            pb.feed_idx += 1;
            pb.pending_pts.push_back(pts);
            if let Some(dec) = &mut pb.decoder {
                if let Ok(Some(frame)) = dec.decode(&au) {
                    if let Some(pts) = pb.pending_pts.pop_front() {
                        insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, Decoded::H264(Arc::new(frame)));
                    }
                }
            }
            true
        }
        Mode::Empty => false,
    }
}

fn present_frame(shared: &Arc<Mutex<VideoShared>>, decoded: &Decoded) {
    // 各解码臂统一产出 (width, height, RGBA: Arc<Vec<u8>>)；Jpeg 臂在解码阶段已转好，此处仅 Arc 克隆零转色。
    let (width, height, rgba) = match decoded {
        Decoded::H264(frame) => {
            let w = frame.width as usize;
            let h = frame.height as usize;
            if w == 0 || h == 0 {
                return;
            }
            (w as u32, h as u32, Arc::new(yuv420_to_rgba(frame)))
        }
        Decoded::Vp9(frame) => {
            let w = frame.width as usize;
            let h = frame.height as usize;
            if w == 0 || h == 0 {
                return;
            }
            match vp9_frame_to_rgba(frame) {
                Some(px) => (w as u32, h as u32, Arc::new(px)),
                None => return,
            }
        }
        // MJPEG：解码阶段已交 RGBA，呈现时零色彩转换。
        Decoded::Jpeg(px, w, h) => (*w, *h, Arc::clone(px)),
    };
    let mut s = shared.lock().unwrap();
    s.frame_seq += 1;
    s.frame = Some(VideoFrame { rgba, width, height });
}

/// YUV420(BT.601 limited range) → RGBA8888
fn yuv420_to_rgba(frame: &YuvFrame) -> Vec<u8> {
    let w = frame.width as usize;
    let h = frame.height as usize;
    let cw = (w / 2).max(1);
    let ch = (h / 2).max(1);
    let y = &frame.y;
    let u = &frame.u;
    let v = &frame.v;
    let mut out = vec![0u8; w * h * 4];

    for j in 0..h {
        let yrow = j * w;
        let cy = (j / 2).min(ch - 1);
        for i in 0..w {
            let cx = (i / 2).min(cw - 1);
            let cidx = cy * cw + cx;
            let yy = (y[yrow + i] as i32).saturating_sub(16);
            let uu = u.get(cidx).copied().unwrap_or(128) as i32 - 128;
            let vv = v.get(cidx).copied().unwrap_or(128) as i32 - 128;
            // BT.601 定点近似：1.164/1.596/0.813/0.391/2.018 各 ×256
            let c = 298 * yy;
            let r = (c + 409 * vv) >> 8;
            let g = (c - 100 * uu - 208 * vv) >> 8;
            let b = (c + 516 * uu) >> 8;
            let o = (yrow + i) * 4;
            out[o] = clamp255(r);
            out[o + 1] = clamp255(g);
            out[o + 2] = clamp255(b);
            out[o + 3] = 255;
        }
    }
    out
}

#[inline]
fn clamp255(x: i32) -> u8 {
    if x <= 0 {
        0
    } else if x >= 255 {
        255
    } else {
        x as u8
    }
}

// ===================== rusty_vp9 纯 Rust VP9 解码路径（常驻）=====================

/// 抽出 VP9 解码器当前可用帧，按帧自带 PTS 插入重排缓冲。
/// rusty_vp9 `next_frame`：`Again`=需更多输入、`Eof`=已排空，二者皆结束本次抽取（用 `_` break）。
fn drain_vp9(dec: &mut Vp9Decoder, reorder: &mut VecDeque<(i64, Decoded)>, end_pts: &mut i64) {
    loop {
        match dec.next_frame() {
            Ok(frame) => {
                let pts = frame.pts.unwrap_or(0);
                insert_reorder(reorder, end_pts, pts, Decoded::Vp9(Arc::new(frame)));
            }
            Err(_) => break,
        }
    }
}

/// VP9 解码帧 → RGBA8888。仅支持 8-bit 平面 YUV（VP9 常态）；10/12-bit 或异常返回 None。
/// 色度按 subsampling_x/y 定位（4:2:0/4:2:2/4:4:4 通吃）。色彩：VP9 limited-range BT.709
/// （与 M0 已验证的 VP9 MAD 0-2 公式一致：yy=((Y-16)*298>>8)-128 等，最终 +128 回 0-255）。
fn vp9_frame_to_rgba(f: &DecodedFrame) -> Option<Vec<u8>> {
    if f.bit_depth != 8 || f.planes.len() < 3 || f.strides.len() < 3 {
        return None;
    }
    let (w, h) = (f.width as usize, f.height as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let ssx = 1usize << f.subsampling_x;
    let ssy = 1usize << f.subsampling_y;
    let (y, u, v) = (&f.planes[0], &f.planes[1], &f.planes[2]);
    let (ys, us, vs) = (f.strides[0], f.strides[1], f.strides[2]);
    let mut out = vec![0u8; w * h * 4];
    for py in 0..h {
        for px in 0..w {
            let cx = px / ssx;
            let cy = py / ssy;
            let yy = (((y.get(py * ys + px).copied().unwrap_or(16)) as i32 - 16) * 298 >> 8) - 128;
            let uu = ((u.get(cy * us + cx).copied().unwrap_or(128)) as i32 - 128) * 291 >> 8;
            let vv = ((v.get(cy * vs + cx).copied().unwrap_or(128)) as i32 - 128) * 291 >> 8;
            let r = 128 + yy + ((vv * 403) >> 8);
            let g = 128 + yy - ((uu * 48 + vv * 120) >> 8);
            let b = 128 + yy + ((uu * 475) >> 8);
            let i = (py * w + px) * 4;
            out[i] = clamp255(r);
            out[i + 1] = clamp255(g);
            out[i + 2] = clamp255(b);
            out[i + 3] = 255;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// VP9 引擎路径 headless dump（常驻 rusty_vp9，同 dump_mjpeg 惯例，`#[ignore]`）。
    /// 前置：`huiyu-gui-example/assets/video/oceans.mp4` → ffmpeg 转 `target/oxi_dump/oceans_vp9.webm`。
    /// 运行：cargo test -p huiyu-gui-core dump_vp9 -- --nocapture --ignored
    #[test]
    #[ignore]
    fn dump_vp9() {
        use crate::component::widget::mkv_demux;
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ws = manifest.parent().unwrap();
        let input = ws.join("target/oxi_dump/oceans_vp9.webm");
        let out_dir = ws.join("target/oxi_dump");
        let data = std::fs::read(&input).expect("read oceans_vp9.webm (先跑 ffmpeg 转 VP9)");

        let tr = mkv_demux::demux_vp9(&data).expect("mkv_demux::demux_vp9");
        println!("vp9 track: timescale={} blocks={}", tr.timescale, tr.frames.len());

        let mut dec = Vp9Decoder::new();
        let mut reorder: VecDeque<(i64, Decoded)> = VecDeque::new();
        let mut end_pts = i64::MIN;
        for (pts, payload) in &tr.frames {
            let _ = dec.push(payload, Some(*pts));
            drain_vp9(&mut dec, &mut reorder, &mut end_pts);
        }
        dec.flush();
        drain_vp9(&mut dec, &mut reorder, &mut end_pts);
        let frames: Vec<(i64, Decoded)> = reorder.into_iter().collect();
        println!("decoded frames={}", frames.len());

        for (i, (pts, decoded)) in frames.iter().enumerate() {
            // 首/尾几帧为淡入/淡出黑场，额外 dump 中间帧以校验色彩转换链路。
            if i < 3 || i == frames.len() / 2 || i == frames.len() - 1 {
                if let Decoded::Vp9(f) = decoded {
                    if let Some(rgba) = vp9_frame_to_rgba(f) {
                        let path = out_dir.join(format!("engine_f{i:03}_pts{pts}.png"));
                        if let Some(im) = image::RgbaImage::from_raw(f.width, f.height, rgba) {
                            im.save(&path).unwrap();
                            println!("dumped {} {}x{}", path.display(), f.width, f.height);
                        }
                    }
                }
            }
        }
        assert!(!frames.is_empty(), "VP9 应经 rusty_vp9 至少解出一帧");
    }

    /// MJPEG 引擎路径 headless dump（`#[ignore]`）：验证自写 `mkv_demux` 抽取 V_MJPEG 轨
    /// + `rusty_jpeg` 逐帧无状态解码出帧链路（**已解绑 oximedia**，默认无 feature 构建即可出帧）。
    /// 前置：`huiyu-gui-example/assets/video/oceans.mp4` → ffmpeg 转 `target/oxi_dump/oceans_mjpeg.mkv`（单 MJPEG 视频轨）。
    /// 运行：cargo test -p huiyu-gui-core dump_mjpeg -- --nocapture --ignored
    #[test]
    #[ignore]
    fn dump_mjpeg() {
        use crate::component::widget::mkv_demux;
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ws = manifest.parent().unwrap();
        let input = ws.join("target/oxi_dump/oceans_mjpeg.mkv");
        let out_dir = ws.join("target/oxi_dump");
        let data = std::fs::read(&input).expect("read oceans_mjpeg.mkv (先跑 ffmpeg 转 MJPEG)");

        let tr = mkv_demux::demux_mjpeg(&data).expect("mkv_demux::demux_mjpeg");
        println!(
            "mjpeg track: {}x{} timescale={} frames={}",
            tr.width, tr.height, tr.timescale, tr.frames.len()
        );
        // rusty_jpeg 逐帧无状态解码（与 feed_one 的 Mode::Mjpeg 同路），统计出帧数 + dump 若干 PNG。
        let mut decoded = 0usize;
        for (i, (pts, payload)) in tr.frames.iter().enumerate() {
            if let Some((w, h, rgba)) = decode_mjpeg_rgba(payload) {
                decoded += 1;
                // 首/尾几帧为淡入/淡出黑场，额外 dump 中间帧以校验色彩转换链路。
                if i < 3 || i == tr.frames.len() / 2 || i == tr.frames.len() - 1 {
                    let path = out_dir.join(format!("mjpeg_f{i:03}_pts{pts}.png"));
                    if let Some(im) = image::RgbaImage::from_raw(w, h, rgba) {
                        im.save(&path).unwrap();
                        println!("dumped {} {}x{}", path.display(), w, h);
                    }
                }
            }
        }
        println!("decoded frames={decoded}");
        assert!(decoded > 0, "MJPEG 应经 rusty_jpeg 至少解出一帧");
    }

    /// 诊断用：解封装 + 解码 huiyu-gui-example/assets/video/oceans.mp4，把若干帧转 RGBA 存为 PNG，
    /// 用于隔离「花屏」究竟来自 rusty_h264 解码 / 我们的取帧-转换链路 / 还是渲染层。
    /// 运行：cargo test -p huiyu-gui-core dump_oceans -- --nocapture
    #[test]
    #[ignore]
    fn dump_oceans_frames() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ws = manifest.parent().unwrap();
        let input = ws.join("huiyu-gui-example/assets/video/oceans.mp4");
        let out_dir = ws.join("target/video_dump");
        std::fs::create_dir_all(&out_dir).unwrap();

        let data = std::fs::read(&input).expect("read oceans.mp4");
        let track = mp4_demux::demux(&data).expect("demux");
        let (ls, sps_pps) = parse_avc_config(&track.avcc).expect("avcC");
        println!(
            "samples={} timescale={} length_size={} has_audio={}",
            track.samples.len(),
            track.timescale,
            ls,
            track.has_audio
        );

        let mut dec = Decoder::new();
        let _ = dec.decode(&sps_pps);

        // 复刻 feed_one 的取帧逻辑（每 sample 造 Annex-B AU，pending_pts FIFO 对帧）
        let mut pending: VecDeque<i64> = VecDeque::new();
        let mut frames: Vec<(i64, YuvFrame)> = Vec::new();
        for s in &track.samples {
            let start = s.offset as usize;
            let end = start + s.size as usize;
            if end > data.len() {
                println!("WARN sample out of range: {}..{} > {}", start, end, data.len());
                continue;
            }
            let au = avcc_to_annexb(&data[start..end], ls);
            pending.push_back(s.pts);
            match dec.decode(&au) {
                Ok(Some(f)) => {
                    if let Some(pts) = pending.pop_front() {
                        frames.push((pts, f));
                    }
                }
                Ok(None) => {}
                Err(e) => println!("decode error @pts={}: {:?}", s.pts, e),
            }
        }
        // rusty_h264 解码序 1:1 出帧、无内部缓冲，无需 flush
        frames.sort_by_key(|(p, _)| *p);
        println!("decoded frames={}", frames.len());

        let want = [0usize, 1, 30, 60, 150];
        for &idx in &want {
            if idx >= frames.len() {
                continue;
            }
            let (pts, fr) = &frames[idx];
            let rgba = yuv420_to_rgba(fr);
            let expected = fr.width * fr.height * 4;
            let img = image::RgbaImage::from_raw(fr.width as u32, fr.height as u32, rgba.clone());
            let path = out_dir.join(format!("frame_{:04}.png", idx));
            match img {
                Some(im) => {
                    im.save(&path).unwrap();
                    println!(
                        "frame {} pts={} {}x{} rgba_len={} expect={} -> {}",
                        idx,
                        pts,
                        fr.width,
                        fr.height,
                        rgba.len(),
                        expected,
                        path.display()
                    );
                }
                None => println!(
                    "frame {} from_raw FAILED {}x{} len={} expect={}",
                    idx,
                    fr.width,
                    fr.height,
                    rgba.len(),
                    expected
                ),
            }
        }
    }

    /// 决定性对照实验：**完全绕过本项目集成层**（不经 mp4_demux 取样、不用 sample offset/size、
    /// 不维护 pending_pts FIFO），仅按 rusty_h264 官方示例的用法把一段**纯 Annex-B H.264  elementary 流**
    /// （由 ffmpeg `-bsf:v h264_mp4toannexb` 从 oceans.mp4 无损抽取）逐 NAL 喂给 Decoder，
    /// 按解码顺序收集输出帧并 dump PNG。
    ///
    /// 若同样出现 P 帧宏块花屏 → 铁证「花屏源自 rusty_h264 解码器本身」，我们的集成被排除；
    /// 若画面干净 → 说明问题在我们的 demux/取帧链路，需回查集成。
    ///
    /// 前置：先执行
    ///   ffmpeg -y -i huiyu-gui-example/assets/video/oceans.mp4 -c:v copy -bsf:v h264_mp4toannexb -an target/video_dump/oceans.h264
    /// 运行：cargo test -p huiyu-gui-core dump_annexb -- --nocapture --ignored
    #[test]
    #[ignore]
    fn dump_annexb_rustyh264() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ws = manifest.parent().unwrap();
        let input = ws.join("target/video_dump/oceans.h264");
        let out_dir = ws.join("target/video_dump");
        std::fs::create_dir_all(&out_dir).unwrap();

        let bs = std::fs::read(&input).expect("read oceans.h264 (先跑 ffmpeg 抽取 Annex-B)");
        let nals = split_annexb(&bs);
        println!("annexb nals={} bytes={}", nals.len(), bs.len());

        let mut dec = Decoder::new();
        let mut frames: Vec<YuvFrame> = Vec::new();
        let mut err = 0usize;
        for n in &nals {
            match dec.decode(&n.au) {
                Ok(Some(f)) => frames.push(f),
                Ok(None) => {}
                Err(e) => {
                    err += 1;
                    if err <= 5 {
                        println!("decode error: {:?}", e);
                    }
                }
            }
        }
        println!("decoded frames={} errors={}", frames.len(), err);
        for (i, fr) in frames.iter().take(3).enumerate().chain(frames.iter().enumerate().skip(58).take(4)) {
            println!("frame {}: {}x{} y_len={} expect={}", i, fr.width, fr.height, fr.y.len(), fr.width * fr.height);
        }

        for &idx in &[0usize, 1, 30, 60, 150] {
            if idx >= frames.len() {
                continue;
            }
            let fr = &frames[idx];
            let rgba = yuv420_to_rgba(fr);
            let path = out_dir.join(format!("annexb_frame_{:04}.png", idx));
            if let Some(im) = image::RgbaImage::from_raw(fr.width as u32, fr.height as u32, rgba) {
                im.save(&path).unwrap();
                println!("dumped {} ({}x{})", path.display(), fr.width, fr.height);
            }
        }
    }
}
