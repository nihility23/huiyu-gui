//! M101 · **G0** —— wgpu 光栅链路的分相插桩（`HYGUI_PERF` 门控）。
//!
//! ## 为什么要有这个模块
//! GPU 直出链路此前只有 `present.surface` 一行的 `flush=` 总数（= `frame_texture` 内部的
//! 全部落帧工作），**看不出这笔钱花在哪儿**：是 CPU 侧的 `write_buffer` 上传、逐条 draw 的
//! 管线切换、两条 pass 的编码，还是 `queue.submit` 本身？Roadmap §4 的 G1/G3/G4/G5 各自的
//! 收益落点不同（合批省编码、MSAA 策略省带宽、快照局部化省 copy、纹理池省上传），没有分相
//! 读数就谁也无法验收 —— 故 G0 是 G1~G6 的前置门（Roadmap M101·G0）。
//!
//! ## 输出格式（沿用框架统一单行）
//! `perf|<节点>|<耗时us>|<附加指标>`，附加指标为逗号分隔的 `key=value`（纯整数、不带单位后缀，
//! 时间字段把单位写进键名 `*_us`）。两条节点：
//! - `gpu.raster`：一次 [`render_pass`](crate::wgpu_render::WgpuRender::render_pass) 落帧批次；
//! - `gpu.copy`：一次「纯拷贝型」提交（overlay 背景快照 / 恢复 / 滚动 blit），G4 的直接对象。
//!
//! 与 `present.surface` 的差异（`flush=120us` 把单位写在值里）是**有意**的：本模块的字段全部
//! 是脚本要直接做除法的计数/字节量（`us_per_draw`、`upload_bytes`），值里带单位会让通用
//! `split(',') + split('=')` 解析出字符串；新节点用键名带单位、值纯整数更好聚合。两套并存
//! 已在 Roadmap M101·G0 的落码说明里登记，采样脚本按节点名分支即可。
//!
//! ## 口径限制（不得越过的一步）
//! `encode_us` / `submit_us` 都是 **CPU 侧墙钟**：wgpu 的命令提交是异步的，GPU 真正执行完
//! 成没有栅栏就读不到。所以本插桩能回答「CPU 为这一帧付了多少」，**不能**回答「GPU 跑了多久」；
//! 后者要 `wgpu::Queue::on_submitted_work_done` 或厂商层计时，不在 G0 范围（登记为 G0 的
//! 已知边界，见 Roadmap M101·G0 落码说明）。
//!
//! ## 门控与计数纪律
//! - 总门 = [`huiyu_gui_common::knob::perf_enabled`]（`HYGUI_PERF`，wasm32 恒关，与
//!   `gpu_present` 同源）；
//! - **计时**只在门开时取时钟（[`perf_now`] 门关返回 `None`，[`perf_us`] 随之恒 0），
//!   热路径零开销；
//! - **计数**不挂门（一次原子加，代价远低于紧随其后的 GPU 调用），但**每批落帧必 `take()`
//!   归零**，`clear()` 亦归零 —— 这样字段恒表示「本批」，不会像「自进程启动累计」那样
//!   给出与当前帧无关、比没有读数更误导的数字（对齐 tiny-skia `perf::begin_frame` 的纪律）。

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// `HYGUI_PERF` 总门（框架唯一实现，口径见 [`huiyu_gui_common::knob::perf_enabled`]）。
/// wasm32 无 env/时钟基础设施 ⇒ 恒关（与 `gpu_present` 此前的局部封装同语义）。
#[cfg(not(target_arch = "wasm32"))]
pub use huiyu_gui_common::knob::perf_enabled;

#[cfg(target_arch = "wasm32")]
pub fn perf_enabled() -> bool {
    false
}

/// 门控秒表起点（门关恒 `None`，热路径不触碰时钟）。
#[cfg(not(target_arch = "wasm32"))]
pub fn perf_now(on: bool) -> Option<std::time::Instant> {
    if on {
        Some(std::time::Instant::now())
    } else {
        None
    }
}

