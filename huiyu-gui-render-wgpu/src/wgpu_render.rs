//! [`WgpuRender`] —— wgpu GPU 光栅化后端（与 tiny-skia 完全隔离）。
//!
//! `WgpuRender` 持共享 [`GpuContext`]（device/queue/格式），在其上建**离屏 MSAA 纹理**
//! （`SAMPLE_COUNT=4`）+ resolve 纹理。图元经 lyon 三角剖分后累积进顶点/索引/uniform 缓冲，
//! [`Render::flush_shapes`] 时在一个 render pass 内（`LoadOp::Clear` 铺主题底色）用单条 WGSL
//! 管线批量绘制**纯色 / 线性渐变**填充与**实线描边**的矢量图元（矩形/圆角矩形/圆/椭圆/椭圆内接/
//! 三角/多边形/折线/线/弧/扇形）；图像走**另一条纹理采样管线**（`Shape::Image`/`draw_image`），
//! 与图元同处一条按提交顺序混排的延迟流以保 z-order。裁剪走 GPU `set_scissor_rect`（裁剪栈求交）。
//!  文字走 CPU shaping→swash 灰度光栅→R8 atlas→纹理采样四边形。
//!
//! **GPU 直出 + 持久 framebuffer**：图元先渲进瞬态 msaa→resolve，再由合成管线（Nearest
//! 1:1 src-over）绘进**单采样持久 framebuffer**（真源画布）。`save/restore_background`、
//! `blit_scroll`/`resize_preserving`/`clear_rect` 等 CPU 帧缓冲语义均退化为对 framebuffer 的
//! `copy_texture_to_texture`；脏区由各 emit/queue_image/draw_text 的 scissor 登记，`take_present_damage`
//! 归一为 `Some(空)/None/Some(rects)`，交 core `GpuPresent` 做跳过 / 全幅 / 局部 blit。
//!
//! 语义对齐 tiny-skia（见 `render/tiny_skia_render.rs::paint_for` / `linear_endpoints`）：
//! - 渐变端点按**原始包围盒**沿 `dir` 过中心求得（与裁剪/填充范围无关）；色标缺省按均匀分布。
//! - 颜色以**预乘 alpha**、`ONE/ONE_MINUS_SRC_ALPHA` over 混合。
//! - 填充规则按图元 `even_odd` 选 EvenOdd / NonZero（缺省环绕，对齐 tiny-skia）；描边一律实线
//!   （lyon 1.0 与 tiny-skia 均忽略 `line_style` 虚线）。
//!
//! 增量渲染/脏区提交走 framebuffer 复用 + `take_present_damage`（已接通 core `render_dirty_window`
//! 增量分支）；`punch_transparent` 以 `Zero/Zero` 混合管线把区域擦为全透明（供 Scene3D `below` 打洞）；
//! `window_id`/`set_window_id` 建窗时置真实 id（采集/合成同源，多窗口互不串扰）。
//!
//! Web(wasm32) 已接入：`create_gpu_window_parts_wasm` 异步建 device + 由 `<canvas>` 建
//! WebGPU Surface，走同一 `GpuPresent` 直出；web 默认已由 tiny-skia 切至本后端（与桌面默认
//! 仍 tiny-skia 相反）。本后端与 tiny-skia 互斥：开 `wgpu` 时依赖图内无 CPU 光栅。

/// `image_entry` 的参数包，避免长参数列表。
/// `write_glyph` 的参数包，避免长参数列表。
pub struct WriteGlyphArgs<'a> {
    pub queue: &'a wgpu::Queue,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub data: &'a [u8],
    pub bpr: u32,
}

struct ImageEntryArgs<'a> {
    key: Option<ImageKey>,
    src: Option<&'a Arc<Vec<u8>>>,
    data: &'a [u8],
    width: u32,
    height: u32,
    premul: bool,
    alpha: u8,
}

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use huiyu_gui_graphics::attr::DrawAttr;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::{DamageRect, Render};
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::transform::Affine;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{FontStyle, FontWeight};
use huiyu_gui_ui::style::gradient::Gradient;

use lyon::path::Path;
use lyon::tessellation::{
    BuffersBuilder, FillOptions, FillRule, FillTessellator, FillVertex, StrokeOptions,
    StrokeTessellator, StrokeVertex, VertexBuffers,
};

// 文字：cosmic-text 负责 CPU shaping + SwashCache 字形灰度光栅（经其 re-export 拿
// SwashImage/CacheKey/SubpixelBin/SwashContent，无需直接依赖 swash）；load_msyh_font 内嵌中文字体。
use cosmic_text::{
    Attrs, Buffer, CacheKey, CacheKeyFlags, Fallback, Family, FontSystem, Metrics, PlatformFallback,
    Shaping, Style, SubpixelBin, SwashCache, SwashContent, Weight,
};
use huiyu_gui_common::util::font_util::{
    fallback_font_families, family_chain, load_fallback_font_data, load_msyh_font,
    load_registered_font_data,
};
use unicode_script::Script as UnicodeScript;

use crate::gpu_context::GpuContext;
use crate::gpu_perf::{self, GpuBatchPerf};
use crate::pipeline::{self, DrawUniform, TextVertex, TextureVertex, MAX_STOPS};

/// 一条已剖分绘制命令：索引区间 + uniform 槽 + scissor（物理像素）。
struct DrawCmd {
    first_index: u32,
    index_count: u32,
    slot: u32,
    /// 物理像素裁剪框 (x, y, w, h)；已在累积时与整幅求交、裁到 >=0。
    scissor: (u32, u32, u32, u32),
}

/// 一条图像绘制命令：图像索引区间 + 纹理绑定项 + scissor（物理像素）。
struct ImageCmd {
    first_index: u32,
    index_count: u32,
    entry: Arc<ImageEntry>,
    scissor: (u32, u32, u32, u32),
}

/// 一条文字绘制命令：文字索引区间 + scissor（物理像素）。绑定项（atlas 纹理 + 采样器）为
/// 全帧静态（`WgpuRender::atlas.bind_group`），颜色走逐顶点预乘（存于 [`TextVertex`]）。
struct TextCmd {
    first_index: u32,
    index_count: u32,
    scissor: (u32, u32, u32, u32),
}

/// 流内一项：图元（shape 管线）、图像（纹理管线）或文字（atlas 采样管线），按提交顺序
/// 混排以保 z-order（对齐 tiny-skia：`draw_image`/文字走同一延迟图层，否则会被后续 flush 覆盖）。
enum StreamCmd {
    Shape(DrawCmd),
    Image(ImageCmd),
    Text(TextCmd),
}

fn equal_draw_state(a: &DrawUniform, b: &DrawUniform) -> bool {
    if a.num_stops == 0 && b.num_stops == 0 {
        a.resolution == b.resolution && a.color == b.color
    } else { bytemuck::bytes_of(a) == bytemuck::bytes_of(b) }
}

/// 只合并相邻且状态相同的连续索引；跨类型、裁剪或纹理边界保持原顺序。
fn coalesce_commands(cmds: &mut Vec<StreamCmd>, uniforms: &[DrawUniform]) {
    let mut merged: Vec<StreamCmd> = Vec::with_capacity(cmds.len());
    for cmd in cmds.drain(..) {
        let joined = match (merged.last_mut(), &cmd) {
            (Some(StreamCmd::Text(a)), StreamCmd::Text(b)) if a.scissor == b.scissor && a.first_index + a.index_count == b.first_index => { a.index_count += b.index_count; true }
            (Some(StreamCmd::Image(a)), StreamCmd::Image(b)) if a.scissor == b.scissor && Arc::ptr_eq(&a.entry, &b.entry) && a.first_index + a.index_count == b.first_index => { a.index_count += b.index_count; true }
            (Some(StreamCmd::Shape(a)), StreamCmd::Shape(b)) if a.scissor == b.scissor && a.first_index + a.index_count == b.first_index
                && equal_draw_state(&uniforms[a.slot as usize], &uniforms[b.slot as usize]) => { a.index_count += b.index_count; true }
            _ => false,
        };
        if !joined { merged.push(cmd); }
    }
    *cmds = merged;
}

/// 一张已上传纹理的图像：持纹理 + view（保活）+ 其 bind group + 纹理尺寸。
///
/// 尺寸随条目一起存，是为了让 [`recycled`](WgpuRender::recycled) 复用池能按「同尺寸」匹配：
/// 命中后只需 `write_texture` 原地覆盖像素，纹理对象与它的 bind group 都不必重建（bind group
/// 绑的是视图、视图绑的是纹理），于是流式帧不再每帧 `create_texture`（见 M101·G5）。
struct ImageEntry {
    texture: wgpu::Texture,
    _view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    width: u32,
    height: u32,
}

/// 纹理缓存键：源像素 `Arc` 指针 + 尺寸 + 是否已预乘（静态/缓存位图按此跨帧复用）。
///
/// 末位是 `alpha` 的 opacity 系数：上传时它已折算进预乘像素，同一张图在不同透明度下
/// 是两张不同的纹理，不入键会互相污染（255 时与改造前同一路径）。
///
/// ⚠ **单靠本键不足以保证正确性**：地址会在源帧释放后被分配器复用（摄像头/视频每帧
/// 一个新 `Arc`，复用是常态而非边角），命中必须同时过 [`CachedImage::src`] 的判活闸，
/// 否则会画出历史帧（结论与负对照实测见 `roadmap/RoadmapFinished.md` 的 M104·S1 章）。
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct ImageKey(usize, u32, u32, bool, u8);

/// 一条纹理缓存项：纹理 + **源像素的弱引用** + 该纹理的字节占用。
///
/// 弱引用就是「陈旧命中」的判据，正确性论证两条：
/// - 只要 `src` 仍存活（`strong_count() > 0`），那块堆地址就不可能被别的对象占用，
///   于是「同地址」必然推出「同一个图」，缓存的纹理即当前像素；
/// - 源一旦释放，条目立即作废（查找时剔除、flush 末尾批量回收）——流式帧每帧一个新
///   `Arc`，因此永远追不上上一帧的键，预览不会再卡在历史帧上。
///
/// 本处只持 `Weak`，**不延长源帧生命周期**：采集/解码线程丢掉帧就能真释放，不会因缓存
/// 而滞留一块 4K 像素。附带效应是源 `Arc` 的 `get_mut`/`try_unwrap` 会因 weak_count>0 失败，
/// 与「缓存期间像素不可变」的前提互相加固（全仓无此类就地改写）。
///
/// **两段防线的主次关系容易读反**，这里按负对照实测的结论定准：键里的地址取自
/// [`Arc::as_ptr`]，它指向 **`ArcInner` 的数据槽**；而 std 的规则是 strong 归零后只要还有
/// `Weak` 存活，`ArcInner` 就不释放。⇒ 缓存持有 `Weak` 这件事本身已经让「同地址出现新对象」
/// 在结构上不可能，**这一条就足以保证正确性**；下面的 `strong_count() > 0` 判活与 flush
/// 回收是第二道防线（防未来有人改成不持弱引用的键方案）兼作显存卫生。
/// 三层负对照实测：只关判活闸 → 测试仍过；再关 flush 回收 → 仅条目数断言失败；把 `Weak`
/// 换成空 `Weak`（等价改造前不钉住 `ArcInner`）→ 内容断言立刻复现「画历史帧」。
struct CachedImage {
    entry: Arc<ImageEntry>,
    src: std::sync::Weak<Vec<u8>>,
    /// 该纹理占用字节（上传缓冲按行 256 对齐后的尺寸），供 [`IMAGE_CACHE_BYTES_CAP`] 记账。
    bytes: usize,
}

/// [`image_cache`](WgpuRender::image_cache) 的显存上限。
///
/// 为什么要设上限：判活改造后流式帧每帧都会留下一条自己的键（不再挤占同一槽位），
/// 若不回收就是「只涨不落」的显存——实测 4K 单条 ~33MB。满员时先回收已死的条目，
/// 仍放不下就**让本张纹理不入表**（随本帧命令流结束释放）：宁可掉命中率，也不无界占显存，
/// 更不挤掉仍在使用的静态图纹理（后者会让图标多的页面每帧重传，是更坏的交易）。
const IMAGE_CACHE_BYTES_CAP: usize = 192 * 1024 * 1024;

/// 一张 RGBA8 纹理上传后的字节数（行按 256 对齐，与 [`WgpuRender::create_image_texture`] 同式）。
fn texture_bytes(width: u32, height: u32) -> usize {
    (width * 4).next_multiple_of(256) as usize * height as usize
}

/// 单帧脏矩形上限（与 tiny-skia / vello-cpu 同值）：达上限后不再降级全量，
/// 而是并入并集面积增量最小的已有矩形。
const MAX_DAMAGE_RECTS: usize = 128;

/// 把 `rect` 并入脏矩形列表：被包含则丢弃；相交/共边相邻则合并并移除被并项，
/// 重复至稳定；达上限时并入面积增量最小的已有矩形。
fn push_damage_rect(d: &mut Vec<(i32, i32, i32, i32)>, mut rect: (i32, i32, i32, i32)) {
    let area = |r: (i32, i32, i32, i32)| r.2 as i64 * r.3 as i64;
    let union = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        let x0 = a.0.min(b.0);
        let y0 = a.1.min(b.1);
        let x1 = (a.0 + a.2).max(b.0 + b.2);
        let y1 = (a.1 + a.3).max(b.1 + b.3);
        (x0, y0, x1 - x0, y1 - y0)
    };
    let contains = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        b.0 >= a.0 && b.1 >= a.1 && b.0 + b.2 <= a.0 + a.2 && b.1 + b.3 <= a.1 + a.3
    };
    let mergeable = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        let ax1 = a.0 + a.2;
        let ay1 = a.1 + a.3;
        let bx1 = b.0 + b.2;
        let by1 = b.1 + b.3;
        let x_overlap = a.0 < bx1 && b.0 < ax1;
        let y_overlap = a.1 < by1 && b.1 < ay1;
        let x_touch = a.0 <= bx1 && b.0 <= ax1;
        let y_touch = a.1 <= by1 && b.1 <= ay1;
        (x_overlap && y_touch) || (y_overlap && x_touch)
    };
    loop {
        let mut merged = false;
        let mut i = 0;
        while i < d.len() {
            let a = d[i];
            if contains(a, rect) {
                return;
            }
            if mergeable(a, rect) {
                rect = union(a, rect);
                d.swap_remove(i);
                merged = true;
                break;
            }
            i += 1;
        }
        if !merged {
            break;
        }
    }
    if d.len() < MAX_DAMAGE_RECTS {
        d.push(rect);
        return;
    }
    let mut best = 0usize;
    let mut best_growth = i64::MAX;
    let mut best_rect = rect;
    for (i, &a) in d.iter().enumerate() {
        let u = union(a, rect);
        let growth = area(u) - area(a);
        if growth < best_growth {
            best_growth = growth;
            best = i;
            best_rect = u;
        }
    }
    d[best] = best_rect;
}

/// [`recycled`](WgpuRender::recycled) 空闲纹理池的**条数**上限。
///
/// 与字节上限双轨：只有字节上限时，几十张小图标各占几 KB 也能堆出上百个 GPU 对象（每个都有
/// 固定开销与提交期追踪成本）；条数上限把它压回「几路同尺寸流 + 一点余量」的量级。
const RECYCLE_MAX_ENTRIES: usize = 8;

/// [`recycled`](WgpuRender::recycled) 空闲纹理池的**字节**上限。
///
/// 池是「为省一次 `create_texture` 而刻意扣着的显存」，不是缓存——同尺寸帧来了就地覆盖，没来
/// 就是纯占用。4K 单条 ~33MB，96MB 够 2-3 路 4K 轮换或几十张常用图标尺寸，且明显小于
/// [`IMAGE_CACHE_BYTES_CAP`]（池只是缓存的后备，不该比缓存本身大）。超限从队尾丢弃真释放。
const RECYCLE_BYTES_CAP: usize = 96 * 1024 * 1024;

/// 字形在 atlas 中的落位 + 渲染期定位所需的元数据。
/// `x/y/w/h` 为 atlas 内的像素矩形；`left/top` 为 swash 的 side-bearing 偏移（相对 pen，
/// 位图左上角 = pen + (left, -top)），逐帧定位纹理四边形用。
#[derive(Clone, Copy)]
struct GlyphInfo {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    left: i32,
    top: i32,
}

/// 字形四角四周留的空格（物理像素），防相邻字形在采样时渗色（atlas 采样器为 Nearest，
/// 仅作保险）。
const ATLAS_PAD: u32 = 1;

/// 字形灰度 atlas：单张 `R8Unorm` 纹理，按行（shelf）打包新字形覆盖度；命中即复用不重栅。
/// 固定尺寸 [`ATLAS_SIZE`]²：桌面验证路径下字形集有界，溢出（极罕见）时跳过该字形（不出垃圾）。
const ATLAS_SIZE: u32 = 2048;

/// R8 字形 atlas 纹理 + 其视图/采样器/bind group，及行打包游标。
struct Atlas {
    texture: wgpu::Texture,
    _view: wgpu::TextureView,
    _sampler: wgpu::Sampler,
    bind_group: wgpu::BindGroup,
    width: u32,
    height: u32,
    cur_x: u32,
    cur_y: u32,
    row_h: u32,
}

impl Atlas {
    /// 建 `ATLAS_SIZE²` 的 R8 纹理 + Nearest/ClampToEdge 采样器 + 静态 bind group。
    fn new(device: &wgpu::Device, text_bgl: &wgpu::BindGroupLayout, width: u32, height: u32) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("huiyu-wgpu-glyph-atlas"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("huiyu-wgpu-glyph-atlas-sampler"),
            // 覆盖度已在 swash 光栅期算好（灰度 AA），Nearest 取最近覆盖 texel、不糊化、不渗格。
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("huiyu-wgpu-glyph-atlas-bg"),
            layout: text_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });
        Self { texture, _view: view, _sampler: sampler, bind_group, width, height, cur_x: 0, cur_y: 0, row_h: 0 }
    }

    /// 行打包：为 `w×h` 字形（含两侧 [`ATLAS_PAD`] 空格）在本帧 atlas 找一个落位；放不下返回 None。
    fn allocate(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        let cw = w + 2 * ATLAS_PAD;
        let ch = h + 2 * ATLAS_PAD;
        if self.cur_x + cw > self.width {
            self.cur_x = 0;
            self.cur_y += self.row_h;
            self.row_h = 0;
        }
        if self.cur_y + ch > self.height {
            return None;
        }
        let x = self.cur_x + ATLAS_PAD;
        let y = self.cur_y + ATLAS_PAD;
        self.cur_x += cw;
        self.row_h = self.row_h.max(ch);
        Some((x, y))
    }

    /// 上传一帧覆盖度到 atlas 的 `(x,y)` 子矩形（`data` 行按 `bpr` 对齐，R8 单通道）。
    fn write_glyph(&self, args: WriteGlyphArgs<'_>) {
    let WriteGlyphArgs { queue, x, y, w, h, data, bpr } = args;
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x, y, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bpr),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
    }
}

/// 可增长的持久 GPU 顶点/索引/Uniform 缓冲：每帧 `write_buffer` 覆盖，装不下时才重建。
///
/// 原先是每帧 `create_buffer_init` 新建 vbo/ibo/ubo/img_*/text_*，再随旧 `wgpu::Buffer` 析构释放：
/// wasm 上每次都要向 GPU 进程申请/归还显存，并制造一批 JS 侧 `GPUBuffer` 对象。拖动这类逐帧
/// 重绘的场景里这是纯浪费，也是偶发 GC/驱动抖动的来源。改为按容量翻倍复用后，稳态下每帧
/// 只剩一次 `queue.write_buffer` 的数据拷贝。
struct PersistentBuffer {
    buffer: wgpu::Buffer,
    /// 当前字节容量（恒 ≥ 4：wgpu 禁止 0 尺寸缓冲）。
    capacity: u64,
    /// 建缓冲时的用途位（`COPY_DST` 由本结构统一补上，不随用途字段保存）。
    usage: wgpu::BufferUsages,
}

impl PersistentBuffer {
    /// 初始容量取 4KB：容纳常见控件页的顶点/索引绰绰有余，避免首帧就扩容。
    const INITIAL_CAPACITY: u64 = 4096;

    fn new(device: &wgpu::Device, label: &str, usage: wgpu::BufferUsages) -> Self {
        let capacity = Self::INITIAL_CAPACITY;
        Self {
            buffer: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: capacity,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            capacity,
            usage,
        }
    }

    /// 上传本帧数据，返回是否因扩容而换了底层 `buffer`（绑定了它的 bind group 需随之重建）。
    fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        label: &str,
        data: &[u8],
    ) -> bool {
        let need = (data.len() as u64).max(4);
        let mut recreated = false;
        if need > self.capacity {
            // 翻倍扩容：拖动时顶点量会在首帧后基本稳定，之后不再触发重建。
            let capacity = need.next_power_of_two().max(self.capacity * 2);
            self.buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: capacity,
                usage: self.usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.capacity = capacity;
            recreated = true;
        }
        if data.is_empty() {
            return recreated;
        }
        // `write_buffer` 要求长度按 COPY_BUFFER_ALIGNMENT(4) 对齐：顶点/索引/Uniform 本就都是
        // 4 字节的整数倍，这里的补齐只为异常输入（如按半字节打包的自定义数据）兜底。
        let aligned;
        let bytes = if data.len().is_multiple_of(4) {
            data
        } else {
            let mut v = data.to_vec();
            v.resize((data.len() + 3) & !3, 0);
            aligned = v;
            aligned.as_slice()
        };
        queue.write_buffer(&self.buffer, 0, bytes);
        recreated
    }
}

/// wgpu GPU 光栅后端。
/// 文本宽度缓存键：`(文本, 字号 bits, 加粗, 斜体, 字体族)`。
type TextWidthCacheKey = (String, u32, bool, bool, Option<String>);
/// 文本排版缓存键：`(文本, 字体族, 字号 bits, 字重, 样式, 最大宽, 行高)`。
type TextLayoutCacheKey = (String, String, u32, u16, String, u32, Option<u32>);
/// 文本排版缓存值：字形条目 `(CacheKey, x, y)` 列表。
type TextLayoutCacheValue = Arc<Vec<(CacheKey, i32, i32)>>;
/// 一条滚动 blit 压制记录：`(命令流前沿, 源区, 目标区)`，均为物理像素 `(x,y,w,h)`。
type ScrollSuppressEntry = (usize, (i32, i32, i32, i32), (i32, i32, i32, i32));

/// 两个物理像素矩形是否相交（贴边相切不算相交）。
fn scroll_rects_intersect(
    a: (i32, i32, i32, i32),
    b: (i32, i32, i32, i32),
) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// 判断一条命令是否应被滚动帧压制：序号在 blit 前沿之前，且
/// - 图元/图像命令按二维 scissor 与 blit 源/目标区相交判定；
/// - 文本命令按精确物理行区间判定纵向相交（水平方向保守放行，与 tiny-skia 同口径，
///   避免静态文字反复 source-over 抗锯齿字形而逐帧变粗）。
fn scroll_cmd_suppressed(table: &[ScrollSuppressEntry], index: usize, cmd: &StreamCmd) -> bool {
    let sc = match cmd {
        StreamCmd::Shape(d) => d.scissor,
        StreamCmd::Image(d) => d.scissor,
        StreamCmd::Text(d) => d.scissor,
    };
    let is_text = matches!(cmd, StreamCmd::Text(_));
    table.iter().any(|&(frontier, src, dst)| {
        if index >= frontier {
            return false;
        }
        if !is_text {
            let b = (sc.0 as i32, sc.1 as i32, sc.2 as i32, sc.3 as i32);
            return scroll_rects_intersect(b, src) || scroll_rects_intersect(b, dst);
        }
        let lo = sc.1 as i32;
        let hi = (sc.1 + sc.3) as i32;
        let span_hits = |(_, ry, _, rh): (i32, i32, i32, i32)| lo < ry.saturating_add(rh) && ry < hi;
        span_hits(src) || span_hits(dst)
    })
}
pub struct WgpuRender {
    ctx: GpuContext,
    width: u32,
    height: u32,
    scale_factor: f32,
    clear_rgba: [u8; 4],
    window_id: u64,

    // —— GPU 资源 ——
    sample_count: u32,
    msaa_texture: wgpu::Texture,
    msaa_view: wgpu::TextureView,
    resolve_texture: wgpu::Texture,
    resolve_view: wgpu::TextureView,
    bgl: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    /// 打洞管线：Zero/Zero 混合把 framebuffer 指定矩形擦为全透明，供 Scene3D `below`。
    punch_pipeline: wgpu::RenderPipeline,
    image_bgl: wgpu::BindGroupLayout,
    image_pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,

    // —— 逐帧复用的绘流缓冲（见 [`PersistentBuffer`]）：稳态下每帧只 `write_buffer`，不再新建 GPUBuffer ——
    stream_vbo: PersistentBuffer,
    stream_ibo: PersistentBuffer,
    stream_ubo: PersistentBuffer,
    /// 图元 bind group（绑 `stream_ubo`，逐图元走动态 offset）；`stream_ubo` 重建时随之重建。
    stream_bind_group: Option<wgpu::BindGroup>,
    stream_img_vbo: PersistentBuffer,
    stream_img_ibo: PersistentBuffer,
    stream_text_vbo: PersistentBuffer,
    stream_text_ibo: PersistentBuffer,

    // —— ：持久单采样 framebuffer（真源画布，copy-back/脏区/present 皆作用其上）+ 合成到它的管线 ——
    /// 持久画布（真源），`copy_texture_to_texture` 全链路（save/restore/滚动/resize）与
    /// present（copy→swapchain）都以它为准；每帧由 msaa→resolve→合成分支绘入。
    framebuffer_texture: wgpu::Texture,
    framebuffer_view: wgpu::TextureView,
    /// 合成管线（count=1，采样 resolve src-over 绘入 framebuffer）+ 全幅 quad 缓冲。
    composite_pipeline: wgpu::RenderPipeline,
    composite_vbo: wgpu::Buffer,
    composite_ibo: wgpu::Buffer,
    /// 合成绑定（Nearest 采样器 + resolve 视图）；resolve 随 `recreate_targets` 重建，故为 `Option`。
    composite_bind_group: Option<wgpu::BindGroup>,
    /// Nearest/ClampToEdge 采样器：合成 1:1 拷贝 resolve（同尺寸、免重采样糊化）。
    copy_sampler: wgpu::Sampler,
    /// `save_background` 的背景快照纹理（与 framebuffer 同尺寸，copy 源/目标）。
    background_slots: Vec<((u32, u32, u32, u32), wgpu::Texture)>,
    /// 滚动 blit 的中转纹理（同尺寸；同源/目标重叠时的两趟 copy 跳板）。
    scratch_texture: Option<wgpu::Texture>,

