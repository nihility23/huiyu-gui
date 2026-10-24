//! 极简 MP4(MPEG-4 Part 12) 解封装器（纯 Rust，不依赖任何 C 库）
//!
//! 仅支持**非分片(fragmented)**的普通 MP4 文件，目标是抽取：
//! - H.264(AVC) 视频轨：`avcC` 配置盒(含 SPS/PPS 与长度前缀字节数)、
//!   每个 sample 的文件偏移/大小/DTS/CTS、timescale、时长、宽高。
//! - 是否存在音频轨（用于决定是否用 rodio 播放声音，音视频同步）。
//!
//! 不支持分片 MP4(frag)、加密轨、多视频轨等复杂场景，遇到即返回错误，
//! 上层会回退到"固定帧率裸流"模式或直接报错。

/// 单个视频 sample（一个访问单元），字段均为解码所需最小集。
#[derive(Clone, Copy)]
pub struct Mp4Sample {
    /// 在文件中的起始偏移（字节）
    pub offset: u64,
    /// sample 字节长度
    pub size: u32,
    /// 解码时间戳（timescale 单位）
    pub dts: i64,
    /// 显示时间戳（timescale 单位）= dts + cts_offset
    pub pts: i64,
    /// 是否为关键帧（同步 sample）
    pub is_keyframe: bool,
}

/// 解封装出来的视频轨信息
pub struct VideoTrack {
    /// `avcC` 盒的原始 payload（供 video_player::parse_avc_config 自写解析）
    pub avcc: Vec<u8>,
    /// 视频 sample 列表（按解码顺序，即 stbl 中的 sample 编号顺序）
    pub samples: Vec<Mp4Sample>,
    /// 视频轨 timescale（每秒 tick 数）
    pub timescale: u64,
    /// 视频轨时长（timescale 单位）
    #[allow(dead_code)]
    pub duration: u64,
    /// 编码宽度（像素）
    #[allow(dead_code)]
    pub width: u32,
    /// 编码高度（像素）
    #[allow(dead_code)]
    pub height: u32,
    /// 文件是否含音频轨
    pub has_audio: bool,
}

/// 大端字节读取游标（带边界检查，越界返回错误而非 panic）
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

type R<T> = Result<T, String>;

impl<'a> Reader<'a> {
    fn new(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }

    #[allow(dead_code)]
    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn u8(&mut self) -> R<u8> {
        if self.pos < self.data.len() {
            let v = self.data[self.pos];
            self.pos += 1;
            Ok(v)
        } else {
            Err("eof u8".into())
        }
    }

    fn u16(&mut self) -> R<u16> {
        if self.pos + 2 <= self.data.len() {
            let v = u16::from_be_bytes([self.data[self.pos], self.data[self.pos + 1]]);
            self.pos += 2;
            Ok(v)
        } else {
            Err("eof u16".into())
        }
    }

    fn u32(&mut self) -> R<u32> {
        if self.pos + 4 <= self.data.len() {
            let v = u32::from_be_bytes([
                self.data[self.pos],
                self.data[self.pos + 1],
                self.data[self.pos + 2],
                self.data[self.pos + 3],
            ]);
            self.pos += 4;
            Ok(v)
        } else {
            Err("eof u32".into())
        }
    }

    fn u64(&mut self) -> R<u64> {
        if self.pos + 8 <= self.data.len() {
            let mut b = [0u8; 8];
            b.copy_from_slice(&self.data[self.pos..self.pos + 8]);
            let v = u64::from_be_bytes(b);
            self.pos += 8;
            Ok(v)
        } else {
            Err("eof u64".into())
        }
    }

    fn skip(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.data.len());
    }
}

/// 一个盒子（box/atom）的定位信息：内容区（去掉 8 字节头）的范围
#[derive(Clone, Copy)]
struct BoxHdr {
    /// fourcc
    kind: [u8; 4],
    /// 内容起始偏移
    body: usize,
    /// 内容结束偏移（不含）
    end: usize,
}

