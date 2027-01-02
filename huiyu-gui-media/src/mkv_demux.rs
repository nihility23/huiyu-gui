//! 极简 Matroska/WebM(EBML) 解封装器（纯 Rust，不依赖任何 C 库）。
//!
//! **专用于抽取单条视频轨**（`V_MJPEG` 或 `V_VP9`）：逐帧输出一个完整帧块 + 呈现时间戳(pts)，
//! 供上层逐帧喂给对应解码器（`rusty_jpeg` 解 MJPEG、`rusty_vp9` 解 VP9）还原像素。
//!
//! 为什么需要它（而非复用 `oximedia-container`）：上游 `oximedia-container-0.2.1`
//! 的 `map_codec_id` 缺 `"V_MJPEG"` 映射条目 → MJPEG 轨被 `build_streams` 静默丢弃，
//! `streams()=0`；且其 `MatroskaDemuxer::read_packet` 内部按 `track_to_stream` 过滤，
//! 映射表为空时**首个包即 Eof、零原始块**——连 raw-block 回退口都被堵死（本机 spike 实测证伪）。
//! 故绕开其 demuxer，自写 EBML 解析直接从 Container 结构里取块。
//!
//! 支持范围（够用即可，非通用 MKV 播放器）：
//! - 单条视频轨（`V_MJPEG` 逐帧自包含 JPEG；`V_VP9` 逐帧 VP9 compressed frame，帧间依赖但无重排）。
//! - 已知尺寸(known-size)与未知尺寸(unknown-size, 0x01.../全 FF)的容器元素
//!   （Segment/Cluster 常见未知尺寸）——靠 stop-id 界定未知容器边界。
//! - 忽略音频轨、章节、字幕、Cues、lacing（Xiph/OldMatroska 分块不处理，两态常态不分块）。
//!
//! 不支持即返回 `Err`，上层据 `Err` 走诚实降级（报错或回落其它解码路径）。

/// 抽取出的视频轨：逐帧 (pts, 帧块字节) + 元信息。`V_MJPEG` 的帧块为完整 JPEG，`V_VP9` 的为 VP9 帧。
pub struct MkvTrack {
    /// 编码宽度（像素；MJPEG 优先取首帧 SOF，回退轨头 PixelWidth；VP9 仅轨头 best-effort，实际宽高由解码器从码流取）
    pub width: u32,
    /// 编码高度（像素；同上）
    pub height: u32,
    /// 时间基准（ticks/秒）：由 TimecodeScale(ns/tick) 换算 = 1e9 / scale（默认 1000）
    pub timescale: i64,
    /// 逐帧 (pts, 帧块)，pts 单位与 `timescale` 一致，已按 pts 升序。
    pub frames: Vec<(i64, Vec<u8>)>,
}

// —— 关注的 EBML 元素 ID（含前导标记位的完整数值）——
const ID_EBML: u64 = 0x1A45DFA3;
const ID_SEGMENT: u64 = 0x18538067;
const ID_INFO: u64 = 0x1549A966;
const ID_TIMECODE_SCALE: u64 = 0x2AD7B1;
const ID_TRACKS: u64 = 0x1654AE6B;
const ID_TRACK_ENTRY: u64 = 0xAE;
const ID_TRACK_NUMBER: u64 = 0xD7;
const ID_TRACK_TYPE: u64 = 0x83;
const ID_CODEC_ID: u64 = 0x86;
const ID_PIXEL_WIDTH: u64 = 0xB0;
const ID_PIXEL_HEIGHT: u64 = 0xBA;
const ID_CLUSTER: u64 = 0x1F43B675;
const ID_TIMECODE: u64 = 0xE7;
const ID_SIMPLE_BLOCK: u64 = 0xA3;
const ID_BLOCK_GROUP: u64 = 0xA0;
const ID_BLOCK: u64 = 0xA1;
const ID_CUES: u64 = 0x1C53BB6B;
const ID_SEEK_HEAD: u64 = 0x114D9B74;
const ID_TAGS: u64 = 0x1254C367;
const ID_ATTACHMENTS: u64 = 0x1941A469;
const ID_CHAPTERS: u64 = 0x1043A770;
const ID_VOID: u64 = 0x1EC5;

/// 未知尺寸 Cluster 的终止子集：遇这些顶层 id 说明当前（无 length 的）Cluster 已结束。
const CLUSTER_STOP: &[u64] = &[
    ID_CLUSTER, ID_CUES, ID_SEEK_HEAD, ID_TAGS, ID_ATTACHMENTS, ID_CHAPTERS, ID_VOID,
];