    // —— 文字：atlas 采样管线 + R8 字形图集 + CPU shaping/光栅 ——
    text_bgl: wgpu::BindGroupLayout,
    text_pipeline: wgpu::RenderPipeline,
    atlas: Atlas,
    /// cosmic-text 字体系统（CPU shaping + 字面探测）；`Mutex` 保 `Render: Send + Sync`（对齐 tiny-skia）。
    font_system: Mutex<FontSystem>,
    /// swash 字形光栅缓存（`get_image_uncached` 需 `&mut`，与 shaping 的 `font_system` 分锁避免借用冲突）。
    swash_cache: Mutex<SwashCache>,
    /// 当前字体库**实际存在**的倾斜样式集合；缺失时 [`WgpuRender::style_attrs`] 退化为合成斜体（避 panic）。
    slant_styles: Vec<Style>,
    /// 自定义字体注册名（全小写）→ 库内真实族名（`font_util::register_font` 登记）。
    /// [`WgpuRender::family_for`] 先查本表换成真实族名。
    font_aliases: HashMap<String, String>,
    /// 字形 atlas 落位缓存：`CacheKey`（bin 归零，位置无关）→ 落位 + side-bearing。命中即复用、不重栅。
    glyph_cache: HashMap<CacheKey, GlyphInfo>,
    /// 本帧文字顶点/索引（NDC pos + atlas uv + 预乘色），与图元/图像顶点分开（三管线布局不同）。
    text_vertices: Vec<TextVertex>,
    text_indices: Vec<u32>,
    /// 文本宽度测量缓存（与光栅解耦，纯 CPU shaping）：`(文本, 字号 bits, 加粗, 斜体, 字体族)` → 逻辑宽。
    text_width_cache: Mutex<HashMap<TextWidthCacheKey, f32>>,
    text_layout_cache: HashMap<TextLayoutCacheKey, TextLayoutCacheValue>,
    /// 命令合并（**已固化恒开**，原 `HYGUI_GPU_BATCH` 环境变量旋钮删除；单测直接改字段做 A/B）。
    batch_enabled: bool,
    /// 文本布局缓存（**已固化恒开**，原 `HYGUI_GPU_TEXT_CACHE` 环境变量旋钮删除；单测直接改字段做 A/B）。
    layout_cache_enabled: bool,

    // —— 本帧累积的绘制数据 ——
    vertices: Vec<[f32; 2]>,
    indices: Vec<u32>,
    uniforms: Vec<DrawUniform>,
    /// Uniform 上传暂存（按 `uniform_stride` 打包的字节），跨帧复用容量。
    /// 原先每帧对每个图元都 `vec![0u8; stride]` 再 `collect`，拖动时一帧几十上百个图元就是
    /// 同等数量的堆分配；改为就地写入同一块 Vec。
    uniform_bytes: Vec<u8>,
    cmds: Vec<StreamCmd>,
    batch_bounds: Option<(u32, u32, u32, u32)>,
    /// 图像顶点（NDC pos + uv）与索引，与图元顶点分开（两管线顶点布局不同）。
    image_vertices: Vec<TextureVertex>,
    image_indices: Vec<u32>,
    /// 跨帧纹理缓存（按 [`ImageKey`] 复用静态/缓存位图）。命中额外过 [`CachedImage::src`] 判活闸。
    image_cache: HashMap<ImageKey, CachedImage>,
    /// [`image_cache`] 已占用的纹理字节数，与 [`IMAGE_CACHE_BYTES_CAP`] 比较决定是否回收/拒缓存。
    image_cache_bytes: usize,
    /// 本帧瞬态图像（`draw_image(&[u8])` 动态内容：不缓存、逐帧上传，flush 后释放）。
    transient_images: Vec<Arc<ImageEntry>>,
    /// **空闲纹理复用池**（M101·G5 / M105·P0 同批落地）：源像素已释放的缓存条目与 flush 后的
    /// 瞬态纹理进这里，下一张同尺寸图像直接 `write_texture` 原地覆盖，不再 `create_texture`。
    ///
    /// 为什么必须「按尺寸精确匹配 + 只此一份所有权」：两块 GPU 纹理若同时被两张仍在使用的图像
    /// 绑定，后写的像素会把前一张盖掉（画 A 出 B）。故入池前提是 `Arc::strong_count == 1`
    /// （见 [`WgpuRender::recycle_texture`]）——除池之外无人引用它，自然也没有任何缓存条目/命令还能
    /// 看到它；取用是 `remove`（弹出即失去池所有权），同一块纹理不会同时属于两个条目。
    recycled: Vec<Arc<ImageEntry>>,
    /// [`recycled`](Self::recycled) 合计占用字节，与 [`RECYCLE_BYTES_CAP`] 比较决定是否从队尾丢弃。
    recycled_bytes: usize,
    /// 非零拷贝上传路径的行对齐暂存（跨帧复用容量；对齐 [`PersistentBuffer`] 的免分配思路）。
    upload_scratch: Vec<u8>,
    premultiply_pipeline: Option<wgpu::ComputePipeline>,
    premultiply_params: wgpu::Buffer,
    raw_upload_texture: Option<wgpu::Texture>,
    /// 图像 shader 预乘通路（**已固化恒开**，原 `HYGUI_GPU_PREMULTIPLY` 环境变量旋钮删除；
    /// 单测直接改字段做 A/B）。
    shader_premultiply: bool,
    /// 取证计数：至今为图像**新建**过多少次 GPU 纹理（复用命中不计）。既是 M105·P0 的验收判据
    /// （流式页稳态下应不再增长），也供 `HYGUI_PERF` 与单测直接读取，故不能只挂在 `cfg(test)`。
    image_texture_creations: u64,
    /// **M101·G0 分相累加器**（`HYGUI_PERF` 门控读数，见 [`gpu_perf`]）：本批落帧的 draw 数 /
    /// 上传字节 / 字形重栅 / shaping 次数。计数无条件累加（原子加，代价远低于紧随的 GPU 调用），
    /// 但每次 `render_pass` 末尾 `take()` 归零、`clear()` 亦归零 ⇒ 字段恒表「本批」而非累计。
    perf: GpuBatchPerf,
    /// 自上次落帧后是否有新图元待绘。
    pending: bool,
    /// 本帧是否已有一次 render pass 落帧（决定后续 flush 用 Clear 还是 Load）。
    rendered: bool,

    // —— ：CPU 帧缓冲语义的 GPU 等价（帧复用/脏区记账）——
    /// framebuffer 是否仍完整保留上一帧已呈现画面（增量/滚动/Overlay 复用前提）。
    /// `clear()`/`resize()`/`resize_preserving()` 后置 false，present（take_present_damage）后置 true。
    frame_reusable: bool,
    /// 强制本帧全量提交：首帧 / resize / clear / restore_background 置位。
    full_damage: bool,
    /// 本帧累积脏区（物理像素 (x,y,w,h)），由 emit/queue_image/draw_text 的 scissor 登记，
    /// `take_present_damage` 末尾取出并清空。
    damage: Vec<(i32, i32, i32, i32)>,
    /// `(命令流前沿, blit 源区, blit 目标区)` —— 前沿 = blit 时刻 `cmds.len()`。
    /// 落帧时跳过「索引 < 前沿 且与 blit 源/目标区相交」的命令，防止祖先底色重铺盖掉
    /// 已平移的像素（对齐 tiny-skia / vello-cpu 滚动帧压制）。
    scroll_blit_suppress: Vec<ScrollSuppressEntry>,

    // —— 裁剪栈（累积的逻辑求交结果，整幅时为 None）——
    clip_stack: Vec<(f32, f32, f32, f32)>,
    /// （`opacity`）：透明度栈（实现见 `AlphaStack`，三家共用）。与 [`clip_stack`](Self::clip_stack)
    /// 一样在 `draw_shape` 入口读取并烘焙进图元，故不受「即时分派 / 延迟提交」差异影响。
    alpha_stack: huiyu_gui_graphics::render::AlphaStack,
}

// wasm32 下 wgpu 走 WebGPU backend，其 `Device/Buffer/Texture` 内含 `Rc<..>` → 原生 `!Send + !Sync`，
// 而 `Render: Send + Sync` 要求二者。`wasm32-unknown-unknown` 无真多线程（单线程 JS 事件循环、
// 无跨线程调度），故补 `unsafe impl` 是 Sound 的（对齐既有 `WebCanvasSurface` 的先例）。桌面原生
// wgpu 类型本就 `Send + Sync`、auto impl 生效，故仅在 wasm target 显式补，不覆盖桌面推导。
#[cfg(target_arch = "wasm32")]
unsafe impl Send for WgpuRender {}
#[cfg(target_arch = "wasm32")]
unsafe impl Sync for WgpuRender {}

