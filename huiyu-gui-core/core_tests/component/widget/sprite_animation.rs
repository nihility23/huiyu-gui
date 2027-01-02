#[cfg(test)]
mod tests {
    use super::*;

    /// 2×2 像素：左上红、右上绿、左下蓝、右下黄（RGBA）。
    fn four_pixels() -> Vec<u8> {
        vec![
            255, 0, 0, 255, 0, 255, 0, 255,
            0, 0, 255, 255, 255, 255, 0, 255,
        ]
    }

    fn px(buf: &[u8], i: usize) -> [u8; 4] {
        [buf[i * 4], buf[i * 4 + 1], buf[i * 4 + 2], buf[i * 4 + 3]]
    }

    #[test]
    fn grid_frame_rect_picks_each_quadrant() {
        // 8×8 图按 2×2 切 ⇒ 每格 4×4，帧号按行优先映射。
        assert_eq!(grid_frame_rect(8, 8, 2, 2, 0), Some((0, 0, 4, 4)));
        assert_eq!(grid_frame_rect(8, 8, 2, 2, 1), Some((4, 0, 4, 4)));
        assert_eq!(grid_frame_rect(8, 8, 2, 2, 2), Some((0, 4, 4, 4)));
        assert_eq!(grid_frame_rect(8, 8, 2, 2, 3), Some((4, 4, 4, 4)));
        // 越界帧按行/列取模回落，且不 panic。
        assert_eq!(grid_frame_rect(8, 8, 2, 2, 4), Some((0, 0, 4, 4)));
        // 图比网格还小 ⇒ 无有效子矩形。
        assert_eq!(grid_frame_rect(1, 8, 2, 2, 0), None);
    }

    #[test]
    fn crop_and_flip_swap_pixels_as_expected() {
        let data = four_pixels();
        let whole = (0, 0, 2, 2);
        let plain = crop_and_flip_rgba(&data, 2, 2, whole, false, false).unwrap();
        assert_eq!(px(&plain, 0), [255, 0, 0, 255]);
        assert_eq!(px(&plain, 1), [0, 255, 0, 255]);
        assert_eq!(px(&plain, 2), [0, 0, 255, 255]);
        assert_eq!(px(&plain, 3), [255, 255, 0, 255]);

        let h = crop_and_flip_rgba(&data, 2, 2, whole, true, false).unwrap();
        assert_eq!(px(&h, 0), [0, 255, 0, 255]);
        assert_eq!(px(&h, 1), [255, 0, 0, 255]);
        assert_eq!(px(&h, 2), [255, 255, 0, 255]);
        assert_eq!(px(&h, 3), [0, 0, 255, 255]);

        let v = crop_and_flip_rgba(&data, 2, 2, whole, false, true).unwrap();
        assert_eq!(px(&v, 0), [0, 0, 255, 255]); // 左上 ← 原左下
        assert_eq!(px(&v, 1), [255, 255, 0, 255]); // 右上 ← 原右下
        assert_eq!(px(&v, 2), [255, 0, 0, 255]); // 左下 ← 原左上
        assert_eq!(px(&v, 3), [0, 255, 0, 255]); // 右下 ← 原右上

        let hv = crop_and_flip_rgba(&data, 2, 2, whole, true, true).unwrap();
        assert_eq!(px(&hv, 0), [255, 255, 0, 255]);
        assert_eq!(px(&hv, 3), [255, 0, 0, 255]);
    }

    #[test]
    fn crop_only_takes_requested_grid_cell() {
        let data = four_pixels();
        // 取右下角 1×1 子图，必须只含黄色像素。
        let cell = crop_and_flip_rgba(&data, 2, 2, (1, 1, 1, 1), false, false).unwrap();
        assert_eq!(cell.len(), 4);
        assert_eq!(px(&cell, 0), [255, 255, 0, 255]);
    }

    #[test]
    fn crop_rejects_out_of_bounds_and_short_data() {
        let data = four_pixels();
        assert!(crop_and_flip_rgba(&data, 2, 2, (1, 0, 2, 2), false, false).is_none());
        assert!(crop_and_flip_rgba(&data, 2, 2, (0, 0, 0, 0), false, false).is_none());
        assert!(crop_and_flip_rgba(&data[0..8], 2, 2, (0, 0, 2, 2), false, false).is_none());
    }

    #[test]
    fn changing_frame_source_normalizes_out_of_range_cursor() {
        let mut anim = SpriteAnimation::new(0.0, 0.0, 32.0, 32.0);
        anim.current_frame = 5;
        anim.add_frame_path("a.png");
        assert_eq!(anim.current_frame, 0, "新增首帧后游标必须回到有效帧");

        anim.current_frame = 3;
        anim.set_sprite_sheet("sheet.png", 2, 2, 4);
        assert_eq!(anim.current_frame, 3);
        anim.set_sprite_sheet("sheet2.png", 1, 1, 1);
        assert_eq!(anim.current_frame, 0, "帧数收缩后游标不得越界");
        assert_eq!(anim.total_frames, 1);
    }

    /// 离屏像素验收（建议 §75.5）：用动态资源表注入一张 2×2 四色精灵图，逐帧渲染后读像素，
    /// 证明 `src`/`frame-paths`/`flip-*` 真正改变了图像输出，而非只影响帧号状态。
    #[cfg(all(test, feature = "tiny-skia"))]
    mod render_tests {
        use super::*;
        use huiyu_gui_common::asset::register_dynamic_asset;
        use huiyu_gui_render_tiny_skia::TinySkiaRender;

