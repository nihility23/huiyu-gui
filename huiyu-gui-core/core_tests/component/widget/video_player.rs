#[cfg(test)]
mod tests {
    use super::*;

    /// A3/S3 门禁：Video 挂了 GPU 流层后 `present_frame` 必须走直传——
    /// 帧进层纹理、`gpu_painted_seq` 追平 frame_seq（UI tick 据此不标脏），capture 仍可读。
    #[test]
    fn present_frame_uses_gpu_stream_when_attached() {
        struct RecordingLayer { pushes: Mutex<Vec<(u32, u32)>> }
        impl StreamHandle for RecordingLayer {
            fn push_frame(&self, _rgba: &[u8], w: u32, h: u32) -> bool {
                self.pushes.lock().unwrap().push((w, h));
                true
            }
            fn set_rect(&self, _x: f32, _y: f32, _w: f32, _h: f32) {}
            fn seq(&self) -> u64 { self.pushes.lock().unwrap().len() as u64 }
        }

        let layer = Arc::new(RecordingLayer { pushes: Mutex::new(Vec::new()) });
        let shared = Arc::new(Mutex::new(VideoShared::new()));
        shared.lock().unwrap().stream_layer = Some(layer.clone() as Arc<dyn StreamHandle>);

        let rgba = Arc::new(vec![255u8; 2 * 2 * 4]);
        present_frame(&shared, &Decoded::Jpeg(rgba, 2, 2));

        assert_eq!(layer.pushes.lock().unwrap().as_slice(), &[(2, 2)], "帧应进层纹理");
        let s = shared.lock().unwrap();
        assert_eq!(s.frame_seq, 1);
        assert_eq!(s.gpu_painted_seq, 1, "GPU 帧须标记，UI tick 才不重复标脏/绘制");
        assert!(s.frame.is_some(), "capture() 仍须读到最新帧");
    }

    /// CPU 兜底门禁：未挂层时 `present_frame` 只写共享状态，gpu_painted_seq 保持 0。
    #[test]
    fn present_frame_falls_back_to_cpu_without_stream() {
        let shared = Arc::new(Mutex::new(VideoShared::new()));
        let rgba = Arc::new(vec![255u8; 2 * 2 * 4]);
        present_frame(&shared, &Decoded::Jpeg(rgba, 2, 2));
        let s = shared.lock().unwrap();
        assert_eq!(s.frame_seq, 1);
        assert_eq!(s.gpu_painted_seq, 0, "CPU 帧不得标记 GPU");
    }

    /// VP9 引擎路径 headless dump（常驻 rusty_vp9，同 dump_mjpeg 惯例，`#[ignore]`）。
    /// 前置：`huiyu-gui-example/assets/video/oceans.mp4` → ffmpeg 转 `target/oxi_dump/oceans_vp9.webm`。
    /// 运行：cargo test -p huiyu-gui-core dump_vp9 -- --nocapture --ignored
    #[test]
    #[ignore]
    fn dump_vp9() {
        use crate::media::mkv_demux;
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
            if (i < 3 || i == frames.len() / 2 || i == frames.len() - 1)
                && let Decoded::Vp9(f) = decoded
                    && let Some(rgba) = vp9_frame_to_rgba(f) {
                        let path = out_dir.join(format!("engine_f{i:03}_pts{pts}.png"));
                        if let Some(im) = image::RgbaImage::from_raw(f.width, f.height, rgba) {
                            im.save(&path).unwrap();
                            println!("dumped {} {}x{}", path.display(), f.width, f.height);
                        }
                    }
        }
        assert!(!frames.is_empty(), "VP9 应经 rusty_vp9 至少解出一帧");
    }

    /// MJPEG 引擎路径 headless dump（`#[ignore]`）：验证自写 `mkv_demux` 抽取 V_MJPEG 轨
    /// + `rusty_jpeg` 逐帧无状态解码出帧链路（**已解绑 oximedia**，默认无 feature 构建即可出帧）。
    ///   前置：`huiyu-gui-example/assets/video/oceans.mp4` → ffmpeg 转 `target/oxi_dump/oceans_mjpeg.mkv`（单 MJPEG 视频轨）。
    ///   运行：cargo test -p huiyu-gui-core dump_mjpeg -- --nocapture --ignored
    #[test]
    #[ignore]
    fn dump_mjpeg() {
        use crate::media::mkv_demux;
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