#[cfg(target_arch = "wasm32")]
pub fn perf_now(_on: bool) -> Option<()> {
    None
}

/// 起点到当前的微秒（起点 `None`（门关）恒 0）。
#[cfg(not(target_arch = "wasm32"))]
pub fn perf_us(start: &Option<std::time::Instant>) -> u128 {
    start.map(|t| t.elapsed().as_micros()).unwrap_or(0)
}

#[cfg(target_arch = "wasm32")]
pub fn perf_us(_start: &Option<()>) -> u128 {
    0
}

/// 切片占用字节数（顶点/索引按元素尺寸折算）。
///
/// 用 `size_of_val(&[T])` 而非手写 `len() * size_of::<T>()`：后者各调用点要记三种顶点类型
/// 的布局，前者一行且不会与 `bytemuck::cast_slice` 的实际长度漂移（两者恒等）。
pub fn slice_bytes<T>(v: &[T]) -> u64 {
    std::mem::size_of_val(v) as u64
}

/// 一个落帧批次（= 一次 `render_pass`）的分相累加器。
///
/// 字段全用原子量而非 `Cell`：`measure_text_width` 只有 `&self`（`Render`  trait 方法签名），
/// 需要内部可变性；而 `WgpuRender: Sync` 又排斥 `Cell`。原子的实际并发度为零（渲染器只在
/// 光栅线程用），`Relaxed` 足够。
#[derive(Debug, Default)]
pub struct GpuBatchPerf {
    /// 本批派发的图元 draw 数（`StreamCmd::Shape`）。
    draws_shape: AtomicU32,
    /// 本批派发的图像 draw 数（`StreamCmd::Image`）。
    draws_image: AtomicU32,
    /// 本批派发的文字 draw 数（`StreamCmd::Text`，**逐字形一条**，G1 合批的分母）。
    draws_text: AtomicU32,
    /// 本批 `queue.write_buffer` 字节合计（vbo/ibo/ubo）。
    upload_bytes: AtomicU64,
    /// 本批 `queue.write_texture` 字节合计（图像像素上传，G5 主指标）。
    tex_upload_bytes: AtomicU64,
    /// 本批新建的图像纹理数（复用池命中不计，G5 验收判据）。
    tex_created: AtomicU32,
    /// 本批**字形位图缓存未命中**次数 = swash 重光栅并写 atlas 的次数（`glyph_new`，G2 判据）。
    glyph_new: AtomicU32,
    /// 本批写进 R8 字形 atlas 的字节合计（每个新字形一次 `write_texture`，文本页的提交开销项）。
    atlas_upload_bytes: AtomicU64,
    /// 本批 cosmic-text shaping 调用次数（每次一对 `Buffer::new` + `shape_until_scroll`，G2 判据）。
    shape_calls: AtomicU32,
}

impl GpuBatchPerf {
    /// 记一次 buffer 上传（字节）。
    #[inline]
    pub fn add_upload(&self, bytes: u64) {
        if bytes > 0 {
            self.upload_bytes.fetch_add(bytes, Ordering::Relaxed);
        }
    }

    /// 记一次 `write_texture` 上传（字节）。
    #[inline]
    pub fn add_tex_upload(&self, bytes: u64) {
        if bytes > 0 {
            self.tex_upload_bytes.fetch_add(bytes, Ordering::Relaxed);
        }
    }

    /// 记一次图像纹理新建（[`super::wgpu_render`] 的复用池命中不走这里）。
    #[inline]
    pub fn bump_tex_created(&self) {
        self.tex_created.fetch_add(1, Ordering::Relaxed);
    }

    /// 记一次 cosmic-text shaping（绘制路与测宽路共用）。
    #[inline]
    pub fn bump_shape_calls(&self) {
        self.shape_calls.fetch_add(1, Ordering::Relaxed);
    }

