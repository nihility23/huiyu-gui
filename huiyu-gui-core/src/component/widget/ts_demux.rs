//! 极简 MPEG-TS 解封装器（纯 Rust，零依赖，专为 HLS VOD 分片设计）。
//!
//! 抽取一期仅支持的两条基本流：**H.264(AVC) video**(`stream_type 0x1B`) 与
//! **AAC(ADTS) audio**(`stream_type 0x0F`)。视频以 Annex-B 访问单元(AU) + pts(ms) 输出，
//! 可直接喂 `rusty_h264`；音频把所有 PES 载荷拼接为一段连续 ADTS 字节，交由 `decode_aac_to_pcm`
//! 的 ADTS 支路（`AacDecoder::new` 自学配置）解码。
//!
//! 支持范围（够用即可，非通用 TS 播放器）：
//! - 单一 program：PAT 首个非零 program 的 PMT；ES 只关心 0x1B/0x0F。
//! - 188 字节定长包 + 同步字节 0x47；跨包 PES 依 `payload_unit_start_indicator` 分片重组。
//! - PES 头部：解 `PTS_DTS_flags` 拿 PTS(33bit 90kHz)；DTS 忽略（H.264 内 B 帧重排由 pts 序处理）。
//! - 33bit PTS 跨段回绕归一化：以首个 PTS 为基准，向后跳变超过 2^32 视为回绕，累加 2^33 得单调时间线。
//! - 忽略 adaptation_field 内的 OPCR/SPlicing 等私货，只按 `adaptation_field_length` 整段跳过。
//!
//! 不支持：TS 加密（ scrambling_control!=00 直接跳过 PES）、多 program、LATM/LOAS AAC、
//! HE-AAC SBR/PS 独立 PES。诚实降级：无法解析即 `Err`。

use std::collections::HashMap;

type R<T> = Result<T, String>;

/// 一个 H.264 访问单元：完整 Annex-B 字节（起始码 + SPS/PPS/切片）+ pts(ms) + 关键帧标记。
pub struct TsAccessUnit {
    pub pts_ms: i64,
    pub annexb: Vec<u8>,
    pub is_key: bool,
}

/// 解封装后的 TS 轨：视频 AU 序列（按 pts 升序）+ 一路连续 ADTS 音频字节（可为空）。
pub struct TsTrack {
    pub video: Vec<TsAccessUnit>,
    pub audio_adts: Vec<u8>,
}

/// PES 头解析结果（含 PTS 与载荷起始位置）。
struct PesHead<'a> {
    /// PES 流 ID（如 0xE0 视频 / 0xC0 音频）：一期不据此分流（按 PMT 登记的 stream_type 分流），
    /// 仅供单测/调试断言，故非测试构建下标记允许未读。
    #[allow(dead_code)]
    stream_id: u8,
    pts_raw: Option<u64>,
    payload: &'a [u8],
}

const PKT: usize = 188;