        const W: usize = 40;
        const H: usize = 40;

        /// 造一张 2×2 图：左上红、右上绿、左下蓝、右下黄，编码为 PNG 字节。
        fn four_color_png(key: &str) -> String {
            use image::{ImageFormat, Rgba, RgbaImage};
            let mut img = RgbaImage::new(2, 2);
            img.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
            img.put_pixel(1, 0, Rgba([0, 255, 0, 255]));
            img.put_pixel(0, 1, Rgba([0, 0, 255, 255]));
            img.put_pixel(1, 1, Rgba([255, 255, 0, 255]));
            let mut bytes = Vec::new();
            image::DynamicImage::ImageRgba8(img)
                .write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png)
                .expect("PNG 编码必须成功");
            register_dynamic_asset(key, bytes)
        }

        /// 渲染当前帧，取控件内「左上/右上/左下/右下」四个采样点的 RGB。
        fn quadrant_colors(anim: &SpriteAnimation) -> [[u8; 3]; 4] {
            let mut render = TinySkiaRender::new(W as u32, H as u32);
            render.set_scale_factor(1.0);
            anim.render(&mut render);
            let mut buf = vec![0u32; W * H];
            render.render_to_buffer(&mut buf);
            let at = |x: usize, y: usize| -> [u8; 3] {
                let v = buf[y * W + x];
                [((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8]
            };
            [at(10, 10), at(30, 10), at(10, 30), at(30, 30)]
        }

        fn near(a: [u8; 3], b: [u8; 3]) -> bool {
            a.iter().zip(b.iter()).all(|(x, y)| (*x as i32 - *y as i32).abs() <= 4)
        }

        /// tiny-skia 对 2×2 小图放大到 40×40 会在格间插值出轻微色偏，
        /// 故用「主色通道」判定象限归属（红=0 / 绿=1 / 蓝=2），比绝对 RGB 更稳。
        fn dominant(c: [u8; 3]) -> usize {
            if c[0] >= c[1] && c[0] >= c[2] { 0 }
            else if c[1] >= c[0] && c[1] >= c[2] { 1 }
            else { 2 }
        }

        #[test]
        fn sprite_sheet_frames_paint_their_own_quadrant() {
            let path = four_color_png("__test__sprite_anim_sheet.png");
            let mut anim = SpriteAnimation::new(0.0, 0.0, W as f32, H as f32);
            anim.set_sprite_sheet(&path, 2, 2, 4);
            let expect: [[u8; 3]; 4] = [
                [255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 255, 0],
            ];
            for frame in 0..4 {
                anim.goto_frame(frame);
                let got = quadrant_colors(&anim);
                assert!(near(got[0], expect[frame as usize]),
                    "frame {frame} 应整块绘制对应格颜色，实际左上像素 {:?}", got[0]);
            }
        }

        #[test]
        fn flip_horizontal_and_vertical_swap_output_pixels() {
            let path = four_color_png("__test__sprite_anim_flip.png");
            let mut anim = SpriteAnimation::new(0.0, 0.0, W as f32, H as f32);
            anim.set_sprite_sheet(&path, 2, 2, 4);
            anim.goto_frame(0);
            // 精灵图切格模式下每格是纯色，镜像看不出差别；改用 frame-paths 整图模式验证左右/上下交换。
            anim.frame_paths = vec![path.clone()];
            anim.total_frames = 1;
            anim.current_frame = 0;

            let plain = quadrant_colors(&anim);
            assert_eq!((dominant(plain[0]), dominant(plain[1]), dominant(plain[2])), (0, 1, 2),
                "未翻转时左上/右上/左下应依次是 红/绿/蓝，实际 {plain:?}");

            anim.flip_horizontal = true;
            let h = quadrant_colors(&anim);
            assert_eq!((dominant(h[0]), dominant(h[1])), (1, 0),
                "水平翻转后左右应交换（左上变绿、右上变红），实际 {h:?}");

            anim.flip_horizontal = false;
            anim.flip_vertical = true;
            let v = quadrant_colors(&anim);
            assert_eq!((dominant(v[0]), dominant(v[2])), (2, 0),
                "垂直翻转后上下应交换（左上变蓝、左下变红），实际 {v:?}");
        }

        #[test]
        fn frame_paths_each_paint_their_own_file() {
            let a = four_color_png("__test__sprite_anim_f0.png");
            let b = four_color_png("__test__sprite_anim_f1.png");
            // 两张不同主色的纯色图，验证逐帧确实取了各自文件。
            use image::{ImageFormat, Rgba, RgbaImage};
            for (key, color) in [(&a, [200u8, 30, 30, 255]), (&b, [30u8, 30, 200, 255])] {
                let mut img = RgbaImage::new(2, 2);
                for y in 0..2 { for x in 0..2 { img.put_pixel(x, y, Rgba(color)); } }
                let mut bytes = Vec::new();
                image::DynamicImage::ImageRgba8(img)
                    .write_to(&mut std::io::Cursor::new(&mut bytes), ImageFormat::Png).unwrap();
                register_dynamic_asset(key, bytes);
            }
            let mut anim = SpriteAnimation::new(0.0, 0.0, W as f32, H as f32);
            anim.frame_paths = vec![a, b];
            anim.total_frames = 2;
            anim.goto_frame(0);
            assert!(near(quadrant_colors(&anim)[0], [200, 30, 30]), "第 0 帧应取第一张图");
            anim.goto_frame(1);
            assert!(near(quadrant_colors(&anim)[0], [30, 30, 200]), "第 1 帧应取第二张图");
        }
    }
}