    /// 记一次字形 atlas 写入（字节）。
    #[inline]
    pub fn add_atlas_upload(&self, bytes: u64) {
        if bytes > 0 {
            self.atlas_upload_bytes.fetch_add(bytes, Ordering::Relaxed);
        }
    }

    /// 记本批派发的三类 draw 条数（`render_pass` 一次遍历命令流后批量入账）。
    #[inline]
    pub fn add_draws(&self, shape: u32, image: u32, text: u32) {
        if shape > 0 {
            self.draws_shape.fetch_add(shape, Ordering::Relaxed);
        }
        if image > 0 {
            self.draws_image.fetch_add(image, Ordering::Relaxed);
        }
        if text > 0 {
            self.draws_text.fetch_add(text, Ordering::Relaxed);
        }
    }

    /// 累加若干次字形重光栅（一次 `draw_text` 结束时批量入账，避免逐字形原子往返）。
    #[inline]
    pub fn add_glyph_new(&self, n: u32) {
        if n > 0 {
            self.glyph_new.fetch_add(n, Ordering::Relaxed);
        }
    }

    /// 取走本批全部计数并**归零**（落帧末尾调用；门关时也要调用，否则计数跨批累积）。
    pub fn take(&self) -> GpuPhaseCounts {
        GpuPhaseCounts {
            draws_shape: self.draws_shape.swap(0, Ordering::Relaxed),
            draws_image: self.draws_image.swap(0, Ordering::Relaxed),
            draws_text: self.draws_text.swap(0, Ordering::Relaxed),
            upload_bytes: self.upload_bytes.swap(0, Ordering::Relaxed),
            tex_upload_bytes: self.tex_upload_bytes.swap(0, Ordering::Relaxed),
            tex_created: self.tex_created.swap(0, Ordering::Relaxed),
            glyph_new: self.glyph_new.swap(0, Ordering::Relaxed),
            atlas_upload_bytes: self.atlas_upload_bytes.swap(0, Ordering::Relaxed),
            shape_calls: self.shape_calls.swap(0, Ordering::Relaxed),
        }
    }

    /// 不等取读数、直接归零（`clear()` 语义：上一批的登记作废，本帧从零开始）。
    ///
    /// 两组循环而非一个数组：计数有 `u32`（次数）与 `u64`（字节量）两种原子宽度，
    /// 混列同一 `iter` 会类型不符。新增字段时**必须同时补进对应那组**，
    /// 否则该字段会跨批累积（`take_returns_batch_and_zeroes_accumulator` 只覆盖 `take`）。
    pub fn reset(&self) {
        for c in [
            &self.draws_shape,
            &self.draws_image,
            &self.draws_text,
            &self.tex_created,
            &self.glyph_new,
            &self.shape_calls,
        ] {
            c.store(0, Ordering::Relaxed);
        }
        for c in [&self.upload_bytes, &self.tex_upload_bytes, &self.atlas_upload_bytes] {
            c.store(0, Ordering::Relaxed);
        }
    }
}

/// 一批落帧的分相读数快照（[`GpuBatchPerf::take`] 的产物；纯数据，便于单测与格式化）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GpuPhaseCounts {
    /// 图元 draw 数。
    pub draws_shape: u32,
    /// 图像 draw 数。
    pub draws_image: u32,
    /// 文字 draw 数（逐字形）。
    pub draws_text: u32,
    /// buffer 上传字节合计。
    pub upload_bytes: u64,
    /// 纹理上传字节合计。
    pub tex_upload_bytes: u64,
    /// 新建图像纹理次数。
    pub tex_created: u32,
    /// 字形重光栅次数。
    pub glyph_new: u32,
    /// 字形 atlas 写入字节合计。
    pub atlas_upload_bytes: u64,
    /// cosmic-text shaping 次数。
    pub shape_calls: u32,
}

impl GpuPhaseCounts {
    /// 本批 draw 总数（三类之和，G1 合批的验收分子/分母）。
    pub fn draws(&self) -> u32 {
        self.draws_shape + self.draws_image + self.draws_text
    }