/// 读取 `data[off..]` 处的盒子头，返回头信息与下一个盒子的偏移。
/// 支持 size==1(64 位 largesize) 与 size==0(到文件尾)。
fn read_box(data: &[u8], off: usize) -> Option<(BoxHdr, usize)> {
    if off + 8 > data.len() {
        return None;
    }
    let size32 = u32::from_be_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
    let kind = [
        data[off + 4],
        data[off + 5],
        data[off + 6],
        data[off + 7],
    ];
    let mut header_len = 8usize;
    let mut total = size32 as u64;
    if size32 == 1 {
        if off + 16 > data.len() {
            return None;
        }
        total = u64::from_be_bytes({
            let mut b = [0u8; 8];
            b.copy_from_slice(&data[off + 8..off + 16]);
            b
        });
        header_len = 16;
    } else if size32 == 0 {
        total = (data.len() - off) as u64;
    }
    let start = off + header_len;
    let end = off + total as usize;
    if end > data.len() || end < start {
        return None;
    }
    Some((BoxHdr { kind, body: start, end }, end))
}

/// 找到父盒子内容区内的直接子盒子（按 fourcc 过滤），返回其范围列表。
fn children(data: &[u8], parent: &BoxHdr) -> Vec<BoxHdr> {
    let mut out = Vec::new();
    let mut off = parent.body;
    while off < parent.end {
        if let Some((hdr, next)) = read_box(data, off) {
            out.push(hdr);
            if next <= off {
                break;
            }
            off = next;
        } else {
            break;
        }
    }
    out
}

fn fourcc_eq(a: &[u8; 4], s: &str) -> bool {
    a == s.as_bytes()
}

/// 遍历 moov → trak，解析出视频轨与是否存在音频轨。
fn parse_moov(data: &[u8], moov: &BoxHdr, out: &mut Option<VideoTrack>, has_audio: &mut bool) -> R<()> {
    for trak in children(data, moov) {
        if !fourcc_eq(&trak.kind, "trak") {
            continue;
        }
        // mdia 是 trak 的子盒
        let mut mdia: Option<BoxHdr> = None;
        for c in children(data, &trak) {
            if fourcc_eq(&c.kind, "mdia") {
                mdia = Some(c);
                break;
            }
        }
        let Some(mdia) = mdia else { continue };
        // mdia → mdhd(timescale/duration), hdlr(handler type), minf → stbl
        let mut mdhd: Option<BoxHdr> = None;
        let mut minf: Option<BoxHdr> = None;
        for c in children(data, &mdia) {
            match c.kind {
                k if fourcc_eq(&k, "mdhd") => mdhd = Some(c),
                k if fourcc_eq(&k, "minf") => minf = Some(c),
                _ => {}
            }
        }
        let Some(minf) = minf else { continue };
        let mut stbl: Option<BoxHdr> = None;
        for c in children(data, &minf) {
            if fourcc_eq(&c.kind, "stbl") {
                stbl = Some(c);
                break;
            }
        }
        let Some(stbl) = stbl else { continue };
        if let Some(vt) = try_parse_video_stbl(data, &stbl, &mdhd) {
            // 检查是否含音频轨
            *has_audio = *has_audio || false;
            if out.is_none() {
                *out = Some(vt);
            }
        } else if has_stsd_audio(data, &stbl) {
            *has_audio = true;
        }
    }
    Ok(())
}

/// 判断 stbl 的 stsd 首个 sample entry 是否为音频（fourcc 常见为 mp4a/ac-3 等，
/// 或者其 full-box 之外的第二字节区间）。这里用简单启发：stsd 第一个 entry 若是 'mp4a'/'samr'/'ac-3' 等即音频。
fn has_stsd_audio(data: &[u8], stbl: &BoxHdr) -> bool {
    let stsd = match find_child(data, stbl, "stsd") {
        Some(b) => b,
        None => return false,
    };
    // stsd: version/flags(4) + entry_count(4)，随后为 sample entry 盒子
    let mut r = Reader::new(data, stsd.body);
    let _ = r.u32(); // version+flags
    let _ = r.u32(); // entry_count
    // 剩余区间第一个子盒即为 sample entry
    let entry = match read_box(data, r.pos) {
        Some((h, _)) => h,
        None => return false,
    };
    matches!(entry.kind, k if fourcc_eq(&k, "mp4a") || fourcc_eq(&k, "ac-3") || fourcc_eq(&k, "ec-3")
        || fourcc_eq(&k, "samr") || fourcc_eq(&k, "sawb") || fourcc_eq(&k, ".mp3") || fourcc_eq(&k, "alac"))
}