/// 读取一个 EBML VINT。`keep_marker=true` 用于**元素 ID**（标记位是值的一部分）；
/// `keep_marker=false` 用于**数据尺寸 / 块头轨号**（标记位仅定长、需剥离）。
/// 返回 (值, 消耗字节数)。首字节为 0 属非法 VINT，返回 None。
fn read_vint(data: &[u8], pos: usize, keep_marker: bool) -> Option<(u64, usize)> {
    let first = *data.get(pos)?;
    if first == 0 {
        return None;
    }
    // 前导 0 个数 + 1 = 该 VINT 总字节数（1..=8）
    let len = first.leading_zeros() as usize + 1;
    if pos + len > data.len() || len > 8 {
        return None;
    }
    let mut val: u64;
    let start;
    if keep_marker {
        val = 0;
        start = 0;
    } else {
        // 剥离首字节标记位：w 字节 VINT 的标记位 = 1<<(8-w)，保留其低位需 mask = 0xFF>>w。
        // len==8 时标记位是个位 0x01、首字节无值位，mask=0（且 0xFFu8>>8 会溢出，故显式特判）。
        let mask: u8 = if len >= 8 { 0x00 } else { 0xFFu8 >> len };
        val = (first & mask) as u64;
        start = 1;
    }
    for k in start..len {
        val = (val << 8) | data[pos + k] as u64;
    }
    Some((val, len))
}

/// 大端无符号整数（至多 8 字节，短则高位补零）。
fn read_uint(b: &[u8]) -> u64 {
    let mut v = 0u64;
    for &x in b.iter().take(8) {
        v = (v << 8) | x as u64;
    }
    v
}

/// 判定数据尺寸是否为「未知尺寸」(unknown size)：剥离标记位后所有值位全 1。
/// len 字节 VINT 的值位共 7*len 个（len∈1..=8，至多 56 位），全 1 即 `(1<<7*len)-1`。
/// 常见形态：1 字节 `0xFF`(len1→0x7F)、8 字节 `0x01FFFFFFFFFFFFFF`(len8→(1<<56)-1)。
fn is_unknown(size: u64, len: usize) -> bool {
    size == (1u64 << (7 * len)) - 1
}

/// 扫描 JPEG 找 SOF 段 (FF C0..CF，排除 C4/C8/CC) 取宽高。找不到返回 None。
fn jpeg_dims(b: &[u8]) -> Option<(u32, u32)> {
    let mut i = 0usize;
    while i + 9 <= b.len() {
        if b[i] == 0xFF {
            let m = b[i + 1];
            if (0xC0..=0xCF).contains(&m) && m != 0xC4 && m != 0xC8 && m != 0xCC {
                // 布局: FF Cx | Lh Ll | P | Hh Hl | Wh Wl  → 高在 [i+5..i+7], 宽在 [i+7..i+9]
                let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
                let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
                if w > 0 && h > 0 {
                    return Some((w, h));
                }
            }
        }
        i += 1;
    }
    None
}

/// 深度优先 EBML 游标（就地推进 `p`），单趟抽取 scale/轨号/帧。
/// 依赖标准 MKV 中 `Info`/`Tracks` 先于 `Cluster` 排列（ffmpeg 输出满足）。
struct Mkv<'a> {
    d: &'a [u8],
    p: usize,
    scale: u64,
    /// 要认领的轨 CodecID（"V_MJPEG" / "V_VP9"）
    want_codec: &'a str,
    track: Option<u64>,
    pw: u32,
    ph: u32,
    frames: Vec<(i64, Vec<u8>)>,
}

impl<'a> Mkv<'a> {
    /// 在 `self.p` 处读取一个元素头，返回 (id, body 起点, size, unknown)；不改变 p 之外的语义。
    fn elem_header(&mut self) -> Option<(u64, usize, u64, bool)> {
        let (id, l1) = read_vint(self.d, self.p, true)?;
        let after_id = self.p + l1;
        let (size, l2) = read_vint(self.d, after_id, false)?;
        let body = after_id + l2;
        let unknown = is_unknown(size, l2);
        Some((id, body, size, unknown))
    }