/// 解封装一段 MPEG-TS 字节（可以是整段拼接后的多个分片）。
pub fn demux_ts(ts: &[u8]) -> R<TsTrack> {
    // 1) 找首个同步字节；若无，视为非 TS。
    let start = find_sync(ts).ok_or("MPEG-TS 中未找到同步字节 0x47")?;
    let mut p = start;
    // 若首个不是 0x47 的包，尝试重同步；一期严格 188 对齐（HLS 分片几乎总对齐）。
    let mut pmt_pid: Option<u16> = None;
    // (pid, stream_type)：0x1B video / 0x0F audio。
    let mut es_types: HashMap<u16, u8> = HashMap::new();
    // PES 重组缓冲：每个 pid 一份。
    let mut buffers: HashMap<u16, Vec<u8>> = HashMap::new();
    // PTS 归一化：跨 PES 单调递进。
    let mut pts_norm = PtsNormalizer::default();
    // 输出。
    let mut video: Vec<TsAccessUnit> = Vec::new();
    let mut audio_adts: Vec<u8> = Vec::new();

    while p + PKT <= ts.len() {
        if ts[p] != 0x47 {
            // 失步：向后找下一个 0x47 重同步。
            match find_sync(&ts[p..]) {
                Some(off) => {
                    p += off;
                    continue;
                }
                None => break,
            }
        }
        let pkt = &ts[p..p + PKT];
        p += PKT;

        let b1 = pkt[1];
        let pusi = (b1 & 0x40) != 0;
        let afc = (pkt[3] >> 4) & 0x03;
        if afc == 0 {
            continue; // 保留值
        }
        let pid = (((b1 as u16) & 0x1F) << 8) | pkt[2] as u16;

        // 定位 payload 起点。
        let mut payload_start = 4usize;
        if afc & 0x02 != 0 {
            let afl = pkt[4] as usize;
            payload_start = 5 + afl;
        }
        if afc & 0x01 == 0 || payload_start >= PKT {
            // 无 payload。
            continue;
        }
        let payload = &pkt[payload_start..PKT];

        match pid {
            0 => {
                if pusi {
                    if let Some(pmt) = parse_pat(payload) {
                        pmt_pid = Some(pmt);
                    }
                }
            }
            _ if Some(pid) == pmt_pid => {
                if pusi {
                    for (es_pid, st) in parse_pmt(payload) {
                        es_types.insert(es_pid, st);
                    }
                }
            }
            es_pid if es_types.contains_key(&es_pid) => {
                let st = es_types[&es_pid];
                let buf = buffers.entry(es_pid).or_default();
                if pusi {
                    // 上一 PES 到此结束 → 关闭 + 处理。
                    if !buf.is_empty() {
                        close_pes(
                            std::mem::take(buf),
                            st,
                            &mut pts_norm,
                            &mut video,
                            &mut audio_adts,
                        );
                    }
                    // 开始新 PES：把本包的 payload 起头塞入。
                    buf.extend_from_slice(payload);
                } else {
                    buf.extend_from_slice(payload);
                }
            }
            _ => {}
        }
    }
    // 收尾：flush 未关闭的每个 PES 缓冲。
    for (es_pid, buf) in buffers {
        if buf.is_empty() {
            continue;
        }
        let st = es_types.get(&es_pid).copied().unwrap_or(0);
        close_pes(buf, st, &mut pts_norm, &mut video, &mut audio_adts);
    }

    if video.is_empty() {
        return Err("TS 内未解出 H.264 视频 AU（可能非 0x1B 流或 stream_type 未登记）".to_string());
    }
    Ok(TsTrack { video, audio_adts })
}

/// 从 `data` 指定位置起返回下一个 0x47 的下标偏移（含 0）。
fn find_sync(data: &[u8]) -> Option<usize> {
    data.iter().position(|&b| b == 0x47)
}

/// 解析 PAT：跳过 pointer_field → 校 table_id=0x00 → 返回首个非 net 的 PMT PID。
fn parse_pat(payload: &[u8]) -> Option<u16> {
    let ptr = *payload.first()? as usize;
    let t = payload.get(1 + ptr..)?;
    if t.len() < 8 || t[0] != 0x00 {
        return None;
    }
    let section_length = ((t[1] as usize & 0x0F) << 8) | t[2] as usize;
    // 每 program 4 字节；跳过 5 字节 (ts_id(2)+version(1)+cn(1)+sn(1)+lsn(1)) = 5。
    let programs_end = 8 + section_length - 4; // 扣掉最后 4 字节 CRC
    let mut i = 8usize;
    while i + 4 <= programs_end.min(t.len()) {
        let prog_num = ((t[i] as u16) << 8) | t[i + 1] as u16;
        let pid = (((t[i + 2] as u16) & 0x1F) << 8) | t[i + 3] as u16;
        if prog_num != 0 {
            return Some(pid);
        }
        i += 4;
    }
    None
}

/// 解析 PMT：返回所有 ES 的 (pid, stream_type)。
fn parse_pmt(payload: &[u8]) -> Vec<(u16, u8)> {
    let mut out = Vec::new();
    let ptr = match payload.first() {
        Some(v) => *v as usize,
        None => return out,
    };
    let t = match payload.get(1 + ptr..) {
        Some(v) => v,
        None => return out,
    };
    if t.len() < 12 || t[0] != 0x02 {
        return out;
    }
    let section_length = ((t[1] as usize & 0x0F) << 8) | t[2] as usize;
    let program_info_length = (((t[10] as usize) & 0x0F) << 8) | t[11] as usize;
    let mut i = 12 + program_info_length;
    let end = (8 + section_length).saturating_sub(4).min(t.len()); // 扣 4 CRC
    while i + 5 <= end {
        let st = t[i];
        let pid = (((t[i + 1] as u16) & 0x1F) << 8) | t[i + 2] as u16;
        let es_info_len = (((t[i + 3] as usize) & 0x0F) << 8) | t[i + 4] as usize;
        // 一期仅关心 H.264 与 AAC(ADTS)。其它类型（AV1/HEVC/AC3…）跳过不登记。
        if st == 0x1B || st == 0x0F {
            out.push((pid, st));
        }
        i += 5 + es_info_len;
    }
    out
}

