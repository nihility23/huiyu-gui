#[cfg(test)]
mod tests {
    use super::{Image, SCALED_CACHE, box_resample_premultiplied, clear_scaled_cache, invalidate_scaled, invalidate_scaled_prefix};
    use std::sync::Arc;

    /// 构造一张 256×256 的线框圆图标（蓝色 #409EFF，环宽 8px，内部透明），模拟 info_blue。
    fn thin_ring_src() -> Vec<u8> {
        const S: usize = 256;
        let mut p = vec![0u8; S * S * 4];
        let (cx, cy, r_out, r_in) = (128.0f32, 128.0f32, 120.0f32, 112.0f32);
        for y in 0..S {
            for x in 0..S {
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                if d <= r_out && d >= r_in {
                    let o = (y * S + x) * 4;
                    p[o] = 0x40; p[o + 1] = 0x9E; p[o + 2] = 0xFF; p[o + 3] = 255;
                }
            }
        }
        p
    }

    /// 细线保底：256px 线框圆缩到 14px，关闭保底时线条被摊成半透明（几乎看不见），
    /// 开启后至少留下一圈可见的实心像素，且圆内部透明区不被填实。
    #[test]
    fn thin_line_downsample_keeps_visible_pixels() {
        let src = thin_ring_src();
        let (sw, sh, t) = (256usize, 256usize, 14usize);
        let plain = box_resample_premultiplied(&src, sw, sh, t, t, false);
        let kept = box_resample_premultiplied(&src, sw, sh, t, t, true);
        // 统计可见像素（alpha Channel）；保底为实心线 alpha 的 35%，阈值取保底值以下。
        let visible = |buf: &[u8]| buf.as_chunks::<4>().0.iter().filter(|p| p[3] >= 80).count();
        let v_plain = visible(&plain);
        let v_kept = visible(&kept);
        assert!(v_plain < v_kept, "保底前可见像素 {v_plain} 应少于保底后 {v_kept}");
        assert!(v_kept >= t * 2, "14px 圆环保底后至少一圈可见像素（{v_kept}）");
        // 圆心位于 (7,7)，必须在环内部、保持透明（保底不得把大面积实心区填实）
        let center_alpha = kept[(7 * t + 7) * 4 + 3];
        assert!(center_alpha < 60, "圆心应透明，实际 alpha={center_alpha}");
    }

    /// 带透明的细线图标降采样后，半透明像素的颜色必须仍是线条原色（预乘 R=G=B=A），
    /// 不得被透明像素的黑色 RGB 拉成深灰——旧实现累加直通 RGB 再平均，白色线框缩到 14px
    /// 时边缘像素变成「alpha 不低但 RGB 很暗」的黑灰轮廓（顶栏白色铃铛/人形图标即此表现）。
    #[test]
    fn transparent_thin_line_keeps_its_color_on_downsample() {
        let mut src = thin_ring_src();
        for px in src.as_chunks_mut::<4>().0 {
            if px[3] == 255 {
                px[0] = 255;
                px[1] = 255;
                px[2] = 255;
            }
        }
        let out = box_resample_premultiplied(&src, 256, 256, 14, 14, true);
        let mut checked = 0;
        for p in out.as_chunks::<4>().0 {
            let a = p[3] as i32;
            if a == 0 || a == 255 {
                continue;
            }
            for c in 0..3 {
                assert!(
                    (p[c] as i32 - a).abs() <= 1,
                    "半透明像素应保持线条原色（预乘 RGB=A），实际 rgba={p:?}"
                );
            }
            checked += 1;
        }
        assert!(checked > 0, "14px 线框圆应存在半透明边缘像素");
    }

    /// 不透明照片（alpha 恒 255）在保底开关下输出必须与关闭逐位一致，确保零回归。
    #[test]
    fn thin_line_floor_noop_for_opaque_photo() {
        let (sw, sh, t) = (64usize, 64usize, 16usize);
        let mut photo = vec![0u8; sw * sh * 4];
        for i in 0..(sw * sh) {
            photo[i * 4] = (i % 256) as u8;
            photo[i * 4 + 1] = 128;
            photo[i * 4 + 2] = 64;
            photo[i * 4 + 3] = 255;
        }
        let plain = box_resample_premultiplied(&photo, sw, sh, t, t, false);
        let kept = box_resample_premultiplied(&photo, sw, sh, t, t, true);
        assert_eq!(plain, kept, "不透明图保底开关不得改变任何像素");
    }

