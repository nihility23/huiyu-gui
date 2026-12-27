use std::sync::Arc;

use crate::shape::Shape;

/// 脏矩形（物理像素），供上层 `present_with_damage` 做局部提交。
///
/// 渲染层在一帧内累积实际发生像素变化的区域，呈现时只拷贝/上传这些区域，
/// 避免整幅 framebuffer 转换 + 全屏 BitBlt（小动画帧的耗时大头）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DamageRect {
    /// 左上角 x（物理像素）
    pub x: u32,
    /// 左上角 y（物理像素）
    pub y: u32,
    /// 宽（物理像素，>0）
    pub width: u32,
    /// 高（物理像素，>0）
    pub height: u32,
}

/// 单帧从 CPU 缓冲搬到驻留纹理的**上传矩形数预算**（M102 · T3）。
///
/// 为什么要有预算：每次 `replaceRegion` 都是一次驱动调用（参数校验 + 内部 staging），固定开销
/// 与像素数无关。脏区碎到几十条时，「N 次小上传」会反超「一次整幅上传」——上传成本的主体从来
/// 不是字节数。超限即退回整幅，让碎矩形自己证明它们值得逐条搬。
pub const MAX_UPLOAD_REGIONS: usize = 16;

/// 脏区**面积合计**占画布面积达该千分比即按整幅上传。
///
/// 与渲染侧「脏区并集 >60% 判整幅」的既有口径同数（tiny-skia 的假全量判定），两处保持同值，
/// 免得「渲染侧认为该整幅、提交侧认为该局部」互相打脸。
pub const UPLOAD_FULL_DAMAGE_PERMILLE: u64 = 600;

/// 把渲染层报告的脏矩形折算成「本帧需要上传的矩形集合」（M102 · T3 驻留纹理通路）。
///
/// 返回值口径与 [`Render::take_present_damage`] 对齐：
/// - `None` = **按整幅上传**——渲染层报了满脏（入参 `None`）、脏区面积合计已达
///   [`UPLOAD_FULL_DAMAGE_PERMILLE`]‰、碎矩形数超 [`MAX_UPLOAD_REGIONS`]、或合并前就多于预算的 4 倍；
/// - `Some(rects)` = 只搬这些矩形（已钳到缓冲边界、零面积已剔除、同带相邻已合并）；
/// - `Some(vec![])` 只在 `width`/`height` 为 0 时出现（调用方本就该早退）。
///
/// **为什么放在 graphics 而不是各平台 crate**：mac（core）与 iOS（platform-ios）两份 Metal 呈现
/// 面近乎同构，这套「碎脏区 → 少量上传矩形」的折算是它们唯一需要一致的决策；一处实现、一处
/// 单测，否则两条链路的降级判据会各自漂移。纯函数、不碰任何对象，故可在宿主直接单测。
pub fn upload_regions(damage: Option<&[DamageRect]>, width: u32, height: u32) -> Option<Vec<DamageRect>> {
    if width == 0 || height == 0 {
        return Some(Vec::new());
    }
    let damage = damage?;
    // 碎到这个数量就别合并了——排序 + 两两试探本身已成负担，直接整幅。
    if damage.len() > MAX_UPLOAD_REGIONS * 4 {
        return None;
    }
    // 1. 逐条钳到缓冲边界并剔除零面积（渲染层的矩形可能按逻辑像素算出越界尾数）。
    let mut rects: Vec<DamageRect> = Vec::with_capacity(damage.len());
    for r in damage {
        if r.x >= width || r.y >= height {
            continue;
        }
        let (w, h) = (r.width.min(width - r.x), r.height.min(height - r.y));
        if w == 0 || h == 0 {
            continue;
        }
        rects.push(DamageRect { x: r.x, y: r.y, width: w, height: h });
    }
    if rects.is_empty() {
        return Some(rects);
    }
    // 2. 先按面积合计粗判：本帧要搬的像素已占大半画布，后面再怎么合并也不值得逐条搬。
    if upload_permille(&rects, width, height) >= UPLOAD_FULL_DAMAGE_PERMILLE {
        return None;
    }
    // 3. 合并 y 区间相交（或恰好相接）且 x 区间相邻/重叠的矩形——滚动帧的典型形态是「同一条带
    //    上若干行各自脏」，不合并就是每行一次驱动调用。
    let merged = merge_bands(rects);
    if merged.len() > MAX_UPLOAD_REGIONS {
        return None;
    }
    // 4. 合并会把两条之间的**干净像素**也裹进上传，故占比要在合并后重算一次再定档。
    if upload_permille(&merged, width, height) >= UPLOAD_FULL_DAMAGE_PERMILLE {
        return None;
    }
    Some(merged)
}

/// 一组矩形的**两两粗合并**：按 (y, x) 排序后，把 y 区间相交/相接且 x 区间相邻（留 1px 容差，
/// 让紧挨的两条并成一条）的矩形并成一个。
///
/// 只做单趟「与已有结果试探」，不做迭代收敛——迭代到不动点在最坏情况下是 O(n³)，而这里的目标
/// 只是把「同一条带内的若干行」压成一条，单趟已足够。
fn merge_bands(mut rects: Vec<DamageRect>) -> Vec<DamageRect> {
    rects.sort_unstable_by_key(|r| (r.y, r.x));
    let mut out: Vec<DamageRect> = Vec::with_capacity(rects.len());
    for r in rects {
        let hit = out.iter_mut().find(|m| {
            let y_touch = r.y <= m.y + m.height && m.y <= r.y + r.height;
            let x_near = r.x as i64 <= (m.x + m.width) as i64 + 1
                && m.x as i64 <= (r.x + r.width) as i64 + 1;
            y_touch && x_near
        });
        if let Some(m) = hit {
            let x1 = (m.x + m.width).max(r.x + r.width);
            let y1 = (m.y + m.height).max(r.y + r.height);
            m.x = m.x.min(r.x);
            m.y = m.y.min(r.y);
            m.width = x1 - m.x;
            m.height = y1 - m.y;
        } else {
            out.push(r);
        }
    }
    out
}

/// 一组矩形的**面积合计**占画布面积的千分比（空集合返回 0）。
///
/// 口径说明（有意如此）：
/// - 用「面积合计」而不是「精确并集」——上传成本的主体就是「这帧要搬多少像素」，合计直接对上
///   驱动调用真正搬走的字节数；重叠矩形被重复计入，方向上同样是**只会更倾向判整幅**，安全。
/// - 精确并集要扫描线，而本函数每帧每表面至多跑两次，不值。
fn upload_permille(rects: &[DamageRect], width: u32, height: u32) -> u64 {
    let canvas = width as u64 * height as u64;
    if canvas == 0 {
        return 0;
    }
    let mut area = 0u64;
    for r in rects {
        area = area.saturating_add(r.width as u64 * r.height as u64);
    }
    area.saturating_mul(1000) / canvas
}

/// 只把 damage 矩形覆盖的 XRGB 像素补成不透明 BGRA（C6）。
///
/// 未脏区像素上一帧已经补过 alpha，本帧不会重写；首帧/resize 的 full damage 仍覆盖全幅。
/// 矩形越界部分钳到缓冲边界，空矩形自然跳过。
///
/// 从 core 的 `window::window` 上移到此（M102 · T3）：mac（core）与 iOS（platform-ios）两份
/// Metal 呈现面都要用它，而跨 crate 拿不到 `pub(crate)`；与 [`upload_regions`] 同域同处单测，
/// 「提交前只碰脏区」这两条规则今后要改一起改，不在两条链路上各自漂移。
pub fn force_opaque_in_damage(buf: &mut [u32], width: u32, height: u32, damage: &[DamageRect]) {
    let w = width as usize;
    let h = height as usize;
    for r in damage {
        let x0 = (r.x as usize).min(w);
        let y0 = (r.y as usize).min(h);
        let x1 = x0.saturating_add(r.width as usize).min(w);
        let y1 = y0.saturating_add(r.height as usize).min(h);
        for y in y0..y1 {
            let row = y * w;
            for px in &mut buf[row + x0..row + x1] {
                *px |= 0xFF00_0000;
            }
        }
    }
}

#[cfg(test)]
mod force_opaque_tests {
    use super::*;

    const W: u32 = 1920;
    const H: u32 = 1080;

    /// C6：只扫 damage 而不是整幅（未脏区上一帧已补过 alpha、本帧也不重写）。
    #[test]
    fn c6_opaque_fixup_touches_only_damage_rects() {
        let mut buf = vec![0x0011_2233u32; 12];
        let damage = [
            DamageRect { x: 1, y: 0, width: 2, height: 1 },
            DamageRect { x: 0, y: 1, width: 1, height: 1 },
            DamageRect { x: 99, y: 99, width: 5, height: 5 },
        ];
        force_opaque_in_damage(&mut buf, 4, 3, &damage);
        assert_eq!(buf[0], 0x0011_2233);
        assert_eq!(buf[1], 0xFF11_2233);
        assert_eq!(buf[2], 0xFF11_2233);
        assert_eq!(buf[3], 0x0011_2233);
        assert_eq!(buf[4], 0xFF11_2233);
        assert_eq!(buf[5], 0x0011_2233);
    }

    /// 与整幅扫描逐位等价（局部化的正确性钉子：同 damage 下两种补法结果必须一致）。
    #[test]
    fn c6_damage_fixup_equals_full_scan_on_dirty_pixels() {
        let mut a = vec![0x00_AB_CD_u32; 64];
        let mut b = a.clone();
        let damage = [DamageRect { x: 0, y: 2, width: 8, height: 2 }];
        force_opaque_in_damage(&mut a, 8, 8, &damage);
        for px in &mut b {
            *px |= 0xFF00_0000;
        }
        // damage 内的像素两种补法必须同值；damage 外整幅扫描多补的那些，在真实帧里上一帧已补过。
        for (i, (x, y)) in (0..8u32).flat_map(|y| (0..8u32).map(move |x| (x, y))).enumerate() {
            if (2..4).contains(&y) {
                assert_eq!(a[i], b[i], "脏区内应等价: ({x},{y})");
            } else {
                assert_eq!(a[i], 0x00_AB_CD, "脏区外不该被本帧改动: ({x},{y})");
            }
        }
    }

    /// C6 收益量测（默认 `--ignored`，与 core 侧历史口径一致，需 `cargo test -- --ignored`）。
    #[test]
    #[ignore]
    fn c6_opaque_damage_bench() {
        let mut full = vec![0x0011_2233u32; (W * H) as usize];
        let mut partial = full.clone();
        let damage = [DamageRect { x: 20, y: 20, width: 320, height: 240 }];
        let n = 300;
        let t0 = std::time::Instant::now();
        for _ in 0..n {
            for px in &mut full {
                *px |= 0xFF00_0000;
            }
            std::hint::black_box(&full);
        }
        let full_us = t0.elapsed().as_secs_f64() * 1e6 / n as f64;
        let t1 = std::time::Instant::now();
        for _ in 0..n {
            force_opaque_in_damage(&mut partial, W, H, &damage);
            std::hint::black_box(&partial);
        }
        let partial_us = t1.elapsed().as_secs_f64() * 1e6 / n as f64;
        println!(
            "==> C6 alpha fixup: full {full_us:.1} -> damage {partial_us:.1} us ({:+.1}%), damage=320x240",
            (partial_us - full_us) * 100.0 / full_us
        );
    }
}

#[cfg(test)]
mod upload_regions_tests {
    use super::*;

