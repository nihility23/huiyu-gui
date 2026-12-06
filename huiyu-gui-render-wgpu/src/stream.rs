//! 独立呈现面的「流层」通道（视频 / 摄像头帧绕过 UI 光栅通道的第二条上屏路）。
//!
//! ## 为什么落在呈现层，且落在本 crate
//! [`PresentSurface`](huiyu_gui_graphics::render::PresentSurface) 是「渲染帧 → 屏幕」的抽象，
//! [`GpuPresent`](crate::gpu_present::GpuPresent) 是它在 wgpu 上的实现。高频视频帧要摆脱的是
//! 「每帧都得被 UI 重栅格一遍才上屏」这条链——而这条链的最后一环正是 present：谁持有纹理、
//! 什么时候写像素、与 UI 画面按什么次序合成，都发生在这里。故本模块作为 `GpuPresent` 的能力
//! 扩展（`PresentSurface::stream_hub`），而不是 `Render`/`WgpuRender` 的新接口（论证见仓根
//! `video_advice.md` §6.4、§11.4；旧「用 `Surface` 组件就够了」的口径由 §6 已改为命令双缓冲）。
//!
//! ## 与 UI 通路的关键差异
//! - **不进 msaa→resolve→composite 那条光栅通道**：层自持一张（ring 深度 2 的）纹理，
//!   UI 页面重画、脏区变化都不触碰它；
//! - **生产者不碰 GPU**：[`StreamHandle::push_frame`](huiyu_gui_graphics::render::StreamHandle::push_frame)
//!   只把 CPU 像素放进槽位并递增序号，present 时发现序号变了才 `write_texture`。于是采集 /
//!   解码线程无需 device 归属、无需 `Send` 约束以外的任何协调；
//! - **最新帧优先、允许跳帧**：未被 present 消费的旧槽位直接被新帧覆盖，符合视频语义，
//!   也不会因 UI 卡顿而积压出一串待画帧（对齐 `video_player.rs` 的 `advance` 跳帧口径）。
//!
//! ## 合成次序与「独立」的边界（务必别误读成硬件视频层）
//! swapchain 每次 acquire 的 backbuffer 内容**未定义**（`gpu_present.rs` 模块头的铁律），所以
//! 流层不可能「只刷自己那块区域」——本帧只要提交，UI 画面仍须整幅重建上屏。真正省下的是
//! ①层帧不再走 UI 的 msaa/resolve 全幅重画、②纹理不再每帧重建（只 `write_texture` 原地覆盖）、
//! ③UI 无脏区而层有新帧时能单独唤醒一次 present（反向不成立：UI 重画不会重传层纹理）。
//! 次序：`Clear → below 层 → 2D framebuffer blit（预乘混合）→ above 层`，与 3D 视口合成同构。
//! `below` 层要真能看见，UI 侧必须在该矩形调用过
//! [`Render::punch_transparent`](huiyu_gui_graphics::render::Render::punch_transparent)
//! （Scene3D `z-order=below` 同规则），否则被不透明画面盖住——表现为不可见，不报错。
//!
//! ## 尚未做（P1）
//! 生产者线程直写 GPU 纹理、NV12 多平面 + WGSL 色转（`video_advice.md` §10 步 4）、
//! 框架侧自动为 `below` 层打洞、`Surface` 组件绑线（DSL `stream` 属性）。

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use bytemuck::{Pod, Zeroable};
use huiyu_gui_graphics::render::{StreamHandle, StreamSurface};

use crate::gpu_context::GpuContext;

/// 一层的纹理 ring 深度。
///
/// 2 就够：`queue.write_texture` 与 render pass 提交在 wgpu 里按提交序执行，写「正在被上一帧
/// 采样」的纹理本身合法（只是让拷贝等在前帧之后，形成串行停顿）；ring 到 2 让「写入」与
/// 「显示」通常是两张不同的纹理，把这类停顿从关键路径上摘掉。再深就是纯显存开销
/// （4K 一层 ~33MB），对「最新帧优先」的语义没有额外收益。
const RING_DEPTH: usize = 2;

/// 一个 hub 最多承接的层数。
///
/// 上限存在的理由不是显存（显存已由 [`MAX_SIDE`] 与 ring 深度界定），而是 present 热路径上的
/// 固定开销：每层每帧一次 `write_buffer` + 一次 draw call + 一次锁。真机视频墙之外没人需要
/// 十几路层，超出即返回 `None` 让应用侧回退到 `Surface` 组件通路。
const MAX_LAYERS: usize = 8;

/// 单层允许的边长上限（像素）。超过即拒绝交帧——防把「传错了 stride」渲染成黑块，
/// 更防一张误传的 8K 帧把显存吃穿。
const MAX_SIDE: u32 = 8192;

/// [`LayerUniform`] 的字节数（WGSL 侧同名 struct 逐字段对齐，测试里钉住两侧一致）。
const UNIFORM_BYTES: u64 = 64;

/// 流层 quad 的着色器：把层纹理按 `rect`（物理像素、左上原点）贴进目标画面。
///
/// 无需顶点缓冲：6 个顶点由 `vertex_index` 从单位角点还原成 rect 四角，uv 即角点坐标。
/// 采样用 `textureSampleBaseClampToEdge`（双线性，视频缩放的常规选择），预乘 alpha 直出
/// —— framebuffer 与层纹理同为预乘域，混合状态 `ONE / ONE_MINUS_SRC_ALPHA` 下不透明区覆盖、
/// 半透明区与 UI 叠加。
const LAYER_SHADER: &str = r#"
struct LayerUniforms {
    rect: vec4f,   // 目标矩形：x, y, w, h（物理像素，左上原点）
    view: vec4f,   // 目标尺寸：width, height（物理像素）
    params: vec4f, // .x = 整层不透明度(0-1，当前恒 1)，其余留位
    pad: vec4f,
};

@group(0) @binding(0) var layer_tex: texture_2d<f32>;
@group(0) @binding(1) var layer_samp: sampler;
@group(0) @binding(2) var<uniform> u: LayerUniforms;