impl WgpuRender {
    /// 由共享 GPU 上下文与初始物理尺寸构造。
    pub fn with_context(ctx: GpuContext, width: u32, height: u32) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        // 克隆出 owned device：下方要 `ctx` move 进 Self，不能用 `&ctx.device` 长期借用。
        let device = ctx.device.clone();

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("huiyu-wgpu-raster-shader"),
            source: wgpu::ShaderSource::Wgsl(pipeline::SHADER.into()),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("huiyu-wgpu-raster-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                // 顶点阶段读 `resolution` 做 px→NDC、片元阶段读渐变/颜色，故两阶段皆可见。
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline = pipeline::build_pipeline(&device, ctx.format, &shader, &bgl);
        // 打洞管线：复用同一 SHADER/bgl，仅混合改 Zero/Zero（擦为透明）+ 单采样。
        let punch_pipeline = pipeline::build_punch_pipeline(&device, ctx.format, &shader, &bgl);

        // —— 图像：纹理采样管线 + 过滤采样器 ——
        let image_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("huiyu-wgpu-image-shader"),
            source: wgpu::ShaderSource::Wgsl(pipeline::IMAGE_SHADER.into()),
        });
        let image_bgl = pipeline::build_image_bgl(&device);
        let image_pipeline = pipeline::build_image_pipeline(&device, ctx.format, &image_shader, &image_bgl);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("huiyu-wgpu-image-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });

        // —— ：合成管线（把 resolve 1:1 src-over 绘进 framebuffer）+ Nearest 拷贝采样器 + 全幅 quad ——
        let composite_pipeline =
            pipeline::build_composite_pipeline(&device, ctx.format, &image_shader, &image_bgl);
        let copy_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("huiyu-wgpu-copy-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        // 全幅 quad：NDC 四角 + 对应 UV（左上原点，v 随 y 向下增），把 resolve 整幅搬到 framebuffer。
        let composite_verts: [TextureVertex; 4] = [
            TextureVertex { pos: [-1.0, 1.0], uv: [0.0, 0.0] },
            TextureVertex { pos: [1.0, 1.0], uv: [1.0, 0.0] },
            TextureVertex { pos: [1.0, -1.0], uv: [1.0, 1.0] },
            TextureVertex { pos: [-1.0, -1.0], uv: [0.0, 1.0] },
        ];
        let composite_vbo = {
            use wgpu::util::DeviceExt;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("huiyu-wgpu-composite-vbo"),
                contents: bytemuck::cast_slice(&composite_verts),
                usage: wgpu::BufferUsages::VERTEX,
            })
        };
        let composite_ibo = {
            use wgpu::util::DeviceExt;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("huiyu-wgpu-composite-ibo"),
                contents: bytemuck::cast_slice(&[0u32, 1, 2, 0, 2, 3]),
                usage: wgpu::BufferUsages::INDEX,
            })
        };

        // —— 文字：字体系统（内嵌 msyh + P2-9 回退族 + 注册字体别名 + 探测斜体字面）+ atlas 采样管线 + R8 字形图集 ——
        let mut db = cosmic_text::fontdb::Database::new();
        db.load_system_fonts();
        db.set_monospace_family("Noto Sans Mono");
        db.set_sans_serif_family("Open Sans");
        db.set_serif_family("DejaVu Serif");
        if let Ok(font_data) = load_msyh_font() {
            db.load_font_data(font_data);
        } else {
            tracing::error!("Failed to load font for wgpu cosmic-text");
        }
        // P2-9：加载符号/图标/彩色 emoji 回退字体（库里已有同族则跳过）。
        for (family, data) in load_fallback_font_data() {
            let fam_lower = family.to_ascii_lowercase();
            let already = db
                .faces()
                .flat_map(|face| face.families.iter())
                .any(|(name, _)| name.to_ascii_lowercase() == fam_lower);
            if !already {
                db.load_font_data(data);
            }
        }
        // 自定义字体（`font_util::register_font`）：加载并按注册名建别名映射。
        let mut font_aliases: HashMap<String, String> = HashMap::new();
        let mut registered_path_family: HashMap<String, String> = HashMap::new();
        for (alias, path, data) in load_registered_font_data() {
            if let Some(actual) = registered_path_family.get(&path) {
                font_aliases.insert(alias.to_ascii_lowercase(), actual.clone());
                continue;
            }
            let before: std::collections::HashSet<cosmic_text::fontdb::ID> =
                db.faces().map(|face| face.id).collect();
            db.load_font_data(data);
            let actual = db
                .faces()
                .find(|face| !before.contains(&face.id))
                .and_then(|face| face.families.first().map(|(name, _)| name.clone()));
            if let Some(actual) = actual {
                tracing::debug!(
                    "wgpu: 注册字体 '{}' 已加载（路径 {}，实际族名 '{}'）",
                    alias,
                    path,
                    actual
                );
                registered_path_family.insert(path, actual.clone());
                font_aliases.insert(alias.to_ascii_lowercase(), actual);
            } else { tracing::warn!(
                "wgpu: 注册字体 '{}'（路径 {}）未在字体库中产生新字面，已忽略",
                alias,
                path
            ) }
        }
        let font_system = FontSystem::new_with_locale_and_db_and_fallback(
            "zh-CN".to_string(),
            db,
            HuiyuFallback,
        );
        // 登记库里实际存在的倾斜样式：请求库中没有的字面会令 cosmic 候选为空、shaping panic；
        // 据此在 [`style_attrs`] 里退化为 Normal 字面 + FAKE_ITALIC 合成斜体（探测一次，对齐 tiny-skia）。
        let mut slant_styles: Vec<Style> = Vec::with_capacity(3);
        for face in font_system.db().faces() {
            if !slant_styles.contains(&face.style) {
                slant_styles.push(face.style);
            }
            if slant_styles.len() == 3 {
                break;
            }
        }
        let swash_cache = SwashCache::new();
        let text_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("huiyu-wgpu-text-shader"),
            source: wgpu::ShaderSource::Wgsl(pipeline::TEXT_SHADER.into()),
        });
        let text_bgl = pipeline::build_text_bgl(&device);
        let text_pipeline = pipeline::build_text_pipeline(&device, ctx.format, &text_shader, &text_bgl);
        let atlas = Atlas::new(&device, &text_bgl, ATLAS_SIZE, ATLAS_SIZE);

        let premultiply_pipeline = if device.limits().max_compute_workgroup_size_x >= 8
            && device.limits().max_compute_workgroup_size_y >= 8
            && device.limits().max_storage_textures_per_shader_stage > 0 {
        let premultiply_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("huiyu-image-premultiply"), source: wgpu::ShaderSource::Wgsl(r#"
struct Params { premul: u32, alpha: u32, _pad: vec2<u32> };
@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var dst: texture_storage_2d<rgba8unorm, write>;
@group(0) @binding(2) var<uniform> params: Params;
@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(src);
    if (id.x >= size.x || id.y >= size.y) { return; }
    var c = vec4<u32>(round(textureLoad(src, vec2<i32>(id.xy), 0) * 255.0));
    if (params.premul == 0u) { c = vec4<u32>((c.rgb * c.a + vec3<u32>(127u)) / 255u, c.a); }
    c = (c * params.alpha + vec4<u32>(127u)) / 255u;
    textureStore(dst, vec2<i32>(id.xy), vec4<f32>(c) / 255.0);
}
"#.into()) });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("huiyu-image-premultiply"), layout: None, module: &premultiply_shader,
            entry_point: Some("main"), compilation_options: Default::default(), cache: None });
        Some(pipeline)
        } else { None };
        let premultiply_params = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut me = Self {
            ctx,
            width,
            height,
            scale_factor: 1.0,
            clear_rgba: [255, 255, 255, 255],
            window_id: 0,
            sample_count: 4,
            msaa_texture: dummy_texture(&device),
            msaa_view: dummy_view(&device),
            resolve_texture: dummy_texture(&device),
            resolve_view: dummy_view(&device),
            bgl,
            pipeline,
            punch_pipeline,
            image_bgl,
            image_pipeline,
            sampler,
            stream_vbo: PersistentBuffer::new(&device, "huiyu-wgpu-stream-vbo", wgpu::BufferUsages::VERTEX),
            stream_ibo: PersistentBuffer::new(&device, "huiyu-wgpu-stream-ibo", wgpu::BufferUsages::INDEX),
            stream_ubo: PersistentBuffer::new(&device, "huiyu-wgpu-stream-ubo", wgpu::BufferUsages::UNIFORM),
            stream_bind_group: None,
            stream_img_vbo: PersistentBuffer::new(&device, "huiyu-wgpu-stream-img-vbo", wgpu::BufferUsages::VERTEX),
            stream_img_ibo: PersistentBuffer::new(&device, "huiyu-wgpu-stream-img-ibo", wgpu::BufferUsages::INDEX),
            stream_text_vbo: PersistentBuffer::new(&device, "huiyu-wgpu-stream-text-vbo", wgpu::BufferUsages::VERTEX),
            stream_text_ibo: PersistentBuffer::new(&device, "huiyu-wgpu-stream-text-ibo", wgpu::BufferUsages::INDEX),
            framebuffer_texture: dummy_texture(&device),
            framebuffer_view: dummy_view(&device),
            composite_pipeline,
            composite_vbo,
            composite_ibo,
            composite_bind_group: None,
            copy_sampler,
            background_slots: Vec::new(),
            scroll_blit_suppress: Vec::new(),
            scratch_texture: None,
            text_bgl,
            text_pipeline,
            atlas,
            font_system: Mutex::new(font_system),
            swash_cache: Mutex::new(swash_cache),
            slant_styles,
            font_aliases,
            glyph_cache: HashMap::new(),
            text_vertices: Vec::new(),
            text_indices: Vec::new(),
            text_width_cache: Mutex::new(HashMap::new()),
            text_layout_cache: HashMap::new(),
            batch_enabled: true,
            layout_cache_enabled: true,
            vertices: Vec::new(),
            indices: Vec::new(),
            uniforms: Vec::new(),
            uniform_bytes: Vec::new(),
            cmds: Vec::new(),
            batch_bounds: None,
            image_vertices: Vec::new(),
            image_indices: Vec::new(),
            image_cache: HashMap::new(),
            image_cache_bytes: 0,
            transient_images: Vec::new(),
            recycled: Vec::new(),
            recycled_bytes: 0,
            upload_scratch: Vec::new(),
            premultiply_pipeline,
            premultiply_params,
            raw_upload_texture: None,
            shader_premultiply: true,
            image_texture_creations: 0,
            perf: GpuBatchPerf::default(),
            pending: false,
            rendered: false,
            frame_reusable: false,
            full_damage: true,
            damage: Vec::new(),
            clip_stack: Vec::new(),
            alpha_stack: huiyu_gui_graphics::render::AlphaStack::default(),
        };
        me.recreate_targets();
        me
    }

    /// 供 core `GpuPresent` 取用：落帧后返回持久 framebuffer 纹理句柄（copy→swapchain 源）。
    pub fn frame_texture(&mut self) -> wgpu::Texture {
        self.flush_shapes();
        self.framebuffer_texture.clone()
    }

    /// 原生桌面取证出口：读取真实 framebuffer，返回紧密排列的 RGBA8 预乘像素。
    /// 显式调用才等待 GPU；正常呈现不经过此路径。
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_frame_rgba(&mut self) -> Result<Vec<u8>, String> {
        self.flush_shapes();
        let bgra = match self.ctx.format {
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => true,
            wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => false,
            other => return Err(format!("unsupported readback format: {other:?}")),
        };
        let bpr = (self.width * 4).next_multiple_of(256);
        let buffer = self.ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("huiyu-frame-readback"), size: bpr as u64 * self.height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut encoder = self.ctx.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.framebuffer_texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(self.height) } },
            wgpu::Extent3d { width: self.width, height: self.height, depth_or_array_layers: 1 });
        self.ctx.queue.submit(std::iter::once(encoder.finish()));
        let slice = buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| { let _ = tx.send(result); });
        self.ctx.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
        let mapped = slice.get_mapped_range().map_err(|e| e.to_string())?;
        let mut rgba = Vec::with_capacity(self.width as usize * self.height as usize * 4);
        for row in mapped.chunks_exact(bpr as usize).take(self.height as usize) {
            rgba.extend_from_slice(&row[..self.width as usize * 4]);
        }
        drop(mapped);
        buffer.unmap();
        if bgra { for px in rgba.as_chunks_mut::<4>().0 { px.swap(0, 2); } }
        Ok(rgba)
    }

    /// 渲染器所选格式（= swapchain 格式，供呈现层校验 copy 兼容）。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.ctx.format
    }

    /// 每页可选择 1×（像素对齐 UI）或 4×（含曲线/细线的 UI）。切换时清除旧目标与背景快照。
    pub fn set_sample_count(&mut self, samples: u32) {
        let samples = if samples == 1 { 1 } else { 4 };
        if self.sample_count == samples { return; }
        self.flush_shapes();
        self.sample_count = samples;
        let device = &self.ctx.device;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(pipeline::SHADER.into()) });
        let image_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(pipeline::IMAGE_SHADER.into()) });
        let text_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(pipeline::TEXT_SHADER.into()) });
        self.pipeline = pipeline::build_pipeline_with_samples(device, self.ctx.format, &shader, &self.bgl, samples);
        self.image_pipeline = pipeline::build_image_pipeline_with_samples(device, self.ctx.format, &image_shader, &self.image_bgl, samples);
        self.text_pipeline = pipeline::build_text_pipeline_with_samples(device, self.ctx.format, &text_shader, &self.text_bgl, samples);
        self.recreate_targets();
        self.full_damage = true;
        self.frame_reusable = false;
        self.rendered = false;
    }

    /// 供 core `GpuPresent` 兜底读取的清屏底色（RGBA 0-255）。
    pub fn clear_color_rgba(&self) -> [u8; 4] {
        self.clear_rgba
    }

    /// 重建离屏 MSAA + resolve + 持久 framebuffer 到当前 `width×height`（并重建合成 bind group、
    /// 失效尺寸相关的 backup/scratch 纹理）。framebuffer 是  的真源画布（copy-back/present 均作用其上）。
    fn recreate_targets(&mut self) {
        let size = wgpu::Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        };
        let msaa = self.ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("huiyu-wgpu-msaa"),
            size,
            mip_level_count: 1,
            sample_count: self.sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: self.ctx.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let msaa_view = msaa.create_view(&wgpu::TextureViewDescriptor::default());
        // resolve：msaa 的每-flush 解析目标，随后被合成管线采样搬到 framebuffer，故需 TEXTURE_BINDING。
        let resolve = self.ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("huiyu-wgpu-resolve"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.ctx.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let resolve_view = resolve.create_view(&wgpu::TextureViewDescriptor::default());
        // framebuffer：持久单采样真源画布。合成写入(RENDER_ATTACHMENT)、present/save 读(COPY_SRC)、
        // restore/scroll 写(COPY_DST)、scroll 读(TEXTURE_BINDING)。
        let framebuffer = self.ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("huiyu-wgpu-framebuffer"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.ctx.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let framebuffer_view = framebuffer.create_view(&wgpu::TextureViewDescriptor::default());
        // 合成 bind group 绑 resolve 视图（随重建变），故在 recreate 内重建。
        let composite_bind_group =
            self.ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("huiyu-wgpu-composite-bg"),
                layout: &self.image_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Sampler(&self.copy_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&resolve_view),
                    },
                ],
            });
        self.msaa_texture = msaa;
        self.msaa_view = msaa_view;
        self.resolve_texture = resolve;
        self.resolve_view = resolve_view;
        self.framebuffer_texture = framebuffer;
        self.framebuffer_view = framebuffer_view;
        self.composite_bind_group = Some(composite_bind_group);
        // 尺寸变：旧 backup/scratch 尺寸不符，丢弃（save/scroll 时按新尺寸重建）。
        self.background_slots.clear();
        self.scratch_texture = None;
    }

    /// 登记一个物理像素脏区（自动 clamp 到画布、丢空矩形；碎矩形先合并，
    /// 达上限时并入面积增量最小项，不再升级全量）。对齐 tiny-skia。
    fn add_damage(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        if x < 0 {
            w += x;
            x = 0;
        }
        if y < 0 {
            h += y;
            y = 0;
        }
        let pw = self.width as i32;
        let ph = self.height as i32;
        w = w.min(pw - x);
        h = h.min(ph - y);
        if w <= 0 || h <= 0 {
            return;
        }
        let rect = (x as u32, y as u32, w as u32, h as u32);
        self.batch_bounds = Some(match self.batch_bounds {
            Some((bx, by, bw, bh)) => {
                let (nx, ny) = (bx.min(rect.0), by.min(rect.1));
                (nx, ny, (bx + bw).max(rect.0 + rect.2) - nx, (by + bh).max(rect.1 + rect.3) - ny)
            }
            None => rect,
        });
        push_damage_rect(&mut self.damage, (x, y, w, h));
    }

    /// 取/建指定尺寸的 copy-back 工作纹理（[`wgpu::TextureUsages::COPY_SRC`] | COPY_DST），
    /// 复用到字段（尺寸不符则重建）。供 save/restore 的 backup 与 scroll 的 scratch。
    fn ensure_copy_texture(slot: &mut Option<wgpu::Texture>, device: &wgpu::Device, format: wgpu::TextureFormat, w: u32, h: u32) {
        let need = match slot.as_ref() {
            Some(t) => t.width() != w || t.height() != h,
            None => true,
        };
        if need {
            *slot = Some(device.create_texture(&wgpu::TextureDescriptor {
                label: Some("huiyu-wgpu-copy-scratch"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            }));
        }
    }

    /// 滚动 blit 取整规则单点定义（对齐 tiny-skia `scroll_geom`）：区域 (x,y,w,h) 按**截断**
    /// 映射到物理像素，纵向位移 dy 按**四舍五入**得搬运行数，返回 `(px,py,pw,ph,pdy)`。
    /// `blit_scroll`（实际搬运）与 `scroll_blit_geometry`（告知未写入行）共用，两者永不漂移。
    fn scroll_geom(&self, x: i32, y: i32, w: u32, h: u32, dy: f32) -> (i32, i32, i32, i32, i32) {
        let sf = self.scale_factor;
        (
            (x as f32 * sf) as i32,
            (y as f32 * sf) as i32,
            (w as f32 * sf) as i32,
            (h as f32 * sf) as i32,
            (dy * sf).round() as i32,
        )
    }

    fn logical_w(&self) -> f32 {
        self.width as f32 / self.scale_factor.max(f32::MIN_POSITIVE)
    }
    fn logical_h(&self) -> f32 {
        self.height as f32 / self.scale_factor.max(f32::MIN_POSITIVE)
    }

    /// 当前裁剪交集（逻辑像素），未设置裁剪返回整幅。
    fn cur_clip_logical(&self) -> (f32, f32, f32, f32) {
        match self.clip_stack.last() {
            Some(c) => *c,
            None => (0.0, 0.0, self.logical_w(), self.logical_h()),
        }
    }

    /// 逻辑像素裁剪框 → 物理像素 scissor（含向外取整覆盖 + 裁到帧内）；空返回 None。
    fn scissor_physical(&self, x: f32, y: f32, w: f32, h: f32) -> Option<(u32, u32, u32, u32)> {
        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        let sf = self.scale_factor.max(f32::MIN_POSITIVE);
        let px = (x * sf).floor().max(0.0) as u32;
        let py = (y * sf).floor().max(0.0) as u32;
        let pw = ((x + w) * sf).ceil().max(0.0) as u32;
        let ph = ((y + h) * sf).ceil().max(0.0) as u32;
        let x1 = pw.min(self.width);
        let y1 = ph.min(self.height);
        if x1 <= px || y1 <= py {
            return None;
        }
        Some((px, py, x1 - px, y1 - py))
    }

    /// 把一批已剖分三角形（逻辑坐标顶点 + 索引）经变换映射到物理像素并入累积缓冲，
    /// 记录一条 [`DrawCmd`]。`paint` 提供纯色/渐变的 uniform 非几何字段。
    #[allow(clippy::too_many_arguments)]
    fn emit(
        &mut self,
        local_verts: &[[f32; 2]],
        local_indices: &[u32],
        transform: Option<&Affine>,
        paint: PaintKind,
        clip_logical: (f32, f32, f32, f32),
    ) {
        if local_indices.is_empty() {
            return;
        }
        // 裁剪交集（逻辑）：外层裁剪栈 ∩ 图形自身 clip_mask。
        let scissor = match self.intersect(clip_logical, local_bbox(local_verts, transform)) {
            Some(r) => r,
            None => return,
        };
        let scissor = match self.scissor_physical(scissor.0, scissor.1, scissor.2, scissor.3) {
            Some(s) => s,
            None => return,
        };
        let damage_scissor = scissor;
        // 三角形本身限定图形边界；命令裁剪只保存真正的 clip，允许同状态邻接图元合批。
        let scissor = match self.scissor_physical(clip_logical.0, clip_logical.1, clip_logical.2, clip_logical.3) {
            Some(s) => s, None => return,
        };
        // 渐变轴按原始包围盒求（不含裁剪交集），再随顶点同一变换映射到物理。
        let sf = self.scale_factor.max(f32::MIN_POSITIVE);
        let (start, end, num_stops, stops_color, stops_pos, solid) = match paint {
            PaintKind::Solid(c) => (
                [0.0f32; 2],
                [0.0f32; 2],
                0u32,
                [[0.0f32; 4]; MAX_STOPS],
                [[0.0f32; 4]; MAX_STOPS],
                c,
            ),
            PaintKind::Gradient(grad, bbox) => {
                let (s, e) = gradient_axis(grad.dir, bbox);
                let (s, e) = (
                    map_pt(transform, sf, s.0, s.1),
                    map_pt(transform, sf, e.0, e.1),
                );
                let (ns, sc, sp) = grad_stops(grad);
                (s, e, ns, sc, sp, [0.0; 4])
            }
        };

        let slot = self.uniforms.len() as u32;
        self.uniforms.push(DrawUniform {
            resolution: [self.width as f32, self.height as f32],
            start,
            end,
            num_stops,
            _pad1: 0,
            color: solid,
            stops_color,
            stops_pos,
        });

        let base = self.vertices.len() as u32;
        for v in local_verts {
            self.vertices.push(map_pt(transform, sf, v[0], v[1]));
        }
        let first_index = self.indices.len() as u32;
        for &i in local_indices {
            self.indices.push(i + base);
        }
        self.cmds.push(StreamCmd::Shape(DrawCmd {
            first_index,
            index_count: local_indices.len() as u32,
            slot,
            scissor,
        }));
        // 图元实际写入区 = 裁剪∩包围盒的物理 scissor，登记为脏区（对齐 tiny-skia add_damage_logical）。
        self.add_damage(damage_scissor.0 as i32, damage_scissor.1 as i32, damage_scissor.2 as i32, damage_scissor.3 as i32);
        self.pending = true;
    }

    /// 两个逻辑矩形求交（返回 (x,y,w,h)），退化返回 None。
    fn intersect(&self, a: (f32, f32, f32, f32), b: Option<(f32, f32, f32, f32)>) -> Option<(f32, f32, f32, f32)> {
        let b = match b {
            Some(b) => b,
            None => return Some(a),
        };
        let x0 = a.0.max(b.0);
        let y0 = a.1.max(b.1);
        let x1 = (a.0 + a.2).min(b.0 + b.2);
        let y1 = (a.1 + a.3).min(b.1 + b.3);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        Some((x0, y0, x1 - x0, y1 - y0))
    }

    /// 与 tiny-skia `inset_rect_for_stroke` 同口径：带描边矩形路径内缩 `stroke_width / 2`，
    /// 圆角半径同步减去内缩量，使居中描边外缘恰好落在原矩形边界（advice #64）。
    fn inset_rect_for_stroke(rect: &Rectangle, stroke_width: f32) -> (f32, f32, f32, f32, [f32; 4]) {
        let (x, y) = (rect.x as f32, rect.y as f32);
        let (w, h) = (rect.width as f32, rect.height as f32);
        let r = rect.radius.unwrap_or_default();
        let radii = [
            r.top_left.to_f32(),
            r.top_right.to_f32(),
            r.bottom_right.to_f32(),
            r.bottom_left.to_f32(),
        ];
        if stroke_width <= 0.0 {
            return (x, y, w, h, radii);
        }
        let inset = (stroke_width * 0.5).min(w * 0.5).min(h * 0.5);
        (
            x + inset,
            y + inset,
            (w - inset * 2.0).max(0.0),
            (h - inset * 2.0).max(0.0),
            radii.map(|r| (r - inset).max(0.0)),
        )
    }

    fn rect_polygon_f32(x: f32, y: f32, w: f32, h: f32, radii: [f32; 4]) -> Vec<[f32; 2]> {
        let [mut tl, mut tr, mut br, mut bl] = radii;
        // 半径不得超过相邻边（与 tiny-skia 一致的钳制：按各边可用长度分摊）。
        let maxh = w / 2.0;
        let maxv = h / 2.0;
        tl = tl.min(maxh).min(maxv);
        tr = tr.min(maxh).min(maxv);
        br = br.min(maxh).min(maxv);
        bl = bl.min(maxh).min(maxv);

        let mut pts = Vec::new();
        // 从左上角弧起点 (x, y+tl) 顺时针。
        pts.push([x, y + tl]);
        arc_corner(&mut pts, x + tl, y + tl, tl, 180.0, 270.0); // 左上
        pts.push([x + w - tr, y]);
        arc_corner(&mut pts, x + w - tr, y + tr, tr, 270.0, 360.0); // 右上
        pts.push([x + w, y + h - br]);
        arc_corner(&mut pts, x + w - br, y + h - br, br, 0.0, 90.0); // 右下
        pts.push([x + bl, y + h]);
        arc_corner(&mut pts, x + bl, y + h - bl, bl, 90.0, 180.0); // 左下
        pts
    }

    /// 绘制用的裁剪交集（裁剪栈 ∩ 图形自身 clip_mask，逻辑像素）。
    fn clip_for(&self, attr: &DrawAttr) -> (f32, f32, f32, f32) {
        let base = self.cur_clip_logical();
        let own = attr
            .clip_mask
            .as_ref()
            .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
        self.intersect(base, own).unwrap_or(base)
    }

    /// 按颜色样式与包围盒产出 [`PaintKind`]；`ColorStyle::None` 返回 None（跳过该趟绘制）。
    fn paint_kind(style: &ColorStyle, bbox: (f32, f32, f32, f32)) -> Option<PaintKind<'_>> {
        match style {
            ColorStyle::Color(c) => Some(PaintKind::Solid([
                (c.red as f32 / 255.0) * (c.alpha as f32 / 255.0),
                (c.green as f32 / 255.0) * (c.alpha as f32 / 255.0),
                (c.blue as f32 / 255.0) * (c.alpha as f32 / 255.0),
                c.alpha as f32 / 255.0,
            ])),
            ColorStyle::Gradient(g) => Some(PaintKind::Gradient(g, bbox)),
            ColorStyle::None => None,
        }
    }

    ///  统一绘制入口：对一个 lyon 路径按 `attr` 的 fill/stroke 落图元——
    /// - 有 `fill_attr` → lyon 填充细分（`even_odd` 选奇偶/环绕规则，缺省环绕对齐 tiny-skia）；
    /// - 有 `stroke_attr` → lyon 描边细分（butt 端点 / miter 连接，与 tiny-skia 默认一致；
    ///   lyon 1.0 无虚线 API，且 tiny-skia 亦忽略 `line_style` 虚线，故一律实线）。
    ///   `bbox` 为图元逻辑包围盒（渐变轴用）；`clip` 为裁剪交集（逻辑）。
    fn paint_path(
        &mut self,
        path: &Path,
        bbox: (f32, f32, f32, f32),
        attr: &DrawAttr,
        even_odd: bool,
        clip: (f32, f32, f32, f32),
    ) {
        let tf = attr.transform.as_ref();
        if let Some(fill) = &attr.fill_attr
            && let Some(paint) = Self::paint_kind(&fill.color_style, bbox) {
                let (v, i) = fill_tessellate(path, even_odd);
                self.emit(&v, &i, tf, paint, clip);
            }
        if let Some(stroke) = &attr.stroke_attr
            && stroke.line_width > 0
                && let Some(paint) = Self::paint_kind(&stroke.color_style, bbox) {
                    let (v, i) = stroke_tessellate(path, stroke.line_width as f32);
                    self.emit(&v, &i, tf, paint, clip);
                }
    }

    /// 矩形（含圆角）：构建闭合多边形路径，交 `paint_path` 做填充/描边。
    fn draw_rectangle(&mut self, rect: &Rectangle, attr: &DrawAttr) {
        if rect.width <= 0 || rect.height <= 0 {
            return;
        }
        let bbox = (
            rect.x as f32,
            rect.y as f32,
            rect.width as f32,
            rect.height as f32,
        );
        let stroke_width = attr
            .stroke_attr
            .as_ref()
            .map(|s| s.line_width as f32)
            .unwrap_or(0.0);
        let (px, py, pw, ph, radii) = Self::inset_rect_for_stroke(rect, stroke_width);
        let pts = Self::rect_polygon_f32(px, py, pw, ph, radii);
        let path = build_closed(&pts);
        let clip = self.clip_for(attr);
        // 渐变仍按原始矩形包围盒求端点，仅几何路径内缩（与 tiny-skia 同口径）。
        self.paint_path(&path, bbox, attr, false, clip);
    }

    /// 上传（或复用缓存）一张图像纹理，返回其绑定项 [`ImageEntry`]。
    /// `key` 为 `Some` 时跨帧复用缓存（静态/缓存位图按 Arc 指针命中）；`None` 时建瞬态
    /// 项（`draw_image(&[u8])` 的动态内容：同缓冲区内容会变、不能按指针缓存，逐帧上传、flush 后释放）。
    ///
    /// `src` 是 `key` 那份像素的源 `Arc`（与 [`ImageKey`] 第一位同源），用于 [`CachedImage`] 判活：
    /// **传了 key 就必须传 src**，否则缓存无从判定「同地址是否同图」而宁可不缓存。
    fn image_entry(&mut self, args: ImageEntryArgs<'_>) -> Arc<ImageEntry> {
    let ImageEntryArgs { key, src, data, width, height, premul, alpha } = args;
        if let Some(k) = key {
            // 命中需同时满足「键相同」与「源仍存活」：后者排除了地址复用导致的陈旧纹理，
            // 这正是摄像头/视频预览偶发卡历史帧的根因（M104·S1 修复的正是它）。
            let live = self.image_cache.get(&k).is_some_and(|c| c.src.strong_count() > 0);
            if live {
                return self.image_cache[&k].entry.clone();
            }
            if let Some(dead) = self.image_cache.remove(&k) {
                self.image_cache_bytes -= dead.bytes;
                // 同键但源已换（地址复用）：尺寸/格式必然一致，旧纹理正好原地覆盖新像素——
                // 这是 M105·P0 对流式帧的主命中路径，比走复用池更快一步。
                self.recycle_texture(dead.entry);
            }
        }
        let entry = self.acquire_texture(data, width, height, premul, alpha);
        if let Some(k) = key {
            let bytes = texture_bytes(width, height);
            if self.image_cache_bytes + bytes > IMAGE_CACHE_BYTES_CAP {
                self.prune_dead_images();
            }
            // 放不下就只画不缓存（纹理随本帧命令流释放），避免无界占显存 / 挤掉在用纹理。
            if let Some(s) = src
                && self.image_cache_bytes + bytes <= IMAGE_CACHE_BYTES_CAP {
                    self.image_cache.insert(k, CachedImage { entry: entry.clone(), src: Arc::downgrade(s), bytes });
                    self.image_cache_bytes += bytes;
                }
        } else {
            self.transient_images.push(entry.clone());
        }
        entry
    }

    /// 取一块承载该图的纹理：先从 [`recycled`](Self::recycled) 拿同尺寸空闲纹理，拿不到才新建；
    /// 无论哪条路都把像素整幅写进去（不留上一张图的残留）。
    fn acquire_texture(&mut self, data: &[u8], width: u32, height: u32, premul: bool, alpha: u8) -> Arc<ImageEntry> {
        let entry = match self.take_recycled(width, height) {
            Some(entry) => entry,
            None => Arc::new(self.create_image_texture(width, height)),
        };
        self.write_image_pixels(&entry, data, premul, alpha);
        entry
    }

    /// 新建一块 `width×height` 的 RGBA8 纹理 + 视图 + 绑定项（**不**写像素，写由
    /// [`write_image_pixels`](Self::write_image_pixels) 负责，便于复用池跳过本步）。
    ///
    /// 每次调用都计入 [`image_texture_stats`](Self::image_texture_stats) 的新建次数——流式页稳态
    /// 下这个数应当不再增长，它是 M101·G5 的验收判据。
    fn create_image_texture(&mut self, width: u32, height: u32) -> ImageEntry {
        let texture = self.ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("huiyu-wgpu-image"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST
                | if self.premultiply_pipeline.is_some() { wgpu::TextureUsages::STORAGE_BINDING } else { wgpu::TextureUsages::empty() },
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = self.ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("huiyu-wgpu-image-bg"),
            layout: &self.image_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });
        self.image_texture_creations += 1;
        // G0 取证：本批新建纹理数（与 `image_texture_creations` 同源，但按批归零，
        // 便于直接看「连续流式帧稳态下是否还在涨」——G5 验收判据）。
        self.perf.bump_tex_created();
        ImageEntry { texture, _view: view, bind_group, width, height }
    }

    /// 把 CPU 像素整幅写进已存在的纹理；非预乘像素走与 tiny-skia 一致的 CPU 预乘后再传。
    ///
    /// `alpha`（0-255）在**预乘之后**整体乘到四个通道上——预乘像素乘 k 恰等于对该图
    /// 施加不透明度 k，与 tiny-skia 的 `Pattern` opacity、vello-cpu 的像素折算同一数学口径。
    /// 255 时逐位与改造前一致（不进入乘法分支）。
    ///
    /// 两条上传路：
    /// - **零拷贝**（预乘 + `alpha==255` + 行宽天然 256 对齐）：源缓冲布局与 `write_texture`
    ///   要求逐字节相同，直接把源喂给队列。摄像头/视频帧就是这一档
    ///   （`Shape::Image(ImageData::new_premultiplied(..))`、不透明度 255），于是每帧省掉
    ///   一整轮 4K 级 memcpy 与一次 33MB 暂存分配；
    /// - **暂存折算**：其余组合逐像素算完再传，缓冲用跨帧复用的
    ///   [`upload_scratch`](Self::upload_scratch)（只在容量不足或行宽变小时触碰）。
    fn write_image_pixels(&mut self, entry: &ImageEntry, data: &[u8], premul: bool, alpha: u8) {
        let (width, height) = (entry.width, entry.height);
        let bpr = (width * 4).next_multiple_of(256);
        let src_bpr = (width * 4) as usize;
        let need = (bpr as usize) * height as usize;
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(bpr),
            rows_per_image: Some(height),
        };
        let extent = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        // G0 取证：两条上传臂都把 `need` 字节整幅喂给 `write_texture`（零拷贝臂源缓冲同样长），
        // 故在分支点之前一次性记账，不必担心漏掉某条路。
        self.perf.add_tex_upload(need as u64);
        let target = wgpu::TexelCopyTextureInfo {
            texture: &entry.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        };
        // 先克隆出 owned queue（wgpu 内部 `Arc`，克隆廉价）：下方要同时拿着
        // `&mut self.upload_scratch` 上传，借 `self.ctx.queue` 会与之构成冲突借用。
        let queue = self.ctx.queue.clone();
        if premul && alpha == 255 && src_bpr as u32 == bpr && data.len() >= need {
            queue.write_texture(target, data, layout, extent);
            return;
        }
        if self.shader_premultiply && (!premul || alpha != 255) && data.len() >= src_bpr * height as usize
            && let Some(premul_pipeline) = self.premultiply_pipeline.as_ref()
        {
            let renew = self.raw_upload_texture.as_ref().is_none_or(|t| t.width() != width || t.height() != height);
            if renew {
                self.raw_upload_texture = Some(self.ctx.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("huiyu-raw-upload"), size: extent, mip_level_count: 1, sample_count: 1,
                    dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[] }));
            }
            let raw = self.raw_upload_texture.as_ref().unwrap();
            queue.write_texture(wgpu::TexelCopyTextureInfo { texture: raw, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }, data,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) }, extent);
            queue.write_buffer(&self.premultiply_params, 0, bytemuck::cast_slice(&[u32::from(premul), alpha as u32, 0, 0]));
            let raw_view = raw.create_view(&Default::default());
            let bind = self.ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None, layout: &premul_pipeline.get_bind_group_layout(0), entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&raw_view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&entry._view) },
                    wgpu::BindGroupEntry { binding: 2, resource: self.premultiply_params.as_entire_binding() },
                ] });
            let mut encoder = self.ctx.device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                pass.set_pipeline(self.premultiply_pipeline.as_ref().unwrap());
                pass.set_bind_group(0, &bind, &[]);
                pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
            }
            queue.submit(std::iter::once(encoder.finish()));
            return;
        }
        let k = alpha as u32;
        if self.upload_scratch.len() < need {
            self.upload_scratch.resize(need, 0);
        }
        let buf = &mut self.upload_scratch[..need];
        // 行尾填充位：暂存可能来自上一张更宽/不同对齐的图，只在真有填充时清零，避免整幅 memset。
        if bpr as usize != src_bpr {
            for y in 0..height as usize {
                let pad = y * bpr as usize + src_bpr..(y + 1) * bpr as usize;
                buf[pad].fill(0);
            }
        }
        for y in 0..height as usize {
            let srow = &data[y * src_bpr..][..src_bpr];
            let drow = &mut buf[y * bpr as usize..][..src_bpr];
            if premul {
                if alpha == 255 {
                    drow.copy_from_slice(srow);
                } else {
                    for x in 0..width as usize {
                        let c = &srow[x * 4..][..4];
                        for ch in 0..4 {
                            drow[x * 4 + ch] = ((c[ch] as u32 * k + 127) / 255) as u8;
                        }
                    }
                }
            } else {
                for x in 0..width as usize {
                    let c = &srow[x * 4..][..4];
                    let a = c[3] as u32;
                    drow[x * 4] = ((c[0] as u32 * a + 127) / 255) as u8;
                    drow[x * 4 + 1] = ((c[1] as u32 * a + 127) / 255) as u8;
                    drow[x * 4 + 2] = ((c[2] as u32 * a + 127) / 255) as u8;
                    drow[x * 4 + 3] = if alpha == 255 { c[3] } else { ((a * k + 127) / 255) as u8 };
                    if alpha != 255 {
                        // RGB 已是预乘值，再乘一次 k（与 premul 分支同一口径）。
                        for ch in 0..3 {
                            drow[x * 4 + ch] = ((drow[x * 4 + ch] as u32 * k + 127) / 255) as u8;
                        }
                    }
                }
            }
        }
        queue.write_texture(target, buf, layout, extent);
    }

    /// 把一张无人再引用的纹理放进复用池（超限从队尾丢弃真释放）。
    ///
    /// **入池门槛是正确性的一部分**：`Arc::strong_count != 1` 说明除调用方外还有人拿着它
    /// ——可能是仍在 [`image_cache`](Self::image_cache) 里的另一个键、也可能是尚未清掉的命令流。
    /// 那种纹理一旦写进新帧像素，就会同时改掉两张仍在使用的图（画 A 出 B），所以直接拒收，
    /// 让调用方退回新建路径：宁可多建一块纹理，也不共享所有权。
    fn recycle_texture(&mut self, entry: Arc<ImageEntry>) {
        if Arc::strong_count(&entry) != 1 {
            return;
        }
        let bytes = texture_bytes(entry.width, entry.height);
        // 队首进、队尾出：刚释放的那块最可能马上被下一帧（同尺寸流）取走。
        self.recycled.insert(0, entry);
        self.recycled_bytes += bytes;
        while self.recycled.len() > RECYCLE_MAX_ENTRIES || self.recycled_bytes > RECYCLE_BYTES_CAP {
            match self.recycled.pop() {
                Some(dropped) => self.recycled_bytes -= texture_bytes(dropped.width, dropped.height),
                None => break,
            }
        }
    }

    /// 从复用池取一块**尺寸完全相同**的空闲纹理（弹出即交还所有权，池不再持有）。
    ///
    /// 只按 `(width, height)` 匹配、不看格式：本渲染器的图像纹理只有 `Rgba8Unorm` 一种
    /// （见 [`create_image_texture`](Self::create_image_texture)）；将来若加 NV12 多平面
    /// （M105·A1），格式必须进匹配键，否则会拿 RGBA8 去接 YUV 写。
    fn take_recycled(&mut self, width: u32, height: u32) -> Option<Arc<ImageEntry>> {
        let idx = self.recycled.iter().position(|e| e.width == width && e.height == height)?;
        let entry = self.recycled.remove(idx);
        self.recycled_bytes -= texture_bytes(width, height);
        Some(entry)
    }

    /// 批量回收源像素已释放的缓存条目（死纹理进复用池）并重算 [`image_cache_bytes`](Self::image_cache_bytes)。
    /// 每 flush 一次（与瞬态回收同处，且**在 `cmds.clear()` 之后**，否则命令流的引用会让
    /// [`recycle_texture`](Self::recycle_texture) 的所有权门槛过不了），把流式帧留下的条目稳定清掉。
    fn prune_dead_images(&mut self) {
        let dead: Vec<ImageKey> = self
            .image_cache
            .iter()
            .filter(|&(_, c)| c.src.strong_count() == 0)
            .map(|(k, _)| *k)
            .collect();
        for k in dead {
            if let Some(c) = self.image_cache.remove(&k) {
                self.image_cache_bytes -= c.bytes;
                self.recycle_texture(c.entry);
            }
        }
        self.image_cache_bytes = self.image_cache.values().map(|c| c.bytes).sum();
    }

    /// 取证入口：`(图像纹理累计新建次数, 复用池条数, 复用池字节, 缓存占用字节)`。
    ///
    /// 存在的理由有两层：单测要断言「连续流式帧不再新建纹理」（M105·P0 / M101·G5 验收），
    /// 以及这几个字段都是生产代码在写的计数，只有读侧在 `cfg(test)` 里会触发 dead_code 告警。
    pub fn image_texture_stats(&self) -> (u64, usize, usize, usize) {
        (self.image_texture_creations, self.recycled.len(), self.recycled_bytes, self.image_cache_bytes)
    }

    ///  图像入流：把源纹理按 dst 逻辑矩形贴到帧上，构建 uv 四边形（pos 预换算 NDC），
    /// 记录一条 [`StreamCmd::Image`]。`clip` 为裁剪交集（逻辑）。
    #[allow(clippy::too_many_arguments)]
    fn queue_image(&mut self, key: Option<ImageKey>, src: Option<&Arc<Vec<u8>>>, data: &[u8], iw: u32, ih: u32, dst: (f32, f32, f32, f32), premul: bool, clip: (f32, f32, f32, f32), alpha: u8) {
        if iw == 0 || ih == 0 || dst.2 <= 0.0 || dst.3 <= 0.0 {
            return;
        }
        let inter = match self.intersect(clip, Some(dst)) {
            Some(r) => r,
            None => return,
        };
        let scissor = match self.scissor_physical(inter.0, inter.1, inter.2, inter.3) {
            Some(s) => s,
            None => return,
        };
        let entry = self.image_entry(ImageEntryArgs { key, src, data, width: iw, height: ih, premul, alpha });
        let sf = self.scale_factor.max(f32::MIN_POSITIVE);
        let (rw, rh) = (self.width as f32, self.height as f32);
        let (x0, y0) = (dst.0 * sf, dst.1 * sf);
        let (x1, y1) = ((dst.0 + dst.2) * sf, (dst.1 + dst.3) * sf);
        let ndc = |x: f32, y: f32| [(x / rw) * 2.0 - 1.0, 1.0 - (y / rh) * 2.0];
        let base = self.image_vertices.len() as u32;
        self.image_vertices.push(TextureVertex { pos: ndc(x0, y0), uv: [0.0, 0.0] });
        self.image_vertices.push(TextureVertex { pos: ndc(x1, y0), uv: [1.0, 0.0] });
        self.image_vertices.push(TextureVertex { pos: ndc(x1, y1), uv: [1.0, 1.0] });
        self.image_vertices.push(TextureVertex { pos: ndc(x0, y1), uv: [0.0, 1.0] });
        let first_index = self.image_indices.len() as u32;
        self.image_indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        self.cmds.push(StreamCmd::Image(ImageCmd {
            first_index,
            index_count: 6,
            entry,
            scissor,
        }));
        // 图像写入区（裁剪∩目标框的物理 scissor）登记为脏区。
        self.add_damage(scissor.0 as i32, scissor.1 as i32, scissor.2 as i32, scissor.3 as i32);
        self.pending = true;
    }

    /// 落本帧（两趟）：① 图元/图像/文字渲进 msaa（每趟透明清底）→ resolve；
    /// ② 合成趟把 resolve 1:1 src-over 绘进**持久 framebuffer**（首趟 `Clear` 铺底色、后续 `Load` 叠加）。
    /// framebuffer 是真源画布：`copy_texture_to_texture`（save/restore/滚动/resize）与 present 均作用其上。
    fn render_pass(&mut self) {
        // 滚动帧图元压制：取出并清空压制表（只对紧随其后的这一批命令生效）。
        // 有压制表时关闭合批，避免「被压制的冗余命令」与「保留命令」合并成一个 draw 无法拆分。
        let suppress = std::mem::take(&mut self.scroll_blit_suppress);
        if self.batch_enabled && suppress.is_empty() {
            coalesce_commands(&mut self.cmds, &self.uniforms);
        }
        let cmds: Vec<StreamCmd> = if suppress.is_empty() {
            std::mem::take(&mut self.cmds)
        } else {
            std::mem::take(&mut self.cmds)
                .into_iter()
                .enumerate()
                .filter(|(i, cmd)| !scroll_cmd_suppressed(&suppress, *i, cmd))
                .map(|(_, cmd)| cmd)
                .collect()
        };
        // —— M101·G0 分相插桩：本批 = 一次落帧（两条 pass + 一次 submit）——
        // 门关时 `perf_now` 返回 None ⇒ 不触碰时钟、也不出日志（口径见 `gpu_perf` 模块头）。
        let perf_on = gpu_perf::perf_enabled();
        // 编码段起点：建 encoder → 三段上传 → 逐条派发 → 合成趟，全部是 **CPU 侧**提交工作
        // （GPU 实际执行异步、无栅栏读不到，故本数只回答「CPU 为这一批付了多少」）。
        let t_encode = gpu_perf::perf_now(perf_on);
        // framebuffer 合成 load：本帧首趟铺底色（Clear）、后续趟叠加（Load）——与旧 msaa 语义同。
        let fb_load = if self.rendered {
            wgpu::LoadOp::Load
        } else {
            let [r, g, b, a] = self.clear_rgba;
            wgpu::LoadOp::Clear(wgpu::Color {
                r: r as f64 / 255.0,
                g: g as f64 / 255.0,
                b: b as f64 / 255.0,
                a: a as f64 / 255.0,
            })
        };

        let mut encoder = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("huiyu-wgpu-raster-encoder"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("huiyu-wgpu-raster-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: if self.sample_count == 1 { &self.framebuffer_view } else { &self.msaa_view },
                    resolve_target: (self.sample_count > 1).then_some(&self.resolve_view),
                    depth_slice: None,
                    ops: wgpu::Operations {
                        // msaa 每趟独立：透明清底后绘本批图元，随后整幅合成进 framebuffer（src-over）。
                        load: if self.sample_count == 1 { fb_load } else { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });

            if !cmds.is_empty() {
                // G0 取证：一次遍历数出三类命令各多少条 draw（顺带替掉原来的三趟 `iter().any`，
                // 命令流长时这是净收益）。`draws_text` 逐字形一条，正是 G1 合批要压下的那个数。
                let (mut n_shape, mut n_image, mut n_text) = (0u32, 0u32, 0u32);
                for c in &cmds {
                    match c {
                        StreamCmd::Shape(_) => n_shape += 1,
                        StreamCmd::Image(_) => n_image += 1,
                        StreamCmd::Text(_) => n_text += 1,
                    }
                }
                self.perf.add_draws(n_shape, n_image, n_text);
                let (has_shape, has_image, has_text) = (n_shape > 0, n_image > 0, n_text > 0);

                // 图元数据仅在有 shape 命令时上传：否则空 uniforms 会让 ubo 退化为 4B 占位，
                // 而 shape bind group 要绑 304B——会触发 “binding would overflow buffer size” 验证错。
                let shape_stride = if has_shape {
                    let stride = uniform_stride(&self.ctx.device);
                    // Uniform 打包就地写入复用的暂存 Vec（只扩容不重建），避免逐图元分配。
                    let stride_usize = stride as usize;
                    let draw_size = core::mem::size_of::<DrawUniform>();
                    let need = self.uniforms.len() * stride_usize;
                    if self.uniform_bytes.len() < need {
                        self.uniform_bytes.resize(need, 0);
                    }
                    for (i, u) in self.uniforms.iter().enumerate() {
                        let off = i * stride_usize;
                        self.uniform_bytes[off..off + draw_size]
                            .copy_from_slice(bytemuck::bytes_of(u));
                    }
                    // G0 取证：三段 `write_buffer` 的字节量都记进 `upload_bytes`（G1 合批后
                    // 顶点量不变、但提交次数下降，故本字段配合 `draws` 才读得出收益落点）。
                    self.perf.add_upload(gpu_perf::slice_bytes(&self.vertices[..]));
                    self.stream_vbo.upload(
                        &self.ctx.device,
                        &self.ctx.queue,
                        "huiyu-wgpu-stream-vbo",
                        bytemuck::cast_slice(&self.vertices),
                    );
                    self.perf.add_upload(gpu_perf::slice_bytes(&self.indices[..]));
                    self.stream_ibo.upload(
                        &self.ctx.device,
                        &self.ctx.queue,
                        "huiyu-wgpu-stream-ibo",
                        bytemuck::cast_slice(&self.indices),
                    );
                    self.perf.add_upload(need as u64);
                    let recreated = self.stream_ubo.upload(
                        &self.ctx.device,
                        &self.ctx.queue,
                        "huiyu-wgpu-stream-ubo",
                        &self.uniform_bytes[..need],
                    );
                    // bind group 只绑 ubo，故仅在扩容换了底层 buffer（或首次）时重建。
                    if recreated || self.stream_bind_group.is_none() {
                        self.stream_bind_group = Some(self.ctx.device.create_bind_group(
                            &wgpu::BindGroupDescriptor {
                                label: Some("huiyu-wgpu-raster-bg"),
                                layout: &self.bgl,
                                entries: &[wgpu::BindGroupEntry {
                                    binding: 0,
                                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                        buffer: &self.stream_ubo.buffer,
                                        offset: 0,
                                        size: wgpu::BufferSize::new(
                                            core::mem::size_of::<DrawUniform>() as u64,
                                        ),
                                    }),
                                }],
                            },
                        ));
                    }
                    Some(stride)
                } else {
                    None
                };

                // 图像顶点/索引仅在有 image 命令时上传。
                if has_image {
                    self.perf.add_upload(gpu_perf::slice_bytes(&self.image_vertices[..]));
                    self.stream_img_vbo.upload(
                        &self.ctx.device,
                        &self.ctx.queue,
                        "huiyu-wgpu-stream-img-vbo",
                        bytemuck::cast_slice(&self.image_vertices),
                    );
                    self.perf.add_upload(gpu_perf::slice_bytes(&self.image_indices[..]));
                    self.stream_img_ibo.upload(
                        &self.ctx.device,
                        &self.ctx.queue,
                        "huiyu-wgpu-stream-img-ibo",
                        bytemuck::cast_slice(&self.image_indices),
                    );
                }

                // 文字顶点/索引仅在有 text 命令时上传（atlas bind group 为全帧静态、无需重建）。
                if has_text {
                    self.perf.add_upload(gpu_perf::slice_bytes(&self.text_vertices[..]));
                    self.stream_text_vbo.upload(
                        &self.ctx.device,
                        &self.ctx.queue,
                        "huiyu-wgpu-stream-text-vbo",
                        bytemuck::cast_slice(&self.text_vertices),
                    );
                    self.perf.add_upload(gpu_perf::slice_bytes(&self.text_indices[..]));
                    self.stream_text_ibo.upload(
                        &self.ctx.device,
                        &self.ctx.queue,
                        "huiyu-wgpu-stream-text-ibo",
                        bytemuck::cast_slice(&self.text_indices),
                    );
                }

                // 按提交顺序逐条切管线：图元走 shape、图像走纹理管线（各自 vbo/ibo 重绑 slot0）。
                // 顶点/索引/Uniform 已写进持久缓冲，本趟不再产生任何 GPU 资源分配。
                let stride = shape_stride.unwrap_or(0);
                for cmd in &cmds {
                    match cmd {
                        StreamCmd::Shape(d) => {
                            pass.set_pipeline(&self.pipeline);
                            pass.set_vertex_buffer(0, self.stream_vbo.buffer.slice(..));
                            pass.set_index_buffer(
                                self.stream_ibo.buffer.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            pass.set_scissor_rect(d.scissor.0, d.scissor.1, d.scissor.2, d.scissor.3);
                            pass.set_bind_group(
                                0,
                                self.stream_bind_group.as_ref().unwrap(),
                                &[d.slot * stride],
                            );
                            pass.draw_indexed(d.first_index..d.first_index + d.index_count, 0, 0..1);
                        }
                        StreamCmd::Image(d) => {
                            pass.set_pipeline(&self.image_pipeline);
                            pass.set_vertex_buffer(0, self.stream_img_vbo.buffer.slice(..));
                            pass.set_index_buffer(
                                self.stream_img_ibo.buffer.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            pass.set_scissor_rect(d.scissor.0, d.scissor.1, d.scissor.2, d.scissor.3);
                            pass.set_bind_group(0, &d.entry.bind_group, &[]);
                            pass.draw_indexed(d.first_index..d.first_index + d.index_count, 0, 0..1);
                        }
                        StreamCmd::Text(d) => {
                            pass.set_pipeline(&self.text_pipeline);
                            pass.set_vertex_buffer(0, self.stream_text_vbo.buffer.slice(..));
                            pass.set_index_buffer(
                                self.stream_text_ibo.buffer.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            pass.set_scissor_rect(d.scissor.0, d.scissor.1, d.scissor.2, d.scissor.3);
                            pass.set_bind_group(0, &self.atlas.bind_group, &[]);
                            pass.draw_indexed(d.first_index..d.first_index + d.index_count, 0, 0..1);
                        }
                    }
                }
            }
        }
        // —— 合成趟：把本批 resolve 以 Nearest 1:1 src-over 绘进持久 framebuffer ——
        // 独立于上方 msaa pass（同 encoder 内串行，resolve→采样依赖由 pass 边界隐式建立）。
        // framebuffer load 用 `fb_load`：本帧首趟铺底色、后续趟在既有画面上叠加。
        // 增量帧收窄到本批 scissor 并集（见 [`WgpuRender::composite_scissor`]）：并集之外
        // resolve 恒为透明、src-over 合成是恒等变换，收窄与全屏绘制逐位一致。
        // 取到块外而非块内调用：G0 要把「本批是否真收窄了」记进 `cs=` 字段（纯读，无副作用）。
        let csc = self.composite_scissor();
        if self.sample_count > 1 {
            let bind = self.composite_bind_group.as_ref().unwrap();
            let mut cpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("huiyu-wgpu-composite-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.framebuffer_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations { load: fb_load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            cpass.set_pipeline(&self.composite_pipeline);
            cpass.set_vertex_buffer(0, self.composite_vbo.slice(..));
            cpass.set_index_buffer(self.composite_ibo.slice(..), wgpu::IndexFormat::Uint32);
            cpass.set_bind_group(0, bind, &[]);
            if let Some((x, y, w, h)) = csc {
                cpass.set_scissor_rect(x, y, w, h);
            }
            cpass.draw_indexed(0..6, 0, 0..1);
        }
        // —— G0 分相落账：编码段到此结束（CPU 侧把两条 pass 与全部上传记录进 encoder 的耗时），
        // submit 段单独计时（wgpu 提交本身也是 CPU 工作，GPU 执行异步不计）——
        let encode_us = gpu_perf::perf_us(&t_encode);
        let t_submit = gpu_perf::perf_now(perf_on);
        self.ctx.queue.submit(std::iter::once(encoder.finish()));
        let submit_us = gpu_perf::perf_us(&t_submit);
        // `take()` **无条件**执行（门关时同样要归零，否则计数跨批累积、下一批的读数就把上一批
        // 的 draw/字节算进来，比没有读数更误导）；只有格式化与出日志受门控。
        // 两条 pass = msaa 光栅 + 合成（G3 判据「overlay 帧 `pass_count` 不再翻倍」的基线）。
        let counts = self.perf.take();
        if perf_on {
            tracing::info!(
                "perf|gpu.raster|{}|{}",
                encode_us + submit_us,
                counts.extra(encode_us, submit_us, if self.sample_count == 1 { 1 } else { 2 }, self.sample_count, self.sample_count > 1 && csc.is_some(), self.window_id)
            );
        }

        self.vertices.clear();
        self.indices.clear();
        self.uniforms.clear();
        self.image_vertices.clear();
        self.image_indices.clear();
        self.text_vertices.clear();
        self.text_indices.clear();
        // ⚠ 顺序是复用池能生效的前提：先撤掉命令流对纹理的最后引用，下面两条回收才拿得到
        // 「唯一所有权」（`Arc::strong_count == 1`），否则 `recycle_texture` 会全部拒收、
        // 退化成每帧新建（表现为 M101·G5 的验收计数照涨）。
        // 命令流已在 render_pass 开头整体取走（含滚动帧压制过滤）；必须先放下局部 cmds
        // 对 `Arc<ImageEntry>` 的引用，下面两条回收才能拿到唯一所有权并进复用池。
        drop(cmds);
        self.cmds.clear();
        self.batch_bounds = None;
        let dropped = std::mem::take(&mut self.transient_images);
        for entry in dropped {
            self.recycle_texture(entry);
        }
        // 纹理缓存回收：本批已画完，源像素被上层丢掉的条目再没有复用价值（且地址可能已被
        // 下一帧占用），就地清掉并**把纹理转进复用池**——流式帧于是稳态下不再新建纹理。
        self.prune_dead_images();
        self.pending = false;
        self.rendered = true;
    }

    /// composite 趟的脏区 scissor（G1 优化）：仅在**本帧非首趟**（`rendered=true`，framebuffer
    /// 既有画面有效，load 语义为 Load）且本批确有命令时，收窄到本批命令 scissor 的并集。
    ///
    /// 为什么逐位一致：msaa 趟对透明清底后只在本批命令各自的 scissor 内绘制，resolve 在并集
    /// 之外恒为全透明；composite 是 1:1 src-over 混合，源 alpha=0 处 `dst = src*0 + dst*(1-0)`
    /// 恒等。故把 composite 限制到并集与全屏绘制产出**相同像素**，仅省掉并集之外的帧缓冲写入。
    ///
    /// 返回 `None`（= 全屏，旧行为）的情形：本帧首趟（`LoadOp::Clear` 铺底色，必须整幅铺）、
    /// 本批无命令（resolve 全透明，全屏与收窄等价，取全屏省去并集计算）、旋钮关闭。
    /// `HYGUI_GPU_COMPOSITE_SCISSOR=0` 一键回退全屏合成（wasm 无 env 能力恒启用）。
    fn composite_scissor(&self) -> Option<(u32, u32, u32, u32)> {
        if !Self::composite_scissor_enabled() || !self.rendered || self.cmds.is_empty() {
            return None;
        }
        // 用本批实际落笔包围盒，而非控件未收窄的全屏 scissor。
        let (min_x, min_y, width, height) = self.batch_bounds?;
        let (max_x, max_y) = (min_x + width, min_y + height);
        // 收益门槛：并集未明显小于整幅时收窄不省事，仍回全屏（避免 set_scissor 状态切换空耗）。
        let (fw, fh) = (self.framebuffer_texture.width(), self.framebuffer_texture.height());
        let (ux, uy, uw, uh) = (min_x, min_y, max_x - min_x, max_y - min_y);
        if (uw as u64) * (uh as u64) * 2 >= (fw as u64) * (fh as u64) {
            return None;
        }
        // set_scissor_rect 要求矩形完全落在附件内；cmd scissor 理论已与整幅求交，此处再 clamp 防御。
        let (w, h) = (uw.min(fw.saturating_sub(ux)), uh.min(fh.saturating_sub(uy)));
        if w == 0 || h == 0 {
            return None;
        }
        Some((ux, uy, w, h))
    }

    /// 合成剪裁（**已固化恒启用**，原 `HYGUI_GPU_COMPOSITE_SCISSOR` 环境变量旋钮删除；
    /// wasm/桌面两平台收敛为同一恒真路径）。
    fn composite_scissor_enabled() -> bool {
        true
    }

    /// 建一块至少含 4 字节（wgpu 禁 0 尺寸缓冲）的 mapped-at-creation 缓冲。
    fn make_buffer(&self, label: &str, data: &[u8], extra: wgpu::BufferUsages) -> wgpu::Buffer {
        let mut contents = data.to_vec();
        if contents.is_empty() {
            contents.resize(4, 0);
        }
        use wgpu::util::DeviceExt;
        self.ctx.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(label),
            contents: &contents,
            usage: extra | wgpu::BufferUsages::COPY_DST,
        })
    }

    /// 把框架的字体样式折算为可安全用于 shaping 的 `(Style, CacheKeyFlags)`：请求的倾斜字面
    /// 在当前字体库缺失时退化为 `Style::Normal` + [`CacheKeyFlags::FAKE_ITALIC`]（由 swash 光栅
    /// 阶段 14° 斜切合成），避免 cosmic 候选字面被过滤为空导致 shaping panic（对齐 tiny-skia）。
    fn style_attrs(&self, s: FontStyle) -> (Style, CacheKeyFlags) {
        let want = map_style(s);
        if want == Style::Normal || self.slant_styles.contains(&want) {
            (want, CacheKeyFlags::empty())
        } else {
            (Style::Normal, CacheKeyFlags::FAKE_ITALIC)
        }
    }

    /// 把请求的字体族解析为库中实际存在的族（wgpu 版简化：无 known_families 探测）。
    ///
    /// 逗号回退链取链首，若链首命中 `font_aliases`（`font_util::register_font` 登记的自定义
    /// 字体注册名）则换成库内真实族名；缺失字形的逐字形回退仍由 cosmic-text `FontFallbackIter`
    /// （含 [`HuiyuFallback`]）自动完成。
    fn family_for<'a>(&'a self, requested: &'a str) -> Family<'a> {
        let primary = family_chain(requested).into_iter().next().unwrap_or(requested);
        if let Some(actual) = self.font_aliases.get(&primary.to_ascii_lowercase()) {
            return Family::Name(actual.as_str());
        }
        Family::Name(primary)
    }

    /// 文本宽度测量核心：按字号与可选加粗/斜体/字体族做 cosmic-text shaping，返回逻辑像素宽度。
    /// 带 `(text, size, bold, italic, family)` 缓存，避免重复 shaping（移植自 tiny-skia）。
    fn measure_text_width(&self, text: &str, font_size: f32, bold: bool, italic: bool, family: Option<&str>) -> f32 {
        let cache_key = (text.to_string(), font_size.to_bits(), bold, italic, family.map(|s| s.to_string()));
        if let Some(&w) = self.text_width_cache.lock().unwrap().get(&cache_key) {
            return w;
        }
        let sf = self.scale_factor.max(f32::MIN_POSITIVE);
        let physical_font_size = font_size * sf;
        let metrics = Metrics::new(physical_font_size, physical_font_size * 1.2);
        // G0 取证：缓存命中已在上面 return，走到这里就是**真做了一次 CPU shaping**
        // （G2 判据「连续 60 帧 `Buffer::new` 次数为 0」的测宽路段）。
        self.perf.bump_shape_calls();
        let logical_width = {
            let mut font_system = self.font_system.lock().unwrap();
            let mut buffer = Buffer::new(&mut font_system, metrics);
            let mut buffer = buffer.borrow_with(&mut font_system);
            buffer.set_size(None, None);
            // 常规字重不设 family（对齐 tiny-skia，避免影响 TextArea 等既有测量）；仅按需叠加。
            let mut attrs = Attrs::new();
            if bold {
                attrs = attrs.weight(Weight::BOLD);
            }
            if italic {
                // 经 style_attrs 折算：无真斜体字面时退化为 Normal 字面 + FAKE_ITALIC。
                attrs = attrs.style(self.style_attrs(FontStyle::Italic).0);
            }
            if let Some(fam) = family {
                // 逗号回退链取首选族，自定义字体注册名经 family_for 换成真实族名；缺字回退靠 FontFallbackIter。
                attrs = attrs.family(self.family_for(fam));
            }
            buffer.set_text(text, &attrs, Shaping::Advanced);
            buffer.shape_until_scroll(true);
            let mut max_width = 0.0f32;
            for run in buffer.layout_runs() {
                if run.line_w > max_width {
                    max_width = run.line_w;
                }
            }
            if max_width > 0.0 { max_width } else { (text.len() as f32) * physical_font_size * 0.6 }
        };
        let result = logical_width / sf;
        self.text_width_cache.lock().unwrap().insert(cache_key, result);
        result
    }

    ///  文字绘制：阶段1 CPU shaping 收集字形任务（借 `font_system`），释放借用后阶段2 逐字形
    /// swash 灰度光栅 + 写入 R8 atlas + 发纹理四边形。字形按 `CacheKey`（bin 归零、位置无关）
    /// 跨帧缓存于 [`glyph_cache`]，命中即复用不重栅（滚动/重排零重光栅，满足验收）。
    fn draw_text(&mut self, text: &Text, attr: &DrawAttr) {
        let sf = self.scale_factor.max(f32::MIN_POSITIVE);
        let physical_x = (text.x as f32 * sf) as i32;
        let physical_y = (text.y as f32 * sf) as i32;
        let color = text_premul_color(attr);

        // 裁剪交集（逻辑）→ 物理 scissor：整段文字共用一个 scissor（对齐 tiny-skia clip_rect）。
        let clip_logical = self.clip_for(attr);
        let scissor = match self.scissor_physical(clip_logical.0, clip_logical.1, clip_logical.2, clip_logical.3) {
            Some(s) => s,
            None => return,
        };

        // —— 阶段1：布局收集字形任务，块内释放 font_system 可变借用 ——
        // G0 取证：走到这里必然要付一次 CPU shaping（`Buffer::new` + `shape_until_scroll`），
        // 它是 G2「文本布局缓存」的直接对象（判据：连续 60 帧本计数为 0 或仅新文本首现时有）。
        let layout_key = (text.content.clone(), text.font.family.clone(), text.font.size.to_bits(), map_weight(text.font.weight).0,
                          format!("{:?}", text.font.style), sf.to_bits(), text.max_width.map(|w| (w as f32).to_bits()));
        let cached = self.layout_cache_enabled.then(|| self.text_layout_cache.get(&layout_key).cloned()).flatten();
        let jobs = if let Some(jobs) = cached { jobs } else {
            self.perf.bump_shape_calls();
            let jobs: Vec<(CacheKey, i32, i32)> = {
            let physical_font_size = text.font.size * sf;
            let metrics = Metrics::new(physical_font_size, physical_font_size * 1.2);
            let mut font_system = self.font_system.lock().unwrap();
            let mut buffer = Buffer::new(&mut font_system, metrics);
            let mut buffer = buffer.borrow_with(&mut font_system);
            let max_width = text.max_width.map(|w| w as f32 * sf);
            buffer.set_size(max_width, None);
            let (style, flags) = self.style_attrs(text.font.style);
            // `font-family` 声明为逗号回退链时取首选族（链首经 family_for 消解自定义字体别名）；
            // 缺失字形（emoji / 图标字体）的跨 face 回退仍由 cosmic-text `FontFallbackIter` 自动完成。
            let attrs = Attrs::new()
                .family(self.family_for(&text.font.family))
                .weight(map_weight(text.font.weight))
                .style(style)
                .cache_key_flags(flags);
            buffer.set_text(&text.content, &attrs, Shaping::Advanced);
            buffer.shape_until_scroll(true);
            let mut jobs = Vec::new();
            for run in buffer.layout_runs() {
                let line_y = run.line_y as i32;
                for glyph in run.glyphs {
                    let pg = glyph.physical((0.0, 0.0), 1.0);
                    // bin 归零：字形光栅与亚像素位置解耦 → 滚动/重排命中同一 atlas 项、不重栅。
                    let mut key = pg.cache_key;
                    key.x_bin = SubpixelBin::Zero;
                    key.y_bin = SubpixelBin::Zero;
                    jobs.push((key, pg.x, line_y + pg.y));
                }
            }
            jobs
        };
            let jobs = Arc::new(jobs);
            if self.layout_cache_enabled {
                if self.text_layout_cache.len() >= 4096 { self.text_layout_cache.clear(); }
                self.text_layout_cache.insert(layout_key, jobs.clone());
            }
            jobs
        };

        if jobs.is_empty() {
            return;
        }

        // —— 阶段2：disjoint 字段借用（避免 MutexGuard 借 &self.* 与 push 改 self.* 冲突）——
        let rw = self.width as f32;
        let rh = self.height as f32;
        let (aw, ah) = (self.atlas.width as f32, self.atlas.height as f32);
        let font_system = &self.font_system;
        let swash_cache = &self.swash_cache;
        let queue = &self.ctx.queue;
        let atlas = &mut self.atlas;
        let glyph_cache = &mut self.glyph_cache;
        let text_vertices = &mut self.text_vertices;
        let text_indices = &mut self.text_indices;
        let cmds = &mut self.cmds;
        let ndc = |x: i32, y: i32| [(x as f32 / rw) * 2.0 - 1.0, 1.0 - (y as f32 / rh) * 2.0];
        // 本段文字字形覆盖的物理包围盒并集（循环内不可访问 &mut self，先算极值、循环后 add_damage）。
        let mut dminx = i32::MAX;
        let mut dminy = i32::MAX;
        let mut dmaxx = i32::MIN;
        let mut dmaxy = i32::MIN;
        // G0 取证累计（循环内拿不到 `self`，先攒本地、循环后批量入账）：
        // `new_glyphs` = 字形位图缓存未命中次数；`atlas_bytes` = 这些字形写进 atlas 的覆盖度字节。
        let mut new_glyphs = 0u32;
        let mut atlas_bytes = 0u64;

        for &(key, dx, dy) in jobs.iter() {
            let (origin_x, origin_y) = (physical_x + dx, physical_y + dy);
            let cached = glyph_cache.get(&key).copied();
            let info = if let Some(i) = cached { i } else {
                // 未命中即已付 CPU 光栅代价（`get_image_uncached` 先跑，空字形/atlas 溢出
                // 才回 None），故计数挂在分支入口而非成功路径——漏掉失败的那批会低估。
                new_glyphs += 1;
                let rasterized = {
                    let mut fs = font_system.lock().unwrap();
                    let mut swash = swash_cache.lock().unwrap();
                    ensure_glyph(atlas, queue, &mut swash, &mut fs, key)
                };
                if let Some(info) = rasterized {
                    // atlas 写入量 = 行按 256 对齐的 R8 缓冲（与 `ensure_glyph` 同式）。
                    atlas_bytes += (info.w.next_multiple_of(256) * info.h) as u64;
                    glyph_cache.insert(key, info);
                    info
                } else {
                    // 空字形（空格等）或 atlas 溢出：缓存 w=0 占位，跳过绘制、不重栅。
                    glyph_cache.insert(key, GlyphInfo { x: 0, y: 0, w: 0, h: 0, left: 0, top: 0 });
                    continue;
                }
            };
            if info.w == 0 || info.h == 0 {
                continue;
            }
            // 位图屏幕矩形（物理整数）：左上 = pen + (left, -top)。
            let left = origin_x + info.left;
            let top = origin_y - info.top;
            let right = left + info.w as i32;
            let bottom = top + info.h as i32;
            dminx = dminx.min(left);
            dminy = dminy.min(top);
            dmaxx = dmaxx.max(right);
            dmaxy = dmaxy.max(bottom);
            let (u0, v0) = (info.x as f32 / aw, info.y as f32 / ah);
            let (u1, v1) = ((info.x + info.w) as f32 / aw, (info.y + info.h) as f32 / ah);
            let base = text_vertices.len() as u32;
            text_vertices.push(TextVertex { pos: ndc(left, top), uv: [u0, v0], color });
            text_vertices.push(TextVertex { pos: ndc(right, top), uv: [u1, v0], color });
            text_vertices.push(TextVertex { pos: ndc(right, bottom), uv: [u1, v1], color });
            text_vertices.push(TextVertex { pos: ndc(left, bottom), uv: [u0, v1], color });
            let first_index = text_indices.len() as u32;
            text_indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            cmds.push(StreamCmd::Text(TextCmd { first_index, index_count: 6, scissor }));
        }
        self.perf.add_glyph_new(new_glyphs);
        self.perf.add_atlas_upload(atlas_bytes);
        self.pending = true;
        // 文字实际写入区（字形包围盒并集 ∩ scissor）登记为脏区。
        if dmaxx > dminx && dmaxy > dminy {
            let sx = dminx.max(scissor.0 as i32);
            let sy = dminy.max(scissor.1 as i32);
            let ex = dmaxx.min((scissor.0 + scissor.2) as i32);
            let ey = dmaxy.min((scissor.1 + scissor.3) as i32);
            if ex > sx && ey > sy {
                self.add_damage(sx, sy, ex - sx, ey - sy);
            }
        }
    }
}