    fn r(x: u32, y: u32, width: u32, height: u32) -> DamageRect {
        DamageRect { x, y, width, height }
    }

    /// 千分比口径直读（钉住「600‰ 恰好判整幅」这条边界，防止阈值被顺手改小）。
    fn cover(rects: &[DamageRect], w: u32, h: u32) -> u64 {
        upload_permille(rects, w, h)
    }

    #[test]
    fn m102_none_damage_means_full_upload() {
        assert!(upload_regions(None, 100, 50).is_none());
    }

    #[test]
    fn m102_zero_sized_buffer_yields_empty_set() {
        let d = [r(0, 0, 10, 10)];
        assert!(upload_regions(Some(&d), 0, 10).unwrap().is_empty());
        assert!(upload_regions(Some(&d), 10, 0).unwrap().is_empty());
    }

    #[test]
    fn m102_clips_out_of_bounds_and_drops_empty() {
        // 右/下越界被钳回边界；完全在画布外的与零面积的都被剔除。
        let d = [r(90, 40, 50, 50), r(200, 0, 10, 10), r(10, 10, 0, 5)];
        let got = upload_regions(Some(&d), 100, 50).unwrap();
        assert_eq!(got.len(), 1, "只剩第一条: {got:?}");
        assert_eq!((got[0].x, got[0].y, got[0].width, got[0].height), (90, 40, 10, 10));
    }

    #[test]
    fn m102_all_input_clipped_away_yields_empty_set() {
        let d = [r(500, 500, 10, 10)];
        assert!(upload_regions(Some(&d), 100, 50).unwrap().is_empty());
    }

    #[test]
    fn m102_full_cover_degrades_to_single_upload() {
        // 单条就盖满画布 ⇒ 判整幅（None），不产生「一条等于整幅的局部上传」。
        let d = [r(0, 0, 100, 50)];
        assert!(upload_regions(Some(&d), 100, 50).is_none());
        // 达 600‰ 的同理（60×50 = 3000 / 5000 = 600‰）。
        let d2 = [r(0, 0, 60, 50)];
        assert_eq!(cover(&d2, 100, 50), 600);
        assert!(upload_regions(Some(&d2), 100, 50).is_none());
    }

    #[test]
    fn m102_small_dirty_rect_survives() {
        let d = [r(10, 10, 20, 8)];
        let got = upload_regions(Some(&d), 100, 50).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].x, got[0].y, got[0].width, got[0].height), (10, 10, 20, 8));
    }

    #[test]
    fn m102_merges_same_band_rows_into_one_upload() {
        // 滚动帧形态：同一条带内三行各自脏、x 区间对齐 ⇒ 并成一条。
        let d = [r(0, 10, 40, 4), r(0, 14, 40, 4), r(0, 18, 40, 4)];
        let got = upload_regions(Some(&d), 200, 100).unwrap();
        assert_eq!(got.len(), 1, "同行带应合并: {got:?}");
        assert_eq!((got[0].x, got[0].y, got[0].width, got[0].height), (0, 10, 40, 12));
    }

    #[test]
    fn m102_keeps_distant_bands_apart() {
        // 两条 y 区间不相交的窄条（相隔甚远）不得被并成一个巨大的外包矩形。
        let d = [r(0, 0, 30, 6), r(0, 90, 30, 6)];
        let got = upload_regions(Some(&d), 200, 100).unwrap();
        assert_eq!(got.len(), 2, "远带不合并: {got:?}");
    }

    #[test]
    fn m102_too_many_scattered_rects_degrade_to_full() {
        // 超出合并预算（16 条上限，且不超过 4 倍粗判线）⇒ 退回整幅。
        let d: Vec<DamageRect> = (0..20).map(|i| r(i * 3, i * 4, 2, 2)).collect();
        assert!(upload_regions(Some(&d), 200, 200).is_none());
    }

    #[test]
    fn m102_absurd_fragmentation_degrades_without_sorting() {
        // 合并前的粗筛：条数 > 预算×4 直接整幅，不付排序与两两试探的成本。
        let d: Vec<DamageRect> = (0..(MAX_UPLOAD_REGIONS * 4 + 1) as u32)
            .map(|i| r(i % 90, i % 190, 2, 2))
            .collect();
        assert!(upload_regions(Some(&d), 200, 200).is_none());
    }

    #[test]
    fn m102_merge_rechecks_coverage_after_expanding() {
        // 阶梯形四条：各自很小（合计 160‰ ⇒ 放行），但合并会把条间干净像素裹进来
        // （并成 77×80 = 616‰ ⇒ 必须判整幅）。第 4 步的重算就是为这一形态存在的。
        let (w, h) = (100u32, 100u32);
        let d = [r(0, 0, 20, 20), r(19, 20, 20, 20), r(38, 40, 20, 20), r(57, 60, 20, 20)];
        assert!(cover(&d, w, h) < UPLOAD_FULL_DAMAGE_PERMILLE, "合并前必须放行局部上传");
        let merged = merge_bands(d.to_vec());
        assert_eq!(merged.len(), 1, "阶梯应并成一条: {merged:?}");
        assert_eq!((merged[0].x, merged[0].y, merged[0].width, merged[0].height), (0, 0, 77, 80));
        assert!(cover(&merged, w, h) >= UPLOAD_FULL_DAMAGE_PERMILLE, "合并后裹入干净像素");
        assert!(upload_regions(Some(&d), w, h).is_none());
    }
}
///
/// 由 [`Render::rasterize_static_bitmap`] 一次性产出：把一批**预平移**到画布局部坐标
/// （原点 (0,0)、尺寸 `logical_w×logical_h`）的矢量图元光栅化为一张 `width×height`（物理
/// 像素）的**预乘 alpha** RGBA 位图。上层（Canvas）缓存它后，后续每帧只需把这张位图按当前
/// 画布位置位图贴回（一次纹理 blit），免去对海量顶点（如 ECG 12 导联折线）的逐帧重新光栅化，
/// 从而同时消除「点击触发的全量重绘」与「拖拽局部重绘」下巨画布的重栅格化开销。
///
/// `premul_rgba` 长度 = `width*height*4`，已是预乘格式，可经 `ImageData::new_premultiplied`
/// 直接回贴、跳过二次转换。
#[derive(Clone)]
pub struct StaticBitmap {
    /// 位图宽（物理像素）
    pub width: u32,
    /// 位图高（物理像素）
    pub height: u32,
    /// 预乘 alpha 的 RGBA 像素数据
    pub premul_rgba: Vec<u8>,
}

/// 渲染器 RGBA 呈现回调：接收预乘像素、逻辑宽高与脏区列表。
pub type RgbaPresentSink<'a> = &'a mut dyn FnMut(&[u8], u32, u32, Option<Vec<DamageRect>>);
/// 渲染器 trait，定义图形渲染的核心抽象接口
pub trait Render: Send + Sync {
    /// 绘制指定形状到目标表面
    fn draw_shape(&mut self, shape: Shape);

    /// 绘制图像数据到指定矩形区域
    /// `data` 为解码后的 RGBA 像素数据，`img_width`/`img_height` 为图像原始尺寸
    /// `dst_x`/`dst_y`/`dst_w`/`dst_h` 为目标绘制区域（逻辑像素）
    #[allow(clippy::too_many_arguments)] // Render trait 公共签名，所有后端一致实现
    fn draw_image(&mut self, data: &[u8], img_width: u32, img_height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32);

    /// 调整渲染区域尺寸
    fn resize(&mut self, width: u32, height: u32);

    /// 调整到新尺寸并**保留**已光栅化的像素（旧内容原位保留，新暴露条带以
    /// [`set_clear_color`](Self::set_clear_color) 底色填充）。
    ///
    /// 用于最大化/拖拽 resize 动画期间的廉价「过渡帧」：OS 每帧都在放大窗口，
    /// 而昂贵的整树重建要等去抖后的重绘请求；期间表面若小于窗口，旧表面未覆盖
    /// 区域在合成时呈现纯黑。与 `resize` 不同，本方法不丢弃旧画面。默认委托
    /// `resize`（不支持保留内容的后端保持既有行为）。
    fn resize_preserving(&mut self, width: u32, height: u32) {
        self.resize(width, height);
    }

    /// 设置缩放因子（用于高 DPI 适配等场景）
    fn set_scale_factor(&mut self, scale_factor: f32);

    /// 设置 `clear()`/`clear_rect()` 铺底所用的底色（RGBA 0-255）。
    ///
    /// 未被绘制的像素（容器透明 padding 环、wrap_content 根未铺满窗口的剩余区等）
    /// 以此色填充：应跟随上层主题的窗口背景色，而非固定深色，否则浅色主题下
    /// 这些区域呈现近黑、表现为「间断黑色背景」。默认 no-op：不支持可配置底色的
    /// 渲染器保持既有行为。
    fn set_clear_color(&mut self, _r: u8, _g: u8, _b: u8, _a: u8) {}

    /// 清除渲染内容
    fn clear(&mut self);

    /// 清除指定矩形区域的渲染内容（用背景色填充）
    fn clear_rect(&mut self, x: i32, y: i32, width: u32, height: u32);

    /// 在像素缓冲中把指定逻辑矩形**擦为全透明**（预乘 RGBA 全 0），与
    /// [`clear_rect`](Self::clear_rect) 的区别是不铺底色而是写 alpha=0，使下层（如
    /// 先合成的 3D）能穿透显示。供 Scene3D `z-order=below` 在 2D 层打洞。
    /// 默认 no-op：不支持透明打洞的渲染器保持既有行为（below 退化为被 2D 遮盖）。
    fn punch_transparent(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}

    /// 本渲染器归属的**窗口标识**（多窗口健壮性）。
    ///
    /// 3D 视口在 `Scene3D.render()`（2D 光栅化阶段，持本渲染器）注册进全局收集器，
    /// 又在 `WgpuSurface.present()`（持**同一**渲染器）drain 合成。以渲染器自带的
    /// window_id 为分流键，采集侧与合成侧天然一致（同一 Window 的 render/surface 同
    /// 属一个窗口），无需依赖跨线程的「当前窗口」全局，多窗口互不串扰。
    /// 默认 0：未显式置位的平台（含非 3D / softbuffer 路径）走同一分桶、行为不变；
    /// 3D 仅在桌面 wgpu present 生效，由建窗处 [`set_window_id`](Self::set_window_id) 赋真实 id。
    fn window_id(&self) -> u64 {
        0
    }

    /// 设置本渲染器归属的窗口标识（见 [`window_id`](Self::window_id)）。默认 no-op。
    fn set_window_id(&mut self, _id: u64) {}

    /// 当前像素缓冲区是否仍完整保留着"上一帧已呈现的画面"。
    ///
    /// 增量渲染依赖该前提：只重绘发生变化的组件，其余像素直接沿用。首帧、`clear()`
    /// 或尺寸变化之后画面已被清空，返回 false，调用方必须全量重绘。
    fn can_reuse_frame(&self) -> bool {
        false
    }

