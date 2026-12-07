//! 极简 FLV(Flash Video) 解封装器（纯 Rust，不依赖任何 C 库）。
//!
//! **专用于抽取单条 H.264(AVC) 视频轨 + 一路 AAC 音频轨**：视频逐 tag 输出一个
//! AVCC(4 字节长度前缀 NAL)载荷 + 呈现时间戳(pts，毫秒)，与 MP4 的 AVC sample 完全同构，
//! 故上层直接复用 [`crate::component::widget::video_player`] 里既有的 `parse_avc_config`/`avcc_to_annexb` +
//! `rusty_h264` 解码链；音频抽取 `AudioSpecificConfig`(ASC) + 裸 AAC access unit(无 ADTS)，
//! 与 MP4 esds 轨同构，复用 `rusty_aac`。
//!
//! 支持范围（够用即可，非通用 FLV 播放器）：
//! - 经典 FLV tag（`TagType` 8=audio / 9=video / 18=script）；script(`onMetaData`) 整体跳过。
//! - **视频仅接受 CodecID=7(AVC/H.264)**；遇其它编码（含 Enhanced-RTMP 的 H.265/AV1、VP6、
//!   Sorenson）即返回 `Err`，交上层诚实降级（不做误解码）。
//! - **音频仅接受 SoundFormat=10(AAC)**；非 AAC 音频 tag 直接跳过（视频仍可静音播放）。
//! - PTS = tag 时间戳(32 位，含 TimestampExtended 高 8 位) + 视频 CompositionTime(SI24)。
//!
//! 不支持即返回 `Err`。

type R<T> = Result<T, String>;

/// 一个媒体 sample：pts（毫秒，timescale 恒 1000）+ 载荷字节 + 是否关键帧。
/// 视频 `data` 为 AVCC(4 字节长度前缀)载荷（同 MP4 sample）；音频 `data` 为裸 AAC access unit。
#[derive(Clone)]
pub struct FlvSample {
    pub pts: i64,
    pub data: Vec<u8>,
    pub is_keyframe: bool,
}

/// 抽取出的 FLV 轨：AVC 序列头(avcC 记录) + 视频 sample 序列 + AAC 配置(ASC) + 音频 sample 序列。
pub struct FlvTrack {
    /// AVCDecoderConfigurationRecord（来自 video sequence header tag），非法/缺失时空。
    pub avcc: Vec<u8>,
    /// AudioSpecificConfig（来自 audio sequence header tag）；无音频轨时为 `None`。
    pub asc: Option<Vec<u8>>,
    /// 视频 sample（AVCC 载荷 + pts(ms) + 关键帧标记），按 pts 升序（即 tag 流顺序）。
    pub video: Vec<FlvSample>,
    /// 音频 sample（裸 AAC AU + pts(ms)）。
    pub audio: Vec<FlvSample>,
}

/// 大端 u24。
fn u24(b: &[u8], i: usize) -> Option<u32> {
    Some(((b[i] as u32) << 16) | ((b[i + 1] as u32) << 8) | b[i + 2] as u32)
}

/// 大端 u32。
fn u32_be(b: &[u8], i: usize) -> Option<u32> {
    Some(
        ((b[i] as u32) << 24)
            | ((b[i + 1] as u32) << 16)
            | ((b[i + 2] as u32) << 8)
            | b[i + 3] as u32,
    )
}

/// 24 位有符号（SI24，视频 CompositionTime）：高位为 1 时按补码扩展为 i32。
/// 调用方已保证 `i+3 <= body.len()`（video tag body 至少 5 字节方进此函数）。
fn si24(b: &[u8], i: usize) -> i32 {
    let v = ((b[i] as i32) << 16) | ((b[i + 1] as i32) << 8) | (b[i + 2] as i32);
    if v & 0x80_0000 != 0 {
        v - 0x100_0000
    } else {
        v
    }
}