    /// 解析当前已定位到 body 的元素之**子代**，直到 `end`（未知容器传 usize::MAX/len）。
    /// `stop` 内的 id 表示本（未知尺寸）容器结束：遇之则**回退到其头起点**并返回，不消费。
    fn descend(&mut self, end: usize, stop: &[u64]) {
        let end = end.min(self.d.len());
        while self.p < end {
            let hdr_pos = self.p;
            let Some((id, body, size, unknown)) = self.elem_header() else { break };
            if stop.contains(&id) {
                self.p = hdr_pos;
                return;
            }
            let child_end = if unknown { self.d.len() } else { (body + size as usize).min(self.d.len()) };
            self.p = body;
            match id {
                ID_SEGMENT => self.descend(child_end, &[]),
                ID_INFO => self.info(child_end),
                ID_TRACKS => self.tracks(child_end),
                ID_CLUSTER => {
                    let s: &[u64] = if unknown { CLUSTER_STOP } else { &[] };
                    self.cluster(child_end, s);
                }
                // 其余（EBML 头/Cues/Tags/… 或叶元素）：按声明尺寸整体跳过，绝不逐字节下钻
                _ => self.p = child_end,
            }
        }
    }

    fn info(&mut self, end: usize) {
        let end = end.min(self.d.len());
        while self.p < end {
            let Some((id, body, size, unknown)) = self.elem_header() else { break };
            let child_end = if unknown { self.d.len() } else { (body + size as usize).min(self.d.len()) };
            self.p = body;
            if id == ID_TIMECODE_SCALE && child_end > body {
                self.scale = read_uint(&self.d[body..child_end]);
            }
            self.p = child_end;
        }
    }

    fn tracks(&mut self, end: usize) {
        let end = end.min(self.d.len());
        while self.p < end {
            let Some((id, body, size, unknown)) = self.elem_header() else { break };
            let child_end = if unknown { self.d.len() } else { (body + size as usize).min(self.d.len()) };
            self.p = body;
            if id == ID_TRACK_ENTRY {
                self.track_entry(child_end);
            }
            self.p = child_end;
        }
    }

    /// 解析一个 TrackEntry：定位 V_MJPEG 视频轨，记录轨号与轨头宽高（宽高校验用 SOF 优先）。
    fn track_entry(&mut self, end: usize) {
        let end = end.min(self.d.len());
        let mut tn: Option<u64> = None;
        let mut tt: u64 = 0;
        let mut codec: Option<String> = None;
        let mut w = 0u32;
        let mut h = 0u32;
        while self.p < end {
            let Some((id, body, size, unknown)) = self.elem_header() else { break };
            let child_end = if unknown { self.d.len() } else { (body + size as usize).min(self.d.len()) };
            self.p = body;
            let val = &self.d[body..child_end];
            match id {
                ID_TRACK_NUMBER => tn = Some(read_uint(val)),
                ID_TRACK_TYPE => tt = read_uint(val),
                ID_CODEC_ID => codec = Some(String::from_utf8_lossy(val).trim_end_matches('\0').to_string()),
                ID_PIXEL_WIDTH => w = read_uint(val) as u32,
                ID_PIXEL_HEIGHT => h = read_uint(val) as u32,
                _ => {}
            }
            self.p = child_end;
        }
        // 仅认领「视频轨(1) + CodecID == want_codec」；取首个匹配。
        if self.track.is_none() && tt == 1 && codec.as_deref() == Some(self.want_codec) {
            self.track = tn;
            self.pw = w;
            self.ph = h;
        }
    }

    /// 解析一个 Cluster：先读 Timecode，再抽取目标轨的 SimpleBlock / BlockGroup→Block。
    fn cluster(&mut self, end: usize, stop: &[u64]) {
        let end = end.min(self.d.len());
        let mut cluster_tc: i64 = 0;
        while self.p < end {
            let hdr_pos = self.p;
            let Some((id, body, size, unknown)) = self.elem_header() else { break };
            if stop.contains(&id) {
                self.p = hdr_pos;
                return;
            }
            let child_end = if unknown { self.d.len() } else { (body + size as usize).min(self.d.len()) };
            self.p = body;
            match id {
                ID_TIMECODE => {
                    if child_end > body {
                        cluster_tc = read_uint(&self.d[body..child_end]) as i64;
                    }
                    self.p = child_end;
                }
                ID_SIMPLE_BLOCK => {
                    self.block(&self.d[body..child_end], cluster_tc);
                    self.p = child_end;
                }
                ID_BLOCK_GROUP => {
                    self.block_group(child_end, cluster_tc);
                    self.p = child_end;
                }
                // ReferenceBlock/BlockAdditions/SilentFrame 等：按尺寸跳过
                _ => self.p = child_end,
            }
        }
    }