    /// 滚动复用：把当前缓冲区中 (x, y, w, h) 区域的像素按 (dx, dy) 原地平移。
    ///
    /// 用于 ScrollView 滚动：内容本身没有变化、只是整体位移时，直接复用上一帧已光栅化
    /// 的像素（一次 memmove），仅重绘新露出的窄条，避免每帧全量重绘整页组件。
    ///
    /// 区域参数 (x, y, w, h) 为逻辑整数；位移 (dx, dy) 为逻辑浮点——分数 DPI 下滚动偏移
    /// 吸附到物理像素网格后，逻辑位移可能是小数（如 sf=1.25 时 1 物理像素 = 0.8 逻辑），
    /// 实现内部按 scale_factor 转换为物理像素并四舍五入。上一帧画面不可复用时（见
    /// `can_reuse_frame`）返回 false，调用方应回退为全量重绘。
    fn blit_scroll(&mut self, x: i32, y: i32, w: u32, h: u32, dx: f32, dy: f32) -> bool {
        let _ = (x, y, w, h, dx, dy);
        false
    }

    /// 报告 [`blit_scroll`](Self::blit_scroll) 在本帧位移下涉及的**物理像素**几何，返回
    /// `(px, py, pw, ph, pdy)`：区域左上/宽高的物理值（与 blit 同一套截断规则）与纵向位移
    /// 的物理行数。
    ///
    /// 调用方据此把「blit 未写入、必须补绘」的条带边界算在物理像素网格上：旧做法用逻辑整数
    /// 条带，分数 DPI（手机 density 常见 2.625/2.75/3.5）下边界行只被部分覆盖，与平移后的旧
    /// 像素混合成条纹，因此条带复用当年只在整数 DPI 启用——手机于是每帧走整页重新光栅化
    /// （1080×2400 CPU 下一帧 100–300ms），拖动巨卡。
    ///
    /// 默认 `None`：渲染器不提供该几何，调用方应退回整数 DPI 门控。
    fn scroll_blit_geometry(
        &self,
        _x: i32,
        _y: i32,
        _w: u32,
        _h: u32,
        _dy: f32,
    ) -> Option<(i32, i32, i32, i32, i32)> {
        None
    }

    /// 将缓冲的图层形状渲染到像素缓冲区（不清除图层，不输出到屏幕）
    /// 用于在 save_background 前确保脏组件已渲染到 pixmap
    fn flush_shapes(&mut self);

    /// 根据文本内容和字体大小计算文本宽度
    fn get_text_width(&self, text: &str, font_size: f32) -> f32;

    /// 按指定字重/样式测量文本宽度（逻辑像素）。
    ///
    /// 富文本编辑器需要为加粗/斜体 run 做软换行与光标命中，而这些 run 的字宽与常规字重
    /// 不同，故单列此方法。默认回退到 `get_text_width`（忽略 bold/italic），保持既有渲染器
    /// 实现不被破坏；支持真字重的渲染器（tiny-skia）会覆写它。
    fn get_text_width_style(&self, text: &str, font_size: f32, bold: bool, italic: bool) -> f32 {
        let _ = (bold, italic);
        self.get_text_width(text, font_size)
    }

    /// 按指定字体族/字号/字重/样式测量文本宽度（逻辑像素）。
    ///
    /// 富文本编辑器支持逐 run 设置字体族，其字宽与默认族不同，需据此做软换行与光标命中，
    /// 否则选区/光标 x 会与实际绘制的文字错位。默认回退到 `get_text_width_style`（忽略
    /// family），保持既有渲染器不被破坏；支持真字族的渲染器（tiny-skia）会覆写它。
    fn get_text_width_font(&self, text: &str, font_size: f32, family: &str, bold: bool, italic: bool) -> f32 {
        let _ = family;
        self.get_text_width_style(text, font_size, bold, italic)
    }

    /// 将渲染结果写入像素缓冲区
    fn render_to_buffer(&mut self, buffer: &mut [u32]);

    /// 语义同 [`render_to_buffer`](Self::render_to_buffer)（同一套脏区记账，含
    /// `Some(空)=跳过 / Some(rects)=局部 / None=全量`），但缓冲是**持久 RGBA8 字节缓冲**
    /// （stride = width*4，长度 = width*height*4）。供 Web `<canvas>` 呈现路径直用
    /// （`ImageData` 吃的就是 RGBA 字节），免去调用侧逐像素 u32→RGBA 重排。
    /// 默认实现经 `render_to_buffer` + 逐像素转换兜底（alpha 固定 255），任意渲染器可用；
    /// 内部本就持有 RGBA 像素图的渲染器（tiny-skia）应覆写为按行 memcpy。
    fn render_to_buffer_rgba(&mut self, buffer: &mut [u8]) {
        let mut tmp = vec![0u32; buffer.len() / 4];
        self.render_to_buffer(&mut tmp);
        for (i, &p) in tmp.iter().enumerate() {
            let o = i * 4;
            buffer[o] = (p >> 16) as u8;
            buffer[o + 1] = (p >> 8) as u8;
            buffer[o + 2] = p as u8;
            buffer[o + 3] = 255;
        }
    }