/// P2-9 字体回退实现（三个后端同构）：`common_fallback` 返回 [`fallback_font_families`]
/// （CJK → 彩色 emoji → 符号/图标），其余委派平台默认实现。
struct HuiyuFallback;

impl Fallback for HuiyuFallback {
    fn common_fallback(&self) -> &'static [&'static str] {
        fallback_font_families()
    }

    fn forbidden_fallback(&self) -> &'static [&'static str] {
        PlatformFallback.forbidden_fallback()
    }

    fn script_fallback(&self, script: UnicodeScript, locale: &str) -> &'static [&'static str] {
        PlatformFallback.script_fallback(script, locale)
    }
}

/// 把框架字重枚举映射为 cosmic-text 的 `Weight` 常量（对齐 tiny-skia）。
fn map_weight(w: FontWeight) -> Weight {
    match w {
        FontWeight::Thin => Weight::THIN,
        FontWeight::ExtraLight => Weight::EXTRA_LIGHT,
        FontWeight::Light => Weight::LIGHT,
        FontWeight::Normal => Weight::NORMAL,
        FontWeight::Medium => Weight::MEDIUM,
        FontWeight::SemiBold => Weight::SEMIBOLD,
        FontWeight::Bold => Weight::BOLD,
        FontWeight::ExtraBold => Weight::EXTRA_BOLD,
        FontWeight::Black => Weight::BLACK,
    }
}