struct VOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
};

// 两个三角形的 6 个顶点角点（u 横向、v 纵向，v=0 即纹理首行 = 屏幕上方，无需翻转）。
const CORNERS: array<vec2f, 6> = array<vec2f, 6>(
    vec2f(0.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0),
    vec2f(0.0, 0.0), vec2f(1.0, 1.0), vec2f(0.0, 1.0),
);

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VOut {
    let c = CORNERS[idx];
    let x = u.rect.x + c.x * u.rect.z;
    let y = u.rect.y + c.y * u.rect.w;
    var o: VOut;
    // 物理像素（y 向下）→ NDC（y 向上）；view 尺寸由调用方保证 > 0。
    o.pos = vec4f(x / u.view.x * 2.0 - 1.0, 1.0 - y / u.view.y * 2.0, 0.0, 1.0);
    o.uv = c;
    return o;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4f {
    let c = textureSampleBaseClampToEdge(layer_tex, layer_samp, in.uv);
    return vec4f(c.rgb * u.params.x, c.a * u.params.x);
}
"#;

/// 一层一帧的 uniform（与 WGSL `LayerUniforms` 逐字段同序同宽）。
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LayerUniform {
    rect: [f32; 4],
    view: [f32; 4],
    params: [f32; 4],
    pad: [f32; 4],
}

/// 取锁：中毒也照用。
///
/// 一次 present 里的 panic 不该把后续所有帧的层状态锁打死（表现为「视频从此定格」），
/// 而本模块的状态都是自洽数据（纹理句柄 + 像素 Vec + 序号），带着它继续跑没有 UB 风险。
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// 一层的一块 GPU 纹理 + 其视图与绑定组（绑定组指向该层的 uniform 缓冲）。
struct Slot {
    texture: wgpu::Texture,
    /// 只用于建绑定项后保活（绑定项已引用它），与 `WgpuRender::ImageEntry._view` 同处理。
    _view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
}

/// 一帧待上屏的 CPU 像素（预乘 RGBA8，stride = width*4）。
struct PendingFrame {
    pixels: Vec<u8>,
    width: u32,
    height: u32,
    seq: u64,
}

/// 一层的可变状态（CPU 槽 + GPU ring + 显示矩形）。
struct LayerState {
    /// ring 纹理；尺寸变化时整组重建。
    slots: Vec<Slot>,
    /// 全层共用的 uniform 缓冲（rect 与 ring 无关，各槽绑定组都指向它）。
    uniform: Option<wgpu::Buffer>,
    /// `slots` 对应的帧尺寸；与来帧尺寸不符即重建。
    slot_size: (u32, u32),
    /// 下一次写入的槽位。
    write_idx: usize,
    /// 当前应显示的槽位（`None` = 还没收到过任何帧，什么都不画）。
    active: Option<usize>,
    /// 最新到达、尚未写进纹理的帧。
    pending: Option<PendingFrame>,
    /// 显示矩形（逻辑像素 x, y, w, h）。
    rect: [f32; 4],
    /// `rect` 自上次合成后变过（变了就得刷一帧 present，哪怕没有新像素、UI 也无脏区）。
    rect_dirty: bool,
    /// 已写进纹理的最大序号（防旧帧覆盖新帧）。
    uploaded_seq: u64,
    /// 已受理帧数（[`StreamHandle::seq`]）。
    pushed: u64,
}

impl Default for LayerState {
    fn default() -> Self {
        Self {
            slots: Vec::new(),
            uniform: None,
            slot_size: (0, 0),
            write_idx: 0,
            active: None,
            pending: None,
            rect: [0.0; 4],
            rect_dirty: false,
            uploaded_seq: 0,
            pushed: 0,
        }
    }
}

/// 一层：生产者持有它交帧，present 侧从 hub 遍历到它做上传与合成。
pub struct StreamLayer {
    id: String,
    /// 合成次序：true = 画在 UI 之下（需 UI 打洞），false = 画在 UI 之上。
    below_ui: bool,
    /// 已被 hub 释放（此后交帧一律拒绝、不再合成，纹理随即释放）。
    dropped: AtomicBool,
    state: Mutex<LayerState>,
}

impl StreamLayer {
    fn new(id: &str, below_ui: bool) -> Self {
        Self { id: id.to_string(), below_ui, dropped: AtomicBool::new(false), state: Mutex::new(LayerState::default()) }
    }

    /// 本帧是否有值得一次 present 的变化（新帧到达，或显示矩形变了）。
    fn wants_present(&self) -> bool {
        if self.dropped.load(Ordering::Acquire) {
            return false;
        }
        let st = lock(&self.state);
        st.pending.is_some() || st.rect_dirty
    }

    /// 本层是否已有可显示内容（决定 present 走「整幅 copy」还是「合成 pass」）。
    fn has_content(&self) -> bool {
        !self.dropped.load(Ordering::Acquire) && lock(&self.state).active.is_some()
    }

    /// 把待上传帧写进 ring 纹理（原地覆盖，不新建纹理）。返回是否真的写了像素。
    fn upload(&self, hub: &StreamHub) -> bool {
        let mut st = lock(&self.state);
        // 取走槽位（move 而非借用：下方要同时改 `st` 的 ring 状态）。没取到就是「无新帧」，
        // 仅矩形变了的情况不需要上传纹理。
        let Some(frame) = st.pending.take() else { return false };
        if frame.seq <= st.uploaded_seq {
            // 比已上屏的还旧（同锁内递增，正常不会发生）：丢弃，别让旧帧盖掉新画面。
            return false;
        }
        let (w, h) = (frame.width, frame.height);
        if st.slot_size != (w, h) || st.slots.len() != RING_DEPTH {
            Self::rebuild_slots(hub, &mut st, w, h);
        }
        let idx = st.write_idx % st.slots.len();
        let slot = &st.slots[idx];
        // 行宽 256 对齐：wgpu 的 buffer→texture 拷贝要求 bytes_per_row 是 256 的倍数，
        // 与 `WgpuRender::write_image_pixels` 同一套规则（口径单点在注释里互指）。
        let bpr = (w * 4).next_multiple_of(256);
        let src_bpr = (w * 4) as usize;
        let need = bpr as usize * h as usize;
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(bpr),
            rows_per_image: Some(h),
        };
        let extent = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
        let target = wgpu::TexelCopyTextureInfo {
            texture: &slot.texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        };
        if bpr as usize == src_bpr {
            hub.queue.write_texture(target, &frame.pixels, layout, extent);
        } else {
            // 非对齐宽度（如 1000×600）：借 hub 级暂存补行尾填充位（各层共享，只在容量/行宽
            // 变化时触碰内存，避免每帧一次整幅分配）。
            let mut scratch = lock(&hub.scratch);
            if scratch.len() < need {
                scratch.resize(need, 0);
            }
            let buf = &mut scratch[..need];
            for y in 0..h as usize {
                let s = &frame.pixels[y * src_bpr..][..src_bpr];
                let d = &mut buf[y * bpr as usize..][..src_bpr];
                d.copy_from_slice(s);
                buf[y * bpr as usize + src_bpr..(y + 1) * bpr as usize].fill(0);
            }
            hub.queue.write_texture(target, buf, layout, extent);
        }
        st.uploaded_seq = frame.seq;
        st.active = Some(idx);
        st.write_idx = (idx + 1) % RING_DEPTH;
        true
    }

    /// 按帧尺寸重建 ring 纹理与其绑定组（尺寸变化只发生在换源 / 预览档位切换，非热路径）。
    fn rebuild_slots(hub: &StreamHub, st: &mut LayerState, w: u32, h: u32) {
        let uniform = hub.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("huiyu-stream-uniform"),
            size: UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // `wgpu::Buffer` 自身就是廉价句柄（内部 Arc），各槽绑定组共用它。
        let slots = (0..RING_DEPTH).map(|_| hub.make_slot(&uniform, w, h)).collect::<Vec<_>>();
        st.slots = slots;
        st.uniform = Some(uniform);
        st.slot_size = (w, h);
        st.write_idx = 0;
        // 尺寸换了，旧 active 索引虽仍在范围内，但内容已随重建清空——置空防画出一张未定义纹理。
        st.active = None;
    }

    /// 把本层矩形换算成物理像素并写进 uniform（**必须在开 render pass 之前**调用）。
    ///
    /// 为什么拆成「写 uniform」与「画」两步：`queue.write_buffer` 会在调用点立即产生一次
    /// 提交，若把它放进正在录制的 pass 里，就等于「正在被本 pass 读取的缓冲，同时被一次更早
    /// 的队列写覆盖」——wgpu 按提交序执行，语义上还成立，但把跨提交的数据竞争塞进了热路径，
    /// 换个后端/版本就是难查的花屏。故 present 一律先 `prepare` 后 `composite`。
    fn prepare(&self, hub: &StreamHub, scale: f32, target_w: u32, target_h: u32) {
        if self.dropped.load(Ordering::Acquire) {
            return;
        }
        let mut st = lock(&self.state);
        // 本轮矩形已经被「应用」（写进 uniform，或明确不适用：还没收到帧 / 尺寸退化），脏标志
        // 都得落。留着它会让此后每一次 present 都被判成「有变化」，把 damage-skip 优化整个
        // 窗口期废掉——层里的矩形是存下来的、不是锁存的，下一帧自然还会用同一个值。
        st.rect_dirty = false;
        if st.active.is_none() {
            return;
        }
        let Some(uniform) = st.uniform.as_ref() else { return };
        let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let Some((x, y, w, h)) = Self::physical_rect(&st.rect, s, target_w, target_h) else { return };
        let u = LayerUniform {
            rect: [x, y, w, h],
            view: [target_w as f32, target_h as f32, 0.0, 0.0],
            params: [1.0, 0.0, 0.0, 0.0],
            pad: [0.0; 4],
        };
        hub.queue.write_buffer(uniform, 0, bytemuck::bytes_of(&u));
    }

    /// 逻辑矩形 → 物理像素矩形（左上原点，y 向下），顺带裁到目标画面内。
    /// 退化（宽或高 ≤ 0、整块出屏）返回 `None` = 本帧不必画。
    fn physical_rect(rect: &[f32; 4], scale: f32, target_w: u32, target_h: u32) -> Option<(f32, f32, f32, f32)> {
        // 数值先过一遍有限性检查：布局里出现过 NaN（如未初始化的 scale）时，
        // `clamp` 会原样放行 NaN，到 GPU 上就是整层消失或全屏乱，不如这里拦下。
        if !rect.iter().all(|v| v.is_finite()) {
            return None;
        }
        let x = (rect[0] * scale).round().clamp(0.0, target_w as f32);
        let y = (rect[1] * scale).round().clamp(0.0, target_h as f32);
        let w = (rect[2] * scale).round().max(0.0).min(target_w as f32 - x);
        let h = (rect[3] * scale).round().max(0.0).min(target_h as f32 - y);
        if w <= 0.0 || h <= 0.0 {
            return None;
        }
        Some((x, y, w, h))
    }

    /// 把本层画进 `pass`（无内容 / 矩形退化时静默跳过）。与 [`prepare`](Self::prepare) 必须
    /// 传同一组 `scale/target_*`，否则 uniform 与可见性判定会错位。
    fn draw(&self, hub: &StreamHub, pass: &mut wgpu::RenderPass, scale: f32, target_w: u32, target_h: u32) {
        if self.dropped.load(Ordering::Acquire) {
            return;
        }
        let st = lock(&self.state);
        // `active` 与 `uniform` 同生同灭（见 `rebuild_slots` / `release`），此处只需查 active。
        let Some(active) = st.active else { return };
        let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let Some(slot) = st.slots.get(active) else { return };
        if Self::physical_rect(&st.rect, s, target_w, target_h).is_none() {
            return;
        }
        pass.set_pipeline(&hub.pipeline);
        pass.set_bind_group(0, &slot.bind_group, &[]);
        pass.draw(0..6, 0..1);
    }

    /// 释放 GPU 资源（保留 CPU 槽语义：句柄还活着，但不再有内容可画）。
    fn release(&self) {
        self.dropped.store(true, Ordering::Release);
        let mut st = lock(&self.state);
        st.slots.clear();
        st.uniform = None;
        st.slot_size = (0, 0);
        st.active = None;
        st.pending = None;
    }
}