    /// Web(`<canvas>`) 呈现路径的**零拷贝**版本：光栅化本帧后，在渲染器仍持有其内部像素
    /// 缓冲的前提下把像素直接交给 `sink`，让呈现层无需再自备一份全幅中转后备
    /// （[`render_to_buffer_rgba`](Self::render_to_buffer_rgba) 那条路径每帧要多一次整幅
    /// memcpy，并常驻一份 `width*height*4` 的缓冲）。
    ///
    /// `sink(pixels, width, height, damage)`：
    /// - `pixels`：预乘 RGBA8，stride = `width * 4`，长度 = `width * height * 4`，
    ///   **仅在 `sink` 调用期间有效**（内部缓冲可能被下一帧改写，调用方不得跨帧持有）；
    /// - `damage`：与 [`take_present_damage`](Self::take_present_damage) 同源的脏区记账——
    ///   `Some(空)`=本帧无变化（应跳过提交）、`Some(rects)`=局部提交、`None`=全量提交。
    ///
    /// 默认实现退化为「借一块临时 RGBA 缓冲调 `render_to_buffer_rgba` 再回调」：语义等价、
    /// 只是没有省下那次拷贝；内部持有 RGBA 像素图的渲染器（tiny-skia）应覆写它。
    fn present_rgba(&mut self, sink: RgbaPresentSink<'_>) {
        // 默认实现每帧分配一块全幅 RGBA（1080p 约 8MB）再走整幅拷贝。
        // 保留它以兼容第三方渲染器，但首次命中时告警一次——新增实现若未覆写，Web 呈现
        // 路径会静默吃到这笔开销（无提示、无断言）。不在 trait 里挂内部状态（会破对象安全），
        // 用函数内静态量即可。
        static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        let (lw, lh) = self.get_logical_size();
        let sf = self.get_scale_factor().max(f32::MIN_POSITIVE);
        let width = (lw * sf).round().max(0.0) as u32;
        let height = (lh * sf).round().max(0.0) as u32;
        if width == 0 || height == 0 {
            // 尺寸未就绪：仍需走完光栅化/脏区记账，避免图元堆积到下一帧。
            let mut none = Vec::new();
            self.render_to_buffer_rgba(&mut none);
            sink(&none, 0, 0, self.take_present_damage());
            return;
        }
        if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            tracing::warn!(
                "Render::present_rgba 未覆写：该实现每帧多一次全幅 RGBA 分配+拷贝（{}x{}），\
                 Web 呈现路径存在额外开销；持有像素图的渲染器应覆写该方法",
                width,
                height
            );
        }
        let mut buf = vec![0u8; width as usize * height as usize * 4];
        self.render_to_buffer_rgba(&mut buf);
        let damage = self.take_present_damage();
        sink(&buf, width, height, damage);
    }

    /// **只读**回读当前已光栅化帧的一块区域，**不产生任何渲染副作用**。
    ///
    /// 与 [`render_to_buffer`](Self::render_to_buffer) /
    /// [`present_rgba`](Self::present_rgba) 的区别是这条**不碰帧管线**：不 `begin_frame`、
    /// 不重走图元层、不消费脏区记账（后两者都会把「本帧本该局部提交的脏区」吃掉，在事件
    /// 处理中途调用会把该帧的增量提交搅乱）。因此它适合「从画面里抠一块当下长什么样」的
    /// 需求——拖拽幽灵快照是典型：起拖瞬间抓被拖项的现实像素，之后随光标 blit。
    ///
    /// 入参为**逻辑像素**窗口坐标（与组件 `get_position` 同口径）；返回
    /// `Some((物理宽, 物理高, 预乘 RGBA8))`，字节 stride = `物理宽 * 4`。区域会被夹进画布
    /// 边界；区域与画布不相交、尺寸为 0、或后端无法低成本回读时返回 `None`——调用方须准备
    /// 无快照的回退形态（不要 `unwrap`）。
    ///
    /// 默认 `None`：GPU 直出的后端（wgpu / Web）没有 CPU 侧像素图，强行 readback 要过一道
    /// 同步等待，不值得为快照做；软渲后端（tiny-skia）覆写为按行 memcpy。
    fn peek_region(&self, _x: f32, _y: f32, _width: f32, _height: f32) -> Option<(u32, u32, Vec<u8>)> {
        None
    }

    /// 设置裁剪区域，后续绘制只在该矩形范围内可见
    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32);

    /// 以**逻辑浮点**坐标设置裁剪区域（语义同 [`push_clip`](Self::push_clip)，仅不截断为整数）。
    ///
    /// 供滚动条带这类「边界必须严格落在物理像素网格」的场景使用：坐标由物理整像素反除回
    /// 逻辑浮点，乘回 scale_factor 后仍是整数，裁剪遮罩按 AA 覆盖时逐像素全覆盖或全不覆盖，
    /// 不会出现半覆盖行。默认退化为整数截断（不支持浮点裁剪的渲染器保持既有行为）。
    fn push_clip_f32(&mut self, x: f32, y: f32, width: f32, height: f32) {
        self.push_clip(
            x as i32,
            y as i32,
            width.max(0.0) as u32,
            height.max(0.0) as u32,
        );
    }

    /// 弹出裁剪区域，恢复之前的裁剪状态
    fn pop_clip(&mut self);

    /// 当前生效的裁剪窗（裁剪栈所有矩形的交集，逻辑像素 x/y/w/h）；未设置任何裁剪时
    /// 返回 `None`（等价于整幅画布）。供需要把自身绘制区折算为「屏幕实际可见部分」
    /// 的组件读取（如 3D 视口合成裁剪，F1）。默认 `None`：不支持裁剪查询的渲染器
    /// 保持既有行为（调用方退化为全量区域）。
    fn current_clip(&self) -> Option<(f32, f32, f32, f32)> {
        None
    }

    // =====  组件级透明度（DSL 通用属性 `opacity`）=====
    //
    // 为什么挂在 Render 而不是 Widget：全仓 73 处 `impl Widget` + 356 处 `Self { }` 构造字面量，
    // 「逐组件加 alpha 字段并覆写一对访问器」的成本与回归面高到不可行；更硬的一条是**脏渲染路径**
    // （`render_dirty_widgets` / `render_dirty_widgets_only`）手里只有 widget id、拿不到 Component，
    // 无论字段放在组件还是 LayoutResult 上都喂不进那条路径。
    // 于是改为「调用方压栈 → 后端在 `draw_shape` 里把 alpha 烘焙进图元」——与 clip 完全同构
    // （`push_clip` + `Shape::with_clip`），差别只在 alpha 折算进色标后连 paint 构造都不用改。
    //
    // **压入的是「自身声明值」，栈内存的是「与父链乘算后的生效值」**（见 [`AlphaStack::push`]）：
    // 于是配对不需要判等、可以无条件下推底收（255 压进去出来的还是父级值），调用点写成
    // `push_alpha(own)` … `pop_alpha()` 两句即可，既不必持有 render 借用，也不会因漏判把
    // 父链系数意外重置。
    //
    // 默认实现全为 no-op / 255：15 处测试 mock 与暂不支持的后端保持既有行为（恒不透明）。
    // 覆写者须用 [`AlphaStack`]，以免三份栈实现各自漂移。
    /// 压入一层**自身声明**的透明度系数（0-255，255 = 不透明）。栈内自动与父链生效值相乘，
    /// 故嵌套时读到的 [`current_alpha`](Self::current_alpha) 即「父 × 子」的累积值（CSS opacity 口径）。
    /// 与 [`pop_alpha`](Self::pop_alpha) 严格配对；支持无条件配对调用（传 255 时等价于什么都没发生）。
    fn push_alpha(&mut self, _alpha: u8) {}

    /// 弹出一层透明度系数，恢复父级状态。
    fn pop_alpha(&mut self) {}

    /// 当前生效的透明度系数（= 父链 × 本层声明，空栈 255）。后端在 `draw_shape` 里读它并烘焙进图元。
    fn current_alpha(&self) -> u8 {
        255
    }

    /// 返回自身引用的 Any 类型，用于向下转型
    fn as_any(&self) -> &dyn std::any::Any;

    /// 返回可变自身引用的 Any 类型，用于向下转型
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    /// 保存当前像素缓冲区为背景（用于 Overlay 渲染优化）
    fn save_background(&mut self);

    /// **C2′**：只保存指定**逻辑像素**矩形覆盖的背景（浮层即将覆盖的区域）。
    ///
    /// 默认回退到整幅 [`save_background`](Self::save_background)，因此不支持局部快照的
    /// 后端（wgpu / vello / Web）行为逐字不变。支持者须保证后续的
    /// [`restore_background`](Self::restore_background) 只回写这些区域，并登记对应的
    /// **局部**脏区（不得置全量 damage），否则局部化没有意义。
    fn save_background_regions(&mut self, _regions: &[(f32, f32, f32, f32)]) {
        self.save_background();
    }

    /// 恢复之前保存的背景像素缓冲区
    fn restore_background(&mut self);

    /// 是否已保存背景
    fn has_saved_background(&self) -> bool;

    /// 清除已保存的背景
    fn clear_saved_background(&mut self);

    /// 获取渲染器的逻辑尺寸（宽度, 高度）
    fn get_logical_size(&self) -> (f32, f32);

    /// 获取当前 DPI 缩放因子（物理像素 / 逻辑像素）。
    /// 组件据此把位图按物理分辨率准备，避免后端上采样导致模糊（如 Image）。
    fn get_scale_factor(&self) -> f32 {
        1.0
    }

    /// 是否支持「呈现缓冲尺寸 ≠ 渲染尺寸」的低分辨路上采样（`render_scale`）。
    ///
    /// 返回 true 的后端会在 [`render_to_buffer`](Self::render_to_buffer) 时把内部
    /// pixmap 按 [`set_output_size`](Self::set_output_size) 指定的尺寸**最近邻上采样**铺满
    /// 目标 buffer（并把脏矩形同步放大），因此上层可把呈现面按 OS 物理尺寸创建、
    /// 渲染面按封顶后的低分辨率创建——softbuffer 的 cg/win32 后端不会拉伸小于表面的
    /// 内容（只左上角 1:1 贴图），必须由渲染层自己铺满。
    ///
    /// 默认 `false`：上层维持「表面尺寸 == 渲染尺寸」的既有口径（GPU 直出等后端自行
    /// 按视口缩放，无需渲染层参与），行为与新增本方法前逐位一致。
    fn supports_upscale_output(&self) -> bool {
        false
    }

    /// 告知渲染层本帧目标 buffer 的物理尺寸（仅当
    /// [`supports_upscale_output`](Self::supports_upscale_output) 为 true 时上层才会调用；
    /// 与内部渲染尺寸相等时渲染层走恒等拷贝分支）。
    fn set_output_size(&mut self, _width: u32, _height: u32) {}

    /// 告知渲染器：目标 buffer 不含上一帧内容（首帧 / resize / `Buffer::age()!=1`），
    /// 本帧必须整幅拷贝并全量提交。由上层在 `render_to_buffer` 之前按需调用。
    fn force_full_damage(&mut self) {}

    /// 在 `render_to_buffer` 之后调用：返回本帧实际变化的物理像素矩形列表，供上层用
    /// `present_with_damage` 局部提交；返回 `None` 表示需全量提交（整幅变化 / 脏区过多 /
    /// 画面不可复用）。默认 `None`（不支持脏矩形的渲染器退化为全量提交）。
    fn take_present_damage(&mut self) -> Option<Vec<DamageRect>> {
        None
    }

    /// 上一帧 `render_to_buffer` 的分相耗时（微秒）：`(raster, swizzle)`。
    ///
    /// 供上层把 `present.surface` 的合并计时拆成「CPU 光栅」与「像素重排」两栏，
    /// 避免只看到一个 `raster_copy` 总数而无法判断该优化并行光栅还是提交。
    /// 默认 `None`（渲染器未做分相计时），上报侧跳过这两栏，零回归。
    fn last_render_phases_us(&self) -> Option<(f64, f64)> {
        None
    }

    /// **C3 通用钩子**：登记一个「本帧会重画」的**逻辑像素**脏矩形（行区间裁剪的
    /// 注册表侧入口，见 [`Widget` 脏渲染路径]）。
    ///
    /// 支持脏矩形的后端把它按 `scale_factor` 折算成物理像素并向外取整（含 1px AA 余量），
    /// 与当前裁剪窗求交后并入本帧脏区列表（供 [`take_present_damage`](Self::take_present_damage)
    /// 局部提交）；不支持的保持 no-op，呈现退化为全量提交，零回归。
    /// 与绘制期逐图元的自动登记可叠加（并集），重复登记无害。
    fn add_damage_hint(&mut self, _x: f32, _y: f32, _w: f32, _h: f32) {}

    /// GPU 呈现路径（wgpu 等）的 `render_to_buffer` 等价物：把缓冲图层图元光栅化进
    /// 内部像素缓冲，随后**整幅**预乘 RGBA8 像素（stride = width*4）拷入 `dst`，并完成与
    /// `render_to_buffer` 相同的脏区记账（末尾可用 [`take_present_damage`](Self::take_present_damage)
    /// 取本帧提交矩形；`Some(空)` 表示画面无变化，呈现层应跳过本帧提交）。
    ///
    /// 返回物理像素尺寸 (宽, 高)；无 CPU 像素缓冲的实现默认 `None`（呈现层据此回退）。
    fn render_to_rgba(&mut self, _dst: &mut Vec<u8>) -> Option<(u32, u32)> {
        None
    }

    /// 把一批已**预平移**到画布局部坐标（原点 (0,0)、尺寸 `logical_w×logical_h`）的矢量
    /// 图元离屏光栅化为一张物理像素位图（见 [`StaticBitmap`]），供 Canvas 静态层缓存复用。
    ///
    /// 默认 `None`：不支持离屏捕获的后端返回 `None`，调用方（Canvas）自动回退为逐帧矢量
    /// 重绘，行为与开启缓存前完全一致（零回归）。支持的后端（tiny-skia）会覆写它。
    fn rasterize_static_bitmap(
        &mut self,
        _shapes: &[Shape],
        _logical_w: f32,
        _logical_h: f32,
    ) -> Option<StaticBitmap> {
        None
    }
}

/// 滚动条带 blit 的**补绘条带**（物理像素行区间，闭区间 `[t, b)`）。
///
/// 入参与 [`Render::scroll_blit_geometry`] 同口径：`(py, ph)` 为 blit 区域的物理 y 起点与
/// 行数，`pdy` 为纵向位移的物理行数。返回值是与 blit 已写入行域**严格互补**的那段行
/// （`pdy<0` 时内容上移，露出底部 `[py+ph+pdy, py+ph)`；`pdy>0` 时露出顶部 `[py, py+pdy)`），
/// 并向平移区一侧**外扩 1 物理行**作为重叠保险，最后钳回 `[py, py+ph)`。
///
/// 为什么外扩 1 行：平移量按 `round(dy*sf)` 吸附到物理像素网格，条带与平移区理论上在物理
/// 行上严格互补；但补绘内容的坐标是物理整数反除回逻辑浮点（`t/sf`），乘回 `sf` 往返在
/// ±1 ulp 内漂移，AA 遮罩在接缝行可能只覆盖半个像素——重叠 1 行后接缝行必被补绘重画，
/// 消除残留旧帧像素与新旧内容混合的竖直拖影。外扩行与平移区重叠，代价是每帧多画一行，
/// 换零残影。
///
/// `pdy == 0` 返回空条带 `(py, py)`；`|pdy| >= ph` 时条带覆盖全区域（位移越过整段可视区，
/// 上一帧像素已全部移出，调用方本应走全量重绘，此函数保证条带安全不越界）。
pub fn scroll_blit_band(py: i32, ph: i32, pdy: i32) -> (i32, i32) {
    if pdy == 0 {
        return (py, py);
    }
    // 与 blit 行域互补的裸条带（见 tiny-skia / wgpu 的 blit_scroll 逐行搬运行域）。
    let (t, b) = if pdy < 0 { (py + ph + pdy, py + ph) } else { (py, py + pdy) };
    let t = t.max(py);
    let b = b.min(py + ph);
    // 重叠保险：向平移区一侧外扩 1 物理行（方向与位移相反侧），再钳回区域。
    if pdy < 0 { ((t - 1).max(py), b) } else { (t, (b + 1).min(py + ph)) }
}

#[cfg(test)]
mod scroll_blit_band_tests {
    use super::*;

    /// blit 本帧实际写入的物理行区间（与 tiny-skia / wgpu 的逐行搬运行域同构，pdy<0 自底向上拷）。
    fn blit_written(py: i32, ph: i32, pdy: i32) -> (i32, i32) {
        if pdy < 0 { (py, (py + ph + pdy).max(py)) } else { ((py + pdy).min(py + ph), py + ph) }
    }

    /// 无外扩时的裸条带 = blit 未写入但属于区域的行。
    fn raw_band(py: i32, ph: i32, pdy: i32) -> (i32, i32) {
        if pdy < 0 { ((py + ph + pdy).max(py), py + ph) } else { (py, (py + pdy).min(py + ph)) }
    }

    /// 位移 0：没有露出任何新行，条带为空区间。
    #[test]
    fn zero_displacement_yields_empty_band() {
        assert_eq!(scroll_blit_band(10, 50, 0), (10, 10));
    }

    /// pdy<0（内容上移）：裸条带在底部，外扩方向向上（接缝行 = 裸条带顶边那一行）。
    #[test]
    fn upward_scroll_band_expands_into_shifted_side() {
        assert_eq!(scroll_blit_band(0, 100, -10), (89, 100));
    }

    /// pdy>0（内容下移）：裸条带在顶部，外扩方向向下。
    #[test]
    fn downward_scroll_band_expands_into_shifted_side() {
        assert_eq!(scroll_blit_band(0, 100, 10), (0, 11));
    }