/// 把框架字体样式枚举映射为 cosmic-text 的 `Style`。
fn map_style(s: FontStyle) -> Style {
    match s {
        FontStyle::Normal => Style::Normal,
        FontStyle::Italic => Style::Italic,
        FontStyle::Oblique => Style::Oblique,
    }
}

/// 文字预乘色（`[f32;4]` 0-1）：纯色取预乘 RGBA；其余（渐变/None/无填充）对齐 tiny-skia
/// 文字取不透明黑（GPU 路径不做渐变文字）。
fn text_premul_color(attr: &DrawAttr) -> [f32; 4] {
    match attr.fill_attr.as_ref().map(|f| &f.color_style) {
        Some(ColorStyle::Color(c)) => {
            let a = c.alpha as f32 / 255.0;
            [
                (c.red as f32 / 255.0) * a,
                (c.green as f32 / 255.0) * a,
                (c.blue as f32 / 255.0) * a,
                a,
            ]
        }
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

/// 首次命中某字形：swash 灰度光栅 → 写入 atlas 新落位 → 返回落位 + side-bearing。
/// cosmic 用 `Format::Alpha`→ `Mask`（单通道覆盖度）或 `Color`（emoji RGBA）；后者取 alpha 作
/// 覆盖度（灰度 AA，放弃彩色/LCD）。空字形（w/h==0）或 atlas 溢出返回 None（调用方缓存占位）。
fn ensure_glyph(
    atlas: &mut Atlas,
    queue: &wgpu::Queue,
    swash: &mut SwashCache,
    font_system: &mut FontSystem,
    key: CacheKey,
) -> Option<GlyphInfo> {
    let image = swash.get_image_uncached(font_system, key)?;
    let (w, h) = (image.placement.width, image.placement.height);
    if w == 0 || h == 0 {
        return None;
    }
    let (ax, ay) = atlas.allocate(w, h)?;
    let bpr = w.next_multiple_of(256);
    let mut buf = vec![0u8; (bpr as usize) * (h as usize)];
    match image.content {
        // Mask：单通道覆盖度（w*h），逐行拷入按 bpr 对齐的 R8 缓冲。
        SwashContent::Mask => {
            let src = w as usize;
            for y in 0..h as usize {
                let s = &image.data[y * src..][..src];
                let d = &mut buf[y * bpr as usize..][..src];
                d.copy_from_slice(s);
            }
        }
        // Color（emoji/位图，RGBA 4 字节/像素）：取 alpha 当覆盖度 → 灰度 AA。
        _ => {
            for y in 0..h as usize {
                for x in 0..w as usize {
                    buf[y * bpr as usize + x] = image.data[(y * w as usize + x) * 4 + 3];
                }
            }
        }
    }
    atlas.write_glyph(WriteGlyphArgs { queue, x: ax, y: ay, w, h, data: &buf, bpr });
    Some(GlyphInfo { x: ax, y: ay, w, h, left: image.placement.left, top: image.placement.top })
}

/// uniform 槽步长：`size_of::<DrawUniform>()` 向上取整到设备最小动态偏移对齐。
fn uniform_stride(device: &wgpu::Device) -> u32 {
    let sz = core::mem::size_of::<DrawUniform>() as u64;
    let align = device.limits().min_uniform_buffer_offset_alignment as u64;
    (sz.div_ceil(align) * align) as u32
}

/// 绘制刷别：纯色（预乘 RGBA）或渐变（色标 + 原始包围盒）。
enum PaintKind<'a> {
    Solid([f32; 4]),
    Gradient(&'a Gradient, (f32, f32, f32, f32)),
}

impl Render for WgpuRender {
    fn draw_shape(&mut self, shape: Shape) {
        // （`opacity`）：本后端是即时分派（不缓冲图元），但仍在入口处把 alpha 烘焙进
        // 图元——与 clip 的 `clip_for(&attr)` 同一处口径，且 `Shape::with_alpha` 只改色标，
        // 下面的 `paint_kind` / 文本取色 / 图像上传三条分支都无需感知 opacity。255 时零开销。
        let alpha = self.alpha_stack.top();
        let shape = if alpha != 255 { shape.with_alpha(alpha) } else { shape };
        match shape {
            Shape::Rectangle(a) => self.draw_rectangle(&a.0, &a.1),
            Shape::Circle(a) => {
                let g = &a.0;
                let (cx, cy, r) = (g.center_x, g.center_y, g.radius);
                let pts = circle_pts(cx, cy, r);
                let path = build_closed(&pts);
                let bbox = (cx - r, cy - r, 2.0 * r, 2.0 * r);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, false, clip);
            }
            Shape::Ellipse(a) => {
                let g = &a.0;
                let (cx, cy) = (g.center.x as f32, g.center.y as f32);
                let (ra, rb) = (g.radius_a, g.radius_b);
                let pts = ellipse_pts(cx, cy, ra, rb);
                let path = build_closed(&pts);
                let bbox = (cx - ra, cy - rb, 2.0 * ra, 2.0 * rb);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, false, clip);
            }
            Shape::EllipseA(a) => {
                let g = &a.0;
                let (x, y, w, h) = (g.x as f32, g.y as f32, g.width as f32, g.height as f32);
                let pts = ellipse_pts(x + w / 2.0, y + h / 2.0, w / 2.0, h / 2.0);
                let path = build_closed(&pts);
                let bbox = (x, y, w, h);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, false, clip);
            }
            Shape::Triangle(a) => {
                let g = &a.0;
                let pts = vec![
                    [g.p1.x as f32, g.p1.y as f32],
                    [g.p2.x as f32, g.p2.y as f32],
                    [g.p3.x as f32, g.p3.y as f32],
                ];
                let path = build_closed(&pts);
                let bbox = bbox_of(&pts);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, false, clip);
            }
            Shape::Polygon(a) => {
                let g = &a.0;
                let pts: Vec<[f32; 2]> =
                    g.points.iter().map(|p| [p.x as f32, p.y as f32]).collect();
                if pts.len() < 3 {
                    return;
                }
                let path = build_closed(&pts);
                let bbox = bbox_of(&pts);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, g.even_odd, clip);
            }
            Shape::Polyline(a) => {
                let g = &a.0;
                let subs: Vec<Vec<[f32; 2]>> = g
                    .subpaths
                    .iter()
                    .map(|s| s.iter().map(|p| [p.x as f32, p.y as f32]).collect())
                    .filter(|s: &Vec<[f32; 2]>| s.len() >= 2)
                    .collect();
                if subs.is_empty() {
                    return;
                }
                let path = build_open(&subs);
                let bbox = bbox_of_subs(&subs);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, g.even_odd, clip);
            }
            Shape::Line(a) => {
                let g = &a.0;
                let subs = vec![vec![
                    [g.p1.x as f32, g.p1.y as f32],
                    [g.p2.x as f32, g.p2.y as f32],
                ]];
                let path = build_open(&subs);
                let bbox = bbox_of_subs(&subs);
                let clip = self.clip_for(&a.1);
                // 与 tiny-skia 一致：Line 几何退化，可见性来自 stroke_attr（width/color 由调用方烘入 attr）。
                self.paint_path(&path, bbox, &a.1, false, clip);
            }
            Shape::Arc(a) => {
                let g = &a.0;
                let (cx, cy) = (g.center.x as f32, g.center.y as f32);
                let r = g.radius as f32;
                let pts = arc_pts(cx, cy, r, g.start_angle, g.end_angle);
                let path = build_open(std::slice::from_ref(&pts));
                let bbox = bbox_of(&pts);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, false, clip);
            }
            Shape::Sector(a) => {
                let g = &a.0;
                let (cx, cy) = (g.center.x as f32, g.center.y as f32);
                let r = g.radius as f32;
                let mut pts = vec![[cx, cy]];
                pts.extend(arc_pts(cx, cy, r, g.start_angle, g.end_angle));
                let path = build_closed(&pts);
                let bbox = (cx - r, cy - r, 2.0 * r, 2.0 * r);
                let clip = self.clip_for(&a.1);
                self.paint_path(&path, bbox, &a.1, false, clip);
            }
            // 文字。逐字形 atlas 采样四边形（CPU shaping + swash 灰度光栅 + GPU 图集）。
            Shape::Text(a) => self.draw_text(&a.0, &a.1),
            // 图像。缓存走 `Shape::Image`（Arc 稳定）；按 Arc 指针+尺寸复用纹理，
            // 并把同一个 Arc 交下去做判活（源释放 ⇒ 条目作废，杜绝地址复用的陈旧命中）。
            Shape::Image(img) => {
                let own = img
                    .clip
                    .as_ref()
                    .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
                let base = self.cur_clip_logical();
                let clip = self.intersect(base, own).unwrap_or(base);
                let key = ImageKey(
                    Arc::as_ptr(&img.data) as usize,
                    img.width,
                    img.height,
                    img.premultiplied,
                    img.alpha,
                );
                self.queue_image(
                    Some(key),
                    Some(&img.data),
                    &img.data,
                    img.width,
                    img.height,
                    (img.dst_x, img.dst_y, img.dst_w, img.dst_h),
                    img.premultiplied,
                    clip,
                    img.alpha,
                );
            }
        }
    }

    fn draw_image(
        &mut self,
        data: &[u8],
        img_width: u32,
        img_height: u32,
        dst_x: f32,
        dst_y: f32,
        dst_w: f32,
        dst_h: f32,
    ) {
        // 动态内容（摄像头帧/回读位图等）逐帧上传、不缓存（key=None），避免同指针内容变化时的陈旧命中。
        // z-order：与相邻 `draw_shape` 同一延迟流、按调用顺序混排（对齐 tiny-skia：直写会被后续 flush 覆盖）。
        let clip = self.cur_clip_logical();
        // 动态位图不建缓存，故直接读当前 alpha 栈（`Shape::Image` 那条路径由
        // `with_alpha` 把系数烘进 `img.alpha`，这里没有 ImageData 可用）。
        let alpha = self.alpha_stack.top();
        self.queue_image(None, None, data, img_width, img_height, (dst_x, dst_y, dst_w, dst_h), false, clip, alpha);
    }

    fn resize(&mut self, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        self.recreate_targets();
        // 旧尺寸的浮层背景快照纹理与新 framebuffer 不同步，一并丢弃（对齐 tiny-skia resize）。
        self.clear_saved_background();
        self.scroll_blit_suppress.clear();
        // 尺寸变化：画面重建，本帧必须整幅重画；buffer 被重建、旧像素不可复用。
        self.rendered = false;
        self.pending = false;
        self.frame_reusable = false;
        self.full_damage = true;
        self.damage.clear();
        self.vertices.clear();
        self.indices.clear();
        self.uniforms.clear();
        self.cmds.clear();
        self.batch_bounds = None;
        self.image_vertices.clear();
        self.image_indices.clear();
        self.text_vertices.clear();
        self.text_indices.clear();
        self.transient_images.clear();
        // DPI/尺寸变化时文本宽度缓存失效（对齐 tiny-skia resize）。
        self.text_width_cache.lock().unwrap().clear();
    }

    /// 调整到新尺寸并保留已光栅化像素：新建 framebuffer 铺底色、把旧画面重叠区原位 copy 回，
    /// 新暴露的右/下条带保持底色（最大化过渡帧无黑，对齐 tiny-skia resize_preserving）。
    /// 经 `mem::replace` 把旧 framebuffer 取出作 copy 源（与新建者不同纹理、无重叠隐患）。
    fn resize_preserving(&mut self, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        // 取旧 framebuffer（连同其视图）作为 copy 源，随后重建尺寸相关目标。
        let old_fb = std::mem::replace(&mut self.framebuffer_texture, dummy_texture(&self.ctx.device));
        self.recreate_targets();
        // 与 resize 同因：旧尺寸的背景快照与滚动压制几何均作废。
        self.clear_saved_background();
        self.scroll_blit_suppress.clear();
        // 重建后 framebuffer 内容未定义：先整帧铺底色（清底 + 空合成），再把旧画面拷回原位。
        self.rendered = false;
        self.pending = false;
        self.flush_shapes();
        let cw = old_fb.width().min(width);
        let ch = old_fb.height().min(height);
        if cw > 0 && ch > 0 {
            let mut enc = self
                .ctx
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("huiyu-wgpu-resize-preserve") });
            enc.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &old_fb,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &self.framebuffer_texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d { width: cw, height: ch, depth_or_array_layers: 1 },
            );
            self.ctx.queue.submit(std::iter::once(enc.finish()));
        }
        // buffer 被重建，本帧需整幅拷贝 + 全量提交；保守标记不可复用，待本次提交后恢复。
        self.frame_reusable = false;
        self.full_damage = true;
        self.damage.clear();
    }

    fn set_scale_factor(&mut self, scale_factor: f32) {
        let changed = (self.scale_factor - scale_factor).abs() > 1e-6;
        self.scale_factor = scale_factor;
        if changed {
            // scale_factor 变化时文本测量缓存失效（对齐 tiny-skia）。
            self.text_width_cache.lock().unwrap().clear();
        }
    }

    fn set_clear_color(&mut self, r: u8, g: u8, b: u8, a: u8) {
        let next = [r, g, b, a];
        if self.clear_rgba != next {
            self.clear_rgba = next;
            // 底色变更（典型：运行时切主题）：此前铺过的底色已过时，本帧整幅提交。
            self.full_damage = true;
        }
    }

    fn clear(&mut self) {
        self.rendered = false;
        self.pending = false;
        // 整幅清空后上一帧画面不存在，直到下次呈现前不可复用；本帧必须全量提交。
        self.frame_reusable = false;
        self.full_damage = true;
        self.damage.clear();
        self.vertices.clear();
        self.indices.clear();
        self.uniforms.clear();
        self.cmds.clear();
        self.batch_bounds = None;
        self.image_vertices.clear();
        self.image_indices.clear();
        self.text_vertices.clear();
        self.text_indices.clear();
        self.transient_images.clear();
        self.clip_stack.clear();
        self.scroll_blit_suppress.clear();
        // G0：上一批未落帧的分相登记一并作废（本帧从空累加器开始，读数不会跨帧串味）。
        self.perf.reset();
    }

    fn clear_rect(&mut self, x: i32, y: i32, width: u32, height: u32) {
        // GPU 区域擦除：以当前裁剪交集为约束，向 framebuffer 发一块不透明底色实心矩形
        // （deferred：与后续图元同批按 cmds 顺序合成，不透明 src-over 即覆盖旧像素=擦除）。
        if width == 0 || height == 0 {
            return;
        }
        let [r, g, b, a] = self.clear_rgba;
        let alpha = a as f32 / 255.0;
        let paint = PaintKind::Solid([
            (r as f32 / 255.0) * alpha,
            (g as f32 / 255.0) * alpha,
            (b as f32 / 255.0) * alpha,
            alpha,
        ]);
        let (x, y, w, h) = (x as f32, y as f32, width as f32, height as f32);
        let verts = [[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        let indices = [0u32, 1, 2, 0, 2, 3];
        let clip = self.cur_clip_logical();
        self.emit(&verts, &indices, None, paint, clip);
    }

    /// 把指定逻辑矩形在 framebuffer 上**擦为全透明**（预乘 RGBA 全 0），对齐
    /// tiny-skia `punch_transparent`——供 Scene3D `z-order=below` 在 2D 层打洞，令先合成的
    /// 3D 从洞穿透显示。与 `clear_rect`（铺底色）不同：本方法用 `Zero/Zero` 混合管线写 alpha=0。
    /// 先落帧（把 pending 图元合成进 framebuffer，使打洞发生在已绘画面之上），再对裁剪交集区
    /// 跑一次立即渲染 pass 擦除；该区登记为脏区交 `take_present_damage` 提交。
    fn punch_transparent(&mut self, x: i32, y: i32, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        // 打洞是对「当前画面」的擦除：先把 pending 图元落到 framebuffer（对齐 save_background 先 flush）。
        self.flush_shapes();
        // 逻辑区 ∩ 当前裁剪栈，再折算物理 scissor；退化则不擦。
        let clip = self.cur_clip_logical();
        let req = (x as f32, y as f32, width as f32, height as f32);
        let inter = match self.intersect(clip, Some(req)) {
            Some(r) => r,
            None => return,
        };
        let (sx, sy, sw, sh) = match self.scissor_physical(inter.0, inter.1, inter.2, inter.3) {
            Some(s) => s,
            None => return,
        };
        if sw == 0 || sh == 0 {
            return;
        }
        self.add_damage(sx as i32, sy as i32, sw as i32, sh as i32);

        // 覆盖 scissor 区的物理像素 quad（`vs_main` 依 resolution 换 NDC）；`Zero/Zero` 混合写 0。
        let (x0, y0) = (sx as f32, sy as f32);
        let (x1, y1) = ((sx + sw) as f32, (sy + sh) as f32);
        let verts: [[f32; 2]; 4] = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        let idx: [u32; 6] = [0, 1, 2, 0, 2, 3];
        let vbo = self.make_buffer("punch-vbo", bytemuck::cast_slice(&verts), wgpu::BufferUsages::VERTEX);
        let ibo = self.make_buffer("punch-ibo", bytemuck::cast_slice(&idx), wgpu::BufferUsages::INDEX);
        let stride = uniform_stride(&self.ctx.device);
        // uniform 仅需 `resolution`（供 vs_main 换 NDC）；num_stops 留 0、色任意（被混合因子清零）。
        let mut uni = <DrawUniform as bytemuck::Zeroable>::zeroed();
        uni.resolution = [self.width as f32, self.height as f32];
        let mut uni_bytes = vec![0u8; stride as usize];
        uni_bytes[..core::mem::size_of::<DrawUniform>()].copy_from_slice(bytemuck::bytes_of(&uni));
        let ubo = self.make_buffer("punch-ubo", &uni_bytes, wgpu::BufferUsages::UNIFORM);
        let bind = self.ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("huiyu-wgpu-punch-bg"),
            layout: &self.bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &ubo,
                    offset: 0,
                    size: wgpu::BufferSize::new(core::mem::size_of::<DrawUniform>() as u64),
                }),
            }],
        });
        let mut enc = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("huiyu-wgpu-punch") });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("huiyu-wgpu-punch-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.framebuffer_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        // Load：保留已 flush 的画面，仅按 scissor 擦除目标矩形。
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.punch_pipeline);
            pass.set_scissor_rect(sx, sy, sw, sh);
            pass.set_vertex_buffer(0, vbo.slice(..));
            pass.set_index_buffer(ibo.slice(..), wgpu::IndexFormat::Uint32);
            pass.set_bind_group(0, &bind, &[0]);
            pass.draw_indexed(0..6, 0, 0..1);
        }
        self.ctx.queue.submit(std::iter::once(enc.finish()));
        // framebuffer 现含本帧已绘画面 + 打洞，后续 deferred 图元应以 Load 叠加（勿再 Clear 铺底）。
        self.rendered = true;
    }

    fn window_id(&self) -> u64 {
        self.window_id
    }

    fn set_window_id(&mut self, id: u64) {
        self.window_id = id;
    }

    fn can_reuse_frame(&self) -> bool {
        self.frame_reusable
    }

    /// 滚动复用：把 framebuffer 中区域 (x,y,w,h) 按 (dx,dy) 原地平移（对齐 tiny-skia）。
    /// framebuffer 保留上一帧画面时才可复用，否则返回 false 交调用方回退全量重绘。
    /// 同源/目标为同一纹理且可能重叠，故经 `scratch_texture` 两趟 copy 跳板规避重叠写危险。
    fn blit_scroll(&mut self, x: i32, y: i32, w: u32, h: u32, dx: f32, dy: f32) -> bool {
        if !self.frame_reusable {
            return false;
        }
        let sf = self.scale_factor;
        let (px, py, pw, ph, pdy) = self.scroll_geom(x, y, w, h, dy);
        let pdx = (dx * sf).round() as i32;
        if pdx == 0 && pdy == 0 {
            return true;
        }
        if px < 0 || py < 0 || pw <= 0 || ph <= 0 {
            return false;
        }
        // 平移改写源/目标两块像素，二者都登记脏区（取并集的保守超集）。
        self.add_damage(px, py, pw, ph);
        self.add_damage(px + pdx, py + pdy, pw, ph);

        // 与 tiny-skia / vello-cpu 同口径：记录命令流前沿，落帧时压制「前沿之前且与
        // blit 源/目标区相交」的冗余命令（典型是祖先面板底色整块重铺），并强制落帧一次
        // 以免被压制的命令跨越 blit 边界留到下一帧。
        let frontier = self.cmds.len();
        self.scroll_blit_suppress.push((frontier, (px, py, pw, ph), (px + pdx, py + pdy, pw, ph)));
        self.pending = true;

        // 目标区 T = R ∩ (R 平移 pd)；源区 S = T 反向平移 pd。越界裁到画布内。
        let (tx1, ty1) = (px.max(px + pdx), py.max(py + pdy));
        let (tx2, ty2) = (
            (px + pw).min(px + pw + pdx).min(self.width as i32),
            (py + ph).min(py + ph + pdy).min(self.height as i32),
        );
        let (sx1, sy1) = (tx1 - pdx, ty1 - pdy);
        let (sw, sh) = (tx2 - tx1, ty2 - ty1);
        if sw <= 0 || sh <= 0 {
            return true;
        }

        // G0 取证：滚动复用的两趟全幅跳板 copy。`ensure_copy_texture` 也在计时段内——首次
        // 滚动会新建一块 framebuffer 同尺寸的 scratch，那笔显存分配同样是本帧付出去的钱。
        let perf_on = gpu_perf::perf_enabled();
        let t_copy = gpu_perf::perf_now(perf_on);
        Self::ensure_copy_texture(&mut self.scratch_texture, &self.ctx.device, self.ctx.format, self.width, self.height);
        let scratch = self.scratch_texture.as_ref().unwrap();
        let mut enc = self
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("huiyu-wgpu-scroll-blit") });
        // 趟①：framebuffer[源区] → scratch[同坐标]（不同纹理，安全）。
        enc.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.framebuffer_texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: sx1 as u32, y: sy1 as u32, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: scratch,
                mip_level: 0,
                origin: wgpu::Origin3d { x: sx1 as u32, y: sy1 as u32, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d { width: sw as u32, height: sh as u32, depth_or_array_layers: 1 },
        );
        // 趟②：scratch[源区] → framebuffer[目标区]（平移 pd）。
        enc.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: scratch,
                mip_level: 0,
                origin: wgpu::Origin3d { x: sx1 as u32, y: sy1 as u32, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: &self.framebuffer_texture,
                mip_level: 0,
                origin: wgpu::Origin3d { x: tx1 as u32, y: ty1 as u32, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d { width: sw as u32, height: sh as u32, depth_or_array_layers: 1 },
        );
        let encode_us = gpu_perf::perf_us(&t_copy);
        let t_submit = gpu_perf::perf_now(perf_on);
        self.ctx.queue.submit(std::iter::once(enc.finish()));
        let submit_us = gpu_perf::perf_us(&t_submit);
        // `bytes` = 两趟 copy 各搬一次搬运区（趟①进 scratch、趟②回 framebuffer）。
        if perf_on {
            tracing::info!(
                "perf|gpu.copy|{}|kind=scroll_blit,encode_us={encode_us},submit_us={submit_us},bytes={},moved={}x{},dy={pdy},win={}",
                encode_us + submit_us,
                (sw as u64 * sh as u64 * 4) * 2,
                sw,
                sh,
                self.window_id,
            );
        }
        true
    }

    /// 报告 [`blit_scroll`](Self::blit_scroll) 本帧位移涉及的物理几何（对齐 tiny-skia），
    /// 供调用方把「未写入、必须补绘」的条带边界算在物理像素网格上。`pdy==0` 或区域无效返回 None。
    fn scroll_blit_geometry(&self, x: i32, y: i32, w: u32, h: u32, dy: f32) -> Option<(i32, i32, i32, i32, i32)> {
        let (px, py, pw, ph, pdy) = self.scroll_geom(x, y, w, h, dy);
        if pw <= 0 || ph <= 0 || pdy == 0 {
            return None;
        }
        Some((px, py, pw, ph, pdy))
    }

    fn flush_shapes(&mut self) {
        if self.pending || !self.rendered {
            self.render_pass();
        }
    }

    fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
        self.measure_text_width(text, font_size, false, false, None)
    }

    fn get_text_width_style(&self, text: &str, font_size: f32, bold: bool, italic: bool) -> f32 {
        self.measure_text_width(text, font_size, bold, italic, None)
    }

    fn get_text_width_font(&self, text: &str, font_size: f32, family: &str, bold: bool, italic: bool) -> f32 {
        self.measure_text_width(text, font_size, bold, italic, Some(family))
    }

    fn render_to_buffer(&mut self, _buffer: &mut [u32]) {
        // GPU 直出不产出 CPU 像素（present 经 frame_texture 走纹理 copy）。
    }

    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32) {
        self.push_clip_f32(x as f32, y as f32, width as f32, height as f32);
    }

    fn push_clip_f32(&mut self, x: f32, y: f32, width: f32, height: f32) {
        let parent = self.cur_clip_logical();
        let req = (x, y, width.max(0.0), height.max(0.0));
        let inter = self.intersect(parent, Some(req)).unwrap_or((x, y, 0.0, 0.0));
        self.clip_stack.push(inter);
    }

    fn pop_clip(&mut self) {
        self.clip_stack.pop();
    }

    fn current_clip(&self) -> Option<(f32, f32, f32, f32)> {
        self.clip_stack.last().copied()
    }

    // ===== （`opacity`）：透明度栈转发（栈本体实现见 `AlphaStack`，三家共用）=====
    fn push_alpha(&mut self, alpha: u8) {
        self.alpha_stack.push(alpha);
    }

    fn pop_alpha(&mut self) {
        self.alpha_stack.pop();
    }

    fn current_alpha(&self) -> u8 {
        self.alpha_stack.top()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    /// 快照当前画面为背景（Overlay 合成）：先落帧（将 pending 图元合成进 framebuffer），
    /// 再把 framebuffer 整幅 copy 到备份纹理。对齐 tiny-skia：`save` 前必须 flush。
    fn save_background(&mut self) {
        let sf = self.scale_factor.max(0.01);
        self.save_background_regions(&[(0.0, 0.0, self.width as f32 / sf, self.height as f32 / sf)]);
    }

    fn save_background_regions(&mut self, regions: &[(f32, f32, f32, f32)]) {
        self.flush_shapes();
        let sf = self.scale_factor;
        let mut previous = std::mem::take(&mut self.background_slots);
        let mut encoder = self.ctx.device.create_command_encoder(&Default::default());
        let t = gpu_perf::perf_now(gpu_perf::perf_enabled());
        let mut bytes = 0u64;
        for &(x, y, w, h) in regions {
            if ![x, y, w, h].iter().all(|n| n.is_finite()) || w <= 0.0 || h <= 0.0 { continue; }
            let x0 = (x * sf).floor().clamp(0.0, self.width as f32) as u32;
            let y0 = (y * sf).floor().clamp(0.0, self.height as f32) as u32;
            let x1 = ((x + w) * sf).ceil().clamp(0.0, self.width as f32) as u32;
            let y1 = ((y + h) * sf).ceil().clamp(0.0, self.height as f32) as u32;
            if x1 <= x0 || y1 <= y0 { continue; }
            let rect = (x0, y0, x1 - x0, y1 - y0);
            let texture = if let Some(i) = previous.iter().position(|(r, _)| r.2 == rect.2 && r.3 == rect.3) {
                previous.swap_remove(i).1
            } else {
                let mut slot = None;
                Self::ensure_copy_texture(&mut slot, &self.ctx.device, self.ctx.format, rect.2, rect.3);
                slot.unwrap()
            };
            encoder.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo { texture: &self.framebuffer_texture, mip_level: 0, origin: wgpu::Origin3d { x: x0, y: y0, z: 0 }, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::Extent3d { width: rect.2, height: rect.3, depth_or_array_layers: 1 });
            bytes += rect.2 as u64 * rect.3 as u64 * 4;
            self.background_slots.push((rect, texture));
        }
        if !self.background_slots.is_empty() {
            self.ctx.queue.submit(std::iter::once(encoder.finish()));
            if gpu_perf::perf_enabled() {
                tracing::info!("perf|gpu.copy|{}|kind=save_bg,bytes={},regions={},win={}", gpu_perf::perf_us(&t), bytes, self.background_slots.len(), self.window_id);
            }
        }
    }

    fn restore_background(&mut self) {
        self.flush_shapes();
        if self.background_slots.is_empty() { return; }
        // 窗口 resize 期间可能残留旧尺寸的槽位：按 (x+w, y+h) 校验是否仍落在当前 framebuffer 内，
        // 越界则丢弃并整幅重画，避免 `copy_texture_to_texture` 触发 wgpu 校验失败。
        let slots = std::mem::take(&mut self.background_slots);
        let mut stale = false;
        let valid: Vec<_> = slots.into_iter().filter(|((x, y, w, h), _)| {
            let ok = *w > 0 && *h > 0
                && x.saturating_add(*w) <= self.width
                && y.saturating_add(*h) <= self.height;
            if !ok { stale = true; }
            ok
        }).collect();
        self.background_slots = valid;
        if stale { self.full_damage = true; }
        if self.background_slots.is_empty() { return; }
        let t = gpu_perf::perf_now(gpu_perf::perf_enabled());
        let mut encoder = self.ctx.device.create_command_encoder(&Default::default());
        let mut bytes = 0u64;
        let mut damage = Vec::new();
        for &((x, y, w, h), ref texture) in &self.background_slots {
            encoder.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyTextureInfo { texture: &self.framebuffer_texture, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
            bytes += w as u64 * h as u64 * 4;
            damage.push((x as i32, y as i32, w as i32, h as i32));
        }
        self.ctx.queue.submit(std::iter::once(encoder.finish()));
        for (x, y, w, h) in damage { self.add_damage(x, y, w, h); }
        if gpu_perf::perf_enabled() {
            tracing::info!("perf|gpu.copy|{}|kind=restore_bg,bytes={},regions={},full_damage={},win={}", gpu_perf::perf_us(&t), bytes, self.background_slots.len(), u8::from(self.full_damage), self.window_id);
        }
    }

    fn has_saved_background(&self) -> bool { !self.background_slots.is_empty() }

    fn clear_saved_background(&mut self) { self.background_slots.clear(); }

    #[cfg(not(target_arch = "wasm32"))]
    fn render_to_rgba(&mut self, dst: &mut Vec<u8>) -> Option<(u32, u32)> {
        match self.read_frame_rgba() {
            Ok(pixels) => { *dst = pixels; Some((self.width, self.height)) }
            Err(e) => { tracing::warn!("GPU readback failed: {}", e); None }
        }
    }

    fn force_full_damage(&mut self) {
        self.full_damage = true;
    }

    /// 归一本帧提交脏区（对齐 tiny-skia `take_frame_damage`）：取出并清空登记，套用同策略——
    /// 首帧/resize/清屏/矩形过多 → `None`（全量）；无脏区且画面可复用 → `Some(空)`（跳过）；
    /// 否则 `Some(rects)`（局部）。末尾标记 framebuffer 已成“上一帧画面”（frame_reusable=true）。
    fn take_present_damage(&mut self) -> Option<Vec<DamageRect>> {
        let full = std::mem::replace(&mut self.full_damage, false);
        let rects: Vec<(i32, i32, i32, i32)> = std::mem::take(&mut self.damage);
        let pw = self.width as i64;
        let ph = self.height as i64;
        // 无任何变化（无脏区、非强制全量、上一帧画面仍可复用）：本帧无需提交。
        if rects.is_empty() && !full && self.frame_reusable {
            self.frame_reusable = true;
            return Some(Vec::new());
        }
        let total_area: i64 = rects.iter().map(|&(_, _, w, h)| (w as i64) * (h as i64)).sum();
        self.frame_reusable = true;
        if full || rects.is_empty() || total_area > pw * ph * 6 / 10 {
            return None;
        }
        let mut out: Vec<DamageRect> = Vec::with_capacity(rects.len());
        for &(rx, ry, rw, rh) in &rects {
            let rx = rx.max(0) as u32;
            let ry = ry.max(0) as u32;
            let rw = (rw.max(0) as u32).min(self.width.saturating_sub(rx));
            let rh = (rh.max(0) as u32).min(self.height.saturating_sub(ry));
            if rw == 0 || rh == 0 {
                continue;
            }
            out.push(DamageRect { x: rx, y: ry, width: rw, height: rh });
        }
        // 全部脏区都落在画布外：保守回退全幅提交。
        if out.is_empty() { None } else { Some(out) }
    }

    fn get_logical_size(&self) -> (f32, f32) {
        (self.logical_w(), self.logical_h())
    }

    fn get_scale_factor(&self) -> f32 {
        self.scale_factor
    }
}

/// 把 4 顶点包围盒（含变换）算轴对齐外接框（逻辑）；供 scissor 求交。变换后仍取四角极值。
fn local_bbox(verts: &[[f32; 2]], transform: Option<&Affine>) -> Option<(f32, f32, f32, f32)> {
    // 直接用逻辑顶点（emit 内再乘 scale）；transform 仅影响物理，裁剪求交用逻辑更稳。
    let _ = transform;
    if verts.is_empty() {
        return None;
    }
    let (mut minx, mut miny) = (f32::MAX, f32::MAX);
    let (mut maxx, mut maxy) = (f32::MIN, f32::MIN);
    for v in verts {
        minx = minx.min(v[0]);
        miny = miny.min(v[1]);
        maxx = maxx.max(v[0]);
        maxy = maxy.max(v[1]);
    }
    Some((minx, miny, maxx - minx, maxy - miny))
}

/// 逻辑点 → 物理像素：先用户变换（若有）再乘 scale。
fn map_pt(transform: Option<&Affine>, sf: f32, x: f32, y: f32) -> [f32; 2] {
    let (lx, ly) = match transform {
        Some(t) => t.map_point(x, y),
        None => (x, y),
    };
    [lx * sf, ly * sf]
}

/// 复制 tiny-skia `linear_endpoints`：沿 `dir` 过包围盒中心求渐变起止（逻辑像素）。
fn gradient_axis(dir: (f32, f32), bounds: (f32, f32, f32, f32)) -> ((f32, f32), (f32, f32)) {
    let (_x, _y, w, h) = bounds;
    let cx = bounds.0 + w / 2.0;
    let cy = bounds.1 + h / 2.0;
    let (mut dx, mut dy) = dir;
    let len = (dx * dx + dy * dy).sqrt();
    if !len.is_finite() || len < 1e-6 {
        dx = 0.0;
        dy = 1.0;
    } else {
        dx /= len;
        dy /= len;
    }
    let half = (dx.abs() * w + dy.abs() * h) / 2.0;
    (
        (cx - dx * half, cy - dy * half),
        (cx + dx * half, cy + dy * half),
    )
}

/// 复制 tiny-skia `build_linear_stops`：`(位置, 预乘色)` 升序，缺省均匀分布，截到 [`MAX_STOPS`]。
/// 位置存于 vec4 的 `.x`（与 WGSL `array<vec4<f32>,N>` 对齐），供 uniform 寻址 16 对齐要求。
fn grad_stops(g: &Gradient) -> (u32, [[f32; 4]; MAX_STOPS], [[f32; 4]; MAX_STOPS]) {
    let n = g.colors.len();
    let mut pairs: Vec<(f32, [f32; 4])> = g
        .colors
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let pos = if g.rates.len() == n {
                g.rates[i].clamp(0.0, 1.0)
            } else if n == 1 {
                0.0
            } else {
                i as f32 / (n as f32 - 1.0)
            };
            let a = c.alpha as f32 / 255.0;
            (
                pos,
                [
                    (c.red as f32 / 255.0) * a,
                    (c.green as f32 / 255.0) * a,
                    (c.blue as f32 / 255.0) * a,
                    a,
                ],
            )
        })
        .collect();
    pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut colors = [[0.0f32; 4]; MAX_STOPS];
    let mut positions = [[0.0f32; 4]; MAX_STOPS];
    let cnt = pairs.len().min(MAX_STOPS);
    for (i, (p, c)) in pairs.into_iter().take(cnt).enumerate() {
        positions[i] = [p, 0.0, 0.0, 0.0];
        colors[i] = c;
    }
    (cnt as u32, colors, positions)
}