impl StreamHandle for StreamLayer {
    fn push_frame(&self, rgba: &[u8], width: u32, height: u32) -> bool {
        if self.dropped.load(Ordering::Acquire) {
            return false;
        }
        if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
            return false;
        }
        let need = (width as usize) * (height as usize) * 4;
        if rgba.len() < need {
            return false;
        }
        let mut st = lock(&self.state);
        // 序号在锁内递增：两个生产者并发交帧时，槽里留下的必然是序号更大的那帧（否则
        // 「后写进槽的旧帧」会盖掉新帧，画面倒退一帧）。
        st.pushed += 1;
        let seq = st.pushed;
        st.pending = Some(PendingFrame { pixels: rgba.to_vec(), width, height, seq });
        true
    }

    fn set_rect(&self, x: f32, y: f32, width: f32, height: f32) {
        if self.dropped.load(Ordering::Acquire) {
            return;
        }
        let mut st = lock(&self.state);
        // 数值不变就不置脏：布局每帧重算的页面上，「每帧都 set 同一个矩形」不该演变成
        // 「每帧都强制一次 present」——那会把增量渲染省下的提交全赔回去。
        let next = [x, y, width, height];
        if st.rect != next {
            st.rect = next;
            st.rect_dirty = true;
        }
    }

    fn seq(&self) -> u64 {
        lock(&self.state).pushed
    }
}