fn find_child(data: &[u8], parent: &BoxHdr, name: &str) -> Option<BoxHdr> {
    children(data, parent).into_iter().find(|c| fourcc_eq(&c.kind, name))
}

/// 读取 mdhd 的 timescale / duration（支持 version 0/1）
fn parse_mdhd(data: &[u8], mdhd: &BoxHdr) -> (u64, u64) {
    let mut r = Reader::new(data, mdhd.body);
    let ver = r.u8().unwrap_or(0);
    r.skip(3); // version(1已读) -> 实为 flags 3 字节
    if ver == 1 {
        let _ = r.u32(); // creation(高)
        let _ = r.u32(); // creation(低)
        let _ = r.u32(); // modification(高)
        let _ = r.u32(); // modification(低)
        let ts = r.u32().unwrap_or(0) as u64;
        let dur = r.u64().unwrap_or(0);
        (ts, dur)
    } else {
        let _ = r.u32(); // creation
        let _ = r.u32(); // modification
        let ts = r.u32().unwrap_or(0) as u64;
        let dur = r.u32().unwrap_or(0) as u64;
        (ts, dur)
    }
}

/// 尝试把 stbl 解析为 H.264 视频轨；不是视频轨则返回 None。
fn try_parse_video_stbl(data: &[u8], stbl: &BoxHdr, mdhd: &Option<BoxHdr>) -> Option<VideoTrack> {
    // stsd → avc1/avc3 + 内嵌 avcC
    let stsd = find_child(data, stbl, "stsd")?;
    let (avcc, codec_w, codec_h) = parse_stsd_avc(data, &stsd)?;

    let stsz = find_child(data, stbl, "stsz")?;
    let sizes = parse_stsz(data, &stsz)?;
    let sample_count = sizes.len();
    if sample_count == 0 {
        return None;
    }

    // stco / co64：每个 chunk 的数据偏移
    let chunk_offsets = if let Some(co64) = find_child(data, stbl, "co64") {
        parse_stco(data, &co64, true)
    } else if let Some(stco) = find_child(data, stbl, "stco") {
        parse_stco(data, &stco, false)
    } else {
        return None;
    };

    // stsc：sample → chunk 归属，并据此累加出每个 sample 的文件偏移
    let stsc = find_child(data, stbl, "stsc")?;
    let offsets = parse_sample_offsets(data, &stsc, &chunk_offsets, &sizes)?;

    // stts：累加出每个 sample 的 DTS
    let stts = find_child(data, stbl, "stts")?;
    let dts_list = parse_stts(data, &stts, sample_count)?;

    // ctts：可选，给出 CTS 偏移
    let cts_offsets = match find_child(data, stbl, "ctts") {
        Some(ctts) => parse_ctts(data, &ctts, sample_count),
        None => vec![0i64; sample_count],
    };

    // stss：可选，关键帧(sample id 从 1 开始)；缺省时认为全部为关键帧无法确定，
    // 缺省代表所有 sample 都是同步 sample（无 B 帧的常见场景）。
    let sync_set: Option<std::collections::HashSet<u32>> = match find_child(data, stbl, "stss") {
        Some(stss) => Some(parse_stss(data, &stss)),
        None => None,
    };

    let (timescale, duration) = match mdhd {
        Some(m) => parse_mdhd(data, m),
        None => (0, 0),
    };
    let timescale = if timescale == 0 { 1 } else { timescale };

    let mut samples = Vec::with_capacity(sample_count);
    for i in 0..sample_count {
        let is_key = match &sync_set {
            Some(set) => set.contains(&(i as u32 + 1)),
            None => true,
        };
        samples.push(Mp4Sample {
            offset: offsets[i],
            size: sizes[i],
            dts: dts_list[i],
            pts: dts_list[i] + cts_offsets[i],
            is_keyframe: is_key,
        });
    }

    Some(VideoTrack {
        avcc,
        samples,
        timescale,
        duration,
        width: codec_w,
        height: codec_h,
        has_audio: false,
    })
}