    /// 自绘图标入口 [`prefilter_icon`]：源图里落在两个目标像素交界处的 4px 竖线，点采样会
    /// 整条丢掉，面积平均预缩放后相邻两列各分到一半覆盖、仍清晰可见（表格打印机图标
    /// 「出纸口两侧缺失」即点采样丢线的表现）。
    #[test]
    fn prefilter_icon_keeps_lines_that_point_sampling_misses() {
        const S: usize = 256;
        let mut p = vec![0u8; S * S * 4];
        // 竖线位于 x=120..136（256→14 时每目标像素宽 18.3px，它正好骑在第 7 列边界上）
        for y in 0..S {
            for x in 120..136 {
                let o = (y * S + x) * 4;
                p[o] = 255;
                p[o + 1] = 255;
                p[o + 2] = 255;
                p[o + 3] = 255;
            }
        }
        let out = super::prefilter_icon(&p, S, S, 14, 14);
        let col_alpha = |c: usize| (0..14).map(|r| out[(r * 14 + c) * 4 + 3] as u32).sum::<u32>();
        let strongest = (0..14).map(col_alpha).max().unwrap();
        assert!(strongest >= 14 * 60, "竖线所在列应保持可见，实际 alpha 合计 {strongest}");
        // 其余列全透明：线没有糊成一片
        assert_eq!((0..14).map(col_alpha).filter(|v| *v > 0).count(), 2, "只应有相邻两列承载这条线");
    }

    /// 减细：256px、笔画 16px 宽的竖线正好对齐一个目标像素列（x=112..128），缩到 16px 不减细
    /// 时笔画占满 1 像素（alpha=255），减细后每侧收掉 2 个源像素，笔画落到 0.75px（191）。
    #[test]
    fn slimming_makes_bold_strokes_thinner() {
        const S: usize = 256;
        let mut p = vec![0u8; S * S * 4];
        for y in 0..S {
            for x in 112..128 {
                let o = (y * S + x) * 4;
                p[o] = 255;
                p[o + 1] = 255;
                p[o + 2] = 255;
                p[o + 3] = 255;
            }
        }
        let plain = super::resample_icon(&p, S, S, 16, 16, 0, true);
        let slim = super::resample_icon(&p, S, S, 16, 16, 2, true);
        let col_peak = |buf: &[u8]| (0..16).map(|c| (0..16).map(|r| buf[(r * 16 + c) * 4 + 3] as u32).sum::<u32>()).max().unwrap();
        let (a, b) = (col_peak(&plain), col_peak(&slim));
        assert_eq!(a, 16 * 255, "不减细时笔画应占满 1 像素");
        assert!(b < a * 85 / 100 && b > a * 50 / 100, "减细后笔画应变细但仍可见：{a} → {b}");
        // 不透明图 / 大图不减细：`prefilter_icon` 对不透明源逐位等于纯面积平均
        let mut photo = vec![0u8; S * S * 4];
        for i in 0..S * S {
            photo[i * 4..i * 4 + 3].copy_from_slice(&[200, 100, 50]);
            photo[i * 4 + 3] = 255;
        }
        assert_eq!(super::prefilter_icon(&photo, S, S, 16, 16), super::box_resample_premultiplied(&photo, S, S, 16, 16, false));
        // 半径按实际笔画宽度取：16px 宽 → 估得约 16、半径 2；本就纤细的线（4px）不减细。
        assert!((super::estimate_stroke_px(&p, S, S) - 16.0).abs() < 1.5);
        assert_eq!(super::slim_radius(&p, S, S, 16, 16), 2);
        let mut thin = vec![0u8; S * S * 4];
        for y in 0..S {
            for x in 112..116 {
                thin[(y * S + x) * 4 + 3] = 255;
            }
        }
        assert_eq!(super::slim_radius(&thin, S, S, 16, 16), 0, "细线图标不应被减细");
        assert_eq!(super::slim_radius(&p, S, S, 128, 128), 0, "缩小不足 8 倍不减细");
    }

    /// 空串 src 按「未指定图片」处理：`src` 保持 None（不进渲染的 Loading... 分支）、
    /// 不起后台解码线程（不产生 `资源图片加载失败 ''` 告警）。
    #[test]
    fn empty_src_is_treated_as_no_image() {
        let mut img = Image::new(0.0, 0.0, 120.0, 80.0);
        // 直接写字段而非先 set_src 真路径：避开在单测里起后台解码线程。
        img.src = Some("assets/image/huiyu.png".to_string());
        img.set_src("");
        assert_eq!(img.src, None, "绑定回推为空串时应视为无源");
        assert!(!img.load_error);
        assert!(img.decoded.borrow().is_none());

        // 纯空白同义
        let mut blank = Image::new(0.0, 0.0, 120.0, 80.0);
        blank.set_src("  ");
        assert_eq!(blank.src, None);
    }

    /// 缩放缓存的三个失效出口按路径/目录命中，不误伤别的条目；空前缀是安全空操作。
    #[test]
    fn scaled_cache_invalidation_targets_by_path() {
        let put = |path: &str, w: u32, h: u32| {
            SCALED_CACHE.lock().unwrap().insert((path.to_string(), w, h), Arc::new(vec![0u8; (w * h * 4) as usize]));
        };
        put("assets/test_scaled/a.png", 10, 10);
        put("assets/test_scaled/a.png", 20, 20);
        put("assets/test_scaled/b.png", 8, 8);
        put("assets/test_other/c.png", 8, 8);

        assert_eq!(invalidate_scaled("assets/test_scaled/missing.png"), 0, "未缓存过的路径应返回 0");
        assert_eq!(invalidate_scaled("assets/test_scaled/a.png"), 2, "同一路径的两个尺寸应一并摘掉");
        assert_eq!(invalidate_scaled_prefix("assets/test_scaled"), 1, "前缀失效只处理该目录");
        assert_eq!(invalidate_scaled_prefix("  "), 0, "空白前缀应为安全空操作");
        assert_eq!(clear_scaled_cache(), 1, "残留的 assets/test_other 由全清接手");
        assert_eq!(clear_scaled_cache(), 0, "再清一次应为空");
    }