    /// 全矩阵不变量：任意区域起点/高度/位移（含越界）下，
    /// ① 返回条带 ⊇ 裸条带（重叠保险只会扩大、绝不漏行）；
    /// ② 返回条带 ⊆ 区域 [py, py+ph)（绝不盖到容器外邻居）；
    /// ③ 外扩量恰 ≤1 行（被区域边界钳住的极端情况允许更少，但不得更多）；
    /// ④ blit 写入区 ∪ 裸条带 恰好铺满区域且不相交（互补性的参照系）。
    #[test]
    fn band_invariants_across_full_displacement_matrix() {
        for py in [-20, 0, 7] {
            for ph in [1, 3, 80] {
                for pdy in -200..=200 {
                    let (t, b) = scroll_blit_band(py, ph, pdy);
                    let (rt, rb) = raw_band(py, ph, pdy);
                    let (wt, wb) = blit_written(py, ph, pdy);
                    // ① 覆盖裸条带
                    assert!(t <= rt && b >= rb, "py={py} ph={ph} pdy={pdy}: 条带 {t}..{b} 未覆盖裸条带 {rt}..{rb}");
                    // ② 不越界
                    assert!(t >= py && b <= py + ph, "py={py} ph={ph} pdy={pdy}: 条带 {t}..{b} 越出区域");
                    // ③ 外扩 ≤1 行
                    assert!(rt - t <= 1 && b - rb <= 1, "py={py} ph={ph} pdy={pdy}: 外扩超过 1 行");
                    // ④ 互补参照系：写入区与裸条带首尾相接（不重叠），并集恰好铺满区域。
                    if pdy < 0 {
                        assert_eq!(wb, rt, "py={py} ph={ph} pdy={pdy}: 写入区底与裸条带顶必须相接");
                    } else {
                        assert_eq!(wt, rb, "py={py} ph={ph} pdy={pdy}: 裸条带底与写入区顶必须相接");
                    }
                    assert_eq!(wt.min(rt), py, "py={py} ph={ph} pdy={pdy}: 并集必须覆盖区域顶");
                    assert_eq!(wb.max(rb), py + ph, "py={py} ph={ph} pdy={pdy}: 并集必须覆盖区域底");
                }
            }
        }
    }

    /// |pdy| ≥ ph（位移越过整段可视区）：上一帧像素全部移出，条带必须覆盖全区域。
    #[test]
    fn displacement_beyond_region_covers_everything() {
        assert_eq!(scroll_blit_band(0, 100, -100), (0, 100));
        assert_eq!(scroll_blit_band(0, 100, 100), (0, 100));
        assert_eq!(scroll_blit_band(0, 100, -500), (0, 100));
        assert_eq!(scroll_blit_band(0, 100, 500), (0, 100));
    }

    /// 贴边条带外扩后被区域边界钳住：不得越界，也不得多扩。
    #[test]
    fn expansion_clamped_at_region_edges() {
        // pdy=1：裸条带 [0,1)，外扩向下 1 行 → [0,2)，无边界可钳。
        assert_eq!(scroll_blit_band(0, 100, 1), (0, 2));
        // pdy=-1：裸条带 [99,100)，外扩向上 1 行 → [98,100)。
        assert_eq!(scroll_blit_band(0, 100, -1), (98, 100));
    }
}

/// 渲染层透明度栈（三家后端共用的唯一实现）。
///
/// 与 clip 栈的差别：clip 需要几何求交、各后端持有形态各异；alpha 只做「压入/读栈顶/相乘」，
/// 故统一收在这个小结构里——后端持有一个字段、三个方法各一行转发即可，避免三份实现各自漂移
/// （历史上 clip 栈的两份实现就因边界处理不同产生过后端间呈现差异）。
#[derive(Default)]
pub struct AlphaStack {
    stack: Vec<u8>,
}

impl AlphaStack {
    /// 压入一层**自身声明**系数：栈内存的是与父链乘算后的**生效值**，故 [`top`](Self::top) 可直接
    /// 被后端烘焙进图元，调用方无需自己乘。传 255 ⇒ 压入的值等于父级值（恒等，零行为变化）。
    pub fn push(&mut self, alpha: u8) {
        let effective = blend_alpha(self.top(), alpha);
        self.stack.push(effective);
    }

    /// 弹出一层（空栈时静默，容忍上层偶发的不配对）。
    pub fn pop(&mut self) {
        self.stack.pop();
    }

    /// 栈顶生效系数；空栈为 255（不透明）。
    pub fn top(&self) -> u8 {
        *self.stack.last().unwrap_or(&255)
    }

    /// 帧首清空：防「渲染中途 panic / 提前 return」漏 pop 后把系数带进下一帧。
    ///
    /// ⚠ **当前三家后端都未接入本方法**（无调用点）：所有站点的 push/pop 严格配对——主递归把 push
    /// 挪在全部 `continue` 之后、末尾统一 pop，宿主内层件走 `render_child_in_alpha`，闭包形态走
    /// [`with_alpha`]，三处都不存在漏弹路径。故此处只留作 panic 兜底的接入点，后端若要在帧首
    /// 收口（如 `clear` / `resize` 内）直接调用即可，无需另造第二份复位逻辑。
    pub fn reset(&mut self) {
        self.stack.clear();
    }

    /// 当前深度（供后端断言与调试）。
    pub fn depth(&self) -> usize {
        self.stack.len()
    }
}

/// 两个系数的相乘折算（0-255 域，四舍五入）：任一方的 255 走恒等短路，避免每帧整数除法。
pub fn blend_alpha(base: u8, own: u8) -> u8 {
    if own == 255 {
        return base;
    }
    if base == 255 {
        return own;
    }
    ((base as u32 * own as u32 + 127) / 255) as u8
}

/// 以「组件自身声明的 `opacity`」为作用域执行 `draw`：内部完成乘算压栈与弹出，调用方**不必**
/// 手写配对，也不存在「中途 return 漏 pop」这一类泄漏（pop 在闭包返回后无条件执行）。
///
/// 站点体量大、或体内有 `continue`/提前 return 而无法收进闭包时，改用配对的
/// [`Render::push_alpha`] / [`Render::pop_alpha`] 两句 —— 语义完全相同，只是配对责任回到调用方。
pub fn with_alpha(render: &mut dyn Render, own: u8, draw: impl FnOnce(&mut dyn Render)) {
    render.push_alpha(own);
    draw(render);
    render.pop_alpha();
}

/// 呈现表面抽象：把「渲染帧 → 屏幕」的提交从具体后端实现中解耦。
///
/// 与 [`Render`]（光栅层）正交的**呈现层**接口：桌面 / Android / Web 软渲由 core 提供
/// `SoftbufferSurface`（softbuffer 直接写窗口后备缓冲），GPU 直出由 render-wgpu 提供
/// `GpuPresent`（帧纹理 copy / swapchain 合成），iOS 由 platform-ios 提供 Metal 实现。
/// 各后端 crate 由此可实现自有呈现面而无需依赖 core（本 trait 与 `Render` 同层）。
pub trait PresentSurface: Send {
    /// 调整呈现表面到新的物理尺寸（`width`/`height` 均为 > 0 的物理像素）。
    fn resize(&mut self, width: u32, height: u32);
    /// 把 `render` 当前帧提交到屏幕：实现内部负责取回目标缓冲、按 `render` 的
    /// `force_full_damage`/`take_present_damage` 契约做局部或全量提交。
    fn present(&mut self, render: &mut dyn Render);

    /// 本表面的 [`present`](Self::present) 是否**必须在 winit 主线程**执行才能可靠上屏。
    ///
    /// 默认 `false`：softbuffer（CoreGraphics 后备缓冲）、Android（ANativeWindow）、Web 的提交
    /// 均为跨线程同步落屏，无主线程事务依赖，故事件线程 inline present 即可、行为不变。
    ///
    /// macOS `CAMetalLayer` 表面覆写为 `true`：其 `nextDrawable` 取回与 `presentsWithTransaction(true)`
    /// 的屏幕合成绑定主线程 `CATransaction` 提交。若在非主线程（如 UI 消息循环线程）inline present,
    /// 画面真正上屏会被推迟到主线程被下一个 OS 事件唤醒去 commit——表现为「点击后不动、再动一下才刷新」,
    /// 且与单次 present 的 CPU 成本无关。core 的 `Window::present` 据此在**非主线程**遇需主线程的表面时,
    /// 不在本线程提交,改置 `needs_full_present` + `request_redraw` 回投主线程 `RedrawRequested` 统一 present。
    fn requires_main_thread_present(&self) -> bool {
        false
    }

    /// 本表面是否承接**独立流层**（视频 / 摄像头帧绕过 UI 光栅通道的呈现路径）。
    ///
    /// 默认 `None`：绝大多数呈现面（softbuffer、Metal、Android、Web 软渲）要么没有可旁路的
    /// 光栅通道，要么旁路后无法保证与 UI 画面的合成次序。返回 `Some` 表示本面愿意承接
    /// [`StreamSurface`]：应用侧的解码 / 采集线程可经 [`StreamSurface::acquire_layer`] 申请一块
    /// **属于该层自己的纹理**，逐帧把像素交进来，由本面在每次 present 时与 UI 画面合成。
    ///
    /// 为什么这个能力落在 `PresentSurface` 而**不是** [`Render`]（立项论证见 `roadmap/RoadmapFinished.md`
    /// 的 M105 章，原仓根那份流媒体建议文档已于 2026-12-08 删除）：「不被 UI 重绘牵连」发生在**提交阶段**——
    /// 谁拥有那块纹理、什么时候写进去、与 UI 画面按什么次序合成，都与光栅器画什么无关。挂在 `Render`
    /// 上会让 CPU 光栅后端（tiny-skia / vello-cpu）背上一个它兑现不了的承诺：它们的画面就是
    /// 一张 CPU 位图，任何图层都必须由它们自己先合成再上屏。
    ///
    /// 返回的是 `Arc`：句柄要能被**生产者线程长期持有**，而 `Window.surface` 本身是
    /// `Box<dyn PresentSurface>`（随窗口存活、不可借用）。
    fn stream_hub(&self) -> Option<Arc<dyn StreamSurface>> {
        None
    }

    /// 本表面是否有「**只因为流层里有待提交的东西**」而必须刷一次 [`present`](Self::present) 的理由
    /// （新帧到达、或某层的显示矩形变了）。
    ///
    /// 为什么单列一条、而不是让上层去 `stream_hub()` 再问：core 的**渲染门**每帧都要问一次
    /// 「UI 零脏区能不能干脆不提交」，而「层里有新帧」同样是不能不提交的理由——否则静止页面上的
    /// 视频会定格在上一层帧，独立呈现面也就失去意义（`app.rs` 的 `render_dirty_window` 早退判定）。
    /// 放在每帧一次的位置上，`stream_hub()` 那条默认实现会白白 `clone` 一个 `Arc`，故有
    /// hub 的表面（`GpuPresent`）直接覆写成本地原子读，默认实现只兜住「不支持流层」的少数派。
    fn stream_has_pending(&self) -> bool {
        self.stream_hub().is_some_and(|hub| hub.has_pending())
    }
}

/// 一次流层申请被拒的**原因**（`advice §6.3`）。
///
/// 只有两种，且都不含「后端不支持流层」——那种情况压根拿不到注册表
/// （[`PresentSurface::stream_hub`] 返 `None`），是两个不同层次的问题，混进同一枚举反而
/// 让调用方失去「该减层数还是该换通路」的判断。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamReject {
    /// 在册层数已达 [`StreamSurface::max_layers`] 上限：减层数，或调高 `HYGUI_STREAM_MAX_LAYERS`。
    Capacity,
    /// 同 `id` 已按相反的 `below_ui` 建过层：改 DSL / 调用侧的层序声明，复用无望。
    Conflict,
}