/// 采样一段圆弧角点（`a0..a1` 度，圆心 (cx,cy) 半径 r）；r<=0 时不追加。
fn arc_corner(out: &mut Vec<[f32; 2]>, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
    if r <= 0.0 {
        return;
    }
    let seg = 8.0f32;
    for i in 1..=seg as i32 {
        let t = a0 + (a1 - a0) * (i as f32 / seg);
        let rad = t.to_radians();
        out.push([cx + r * rad.cos(), cy + r * rad.sin()]);
    }
}

/// 分段数：依弧长自适应（每 ~2px 一段），钳到 `[8, 256]`。与 tiny-skia `draw_arc` 取段策略一致。
fn seg_for(total: f32, radius: f32) -> usize {
    ((total.abs() * radius / 2.0).ceil() as usize).clamp(8, 256)
}

/// 采样整圆闭合轮廓（不含重复首点）。
fn circle_pts(cx: f32, cy: f32, r: f32) -> Vec<[f32; 2]> {
    let segs = seg_for(std::f32::consts::TAU, r.max(0.0));
    (0..segs)
        .map(|i| {
            let a = std::f32::consts::TAU * (i as f32 / segs as f32);
            [cx + r * a.cos(), cy + r * a.sin()]
        })
        .collect()
}

/// 采样椭圆闭合轮廓。
fn ellipse_pts(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<[f32; 2]> {
    let segs = seg_for(std::f32::consts::TAU, rx.max(ry).max(0.0));
    (0..segs)
        .map(|i| {
            let a = std::f32::consts::TAU * (i as f32 / segs as f32);
            [cx + rx * a.cos(), cy + ry * a.sin()]
        })
        .collect()
}

/// 采样开弧（屏幕坐标 y 向下，与 tiny-skia `draw_arc` 的 `cy - r*sin` 一致）。
fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Vec<[f32; 2]> {
    let total = a1 - a0;
    let segs = seg_for(total, r.max(0.0));
    let step = total / segs as f32;
    let mut v = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let a = a0 + step * i as f32;
        v.push([cx + r * a.cos(), cy - r * a.sin()]);
    }
    v
}

/// 点集轴对齐包围盒（逻辑）。
fn bbox_of(pts: &[[f32; 2]]) -> (f32, f32, f32, f32) {
    if pts.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let (mut minx, mut miny) = (f32::MAX, f32::MAX);
    let (mut maxx, mut maxy) = (f32::MIN, f32::MIN);
    for p in pts {
        minx = minx.min(p[0]);
        miny = miny.min(p[1]);
        maxx = maxx.max(p[0]);
        maxy = maxy.max(p[1]);
    }
    (minx, miny, maxx - minx, maxy - miny)
}

/// 多条子路径合并的轴对齐包围盒。
fn bbox_of_subs(subs: &[Vec<[f32; 2]>]) -> (f32, f32, f32, f32) {
    let flat: Vec<[f32; 2]> = subs.iter().flatten().copied().collect();
    bbox_of(&flat)
}

/// 由闭合点列构建 lyon 路径（单条闭合子路径）。
fn build_closed(pts: &[[f32; 2]]) -> Path {
    let mut b = Path::builder();
    if let Some(first) = pts.first() {
        b.begin(lyon::math::point(first[0], first[1]));
        for p in &pts[1..] {
            b.line_to(lyon::math::point(p[0], p[1]));
        }
        b.end(true);
    }
    b.build()
}

/// 由多条（开）子路径构建 lyon 路径。
fn build_open(subs: &[Vec<[f32; 2]>]) -> Path {
    let mut b = Path::builder();
    for sub in subs {
        if let Some(first) = sub.first() {
            b.begin(lyon::math::point(first[0], first[1]));
            for p in &sub[1..] {
                b.line_to(lyon::math::point(p[0], p[1]));
            }
            b.end(false);
        }
    }
    b.build()
}

/// lyon 填充细分（返回局部顶点 + 索引）。`even_odd` 选奇偶/环绕（缺省环绕对齐 tiny-skia Winding）。
fn fill_tessellate(path: &Path, even_odd: bool) -> (Vec<[f32; 2]>, Vec<u32>) {
    let mut buffers: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
    let mut tess = FillTessellator::new();
    let rule = if even_odd { FillRule::EvenOdd } else { FillRule::NonZero };
    let opts = FillOptions::default().with_fill_rule(rule);
    let ok = tess.tessellate(
        path,
        &opts,
        &mut BuffersBuilder::new(&mut buffers, |v: FillVertex| {
            let p = v.position();
            [p.x, p.y]
        }),
    );
    if ok.is_ok() {
        (buffers.vertices, buffers.indices)
    } else {
        (Vec::new(), Vec::new())
    }
}

/// lyon 描边细分（实线、butt 端点、miter 连接，与 tiny-skia 默认一致）。
/// 宽度在逻辑空间；描边轮廓顶点随后由 `emit` 按 DPI 映射到物理。
fn stroke_tessellate(path: &Path, line_width: f32) -> (Vec<[f32; 2]>, Vec<u32>) {
    let mut buffers: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
    let mut tess = StrokeTessellator::new();
    let opts = StrokeOptions::default().with_line_width(line_width.max(0.1));
    let ok = tess.tessellate(
        path,
        &opts,
        &mut BuffersBuilder::new(&mut buffers, |v: StrokeVertex| {
            let p = v.position();
            [p.x, p.y]
        }),
    );
    if ok.is_ok() {
        (buffers.vertices, buffers.indices)
    } else {
        (Vec::new(), Vec::new())
    }
}

/// 仅用于构造占位（`with_context` 随即 `recreate_targets` 覆盖）：1×1 纹理与视图。
fn dummy_texture(device: &wgpu::Device) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("huiyu-wgpu-dummy"),
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    })
}

fn dummy_view(device: &wgpu::Device) -> wgpu::TextureView {
    dummy_texture(device).create_view(&wgpu::TextureViewDescriptor::default())
}

/// 无头离屏回读测试（像素级验收）：不依赖窗口/surface，直接验证 WGSL 管线是否
/// 把纯色/渐变矩形光栅化进了离屏 resolve 纹理。**cargo check 不编译着色器**，本测试是
/// 无 GUI 环境下拿像素真相的唯一手段（见项目经验：GPU 着色器只有运行期 naga 校验）。
///
/// 通道序：headless 离屏/默认后端在 Windows 上多为 `Bgra8Unorm` → 回读 byte0=B、byte2=R
/// （既有 render3d 回读测试同源约定），故色相断言按 BGRA 解包。
#[cfg(test)]
mod readback_tests {
    use super::*;
    use huiyu_gui_graphics::attr::{FillAttr, StrokeAttr};
    use huiyu_gui_graphics::basic_shape::circle::Circle;
    use huiyu_gui_graphics::basic_shape::image_data::ImageData;
    use huiyu_gui_graphics::basic_shape::point::Point;
    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
    use huiyu_gui_graphics::basic_shape::sector::Sector;
    use huiyu_gui_graphics::basic_shape::triangle::Triangle;
    use huiyu_gui_graphics::shape::ShapeAttr;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::font::Font;
    use huiyu_gui_ui::style::radius::Radius;
    use huiyu_gui_ui::style::unit::Unit;