    // ==================== ：缺省占位底色只在位图未就绪时铺 ====================

    use super::{Color, ColorStyle, DecodedImage, Render, Shape};

    /// 形状分类计数的空渲染器：本组测试只关心「画了几笔什么形状」，不校验像素。
    /// 计数用 `AtomicUsize`——[`Render`] 要求 `Send + Sync`，`Cell` 不满足。
    struct ShapeTally {
        rects: std::sync::atomic::AtomicUsize,
        images: std::sync::atomic::AtomicUsize,
        texts: std::sync::atomic::AtomicUsize,
    }

    impl ShapeTally {
        fn new() -> Self {
            use std::sync::atomic::AtomicUsize;
            Self { rects: AtomicUsize::new(0), images: AtomicUsize::new(0), texts: AtomicUsize::new(0) }
        }

        /// `(矩形笔数, 位图笔数, 文本笔数)`
        fn tally(&self) -> (usize, usize, usize) {
            use std::sync::atomic::Ordering::Relaxed;
            (self.rects.load(Relaxed), self.images.load(Relaxed), self.texts.load(Relaxed))
        }
    }

    impl Render for ShapeTally {
        fn draw_shape(&mut self, shape: Shape) {
            use std::sync::atomic::Ordering::Relaxed;
            match shape {
                Shape::Rectangle(_) => { self.rects.fetch_add(1, Relaxed); }
                Shape::Image(_) => { self.images.fetch_add(1, Relaxed); }
                Shape::Text(_) => { self.texts.fetch_add(1, Relaxed); }
                _ => {}
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 直接写入 4x4 已解码位图：`src` 保持 None，既不起后台解码线程，也不碰全局缩放缓存。
    /// `ensure_decoded_loaded` 见到 `decoded` 已有值即早退，不会把这行注入覆盖掉。
    fn with_decoded(img: &mut Image) {
        *img.decoded.borrow_mut() = Some(DecodedImage {
            data: Arc::new(vec![255u8; 4 * 4 * 4]),
            width: 4,
            height: 4,
        });
    }

    /// 回归：位图就绪且未声明 `background-color` 时不得再铺那层 `rgb(45,45,50)` 深灰，
    /// 否则圆角切图的直角与 PNG 透明像素都会把灰底渗出来；显式声明的背景与占位底语义各自不变。
    #[test]
    fn decoded_image_does_not_paint_default_backdrop() {
        use crate::component::widget::widget_trait::Widget;

        // 1) 位图就绪 + 未声明背景 ⇒ 零矩形，只有一笔位图（改造前此处必有一笔灰底矩形）
        let mut ready = Image::new(0.0, 0.0, 120.0, 80.0);
        with_decoded(&mut ready);
        let mut tally = ShapeTally::new();
        ready.render(&mut tally);
        assert_eq!(tally.tally(), (0, 1, 0), "位图已就绪且未声明背景时不应铺任何底色矩形");

        // 2) 位图就绪 + 显式声明背景 ⇒ 背景照画，与位图是否就绪无关（业务显式意图优先）
        let mut declared = Image::new(0.0, 0.0, 120.0, 80.0);
        with_decoded(&mut declared);
        declared.background_color = Some(ColorStyle::Color(Color::rgb(255, 0, 0)));
        let mut tally = ShapeTally::new();
        declared.render(&mut tally);
        assert_eq!(tally.tally(), (1, 1, 0), "显式 background-color 必须照画");

        // 3) 无源 ⇒ 占位底仍画一笔，占位语义逐位不变
        let blank = Image::new(0.0, 0.0, 120.0, 80.0);
        let mut tally = ShapeTally::new();
        blank.render(&mut tally);
        assert_eq!(tally.tally(), (1, 0, 0), "无 src 时仍应铺占位底");

        // 4) 有源但尚未解码（缓存未命中）⇒ 占位底 + `Loading...` 文本都保留
        let mut pending = Image::new(0.0, 0.0, 120.0, 80.0);
        pending.src = Some("assets/image/__never_cached__.png".to_string());
        let mut tally = ShapeTally::new();
        pending.render(&mut tally);
        assert_eq!(tally.tally(), (1, 0, 1), "位图未就绪时占位底与 Loading 文本都应保留");

        // 5) 加载失败 ⇒ 占位底 + `Load failed` 文本
        let mut failed = Image::new(0.0, 0.0, 120.0, 80.0);
        failed.src = Some("assets/image/__missing__.png".to_string());
        failed.load_error = true;
        let mut tally = ShapeTally::new();
        failed.render(&mut tally);
        assert_eq!(tally.tally(), (1, 0, 1), "加载失败仍应铺占位底并提示错误");
    }
}
