//! 视频播放引擎（纯 Rust）
//!
//! 组合 `mp4_demux`(解封装) + `rust_h264`(H.264 解码) + `rodio`(音频输出/时钟)，
//! 在一个独立的工作线程里按 PTS 节奏解码视频帧、转 RGBA、与音频时钟同步，
//! 通过共享状态把最新一帧交给 UI 渲染线程。不做任何控制条绘制，仅暴露帧/状态。
//!
//! 支持两种输入：
//! - 非分片 MP4(H.264/AVC，含 AAC 音轨)：从容器读取真实 PTS、关键帧表，音视频同步播放；
//! - 裸 H.264(Annex-B，`.h264`/`.264`/`.avc`)：无容器无音轨，按固定帧率播放。

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::common::time_compat::Instant;

use rust_h264::decoder::{Decoder, Frame};
use rust_h264::nal::{self, NalUnitType};

use crate::component::widget::audio_host::{AudioDecoder, AudioPlayer};
use crate::component::widget::mp4_demux::{self, Mp4Sample};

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
    /// 裸流
    Raw {
        nals: Vec<nal::NalUnit<'static>>,
        fps: f64,
    },
}

/// 工作线程私有状态
struct Playback {
    mode: Mode,
    decoder: Option<Decoder>,
    feed_idx: usize,
    pending_pts: VecDeque<i64>,
    reorder: VecDeque<(i64, Arc<Frame>)>,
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
        if let (Some(p), true) = (&self.player, self.audio_attached) {
            p.get_pos().as_secs_f64()
        } else if self.playing {
            self.seek_offset_secs + self.play_instant.elapsed().as_secs_f64()
        } else {
            self.seek_offset_secs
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

    let is_mp4 = data.len() > 12 && &data[4..8] == b"ftyp";
    if is_mp4 {
        match mp4_demux::demux(data) {
            Ok(track) => {
                let cfg = nal::parse_avcc_config(&track.avcc);
                match cfg {
                    Ok(avcc) => {
                        let length_size = avcc.length_size;
                        // 预喂参数集
                        if let Some(dec) = &mut pb.decoder {
                            for n in avcc.sps_nals.iter().chain(avcc.pps_nals.iter()) {
                                let _ = dec.decode_nal(n);
                            }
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
                    Err(e) => {
                        shared.lock().unwrap().error = Some(format!("avcC 解析失败: {e}"));
                    }
                }
            }
            Err(e) => {
                shared.lock().unwrap().error = Some(format!("MP4 解封装失败: {e}"));
            }
        }
    } else {
        let nals = to_static_nals(nal::parse_annex_b(data));
        let fps = if raw_fps > 0.0 { raw_fps } else { 25.0 };
        let slice_count = nals
            .iter()
            .filter(|n| is_slice_type(n.nal_unit_type))
            .count();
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

fn is_slice_type(t: NalUnitType) -> bool {
    matches!(
        t,
        NalUnitType::SliceIdr
            | NalUnitType::Slice
            | NalUnitType::SliceDataA
            | NalUnitType::SliceDataB
            | NalUnitType::SliceDataC
    )
}

fn to_static_nals<'a>(nals: Vec<nal::NalUnit<'a>>) -> Vec<nal::NalUnit<'static>> {
    nals.into_iter()
        .map(|n| nal::NalUnit {
            nal_ref_idc: n.nal_ref_idc,
            nal_unit_type: n.nal_unit_type,
            rbsp: std::borrow::Cow::Owned(n.rbsp.into_owned()),
        })
        .collect()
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
        Raw,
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
        Mode::Raw { .. } => SeekPlan::Raw,
        Mode::Empty => SeekPlan::None,
    };

    // 阶段二：变更
    match plan {
        SeekPlan::Mp4 { start, avcc } => {
            let mut dec = Decoder::new();
            if let Ok(cfg) = nal::parse_avcc_config(&avcc) {
                for n in cfg.sps_nals.iter().chain(cfg.pps_nals.iter()) {
                    let _ = dec.decode_nal(n);
                }
            }
            pb.decoder = Some(dec);
            reset_stream(pb);
            pb.feed_idx = start;
        }
        SeekPlan::Raw => {
            pb.decoder = Some(Decoder::new());
            reset_stream(pb);
            // 裸流难随机定位：从头重解，丢弃目标时间之前的帧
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
        SeekPlan::None => {}
    }

    if let Some(p) = &pb.player {
        let _ = p.try_seek(Duration::from_secs_f64(secs));
        if pb.audio_attached {
            p.play();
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
    let mut due: Option<(f64, Arc<Frame>)> = None;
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
    // 重建解码器并预喂
    let avcc = match &pb.mode {
        Mode::Mp4 { avcc, .. } => Some(avcc.clone()),
        _ => None,
    };
    let mut dec = Decoder::new();
    if let Some(bytes) = &avcc {
        if let Ok(cfg) = nal::parse_avcc_config(bytes) {
            for n in cfg.sps_nals.iter().chain(cfg.pps_nals.iter()) {
                let _ = dec.decode_nal(n);
            }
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
    reorder: &mut VecDeque<(i64, Arc<Frame>)>,
    end_pts: &mut i64,
    pts: i64,
    frame: Frame,
) {
    let frame = Arc::new(frame);
    let pos = reorder.iter().position(|(p, _)| *p > pts).unwrap_or(reorder.len());
    reorder.insert(pos, (pts, frame));
    if pts > *end_pts {
        *end_pts = pts;
    }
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
                if let Some(dec) = &mut pb.decoder {
                    if let Some(f) = dec.flush() {
                        if let Some(pts) = pb.pending_pts.pop_front() {
                            insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, f);
                        }
                    }
                }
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
            let nals = nal::parse_avcc(&data[start..end], ls);
            pb.pending_pts.push_back(sample.pts);
            if let Some(dec) = &mut pb.decoder {
                for n in &nals {
                    if let Ok(Some(frame)) = dec.decode_nal(n) {
                        if let Some(pts) = pb.pending_pts.pop_front() {
                            insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, frame);
                        }
                    }
                }
            }
            true
        }
        Mode::Raw { nals, fps } => {
            let fps = *fps;
            if pb.feed_idx >= nals.len() {
                if let Some(dec) = &mut pb.decoder {
                    if let Some(f) = dec.flush() {
                        let pts = (pb.emitted as f64 * (1_000_000.0 / fps)) as i64;
                        pb.emitted += 1;
                        insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, f);
                    }
                }
                pb.finished = true;
                return false;
            }
            let nal = &nals[pb.feed_idx];
            pb.feed_idx += 1;
            let slice = is_slice_type(nal.nal_unit_type);
            if slice {
                let pts = (pb.emitted as f64 * (1_000_000.0 / fps)) as i64;
                if let Some(dec) = &mut pb.decoder {
                    if let Ok(Some(frame)) = dec.decode_nal(nal) {
                        pb.emitted += 1;
                        insert_reorder(&mut pb.reorder, &mut pb.end_pts, pts, frame);
                    }
                }
            } else if let Some(dec) = &mut pb.decoder {
                let _ = dec.decode_nal(nal);
            }
            true
        }
        Mode::Empty => false,
    }
}

fn present_frame(shared: &Arc<Mutex<VideoShared>>, frame: &Frame) {
    let w = frame.width as usize;
    let h = frame.height as usize;
    if w == 0 || h == 0 {
        return;
    }
    let rgba = yuv420_to_rgba(frame);
    let mut s = shared.lock().unwrap();
    s.frame_seq += 1;
    s.frame = Some(VideoFrame {
        rgba: Arc::new(rgba),
        width: w as u32,
        height: h as u32,
    });
}

/// YUV420(BT.601 limited range) → RGBA8888
fn yuv420_to_rgba(frame: &Frame) -> Vec<u8> {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 诊断用：解封装 + 解码 assets/video/oceans.mp4，把若干帧转 RGBA 存为 PNG，
    /// 用于隔离「花屏」究竟来自 rust_h264 解码 / 我们的取帧-转换链路 / 还是渲染层。
    /// 运行：cargo test -p huiyu-gui-core dump_oceans -- --nocapture
    #[test]
    #[ignore]
    fn dump_oceans_frames() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ws = manifest.parent().unwrap();
        let input = ws.join("assets/video/oceans.mp4");
        let out_dir = ws.join("target/video_dump");
        std::fs::create_dir_all(&out_dir).unwrap();

        let data = std::fs::read(&input).expect("read oceans.mp4");
        let track = mp4_demux::demux(&data).expect("demux");
        let cfg = nal::parse_avcc_config(&track.avcc).expect("avcC");
        let ls = cfg.length_size;
        println!(
            "samples={} timescale={} length_size={} has_audio={}",
            track.samples.len(),
            track.timescale,
            ls,
            track.has_audio
        );

        let mut dec = Decoder::new();
        for n in cfg.sps_nals.iter().chain(cfg.pps_nals.iter()) {
            let _ = dec.decode_nal(n);
        }

        // 复刻 feed_one 的取帧逻辑（pending_pts FIFO + 一帧滞后）
        let mut pending: VecDeque<i64> = VecDeque::new();
        let mut frames: Vec<(i64, Frame)> = Vec::new();
        for s in &track.samples {
            let start = s.offset as usize;
            let end = start + s.size as usize;
            if end > data.len() {
                println!("WARN sample out of range: {}..{} > {}", start, end, data.len());
                continue;
            }
            let nals = nal::parse_avcc(&data[start..end], ls);
            pending.push_back(s.pts);
            for n in &nals {
                match dec.decode_nal(n) {
                    Ok(Some(f)) => {
                        if let Some(pts) = pending.pop_front() {
                            frames.push((pts, f));
                        }
                    }
                    Ok(None) => {}
                    Err(e) => println!("decode error @pts={}: {:?}", s.pts, e),
                }
            }
        }
        if let Some(f) = dec.flush() {
            if let Some(pts) = pending.pop_front() {
                frames.push((pts, f));
            }
        }
        frames.sort_by_key(|(p, _)| *p);
        println!("decoded frames={}", frames.len());

        let want = [0usize, 1, 30, 60, 150];
        for &idx in &want {
            if idx >= frames.len() {
                continue;
            }
            let (pts, fr) = &frames[idx];
            let rgba = yuv420_to_rgba(fr);
            let expected = (fr.width * fr.height * 4) as usize;
            let img = image::RgbaImage::from_raw(fr.width, fr.height, rgba.clone());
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
    /// 不维护 pending_pts FIFO），仅按 rust_h264 官方示例的用法把一段**纯 Annex-B H.264  elementary 流**
    /// （由 ffmpeg `-bsf:v h264_mp4toannexb` 从 oceans.mp4 无损抽取）逐 NAL 喂给 Decoder，
    /// 按解码顺序收集输出帧并 dump PNG。
    ///
    /// 若同样出现 P 帧宏块花屏 → 铁证「花屏源自 rust_h264 解码器本身」，我们的集成被排除；
    /// 若画面干净 → 说明问题在我们的 demux/取帧链路，需回查集成。
    ///
    /// 前置：先执行
    ///   ffmpeg -y -i assets/video/oceans.mp4 -c:v copy -bsf:v h264_mp4toannexb -an target/video_dump/oceans.h264
    /// 运行：cargo test -p huiyu-gui-core dump_annexb -- --nocapture --ignored
    #[test]
    #[ignore]
    fn dump_annexb_rusth264() {
        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ws = manifest.parent().unwrap();
        let input = ws.join("target/video_dump/oceans.h264");
        let out_dir = ws.join("target/video_dump");
        std::fs::create_dir_all(&out_dir).unwrap();

        let bs = std::fs::read(&input).expect("read oceans.h264 (先跑 ffmpeg 抽取 Annex-B)");
        let nals = nal::parse_annex_b(&bs);
        println!("annexb nals={} bytes={}", nals.len(), bs.len());

        let mut dec = Decoder::new();
        let mut frames: Vec<Frame> = Vec::new();
        let mut err = 0usize;
        for n in &nals {
            match dec.decode_nal(n) {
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
        if let Some(f) = dec.flush() {
            frames.push(f);
        }
        println!("decoded frames={} errors={}", frames.len(), err);
        for (i, fr) in frames.iter().take(3).enumerate().chain(frames.iter().enumerate().skip(58).take(4)) {
            println!("frame {}: {}x{} y_len={} expect={}", i, fr.width, fr.height, fr.y.len(), (fr.width * fr.height) as usize);
        }

        for &idx in &[0usize, 1, 30, 60, 150] {
            if idx >= frames.len() {
                continue;
            }
            let fr = &frames[idx];
            let rgba = yuv420_to_rgba(fr);
            let path = out_dir.join(format!("annexb_frame_{:04}.png", idx));
            if let Some(im) = image::RgbaImage::from_raw(fr.width, fr.height, rgba) {
                im.save(&path).unwrap();
                println!("dumped {} ({}x{})", path.display(), fr.width, fr.height);
            }
        }
    }
}