    /// 每个 draw 摊到的 CPU 微秒（`(encode+submit)/draws`；无 draw 时返回 0，不除零）。
    ///
    /// 这是 G0 验收句「能算出每个字形/图元摊到多少微秒」的直接读数，脚本无需自己算。
    pub fn us_per_draw(&self, encode_us: u128, submit_us: u128) -> u128 {
        let d = self.draws() as u128;
        if d == 0 {
            0
        } else {
            (encode_us + submit_us) / d
        }
    }

    /// 拼 `gpu.raster` 行的附加指标段。
    ///
    /// `pass_count` / `msaa` 由调用方（`render_pass`）给出：前者是本次提交里的 render pass 数
    /// （当前恒 2 = msaa 光栅 + 合成，G3 要把它压到不随 overlay 翻倍），后者是 msaa 采样数。
    /// `composite_scissor` = 合成趟是否被收窄到本批脏区并集（`HYGUI_GPU_COMPOSITE_SCISSOR`
    /// 生效的直接读数；本帧首趟必然为 `false`——那趟要 `Clear` 铺底、只能整幅铺）。
    pub fn extra(&self, encode_us: u128, submit_us: u128, pass_count: u32, msaa: u32, composite_scissor: bool, window_id: u64) -> String {
        format!(
            "encode_us={encode_us},submit_us={submit_us},us_per_draw={},draws={},draws_shape={},draws_image={},draws_text={},glyph_new={},shape_calls={},upload_bytes={},tex_upload_bytes={},atlas_upload_bytes={},tex_created={},pass_count={pass_count},msaa={msaa},cs={},win={window_id}",
            self.us_per_draw(encode_us, submit_us),
            self.draws(),
            self.draws_shape,
            self.draws_image,
            self.draws_text,
            self.glyph_new,
            self.shape_calls,
            self.upload_bytes,
            self.tex_upload_bytes,
            self.atlas_upload_bytes,
            self.tex_created,
            composite_scissor as u8,
        )
    }
}