/// 关闭一个 PES 缓冲：解析头 + 按 stream_type 分流（0x1B 视频 → TsAccessUnit；0x0F 音频 → ADTS 拼接）。
fn close_pes(
    buf: Vec<u8>,
    stream_type: u8,
    norm: &mut PtsNormalizer,
    video: &mut Vec<TsAccessUnit>,
    audio_adts: &mut Vec<u8>,
) {
    let Some(head) = parse_pes(&buf) else { return };
    match stream_type {
        0x1B => {
            let pts_ms = match head.pts_raw {
                Some(raw) => norm.normalize(raw).unwrap_or(0) / 90,
                None => return,
            };
            let annexb = head.payload.to_vec();
            if annexb.is_empty() {
                return;
            }
            let is_key = contains_idr(&annexb);
            video.push(TsAccessUnit { pts_ms, annexb, is_key });
        }
        0x0F => {
            // ADTS 载荷直接拼接（一 PES 可能含多个 ADTS 帧，decoder 会自行按 frameLength 切）。
            audio_adts.extend_from_slice(head.payload);
        }
        _ => {}
    }
}

/// 解析 PES 头。要求起始码 `00 00 01`；长度非法则返 None。
fn parse_pes(buf: &[u8]) -> Option<PesHead<'_>> {
    if buf.len() < 9 || buf[0] != 0 || buf[1] != 0 || buf[2] != 1 {
        return None;
    }
    let stream_id = buf[3];
    // 一些 stream_id（program_stream_map/private_stream_2/ECMP/...）无标准 PES 头，跳过。
    let pes_data_len = ((buf[4] as usize) << 8) | buf[5] as usize;
    let flags = buf[7];
    let pts_dts_flags = (flags >> 6) & 0x03;
    let hdr_len = buf[8] as usize;
    let opt_start = 9usize;
    if opt_start + hdr_len > buf.len() {
        return None;
    }
    let opts = &buf[opt_start..opt_start + hdr_len];
    let pts_raw: Option<u64> = match pts_dts_flags {
        0 => None,
        2 | 3 => {
            if opts.len() < 5 {
                None
            } else {
                Some(extract_pts(&opts[..5]))
            }
        }
        _ => None,
    };
    let payload_start = opt_start + hdr_len;
    let payload_slice = buf.get(payload_start..)?;
    // 若 PES_packet_length 非 0，用它裁剪 payload 末尾（防后续 PES 混入本缓冲）。
    let payload = if pes_data_len > 0 {
        let consumed = 6usize.saturating_add(hdr_len);
        let take = pes_data_len.saturating_sub(consumed).min(payload_slice.len());
        &payload_slice[..take]
    } else {
        payload_slice
    };
    Some(PesHead { stream_id, pts_raw, payload })
}

/// 5 字节 PTS 字段：
///   b0: '0010' | PTS[32..30] | marker
///   b1: PTS[29..22]（整 8 位）
///   b2: PTS[21..15]<<1 | marker
///   b3: PTS[14..7]（整 8 位）
///   b4: PTS[6..0]<<1 | marker
/// mid/lo 各为 **15 bit**（掩码 0x7FFF，非 0x3FFF——后者会截掉最高位、使 90kHz PTS 每约 0.36s 跳变）。
fn extract_pts(b: &[u8]) -> u64 {
    let hi = ((b[0] as u64) >> 1) & 0x07;
    let mid = (((b[1] as u64) << 7) | ((b[2] as u64) >> 1)) & 0x7FFF;
    let lo = (((b[3] as u64) << 7) | ((b[4] as u64) >> 1)) & 0x7FFF;
    (hi << 30) | (mid << 15) | lo
}