/// [`GpuPresent`](crate::gpu_present::GpuPresent) 的流层注册表：一份 pipeline + 若干层。
pub struct StreamHub {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// 层 quad 管线（采样层纹理、预乘混合写入 swapchain 格式）。
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    layers: Mutex<Vec<Arc<StreamLayer>>>,
    /// 行宽非 256 倍数时的上传暂存（各层共享）。
    scratch: Mutex<Vec<u8>>,
}

impl StreamHub {
    /// 由呈现面已有的 [`GpuContext`] 建表（管线尺寸无关，全生命周期只建一次）。
    pub fn new(ctx: &GpuContext) -> Arc<Self> {
        let shader = ctx.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("huiyu-stream-layer"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(LAYER_SHADER)),
        });
        let bgl = ctx.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("huiyu-stream-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES),
                    },
                    count: None,
                },
            ],
        });
        // 双线性：层纹理通常要缩放到显示矩形（1080p 帧贴进 640×360 的播放器窗口是常态）。
        let sampler = ctx.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("huiyu-stream-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let layout = ctx.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("huiyu-stream-layout"),
            bind_group_layouts: &[Some(&bgl)],
            ..Default::default()
        });
        let pipeline = ctx.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("huiyu-stream-pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: ctx.format,
                    // 预乘 alpha（层纹理与 framebuffer 同域）：不透明处覆盖、半透明处与 UI 混合。
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Arc::new(Self {
            device: ctx.device.clone(),
            queue: ctx.queue.clone(),
            pipeline,
            bgl,
            sampler,
            layers: Mutex::new(Vec::new()),
            scratch: Mutex::new(Vec::new()),
        })
    }

    /// 建一块 `w×h` 的 RGBA8 ring 纹理 + 视图 + 绑定项（绑定项共用同一 uniform 缓冲）。
    fn make_slot(&self, uniform: &wgpu::Buffer, w: u32, h: u32) -> Slot {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("huiyu-stream-texture"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("huiyu-stream-bg"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: uniform.as_entire_binding() },
            ],
        });
        Slot { texture, _view: view, bind_group }
    }

    /// 有内容的层数。为 0 时 present 可以继续走廉价的原「整幅 copy」路径（零回归关键判据）。
    pub fn active_count(&self) -> usize {
        lock(&self.layers).iter().filter(|l| l.has_content()).count()
    }

    /// 已登记的层数（含尚无内容的，诊断与测试用）。
    pub fn layer_count(&self) -> usize {
        lock(&self.layers).len()
    }

    /// 把各层待上传帧写进纹理；返回是否发生实际上传（插桩用）。
    pub fn upload(&self) -> bool {
        let layers = lock(&self.layers);
        let mut any = false;
        for layer in layers.iter() {
            any |= layer.upload(self);
        }
        any
    }

    /// 刷新各层的显示矩形 uniform（**开 render pass 之前**调，理由见 [`StreamLayer::prepare`]）。
    /// 上下两侧的层一并处理：present 里 pass 会先后画两侧，uniform 必须都已就位。
    pub fn prepare(&self, scale: f32, target_w: u32, target_h: u32) {
        let layers = lock(&self.layers);
        for layer in layers.iter() {
            layer.prepare(self, scale, target_w, target_h);
        }
    }

    /// 把某一侧（`below` = 画在 UI 之下 / 之上）的层合成进 `pass`。
    ///
    /// 目标尺寸 `target_w/h` 为物理像素、`scale` 为 DPI 比例（逻辑 → 物理的换算因子）。
    /// 本方法是 present 与 headless 回读测试的**同一入口**：测试传离屏纹理的视图，
    /// 生产传 swapchain 帧纹理的视图，像素真相因此可被自动断言（不依赖真机肉眼）。
    pub fn composite(
        &self,
        pass: &mut wgpu::RenderPass,
        scale: f32,
        target_w: u32,
        target_h: u32,
        below: bool,
    ) {
        let layers = lock(&self.layers);
        for layer in layers.iter() {
            if layer.below_ui != below {
                continue;
            }
            layer.draw(self, pass, scale, target_w, target_h);
        }
    }
}