impl StreamReject {
    /// 面向日志与文档的短串（与变体名一致，避免两处词表漂移）。
    pub fn as_str(&self) -> &'static str {
        match self {
            StreamReject::Capacity => "capacity",
            StreamReject::Conflict => "conflict",
        }
    }
}

impl std::fmt::Display for StreamReject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            StreamReject::Capacity => "层数已达后端上限（可减层或调高 HYGUI_STREAM_MAX_LAYERS）",
            StreamReject::Conflict => "同 id 的层已按相反的 below_ui 建过（层序声明冲突）",
        })
    }
}

/// 流层数上限的**缺省档**（wgpu 侧 `HYGUI_STREAM_MAX_LAYERS` 可覆盖，`advice §6.3`）。
///
/// 8 的来历不是显存（显存由单层边长上限与 ring 深度界定），而是 present 热路径上的固定开销：
/// 每层每帧一次 `write_buffer` + 一次 draw call + 一次锁。放在 graphics 是为了让「trait 默认值」
/// 与「后端实际档位」同源，不在两处各写一份 8。
pub const DEFAULT_STREAM_MAX_LAYERS: usize = 8;

/// **流层注册表**：[`PresentSurface`] 的能力扩展，承接高频视频 / 摄像头帧的独立呈现通道。
///
/// 务必与 `Surface` **组件**区分（两者只差一个词、机制完全不同）：`Surface` 组件在桌面只是
/// **命令双缓冲**——换一层 `Shape` 命令，帧照样走 UI 的 msaa→resolve→composite 光栅与整幅上屏；
/// 本接口承接的帧**不进**光栅通道，落在层自持的纹理里，仅在 present 时与 UI 画面合成一次。
/// 于是「UI 一动 hover 就重画整页 + 顺带重传视频纹理」这条链被切断（M105·P0 落实的
/// 正是这个落点，论证见 `roadmap/RoadmapFinished.md` 的 M105 章）。
///
/// 交接契约（P0，当前实现）：生产者线程 [`StreamHandle::push_frame`] 把 CPU 像素放进槽位并递增
/// 序号，present 时发现序号变化才 `write_texture`。于是
/// - 生产者**永不触碰 GPU**，可在任意线程、任意节拍调用，不需要 device 归属；
/// - 未被消费的旧槽位被新帧直接覆盖 —— 视频语义「最新帧优先、允许跳帧」，天然不会积压；
/// - 代价是每次交帧一次 CPU 拷贝（`P1` 计划：生产者线程直写 GPU 纹理 + NV12 多平面，见
///   `roadmap/Roadmap.md` 的 M105·A1 与 M104·S2）。
pub trait StreamSurface: Send + Sync {
    /// 取得（或首次创建）一个流层。
    ///
    /// - `id`：稳定标识。**同 `id` 重复申请返回同一句柄**（纹理不重建），便于组件重挂载、
    ///   页面原地导航后继续吃同一块显存；
    /// - `below_ui`：合成次序。`false`（默认）画在 UI 画面之上；`true` 画在 UI 之下——后者
    ///   需要 UI 侧在该矩形调用过 [`Render::punch_transparent`] 打洞，否则会被不透明画面盖住
    ///   （表现为不可见，不报错、不崩）。
    ///
    /// 返回 `None`：层数已达后端上限、或 `id` 已存在但 `below_ui` 与首次声明不一致（拒绝
    /// 语义相反的复用，免得调用方以为拿到了 UI 之下的层）。
    ///
    /// ⚠ 想要**区分**这两种拒绝（决定「降级层数」还是「降级通路」）请用
    /// [`try_acquire_layer`](Self::try_acquire_layer)（`advice §6.3`）；本方法保留 `Option`
    /// 形态是为了不动既有调用点的读法。
    fn acquire_layer(&self, id: &str, below_ui: bool) -> Option<Arc<dyn StreamHandle>>;

    /// 申请流层并说明**为什么没拿到**（`advice §6.3`）。
    ///
    /// 存在的理由：`acquire_layer` 返 `None` 时，应用侧分不清「再多给几个名额就有」与
    /// 「这个 id 的层序声明冲突」，只能一律回落 CPU 通路——视频墙场景下这是**用错药**：
    /// 超限该减层数，冲突该改 DSL，回落 CPU 只会把 GPU 省下的开销原样付回去。
    /// 「后端压根不支持流层」不在本枚举内——那是 [`PresentSurface::stream_hub`] 返 `None`，
    /// 两条信息本就该分头问（前者问注册表、后者问表面）。
    ///
    /// 默认实现委托 [`acquire_layer`](Self::acquire_layer) 并把所有失败统一报成
    /// [`StreamReject::Capacity`]：没覆写的后端至少不会误报「冲突」。
    fn try_acquire_layer(&self, id: &str, below_ui: bool) -> Result<Arc<dyn StreamHandle>, StreamReject> {
        match self.acquire_layer(id, below_ui) {
            Some(handle) => Ok(handle),
            None => Err(StreamReject::Capacity),
        }
    }

    /// 当前**在册**的层 id（申请顺序）。
    ///
    /// 这是「不用使用方自持一份名单与呈现面对账」的出口（`advice §4.3`）：切布局 / 分支重建后，
    /// 宿主 widget 已消失而层还挂在注册表上时，本列表就是唯一能看出「有哪些孤儿层」的读数，
    /// 也是 `global_api::stream_layers()` 的数据源。
    ///
    /// 默认返回空表：没有层概念的注册表零改动，且「空」与「无孤儿」在语义上一致。
    fn layer_ids(&self) -> Vec<String> {
        Vec::new()
    }

    /// 本后端愿意承接的最大层数（诊断与文档用；`advice §6.3` 要求它**可配**而非硬编码）。
    ///
    /// 默认 [`DEFAULT_STREAM_MAX_LAYERS`]：覆写者（wgpu）按 `HYGUI_STREAM_MAX_LAYERS` 报实际档位。
    fn max_layers(&self) -> usize {
        DEFAULT_STREAM_MAX_LAYERS
    }

    /// 释放一个流层（其 GPU 纹理随最后一个句柄 drop 而回收）。幂等：`id` 不存在时静默返回。
    fn drop_layer(&self, id: &str);

    /// `id` 当前是否仍**在册**（注册表里有对应的存活层）。
    ///
    /// 存在的理由（`advice §10.12`）：`drop_layer` 只摘呈现面侧的登记，够不到 core 的
    /// `Surface` widget——若某条释放路径（应用直接调本 trait、或呈现面自身回收）在 widget 仍
    /// 握着 `stream_layer` 句柄时就把层摘走，widget 侧会残留一个已 `release()` 的失效句柄：
    /// `is_stream_attached()` 恒真、`below_ui` 的打洞判据恒真，而呈现面早已不再合成 → 屏幕上
    /// 留下一块永不自愈的黑洞。core 侧 `Surface::render` 据此在打洞前复核「句柄对应的层是否还在册」，
    /// 让残留句柄自动降级为不打洞（黑洞自愈），无需依赖 widget 句柄一定被同步清掉。
    ///
    /// 默认 `true`：**不认识「层」概念的后端保持既有行为**（tiny-skia / vello_cpu / wasm 的
    /// dummy 注册表从不返回句柄，本方法也不参与判定），只有真正持有层注册表的后端（wgpu）才覆写。
    fn is_registered(&self, _id: &str) -> bool {
        true
    }

    /// 是否有任何一层存在「本帧必须提交」的理由：收到过尚未写进纹理的新帧，或显示矩形变过。
    ///
    /// 语义边界（与 `stream` 模块的计数口径一致，别与「有内容的层数」混为一谈）：
    /// - 只反映**待提交的变化**，不反映层里有没有画面——建了层但一帧没交 ⇒ `false`；
    /// - 每次 present 的 `upload + prepare` 之后应回到 `false`（含「矩形退化所以什么都没画」
    ///   这类早退路径），否则上层拿它做的「无脏区也别跳过提交」判定会永久为真，把整窗的
    ///   damage-skip 优化作废；
    /// - 必须是**廉价**调用（每帧一次，走原子/短锁，不得分配）。
    ///
    /// 默认 `false`：只用于能力扩展，没有流层概念的后端零改动。
    fn has_pending(&self) -> bool {
        false
    }
}

/// 单个流层的句柄：生产者线程唯一需要认识的类型。`Send + Sync`，可跨线程长期持有。
pub trait StreamHandle: Send + Sync {
    /// 交一帧**预乘 alpha 的 RGBA8** 像素（`rgba.len() >= width * height * 4`，stride =
    /// `width * 4`）。与 [`Render::draw_image`] 的预乘口径一致，合成时无需二次折算。
    ///
    /// 返回 `false` = 未受理（尺寸为 0、像素不足、层已释放或超后端上限），调用方据此回退到
    /// `Surface` 组件通路即可，不必担心半帧。本方法**不阻塞、不触碰 GPU**，可从采集 / 解码线程
    /// 直接调用。
    ///
    /// 交帧后需自行唤醒一次重绘（core 侧 `Application::request_redraw_dirty`）：**框架不会自己
    /// 攒出一次唤醒**（层里没有定时器、也不持事件循环句柄）。但唤醒之后不必担心「UI 一个字没变
    /// 会不会被整窗的零脏早退吃掉」——渲染门会问一次 [`PresentSurface::stream_has_pending`]，
    /// 层里有待提交帧即放行提交。两步缺一的后果分别是：少唤醒 = 画面等到下次 UI 变动才动（像卡死）；
    /// 只唤醒不看层 = 静止页面上的视频定格在上一层帧。
    fn push_frame(&self, rgba: &[u8], width: u32, height: u32) -> bool;

    /// 交一帧 **NV12 双平面**像素（M104·S2）：`y` 是全分辨率亮度面（stride = `width`，
    /// 长度 ≥ `width*height`），`uv` 是半分辨率色度面（stride = `width`，交错 U/V，
    /// 长度 ≥ `width*height/2`）。`width`/`height` 必须是偶数（4:2:0 约束）。
    ///
    /// `matrix` 指定色转矩阵：`0` = BT.601、`1` = BT.709、`2` = BT.2020；
    /// `limited` 为 `true` 时按 limited range（16–235）解释，否则 full range（0–255）。
    ///
    /// 返回 `false` = 未受理（不支持 NV12 / 尺寸非法 / 层已释放），调用方应回退到
    /// [`push_frame`](Self::push_frame) 的 RGBA8 通路。**默认 no-op 返回 false**：
    /// 没有 NV12 能力的后端/句柄无需改动——这是能力扩展，不是回归。
    ///
    /// 本方法同样 **不阻塞、不触碰 GPU**，可从采集/解码线程直接调用；交帧后的重绘唤醒
    /// 义务与 [`push_frame`](Self::push_frame) 完全相同。
    fn push_frame_nv12(
        &self,
        _y: &[u8],
        _uv: &[u8],
        _width: u32,
        _height: u32,
        _matrix: u8,
        _limited: bool,
    ) -> bool {
        false
    }

    /// 设置该层在窗口内的显示矩形（**逻辑像素**，与组件坐标同域；present 时按 scale factor
    /// 换算成物理像素）。窗口缩放、布局变化后重调本方法即可，**不必**重交帧——层里的画面与
    /// 显示位置是两件事。
    fn set_rect(&self, x: f32, y: f32, width: f32, height: f32);