    fn block_group(&mut self, end: usize, cluster_tc: i64) {
        let end = end.min(self.d.len());
        while self.p < end {
            let Some((id, body, size, unknown)) = self.elem_header() else { break };
            let child_end = if unknown { self.d.len() } else { (body + size as usize).min(self.d.len()) };
            self.p = body;
            if id == ID_BLOCK {
                self.block(&self.d[body..child_end], cluster_tc);
            }
            self.p = child_end;
        }
    }

    /// 解析块头（轨号 vint + i16 相对时间戳 + 1 字节标志），命中目标轨则收 (pts, JPEG)。
    fn block(&mut self, buf: &[u8], cluster_tc: i64) {
        let Some((tn, l)) = read_vint(buf, 0, false) else { return };
        if buf.len() < l + 3 {
            return;
        }
        // 相对时间戳：2 字节**有符号**大端（B 帧重排可负，MJPEG 常为 0）
        let rel = i16::from_be_bytes([buf[l], buf[l + 1]]) as i64;
        // buf[l+2] = flags（bit7=keyframe for SimpleBlock；此处 MJPEG 逐帧独立，忽略）
        let payload = &buf[l + 3..];
        if Some(tn) == self.track && !payload.is_empty() {
            self.frames.push((cluster_tc + rel, payload.to_vec()));
        }
    }
}

/// 解封装核心：解析整个 Matroska/WebM 字节流，抽取指定 `want_codec` 视频轨的逐帧块。
/// 无匹配视频轨 / 无帧 → `Err`。宽高仅取轨头 PixelWidth/Height（best-effort，可为 0）。
fn demux_track(data: &[u8], want_codec: &str) -> Result<MkvTrack, String> {
    let mut m = Mkv {
        d: data,
        p: 0,
        scale: 1_000_000, // EBML 默认 TimecodeScale = 1,000,000 ns/tick = 1 ms
        want_codec,
        track: None,
        pw: 0,
        ph: 0,
        frames: Vec::new(),
    };

    // 根：EBML 头跳过，进入 Segment（常见未知尺寸→到文件尾）。
    while m.p < m.d.len() {
        let Some((id, body, size, unknown)) = m.elem_header() else { break };
        let child_end = if unknown { m.d.len() } else { (body + size as usize).min(m.d.len()) };
        m.p = body;
        match id {
            ID_EBML => m.p = child_end,
            ID_SEGMENT => m.descend(child_end, &[]),
            _ => m.p = child_end,
        }
    }

    if m.track.is_none() {
        return Err(format!("MKV: 未找到 {} 视频轨", want_codec));
    }
    if m.frames.is_empty() {
        return Err(format!("MKV: {} 轨无数据块", want_codec));
    }

    // pts 单位 = TimecodeScale(ns/tick)；换算成 ticks/秒。scale 非法(0)回退默认 1e6。
    let scale = if m.scale == 0 { 1_000_000 } else { m.scale };
    let timescale = (1_000_000_000u64 / scale).max(1) as i64;

    // 稳定按 pts 升序（MJPEG/VP9 皆无重排，块序本即呈现序；此步仅保险）。
    m.frames.sort_by_key(|(t, _)| *t);

    Ok(MkvTrack { width: m.pw, height: m.ph, timescale, frames: m.frames })
}

/// 解封装入口（MJPEG）：抽取 `V_MJPEG` 轨逐帧 JPEG。宽高优先取首帧 SOF（精确），回退轨头；
/// 皆无则 `Err`（rusty_jpeg 需外部尺寸）。无 V_MJPEG 视频轨 / 无帧 → `Err`，上层诚实降级。
pub fn demux_mjpeg(data: &[u8]) -> Result<MkvTrack, String> {
    let mut tr = demux_track(data, "V_MJPEG")?;
    let (width, height) = jpeg_dims(&tr.frames[0].1)
        .or(if tr.width > 0 && tr.height > 0 { Some((tr.width, tr.height)) } else { None })
        .ok_or_else(|| "MKV: 无法确定 MJPEG 帧尺寸（SOF 缺失且无轨头宽高）".to_string())?;
    tr.width = width;
    tr.height = height;
    Ok(tr)
}

/// 解封装入口（VP9）：抽取 `V_VP9` 轨逐帧 VP9 块。宽高交由 `rusty_vp9` 从码流取，
/// 此处仅回 timescale + frames（width/height 为轨头 best-effort，可能为 0，不影响 VP9 路径）。
pub fn demux_vp9(data: &[u8]) -> Result<MkvTrack, String> {
    demux_track(data, "V_VP9")
}