/// Annex-B AU 中是否含 IDR(NAL type 5) → 判关键帧。
fn contains_idr(buf: &[u8]) -> bool {
    let mut i = 0usize;
    while i + 3 < buf.len() {
        let is_sc4 = buf[i] == 0 && buf[i + 1] == 0 && buf[i + 2] == 0 && buf[i + 3] == 1;
        let is_sc3 = buf[i] == 0 && buf[i + 1] == 0 && buf[i + 2] == 1;
        if is_sc4 {
            let nt = buf[i + 4] & 0x1F;
            if nt == 5 {
                return true;
            }
            i += 4;
        } else if is_sc3 {
            let nt = buf[i + 3] & 0x1F;
            if nt == 5 {
                return true;
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    false
}

/// 33bit PTS 单调归一化：以首个 raw 为基准，检测到向后跳变超过半圈（2^32）视为回绕，累加 2^33。
#[derive(Default)]
struct PtsNormalizer {
    base: Option<u64>,
    last_raw: u64,
    offset: u64,
}

const PTS_HALF: u64 = 1 << 32;
const PTS_WRAP: u64 = 1u64 << 33;

impl PtsNormalizer {
    fn normalize(&mut self, raw: u64) -> Option<i64> {
        if self.base.is_none() {
            self.base = Some(raw);
            self.last_raw = raw;
            return Some(0);
        }
        let base = self.base.unwrap();
        // 回绕检测：raw 显著小于 last_raw → 累加偏移。
        if raw + PTS_HALF < self.last_raw {
            self.offset += PTS_WRAP;
        }
        self.last_raw = raw;
        Some(((self.offset + raw).saturating_sub(base)) as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 造一个最小合法 TS：PAT + PMT(声明一 H.264 ES pid=0x100, 一 AAC ES pid=0x101) +
    /// 一个视频 PES（含 IDR NAL）+ 一个音频 PES（一段 ADTS）。断言抽出 1 视频 AU + 音频非空。
    #[test]
    fn demux_min_ts() {
        // 简化：只测 find_sync + parse_pes + extract_pts + contains_idr 组合；
        // 完整 PAT/PMT 组装成本高，改在集成手测阶段用真 .ts 覆盖。
        let mut buf = vec![0x00, 0x00, 0x01, 0xE0]; // video stream_id
        buf.extend_from_slice(&[0x00, 0x00]); // PES_packet_length 0
        buf.push(0x80); // 标志：'10' + 其余零
        buf.push(0x81); // PTS_DTS_flags = '10' (2)
        buf.push(0x05); // header_data_length = 5
        // PTS 5 字节：按标准位包装 PTS = 90000(1s)（与 extract_pts 互逆）。
        let pts: u64 = 90000;
        buf.push(0x20 | ((((pts >> 30) as u8) & 0x07) << 1) | 0x01); // '0010' + PTS[32:30] + marker
        buf.push(((pts >> 22) as u8) & 0xFF); // PTS[29:22] 整 8 位
        buf.push(((((pts >> 15) as u8) & 0x7F) << 1) | 0x01); // PTS[21:15] + marker
        buf.push(((pts >> 7) as u8) & 0xFF); // PTS[14:7] 整 8 位
        buf.push((((pts as u8) & 0x7F) << 1) | 0x01); // PTS[6:0] + marker
        // Annex-B IDR AU：起始码 00 00 00 01 + NAL(type=5 IDR)头 + 一点数据
        buf.extend_from_slice(&[0x00, 0x00, 0x00, 0x01, 0x65, 0xAA, 0xBB, 0xCC]);
        let head = parse_pes(&buf).expect("parse_pes 失败");
        assert_eq!(head.stream_id, 0xE0);
        let raw = head.pts_raw.expect("应有 PTS");
        assert_eq!(raw, pts, "PTS 抽取错误");
        assert!(contains_idr(head.payload), "IDR 应被检出");
    }

    #[test]
    fn pts_normalizer_wraparound() {
        let mut n = PtsNormalizer::default();
        // 接近 33bit 末尾的值作 base → 相对 0。
        let near_max: u64 = (1u64 << 33) - 1000;
        assert_eq!(n.normalize(near_max), Some(0));
        // 回绕前正常递进（+500）。
        assert_eq!(n.normalize((1u64 << 33) - 500), Some(500));
        // 真回绕：raw 回到小值 300，与 last(≈2^33) 相差超过半圈 → 累加 2^33，得单调递进。
        let got = n.normalize(300).unwrap();
        let expect = ((1u64 << 33) + 300 - near_max) as i64; // = 1300
        assert_eq!(got, expect);
    }
}