impl StreamSurface for StreamHub {
    fn acquire_layer(&self, id: &str, below_ui: bool) -> Option<Arc<dyn StreamHandle>> {
        let mut layers = lock(&self.layers);
        if let Some(existing) = layers.iter().find(|l| l.id == id) {
            if existing.below_ui != below_ui {
                // 语义相反的复用直接拒绝：默默返回一个「画在 UI 之上」的层去满足
                // `below_ui=true` 的请求，比返回 None 难查得多（画面被盖住但一切正常）。
                tracing::warn!("stream_hub: 层 {id} 已按 below_ui={} 建过，拒绝复用", existing.below_ui);
                return None;
            }
            return Some(existing.clone());
        }
        if layers.len() >= MAX_LAYERS {
            tracing::warn!("stream_hub: 层数已达上限 {MAX_LAYERS}，acquire_layer({id}) 失败");
            return None;
        }
        let layer = Arc::new(StreamLayer::new(id, below_ui));
        layers.push(layer.clone());
        Some(layer)
    }

    fn drop_layer(&self, id: &str) {
        let mut layers = lock(&self.layers);
        if let Some(pos) = layers.iter().position(|l| l.id == id) {
            let layer = layers.remove(pos);
            layer.release();
        }
    }

    /// 本帧是否有「只因为层里有新数据」而必须提交的理由。既服务 present 的无脏区跳过判定，
    /// 也服务 core **渲染门**（`app.rs::render_dirty_window`）——后者据此在「UI 零脏组件」时
    /// 依然放行一次提交，否则静止页面上的层帧永远送不到屏（trait 侧语义见
    /// [`StreamSurface::has_pending`]）。
    ///
    /// 一次短锁遍历、无分配：每帧两次（渲染门一次、present 内一次）的开销可忽略，
    /// 层数又被 [`MAX_LAYERS`] 钉在 8。
    fn has_pending(&self) -> bool {
        lock(&self.layers).iter().any(|l| l.wants_present())
    }
}

// wasm32 下 wgpu 的 Device/Queue/Texture/Buffer 含 `Rc<..>` → 原生 `!Send + !Sync`，而
// `StreamSurface`/`StreamHandle` 要求二者。`wasm32-unknown-unknown` 单线程、无真并发，补
// `unsafe impl` 是 Sound 的（对齐 `WgpuRender`、`GpuPresent` 既有先例）。
#[cfg(target_arch = "wasm32")]
unsafe impl Send for StreamHub {}
#[cfg(target_arch = "wasm32")]
unsafe impl Sync for StreamHub {}
#[cfg(target_arch = "wasm32")]
unsafe impl Send for StreamLayer {}
#[cfg(target_arch = "wasm32")]
unsafe impl Sync for StreamLayer {}

/// 无头离屏回读测试：把层合成进一张离屏 `RENDER_ATTACHMENT` 纹理再读回像素，验证
/// 「矩形换算 / DPI 比例 / 纹理朝向 / 预乘混合 / 上下次序 / 脏标志」这些**光靠 check 永远
/// 查不出来**的行为（WGSL 只在运行期由 naga 校验，见 `wgpu_render::readback_tests` 同注）。
///
/// 关键在测试与生产走**同一入口链**：`upload → prepare → composite`，与
/// [`GpuPresent::present`](crate::gpu_present::GpuPresent) 里的调用序逐字对应，故不存在
/// 「测试通过但 present 少调一步」的盲区。
///
/// 负对照已实测（改动即红，证明断言不是摆设）：关掉层管线混合 → 8 个像素用例全红；把 `composite`
/// 的 `below_ui` 过滤反向 → 次序用例红；把 `prepare` 的清脏位改成「仅有内容时才清」→ 两个
/// damage-skip 用例红。
///
/// 通道序沿用本 crate 既有约定：headless 默认 `Bgra8Unorm` → byte0=B、byte2=R。工装按仓内
/// 惯例（`wgpu_render::readback_tests`、`render3d`）各测试模块自带一份，避免跨模块耦合。
#[cfg(test)]
mod stream_tests {
    use super::*;

