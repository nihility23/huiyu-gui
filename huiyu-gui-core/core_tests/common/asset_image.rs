#[cfg(test)]
const DECODE_CACHE_BUDGET: usize = 3 * 1024 * 1024;
#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::png::PngEncoder;

    /// 造一枚纯色 PNG 字节（2×2，便于断言首像素）。
    ///
    /// 走 `PngEncoder`（`image` 的 `png` 特性本就随默认开启，框架自身加载 PNG 依赖它），
    /// 不用 `ImageBuffer::save_to_memory`——那个入口在本版本的 `image` 里并未对内暴露。
    fn png_bytes(pixel: [u8; 4]) -> Vec<u8> {
        use image::ImageEncoder as _;
        let pixels = pixel.to_vec().repeat(2 * 2);
        let mut out = Vec::new();
        PngEncoder::new(&mut out)
            .write_image(&pixels, 2, 2, image::ExtendedColorType::Rgba8)
            .expect("PNG 编码应成功");
        out
    }

    /// 本模块单测的**串行闸**（只锁测试，不动生产代码）。
    ///
    /// `invalidate*` / `clear_all` 会递增**进程级** `CACHE_EPOCH`，而 [`load_rgba`] 只回写
    /// 「解码期间世代号没变」的结果。两条用例并行时，A 的失效会把 B 正在解码的那张图
    /// 挡在缓存外，B 随后断言「缓存里应有它」就假失败（实测：全量跑时
    /// `invalidate_prefix_clears_only_that_directory` 偶发报错、单跑即绿）。
    /// **路径各自独占并不能隔离世代号**，故凡会 bump 世代的用例一律先取本闸。
    static CACHE_TEST_LOCK: Mutex<()> = Mutex::new(());

    /// 本测试独占的临时文件（路径按时间戳唯一；世代号的并行干扰另由 [`CACHE_TEST_LOCK`] 隔离）。
    fn temp_png(tag: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        p.push(format!("huiyu_asset_image_{tag}_{stamp}.png"));
        p
    }

    /// 同名覆盖不失效则永远读到旧图；显式 `invalidate` 后才重读磁盘（的验收）。
    #[test]
    fn same_path_stays_stale_until_invalidate() {
        let _serial = CACHE_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let file = temp_png("stale");
        let key = file.to_string_lossy().replace('\\', "/");
        std::fs::write(&file, png_bytes([255, 0, 0, 255])).expect("写红图失败");

        let first = load_rgba(&key).expect("红图应解码成功");
        assert_eq!(&first.data[..4], &[255, 0, 0, 255], "首像素应为红");
        assert!(cached_paths().contains(&key), "解码结果应进全局缓存");

        // 同名覆盖成纯蓝：缓存只认路径，故仍拿到旧解码结果（这就是  描述的陷阱）。
        std::fs::write(&file, png_bytes([0, 0, 255, 255])).expect("写蓝图失败");
        let stale = load_rgba(&key).expect("覆盖后仍应解码成功");
        assert_eq!(&stale.data[..4], &[255, 0, 0, 255], "未失效时应当仍是红（陈旧命中）");

        let removed = invalidate(&key);
        assert!(removed >= 1, "失效至少应摘掉一条解码缓存，实测 {removed}");
        assert!(!cached_paths().contains(&key), "失效后不应再命中该路径");

        let fresh = load_rgba(&key).expect("失效后应能重新解码");
        assert_eq!(&fresh.data[..4], &[0, 0, 255, 255], "失效后应读到覆盖后的蓝");

        invalidate(&key);
        let _ = std::fs::remove_file(&file);
    }

    /// 前缀失效按目录命中，且不误伤别的路径；空前缀是安全空操作。
    #[test]
    fn invalidate_prefix_clears_only_that_directory() {
        let _serial = CACHE_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let dir = std::env::temp_dir().join(format!(
            "huiyu_asset_prefix_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("建临时目录失败");
        let kept_dir = std::env::temp_dir().join(format!(
            "huiyu_asset_kept_{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&kept_dir).expect("建临时目录失败");

        let a = dir.join("a.png");
        let b = dir.join("b.png");
        let keep = kept_dir.join("keep.png");
        std::fs::write(&a, png_bytes([10, 20, 30, 255])).unwrap();
        std::fs::write(&b, png_bytes([40, 50, 60, 255])).unwrap();
        std::fs::write(&keep, png_bytes([70, 80, 90, 255])).unwrap();

        let ka = a.to_string_lossy().replace('\\', "/");
        let kb = b.to_string_lossy().replace('\\', "/");
        let kk = keep.to_string_lossy().replace('\\', "/");
        assert!(load_rgba(&ka).is_some() && load_rgba(&kb).is_some() && load_rgba(&kk).is_some());

        assert_eq!(invalidate_prefix(""), 0, "空前缀必须是空操作");
        let prefix = dir.to_string_lossy().replace('\\', "/");
        let removed = invalidate_prefix(&prefix);
        assert!(removed >= 2, "该目录下两条都应被摘掉，实测 {removed}");
        let paths = cached_paths();
        assert!(!paths.contains(&ka) && !paths.contains(&kb), "目录内两条应已失效");
        assert!(paths.contains(&kk), "目录外的路径不应被误伤");

        invalidate_prefix(&prefix);
        invalidate_prefix(&kept_dir.to_string_lossy().replace('\\', "/"));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&kept_dir);
    }

    /// 超预算即按 FIFO 淘汰最久未插入的一条（单测预算压到 3 MB，故 4×1 MB 就能触发）。
    #[test]
    fn decode_cache_evicts_fifo_over_budget() {
        let mut store = DecodeCacheStore::default();
        let blob = || Arc::new(vec![7u8; 1024 * 1024]);
        for i in 0..4 {
            store.insert(format!("p{i}.png"), blob(), 2, 2);
        }
        let paths = store.paths();
        assert_eq!(paths, vec!["p1.png", "p2.png", "p3.png"], "队首 p0 应被 FIFO 淘汰");
        assert!(store.total_bytes <= DECODE_CACHE_BUDGET, "占用字节必须回到预算内");

        // 同键覆盖不重复入队，也不虚增字节。
        let before = store.total_bytes;
        store.insert("p1.png".into(), blob(), 2, 2);
        assert_eq!(store.total_bytes, before, "覆盖同键不应改变占用");
        assert_eq!(store.paths().len(), 3);

        assert_eq!(store.drop_matching(|k| k.starts_with("p1")), 1);
        assert_eq!(store.drop_matching(|_| true), 2, "全清应摘掉剩余两条");
        assert_eq!(store.total_bytes, 0, "全清后占用字节应归零");
    }

    /// 空路径是「未指定图片」的合法状态：静默返回 None，不碰 AssetProvider。
    /// 回归场景：未截屏时 `src: {{screenshot_path}}` 绑到空串，旧实现每帧刷一条
    /// `资源图片加载失败 ''` 告警。
    #[test]
    fn empty_path_returns_none_without_touching_provider() {
        for p in ["", "   ", "\t\n"] {
            assert!(load_rgba(p).is_none(), "空路径 {p:?} 应返回 None");
            assert!(peek_rgba(p).is_none());
        }
        // 未因空路径记过失败告警（去重集合里不应出现空串）
        assert!(!WARNED_PATHS.lock().unwrap().contains(""));
    }

    /// 同一路径的重复失败只告警一次：第二次应落进 debug 分支（即集合已含该路径）。
    #[test]
    fn repeated_failure_is_deduplicated() {
        let missing = "__huiyu_test_missing_asset__.png";
        assert!(load_rgba(missing).is_none());
        let set = WARNED_PATHS.lock().unwrap();
        assert!(set.contains(missing), "首次失败应登记路径以供后续去重");
    }

    /// SVG 源探测：后缀 `.svg` 直接认；无后缀时按前缀嗅探（容许 BOM 与前导空白）。
    #[test]
    fn svg_source_detected_by_suffix_and_sniff() {
        assert!(is_svg_source("assets/image/icons/star.svg", b""), "后缀即判据");
        assert!(is_svg_source("noext", br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#));
        assert!(is_svg_source("noext", b"\xEF\xBB\xBF\n  <svg/>"), "BOM + 空白后仍应命中");
        assert!(is_svg_source("noext", br#"<?xml version="1.0"?><svg/>"#));
        assert!(!is_svg_source("a.png", &png_bytes([1, 2, 3, 4])), "PNG 头不得误判");
        assert!(!is_svg_source("empty", b""), "空内容不是 SVG");
    }

    /// 矢量放大到最小边长 96：24 视口的小图标不会因 `width: 14px` 直接糊掉。
    #[test]
    fn svg_decodes_upscaled_to_min_edge() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">
            <rect x="0" y="0" width="24" height="24" fill="#FF0000"/>
        </svg>"##;
        let (data, w, h) = decode_svg_rgba(svg).expect("24×24 SVG 应可光栅化");
        assert_eq!((w, h), (96, 96), "长边 24 < 96，应放大到 96（advice §1 的 min edge）");
        assert_eq!(data.len(), (w * h * 4) as usize, "RGBA 字节数应与尺寸一致");
        let i = ((h / 2 * w + w / 2) * 4) as usize;
        assert_eq!(&data[i..i + 4], &[255, 0, 0, 255], "中心应为纯红不透明");
    }

    /// **预乘 → 非预乘的逆运算必须真的做了**：resvg 的 `Pixmap` 是预乘的，而下游
    /// （`tint` / 缩放 / 后端 `draw_image`）全都按 `to_rgba8()` 的非预乘口径消费。
    /// 半透明像素的 RGB 若仍是被乘过的值，换色会发暗——这里用 `fill-opacity: .5` 钉住。
    #[test]
    fn svg_output_is_demultiplied() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24">
            <rect width="24" height="24" fill="#FF0000" fill-opacity="0.5"/>
        </svg>"##;
        let (data, w, h) = decode_svg_rgba(svg).expect("半透明 SVG 应可光栅化");
        let i = ((h / 2 * w + w / 2) * 4) as usize;
        let (r, a) = (data[i], data[i + 3]);
        assert!((100..=160).contains(&a), "alpha 应约 128，实测 {a}");
        assert_eq!(r, 255, "RGB 必须已去预乘（预乘实现会退化到约 128），实测 {r}");
    }

    /// 端到端：磁盘上的 `.svg` 走 `load_rgba` 与 PNG 完全同一条缓存/失败路径。
    #[test]
    fn load_rgba_reads_svg_from_disk() {
        let _serial = CACHE_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let mut file = temp_png("svg");
        file.set_extension("svg");
        let key = file.to_string_lossy().replace('\\', "/");
        std::fs::write(
            &file,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24">
                 <circle cx="12" cy="12" r="10" fill="#00FF00"/>
               </svg>"##,
        )
        .expect("写 SVG 失败");

        let d = load_rgba(&key).expect("磁盘 SVG 应解码成功");
        assert_eq!((d.width, d.height), (96, 96), "同 PNG 口径放大到最小边长");
        assert!(cached_paths().contains(&key), "SVG 解码结果也应进同一份全局缓存");

        invalidate(&key);
        let _ = std::fs::remove_file(&file);
    }

    /// 失效同时清掉失败告警登记：否则「先失败 → 补上坏文件 → 又写坏」这条路再出问题就再也刷不出 warn。
    #[test]
    fn invalidate_resets_failure_dedup() {
        let _serial = CACHE_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let missing = "__huiyu_test_missing_warn_reset__.png";
        assert!(load_rgba(missing).is_none());
        assert!(WARNED_PATHS.lock().unwrap().contains(missing));
        invalidate(missing);
        assert!(!WARNED_PATHS.lock().unwrap().contains(missing), "失效应连带清掉告警去重登记");
    }

    /// 端到端钉住「`src` 写远程 `http://` 图源」这条链路：走内置 HTTP 客户端取字节 → 与本地
    /// 文件同一条解码管线 → 按 URL 为键进同一份全局缓存。用一次性回环服务器，不依赖外网。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn load_rgba_fetches_remote_http_url() {
        let _serial = CACHE_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let body = png_bytes([12, 34, 56, 255]);
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("回环端口 bind");
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                use std::io::{Read, Write};
                let mut sink = [0u8; 512];
                let _ = stream.read(&mut sink); // 请求头读完即可，内容不参与判定
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            }
        });

        let url = format!("http://127.0.0.1:{port}/remote.png");
        let d = load_rgba(&url).expect("http 图源应取回字节并解码成功");
        assert_eq!((d.width, d.height), (2, 2), "与本地 PNG 同一条解码管线");
        assert_eq!(&d.data[..4], &[12, 34, 56, 255], "首像素应为回环服务器给的那张图");
        assert!(cached_paths().contains(&url), "远程图同样按 URL 串为键进解码缓存");
        assert!(peek_rgba(&url).is_some(), "第二次应命中缓存而不再取流");

        invalidate(&url);
    }
}