    /// 无头 `GpuContext`：无 surface 请求 adapter/device。无可用适配器时返回 None（测试 SKIP）。
    fn headless_ctx() -> Option<GpuContext> {
        // G2：同 render3d——按 `WGPU_BACKEND` 选后端，矢量光栅测试也能逐后端复跑。
        let instance = crate::instance_from_env();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .ok()?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("wgpu-raster-test"),
                ..Default::default()
            }))
            .ok()?;
        Some(GpuContext::new(device, queue, wgpu::TextureFormat::Bgra8Unorm))
    }

    /// 落帧 + 回读整幅纹理为 BGRA 字节（行主序，stride=bpr）。
    fn readback(ctx: &GpuContext, src: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
        let bpr = (w * 4).next_multiple_of(256);
        let buf = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rb"),
            size: (bpr as u64) * h as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = ctx.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: src,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bpr),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        ctx.queue.submit(std::iter::once(enc.finish()));

        let slice = buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| { let _ = tx.send(r); });
        ctx.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        rx.recv().unwrap().expect("map");
        let data = slice.get_mapped_range().expect("mapped range").to_vec();
        buf.unmap();
        data
    }

    /// advice #64：与 tiny-skia 同口径，带描边矩形的几何路径内缩半线宽、圆角同步减去内缩量。
    #[test]
    fn stroked_round_rect_insets_path_by_half_stroke_width() {
        let rect = Rectangle::new_with_radius(10, 20, 100, 40, Radius::new_with_same(Unit::Px(6)));
        assert_eq!(
            WgpuRender::inset_rect_for_stroke(&rect, 2.0),
            (11.0, 21.0, 98.0, 38.0, [5.0, 5.0, 5.0, 5.0])
        );
        let (x, _, w, _, _) = WgpuRender::inset_rect_for_stroke(&rect, 1.0);
        assert_eq!((x, w), (10.5, 99.0));
        assert_eq!(
            WgpuRender::inset_rect_for_stroke(&rect, 0.0),
            (10.0, 20.0, 100.0, 40.0, [6.0, 6.0, 6.0, 6.0])
        );
    }

    /// 与 tiny-skia 同口径：文本命令按精确物理行区间与背景对称压制，前沿之后不可误压。
    #[test]
    fn scroll_suppress_applies_to_text_y_span_like_background_rect() {
        let table = vec![(10usize, (0, 40, 100, 40), (0, 36, 100, 40))];
        let text = |y: u32| StreamCmd::Text(TextCmd { first_index: 0, index_count: 6, scissor: (0, y, 100, 20) });
        let shape = |y: u32| StreamCmd::Shape(DrawCmd { first_index: 0, index_count: 6, slot: 0, scissor: (0, y, 100, 20) });
        assert!(super::scroll_cmd_suppressed(&table, 3, &text(36)));
        assert!(!super::scroll_cmd_suppressed(&table, 3, &text(10)));
        assert!(!super::scroll_cmd_suppressed(&table, 10, &text(36)));
        assert!(super::scroll_cmd_suppressed(&table, 3, &shape(40)));
        assert!(!super::scroll_cmd_suppressed(&table, 3, &shape(0)));
    }

    /// 窗口 resize / resize_preserving 必须丢弃旧尺寸背景快照槽，避免 restore 越界 copy。
    #[test]
    fn resize_discards_stale_saved_background_slots() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let mut render = WgpuRender::with_context(ctx, 64, 32);
        render.save_background();
        assert!(render.has_saved_background());
        render.resize(64, 48);
        assert!(!render.has_saved_background(), "resize 必须丢弃旧槽");
        render.restore_background();

        render.save_background_regions(&[(0.0, 0.0, 16.0, 16.0)]);
        render.resize_preserving(48, 32);
        assert!(!render.has_saved_background(), "resize_preserving 必须丢弃旧槽");
        render.restore_background();
    }

    /// 取 (x,y) 像素的 (r,g,b)（Bgra8Unorm：byte0=B、byte2=R）。
    fn px_rgb(data: &[u8], bpr: u32, x: u32, y: u32) -> (u8, u8, u8) {
        let i = (y * bpr + x * 4) as usize;
        (data[i + 2], data[i + 1], data[i])
    }

    fn filled_rect(x: i32, y: i32, w: i32, h: i32, style: ColorStyle) -> Shape {
        Shape::Rectangle(ShapeAttr(
            Rectangle::new(x, y, w, h),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(style)),
        ))
    }

    fn near(c: u8, t: i32) -> bool {
        (c as i32 - t).abs() <= 12
    }

    #[test]
    fn solid_red_rect_over_black_clear() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255); // 不透明黑底
        render.draw_shape(filled_rect(20, 20, 60, 60, ColorStyle::Color(Color::rgb(255, 0, 0))));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 中心 (50,50) 应落在红矩形内：R≈255、G/B≈0（预乘、alpha=255 即直色）。
        let (r, g, b) = px_rgb(&data, bpr, 50, 50);
        assert!(near(r, 255) && near(g, 0) && near(b, 0), "中心应为红，实得 ({r},{g},{b})");
        // 角 (5,5) 在矩形外：应保持 clear 黑。
        let (r, g, b) = px_rgb(&data, bpr, 5, 5);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "角应为黑底，实得 ({r},{g},{b})");
    }

    #[test]
    fn horizontal_gradient_blue_to_red() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        let grad = Gradient::linear((1.0, 0.0), &[(Color::rgb(0, 0, 255), 0.0), (Color::rgb(255, 0, 0), 1.0)]);
        render.draw_shape(filled_rect(0, 0, 100, 100, ColorStyle::Gradient(grad)));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 左 (10,50) 偏蓝，右 (90,50) 偏红。
        let (lr, _lg, lb) = px_rgb(&data, bpr, 10, 50);
        let (rr, _rg, rb) = px_rgb(&data, bpr, 90, 50);
        assert!(lb > 180 && lr < 70, "左侧应偏蓝，实得 rgb({lr},_,{lb})");
        assert!(rr > 180 && rb < 70, "右侧应偏红，实得 rgb({rr},_,{rb})");
    }

    /// `punch_transparent` 把矩形区擦为全透明（RGBA 全 0），区外保持已绘不透明像素。
    /// 验证 Zero/Zero 混合管线确实写 alpha=0（而非铺底色），供 Scene3D `below` 打洞穿透。
    #[test]
    fn punch_transparent_erases_to_alpha_zero() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 满幅不透明红，随后在 (30,30,20,20) 打透明洞。
        render.draw_shape(filled_rect(0, 0, 100, 100, ColorStyle::Color(Color::rgb(255, 0, 0))));
        render.punch_transparent(30, 30, 20, 20);
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 洞内 (35,35)：RGBA 全 0（alpha==0、R==0）。
        let i = (35 * bpr + 35 * 4) as usize;
        assert_eq!(data[i + 3], 0, "洞内 alpha 应为 0");
        assert!(near(data[i + 2], 0), "洞内 R 应被清零，实得 {}", data[i + 2]);
        // 洞外但在红矩形内 (60,60)：保持不透明红。
        let (r, g, b) = px_rgb(&data, bpr, 60, 60);
        let j = (60 * bpr + 60 * 4) as usize;
        assert_eq!(data[j + 3], 255, "洞外 alpha 应仍为 255");
        assert!(near(r, 255) && near(g, 0) && near(b, 0), "洞外应保持红，实得 ({r},{g},{b})");
    }

    #[test]
    fn clip_restricts_painted_area() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 裁剪仅 x∈[0,30)，画满幅绿矩形 → x>=30 应仍为黑底。
        render.push_clip(0, 0, 30, 100);
        render.draw_shape(filled_rect(0, 0, 100, 100, ColorStyle::Color(Color::rgb(0, 255, 0))));
        render.pop_clip();
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        let (r, g, b) = px_rgb(&data, bpr, 10, 50);
        assert!(near(g, 255) && near(r, 0) && near(b, 0), "裁剪内应为绿，实得 ({r},{g},{b})");
        let (r, g, b) = px_rgb(&data, bpr, 60, 50);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "裁剪外应保持黑底，实得 ({r},{g},{b})");
    }

    /// 圆角矩形（走 lyon 分词路径）：角外被圆弧雕空、中内与直边中点仍填充。
    #[test]
    fn rounded_rect_carves_corners() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 矩形 (10,10,80,80)、四角半径 20：左上角弧圆心 (30,30)、半径 20。
        let rect = Rectangle::new_with_radius(10, 10, 80, 80, Radius::new_with_same(Unit::Px(20)));
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            rect,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 0, 0)))),
        )));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 中心 (50,50) 红；上直边中点 (50,12) 红（弧之间的直边仍覆）。
        let (r, _g, _b) = px_rgb(&data, bpr, 50, 50);
        assert!(near(r, 255), "圆角矩形中心应被填充为红，实得 R={r}");
        let (r, _g, _b) = px_rgb(&data, bpr, 50, 12);
        assert!(near(r, 255), "上直边中点应被填充，实得 R={r}");
        // 左上角尖 (12,12)：到圆心 (30,30) 距离≈25.5>20 → 被圆弧雕空 → 保持黑底。
        let (r, g, b) = px_rgb(&data, bpr, 12, 12);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "左上角应被圆角雕空为黑，实得 ({r},{g},{b})");
    }

    /// 圆填充（lyon 圆周多边形）：圆心内红、圆外角黑。
    #[test]
    fn circle_fill_painted() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 圆心 (50,50)、半径 30：圆内 (50,50) 红，圆外 (5,5)（距心≈63>30）黑。
        render.draw_shape(Shape::Circle(ShapeAttr(
            Circle::new(50.0, 50.0, 30.0),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 0, 0)))),
        )));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        let (r, _g, _b) = px_rgb(&data, bpr, 50, 50);
        assert!(near(r, 255), "圆内应被填充为红，实得 R={r}");
        let (r, g, b) = px_rgb(&data, bpr, 5, 5);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "圆外应保持黑底，实得 ({r},{g},{b})");
    }

    /// 描边（无填充）：仅沿矩形轮廓着色，内部不填、边带有颜色。
    #[test]
    fn stroke_only_outlines_shape() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 矩形 (20,20,60,60)、仅描边蓝、line_width=8：路径居中于线，顶边 y=20 覆盖 y∈[16,24]。
        render.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(20, 20, 60, 60),
            DrawAttr::new().stroke_attr(StrokeAttr::new().line_width(8).color_style(ColorStyle::Color(Color::rgb(0, 0, 255)))),
        )));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 顶边中点 (50,20)：蓝；内部中心 (50,50)：未填保持黑。
        let (_r, _g, b) = px_rgb(&data, bpr, 50, 20);
        assert!(near(b, 255), "描边顶边应着蓝，实得 B={b}");
        let (r, g, b) = px_rgb(&data, bpr, 50, 50);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "无填充内部应保持黑底，实得 ({r},{g},{b})");
    }

    /// 三角填充：形内红、形外黑。
    #[test]
    fn triangle_fill_painted() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 三角 (10,90)(90,90)(50,10)，质心≈(50,63) 在内；(10,10) 左上角在外。
        render.draw_shape(Shape::Triangle(ShapeAttr(
            Triangle { p1: Point::new(10, 90), p2: Point::new(90, 90), p3: Point::new(50, 10) },
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 0, 0)))),
        )));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        let (r, _g, _b) = px_rgb(&data, bpr, 50, 63);
        assert!(near(r, 255), "三角内应被填充为红，实得 R={r}");
        let (r, g, b) = px_rgb(&data, bpr, 10, 10);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "三角外应保持黑底，实得 ({r},{g},{b})");
    }

    /// 扇形填充（区别于整圆）：只填 0~90° 模形区，同半径圆内但模形外处不填。
    #[test]
    fn sector_fill_wedge_only() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 圆心 (50,50)、半径 40、角度 0~PI/2（屏幕坐标 y=cy-r*sin）：模形覆右上。
        render.draw_shape(Shape::Sector(ShapeAttr(
            Sector::new(Point::new(50, 50), 40, 0.0, std::f32::consts::FRAC_PI_2),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 0, 0)))),
        )));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 模形内 (65,45)：距心≈15.8<40、角度≈18°∈[0,90] → 红。
        let (r, _g, _b) = px_rgb(&data, bpr, 65, 45);
        assert!(near(r, 255), "扇形模形内应被填充为红，实得 R={r}");
        // 同半径圆内但在模形外 (35,45)：角度≈162°∉[0,90] → 黑。
        let (r, g, b) = px_rgb(&data, bpr, 35, 45);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "扇形模形外应保持黑底，实得 ({r},{g},{b})");
    }

    /// 图像 blit + UV（`Shape::Image` 缓存路径）：2×2 竖分两色（上红下蓝）贴到 (20,20,60,60)，
    /// 上/下半采样命中对应行，验证纹理上传、四边形几何与 uv 方向。
    #[test]
    fn image_blit_uv() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 2×2 RGBA：上排红、下排蓝（不透明）。
        let px = vec![
            255, 0, 0, 255, 255, 0, 0, 255,
            0, 0, 255, 255, 0, 0, 255, 255,
        ];
        let img = ImageData::new(std::sync::Arc::new(px), 2, 2, 20.0, 20.0, 60.0, 60.0);
        render.draw_shape(Shape::Image(img));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 上部 (50,28)：靠近顶 → 红；下部 (50,72)：靠近底 → 蓝。
        let (r, _g, b) = px_rgb(&data, bpr, 50, 28);
        assert!(r > 170 && b < 90, "图像上部应采样红色，实得 ({r},_,{b})");
        let (r, _g, b) = px_rgb(&data, bpr, 50, 72);
        assert!(b > 170 && r < 90, "图像下部应采样蓝色，实得 ({r},_,{b})");
    }

    /// `draw_image` 半透明预乘：alpha=128 纯红叠黑底 → 输出 R≈128（验证 CPU 预乘 + over 混合）。
    #[test]
    fn draw_image_premultiply_over_black() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 4×4 半透明纯红（alpha=128，非预乘）。
        let mut px = Vec::new();
        for _ in 0..16 {
            px.extend_from_slice(&[255, 0, 0, 128]);
        }
        render.draw_image(&px, 4, 4, 20.0, 20.0, 60.0, 60.0);
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 中心 (50,50)：预乘红 over 黑 → R≈128（预乘后 r=255*128/255≈128）。
        let (r, g, b) = px_rgb(&data, bpr, 50, 50);
        assert!((r as i32 - 128).abs() <= 20 && near(g, 0) && near(b, 0), "半透明红 over 黑应得 R≈128，实得 ({r},{g},{b})");
        // 图像外 (5,5) 保持黑底。
        let (r, g, b) = px_rgb(&data, bpr, 5, 5);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "图像外应保持黑底，实得 ({r},{g},{b})");
    }

    /// 文字：白色 "W" 叠黑底 → 字形区应出现被覆盖的亮像素（验证 shaping→swash 灰度光栅
    /// atlas→采样四边形全链路）。全画扫亮像素数（灰度 AA 会有部分覆盖，但笔画核心应达全白）。
    #[test]
    fn text_glyph_paints_coverage() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (120u32, 120u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        let text = Text::new(10, 10, "W".to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), 60.0));
        render.draw_shape(Shape::Text(ShapeAttr(
            text,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255)))),
        )));
        let src = render.frame_texture();
        let bpr = (w * 4).next_multiple_of(256);
        let data = readback(&ctx, &src, w, h);

        // 全画扫描亮像素（文字笔画）：至少若干部位被画白。
        let mut lit = 0usize;
        for y in 0..h {
            for x in 0..w {
                let (r, _g, _b) = px_rgb(&data, bpr, x, y);
                if r > 128 {
                    lit += 1;
                }
            }
        }
        assert!(lit > 20, "白色 W 应在黑底上画出足量亮像素，实得 {lit}");
    }

    ///  save/restore_background：快照 → 叠蓝覆盖 → 恢复回红（验证离屏→备份纹理 copy/回拷）。
    #[test]
    fn save_restore_background_roundtrip() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 首帧铺红矩形并模拟一次 present（flush + take）使 framebuffer 成“上一帧画面”。
        render.draw_shape(filled_rect(20, 20, 60, 60, ColorStyle::Color(Color::rgb(255, 0, 0))));
        let _ = render.take_present_damage();

        render.save_background();
        assert!(render.has_saved_background(), "save 后应标记有快照");
        // 同区叠不透明蓝 → 中心转蓝。
        render.draw_shape(filled_rect(20, 20, 60, 60, ColorStyle::Color(Color::rgb(0, 0, 255))));
        let src = render.frame_texture();
        let data = readback(&ctx, &src, w, h);
        let (r, _g, b) = px_rgb(&data, bpr, 50, 50);
        assert!(b > 170 && r < 90, "叠蓝后中心应蓝，实得 ({r},_,{b})");

        // 恢复快照 → 中心回到红。
        render.restore_background();
        let src = render.frame_texture();
        let data = readback(&ctx, &src, w, h);
        let (r, _g, b) = px_rgb(&data, bpr, 50, 50);
        assert!(r > 170 && b < 90, "restore 后中心应回红，实得 ({r},_,{b})");

        render.clear_saved_background();
        assert!(!render.has_saved_background(), "clear 后应无快照");
    }

    ///  blit_scroll：区域下移 20 物理像素——原红行 [40,60) 移到 [60,80)，(50,70) 转红、(50,50) 转黑。
    #[test]
    fn blit_scroll_shifts_region_down() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 红条带占行 [40,60)。
        render.draw_shape(filled_rect(0, 40, 100, 20, ColorStyle::Color(Color::rgb(255, 0, 0))));
        // 先落帧（flush 合成进 framebuffer）再模拟一次 present（take）：framebuffer 成“上一帧画面”、可复用。
        let _ = render.frame_texture();
        let _ = render.take_present_damage();
        assert!(render.can_reuse_frame(), "present 后应可复用帧");
        assert!(render.blit_scroll(0, 0, 100, 100, 0.0, 20.0), "可复用时 blit 应成功");

        let src = render.frame_texture();
        let data = readback(&ctx, &src, w, h);
        // 下移 20 后：原 [40,60) 红移到 [60,80) → (50,70) 红；(50,50) 源行 30 为黑。
        let (r, _g, b) = px_rgb(&data, bpr, 50, 70);
        assert!(r > 170 && b < 90, "下移后 (50,70) 应红，实得 ({r},_,{b})");
        let (r, _g, b) = px_rgb(&data, bpr, 50, 50);
        assert!(r < 90 && b < 90, "原红区移走后 (50,50) 应黑，实得 ({r},_,{b})");
    }

    /// 滚动帧图元压制：blit 前排队的祖先不透明背景不得盖掉平移后的内容，
    /// blit 后补绘的顶部条带须正常落盘（对齐 tiny-skia / vello-cpu）。
    #[test]
    fn blit_scroll_suppresses_pre_blit_background_and_keeps_post_blit_strip() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        render.draw_shape(filled_rect(4, 4, 16, 8, ColorStyle::Color(Color::rgb(255, 255, 0))));
        let _ = render.frame_texture();
        let _ = render.take_present_damage();
        assert!(render.can_reuse_frame());

        // 第二帧：先排整块黑色祖先背景，再 blit 下移 8px，最后补绘顶部红条带。
        render.draw_shape(filled_rect(0, 0, 100, 100, ColorStyle::Color(Color::rgb(0, 0, 0))));
        assert!(render.blit_scroll(0, 0, 100, 100, 0.0, 8.0));
        render.draw_shape(filled_rect(4, 0, 16, 4, ColorStyle::Color(Color::rgb(255, 0, 0))));
        let src = render.frame_texture();
        let data = readback(&ctx, &src, w, h);

        let (r, g, b) = px_rgb(&data, bpr, 8, 14);
        assert!(r > 170 && g > 170 && b < 90, "平移后的黄色内容不得被 blit 前排队背景盖掉，实得 ({r},{g},{b})");
        let (r, g, b) = px_rgb(&data, bpr, 8, 2);
        assert!(r > 170 && g < 90 && b < 90, "blit 后补绘的红条带必须保留，实得 ({r},{g},{b})");
    }

    ///  resize_preserving：放大宽度到 200，旧画面重叠区原位保留、新暴露右条带为底色。
    #[test]
    fn resize_preserving_keeps_overlap() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 红矩形 (10,10,40,40)：列 [10,50)、行 [10,50)。
        render.draw_shape(filled_rect(10, 10, 40, 40, ColorStyle::Color(Color::rgb(255, 0, 0))));
        // 先落帧合成旧画面、再模拟 present，令 framebuffer 含红像素供 resize_preserving 原位保留。
        let _ = render.frame_texture();
        let _ = render.take_present_damage();

        // 宽度翻倍到 200：旧 100×100 重叠区 copy 回原位，右侧 [100,200) 为底色黑。
        render.resize_preserving(200, 100);
        let nw = 200u32;
        let bpr_n = (nw * 4).next_multiple_of(256);
        let src = render.frame_texture();
        let data = readback(&ctx, &src, nw, h);
        // 重叠区 (30,30) 仍红；新暴露区 (150,50) 为底色黑。
        let (r, _g, b) = px_rgb(&data, bpr_n, 30, 30);
        assert!(r > 170 && b < 90, "重叠区 (30,30) 应保留红，实得 ({r},_,{b})");
        let (r, _g, b) = px_rgb(&data, bpr_n, 150, 50);
        assert!(near(r, 0) && near(b, 0), "新暴露区 (150,50) 应为底色，实得 ({r},_,{b})");
        assert!(!render.can_reuse_frame(), "resize_preserving 后本帧不可复用（buffer 重建）");
        let _ = bpr;
    }

    ///  脏区归一：首帧全量（None）→ 增量小图局部（Some(rects)）→ 空闲帧跳过（Some(空)）。
    #[test]
    fn present_damage_gating() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (100u32, 100u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        // 首帧：构造即 full_damage=true → 全量提交 None，末尾置 reusable=true。
        render.draw_shape(filled_rect(20, 20, 20, 20, ColorStyle::Color(Color::rgb(255, 0, 0))));
        let d = render.take_present_damage();
        assert!(d.is_none(), "首帧应全量提交（None），实得 {d:?}");
        assert!(render.can_reuse_frame(), "present 后应可复用");

        // 增量帧：画一小块（面积远小于 60%）→ 局部 Some(rects)。
        render.draw_shape(filled_rect(60, 60, 10, 10, ColorStyle::Color(Color::rgb(0, 255, 0))));
        let src = render.frame_texture();
        drop(src);
        let d = render.take_present_damage();
        match d {
            Some(rs) => {
                assert!(!rs.is_empty(), "增量帧应返回非空脏区");
                for r in &rs {
                    assert!(r.x < w && r.y < h && r.width > 0 && r.height > 0, "脏矩形须落画布内：{r:?}");
                }
            }
            None => panic!("增量小图应局部提交 Some(rects)，实得 None"),
        }

        // 空闲帧：无新图元 → Some(空)（呈现层据此跳过）。
        let src = render.frame_texture();
        drop(src);
        let d = render.take_present_damage();
        assert!(matches!(d, Some(ref rs) if rs.is_empty()), "空闲帧应 Some(空) 跳过，实得 {d:?}");
    }

    /// 样本中位数（毫秒），抗掉首帧与偶发调度毛刺。
    fn median_ms(samples: &[f64]) -> f64 {
        let mut s = samples.to_vec();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
        s[s.len() / 2]
    }

    /// 造一帧「不透明灰阶、整幅同值」的模拟视频帧：RGB=填充值 v、**A 固定 255**。
    /// 必须显式给满 alpha —— 若把 v 也写进 alpha（均匀填充），得到的是半透明预乘像素，
    /// 经图像合成路径回读会接近纯白（实测 (254,254)），帧内容核对就失去意义。
    fn opaque_frame(v: u8, px: usize) -> Vec<u8> {
        let mut d = vec![0u8; px];
        for c in d.as_chunks_mut::<4>().0 {
            c[0] = v;
            c[1] = v;
            c[2] = v;
            c[3] = 255;
        }
        d
    }

    /// 流式帧**不得**吃到陈旧纹理（M104·S1 已修缺陷的回归钉子，亦即「摄像头预览走
    /// `Surface`」这一推荐的前置条件）。
    ///
    /// 场景按摄像头/视频的真实语义构造：每帧一个**新建** `Arc<Vec<u8>>`、上一帧即弃。分配器
    /// 几乎必然把新帧放回刚释放的地址，旧实现按 `Arc` 地址建键 → 命中上一帧的纹理 → 画历史帧
    /// （实测 7/18 ≈ 39% 采样错帧）。现在的判据是「键相同 **且** 源 Arc 仍存活」，源一释放条目
    /// 即作废，故回读必须逐帧等于本帧填充值。
    ///
    /// 顺带钉住淘汰：判活改造后每帧都会留下一条**新**键（不再挤占同一槽位），若不回收就是
    /// 只涨不落的显存，所以断言 `image_cache` 条目数不随帧数增长。
    #[test]
    fn streaming_frames_never_hit_stale_texture() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (64u32, 64u32);
        let px = (w * h) as usize * 4;
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        for i in 0..24u8 {
            let v = i.wrapping_mul(53);
            let frame = Arc::new(opaque_frame(v, px));
            render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                frame,
                w,
                h,
                0.0,
                0.0,
                w as f32,
                h as f32,
            )));
            render.flush_shapes();
            let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
            let src = render.frame_texture();
            let d = readback(&ctx, &src, w, h);
            let (r, _g, b) = px_rgb(&d, bpr, w / 2, h / 2);
            assert!(
                r.abs_diff(v) <= 2 && b.abs_diff(v) <= 2,
                "第 {i} 帧（填充 {v}）回读得 ({r},_,{b}) ⇒ 画的是历史帧的纹理"
            );
        }
        assert!(
            render.image_cache.len() <= 2,
            "流式帧的缓存条目须随 flush 回收，实得 {} 条",
            render.image_cache.len()
        );
    }

    /// **专钉「查找时判活」这一半**（上一条只能钉住 flush 末尾的批量回收：它的场景跨了
    /// flush，回收已先把死条目清掉，把判活闸整段关掉也照样通过——已实测确认，故单列此条）。
    ///
    /// 构造缺陷成立的完整前提，且**不跨 flush**：同一地址、同一尺寸的两次贴图之间没有落帧，
    /// 于是回收无从介入，唯一的防线就是 [`CachedImage::src`] 的 `strong_count() > 0` 判定。
    /// 地址复用是分配器行为、不是我们能假设的常数，故显式重试逼出复用；实在逼不出（本机
    /// 分配器不回收该块）就只跑正确性、打印跳过说明——不做成会咬人的 flaky 断言。
    #[test]
    fn image_cache_rejects_released_source_at_same_address() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (64u32, 64u32);
        let px = (w * h) as usize * 4;
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);

        // 1) 贴一帧 0x11 并落帧：此刻源仍存活，条目合法留在表内（模拟曲面仍持有上一帧）。
        let old = Arc::new(opaque_frame(0x11, px));
        let old_ptr = Arc::as_ptr(&old) as usize;
        render.draw_shape(Shape::Image(ImageData::new_premultiplied(
            Arc::clone(&old),
            w,
            h,
            0.0,
            0.0,
            w as f32,
            h as f32,
        )));
        render.flush_shapes();
        let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
        // 2) 释放上一帧（曲面换帧即为此），但**不再 flush**——死条目仍留在表里等着被误用。
        drop(old);

        // 3) 取新帧，重试逼分配器把地址还回 old_ptr（键的构成只剩地址，其余字段全同）。
        let mut new = Arc::new(opaque_frame(0x22, px));
        for _ in 0..32 {
            if Arc::as_ptr(&new) as usize == old_ptr {
                break;
            }
            drop(new);
            new = Arc::new(opaque_frame(0x22, px));
        }
        let reused = Arc::as_ptr(&new) as usize == old_ptr;
        assert!(
            !reused || new[0] == 0x22,
            "复用帧的像素应为 0x22，实得 {}",
            new[0]
        );
        let _ = reused; // 只用于下面的说明：无论是否复用，正确性都必须成立。

        // 4) 同批内贴新帧并落帧：无判活闸时这里会命中 0x11 的历史纹理（复用地址即复现）。
        render.draw_shape(Shape::Image(ImageData::new_premultiplied(
            new,
            w,
            h,
            0.0,
            0.0,
            w as f32,
            h as f32,
        )));
        render.flush_shapes();
        let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
        let src = render.frame_texture();
        let d = readback(&ctx, &src, w, h);
        let (r, _g, b) = px_rgb(&d, bpr, w / 2, h / 2);
        if !reused {
            eprintln!("[stale-gate] 本机分配器未复用地址（{old_ptr:#x}），本次仅跑正确性、未真正压到判活闸");
        }
        assert!(
            r.abs_diff(0x22) <= 2 && b.abs_diff(0x22) <= 2,
            "同址新帧应画自己的值 0x22，实得 ({r},_,{b}) ⇒ 命中了已释放源的历史纹理（判活闸失效）"
        );
    }

    /// 判活闸**不得**误伤静态图：同一个 `Arc` 反复贴应稳定命中（表内恒一条、不重传），
    /// 源被释放后的下一次 flush 才把它回收。前者守住命中率不回退，后者守住显存能落地。
    #[test]
    fn static_source_keeps_hitting_image_cache() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (64u32, 64u32);
        let px = (w * h) as usize * 4;
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        let stable = Arc::new(opaque_frame(0x5A, px));
        for _ in 0..6 {
            render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                Arc::clone(&stable),
                w,
                h,
                0.0,
                0.0,
                w as f32,
                h as f32,
            )));
            render.flush_shapes();
            let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
            assert_eq!(render.image_cache.len(), 1, "同一存活 Arc 跨帧应复用，不得累积条目");
        }
        // 源释放 → 下一次 flush 的回收生效（此后那条纹理再没被画过，留着就是纯浪费）。
        drop(stable);
        render.draw_shape(filled_rect(0, 0, 8, 8, ColorStyle::Color(Color::rgb(255, 0, 0))));
        render.flush_shapes();
        let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
        assert_eq!(render.image_cache.len(), 0, "源已释放的条目应在 flush 末尾被回收");
        assert_eq!(render.image_cache_bytes, 0, "回收后字节记账须归零");
    }

    /// 流式帧**不得每帧新建纹理**（M105·P0 同批 / M101·G5 的验收钉子）：
    /// 同尺寸帧连续上屏时，`create_texture` 只该发生在第一帧，其后全部从
    /// [`recycled`](WgpuRender::recycled) 复用池原地覆盖。
    ///
    /// 断言为什么敢写成「总共只建 1 块」而不是「增长变慢」：本用例每帧贴完即释放源，
    /// flush 末尾条目必死、必进池，下一帧必命中同尺寸空闲纹理 —— 这是稳态而非概率。
    ///
    /// **负对照**（证明本条真在咬人）：把 [`image_entry`](Self::image_entry) 里取池的那一步
    /// 换成恒 `None`（即退回改造前每帧新建），本断言在第 2 帧就失败。
    #[test]
    fn streaming_frames_reuse_pooled_textures() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (64u32, 64u32);
        let px = (w * h) as usize * 4;
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);

        let mut creations: Vec<u64> = Vec::new();
        let mut last_v = 0u8;
        for i in 0..20u8 {
            let v = 8 + i * 9;
            last_v = v;
            let frame = Arc::new(opaque_frame(v, px));
            render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                frame,
                w,
                h,
                0.0,
                0.0,
                w as f32,
                h as f32,
            )));
            render.flush_shapes();
            let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
            creations.push(render.image_texture_stats().0);
        }
        // 逐帧增量必须从第 2 帧起全为 0（用增量而不是只看总数，便于失败时指出是哪一帧破功）。
        for i in 1..creations.len() {
            assert_eq!(creations[i], creations[i - 1], "第 {} 帧仍新建了纹理 ⇒ 复用池没接住同尺寸流式帧", i + 1);
        }
        assert_eq!(creations[0], 1, "首帧应恰好新建 1 块纹理（计数口径自证）");
        // 复用**不得**牺牲正确性：原地覆盖后上屏的必须是本帧（与上一条陈旧命中钉子互补）。
        let src = render.frame_texture();
        let d = readback(&ctx, &src, w, h);
        let (r, _g, b) = px_rgb(&d, bpr, w / 2, h / 2);
        assert!(
            r.abs_diff(last_v) <= 2 && b.abs_diff(last_v) <= 2,
            "复用池末帧回读应为本帧值 {last_v}，实得 ({r},_,{b}) ⇒ 覆盖没生效或画了历史帧"
        );
    }

    /// 复用池的**所有权门槛**必须生效：同时存活的两个源不能被塞进同一块纹理。
    ///
    /// 这是本步最容易做错的形态（应用侧解码器常保留 2-3 帧做参考帧/录像，源不会即弃）：
    /// 若 [`recycle_texture`](Self::recycle_texture) 不看 `Arc::strong_count` 就入池，
    /// 后一帧会把前一帧仍在用的纹理涂成自己的像素，于是「画 A 出 B」——且只在两帧同尺寸时发作。
    #[test]
    fn concurrently_live_sources_do_not_share_textures() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (64u32, 64u32);
        let px = (w * h) as usize * 4;
        let bpr = (w * 4).next_multiple_of(256);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);

        let a = Arc::new(opaque_frame(0x11, px));
        let b = Arc::new(opaque_frame(0x22, px));
        let paint = |render: &mut WgpuRender, src: &Arc<Vec<u8>>| {
            render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                Arc::clone(src),
                w,
                h,
                0.0,
                0.0,
                w as f32,
                h as f32,
            )));
            render.flush_shapes();
            let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
            let src_tex = render.frame_texture();
            let d = readback(&ctx, &src_tex, w, h);
            px_rgb(&d, bpr, w / 2, h / 2).0
        };

        assert_eq!(paint(&mut render, &a), 0x11, "A 帧首贴");
        assert_eq!(paint(&mut render, &b), 0x22, "B 帧（A 仍存活）");
        // 关键断言：B 上过屏后再回贴仍存活的 A —— 若 B 复用了 A 的纹理，这里会读到 0x22。
        assert_eq!(paint(&mut render, &a), 0x11, "A 仍存活，纹理不该被 B 原地覆盖掉");
        assert_eq!(paint(&mut render, &b), 0x22, "B 同理");
        assert_eq!(render.image_cache.len(), 2, "两个存活源应各占一条缓存");
        assert!(render.image_texture_stats().0 >= 2, "同尺寸但同时存活的源必须各自建纹理");
    }

    /// 瞬态路径（`Render::draw_image(&[u8])`，非预乘）同样进复用池，且**行 256 对齐的暂存折算**
    /// 在复用后依旧正确（宽 70 → 行 280 字节须补到 512，漏补零就会把上一张图的行尾像素渗进来）。
    #[test]
    fn transient_draw_image_frames_reuse_pool_and_pad_rows() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (70u32, 40u32);
        let px = (w * h) as usize * 4;
        let bpr = (w * 4).next_multiple_of(256);
        assert_ne!(bpr, w * 4, "本用例的前提是行宽天然不对齐，否则钉不到补零逻辑");
        let mut render = WgpuRender::with_context(ctx.clone(), 100, 100);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);

        let mut creations = Vec::new();
        let mut last_v = 0u8;
        for i in 0..8u8 {
            let v = 30 + i * 20;
            last_v = v;
            let data = opaque_frame(v, px);
            render.draw_image(&data, w, h, 0.0, 0.0, w as f32, h as f32);
            render.flush_shapes();
            let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
            creations.push(render.image_texture_stats().0);
        }
        for i in 1..creations.len() {
            assert_eq!(creations[i], creations[i - 1], "第 {} 个瞬态帧仍新建纹理 ⇒ flush 尾的瞬态回收没生效", i + 1);
        }
        let src = render.frame_texture();
        let d = readback(&ctx, &src, w, h);
        let (r, _g, b) = px_rgb(&d, bpr, w / 2, h / 2);
        assert!(
            r.abs_diff(last_v) <= 2 && b.abs_diff(last_v) <= 2,
            "非预乘 + 补零路径末帧应回读 {last_v}，实得 ({r},_,{b})"
        );
    }

    /// **直接钉住入池的所有权门槛**（上一条靠场景间接覆盖，这条是确定性断言）：
    /// 只要外部还持有这张纹理，[`recycle_texture`](Self::recycle_texture) 就必须拒收。
    ///
    /// 为什么单列：这条不依赖分配器行为、不依赖 GPU 时序，把 `Arc::strong_count != 1` 那句
    /// 注释掉就立刻失败（已实测），是复用池唯一「纯逻辑」的钉子。
    #[test]
    fn recycle_refuses_entries_still_referenced() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (32u32, 32u32);
        let mut render = WgpuRender::with_context(ctx.clone(), w, h);
        render.set_scale_factor(1.0);
        let data = opaque_frame(0x40, (w * h) as usize * 4);

        let held = render.acquire_texture(&data, w, h, true, 255);
        assert_eq!(render.image_texture_stats().1, 0, "新建路径不应动池");
        // 仍有第二个持有者 ⇒ 拒收（否则这张纹理会同时属于在用的图和池，下一帧就地覆盖在用的图）。
        render.recycle_texture(Arc::clone(&held));
        assert_eq!(render.image_texture_stats().1, 0, "strong_count>1 的纹理入池 ⇒ 所有权门槛失效");
        // 交出唯一所有权后才收。
        render.recycle_texture(held);
        assert_eq!(render.image_texture_stats().1, 1, "唯一所有权的同尺寸纹理应进池");
        let got = render.take_recycled(w, h).expect("池里应有那块 32×32 纹理");
        assert_eq!(render.image_texture_stats().1, 0, "取用即弹出，池不得再持有");
        assert_eq!((got.width, got.height), (w, h), "池按尺寸精确匹配");
        assert!(render.take_recycled(w, h + 1).is_none(), "尺寸不同不应误复用");
    }

    /// 复用池的**条数上限**必须生效：造一批互不同尺寸的瞬态帧（字节上限咬不到），
    /// 池里最多留 [`RECYCLE_MAX_ENTRIES`] 条，多出来的真释放，而不是无限扣着显存。
    #[test]
    fn recycle_pool_entry_count_is_bounded() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let mut render = WgpuRender::with_context(ctx.clone(), 120, 120);
        render.set_scale_factor(1.0);
        render.set_clear_color(0, 0, 0, 255);
        for i in 0..(RECYCLE_MAX_ENTRIES as u32 + 4) {
            let ih = 16 + i * 4;
            let data = opaque_frame(200, (16 * ih) as usize * 4);
            render.draw_image(&data, 16, ih, 0.0, 0.0, 16.0, ih as f32);
            render.flush_shapes();
            let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
            assert!(
                render.image_texture_stats().1 <= RECYCLE_MAX_ENTRIES,
                "复用池条目越过上限：{} > {}",
                render.image_texture_stats().1,
                RECYCLE_MAX_ENTRIES
            );
        }
    }

    /// **视频/摄像头帧上屏路径实测**（`#[ignore]` 取证工装，历史读数曾归档于仓根建议文档、现已删除）。
    ///
    /// 手动跑（四端任一有 GPU 的机器）：
    /// `cargo test -p huiyu-gui-render-wgpu --release -- --ignored --nocapture perf_probe_gpu_frame_path`
    /// 需指定后端时前缀 `WGPU_BACKEND=vulkan|dx12|gl`（见 `crate::instance_from_env`）。
    ///
    /// 五段口径分别对应「应用侧解码线程交出 RGBA 之后，框架要付的代价」：
    /// 1. `upload_cpu` / `upload_submit` —— 只跑 [`WgpuRender::acquire_texture`]（staging 分配 +
    ///    行 memcpy + `create_texture` + `write_texture` + view/bind_group），绕开缓存，即「每帧
    ///    必重建纹理」的最坏情形（六次的结果都被 `keep` 扣着 ⇒ 复用池必然为空）；`_cpu` 是调用
    ///    返回前的 CPU 段，`_submit` 是 submit + poll 等搬运落地追加的时间，用于判定瓶颈归在
    ///    CPU 拷贝还是 GPU 搬运。
    /// 2. `steady` —— 同一个 `Arc` 反复贴满幅并落帧（静态图语义：按指针命中 `image_cache`）：
    ///    不含上传，只剩「一次落帧的固定开销」（msaa 全幅清底 + 全幅 resolve + 合成）。
    /// 3. `steady_small` —— 同 `steady` 但只贴 1/4 边长矩形、纹理命中缓存：与 `steady` 之差 =
    ///    composite 趟 scissor 收窄真正省下的量（注意 msaa/resolve 两趟仍是全幅，见
    ///    [`WgpuRender::composite_scissor`] 的口径）。用 `HYGUI_GPU_COMPOSITE_SCISSOR=0` 复跑可
    ///    对照关闭收窄后的差异。
    /// 4. `stream` —— 每帧一个新 `Arc`、上一帧即弃（摄像头/视频的真实语义），同时统计
    ///    不同指针数与 `image_cache` 条目数，用于观察「按 Arc 指针做缓存键」在流式帧下的行为，
    ///    并在循环末尾回读像素核对是否被旧地址的**陈旧纹理**顶掉（末帧像素 vs 期望值）。
    /// 5. `stream_small` —— 同流式，但只贴 1/4 边长的矩形：区分「上传量」（由源分辨率决定）
    ///    与「合成量」（随显示矩形缩小）。
    #[test]
    #[ignore = "GPU 取证工装：需可用适配器，手动 --ignored 跑"]
    fn perf_probe_gpu_frame_path() {
        use std::time::Instant;
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        // 顺带记录多平面纹理能力：M104 的 NV12 路线以此为准，不靠依赖版本猜测。
        // ⚠ 分两列打印：`adapter 支持`（硬件/驱动能力）与 `device 已申请`（`request_device` 传了
        // 才为 true）——`headless_ctx` 用默认 DeviceDescriptor，故后者通常为 false 只说明没申请。
        let probe = pollster::block_on(
            crate::instance_from_env().request_adapter(&wgpu::RequestAdapterOptions::default()),
        )
        .ok();
        let (nv12_adapter, name) = match &probe {
            Some(a) => (a.features().contains(wgpu::Features::TEXTURE_FORMAT_NV12), a.get_info().name.clone()),
            None => (false, "<no adapter>".to_string()),
        };
        eprintln!(
            "[gpu-probe] backend={} format={:?} NV12(adapter支持)={} NV12(device已申请)={}",
            name,
            ctx.format,
            nv12_adapter,
            ctx.device.features().contains(wgpu::Features::TEXTURE_FORMAT_NV12),
        );

        const FRAMES: usize = 12;
        for &(w, h) in &[(1280u32, 720u32), (1920u32, 1080u32), (3840u32, 2160u32)] {
            let px = w as usize * h as usize * 4;
            let mut render = WgpuRender::with_context(ctx.clone(), w, h);
            render.set_scale_factor(1.0);
            render.set_clear_color(0, 0, 0, 255);

            // 1) 纯上传（绕缓存）：6 次。CPU 段（staging 分配 + 行 memcpy + 建纹理/视图/绑定）
            //    与 GPU 段（submit + poll 等搬运完成）分开计时，用于判定瓶颈归属。
            let mut cpu: Vec<f64> = Vec::with_capacity(6);
            let mut gpu: Vec<f64> = Vec::with_capacity(6);
            let mut keep: Vec<Arc<ImageEntry>> = Vec::with_capacity(6);
            for i in 0..6usize {
                let data = opaque_frame((i as u8).wrapping_mul(37), px);
                let t = Instant::now();
                keep.push(render.acquire_texture(&data, w, h, true, 255));
                cpu.push(t.elapsed().as_secs_f64() * 1000.0);
                render.ctx.queue.submit([]);
                let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
                gpu.push(t.elapsed().as_secs_f64() * 1000.0 - cpu[i]);
            }
            keep.clear();

            // 2) 稳态（同 Arc 跨帧命中缓存）
            let stable = Arc::new(opaque_frame(0x5A, px));
            let mut steady: Vec<f64> = Vec::with_capacity(FRAMES);
            for _ in 0..FRAMES {
                let t = Instant::now();
                render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                    Arc::clone(&stable),
                    w,
                    h,
                    0.0,
                    0.0,
                    w as f32,
                    h as f32,
                )));
                render.flush_shapes();
                let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
                steady.push(t.elapsed().as_secs_f64() * 1000.0);
            }

            // 先自证管线：稳态（同 Arc 满幅贴 0x5A）后回读画布中心，应当读到 90。
            // 这一步是「回读口径是否成立」的对照——若这里就不是 90，后面的陈旧判定就无从谈起。
            let (sr, _sg, sb) = {
                let src = render.frame_texture();
                let d = readback(&ctx, &src, w, h);
                px_rgb(&d, (w * 4).next_multiple_of(256), w / 2, h / 2)
            };

            // 3) 流式（每帧新 Arc，旧帧即弃）
            // 顺带取「本段新建了几块纹理」：M105·P0 / M101·G5 的验收判据就是这里应接近 0
            //（稳态下同尺寸帧从复用池原地覆盖，不再 create_texture）。
            let creations_before = render.image_texture_stats().0;
            let mut stream: Vec<f64> = Vec::with_capacity(FRAMES);
            let mut ptrs: Vec<usize> = Vec::with_capacity(FRAMES);
            for i in 0..FRAMES {
                let frame = Arc::new(opaque_frame((i as u8).wrapping_mul(41), px));
                ptrs.push(Arc::as_ptr(&frame) as usize);
                let t = Instant::now();
                render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                    frame,
                    w,
                    h,
                    0.0,
                    0.0,
                    w as f32,
                    h as f32,
                )));
                render.flush_shapes();
                let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
                stream.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            // 段 3 结束即取样，确保这个数只反映「满幅流式」而不掺后续小窗/静态段的新建。
            let created_stream = render.image_texture_stats().0 - creations_before;
            // 4) 流式 + 小显示区（4K 源只贴 1/4 边长的矩形）：用于分离「上传量」与「合成量」——
            //    上传由**源分辨率**决定，与显示尺寸无关；合成/裁剪才随显示矩形缩小。
            let mut small: Vec<f64> = Vec::with_capacity(FRAMES);
            for i in 0..FRAMES {
                let frame = Arc::new(opaque_frame((i as u8).wrapping_mul(53), px));
                let t = Instant::now();
                render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                    frame,
                    w,
                    h,
                    0.0,
                    0.0,
                    (w / 4) as f32,
                    (h / 4) as f32,
                )));
                render.flush_shapes();
                let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
                small.push(t.elapsed().as_secs_f64() * 1000.0);
            }

            ptrs.sort_unstable();
            ptrs.dedup();

            // —— 回读核对（必须排在第 5 段之前：keeper 会覆盖小窗取样点）——
            // 满幅流式末帧（填充 0..11 × 41）：中心点只可能被 stream 循环写过（小窗仅覆盖
            // 1/4 矩形），读到非末帧值即证明缓存命中了被释放后复用的旧 Arc 地址（画的是旧帧）。
            let last_stream = ((FRAMES - 1) as u8).wrapping_mul(41);
            // 小窗流式末帧（填充 0..11 × 53）：取样点落在 1/4 矩形内；窗外对照点用于排除
            // 「整幅被同一值涂满」这种取样失效假象。
            let last = ((FRAMES - 1) as u8).wrapping_mul(53);
            let (tr, _tg, tb, r, _g, b, or_, _og, ob) = {
                let src = render.frame_texture();
                let d = readback(&ctx, &src, w, h);
                let rb = (w * 4).next_multiple_of(256);
                let (c0, c1, c2) = px_rgb(&d, rb, w / 2, h / 2);
                let (s0, _s1, s2) = px_rgb(&d, rb, w / 8, h / 8);
                let (o0, _o1, o2) = px_rgb(&d, rb, w * 3 / 4, h * 3 / 4);
                (c0, c1, c2, s0, _s1, s2, o0, _o1, o2)
            };

            // 5) 静态源 + 小显示区（同一个 Arc 反复贴 1/4 矩形）：纹理按指针命中缓存、不重传，
            //    剩下的就是「一次落帧的固定开销」——msaa 全幅清底 + 全幅 resolve + 收窄后的合成。
            //    与 `steady`（满幅）之差即 damage-rect 收窄真正省下的部分。
            let keeper = Arc::new(opaque_frame(0x3C, px));
            let mut steady_small: Vec<f64> = Vec::with_capacity(FRAMES);
            for _ in 0..FRAMES {
                let t = Instant::now();
                render.draw_shape(Shape::Image(ImageData::new_premultiplied(
                    Arc::clone(&keeper),
                    w,
                    h,
                    0.0,
                    0.0,
                    (w / 4) as f32,
                    (h / 4) as f32,
                )));
                render.flush_shapes();
                let _ = render.ctx.device.poll(wgpu::PollType::wait_indefinitely());
                steady_small.push(t.elapsed().as_secs_f64() * 1000.0);
            }
            // keeper 是本轮**新建**的 Arc，却可能落在前面某帧释放后的地址上 → 贴出来的仍是
            // 那帧的旧纹理（实测会读到 53 系列/41 系列的值而非 0x3C）。这是残影的直接形态。
            let kr = {
                let src = render.frame_texture();
                let d = readback(&ctx, &src, w, h);
                px_rgb(&d, (w * 4).next_multiple_of(256), w / 8, h / 8).0
            };
            drop(keeper);

            let stale_stream = tr != last_stream || tb != last_stream;
            let stale_small = r != last || b != last;
            let stale_keeper = kr != 0x3C;
            let stale = stale_stream || stale_small || stale_keeper;

            eprintln!(
                "[gpu-probe] {w}x{h} ({} MB/帧): upload_cpu={:.2}ms upload_submit={:.2}ms steady={:.2}ms steady_small={:.2}ms stream={:.2}ms stream_small={:.2}ms | 流式 {} 帧不同指针={} image_cache={}",
                px / (1024 * 1024),
                median_ms(&cpu),
                median_ms(&gpu),
                median_ms(&steady),
                median_ms(&steady_small),
                median_ms(&stream),
                median_ms(&small),
                FRAMES,
                ptrs.len(),
                render.image_cache.len(),
            );
            let (creations, pool_n, pool_bytes, cache_bytes) = render.image_texture_stats();
            eprintln!(
                "[gpu-probe]   纹理复用: 满幅流式 {FRAMES} 帧新建纹理={created_stream}（步1 验收：稳态应为 0~2）| 收尾合计 新建={creations} 复用池={pool_n}条/{}MB 缓存={}MB",
                pool_bytes / (1024 * 1024),
                cache_bytes / (1024 * 1024),
            );
            // 回读自证：稳态贴不透明 0x5A→期望 (90,90)；满幅流式末帧→期望 ({last_stream})；
            // 小窗流式末帧→期望 ({last})；keeper（新建 Arc、贴同一小窗）→期望 60；
            // 窗外对照点应仍是满幅流式末帧值 ({last_stream})。
            eprintln!(
                "[gpu-probe]   回读: 稳态=({sr},{sb})期望90 | 满幅流式末帧=({tr},{tb})期望{last_stream}{} | 小窗末帧=({r},{b})期望{last}{} | keeper={kr}期望60{} | 窗外=({or_},{ob}){}",
                if stale_stream { " ←陈旧" } else { "" },
                if stale_small { " ←陈旧" } else { "" },
                if stale_keeper { " ←陈旧" } else { "" },
                if stale { " ⇒ 存在陈旧命中" } else { " ⇒ 本轮无陈旧命中" },
            );
        }
    }

    #[test]
    fn m101_batch_and_cache_match_reference_pixels() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: GPU adapter unavailable"); return; };
        let (w, h) = (320, 100);
        let mut reference = WgpuRender::with_context(ctx.clone(), w, h);
        reference.batch_enabled = false;
        reference.layout_cache_enabled = false;
        let mut optimized = WgpuRender::with_context(ctx, w, h);
        fn scene(r: &mut WgpuRender) {
            r.clear();
            for i in 0..24 {
                r.draw_shape(filled_rect(i * 8, 0, 8, 16, ColorStyle::Color(Color::rgb(80, 120, 200))));
            }
            r.draw_shape(Shape::Text(ShapeAttr(Text::new(8, 25, "GPU text cache 0123456789".into()), DrawAttr::new())));
        }
        scene(&mut reference);
        scene(&mut optimized);
        let before = optimized.cmds.len();
        coalesce_commands(&mut optimized.cmds, &optimized.uniforms);
        assert!(before >= optimized.cmds.len() * 5, "draw count: {before} -> {}", optimized.cmds.len());
        assert_eq!(reference.read_frame_rgba().unwrap(), optimized.read_frame_rgba().unwrap());
        for _ in 0..60 {
            optimized.clear();
            optimized.draw_shape(Shape::Text(ShapeAttr(Text::new(8, 25, "GPU text cache 0123456789".into()), DrawAttr::new())));
            assert_eq!(optimized.perf.take().shape_calls, 0, "static layout must not shape again");
            optimized.flush_shapes();
        }
    }

    #[test]
    fn rail_overlay_readback() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: GPU adapter unavailable"); return; };
        for samples in [1, 4] {
            let mut r = WgpuRender::with_context(ctx.clone(), 200, 120);
            r.set_sample_count(samples);
            r.clear();
            r.draw_shape(filled_rect(0, 0, 200, 120, ColorStyle::Color(Color::rgb(240, 242, 245))));
            r.draw_shape(filled_rect(0, 0, 48, 120, ColorStyle::Color(Color::rgb(111, 155, 216))));
            let base = r.read_frame_rgba().unwrap();
            r.take_present_damage();
            r.save_background_regions(&[(0.0, 0.0, 48.0, 120.0), (70.0, 20.0, 50.0, 50.0)]);
            assert_eq!(r.background_slots.len(), 2);
            r.draw_shape(filled_rect(0, 0, 48, 120, ColorStyle::Color(Color::rgba(0, 0, 0, 128))));
            r.draw_shape(filled_rect(70, 20, 50, 50, ColorStyle::Color(Color::rgb(250, 0, 0))));
            let overlay = r.read_frame_rgba().unwrap();
            let i = (60 * 200 + 20) * 4;
            assert!(overlay[i] < base[i] && overlay[i + 2] < base[i + 2], "overlay must darken rail");
            r.take_present_damage();
            r.restore_background();
            assert_eq!(r.read_frame_rgba().unwrap(), base, "restoring both slots must remove every overlay pixel");
            let damage = r.take_present_damage().expect("small restore must stay local");
            assert!(!damage.is_empty());
        }
        eprintln!("PIXEL_PASS rail_overlay_readback samples=1,4");
    }

    #[test]
    fn rail_two_window_readback() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: GPU adapter unavailable"); return; };
        let mut a = WgpuRender::with_context(ctx.clone(), 160, 100);
        let mut b = WgpuRender::with_context(ctx, 240, 140);
        for r in [&mut a, &mut b] {
            r.clear();
            r.draw_shape(filled_rect(0, 0, 48, 100, ColorStyle::Color(Color::rgb(111, 155, 216))));
        }
        let before = b.read_frame_rgba().unwrap();
        a.resize(200, 120);
        a.clear();
        a.draw_shape(filled_rect(0, 0, 80, 120, ColorStyle::Color(Color::rgb(111, 155, 216))));
        assert_eq!(b.read_frame_rgba().unwrap(), before, "resizing A must not change B pixels");
        drop(a);
        assert_eq!(b.read_frame_rgba().unwrap(), before, "closing A must not change B pixels");
        eprintln!("PIXEL_PASS rail_two_window_readback resize_and_close");
    }

    #[test]
    fn shader_premultiply_matches_cpu_for_alpha_and_filtering() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: GPU adapter unavailable"); return; };
        for premul in [false, true] {
            for alpha in [0, 1, 127, 173, 255] {
                let data: Vec<u8> = (0..13 * 9 * 4).map(|i| ((i * 43 + 11) % 256) as u8).collect();
                let mut cpu = WgpuRender::with_context(ctx.clone(), 65, 45);
                cpu.shader_premultiply = false;
                let mut gpu = WgpuRender::with_context(ctx.clone(), 65, 45);
                for r in [&mut cpu, &mut gpu] {
                    r.clear();
                    r.queue_image(None, None, &data, 13, 9, (0.0, 0.0, 65.0, 45.0), premul, (0.0, 0.0, 65.0, 45.0), alpha);
                }
                assert_eq!(cpu.read_frame_rgba().unwrap(), gpu.read_frame_rgba().unwrap(), "premul={premul} alpha={alpha}");
            }
        }
    }

    #[test]
    #[ignore = "4K upload CPU A/B; run explicitly and record hardware/backend"]
    fn m101_stream_300_frame_probe() {
        let ctx = headless_ctx().expect("GPU adapter required for performance evidence");
        let (w, h) = (3840, 2160);
        for shader in [false, true] {
            let mut r = WgpuRender::with_context(ctx.clone(), w, h);
            r.set_sample_count(1);
            r.shader_premultiply = shader;
            let mut timings = Vec::new();
            let mut created_after_warm = 0;
            for frame in 0..310 {
                let value = (frame % 200 + 30) as u8;
                let data = Arc::new([value, 80, 160, 173].repeat(w as usize * h as usize));
                let t = std::time::Instant::now();
                r.clear();
                r.draw_shape(Shape::Image(ImageData::new(data, w, h, 0.0, 0.0, w as f32, h as f32)));
                r.flush_shapes();
                if frame == 9 { created_after_warm = r.image_texture_creations; }
                if frame >= 10 { timings.push(t.elapsed().as_micros()); }
            }
            let steady_created = r.image_texture_creations - created_after_warm;
            assert_eq!(steady_created, 0, "300 fresh Arc frames must reuse image textures");
            timings.sort_unstable();
            let pixels = r.read_frame_rgba().unwrap();
            assert!(pixels[0] > 0, "last frame must be readable");
            eprintln!("M101_STREAM shader={shader} sample_count=1 frames=300 frame={w}x{h} p50_us={} p95_us={} steady_tex_created={steady_created}", timings[149], timings[284]);
        }
    }
}