/// 解析 stsd 的首个 sample entry：必须是 avc1/avc3，取其 width/height 与内嵌 avcC。
fn parse_stsd_avc(data: &[u8], stsd: &BoxHdr) -> Option<(Vec<u8>, u32, u32)> {
    let mut r = Reader::new(data, stsd.body);
    let _ = r.u32(); // version+flags
    let _ = r.u32(); // entry_count
    let entry = read_box(data, r.pos)?.0;
    if !fourcc_eq(&entry.kind, "avc1") && !fourcc_eq(&entry.kind, "avc3") {
        return None;
    }
    // avc1 sample entry 固定头：6 reserved + 2 data_ref_idx + 16(pre_defined/reserved) + 2 w + 2 h + ...
    let mut e = Reader::new(data, entry.body);
    e.skip(6); // reserved
    let _ = e.u16(); // data_reference_index
    e.skip(16); // pre_defined + reserved
    let w = e.u16().ok()? as u32;
    let h = e.u16().ok()? as u32;
    // 关键：VisualSampleEntry 的定长头共 76 字节（SampleEntry 6+2=8，视频专有段
    // 2+2+12+2+2+4+4+4+32+2+2=68），其后才是 avcC/pasp/colr 等真正的子盒。
    // 若从 entry.body 直接按盒子遍历，会把定长头前 4 个 0 字节当成 size=0（框到文件尾）、
    // 随后 4 字节当成 type，导致永远找不到 avcC、误报“未找到 H.264 视频轨”。
    // 故子盒搜索窗口必须从 entry.body + 76 起。
    const VISUAL_ENTRY_HDR: usize = 76;
    let child_start = entry.body + VISUAL_ENTRY_HDR;
    if child_start >= entry.end {
        return None;
    }
    let child_region = BoxHdr { kind: *b"avcC", body: child_start, end: entry.end };
    let avcc_box = match find_child(data, &child_region, "avcC") {
        Some(b) => b,
        // 兜底：个别编码器/畸形盒子布局不定长头长度有出入，退化为在子盒区间内按
        // fourcc 字节扫描定位 avcC（its 位置即四字符码起始，盒体在其后）。
        None => {
            let pos = find_fourcc(data, child_start, entry.end, b"avcC")?;
            read_box(data, pos - 4)?.0
        }
    };
    let avcc = data[avcc_box.body..avcc_box.end].to_vec();
    Some((avcc, w, h))
}

/// 在 `data[from..to]` 内查找 fourcc `tag` 首次出现的位置（返回其起始下标）。
fn find_fourcc(data: &[u8], from: usize, to: usize, tag: &[u8; 4]) -> Option<usize> {
    let to = to.min(data.len());
    if from + 4 > to {
        return None;
    }
    data[from..to]
        .windows(4)
        .position(|w| w == tag)
        .map(|p| from + p)
}


/// 解析 stsz：返回每个 sample 的字节大小
fn parse_stsz(data: &[u8], stsz: &BoxHdr) -> Option<Vec<u32>> {
    let mut r = Reader::new(data, stsz.body);
    let _ = r.u32(); // version+flags
    let uniform = r.u32().ok()?;
    let count = r.u32().ok()? as usize;
    if uniform != 0 {
        return Some(vec![uniform; count]);
    }
    let mut v = Vec::with_capacity(count);
    for _ in 0..count {
        v.push(r.u32().ok()?);
    }
    Some(v)
}

/// 解析 stco / co64：每个 chunk 的绝对文件偏移
fn parse_stco(data: &[u8], box_: &BoxHdr, wide: bool) -> Vec<u64> {
    let mut r = Reader::new(data, box_.body);
    let _ = r.u32(); // version+flags
    let count = r.u32().unwrap_or(0) as usize;
    let mut v = Vec::with_capacity(count);
    for _ in 0..count {
        if wide {
            if let Ok(o) = r.u64() {
                v.push(o);
            }
        } else {
            if let Ok(o) = r.u32() {
                v.push(o as u64);
            }
        }
    }
    v
}