// ==================== 常驻单测（无需 GPU，Windows/Linux 直接跑） ====================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slice_bytes_counts_element_stride() {
        // 上传字节口径 = 元素数 × 布局尺寸（与 bytemuck::cast_slice(...).len() 恒等）。
        let verts: [[f32; 2]; 3] = [[0.0; 2]; 3];
        assert_eq!(slice_bytes(&verts), 3 * 8);
        let idx: Vec<u32> = vec![0, 1, 2, 3];
        assert_eq!(slice_bytes(&idx), 16);
        // 空批次不得虚报字节（`Vec` 头是 24B，走 size_of_val(&Vec) 会错报，故只接受切片）。
        assert_eq!(slice_bytes(&Vec::<u8>::new()), 0);
    }

    #[test]
    fn take_returns_batch_and_zeroes_accumulator() {
        // 逐字段验证「take 即归零」：这是「读数恒表本批」的唯一保障，漏一个字段就会串批。
        let p = GpuBatchPerf::default();
        p.add_upload(100);
        p.add_upload(50);
        p.add_tex_upload(4096);
        p.bump_tex_created();
        p.bump_shape_calls();
        p.bump_shape_calls();
        p.add_atlas_upload(512);
        p.add_draws(8, 2, 3);
        p.add_glyph_new(7);
        let first = p.take();
        assert_eq!(first.draws(), 13);
        assert_eq!(first.draws_text, 3);
        assert_eq!(first.upload_bytes, 150);
        assert_eq!(first.tex_upload_bytes, 4096);
        assert_eq!(first.atlas_upload_bytes, 512);
        assert_eq!(first.tex_created, 1);
        assert_eq!(first.shape_calls, 2);
        assert_eq!(first.glyph_new, 7);
        // 第二次取必须是全零：否则第二批的行会把第一批的字形/上传算进本帧。
        assert_eq!(p.take(), GpuPhaseCounts::default());
    }

    #[test]
    fn zero_delta_adds_are_dropped() {
        // `bytes == 0` / `n == 0` 不进原子加法（省下无意义往返），不得改变读数。
        let p = GpuBatchPerf::default();
        p.add_upload(0);
        p.add_tex_upload(0);
        p.add_atlas_upload(0);
        p.add_glyph_new(0);
        assert_eq!(p.take(), GpuPhaseCounts::default());
    }

    #[test]
    fn reset_discards_pending_counts() {
        // `clear()` 走 reset：上一批未落帧的登记作废，不得漏进新帧的读数。
        // 逐字段给值（含 u32 与 u64 两组原子）——曾因把两种宽度混进同一数组而漏清。
        let p = GpuBatchPerf::default();
        p.add_upload(999);
        p.add_tex_upload(888);
        p.add_atlas_upload(777);
        p.add_draws(1, 2, 3);
        p.bump_tex_created();
        p.bump_shape_calls();
        p.add_glyph_new(4);
        p.reset();
        assert_eq!(p.take(), GpuPhaseCounts::default());
    }

    #[test]
    fn draws_sum_three_cmd_kinds() {
        let c = GpuPhaseCounts { draws_shape: 173, draws_image: 2, draws_text: 431, ..Default::default() };
        assert_eq!(c.draws(), 606);
    }

    #[test]
    fn us_per_draw_avoids_divide_by_zero() {
        let c = GpuPhaseCounts { draws_shape: 4, ..Default::default() };
        assert_eq!(c.us_per_draw(120, 40), 40);
        // 空批次（无命令仍会提交两条 pass）不能 panic，也不得把总时长当成单 draw 成本。
        assert_eq!(GpuPhaseCounts::default().us_per_draw(120, 40), 0);
    }

    #[test]
    fn extra_line_has_no_pipe_and_all_fields() {
        // 单行格式的生命线：字段里绝不能出现 `|`，否则 `perf|node|us|extra` 三段切分错位。
        let c = GpuPhaseCounts { draws_shape: 8, draws_image: 2, draws_text: 2, glyph_new: 7, shape_calls: 3, upload_bytes: 48213, tex_upload_bytes: 9216, atlas_upload_bytes: 1024, tex_created: 1, ..Default::default() };
        let s = c.extra(320, 45, 2, 4, true, 17);
        assert!(!s.contains('|'), "附加指标段含竖线: {s}");
        for key in [
            "encode_us=320",
            "submit_us=45",
            "us_per_draw=30",
            "draws=12",
            "draws_shape=8",
            "draws_image=2",
            "draws_text=2",
            "glyph_new=7",
            "shape_calls=3",
            "upload_bytes=48213",
            "tex_upload_bytes=9216",
            "atlas_upload_bytes=1024",
            "tex_created=1",
            "pass_count=2",
            "msaa=4",
            "cs=1",
            "win=17",
        ] {
            assert!(s.contains(key), "缺字段 {key}: {s}");
        }
        // 恰好 16 个逗号 = 17 个字段（多写/漏写字段会立刻改变逗号数，脚本按位取字段时会错乱）。
        assert_eq!(s.matches(',').count(), 16, "{s}");
        // 合成趟 scissor 收窄必须能读出两档（本帧首趟恒 0，见 `cs` 字段注释）。
        assert!(c.extra(320, 45, 2, 4, false, 17).contains("cs=0"));
    }

    #[test]
    fn perf_gate_off_yields_zero_times() {
        // 门关时不得触碰时钟：起点 None ⇒ 耗时恒 0（热路径零开销的断言点）。
        let on = perf_enabled();
        let t = perf_now(false);
        assert_eq!(perf_us(&t), 0);
        // 门开时同一秒表必须能量出非负耗时（不假设 `on`，两种档位下都不得 panic）。
        let t2 = perf_now(on);
        assert!(perf_us(&t2) < 1_000_000);
    }
}