    /// 无头 `GpuContext`；无可用适配器时返 `None`（用例打 SKIP 而非 fail）。
    fn headless_ctx() -> Option<GpuContext> {
        let instance = crate::instance_from_env();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .ok()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("stream-test"),
            ..Default::default()
        }))
        .ok()?;
        Some(GpuContext::new(device, queue, wgpu::TextureFormat::Bgra8Unorm))
    }

    /// 回读整幅纹理为 BGRA 字节（行主序，stride=bpr）。
    fn readback(ctx: &GpuContext, src: &wgpu::Texture, w: u32, h: u32) -> Vec<u8> {
        let bpr = (w * 4).next_multiple_of(256);
        let buf = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stream-rb"),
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

    /// 回读缓冲的行宽（同样 256 对齐，与 `readback` 内部口径一致）。
    fn row_bytes(w: u32) -> u32 {
        (w * 4).next_multiple_of(256)
    }

    /// 取 (x,y) 像素 RGBA（Bgra8Unorm：byte0=B、byte2=R）。
    fn px(data: &[u8], bpr: u32, x: u32, y: u32) -> (u8, u8, u8, u8) {
        let i = (y * bpr + x * 4) as usize;
        (data[i + 2], data[i + 1], data[i], data[i + 3])
    }

    fn near(a: u8, b: i32) -> bool {
        (a as i32 - b).abs() <= 20
    }

    /// 纯色预乘 RGBA8 帧。
    fn solid(w: u32, h: u32, rgba: [u8; 4]) -> Vec<u8> {
        let mut out = Vec::with_capacity((w as usize) * (h as usize) * 4);
        for _ in 0..(w as usize) * (h as usize) {
            out.extend_from_slice(&rgba);
        }
        out
    }

    /// 上下两色带帧（各占一半行）：用于钉住「纹理首行 = 屏幕上方」的朝向约定。
    fn banded(w: u32, h: u32, top: [u8; 4], bottom: [u8; 4]) -> Vec<u8> {
        let mut out = Vec::with_capacity((w as usize) * (h as usize) * 4);
        for y in 0..h {
            let row = if y < h / 2 { top } else { bottom };
            for _ in 0..w {
                out.extend_from_slice(&row);
            }
        }
        out
    }

    /// 合成哪一侧的层（present 里 `below`/`above` 是两次独立调用，测试须能分别驱动）。
    enum Sides {
        Below,
        Above,
        Both,
    }

    /// 一次「层合成 → 回读」：完整复刻 present 的调用序（`upload → prepare → 开 pass → composite`）。
    fn composite_offscreen(
        ctx: &GpuContext,
        hub: &StreamHub,
        w: u32,
        h: u32,
        scale: f32,
        clear: wgpu::Color,
        sides: Sides,
    ) -> Vec<u8> {
        hub.upload();
        hub.prepare(scale, w, h);
        let target = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stream-target"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut enc = ctx.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stream-test-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
            if matches!(sides, Sides::Below | Sides::Both) {
                hub.composite(&mut pass, scale, w, h, true);
            }
            if matches!(sides, Sides::Above | Sides::Both) {
                hub.composite(&mut pass, scale, w, h, false);
            }
        }
        ctx.queue.submit(std::iter::once(enc.finish()));
        readback(ctx, &target, w, h)
    }

    const OPAQUE_BLACK: wgpu::Color = wgpu::Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    const OPAQUE_RED: wgpu::Color = wgpu::Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
    const GREEN: [u8; 4] = [0, 255, 0, 255];

    /// Rust `LayerUniform` 与 WGSL `LayerUniforms` 的字节数必须逐字段对齐：4 个 vec4f = 64。
    /// 结构一旦漂移（加字段漏对齐 / 少一个 vec4f），GPU 侧读到错位的 rect 会表现为「层画到
    /// 别处」而非编译错误——故在无需 GPU 的用例里先钉死尺寸。
    ///
    /// 只钉尺寸不钉对齐：Rust 侧 `[f32; 4]` 对齐是 4，而 WGSL `vec4f` 是 16；本缓冲始终以
    /// 偏移 0 整块 `write_buffer`，字段偏移与 WGSL 完全一致，故对齐差异无实际影响。
    #[test]
    fn uniform_layout_matches_shader() {
        assert_eq!(std::mem::size_of::<LayerUniform>() as u64, UNIFORM_BYTES);
    }

    /// 层只覆盖自己登记的矩形，区外保持目标底色（矩形换算 + 视口映射的正/负两半）。
    #[test]
    fn layer_paints_only_its_rect() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(10.0, 10.0, 80.0, 80.0);
        assert!(layer.push_frame(&solid(16, 16, GREEN), 16, 16));

        let bpr = row_bytes(100);
        let data = composite_offscreen(&ctx, &hub, 100, 100, 1.0, OPAQUE_BLACK, Sides::Above);
        let (r, g, b, a) = px(&data, bpr, 50, 50);
        assert!(near(g, 255) && near(r, 0) && near(b, 0) && a == 255, "区内应为绿，实得 ({r},{g},{b},{a})");
        // 负对照：区外 (5,5) 必须仍是 clear 色——否则「区内为绿」可能被整幅误填充蒙过。
        let (r, g, b, _) = px(&data, bpr, 5, 5);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "区外应保持黑底，实得 ({r},{g},{b})");
    }

    /// 显示矩形按**逻辑像素**登记，present 侧乘 DPI 比例换算成物理像素。
    #[test]
    fn rect_is_scaled_by_dpi() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        // 逻辑 (10,10,20,20) × scale 2 ⇒ 物理 (20,20,40,40)：物理 (50,50) 在内、(15,15) 在外。
        layer.set_rect(10.0, 10.0, 20.0, 20.0);
        layer.push_frame(&solid(8, 8, GREEN), 8, 8);

        let bpr = row_bytes(100);
        let data = composite_offscreen(&ctx, &hub, 100, 100, 2.0, OPAQUE_BLACK, Sides::Above);
        let (_r, g, _b, _) = px(&data, bpr, 50, 50);
        assert!(near(g, 255), "scale=2 时物理 (50,50) 应落在层内，实得 g={g}");
        let (_r, g, _b, _) = px(&data, bpr, 15, 15);
        assert!(near(g, 0), "物理 (15,15) 应在逻辑矩形之外，实得 g={g}");
    }

    /// 朝向：纹理首行落在屏幕上方（着色器里 v=0 不翻转）。装反了表现为「视频上下颠倒」，
    /// 而颜色/矩形全对——只有色带测试能抓到。
    #[test]
    fn texture_top_row_maps_to_screen_top() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(0.0, 0.0, 64.0, 64.0);
        layer.push_frame(&banded(16, 16, [255, 0, 0, 255], [0, 0, 255, 255]), 16, 16);

        let bpr = row_bytes(64);
        let data = composite_offscreen(&ctx, &hub, 64, 64, 1.0, OPAQUE_BLACK, Sides::Above);
        let (r, _g, b, _) = px(&data, bpr, 32, 12);
        assert!(near(r, 255) && near(b, 0), "上半应为红（首行在上），实得 r={r} b={b}");
        let (r, _g, b, _) = px(&data, bpr, 32, 52);
        assert!(near(b, 255) && near(r, 0), "下半应为蓝，实得 r={r} b={b}");
    }

    /// 预乘混合（`ONE / ONE_MINUS_SRC_ALPHA`）：半透明层与下方画面叠加，而非直接覆盖。
    /// 若混合状态被误设成 replace / None，红底会被盖成纯绿（r=0），本用例即刻失败。
    #[test]
    fn premultiplied_alpha_blends_with_underlying_frame() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(0.0, 0.0, 64.0, 64.0);
        // 预乘 50% 绿：rgb 已乘过 a，混合后 dst 保留一半。
        layer.push_frame(&solid(8, 8, [0, 128, 0, 128]), 8, 8);

        let bpr = row_bytes(64);
        let data = composite_offscreen(&ctx, &hub, 64, 64, 1.0, OPAQUE_RED, Sides::Above);
        let (r, g, b, _) = px(&data, bpr, 32, 32);
        assert!(near(r, 127) && near(g, 128) && near(b, 0), "应混成 (≈127,≈128,0)，实得 ({r},{g},{b})");
    }

    /// 上下两侧是两次独立合成（present 里夹着 2D blit），次序契约的正面证据。
    #[test]
    fn below_and_above_composite_independently() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let below = hub.acquire_layer("b", true).unwrap();
        let above = hub.acquire_layer("a", false).unwrap();
        below.set_rect(0.0, 0.0, 60.0, 60.0);
        below.push_frame(&solid(8, 8, [0, 0, 255, 255]), 8, 8);
        above.set_rect(30.0, 30.0, 60.0, 60.0);
        above.push_frame(&solid(8, 8, [255, 255, 0, 255]), 8, 8);

        let bpr = row_bytes(100);
        // 只合成 above 侧：below 的蓝不得出现（漏掉 `below_ui` 过滤即失败）。
        let data = composite_offscreen(&ctx, &hub, 100, 100, 1.0, OPAQUE_BLACK, Sides::Above);
        let (r, g, b, _) = px(&data, bpr, 50, 50);
        assert!(near(r, 255) && near(g, 255) && near(b, 0), "above 应为黄，实得 ({r},{g},{b})");
        let (r, g, b, _) = px(&data, bpr, 10, 10);
        assert!(near(r, 0) && near(g, 0) && near(b, 0), "只画 above 时 below 区应为黑底，实得 ({r},{g},{b})");
        // 只合成 below 侧：反过来不得出现黄。
        let data = composite_offscreen(&ctx, &hub, 100, 100, 1.0, OPAQUE_BLACK, Sides::Below);
        let (r, g, b, _) = px(&data, bpr, 10, 10);
        assert!(near(b, 255) && near(r, 0), "below 应为蓝，实得 ({r},{g},{b})");
        let (r, g, b, _) = px(&data, bpr, 50, 50);
        assert!(near(b, 255), "两侧都画时重叠区应叠蓝底，实得 ({r},{g},{b})");
        // 两侧都画：重叠处 above 盖住 below。
        let data = composite_offscreen(&ctx, &hub, 100, 100, 1.0, OPAQUE_BLACK, Sides::Both);
        let (r, g, b, _) = px(&data, bpr, 50, 50);
        assert!(near(r, 255) && near(g, 255) && near(b, 0), "重叠区应为 above 的黄，实得 ({r},{g},{b})");
    }

    /// 零回归钉子：一个层都没建 / 都没内容时，`active_count()==0` 且合成不落任何像素——
    /// present 据此继续走原「整幅 copy」快路（本用例即「无层画面逐位等于原路径」的等价证据）。
    #[test]
    fn empty_hub_reports_no_layers_and_paints_nothing() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        assert_eq!(hub.layer_count(), 0);
        assert_eq!(hub.active_count(), 0);
        assert!(!hub.has_pending());
        assert!(!hub.upload());

        let bpr = row_bytes(64);
        let data = composite_offscreen(&ctx, &hub, 64, 64, 1.0, OPAQUE_RED, Sides::Both);
        let (r, g, b, a) = px(&data, bpr, 32, 32);
        assert!(near(r, 255) && near(g, 0) && near(b, 0) && a == 255, "空 hub 不得改动目标，实得 ({r},{g},{b},{a})");

        // 建了层但一帧都没交：仍算「无内容」（否则 present 会白跑一次合成 pass）。
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(0.0, 0.0, 32.0, 32.0);
        assert_eq!(hub.layer_count(), 1);
        assert_eq!(hub.active_count(), 0);
    }

    /// 脏标志生命周期（damage-skip 的命门）：`set_rect` 置脏 → `prepare` **无条件**清脏。
    /// 若 `prepare` 只在「有内容」时才清标志，一个「有矩形但还没收到帧」的层会让
    /// `has_pending()` 永远为真，把整个窗口期的无脏区跳过优化作废（本用例钉住该回归）。
    #[test]
    fn rect_change_marks_pending_until_prepared() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        assert!(!hub.has_pending(), "刚建的空层不该催 present");
        layer.set_rect(0.0, 0.0, 10.0, 10.0);
        assert!(hub.has_pending(), "矩形变了必须刷一帧，否则层停在旧位置");
        assert_eq!(hub.active_count(), 0, "还没收到帧，无内容可画");
        hub.prepare(1.0, 100, 100);
        assert!(!hub.has_pending(), "prepare 后脏标志必须落下（含无内容的早退路径）");
    }

    /// 同值 `set_rect` 不置脏：布局每帧重算的页面不该把「每帧都 set 同一矩形」演变成
    /// 「每帧都强制提交」，那会把增量渲染省下来的 present 全赔回去。
    #[test]
    fn same_rect_does_not_mark_pending() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(4.0, 8.0, 64.0, 36.0);
        hub.prepare(1.0, 100, 100);
        layer.set_rect(4.0, 8.0, 64.0, 36.0);
        assert!(!hub.has_pending(), "同值 set_rect 不该置脏");
        layer.set_rect(4.0, 8.0, 64.0, 40.0);
        assert!(hub.has_pending(), "真变了就必须置脏");
    }

    /// 同 id 幂等复用（应用重进页面不该多建一层）；语义相反的复用直接拒绝而非默默返回。
    #[test]
    fn acquire_layer_is_idempotent_and_order_sensitive() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let a = hub.acquire_layer("v", false).unwrap();
        let b = hub.acquire_layer("v", false).unwrap();
        assert_eq!(hub.layer_count(), 1, "同 id 应复用同一层");
        b.push_frame(&solid(4, 4, GREEN), 4, 4);
        assert_eq!(a.seq(), 1, "复用拿到的应是同一个层（帧号共享）");
        assert!(hub.acquire_layer("v", true).is_none(), "below_ui 语义冲突须拒绝而非默默复用");
        assert_eq!(hub.layer_count(), 1);
    }

    /// 层数上限：超出即 `None`（让应用回退 `Surface` 组件通路，而不是悄悄吃掉 present 热路径）。
    #[test]
    fn layer_count_is_capped() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        for i in 0..MAX_LAYERS {
            assert!(hub.acquire_layer(&format!("v{i}"), false).is_some(), "第 {i} 层应成功");
        }
        assert!(hub.acquire_layer("overflow", false).is_none(), "超过 MAX_LAYERS 须拒绝");
        assert_eq!(hub.layer_count(), MAX_LAYERS);
    }

    /// 丢层后彻底封口：不再受理帧、不再算作内容、也不再催 present（GPU 资源同时释放）。
    #[test]
    fn drop_layer_stops_accepting_frames() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(0.0, 0.0, 32.0, 32.0);
        assert!(layer.push_frame(&solid(8, 8, GREEN), 8, 8));
        // `active_count` 数的是「纹理里已有内容」的层：pending 要经 `upload` 写进 ring 才算，
        // 与 present 的调用序一致（先 upload，再据此决定走整幅 copy 还是合成 pass）。
        hub.upload();
        assert_eq!(hub.active_count(), 1);
        hub.drop_layer("v");
        assert_eq!(hub.layer_count(), 0);
        assert_eq!(hub.active_count(), 0);
        assert_eq!(layer.seq(), 1, "丢层后 seq 不得再动");
        assert!(!layer.push_frame(&solid(8, 8, GREEN), 8, 8), "丢层后须拒绝交帧");
        layer.set_rect(0.0, 0.0, 64.0, 64.0);
        assert!(!hub.has_pending(), "丢层后不该再催 present");
        hub.drop_layer("not-exists"); // 未知 id 静默（幂等），不得 panic
    }

    /// 换源 / 档位切换：帧尺寸变化触发 ring 重建，新尺寸生效且不画旧纹理。
    #[test]
    fn frame_resize_rebuilds_ring() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(0.0, 0.0, 64.0, 64.0);
        layer.push_frame(&solid(16, 16, [255, 0, 0, 255]), 16, 16);
        assert!(hub.upload());
        assert_eq!(hub.active_count(), 1, "首帧应已生效");
        // 换尺寸：`rebuild_slots` 会清 `active`（旧槽内容随纹理一起没了），随即由本帧重新置上。
        // 少了这次清位，就可能画一张尺寸不符的未定义纹理（表现为拉伸/花屏）。
        layer.push_frame(&solid(32, 24, [0, 0, 255, 255]), 32, 24);
        assert!(hub.upload());
        assert_eq!(hub.active_count(), 1);

        let bpr = row_bytes(64);
        // 复用同一工装：此刻已无新帧，工装内的 `upload` 只会返 `false`，不影响已生效的 ring。
        let data = composite_offscreen(&ctx, &hub, 64, 64, 1.0, OPAQUE_BLACK, Sides::Above);
        let (r, _g, b, _) = px(&data, bpr, 32, 32);
        assert!(near(b, 255) && near(r, 0), "换尺寸后应显示新帧（蓝），实得 r={r} b={b}");
    }

    /// 非法入参一律拒绝且不留副作用（seq 不递增、不催 present）——防把「传错 stride」渲染成黑块。
    #[test]
    fn invalid_frames_are_rejected() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        assert!(!layer.push_frame(&[], 8, 8), "空缓冲须拒绝");
        assert!(!layer.push_frame(&solid(8, 4, GREEN), 8, 8), "字节数不足须拒绝");
        assert!(!layer.push_frame(&solid(8, 8, GREEN), 0, 8), "零尺寸须拒绝");
        assert!(!layer.push_frame(&solid(8, 8, GREEN), MAX_SIDE + 1, 8), "超边长上限须拒绝");
        assert_eq!(layer.seq(), 0, "被拒绝的帧不得占用序号");
        assert!(!hub.has_pending(), "被拒绝的帧不得催 present");
    }

    /// `pending` 是一次性消费：第二次 `upload` 无新帧即返 `false`（防同帧重复写纹理）。
    #[test]
    fn upload_consumes_pending_once() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(0.0, 0.0, 32.0, 32.0);
        layer.push_frame(&solid(8, 8, GREEN), 8, 8);
        assert!(hub.has_pending());
        assert!(hub.upload(), "首次上传应真写了像素");
        assert!(!hub.upload(), "无新帧时不该再写一次纹理");
        // 脏位的落点在 `prepare`（present 里紧跟 upload 之后），单靠 upload 不清矩形位。
        hub.prepare(1.0, 100, 100);
        assert!(!hub.has_pending(), "upload + prepare 之后本帧已无待提交变化");
        assert_eq!(hub.active_count(), 1, "但层仍应可被后续帧继续合成");
    }

    /// 矩形完全落在目标之外：退化成「不画」，而不是画满或 NaN 崩管线。
    /// 与 [`layer_paints_only_its_rect`] 配对构成正/负对照——否则「全黑」可能被误判为通过。
    #[test]
    fn offscreen_rect_draws_nothing() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(500.0, 500.0, 32.0, 32.0);
        layer.push_frame(&solid(8, 8, GREEN), 8, 8);
        hub.upload();
        assert_eq!(hub.active_count(), 1, "有内容，只是本帧位置在屏外");

        let bpr = row_bytes(64);
        let data = composite_offscreen(&ctx, &hub, 64, 64, 1.0, OPAQUE_RED, Sides::Above);
        let (r, g, b, _) = px(&data, bpr, 32, 32);
        assert!(near(r, 255) && near(g, 0) && near(b, 0), "屏外层不得改动目标，实得 ({r},{g},{b})");
    }
}