/// 解封装整段 FLV 字节。失败（非 FLV、结构损坏、非 AVC 视频）返回 `Err`。
pub fn demux(data: &[u8]) -> R<FlvTrack> {
    if data.len() < 9 || &data[0..3] != b"FLV" {
        return Err("不是 FLV 文件（Header 魔数不为 'FLV'）".to_string());
    }
    // byte3=version, byte4=flags(bit0 有音频/bit2 有视频), bytes5..9=DataOffset(u32 BE，通常 9)。
    let data_offset = u32_be(data, 5).ok_or("FLV Header 过短")? as usize;
    if data_offset < 9 || data_offset > data.len() {
        return Err(format!("FLV DataOffset 非法: {data_offset}"));
    }

    let mut avcc: Vec<u8> = Vec::new();
    let mut asc: Option<Vec<u8>> = None;
    let mut video: Vec<FlvSample> = Vec::new();
    let mut audio: Vec<FlvSample> = Vec::new();

    // 首个 tag 从 DataOffset 起（跳过其前的 PreviousTagSize(0) 4 字节即包含在 DataOffset 内）。
    let mut pos = data_offset;
    loop {
        // 每个 tag：Type(1) + DataSize(3) + Timestamp(3) + TsExtended(1) + StreamID(3) + Body(DataSize)
        if pos + 11 > data.len() {
            break; // 无足够字节再解析一个 tag 头 → 结束
        }
        let tag_type = data[pos];
        let data_size = match u24(data, pos + 1) {
            Some(v) => v as usize,
            None => break,
        };
        let ts_base = match u24(data, pos + 4) {
            Some(v) => v as i64,
            None => break,
        };
        let ts_ext = data[pos + 7] as i64;
        // 32 位时间戳：高 8 位来自 TimestampExtended，低 24 位来自 Timestamp。
        let timestamp = (ts_ext << 24) | ts_base;

        let body_start = pos + 11;
        let body_end = match body_start.checked_add(data_size) {
            Some(e) if e <= data.len() => e,
            _ => break, // 载荷越界：截断/损坏，停止
        };
        let body = &data[body_start..body_end];

        match tag_type {
            9 => parse_video_tag(body, timestamp, &mut avcc, &mut video)?,
            8 => parse_audio_tag(body, timestamp, &mut asc, &mut audio),
            // 18=script(onMetaData) 及其它：跳过。
            _ => {}
        }

        // 跳过紧随其后的 PreviousTagSize(4 字节)。
        pos = body_end + 4;
    }

    if video.is_empty() || avcc.is_empty() {
        return Err("FLV 内未找到可用的 H.264(AVC) 视频轨".to_string());
    }
    Ok(FlvTrack { avcc, asc, video, audio })
}

/// 解析 video tag(0x09) 载荷：首字节 FrameType(高4)/CodecID(低4)，随后 AVC 载荷。
fn parse_video_tag(
    body: &[u8],
    timestamp: i64,
    avcc: &mut Vec<u8>,
    video: &mut Vec<FlvSample>,
) -> R<()> {
    if body.is_empty() {
        return Ok(());
    }
    let b0 = body[0];
    let frame_type = (b0 >> 4) & 0x0F;
    let codec_id = b0 & 0x0F;
    if codec_id != 7 {
        // 非 AVC（VP6/Sorenson/H.265/AV1/Enhanced-RTMP 等）：诚实报错，绝不做误解码。
        return Err(format!("FLV 视频编码非 AVC(CodecID={codec_id})，仅支持 H.264"));
    }
    // AVC 载荷：byte1=AVCPacketType, bytes2..5=CompositionTime(SI24)，byte5.. 视类型而定。
    if body.len() < 5 {
        return Ok(());
    }
    let pkt_type = body[1];
    let cts = si24(body, 2) as i64;
    let pts = timestamp + cts;
    match pkt_type {
        0 => {
            // AVC sequence header：载荷即 AVCDecoderConfigurationRecord（同 MP4 avcC）。
            *avcc = body[5..].to_vec();
        }
        1 => {
            // AVC NALU：载荷为一个或多个长度前缀 NAL（AVCC，4 字节大端前缀）。
            video.push(FlvSample {
                pts,
                data: body[5..].to_vec(),
                is_keyframe: frame_type == 1,
            });
        }
        // 2=AVC end of sequence：忽略。
        _ => {}
    }
    Ok(())
}