/// 解析 stsc 并计算每个 sample 的绝对文件偏移。
fn parse_sample_offsets(
    data: &[u8],
    stsc: &BoxHdr,
    chunk_offsets: &[u64],
    sizes: &[u32],
) -> Option<Vec<u64>> {
    let mut r = Reader::new(data, stsc.body);
    let _ = r.u32(); // version+flags
    let entry_count = r.u32().ok()? as usize;
    struct Sc {
        first_chunk: u32,
        samples_per_chunk: u32,
    }
    let mut entries = Vec::with_capacity(entry_count);
    for _ in 0..entry_count {
        let first_chunk = r.u32().ok()?;
        let samples_per_chunk = r.u32().ok()?;
        let _desc = r.u32().ok()?; // sample_description_index（不使用，均归属同一轨）
        entries.push(Sc { first_chunk, samples_per_chunk });
    }
    if entries.is_empty() || chunk_offsets.is_empty() {
        return None;
    }

    let total_samples = sizes.len();
    let mut offsets = vec![0u64; total_samples];
    let mut sample_idx = 0usize;
    // 逐 chunk 遍历：chunk 编号从 1 开始
    for chunk_i in 0..chunk_offsets.len() {
        let chunk_no = chunk_i as u32 + 1;
        // 找到本 chunk 属于哪个 stsc entry：最后一个 first_chunk <= chunk_no
        let mut spc = entries[0].samples_per_chunk;
        for e in &entries {
            if e.first_chunk <= chunk_no {
                spc = e.samples_per_chunk;
            } else {
                break;
            }
        }
        let mut cur = chunk_offsets[chunk_i];
        for _ in 0..spc {
            if sample_idx >= total_samples {
                return Some(offsets);
            }
            offsets[sample_idx] = cur;
            cur += sizes[sample_idx] as u64;
            sample_idx += 1;
        }
    }
    Some(offsets)
}

/// 解析 stts：累加得到每个 sample 的 DTS（timescale 单位）
fn parse_stts(data: &[u8], stts: &BoxHdr, sample_count: usize) -> Option<Vec<i64>> {
    let mut r = Reader::new(data, stts.body);
    let _ = r.u32(); // version+flags
    let entry_count = r.u32().ok()? as usize;
    let mut out = Vec::with_capacity(sample_count);
    let mut dts: i64 = 0;
    for _ in 0..entry_count {
        let count = r.u32().ok()? as usize;
        let delta = r.u32().ok()? as i64;
        for _ in 0..count {
            if out.len() >= sample_count {
                break;
            }
            out.push(dts);
            dts += delta;
        }
    }
    if out.len() < sample_count {
        // 数据异常：用最后 delta 外推填充
        while out.len() < sample_count {
            out.push(dts);
        }
    }
    Some(out)
}

/// 解析 ctts：得到每个 sample 的 CTS 偏移（相对 DTS）
fn parse_ctts(data: &[u8], ctts: &BoxHdr, sample_count: usize) -> Vec<i64> {
    let mut r = Reader::new(data, ctts.body);
    let ver = r.u8().unwrap_or(0);
    r.skip(3);
    let entry_count = r.u32().unwrap_or(0) as usize;
    let mut out = Vec::with_capacity(sample_count);
    for _ in 0..entry_count {
        let count = r.u32().unwrap_or(0) as usize;
        let off = if ver == 1 {
            r.i32_signed().unwrap_or(0) as i64
        } else {
            r.u32().unwrap_or(0) as i64
        };
        for _ in 0..count {
            if out.len() >= sample_count {
                break;
            }
            out.push(off);
        }
    }
    while out.len() < sample_count {
        out.push(0);
    }
    out
}

/// 解析 stss：返回同步 sample 编号集合（从 1 开始）
fn parse_stss(data: &[u8], stss: &BoxHdr) -> std::collections::HashSet<u32> {
    let mut r = Reader::new(data, stss.body);
    let _ = r.u32(); // version+flags
    let count = r.u32().unwrap_or(0) as usize;
    let mut set = std::collections::HashSet::with_capacity(count);
    for _ in 0..count {
        if let Ok(id) = r.u32() {
            set.insert(id);
        }
    }
    set
}