    /// 已受理的帧数。既是诊断口径（「生产者到底有没有在交帧」），也是回归钉子的判据：
    /// 测试据此断言「交了两帧 ⇒ 序号推进 2」「层被 drop 后交帧 ⇒ 序号不动」。
    fn seq(&self) -> u64;

    /// 登记**适配模式**（`advice §6.3`）：取值 `"contain"` / `"cover"` / `"fill"` / `"none"`，
    /// 与 `Surface` 组件的 DSL `fit:` 及 CSS `object-fit` 同口径。
    ///
    /// 为什么需要这条：层的 quad 过去只会按矩形**拉伸**，而 CPU 通路的 `Surface` 默认是
    /// `contain` 留白居中——于是挂层后使用方必须自己重算 contain 矩形，否则 16:9 的帧塞进
    /// 非 16:9 的格子就变形（台账 6.3 实测的坑，且「每个使用方各算一遍、各自出错」）。
    /// 现在由 `Surface::attach_stream` 把宿主 `fit` 一并登记进来，使用方无需再感知。
    ///
    /// 默认 no-op：后端没有 fit 概念时保持既有「按矩形拉伸」行为——这是能力缺省，不是回归。
    fn set_fit(&self, fit: &str) {
        let _ = fit;
    }
}

// ============================ 行带并行的「页面适配」 ============================
//
// 两个 CPU 光栅后端（tiny-skia / vello_cpu）都按水平行带并行绘制，「本帧切几条带」由同一套
// 判据决定。放在这里而不是各后端内部，是为了避免两份阈值各自漂移——它们来自同一台机器的
// 同一批实测标定，一旦分叉，「换个后端同一页面档位不一样」这类问题极难复核。

/// 图元的成本类型：插桩分桶与页面适配共用同一套分类。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShapeKind {
    /// 矢量几何（矩形 / 圆 / 路径 / 线…）
    Vector,
    /// 文本（排版 + 字形位图 blit）
    Text,
    /// 位图（图片 / 视频帧）
    Image,
}

impl ShapeKind {
    /// 按图元变体归类；`Shape` 新增变体时只需在这里决定它算哪一类。
    pub fn of(shape: &Shape) -> Self {
        match shape {
            Shape::Text(_) => ShapeKind::Text,
            Shape::Image(_) => ShapeKind::Image,
            _ => ShapeKind::Vector,
        }
    }
}

/// 行带并行的最大带数。超过物理核数再多切只是增加调度与写回开销；上限 8 也避免 4K 屏上
/// 切出二十多条带后每带只剩几十行。
pub const PAR_RASTER_MAX_BANDS: usize = 8;

/// 每条带的最小高度（物理像素）。低于它时每带的固定开销（线程起停、带画布的载入与写回、
/// 或每带重复遍历一遍全部图元）会盖过并行收益。
pub const PAR_RASTER_MIN_BAND_H: u32 = 96;

/// 判据①：矢量几何占本页**等效工作量**的比例（千分比）达到此值，才算「几何主导」。
///
/// 取 80% 而不是 50%：只有几何几乎独占成本时才值得为它换档。文本/图片只要掺进两成以上，
/// 页面的并行特性就更接近 blit（延迟受限，多带仍能持续加速）：实测混合页（几何份额 555‰）
/// 4 带与 2 带打平、文本页（47‰）4 带快 12%。
pub const PAR_RASTER_VECTOR_SHARE_PERMILLE: usize = 800;

/// 等效工作量权重：一段文本按几个「等效几何图元」计。
///
/// 本机标定（1920×1080 / sf=2 / 空载中位数）：1 个矢量图元 ≈ 22 µs，1 段文本 ≈ 96 µs
/// （≈4.4 个几何图元——文本虽只做位图 blit，但位图面积大、每段还要过一次缓存查表）。
/// 取整为 4 是为了让权重只表达「量级」，不让精度假象掩盖它本身是标定值。
pub const PAR_RASTER_TEXT_WEIGHT: usize = 4;

/// 等效工作量权重：一个位图图元（图片 / 视频帧）按几个「等效几何图元」计。
///
/// 1080p 视频帧的 blit 成本约为一段文本的 2 倍量级，故取文本权重的 2 倍。
pub const PAR_RASTER_IMAGE_WEIGHT: usize = 8;

/// 判据②：本页等效工作量低于此值就直接串行——**与构成无关**。
///
/// 切带的固定成本只跟画布大小有关：每带都要把对应行段载入、画完再写回，全帧合计是 2 倍
/// 整幅字节的内存流量（1080p ≈ 16 MB，本机 ≈0.9 ms），再加线程起停。光栅化本身不到这个
/// 量级时并行必亏——实测 36 等效图元的页面串行 0.75 ms、并行 1.67 ms（慢 123%）。
/// 90 等效图元 × 22 µs ≈ 2 ms，与上面的固定成本同量级。按画布面积线性缩放。
///
/// 它顶替了原先「图元数 < 24 就不切」的粗判据：图元数与成本不成比例（1 段 5000 字的文本
/// 是 1 个图元却远比 30 条分隔线贵），按等效工作量判才不会漏掉「少图元但贵」的页面。
pub const PAR_RASTER_MIN_WORK_SHAPES: usize = 90;

/// 判据③：几何主导页的等效工作量超过此值才把带数拉满。
///
/// 几何的带数收益边际递减：每带都要重跑全部图元的裁剪判断与路径构建，这份重复开销的**总量**
/// 随带数线性增长。实测（4 逻辑核 / 2 物理核）：180 与 360 等效图元处 2 带与 4 带打平
/// （重复测量互有胜负）；1200 个才拉开到 2 带 20.0 ms / 4 带 18.3 ms。205 × 22 µs ≈ 4.5 ms。
pub const PAR_RASTER_FULL_BANDS_WORK_SHAPES: usize = 205;

/// 页面构成：本帧图元按 [`ShapeKind`] 的计数。
///
/// 为什么用「画了什么」而不是「上一帧花了多久」：带并行下耗时无法可靠测量——4 条带跑在
/// 2 个物理核上时每带的墙钟都被拉长约 2 倍，「最慢带 × 带数」会把串行成本估高 2.4 倍
/// （实测 180 等效图元的页面估 9.5 ms / 真实 4.0 ms），照它分档会在 4 带与 2 带之间来回
/// 振荡。计数只看本帧内容，与带数无关，稳定可复现。
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct PageMix {
    /// 矢量几何图元数
    pub vector_n: usize,
    /// 文本图元数
    pub text_n: usize,
    /// 位图图元数
    pub image_n: usize,
}

impl PageMix {
    /// 累计一个图元。
    pub fn add(&mut self, shape: &Shape) {
        self.add_kind(ShapeKind::of(shape));
    }

    /// 按已分类的成本类型累计。
    ///
    /// 后端手里只有自己的待编码指令（拿不到 `Shape`）时用这个入口，免得为了计数再反查一遍类型。
    pub fn add_kind(&mut self, kind: ShapeKind) {
        match kind {
            ShapeKind::Vector => self.vector_n += 1,
            ShapeKind::Text => self.text_n += 1,
            ShapeKind::Image => self.image_n += 1,
        }
    }

    /// 本页的等效工作量（单位：等效几何图元）。
    pub fn work_units(&self) -> usize {
        self.vector_n
            + self.text_n * PAR_RASTER_TEXT_WEIGHT
            + self.image_n * PAR_RASTER_IMAGE_WEIGHT
    }

    /// 几何占等效工作量的比例（千分比）；空帧按「几何主导」处理，与适配引入前一致。
    pub fn vector_permille(&self) -> usize {
        let total = self.work_units();
        if total == 0 {
            return 1000;
        }
        self.vector_n * 1000 / total
    }
}

/// 本机可用的满带数：逻辑核数，封顶 [`PAR_RASTER_MAX_BANDS`]。
///
/// wasm 没有线程（`available_parallelism` 恒为 1），显式短路省掉一次系统调用。
pub fn full_band_count() -> usize {
    if cfg!(target_arch = "wasm32") {
        return 1;
    }
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(PAR_RASTER_MAX_BANDS)
}

/// 页面适配：本帧该切几条带。返回 1 表示「不切，走串行」。
///
/// 三步判据，均由本机实测标定（1920×1080 / sf=2 / 空载中位数）：
/// ① **绝对工作量**不到 [`PAR_RASTER_MIN_WORK_SHAPES`]（按画布面积缩放）→ 串行。切带的
///    固定成本只跟画布大小有关，页面画得再少也照付。
/// ② blit（文本/图片）主导 → **满带**。这类页面是延迟受限，多开线程能持续隐藏内存延迟。
/// ③ 几何主导 → 按工作量分两档：中等用 2 带，够贵才满带。几何图元每进一条带都要重跑裁剪
///    判断与路径构建，这份重复开销的总量随带数线性增长；打平区间取 2 带，是因为少一半
///    线程就不必在「逻辑核 > 物理核」的机器上白白超订。
///
/// `width`/`height` 是本帧画布（物理像素），只用于按面积缩放工作量阈值——带画布的载入与
/// 写回成本与像素数成正比，小窗口的 2 ms 与大窗口的并不是一回事。
pub fn target_bands(mix: PageMix, width: u32, height: u32, full: usize) -> usize {
    if full < 2 {
        return full;
    }
    let scale = (width as f64 * height as f64) / (1920.0 * 1080.0);
    let units = mix.work_units() as f64;
    if units < PAR_RASTER_MIN_WORK_SHAPES as f64 * scale {
        return 1;
    }
    if mix.vector_permille() < PAR_RASTER_VECTOR_SHARE_PERMILLE {
        return full;
    }
    if units < PAR_RASTER_FULL_BANDS_WORK_SHAPES as f64 * scale {
        2
    } else {
        full
    }
}

/// 把「目标带数」落到画布上：返回 `(带数, 带高)`，`None` 表示不值得切。
///
/// 带数取「目标带数 / 上限 / 最小带高能切出的条数」三者最小，再按实际带高回算带数，
/// 保证最后一带不会只剩几行。
pub fn band_plan(want: usize, height: u32) -> Option<(usize, u32)> {
    let by_height = (height / PAR_RASTER_MIN_BAND_H) as usize;
    let bands = want.min(PAR_RASTER_MAX_BANDS).min(by_height);
    if bands < 2 {
        return None;
    }
    let band_h = height.div_ceil(bands as u32);
    Some((height.div_ceil(band_h) as usize, band_h))
}

#[cfg(test)]
mod page_adapt_tests {
    use super::*;

    fn mix(vector_n: usize, text_n: usize) -> PageMix {
        PageMix {
            vector_n,
            text_n,
            image_n: 0,
        }
    }

    /// 1080p 下阈值取字面值，便于把「90 / 205」直接写进断言。
    fn plan_1080p(m: PageMix, full: usize) -> Option<(usize, u32)> {
        band_plan(target_bands(m, 1920, 1080, full), 1080)
    }

    #[test]
    fn geometry_page_bands_follow_workload() {
        let full = 4;
        assert_eq!(plan_1080p(mix(PAR_RASTER_MIN_WORK_SHAPES - 1, 0), full), None);
        assert_eq!(
            plan_1080p(mix(PAR_RASTER_MIN_WORK_SHAPES, 0), full).map(|(n, _)| n),
            Some(2)
        );
        assert_eq!(
            plan_1080p(mix(PAR_RASTER_FULL_BANDS_WORK_SHAPES, 0), full).map(|(n, _)| n),
            Some(full)
        );
    }