/// 解析 audio tag(0x08) 载荷：首字节 SoundFormat(高4)，AAC 时 byte1=AACPacketType，byte2.. 视类型。
fn parse_audio_tag(
    body: &[u8],
    timestamp: i64,
    asc: &mut Option<Vec<u8>>,
    audio: &mut Vec<FlvSample>,
) {
    if body.len() < 2 {
        return;
    }
    let sound_format = (body[0] >> 4) & 0x0F;
    if sound_format != 10 {
        // 非 AAC（MP3/nellymoser/G711 等）：跳过（视频仍可静音播放），不整体失败。
        return;
    }
    let pkt_type = body[1];
    match pkt_type {
        0 => {
            // AAC sequence header：载荷即 AudioSpecificConfig（无 ADTS）。
            *asc = Some(body[2..].to_vec());
        }
        1 => {
            // AAC raw：裸 access unit（无 ADTS 头），与 MP4 audio sample 同构。
            audio.push(FlvSample {
                pts: timestamp,
                data: body[2..].to_vec(),
                is_keyframe: false,
            });
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个最小合法 FLV：Header(9) + video seq header(伪 avcC) + 1 个 NALU(关键帧)
    /// + audio seq header(伪 ASC) + 1 个 raw AAC AU。断言 tag 计数、pts、avcc/asc 抽取。
    #[test]
    fn demux_synthetic_flv() {
        let mut d: Vec<u8> = Vec::new();
        // Header
        d.extend_from_slice(b"FLV");
        d.push(1); // version
        d.push(0x05); // flags: bit0 audio + bit2 video
        d.extend_from_slice(&9u32.to_be_bytes()); // DataOffset
        // 注：首 tag 前的 PreviousTagSize(0) 属 DataOffset 覆盖范围，直接从 offset 写 tag。

        // --- video sequence header tag (type 9)：body = [0x17, 0x00, cts(3B)=0, avcC...]
        let mut vh = vec![0x17, 0x00, 0x00, 0x00, 0x00];
        vh.extend_from_slice(&[0x01, 0x64, 0x00, 0x1E]); // 伪 avcC 前缀字节
        let mut tag = vec![9u8];
        tag.extend_from_slice(&u24_be(vh.len()));
        tag.extend_from_slice(&[0x00, 0x00, 0x00]); // ts low24 = 0
        tag.push(0x00); // ts ext
        tag.extend_from_slice(&[0x00, 0x00, 0x00]); // stream id
        tag.extend_from_slice(&vh);
        tag.extend_from_slice(&u32_be_zero());
        d.extend_from_slice(&tag);

        // --- video NALU tag (type 9, frame type 1 key, codec 7, pktType 1)：ts=1000ms
        // body = [0x17, 0x01, cts=0(3B), AVCC payload]
        let mut nv = vec![0x27, 0x01, 0x00, 0x00, 0x00]; // frame_type=2(inter)? 用 0x17=key。修正：见下
        nv[0] = 0x17; // keyframe + AVC
        let avcc_payload = vec![0x00, 0x00, 0x00, 0x02, 0x65, 0xAA]; // 4B 长度前缀 + NAL(0x65 IDR)
        nv.extend_from_slice(&avcc_payload);
        let mut tag = vec![9u8];
        tag.extend_from_slice(&u24_be(nv.len()));
        tag.extend_from_slice(&[0x00, 0x03, 0xE8]); // ts = 1000
        tag.push(0x00);
        tag.extend_from_slice(&[0x00, 0x00, 0x00]);
        tag.extend_from_slice(&nv);
        tag.extend_from_slice(&u32_be_zero());
        d.extend_from_slice(&tag);

        // --- audio sequence header tag (type 8)：body=[0xAF, 0x00, ASC(2B)]
        let ah = vec![0xAF, 0x00, 0x12, 0x10]; // AAC LC 伪 ASC
        let mut tag = vec![8u8];
        tag.extend_from_slice(&u24_be(ah.len()));
        tag.extend_from_slice(&[0x00, 0x00, 0x00]);
        tag.push(0x00);
        tag.extend_from_slice(&[0x00, 0x00, 0x00]);
        tag.extend_from_slice(&ah);
        tag.extend_from_slice(&u32_be_zero());
        d.extend_from_slice(&tag);

        // --- audio raw AU tag (type 8, pktType 1)：body=[0xAF, 0x01, AU...]
        let na = vec![0xAF, 0x01, 0xDE, 0xAD, 0xBE, 0xEF];
        let mut tag = vec![8u8];
        tag.extend_from_slice(&u24_be(na.len()));
        tag.extend_from_slice(&[0x00, 0x00, 0x20]); // ts = 32ms
        tag.push(0x00);
        tag.extend_from_slice(&[0x00, 0x00, 0x00]);
        tag.extend_from_slice(&na);
        tag.extend_from_slice(&u32_be_zero());
        d.extend_from_slice(&tag);

        let tr = demux(&d).expect("合成 FLV 解析失败");
        assert_eq!(tr.video.len(), 1, "应恰有 1 个视频 NALU");
        assert!(tr.video[0].is_keyframe);
        assert_eq!(tr.video[0].pts, 1000, "pts 应为 tag 时间戳(+cts=0)");
        assert_eq!(tr.video[0].data, avcc_payload);
        assert!(!tr.avcc.is_empty(), "应抽出 avcC");
        assert_eq!(tr.asc.as_deref(), Some(&[0x12u8, 0x10][..]), "应抽出 ASC");
        assert_eq!(tr.audio.len(), 1);
        assert_eq!(tr.audio[0].data, vec![0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(tr.audio[0].pts, 32);
    }

    /// 非 AVC 视频轨（CodecID=4/Enhanced）应诚实报错。
    #[test]
    fn reject_non_avc_video() {
        let mut d: Vec<u8> = Vec::new();
        d.extend_from_slice(b"FLV");
        d.push(1);
        d.push(0x04);
        d.extend_from_slice(&9u32.to_be_bytes());
        // video tag, codec id 4 (HEVC in classic FLV) → 应报错
        let body = vec![0x14, 0x00, 0x00, 0x00, 0x00, 0x01];
        let mut tag = vec![9u8];
        tag.extend_from_slice(&u24_be(body.len()));
        tag.extend_from_slice(&[0, 0, 0]);
        tag.push(0);
        tag.extend_from_slice(&[0, 0, 0]);
        tag.extend_from_slice(&body);
        tag.extend_from_slice(&u32_be_zero());
        d.extend_from_slice(&tag);
        assert!(demux(&d).is_err(), "非 AVC 视频应报错");
    }

    // —— 测试辅助：构造 u24 大端字节、零 u32 ——
    fn u24_be(len: usize) -> [u8; 3] {
        let v = len as u32;
        [((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8]
    }
    fn u32_be_zero() -> [u8; 4] {
        [0, 0, 0, 0]
    }
}