/// 解析入口：读取整个 MP4 文件的视频轨信息。
pub fn demux(data: &[u8]) -> R<VideoTrack> {
    // 顶层遍历找 moov
    let mut off = 0usize;
    let mut moov: Option<BoxHdr> = None;
    while off < data.len() {
        match read_box(data, off) {
            Some((hdr, next)) => {
                if fourcc_eq(&hdr.kind, "moov") {
                    moov = Some(hdr);
                    break;
                }
                if next <= off {
                    break;
                }
                off = next;
            }
            None => break,
        }
    }
    let moov = moov.ok_or_else(|| "MP4: 未找到 moov 盒(可能为分片 MP4 或非 MP4)".to_string())?;

    let mut track: Option<VideoTrack> = None;
    let mut has_audio = false;
    parse_moov(data, &moov, &mut track, &mut has_audio)?;
    let mut track = track.ok_or_else(|| "MP4: 未找到 H.264 视频轨(仅支持 avc1/avc3)".to_string())?;
    track.has_audio = has_audio;
    if track.samples.is_empty() {
        return Err("MP4: 视频轨无 sample".to_string());
    }
    Ok(track)
}

// ===================== 音频轨（AAC）解封装 =====================
//
// 供 rusty_aac 使用：从 MP4 抽出首条 AAC 音频轨的 AudioSpecificConfig（esds 内
// DecoderSpecificInfo）与逐 sample 的文件偏移/大小/pts，由上层逐 AU 解码为 PCM。
// 复用视频轨已有的通用 stbl 解析件（stsz/stco/stsc/stts）。

/// 音频轨单个 access unit（AAC raw block）定位。
#[derive(Clone, Copy)]
pub struct AudioAu {
    /// 在文件中的起始偏移（字节）
    pub offset: u64,
    /// access unit 字节长度
    pub size: u32,
    /// 呈现时间戳（timescale 单位；AAC 无重排，dts 即 pts）
    pub pts: i64,
}

/// 解封装出来的 AAC 音频轨。
pub struct AudioTrack {
    /// AudioSpecificConfig 原始字节（esds 里 DecoderSpecificInfo 的 payload），交 rusty_aac 配置解码器
    pub asc: Vec<u8>,
    /// 音频 access unit 序列（按解码/文件顺序）
    pub samples: Vec<AudioAu>,
}

/// 顶层定位 moov 盒。
fn find_moov(data: &[u8]) -> Option<BoxHdr> {
    let mut off = 0usize;
    while off < data.len() {
        match read_box(data, off) {
            Some((hdr, next)) => {
                if fourcc_eq(&hdr.kind, "moov") {
                    return Some(hdr);
                }
                if next <= off {
                    break;
                }
                off = next;
            }
            None => break,
        }
    }
    None
}

/// 解封装入口：读取 MP4 的（首条）AAC 音频轨。找不到音频轨/无 esds 即返回错误。
pub fn demux_audio(data: &[u8]) -> R<AudioTrack> {
    let moov = find_moov(data).ok_or_else(|| "MP4: 未找到 moov 盒".to_string())?;
    for trak in children(data, &moov) {
        if !fourcc_eq(&trak.kind, "trak") {
            continue;
        }
        let mdia = match find_child(data, &trak, "mdia") {
            Some(m) => m,
            None => continue,
        };
        let minf = match find_child(data, &mdia, "minf") {
            Some(m) => m,
            None => continue,
        };
        let stbl = match find_child(data, &minf, "stbl") {
            Some(s) => s,
            None => continue,
        };
        if let Some(at) = try_parse_audio_stbl(data, &stbl) {
            return Ok(at);
        }
    }
    Err("MP4: 未找到 AAC 音频轨(mp4a/esds)".to_string())
}