    /// blit 主导页不进几何的两档分档：工作量够就用满带。
    #[test]
    fn blit_heavy_page_skips_geometry_tiers() {
        let full = 4;
        assert_eq!(target_bands(mix(0, 24), 1920, 1080, full), full);
        // 60 段文本（等效 240）掺 100 个几何：几何份额 100×1000/340 ≈ 294‰
        assert_eq!(mix(100, 60).vector_permille(), 294);
        assert_eq!(target_bands(mix(100, 60), 1920, 1080, full), full);
    }

    /// 权重让「少图元但贵」的页面不被漏掉：23 段文本（等效 92）过门槛，24 条几何（24）不够。
    #[test]
    fn text_weight_lifts_blit_heavy_pages_over_threshold() {
        let full = 4;
        assert_eq!(
            target_bands(
                mix(0, PAR_RASTER_MIN_WORK_SHAPES / PAR_RASTER_TEXT_WEIGHT + 1),
                1920,
                1080,
                full
            ),
            full
        );
        assert_eq!(target_bands(mix(24, 0), 1920, 1080, full), 1);
    }

    /// 阈值随画布面积缩放：同一份工作在小窗口上已够贵，在 1080p 上还不值。
    #[test]
    fn workload_threshold_scales_with_canvas_area() {
        let full = 4;
        assert!(target_bands(mix(20, 0), 320, 240, full) >= 2);
        assert_eq!(target_bands(mix(20, 0), 1920, 1080, full), 1);
    }

    /// 单核机器上无论页面多贵都只能串行。
    #[test]
    fn single_core_never_splits() {
        assert_eq!(target_bands(mix(5000, 0), 1920, 1080, 1), 1);
        assert_eq!(band_plan(1, 1080), None);
        // 画布太矮同样切不出两条够高的带
        assert_eq!(band_plan(4, 120), None);
    }
}

/// 渲染层透明度栈的常驻金标。
///
/// 三条后端各持有一个 [`AlphaStack`] 字段并三行转发，**语义只在这里定义一次**。
/// 这几条钉住的是最容易各自漂移的三点：嵌套乘算的基准、255 的恒等短路、以及
/// 「无条件配对」是否真的安全（调用点大量写成 `push_alpha(own)` … `pop_alpha()`，
/// 一旦 255 不再是恒等，漏判的地方就会把父链系数意外重置成不透明）。
#[cfg(test)]
mod alpha_stack_tests {
    use super::*;

    /// 栈内存「父链 × 自身」的生效值：嵌套时调用方不必、也不该自己再乘一遍。
    #[test]
    fn nested_push_multiplies_against_the_parent_chain() {
        let mut s = AlphaStack::default();
        assert_eq!(s.top(), 255, "空栈恒不透明");
        s.push(204); // 0.8
        assert_eq!(s.top(), 204);
        s.push(128); // 0.5 × 0.8 ⇒ 0.4（102.9 → 102）
        assert_eq!(s.top(), 102);
        s.pop();
        assert_eq!(s.top(), 204, "弹出后必须精确回到父级值");
        s.pop();
        assert_eq!(s.top(), 255);
        assert_eq!(s.depth(), 0);
    }

    /// 255 是恒等元 ⇒ 未声明 `opacity` 的件也能无条件下推底收（配对无须判等）。
    #[test]
    fn identity_alpha_is_a_no_op_so_pairing_can_be_unconditional() {
        let mut s = AlphaStack::default();
        s.push(255);
        assert_eq!(s.top(), 255);
        s.pop();

        s.push(128);
        s.push(255);
        assert_eq!(s.top(), 128, "恒等层不得改变父链生效值");
        s.pop();
        assert_eq!(s.top(), 128, "恒等层的弹出同样不该动父链");
        s.pop();

        // 多余的 pop 只容忍、不崩、不把已生效的父链系数抹掉
        s.push(64);
        s.pop();
        s.pop();
        assert_eq!(s.top(), 255);
    }

    /// 全透是一次性的：链上任何一层为 0 ⇒ 后代再怎么不透明也是 0；`reset` 挡住跨帧泄漏。
    #[test]
    fn zero_sticks_down_the_chain_and_reset_bounds_the_scope() {
        let mut s = AlphaStack::default();
        s.push(0);
        s.push(255);
        s.push(200);
        assert_eq!(s.top(), 0, "父链已全透，子层不该把它「洗白」");
        s.reset();
        assert_eq!(s.top(), 255, "帧首 reset 后不得把上一帧系数带进本帧");
        assert_eq!(s.depth(), 0);
    }

    /// [`blend_alpha`] 的取整与短路（后端与栈共用这唯一算式）。
    #[test]
    fn blend_alpha_rounds_half_up_and_short_circuits_identities() {
        assert_eq!(blend_alpha(255, 128), 128);
        assert_eq!(blend_alpha(128, 255), 128);
        assert_eq!(blend_alpha(255, 255), 255);
        assert_eq!(blend_alpha(0, 128), 0);
        assert_eq!(blend_alpha(128, 128), 64); // (16384+127)/255 = 64.74
        assert_eq!(blend_alpha(204, 128), 102); // 0.8×0.5
        assert_eq!(blend_alpha(1, 1), 0, "极小值乘算塌到 0 是既定口径（如实钉住，非缺陷）");
        assert_eq!(blend_alpha(255, 0), 0);
    }
}

/// 流层能力扩展的**默认实现**钉子。
///
/// 六个后端里目前只有 wgpu 的 `GpuPresent` 覆写了 `stream_hub` / `stream_has_pending`，其余
/// 五个全靠这里的默认值同时过编译与过语义。「trait 默认实现 = 新增后端零改动」是本模块的
/// 核心承诺，而它一旦被人误改（例如把 `stream_has_pending` 的默认写成 `true`，或把
/// `has_pending` 的默认写成 `true`），后果是**五个后端同时**在静止页面上空转提交、
/// 把 damage-skip 整窗作废，且没有任何编译错误提示。故必须有无头钉子。
#[cfg(test)]
mod stream_capability_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// 只实现两个必要方法的假表面（代表 softbuffer / Metal / Android / Web 那一类）。
    struct NoopSurface;
    impl PresentSurface for NoopSurface {
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn present(&mut self, _render: &mut dyn Render) {}
    }

    /// 可控的假注册表：用来验默认 `stream_has_pending` 是否**如实转发** hub 的答复。
    struct FakeHub(AtomicBool);
    impl StreamSurface for FakeHub {
        fn acquire_layer(&self, _id: &str, _below_ui: bool) -> Option<Arc<dyn StreamHandle>> {
            None
        }
        fn drop_layer(&self, _id: &str) {}
        fn has_pending(&self) -> bool {
            self.0.load(Ordering::Relaxed)
        }
    }

    /// 支持流层的表面：只覆写 `stream_hub`，`stream_has_pending` 留默认。
    struct WithHub(Arc<FakeHub>);
    impl PresentSurface for WithHub {
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn present(&mut self, _render: &mut dyn Render) {}
        fn stream_hub(&self) -> Option<Arc<dyn StreamSurface>> {
            Some(self.0.clone())
        }
    }

    /// 既不覆写 `stream_hub` 也不覆写 `has_pending` 的注册表（最省事的后端形态）。
    struct BareHub;
    impl StreamSurface for BareHub {
        fn acquire_layer(&self, _id: &str, _below_ui: bool) -> Option<Arc<dyn StreamHandle>> {
            None
        }
        fn drop_layer(&self, _id: &str) {}
    }

    #[test]
    fn surface_without_hub_reports_no_stream_capability_at_all() {
        let s = NoopSurface;
        assert!(s.stream_hub().is_none(), "默认必须报「不支持」，否则五后端会被当成有流层");
        assert!(!s.stream_has_pending(), "无 hub ⇒ 绝不该产生「因层而必须提交」的理由（零回归前提）");
        // 同一条默认链上的既有能力探测也须保持原口径（present 是否必须回主线程）。
        assert!(!s.requires_main_thread_present());
    }

    #[test]
    fn default_stream_has_pending_forwards_the_hub_answer() {
        let hub = Arc::new(FakeHub(AtomicBool::new(false)));
        let s = WithHub(hub.clone());
        assert!(!s.stream_has_pending(), "hub 说没待提交帧，表面就不能放行");
        hub.0.store(true, Ordering::Relaxed);
        assert!(
            s.stream_has_pending(),
            "hub 说有新帧就必须放行，否则静止页面上的视频会定格在上一层帧"
        );
    }

    #[test]
    fn hub_without_has_pending_defaults_to_false() {
        assert!(!BareHub.has_pending(), "注册表未表态时默认「无待提交」，不得默认放行提交");
    }

    /// `advice §6.3`：新增的三条默认实现必须**如实保守**——说不出原因就说容量、没有层就报空表、
    /// 不支持 fit 就静默 no-op。默认值写错会让其余五个后端在无人察觉的情况下改行为。
    #[test]
    fn new_stream_defaults_stay_conservative() {
        // 拒绝原因：默认实现只能报 Capacity（它无从区分），且绝不 panic / 不得伪报成功。
        assert_eq!(
            BareHub.try_acquire_layer("v", false).err(),
            Some(StreamReject::Capacity),
            "`acquire_layer` 返 None 时默认须折算成 Capacity"
        );
        // 在册层：未覆写 ⇒ 空表（「空」与「无孤儿」同义，调用方据此对账不会误判）。
        assert!(BareHub.layer_ids().is_empty());
        // 上限：默认档与后端缺省同源（不得在别处再写一份 8）。
        assert_eq!(BareHub.max_layers(), DEFAULT_STREAM_MAX_LAYERS);
        assert_eq!(DEFAULT_STREAM_MAX_LAYERS, 8, "缺省档改动会同时影响 trait 默认值与 wgpu 档位，须显式确认");
        // fit：默认 no-op，未覆写的后端仍按矩形拉伸（能力缺省 ≠ 回归）。
        struct NoopHandle;
        impl StreamHandle for NoopHandle {
            fn push_frame(&self, _rgba: &[u8], _width: u32, _height: u32) -> bool { false }
            fn set_rect(&self, _x: f32, _y: f32, _width: f32, _height: f32) {}
            fn seq(&self) -> u64 { 0 }
        }
        let h = NoopHandle;
        h.set_fit("cover");
        assert_eq!(h.seq(), 0, "默认 set_fit 不得产生任何可观测副作用");
        // 两种拒绝原因都得有可读文本（日志与文档共用，避免两处词表）。
        assert_eq!(StreamReject::Capacity.as_str(), "capacity");
        assert_eq!(StreamReject::Conflict.as_str(), "conflict");
        let conflict = StreamReject::Conflict.to_string();
        assert!(conflict.contains("below_ui"), "Display 要能自解释：{conflict}");
    }

    /// `advice §10.12` 在册默认钉子：不认识「层」的后端（未覆写 `is_registered`）必须**恒报在册**。
    /// 默认若误写成 `false`，core 侧 `Surface::render` 的打洞复核会把它们的正常挂接一律判成「不在册」
    /// 而停止打洞——**五个后端同时**改行为却无编译错误。故必须钉住默认 `true`。
    #[test]
    fn is_registered_defaults_true_without_layers() {
        assert!(BareHub.is_registered("x"), "未覆写的注册表默认须在册（零回归前提）");
        assert!(
            FakeHub(AtomicBool::new(false)).is_registered("x"),
            "即便层从申请不到，未覆写 `is_registered` 仍须报在册（该默认不参与判定）"
        );
    }
}
