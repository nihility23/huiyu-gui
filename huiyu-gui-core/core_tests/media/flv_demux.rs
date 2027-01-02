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