/// 尝试把 stbl 解析为 AAC 音频轨（mp4a sample entry + esds + sample 表）；否则 None。
fn try_parse_audio_stbl(data: &[u8], stbl: &BoxHdr) -> Option<AudioTrack> {
    let stsd = find_child(data, stbl, "stsd")?;
    // stsd: ver/flags(4) + entry_count(4) + 首个 sample entry
    let mut r = Reader::new(data, stsd.body);
    let _ = r.u32();
    let _ = r.u32();
    let entry = read_box(data, r.pos)?.0;
    if !matches!(entry.kind, k
        if fourcc_eq(&k, "mp4a") || fourcc_eq(&k, "samr") || fourcc_eq(&k, "sawb") || fourcc_eq(&k, "aac "))
    {
        return None;
    }
    // 定位 esds：AudioSampleEntry 定长头 28 字节后为子盒；兜底在整个 entry 体扫描。
    let base = (entry.body + 28).min(entry.end);
    let esds_pos = find_fourcc(data, base, entry.end, b"esds")
        .or_else(|| find_fourcc(data, entry.body, entry.end, b"esds"))?;
    let esds_box = read_box(data, esds_pos.checked_sub(4)?)?.0;
    let asc = parse_esds_asc(&data[esds_box.body..esds_box.end])?;

    // sample 表（复用视频轨的通用 stbl 解析件）
    let stsz = find_child(data, stbl, "stsz")?;
    let sizes = parse_stsz(data, &stsz)?;
    let count = sizes.len();
    if count == 0 {
        return None;
    }
    let chunk_offsets = if let Some(c) = find_child(data, stbl, "co64") {
        parse_stco(data, &c, true)
    } else if let Some(c) = find_child(data, stbl, "stco") {
        parse_stco(data, &c, false)
    } else {
        return None;
    };
    let stsc = find_child(data, stbl, "stsc")?;
    let offsets = parse_sample_offsets(data, &stsc, &chunk_offsets, &sizes)?;
    // AAC 无 ctts（无 B 帧）：dts 累加即呈现时间戳。
    let stts = find_child(data, stbl, "stts")?;
    let pts_list = parse_stts(data, &stts, count)?;

    let mut samples = Vec::with_capacity(count);
    for i in 0..count {
        samples.push(AudioAu {
            offset: offsets[i],
            size: sizes[i],
            pts: pts_list[i],
        });
    }
    Some(AudioTrack { asc, samples })
}

/// 从 esds 盒体（ver/flags 后由 0x03 ES_Descriptor 起）提取 AudioSpecificConfig
/// （DecoderConfigDescriptor 0x04 内嵌的 DecoderSpecificInfo 0x05 payload）。
fn parse_esds_asc(body: &[u8]) -> Option<Vec<u8>> {
    // 跳过 esds 的 version(1)+flags(3)
    let mut p = 4usize;
    let (tag, cs, ce) = read_descriptor(body, &mut p)?;
    if tag != 0x03 || ce > body.len() {
        return None;
    } // ES_Descriptor
    // ES_Descriptor 定长头：ES_ID(2) + flags(1)，随后按 flags 可选 depends(2)/url/OCR(2)
    let mut q = cs;
    if q + 3 > ce {
        return None;
    }
    q += 2; // ES_ID
    let flags = body[q];
    q += 1;
    if flags & 0x80 != 0 {
        q += 2; // streamDependenceFlag → dependsOnES_ID(2)
    }
    if flags & 0x40 != 0 {
        // URL_Flag → 以 0 结尾的字符串
        while q < ce && body[q] != 0 {
            q += 1;
        }
        q += 1;
    }
    if flags & 0x20 != 0 {
        q += 2; // OCRstreamFlag → OCR_ES_ID(2)
    }
    // 遍历 ES_Descriptor 内子描述符，找 0x04 DecoderConfigDescriptor
    while q < ce {
        let (ctag, ccs, cce) = read_descriptor(body, &mut q)?;
        if ctag == 0x04 {
            // DecoderConfigDescriptor 定长头 13 字节后为子描述符，找 0x05 DecoderSpecificInfo
            let mut z = (ccs + 13).min(cce);
            while z < cce {
                let (dtag, dcs, dce) = read_descriptor(body, &mut z)?;
                if dtag == 0x05 {
                    return Some(body[dcs..dce].to_vec());
                }
            }
            return None;
        }
    }
    None
}

/// 读一个 MPEG-4 描述符头：tag(1) + 可变长长度(1~4 字节，各 7 位、高位为续读标志)。
/// 返回 (tag, 内容起始, 内容结束)；`p` 前移到下一描述符起始。
fn read_descriptor(body: &[u8], p: &mut usize) -> Option<(u8, usize, usize)> {
    let tag = *body.get(*p)?;
    *p += 1;
    let mut len = 0usize;
    for _ in 0..4 {
        let b = *body.get(*p)?;
        *p += 1;
        len = (len << 7) | (b as usize & 0x7F);
        if b & 0x80 == 0 {
            break;
        }
    }
    let start = *p;
    let end = start.checked_add(len)?;
    if end > body.len() {
        return None;
    }
    *p = end;
    Some((tag, start, end))
}

impl<'a> Reader<'a> {
    fn i32_signed(&mut self) -> R<i32> {
        self.u32().map(|v| v as i32)
    }
}
