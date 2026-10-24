//! 极简 HLS(m3u8) 播放列表解析（纯 Rust，零依赖，仅文本处理）。
//!
//! 负责把 `.m3u8` 文本解析成结构，**不做任何网络取流**（取流交上层用 `hls_http`）：
//! - **Master playlist**（含 `#EXT-X-STREAM-INF`）：抽各变体的带宽与 URI，供上层择一（取最高带宽）。
//! - **Media playlist**：按 `#EXTINF` 顺序收集分片 URI（解析为绝对 URL）与各片时长；
//!   据 `#EXT-X-ENDLIST` 判定是否为点播(VOD)。**一期只支持 VOD**——无 ENDLIST 的直播由上层拒办。
//!
//! 相对 URI 依 RFC 3986 基于 playlist 的 URL 解析（复用 [`super::hls_http::resolve_url`]）。

type R<T> = Result<T, String>;

/// 解析结果。
pub enum Playlist {
    /// 主播放列表：各变体 `(带宽, 绝对 media playlist URL)`，按带宽降序。
    Master(Vec<(u64, String)>),
    /// 媒体播放列表：分片绝对 URL + 对应时长（秒）+ 是否点播(见 #EXT-X-ENDLIST)。
    Media { segments: Vec<String>, durations: Vec<f64>, is_vod: bool },
}

/// 解析一段 m3u8 文本；`base_url` 为该 playlist 自身的绝对 URL（用于解析相对引用）。
pub fn parse(text: &str, base_url: &str) -> R<Playlist> {
    if !text.contains("#EXTM3U") {
        return Err("不是有效的 m3u8（缺 #EXTM3U）".to_string());
    }

    // 先扫一遍判断 master / media。
    let is_master = text.lines().any(|l| l.trim_start().starts_with("#EXT-X-STREAM-INF"));

    if is_master {
        return parse_master(text, base_url);
    }
    parse_media(text, base_url)
}

/// 解析主播放列表：`#EXT-X-STREAM-INF:BANDWIDTH=..` 的**下一行非注释**即变体 URI。
fn parse_master(text: &str, base_url: &str) -> R<Playlist> {
    let mut variants: Vec<(u64, String)> = Vec::new();
    let mut pending_bw: Option<u64> = None;
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        if let Some(attr) = l.strip_prefix("#EXT-X-STREAM-INF") {
            // 属性形如 `:BANDWIDTH=1234,RESOLUTION=..`；先去掉前导 `:`，只取 BANDWIDTH。
            pending_bw = attr
                .trim_start_matches(':')
                .split(',')
                .find_map(|kv| kv.trim().strip_prefix("BANDWIDTH="))
                .and_then(|v| v.trim().parse::<u64>().ok());
            continue;
        }
        if l.starts_with('#') {
            continue; // 其它注释/标签行跳过
        }
        // 非注释行 = URI；消费掉一个 pending_bw。
        if let Some(bw) = pending_bw.take() {
            variants.push((bw, super::hls_http::resolve_url(base_url, l)));
        }
    }
    if variants.is_empty() {
        return Err("m3u8 主列表无 #EXT-X-STREAM-INF 变体".to_string());
    }
    // 带宽降序，上层取首个即最高码率。
    variants.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(Playlist::Master(variants))
}

/// 解析媒体播放列表：按 `#EXTINF` 顺序收集分片；判定 VOD。
fn parse_media(text: &str, base_url: &str) -> R<Playlist> {
    let mut segments: Vec<String> = Vec::new();
    let mut durations: Vec<f64> = Vec::new();
    let mut is_vod = false;
    // 遇 #EXT-X-KEY / #EXT-X-DISCONTINUITY 等本期不支持的标签时，分片仍按原样收集，
    // 加密分片会在上层解码时自然失败（诚实降级），此处不为每种标签写专门分支。
    let mut pending_dur: Option<f64> = None;
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        if l.starts_with("#EXT-X-ENDLIST") {
            is_vod = true;
            continue;
        }
        if let Some(rest) = l.strip_prefix("#EXTINF") {
            // 形如 `:5.00,` 或 `:5.00 title`：取逗号前的数值。
            let num = rest
                .trim_start_matches(':')
                .split(',')
                .next()
                .unwrap_or("")
                .split_whitespace()
                .next()
                .unwrap_or("");
            pending_dur = num.parse::<f64>().ok();
            continue;
        }
        if l.starts_with('#') {
            continue; // 其它注释/标签
        }
        // 分片 URI。
        segments.push(super::hls_http::resolve_url(base_url, l));
        durations.push(pending_dur.take().unwrap_or(0.0));
    }
    if segments.is_empty() {
        return Err("m3u8 媒体列表无分片".to_string());
    }
    Ok(Playlist::Media { segments, durations, is_vod })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_media_vod() {
        let text = "#EXTM3U\n#EXT-X-TARGETDURATION:10\n#EXTINF:9.0,\nseg0.ts\n#EXTINF:8.5,title\nseg1.ts\n#EXT-X-ENDLIST\n";
        match parse(text, "http://h/p/index.m3u8").unwrap() {
            Playlist::Media { segments, durations, is_vod } => {
                assert!(is_vod);
                assert_eq!(segments.len(), 2);
                assert_eq!(segments[0], "http://h/p/seg0.ts");
                assert_eq!(segments[1], "http://h/p/seg1.ts");
                assert!((durations[0] - 9.0).abs() < 1e-6);
                assert!((durations[1] - 8.5).abs() < 1e-6);
            }
            _ => panic!("应为媒体列表"),
        }
    }

    #[test]
    fn parse_media_live_has_no_endlist() {
        let text = "#EXTM3U\n#EXTINF:9.0,\nseg0.ts\n";
        match parse(text, "http://h/index.m3u8").unwrap() {
            Playlist::Media { is_vod, .. } => assert!(!is_vod),
            _ => panic!("应为媒体列表"),
        }
    }

    #[test]
    fn parse_master_picks_highest_bandwidth_first() {
        let text = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=500000,RESOLUTION=640x360\nlow.m3u8\n#EXT-X-STREAM-INF:BANDWIDTH=2000000\nhigh.m3u8\n";
        match parse(text, "http://h/master.m3u8").unwrap() {
            Playlist::Master(v) => {
                assert_eq!(v.len(), 2);
                assert_eq!(v[0].0, 2000000, "最高带宽应排首位");
                assert_eq!(v[0].1, "http://h/high.m3u8");
            }
            _ => panic!("应为主列表"),
        }
    }
}
