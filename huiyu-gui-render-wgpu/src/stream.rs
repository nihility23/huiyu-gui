//! 独立呈现面的「流层」通道（视频 / 摄像头帧绕过 UI 光栅通道的第二条上屏路）。
//!
//! ## 为什么落在呈现层，且落在本 crate
//! [`PresentSurface`](huiyu_gui_graphics::render::PresentSurface) 是「渲染帧 → 屏幕」的抽象，
//! [`GpuPresent`](crate::gpu_present::GpuPresent) 是它在 wgpu 上的实现。高频视频帧要摆脱的是
//! 「每帧都得被 UI 重栅格一遍才上屏」这条链——而这条链的最后一环正是 present：谁持有纹理、
//! 什么时候写像素、与 UI 画面按什么次序合成，都发生在这里。故本模块作为 `GpuPresent` 的能力
//! 扩展（`PresentSurface::stream_hub`），而不是 `Render`/`WgpuRender` 的新接口（立项论证见
//! `roadmap/RoadmapFinished.md` 的 M105 章；旧「用 `Surface` 组件就够了」的口径已改为命令双缓冲）。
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
//! 生产者线程直写 GPU 纹理、NV12 多平面 + WGSL 色转（`roadmap/Roadmap.md` M105·A1）、
//! 框架侧自动为 `below` 层打洞。（`Surface` 组件绑线与 DSL `stream` / `fit` 属性已接通：
//! DSL 静态写法经 `create_widget` 工厂臂落到 `set_attr`，`fit` 由 `attach_stream` 登记到层上，
//! 见 `advice §4.3 / §6.3`。）

use std::borrow::Cow;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use bytemuck::{Pod, Zeroable};
use huiyu_gui_common::knob::env_parsed;
use huiyu_gui_graphics::render::{StreamHandle, StreamReject, StreamSurface, DEFAULT_STREAM_MAX_LAYERS};

use crate::gpu_context::GpuContext;

/// 一层的纹理 ring 深度。
///
/// 2 就够：`queue.write_texture` 与 render pass 提交在 wgpu 里按提交序执行，写「正在被上一帧
/// 采样」的纹理本身合法（只是让拷贝等在前帧之后，形成串行停顿）；ring 到 2 让「写入」与
/// 「显示」通常是两张不同的纹理，把这类停顿从关键路径上摘掉。再深就是纯显存开销
/// （4K 一层 ~33MB），对「最新帧优先」的语义没有额外收益。
const RING_DEPTH: usize = 2;

/// 一个 hub 默认最多承接的层数（`HYGUI_STREAM_MAX_LAYERS` 可覆盖，见 [`default_max_layers`]）。
///
/// 上限存在的理由不是显存（显存已由 [`MAX_SIDE`] 与 ring 深度界定），而是 present 热路径上的
/// 固定开销：每层每帧一次 `write_buffer` + 一次 draw call + 一次锁。真机视频墙之外没人需要
/// 十几路层，超出即让应用侧回退到 `Surface` 组件通路。
///
/// 曾经这是硬编码常量（`advice §6.3` 的第一条批评）：8 路对会议应用够用，但「12 路小窗」这类
/// 需求只能改框架重编，故改成 hub 级字段 + 环境变量 + [`StreamHub::with_max_layers`]。
const DEFAULT_MAX_LAYERS: usize = DEFAULT_STREAM_MAX_LAYERS;

/// [`default_max_layers`] 允许夹到的上界。放开到几十已在低端集显上看得出（每层每帧一次
/// `write_buffer` + draw call + 锁），再高就是让一个 env 变量把 present 热路径变成 O(千)。
const MAX_LAYERS_HARD_CAP: usize = 32;

/// 读 `HYGUI_STREAM_MAX_LAYERS` 定档（未设置 / 解析失败 ⇒ [`DEFAULT_MAX_LAYERS`]）。
fn default_max_layers() -> usize {
    let raw = env_parsed::<usize>("HYGUI_STREAM_MAX_LAYERS");
    clamp_max_layers(raw.unwrap_or(DEFAULT_MAX_LAYERS), raw.is_some())
}

/// 夹住层数档位：显式设成 `0` 会造出一个「永远申请不到层」的注册表（比直接报错难查得多），
/// 超上界则按上界截并留一条 warn——env 写错时宁可少给，也别让热路径悄悄放飞。
fn clamp_max_layers(n: usize, explicit: bool) -> usize {
    let out = n.clamp(1, MAX_LAYERS_HARD_CAP);
    if explicit && out != n {
        tracing::warn!("HYGUI_STREAM_MAX_LAYERS={n} 不在可用档位内，已按 {out} 处理（1..={MAX_LAYERS_HARD_CAP}）");
    }
    out
}

/// 层纹理映射到显示矩形的方式（`advice §6.3` 的第二条：`fit` 得登记到层上）。
///
/// 取值与 `Surface` 组件的 DSL `fit:` / CSS `object-fit` 一一对应，但缺省档是
/// [`FitMode::Fill`]——那是本层管线改造前的既有行为（quad 铺满矩形、整幅采样），
/// 由 [`StreamHandle::set_fit`] 显式改写；直接握 `StreamHandle` 的老调用方因此零观感变化。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum FitMode {
    /// 非等比拉伸铺满矩形（缺省 = 旧行为）。
    #[default]
    Fill,
    /// 等比缩放至完全可见，短边留白居中。
    Contain,
    /// 等比缩放至完全覆盖，超出部分居中裁掉。
    Cover,
    /// 按源像素尺寸 1:1 居中，溢出裁掉（不缩放）。
    None,
}

impl FitMode {
    /// 解析 `set_fit` 传来的字符串（大小写 / 首尾空白容错，与 `SurfaceFit::parse` 同口径）。
    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fill" => Some(Self::Fill),
            "contain" => Some(Self::Contain),
            "cover" => Some(Self::Cover),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// 一次 fit 折算的结果：目标 quad（物理像素、左上原点）+ uv 采样子矩形（归一 0-1）。
#[derive(Clone, Copy, Debug, PartialEq)]
struct LayerMapping {
    quad: [f32; 4],
    uv: [f32; 4],
}

/// 按 fit 把「源帧尺寸 → 目标矩形」折算成 quad + uv（`advice §6.3`）。
///
/// 两种缩放各由一条自由度承担：quad 收缩表达「留白」（contain 的等比内接、none 的 1:1 居中），
/// uv 子矩形表达「裁切」（cover 的中置裁剪）。放在 CPU 而非着色器里算，是因为 `none` 的溢出
/// 必须与目标矩形求交——那是每帧一次的除法，不该摊到每个 fragment 上重算。
///
/// 数值边界：`src` 任一边 ≤ 0（尚未收到帧 / 尺寸非法）⇒ 退回 [`FitMode::Fill`]；`rect` 由
/// [`StreamLayer::physical_rect`] 保证宽高 > 0 且各分量有限，故这里的除法无零/NaN 风险。
fn fit_mapping(fit: FitMode, rect: (f32, f32, f32, f32), src: (u32, u32)) -> LayerMapping {
    let (x, y, w, h) = rect;
    let full = LayerMapping { quad: [x, y, w, h], uv: [0.0, 0.0, 1.0, 1.0] };
    let (sw, sh) = (src.0 as f32, src.1 as f32);
    if sw <= 0.0 || sh <= 0.0 {
        return full;
    }
    match fit {
        FitMode::Fill => full,
        FitMode::Contain => {
            let s = (w / sw).min(h / sh);
            let (dw, dh) = (sw * s, sh * s);
            LayerMapping { quad: [x + (w - dw) / 2.0, y + (h - dh) / 2.0, dw, dh], uv: full.uv }
        }
        FitMode::Cover => {
            let s = (w / sw).max(h / sh);
            // 放大到覆盖后，超出目标的那一轴按中心裁掉：uv 边长 = 目标占放大结果的比例。
            let su = (w / (sw * s)).min(1.0);
            let sv = (h / (sh * s)).min(1.0);
            LayerMapping { quad: [x, y, w, h], uv: [(1.0 - su) / 2.0, (1.0 - sv) / 2.0, su, sv] }
        }
        FitMode::None => {
            // 原始像素尺寸居中，溢出部分与目标矩形求交（quad 与 uv 同步收缩，缺一边就变形）。
            let (ox, oy) = (x + (w - sw) / 2.0, y + (h - sh) / 2.0);
            let (x0, y0) = (ox.max(x), oy.max(y));
            let (x1, y1) = ((ox + sw).min(x + w), (oy + sh).min(y + h));
            let (cw, ch) = (x1 - x0, y1 - y0);
            if cw <= 0.0 || ch <= 0.0 {
                // 居中盒必与 rect 共中心，理论上到不了这里；退化时给零面积 quad（什么都不画）。
                LayerMapping { quad: [x, y, 0.0, 0.0], uv: full.uv }
            } else {
                LayerMapping { quad: [x0, y0, cw, ch], uv: [(x0 - ox) / sw, (y0 - oy) / sh, cw / sw, ch / sh] }
            }
        }
    }
}

/// 单层允许的边长上限（像素）。超过即拒绝交帧——防把「传错了 stride」渲染成黑块，
/// 更防一张误传的 8K 帧把显存吃穿。
const MAX_SIDE: u32 = 8192;

/// [`LayerUniform`] 的字节数（WGSL 侧同名 struct 逐字段对齐，测试里钉住两侧一致）。
const UNIFORM_BYTES: u64 = 64;

/// 流层 quad 的着色器：把层纹理按 `rect`（物理像素、左上原点）贴进目标画面。
///
/// 无需顶点缓冲：6 个顶点由 `vertex_index` 从单位角点还原成 rect 四角，uv 即角点坐标经
/// `uv_rect` 折算（fit 的留白与裁剪都体现在这两个 vec4f 里，见 [`fit_mapping`]）。
/// 采样用 `textureSampleBaseClampToEdge`（双线性，视频缩放的常规选择），预乘 alpha 直出
/// —— framebuffer 与层纹理同为预乘域，混合状态 `ONE / ONE_MINUS_SRC_ALPHA` 下不透明区覆盖、
/// 半透明区与 UI 叠加。
const LAYER_SHADER: &str = r#"
struct LayerUniforms {
    rect: vec4f,   // 目标矩形：x, y, w, h（物理像素，左上原点）
    view: vec4f,   // 目标尺寸：width, height（物理像素）
    params: vec4f, // .x = 整层不透明度(0-1，当前恒 1)，其余留位
    uv_rect: vec4f, // 采样子矩形：u0, v0, su, sv（fit 折算结果；整幅拉伸时 = 0,0,1,1）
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
    // 角点坐标 c ∈ [0,1]² 映射进采样子矩形：quad 与 uv 都由 CPU 侧 `fit_mapping` 折算过，
    // 故留白（quad 收缩）与裁剪（uv 收缩）在这里天然复合，着色器无需知道 fit 的存在。
    o.uv = u.uv_rect.xy + c * u.uv_rect.zw;
    return o;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4f {
    let c = textureSampleBaseClampToEdge(layer_tex, layer_samp, in.uv);
    return vec4f(c.rgb * u.params.x, c.a * u.params.x);
}
"#;

/// NV12 色转着色器（M104·S2）。两个平面各自采样：`Plane0` = Y（全分辨率），
/// `Plane1` = UV（半分辨率、U/V 交错）。`params.y` = 矩阵档（1=BT.601 / 2=BT.709 /
/// 3=BT.2020），`params.z` = 1 表示 limited range（16–235 / 色度 16–240）。
/// binding 布局与 RGBA 管线不同（多一个色度纹理），故用独立 bgl / pipeline。
const NV12_SHADER: &str = r#"
struct LayerUniforms {
    rect: vec4f,
    view: vec4f,
    params: vec4f, // x=不透明度, y=矩阵档(1/2/3), z=limited(0/1), w=留位
    uv_rect: vec4f,
};

@group(0) @binding(0) var y_tex: texture_2d<f32>;
@group(0) @binding(1) var uv_tex: texture_2d<f32>;
@group(0) @binding(2) var layer_samp: sampler;
@group(0) @binding(3) var<uniform> u: LayerUniforms;

struct VOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
};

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
    o.pos = vec4f(x / u.view.x * 2.0 - 1.0, 1.0 - y / u.view.y * 2.0, 0.0, 1.0);
    o.uv = u.uv_rect.xy + c * u.uv_rect.zw;
    return o;
}

fn yuv_to_rgb(y: f32, cb: f32, cr: f32) -> vec3f {
    // 矩阵系数按 BT.601 / BT.709 / BT.2020 选（Kr, Kb 派生 Kg = 1-Kr-Kb）。
    var kr: f32 = 0.299;
    var kb: f32 = 0.114;
    if (u.params.y > 2.5) { kr = 0.2627; kb = 0.0593; }       // BT.2020
    else if (u.params.y > 1.5) { kr = 0.2126; kb = 0.0722; }   // BT.709
    let kg = 1.0 - kr - kb;
    let crf = 2.0 * (1.0 - kr);
    let cbf = 2.0 * (1.0 - kb);
    return vec3f(
        y + crf * cr,
        y - (kb * cbf / kg) * cb - (kr * crf / kg) * cr,
        y + cbf * cb,
    );
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4f {
    let yv = textureSampleBaseClampToEdge(y_tex, layer_samp, in.uv).r;
    let uv = textureSampleBaseClampToEdge(uv_tex, layer_samp, in.uv).rg;
    var y = yv;
    var cb = uv.x - 0.5;
    var cr = uv.y - 0.5;
    if (u.params.z > 0.5) {
        // limited range：Y 16..235 映射到 0..1，UV 16..240 映射到 -0.5..0.5
        y = (yv - 16.0 / 255.0) / (219.0 / 255.0);
        cb = (uv.x - 16.0 / 255.0) / (224.0 / 255.0) - 0.5;
        cr = (uv.y - 16.0 / 255.0) / (224.0 / 255.0) - 0.5;
    }
    let rgb = clamp(yuv_to_rgb(y, cb, cr), vec3f(0.0), vec3f(1.0));
    return vec4f(rgb * u.params.x, u.params.x);
}
"#;

/// 一层一帧的 uniform（与 WGSL `LayerUniforms` 逐字段同序同宽）。
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LayerUniform {
    rect: [f32; 4],
    view: [f32; 4],
    params: [f32; 4],
    /// 采样子矩形 u0, v0, su, sv —— 借用改造前的 `pad` 槽位，故 [`UNIFORM_BYTES`] 仍是 64
    /// （尺寸一变就要重钉 `uniform_layout_matches_shader` 与绑定组的 `min_binding_size`）。
    uv_rect: [f32; 4],
}

/// 取锁：中毒也照用。
///
/// 一次 present 里的 panic 不该把后续所有帧的层状态锁打死（表现为「视频从此定格」），
/// 而本模块的状态都是自洽数据（纹理句柄 + 像素 Vec + 序号），带着它继续跑没有 UB 风险。
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// 层纹理的像素格式（M104·S2）：RGBA8 单平面 或 NV12 双平面。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PixelFormat {
    Rgba8,
    Nv12,
}

/// 一帧待上屏的 CPU 像素。RGBA8 是预乘单平面（stride = width*4）；
/// NV12 是双平面（Y 全分辨率 stride=width，UV 半分辨率交错 stride=width），
/// 上传量 w*h*1.5，在 GPU 侧按 matrix/range 色转（M104·S2）。
enum FramePixels {
    Rgba(Vec<u8>),
    Nv12 {
        y: Vec<u8>,
        uv: Vec<u8>,
        /// 0=BT.601 / 1=BT.709 / 2=BT.2020（写进 shader 的 params.y 为 +1）
        matrix: u8,
        limited: bool,
    },
}

/// 一层的一块 GPU 纹理 + 其视图与绑定组（绑定组指向该层的 uniform 缓冲）。
struct Slot {
    texture: wgpu::Texture,
    /// 只用于建绑定项后保活（绑定项已引用它），与 `WgpuRender::ImageEntry._view` 同处理。
    _view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    format: PixelFormat,
}

/// 一帧待上屏的 CPU 像素。
struct PendingFrame {
    pixels: FramePixels,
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
    /// 矩形到源帧的适配方式（`advice §6.3`）：缺省 `Fill` = 改造前的拉伸行为。
    fit: FitMode,
    /// `rect` 自上次合成后变过（变了就得刷一帧 present，哪怕没有新像素、UI 也无脏区）。
    rect_dirty: bool,
    /// 已写进纹理的最大序号（防旧帧覆盖新帧）。
    uploaded_seq: u64,
    /// 已受理帧数（[`StreamHandle::seq`]）。
    pushed: u64,
    /// 当前纹理格式（M104·S2）：来帧格式变化时整组重建 slot。
    format: PixelFormat,
    /// NV12 色转参数（格式切回 RGBA 时忽略）。
    nv12_matrix: u8,
    nv12_limited: bool,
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
            fit: FitMode::default(),
            rect_dirty: false,
            uploaded_seq: 0,
            pushed: 0,
            format: PixelFormat::Rgba8,
            nv12_matrix: 0,
            nv12_limited: false,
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
    /// 本层所在 hub 的 device 是否具备 NV12 能力（M104·S2）；无能力时 push_frame_nv12 回落。
    nv12_capable: bool,
    state: Mutex<LayerState>,
}

impl StreamLayer {
    /// 建一层。返回 `Arc` 而非 `Self`：hub 侧只肯留 `Weak`（`advice §4.3` 的自动回收），
    /// 强引用必须只在「活着的宿主」手里，否则登记项永远清不掉。
    fn new(id: &str, below_ui: bool, nv12_capable: bool) -> Arc<Self> {
        Arc::new(Self {
            id: id.to_string(), below_ui,
            dropped: AtomicBool::new(false), nv12_capable,
            state: Mutex::new(LayerState::default()),
        })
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
        // 帧格式由 pending 内容决定（交帧入口已校验合法性）；格式或尺寸变了就整组重建。
        let frame_format = match &frame.pixels {
            FramePixels::Rgba(_) => PixelFormat::Rgba8,
            FramePixels::Nv12 { matrix, limited, .. } => {
                st.nv12_matrix = *matrix;
                st.nv12_limited = *limited;
                PixelFormat::Nv12
            }
        };
        if st.slot_size != (w, h) || st.slots.len() != RING_DEPTH || st.format != frame_format {
            st.format = frame_format;
            Self::rebuild_slots(hub, &mut st, w, h);
        }
        let idx = st.write_idx % st.slots.len();
        let slot = &st.slots[idx];
        let written = match &frame.pixels {
            FramePixels::Rgba(pixels) => {
                // 行宽 256 对齐：wgpu 的 buffer→texture 拷贝要求 bytes_per_row 是 256 的倍数，
                // 与 `WgpuRender::write_image_pixels` 同一套规则（口径单点在注释里互指）。
                let bpr = (w * 4).next_multiple_of(256);
                let src_bpr = (w * 4) as usize;
                let need = bpr as usize * h as usize;
                let layout = wgpu::TexelCopyBufferLayout {
                    offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h),
                };
                let extent = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
                let target = wgpu::TexelCopyTextureInfo {
                    texture: &slot.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                };
                if bpr as usize == src_bpr {
                    hub.queue.write_texture(target, pixels, layout, extent);
                } else {
                    // 非对齐宽度（如 1000×600）：借 hub 级暂存补行尾填充位（各层共享，只在容量/行宽
                    // 变化时触碰内存，避免每帧一次整幅分配）。
                    let mut scratch = lock(&hub.scratch);
                    if scratch.len() < need { scratch.resize(need, 0); }
                    let buf = &mut scratch[..need];
                    for y in 0..h as usize {
                        let s = &pixels[y * src_bpr..][..src_bpr];
                        let d = &mut buf[y * bpr as usize..][..src_bpr];
                        d.copy_from_slice(s);
                        buf[y * bpr as usize + src_bpr..(y + 1) * bpr as usize].fill(0);
                    }
                    hub.queue.write_texture(target, buf, layout, extent);
                }
                true
            }
            FramePixels::Nv12 { y, uv, .. } => {
                // NV12 双平面：Y = w×h（Plane0），UV = w×h/2（Plane1，交错 U/V）。
                // 上传量 w*h*1.5 —— 相对 RGBA8 的 w*h*4 省 62.5%（S2 核心收益）。
                let write_plane = |data: &[u8], pw: u32, ph: u32, aspect: wgpu::TextureAspect| {
                    let bpr = pw.next_multiple_of(256);
                    let src_bpr = pw as usize;
                    let expected = src_bpr * ph as usize;
                    if data.len() < expected { return false; }
                    let layout = wgpu::TexelCopyBufferLayout {
                        offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(ph),
                    };
                    let extent = wgpu::Extent3d { width: pw, height: ph, depth_or_array_layers: 1 };
                    let target = wgpu::TexelCopyTextureInfo {
                        texture: &slot.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect,
                    };
                    if bpr as usize == src_bpr {
                        hub.queue.write_texture(target, data, layout, extent);
                    } else {
                        let need = bpr as usize * ph as usize;
                        let mut scratch = lock(&hub.scratch);
                        if scratch.len() < need { scratch.resize(need, 0); }
                        let buf = &mut scratch[..need];
                        for row in 0..ph as usize {
                            let s = &data[row * src_bpr..][..src_bpr];
                            let d = &mut buf[row * bpr as usize..][..src_bpr];
                            d.copy_from_slice(s);
                            buf[row * bpr as usize + src_bpr..(row + 1) * bpr as usize].fill(0);
                        }
                        hub.queue.write_texture(target, buf, layout, extent);
                    }
                    true
                };
                write_plane(y, w, h, wgpu::TextureAspect::Plane0)
                    && write_plane(uv, w, h / 2, wgpu::TextureAspect::Plane1)
            }
        };
        if !written { return false; }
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
        let slots = (0..RING_DEPTH)
            .map(|_| match st.format {
                PixelFormat::Rgba8 => hub.make_slot(&uniform, w, h),
                PixelFormat::Nv12 => hub.make_nv12_slot(&uniform, w, h)
                    .expect("NV12 slot 构建失败：device 未申请 TEXTURE_FORMAT_NV12"),
            })
            .collect::<Vec<_>>();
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
        // fit 折算：源尺寸取 ring 重建时定下的帧尺寸（与 `active` 同生同灭，必非 0）。
        let m = fit_mapping(st.fit, (x, y, w, h), st.slot_size);
        // M104·S2：NV12 帧把色转参数写进 params.y/z（矩阵档 +1，0 留给 RGBA；limited 0/1）。
        let (matrix, limited) = match st.format {
            PixelFormat::Nv12 => (st.nv12_matrix.saturating_add(1) as f32, if st.nv12_limited { 1.0 } else { 0.0 }),
            PixelFormat::Rgba8 => (0.0, 0.0),
        };
        let u = LayerUniform {
            rect: m.quad,
            view: [target_w as f32, target_h as f32, 0.0, 0.0],
            params: [1.0, matrix, limited, 0.0],
            uv_rect: m.uv,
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
        // M104·S2：NV12 帧用色转管线（其 bind group 也绑定在 NV12 bgl 上）。
        let pipeline = match slot.format {
            PixelFormat::Rgba8 => &hub.pipeline,
            PixelFormat::Nv12 => match hub.nv12_pipeline.as_ref() {
                Some(p) => p,
                None => return, // device 无 NV12 能力：层不该存在，兜底跳过
            },
        };
        pass.set_pipeline(pipeline);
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
        st.pending = Some(PendingFrame {
            pixels: FramePixels::Rgba(rgba.to_vec()), width, height, seq,
        });
        true
    }

    /// M104·S2：NV12 双平面交帧。上传量 w*h*1.5（相对 RGBA8 省 62.5%），
    /// GPU 侧按 matrix/range 色转。device 无 NV12 能力时返回 false 让调用方回落 RGBA8。
    fn push_frame_nv12(
        &self,
        y: &[u8],
        uv: &[u8],
        width: u32,
        height: u32,
        matrix: u8,
        limited: bool,
    ) -> bool {
        if self.dropped.load(Ordering::Acquire) || !self.nv12_capable {
            return false;
        }
        if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
            return false;
        }
        // 4:2:0 要求偶数尺寸（UV 为半分辨率）。
        if width % 2 != 0 || height % 2 != 0 {
            return false;
        }
        if y.len() < (width as usize) * (height as usize)
            || uv.len() < (width as usize) * (height as usize) / 2
        {
            return false;
        }
        let mut st = lock(&self.state);
        st.pushed += 1;
        let seq = st.pushed;
        st.pending = Some(PendingFrame {
            pixels: FramePixels::Nv12 {
                y: y.to_vec(), uv: uv.to_vec(), matrix: matrix.min(2), limited,
            },
            width, height, seq,
        });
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

    fn set_fit(&self, fit: &str) {
        if self.dropped.load(Ordering::Acquire) {
            return;
        }
        let Some(next) = FitMode::parse(fit) else {
            // 与 `SurfaceFit::parse` 同口径的四值；写错了不改档位（保持上一有效值）并报一条，
            // 比「静默退回拉伸」好查——后者会让 16:9 的帧在 4:3 的格子里无声变形。
            tracing::warn!("stream layer {}: set_fit(\"{fit}\") 不是合法取值（contain / cover / fill / none），已忽略", self.id);
            return;
        };
        let mut st = lock(&self.state);
        // 同值不置脏（与 `set_rect` 同一套 damage-skip 纪律）；变了则必须刷一帧 present，
        // 否则 uniform 里还是旧映射，画面按老 fit 定格。
        if st.fit != next {
            st.fit = next;
            st.rect_dirty = true;
        }
    }

    fn seq(&self) -> u64 {
        lock(&self.state).pushed
    }
}

/// 层登记表的一项。
///
/// 存 `Weak` 而不是 `Arc` 是 `advice §4.3` 的落点：孤儿层的成因是「分支重建 / 视图折叠后，
/// 宿主 `Surface` 已经消失，而层还挂在注册表上吃名额」——过去要由使用方自己记一份名单去
/// `drop_layer` 对账，漏一次就永久少一个名额（两次切布局后整页静默退回 CPU 通路且不可恢复）。
/// 现在把「宿主还活着吗」交给 `Weak` 判定：句柄全部 drop ⇒ 下一次遍历即剔除、名额随之释放，
/// 不依赖任何人记得清理。纹理也随之释放（`Arc<StreamLayer>` 是 GPU 资源的唯一强持有者）。
///
/// `id` 单独留一份是为了剔除前也能列出在册层（[`StreamSurface::layer_ids`]），不必为诊断
/// 而升级句柄——升级本身会让刚要死的层再活一瞬。
struct LayerEntry {
    id: String,
    weak: Weak<StreamLayer>,
}

/// [`GpuPresent`](crate::gpu_present::GpuPresent) 的流层注册表：一份 pipeline + 若干层。
pub struct StreamHub {
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// 层 quad 管线（采样层纹理、预乘混合写入 swapchain 格式）。
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    /// NV12 双平面色转管线（M104·S2）。device 未申请 NV12 feature 时为 None——
    /// 此时 `push_frame_nv12` 返回 false，调用方回落 RGBA8。
    nv12_pipeline: Option<wgpu::RenderPipeline>,
    nv12_bgl: Option<wgpu::BindGroupLayout>,
    /// 本 device 是否具备 NV12 纹理能力（与 `nv12_pipeline` 同生同灭）。
    nv12_supported: bool,
    sampler: wgpu::Sampler,
    layers: Mutex<Vec<LayerEntry>>,
    /// 本表愿意承接的最大层数（`advice §6.3`：由 `HYGUI_STREAM_MAX_LAYERS` 或
    /// [`with_max_layers`](Self::with_max_layers) 定档，不再硬编码）。
    max_layers: usize,
    /// 行宽非 256 倍数时的上传暂存（各层共享）。
    scratch: Mutex<Vec<u8>>,
}

impl StreamHub {
    /// 由呈现面已有的 [`GpuContext`] 建表（管线尺寸无关，全生命周期只建一次）。
    ///
    /// 层数上限走 `HYGUI_STREAM_MAX_LAYERS`（未设置为 [`DEFAULT_MAX_LAYERS`]）；需要程序化
    /// 指定档位（测试、按窗口规格分档）请用 [`with_max_layers`](Self::with_max_layers)。
    pub fn new(ctx: &GpuContext) -> Arc<Self> {
        Self::with_max_layers(ctx, default_max_layers())
    }

    /// 指定层数上限建表（`advice §6.3`：上限须是**可配的**，而不是埋在常量里等重编）。
    ///
    /// `0` 与超 [`MAX_LAYERS_HARD_CAP`] 的档位由 [`clamp_max_layers`] 夹住，调用方拿到的
    /// 实际档位可从 [`StreamSurface::max_layers`] 读回。
    pub fn with_max_layers(ctx: &GpuContext, max_layers: usize) -> Arc<Self> {
        let max_layers = clamp_max_layers(max_layers, true);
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
        // M104·S2：NV12 双平面色转管线。只在 device 实际申请了 TEXTURE_FORMAT_NV12 时建，
        // 否则整套留 None——push_frame_nv12 据此回落，RGBA8 路径零改动。
        let nv12_supported = ctx.device.features().contains(wgpu::Features::TEXTURE_FORMAT_NV12);
        let (nv12_pipeline, nv12_bgl) = if nv12_supported {
            let nv_shader = ctx.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("huiyu-stream-nv12"),
                source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(NV12_SHADER)),
            });
            let nv_bgl = ctx.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("huiyu-stream-nv12-bgl"),
                entries: &[
                    // binding 0 = Y 平面，1 = UV 平面（都是 filterable float 纹理）
                    wgpu::BindGroupLayoutEntry {
                        binding: 0, visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2, multisampled: false,
                        }, count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1, visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2, multisampled: false,
                        }, count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2, visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 3, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES),
                        }, count: None,
                    },
                ],
            });
            let nv_layout = ctx.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("huiyu-stream-nv12-layout"),
                bind_group_layouts: &[Some(&nv_bgl)],
                ..Default::default()
            });
            let nv_pipeline = ctx.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("huiyu-stream-nv12-pipeline"),
                layout: Some(&nv_layout),
                vertex: wgpu::VertexState {
                    module: &nv_shader, entry_point: Some("vs_main"),
                    compilation_options: Default::default(), buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &nv_shader, entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: ctx.format,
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
                    topology: wgpu::PrimitiveTopology::TriangleList, ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            });
            (Some(nv_pipeline), Some(nv_bgl))
        } else {
            (None, None)
        };
        Arc::new(Self {
            device: ctx.device.clone(),
            queue: ctx.queue.clone(),
            pipeline,
            bgl,
            nv12_pipeline,
            nv12_bgl,
            nv12_supported,
            sampler,
            layers: Mutex::new(Vec::new()),
            max_layers,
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
        Slot { texture, _view: view, bind_group, format: PixelFormat::Rgba8 }
    }

    /// 建一块 NV12 双平面 ring 纹理（M104·S2）：Y plane + UV plane 各建 view，
    /// 绑定进 NV12 色转管线的 bind group（binding 0=Y, 1=UV, 2=sampler, 3=uniform）。
    fn make_nv12_slot(&self, uniform: &wgpu::Buffer, w: u32, h: u32) -> Option<Slot> {
        let bgl = self.nv12_bgl.as_ref()?;
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("huiyu-stream-nv12-texture"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::NV12,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let y_view = texture.create_view(&wgpu::TextureViewDescriptor {
            aspect: wgpu::TextureAspect::Plane0, ..Default::default()
        });
        let uv_view = texture.create_view(&wgpu::TextureViewDescriptor {
            aspect: wgpu::TextureAspect::Plane1, ..Default::default()
        });
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("huiyu-stream-nv12-bg"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&y_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&uv_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: uniform.as_entire_binding() },
            ],
        });
        // 用 Y view 作为 `_view` 保活（两个 view 都由 texture 派生，texture 保活即可）。
        Some(Slot { texture, _view: y_view, bind_group, format: PixelFormat::Nv12 })
    }

    /// 取出登记表并**顺带回收**宿主已消失的登记项（`advice §4.3` 的自动回收落点）。
    ///
    /// 回收点选在「每次遍历」而不是另开一条清理路径：present 每帧本来就要过这里四次
    /// （upload / prepare / 上下两侧 composite），线性扫一遍 ≤ 上限个元素的成本可以忽略，
    /// 而「宿主已 drop」的层既不能升级也不该再被看见——留着它只会白占名额。
    fn live_layers(&self) -> MutexGuard<'_, Vec<LayerEntry>> {
        let mut layers = lock(&self.layers);
        let mut i = 0;
        while i < layers.len() {
            if layers[i].weak.upgrade().is_some() {
                i += 1;
            } else {
                layers.remove(i);
            }
        }
        layers
    }

    /// 有内容的层数。为 0 时 present 可以继续走廉价的原「整幅 copy」路径（零回归关键判据）。
    pub fn active_count(&self) -> usize {
        self.live_layers().iter().filter(|e| e.weak.upgrade().is_some_and(|l| l.has_content())).count()
    }

    /// 已登记的层数（含尚无内容的，诊断与测试用）。宿主已消失的不算——本读数即「还占着的名额」。
    pub fn layer_count(&self) -> usize {
        self.live_layers().len()
    }

    /// 把各层待上传帧写进纹理；返回是否发生实际上传（插桩用）。
    pub fn upload(&self) -> bool {
        let mut any = false;
        for e in self.live_layers().iter() {
            if let Some(layer) = e.weak.upgrade() {
                any |= layer.upload(self);
            }
        }
        any
    }

    /// 刷新各层的显示矩形 uniform（**开 render pass 之前**调，理由见 [`StreamLayer::prepare`]）。
    /// 上下两侧的层一并处理：present 里 pass 会先后画两侧，uniform 必须都已就位。
    pub fn prepare(&self, scale: f32, target_w: u32, target_h: u32) {
        for e in self.live_layers().iter() {
            if let Some(layer) = e.weak.upgrade() {
                layer.prepare(self, scale, target_w, target_h);
            }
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
        for e in self.live_layers().iter() {
            if let Some(layer) = e.weak.upgrade() {
                if layer.below_ui != below {
                    continue;
                }
                layer.draw(self, pass, scale, target_w, target_h);
            }
        }
    }
}

impl StreamSurface for StreamHub {
    fn acquire_layer(&self, id: &str, below_ui: bool) -> Option<Arc<dyn StreamHandle>> {
        self.try_acquire_layer(id, below_ui).ok()
    }

    /// 与 [`acquire_layer`](StreamSurface::acquire_layer) 同一份逻辑，只是把失败原因带出来
    /// （`advice §6.3`）：超限 ⇒ 减层数 / 调高 `HYGUI_STREAM_MAX_LAYERS`；层序冲突 ⇒ 改声明。
    /// 两者对应用侧是**不同的**药，混成 `None` 就只能一律回落 CPU 通路。
    fn try_acquire_layer(&self, id: &str, below_ui: bool) -> Result<Arc<dyn StreamHandle>, StreamReject> {
        let mut layers = lock(&self.layers);
        // 单趟遍历同时做三件事：剔除宿主已消失的死项（顺带释放名额）、找同 id 复用、数活层。
        let mut i = 0;
        while i < layers.len() {
            match layers[i].weak.upgrade() {
                Some(existing) => {
                    if existing.id == id {
                        if existing.below_ui != below_ui {
                            // 语义相反的复用直接拒绝：默默返回一个「画在 UI 之上」的层去满足
                            // `below_ui=true` 的请求，比返回 None 难查得多（画面被盖住但一切正常）。
                            tracing::warn!("stream_hub: 层 {id} 已按 below_ui={} 建过，拒绝复用", existing.below_ui);
                            return Err(StreamReject::Conflict);
                        }
                        return Ok(existing);
                    }
                    i += 1;
                }
                None => {
                    layers.remove(i);
                }
            }
        }
        if layers.len() >= self.max_layers {
            tracing::warn!("stream_hub: 层数已达上限 {}，acquire_layer({id}) 失败", self.max_layers);
            return Err(StreamReject::Capacity);
        }
        let layer = StreamLayer::new(id, below_ui, self.nv12_supported);
        layers.push(LayerEntry { id: id.to_string(), weak: Arc::downgrade(&layer) });
        Ok(layer)
    }

    fn layer_ids(&self) -> Vec<String> {
        // `live_layers` 已剔掉宿主消失的死项，故这里直接读登记的 id，无需再升级句柄。
        self.live_layers().iter().map(|e| e.id.clone()).collect()
    }

    fn max_layers(&self) -> usize {
        self.max_layers
    }

    fn drop_layer(&self, id: &str) {
        let mut layers = lock(&self.layers);
        if let Some(pos) = layers.iter().position(|e| e.id == id) {
            let entry = layers.remove(pos);
            // 还能升级才需要显式封口：升级失败意味着宿主已 drop，资源早就随 `Arc` 走了。
            if let Some(layer) = entry.weak.upgrade() {
                layer.release();
            }
        }
    }

    /// `id` 是否仍在册（`advice §10.12`：供 core 侧 `Surface::render` 打洞前复核句柄有效性）。
    ///
    /// 与 [`layer_ids`](Self::layer_ids) 同源——`live_layers` 已剔掉宿主消失的死项，故这里只看
    /// 登记名即可，无需升级句柄；一次短锁遍历、无分配，可安全地每帧调用（层数被
    /// [`max_layers`](Self::max_layers) 钉在小档位）。
    fn is_registered(&self, id: &str) -> bool {
        self.live_layers().iter().any(|e| e.id == id)
    }

    /// 本帧是否有「只因为层里有新数据」而必须提交的理由。既服务 present 的无脏区跳过判定，
    /// 也服务 core **渲染门**（`app.rs::render_dirty_window`）——后者据此在「UI 零脏组件」时
    /// 依然放行一次提交，否则静止页面上的层帧永远送不到屏（trait 侧语义见
    /// [`StreamSurface::has_pending`]）。
    ///
    /// 一次短锁遍历、无分配：每帧两次（渲染门一次、present 内一次）的开销可忽略，
    /// 层数又被 [`StreamSurface::max_layers`] 钉在小档位（缺省 8）。
    fn has_pending(&self) -> bool {
        self.live_layers().iter().any(|e| e.weak.upgrade().is_some_and(|l| l.wants_present()))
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
    ///
    /// 句柄必须**留在手里**：登记表存的已是 `Weak`（`advice §4.3`），当场 drop 的句柄会在下一次
    /// 遍历时被剔除、名额随即释放——那是修复孤儿层后的预期行为（另有专门用例钉它），本用例要的
    /// 是「8 个活宿主占满」的情形。
    #[test]
    fn layer_count_is_capped() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let mut keep = Vec::new();
        for i in 0..hub.max_layers() {
            keep.push(hub.acquire_layer(&format!("v{i}"), false).expect("上限之内的层应申请成功"));
        }
        assert!(hub.acquire_layer("overflow", false).is_none(), "超过上限须拒绝");
        assert_eq!(hub.layer_count(), hub.max_layers());
    }

    /// 上限可配（`advice §6.3`）：同一个 hub 类型能按调用方给的档位工作，而不是只有常量一档。
    #[test]
    fn max_layers_is_per_hub() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::with_max_layers(&ctx, 2);
        assert_eq!(hub.max_layers(), 2, "档位须能读回（应用据此决定降到几路）");
        let a = hub.acquire_layer("a", false);
        let b = hub.acquire_layer("b", false);
        assert!(a.is_some() && b.is_some(), "上限之内应全部成功");
        assert_eq!(hub.try_acquire_layer("c", false).err(), Some(StreamReject::Capacity));
        // 0 档夹到 1：与其造出一个「永远申请不到层」的注册表，不如留一格并把 warn 交出去。
        assert_eq!(StreamHub::with_max_layers(&ctx, 0).max_layers(), 1);
    }

    /// 拒绝原因要能区分（`advice §6.3`）：「再给几个名额就有」与「这个 id 的层序声明冲突」
    /// 对应用侧是不同的处置（降层数 vs 改声明），一律 `None` 会把 GPU 省下的开销白赔回去。
    #[test]
    fn try_acquire_names_the_reject_reason() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::with_max_layers(&ctx, 1);
        let keep = hub.acquire_layer("v", false).unwrap();
        assert_eq!(hub.try_acquire_layer("v", true).err(), Some(StreamReject::Conflict), "同 id 反向声明 = 冲突");
        assert_eq!(hub.try_acquire_layer("other", false).err(), Some(StreamReject::Capacity), "另起 id = 超限");
        drop(keep);
        assert!(hub.try_acquire_layer("other", false).is_ok(), "宿主释放后同一条申请就该成功");
    }

    /// 孤儿层自动回收（`advice §4.3` 的主修）：宿主句柄全部 drop 后，层既不再占名额也不再
    /// 被列出——**没有调用过一次** `drop_layer`。这正是「分支重建 / 切布局」的真实形状：
    /// 旧实现里这些层会永久挂着，两次切布局后整页静默退回 CPU 通路且不可恢复。
    #[test]
    fn dropped_handles_release_their_slots() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::with_max_layers(&ctx, 2);
        {
            let _a = hub.acquire_layer("cell1", false).unwrap();
            let _b = hub.acquire_layer("cell2", false).unwrap();
            assert_eq!(hub.layer_count(), 2);
            assert_eq!(hub.layer_ids(), vec!["cell1".to_string(), "cell2".to_string()]);
        }
        let c = hub.acquire_layer("cell3", false);
        assert!(c.is_some(), "宿主已消失的层不得继续占名额");
        assert_eq!(hub.layer_count(), 1);
        assert_eq!(hub.layer_ids(), vec!["cell3".to_string()], "layer_ids 只报在册的活层");
        hub.drop_layer("cell3");
        assert_eq!(hub.layer_ids(), Vec::<String>::new());
    }

    /// `advice §10.12` 在册复核出口：`is_registered` 必须如实跟随活注册表——申请到即在册、
    /// `drop_layer` 后即不在册、对未知 id 幂等且不 panic。core 侧 `Surface::render` 据此在
    /// 句柄残留（层已被摘走而 widget 未同步清）时停止打洞，让黑洞自愈；与 `layer_ids` 同口径。
    #[test]
    fn is_registered_tracks_the_live_registry() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        assert!(!hub.is_registered("v"), "尚未申请的 id 不该被判在册");
        let layer = hub.acquire_layer("v", false).unwrap();
        assert!(hub.is_registered("v"), "申请成功后须在册（供 punch 判据放行打洞）");
        assert!(!hub.is_registered("nope"), "未登记的其它 id 须判不在册");
        hub.drop_layer("v");
        assert!(!hub.is_registered("v"), "drop_layer 后须判为不在册（残留句柄据此停止打洞）");
        hub.drop_layer("v"); // 再摘一次：幂等，不得 panic
        assert!(!hub.is_registered("v"), "重复 drop_layer 后仍不在册");
        assert!(!hub.layer_ids().contains(&"v".to_string()), "与 layer_ids 口径一致");
        drop(layer);
    }

    /// 同 id 复用与「宿主已消失」的交界：句柄全 drop 后用同 id 重申请，拿到的应是**新的一层**
    /// （旧的已随 `Arc` 释放，帧序号从头计），而不是一个被 `release()` 封死的僵尸层。
    #[test]
    fn reacquire_after_host_drop_yields_a_fresh_layer() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        {
            let old = hub.acquire_layer("v", false).unwrap();
            old.push_frame(&solid(4, 4, GREEN), 4, 4);
            assert_eq!(old.seq(), 1);
        }
        let fresh = hub.acquire_layer("v", false).unwrap();
        assert_eq!(fresh.seq(), 0, "新层不应继承旧层的帧序号");
        assert!(fresh.push_frame(&solid(4, 4, GREEN), 4, 4), "新层必须还能受理帧");
        assert_eq!(hub.active_count(), 0, "本帧尚未 upload，旧层也不该算作内容");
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

    /// fit 落到像素上（`advice §6.3`）：`set_fit("contain")` 后层只画内接区、矩形两侧回到目标
    /// 底色；同一几何不设 fit 时仍是拉伸铺满——这一对正/负断言同时钉住「新能力生效」与
    /// 「缺省档零回归」（过去使用方得自己算 contain 矩形，每个使用方各算一遍、各自出错）。
    #[test]
    fn set_fit_letterboxes_the_layer_on_screen() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("v", false).unwrap();
        layer.set_rect(0.0, 0.0, 64.0, 32.0);
        layer.push_frame(&solid(16, 16, GREEN), 16, 16);

        let bpr = row_bytes(64);
        // 缺省档 = 拉伸：64×32 整块都是层内容，左端不会露底色。
        let data = composite_offscreen(&ctx, &hub, 64, 32, 1.0, OPAQUE_RED, Sides::Above);
        let (_r, g, _b, _) = px(&data, bpr, 5, 16);
        assert!(near(g, 255), "缺省档应保持拉伸铺满，实得 g={g}");

        // 登记 contain：16×16 源内接成 32×32 居中，x=5 落回 clear 色，x=32 仍是绿。
        layer.set_fit("contain");
        assert!(hub.has_pending(), "改 fit 必须刷一帧 present，否则 uniform 里还是旧映射");
        let data = composite_offscreen(&ctx, &hub, 64, 32, 1.0, OPAQUE_RED, Sides::Above);
        let (r, g, _b, _) = px(&data, bpr, 5, 16);
        assert!(near(r, 255) && near(g, 0), "contain 后左侧应留底色，实得 ({r},{g})");
        let (_r, g, _b, _) = px(&data, bpr, 32, 16);
        assert!(near(g, 255), "内接区仍应显示层内容，实得 g={g}");

        // 同值重复登记不得再置脏（布局每帧重算的页面不该把 set_fit 变成每帧强制提交）。
        hub.prepare(1.0, 64, 32);
        layer.set_fit("contain");
        assert!(!hub.has_pending(), "同值 set_fit 不该催 present");
    }

    /// 带 NV12 feature 的无头 ctx（adapter 支持时申请，否则 None 让用例 SKIP）。
    fn headless_ctx_nv12() -> Option<GpuContext> {
        let instance = crate::instance_from_env();
        let Ok(adapter) = pollster::block_on(
            instance.request_adapter(&wgpu::RequestAdapterOptions::default()),
        ) else { return None };
        if !adapter.features().contains(wgpu::Features::TEXTURE_FORMAT_NV12) {
            return None;
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("stream-nv12-test"),
            required_features: wgpu::Features::TEXTURE_FORMAT_NV12,
            ..Default::default()
        }))
        .ok()?;
        Some(GpuContext::new(device, queue, wgpu::TextureFormat::Bgra8Unorm))
    }

    /// **S2 门禁**：NV12 双平面交帧 → 上传双平面纹理 → GPU 色转 → 回读像素。
    /// BT.601 full range 纯红：Y=76, U=85, V=255 ⇒ 期望回读 (255,0,0)。
    /// 上传量 w*h*1.5（交帧只接 y/uv 两平面，无需 RGBA 缓冲）。
    #[test]
    fn nv12_frame_converts_to_rgb() {
        let Some(ctx) = headless_ctx_nv12() else { eprintln!("SKIP: no NV12 adapter"); return };
        let hub = StreamHub::new(&ctx);
        let layer = hub.acquire_layer("nv12", false).unwrap();
        layer.set_rect(0.0, 0.0, 64.0, 64.0);
        let y = vec![76u8; 64 * 64];
        let mut uv = Vec::with_capacity(64 * 64 / 2);
        for _ in 0..(64 * 64 / 2) { uv.extend_from_slice(&[85, 255]); }
        assert!(layer.push_frame_nv12(&y, &uv, 64, 64, 0, false), "NV12 交帧应受理");
        let data = composite_offscreen(&ctx, &hub, 64, 64, 1.0, OPAQUE_BLACK, Sides::Above);
        let bpr = row_bytes(64);
        let (r, g, b, a) = px(&data, bpr, 32, 32);
        assert!(near(r, 255) && near(g, 0) && near(b, 0) && a == 255,
            "BT.601 full-range 纯红应色转为 (255,0,0)，实得 ({r},{g},{b},{a})");
    }

    /// **S2 门禁**：无 NV12 能力的 device 上 push_frame_nv12 返回 false 回落，不产生帧。
    #[test]
    fn nv12_push_falls_back_when_device_lacks_feature() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let hub = StreamHub::new(&ctx);
        assert!(!hub.nv12_supported, "headless_ctx 未申请 NV12 feature");
        let layer = hub.acquire_layer("nv12", false).unwrap();
        let accepted = layer.push_frame_nv12(&vec![76u8; 16], &vec![128u8; 8], 4, 4, 0, false);
        assert!(!accepted, "无 NV12 feature 时必须回落（返回 false）");
        assert_eq!(layer.seq(), 0, "回落的帧不得推进序号");
    }
}

/// [`fit_mapping`] 与档位夹取的**纯函数**测试：无需 GPU 适配器也能跑（CI 上无适配器的
/// 机器只会跳过 `stream_tests` 的回读用例，几何口径这两条仍必须红）。
#[cfg(test)]
mod fit_tests {
    use super::*;

    fn approx(a: [f32; 4], b: [f32; 4]) -> bool {
        a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < 1e-3)
    }

    /// 缺省档 Fill 必须逐位等于改造前的行为（quad = 目标矩形、uv = 整幅）：任何一轴被动过，
    /// 都是对「直接握 `StreamHandle`、从没调过 set_fit」的既有调用方的观感回归。
    /// 源尺寸未知（还没收到帧）时同样退回拉伸，而不是算出 NaN 或零面积。
    #[test]
    fn fill_keeps_the_legacy_stretch() {
        let m = fit_mapping(FitMode::Fill, (4.0, 8.0, 64.0, 32.0), (16, 16));
        assert!(approx(m.quad, [4.0, 8.0, 64.0, 32.0]) && approx(m.uv, [0.0, 0.0, 1.0, 1.0]));
        let z = fit_mapping(FitMode::Contain, (0.0, 0.0, 64.0, 32.0), (0, 0));
        assert!(approx(z.quad, [0.0, 0.0, 64.0, 32.0]) && approx(z.uv, [0.0, 0.0, 1.0, 1.0]));
    }

    /// contain：等比内接 + 居中留白（只动 quad，绝不裁源）。
    #[test]
    fn contain_inscribes_and_center_without_crop() {
        // 16×16 源进 64×32 ⇒ scale = min(4, 2) = 2 ⇒ 32×32 居中，x 方向左右各留 16。
        let m = fit_mapping(FitMode::Contain, (0.0, 0.0, 64.0, 32.0), (16, 16));
        assert!(approx(m.quad, [16.0, 0.0, 32.0, 32.0]), "实得 {:?}", m.quad);
        assert!(approx(m.uv, [0.0, 0.0, 1.0, 1.0]), "contain 不得裁掉源像素");
    }

    /// cover：铺满矩形 + 居中裁掉超出的一轴（只动 uv，quad 保持整块）。
    #[test]
    fn cover_fills_and_crops_the_long_axis() {
        // 16×16 源进 64×32 ⇒ scale = max(4, 2) = 4 ⇒ 放大到 64×64，纵向只留中间一半。
        let m = fit_mapping(FitMode::Cover, (0.0, 0.0, 64.0, 32.0), (16, 16));
        assert!(approx(m.quad, [0.0, 0.0, 64.0, 32.0]));
        assert!(approx(m.uv, [0.0, 0.25, 1.0, 0.5]), "实得 {:?}", m.uv);
    }

    /// none：按源像素尺寸 1:1 居中；源比矩形大时溢出裁掉，quad 绝不得越出目标矩形。
    #[test]
    fn none_keeps_pixel_size_and_clips_inside_rect() {
        // 源小于目标：16×16 原样摆在 64×32 中央 ⇒ (24, 8, 16, 16)，整幅采样。
        let small = fit_mapping(FitMode::None, (0.0, 0.0, 64.0, 32.0), (16, 16));
        assert!(approx(small.quad, [24.0, 8.0, 16.0, 16.0]), "实得 {:?}", small.quad);
        assert!(approx(small.uv, [0.0, 0.0, 1.0, 1.0]));
        // 源大于目标：64×64 进 32×16 ⇒ 居中盒 (-16,-24,64,64) 与格子求交得 (0,0,32,16)，
        // uv 取源中间那段（横向 16..48、纵向 24..40 像素）。少了 uv 折算会画成「裁掉的仍显示」。
        let big = fit_mapping(FitMode::None, (0.0, 0.0, 32.0, 16.0), (64, 64));
        assert!(approx(big.quad, [0.0, 0.0, 32.0, 16.0]), "quad 不得越出目标矩形：{:?}", big.quad);
        assert!(approx(big.uv, [0.25, 0.375, 0.5, 0.25]), "实得 {:?}", big.uv);
    }

    /// fit 解析口径与 `SurfaceFit::parse` 一致（四值、大小写/空白容错、未知值不猜）。
    #[test]
    fn fit_parse_matches_surface_vocabulary() {
        assert_eq!(FitMode::parse(" CONTAIN "), Some(FitMode::Contain));
        assert_eq!(FitMode::parse("cover"), Some(FitMode::Cover));
        assert_eq!(FitMode::parse("fill"), Some(FitMode::Fill));
        assert_eq!(FitMode::parse("none"), Some(FitMode::None));
        assert_eq!(FitMode::parse("scale-down"), None, "CSS 里存在但本层未实现的关键字不得被静默接受");
    }

    /// 层数档位的夹取：`advice §6.3` 要的是「可配」，不是「随便配」。
    #[test]
    fn max_layer_knob_clamps_to_usable_range() {
        assert_eq!(clamp_max_layers(0, true), 1, "0 档会造出永远申请不到层的注册表");
        assert_eq!(clamp_max_layers(3, true), 3);
        assert_eq!(clamp_max_layers(MAX_LAYERS_HARD_CAP + 100, true), MAX_LAYERS_HARD_CAP);
        assert_eq!(clamp_max_layers(DEFAULT_MAX_LAYERS, false), DEFAULT_MAX_LAYERS);
        assert_eq!(DEFAULT_MAX_LAYERS, 8, "缺省档是对外承诺值（文档同源），改动须显式确认");
    }

    /// **S2 第一拍（可行性验证）**：在可用 adapter 上实际跑通 NV12 双平面纹理的
    /// `create_texture` → `create_view(Plane0/Plane1)` → `write_texture` → 采样绑定组建立。
    /// 这是 roadmap 要求的「先可行性、再实现色转」门——跑通才写 BT.601/709/2020 色转，
    /// 跑不通（后端不支持/API 形态不符）就登记降级、保留 RGBA8，不硬写实现。
    ///
    /// `#[ignore]`：需真实 GPU 适配器，手动 `--ignored` 跑；打印结论而不在能力不足时 fail。
    #[test]
    #[ignore = "S2 GPU 可行性工装：需可用 wgpu adapter，手动 --ignored 跑"]
    fn nv12_feasibility_probe() {
        let instance = crate::instance_from_env();
        let Ok(adapter) = pollster::block_on(
            instance.request_adapter(&wgpu::RequestAdapterOptions::default()),
        ) else {
            eprintln!("[nv12-probe] SKIP: 无可用 adapter");
            return;
        };
        let name = adapter.get_info().name;
        if !adapter.features().contains(wgpu::Features::TEXTURE_FORMAT_NV12) {
            eprintln!("[nv12-probe] backend={name} adapter 不支持 TEXTURE_FORMAT_NV12 ⇒ 登记降级，保留 RGBA8");
            return;
        }
        let Some((device, queue)) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("nv12-feasibility"),
            required_features: wgpu::Features::TEXTURE_FORMAT_NV12,
            ..Default::default()
        }))
        .ok() else {
            eprintln!("[nv12-probe] backend={name} request_device(NV12) 失败 ⇒ 登记降级");
            return;
        };

        // NV12 是双平面：Y 全分辨率 + UV 半分辨率（每像素 2 字节，交错 U/V）。
        let (w, h) = (64u32, 64u32);
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("nv12-probe-tex"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::NV12,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        // 两个平面各自建 view（Plane0 = Y, Plane1 = UV）。
        let y_view = tex.create_view(&wgpu::TextureViewDescriptor {
            aspect: wgpu::TextureAspect::Plane0, ..Default::default()
        });
        let uv_view = tex.create_view(&wgpu::TextureViewDescriptor {
            aspect: wgpu::TextureAspect::Plane1, ..Default::default()
        });
        // write_texture 分平面写：Y 为 w*h 字节，UV 为 w*h/2 字节（两行交错）。
        // 行宽按 256 对齐（wgpu buffer→texture 拷贝约束）。
        let y_bpr = w.next_multiple_of(256);
        let y_data = vec![128u8; y_bpr as usize * h as usize];
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::Plane0,
            },
            &y_data,
            wgpu::TexelCopyBufferLayout {
                offset: 0, bytes_per_row: Some(y_bpr), rows_per_image: Some(h),
            },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        let uv_bpr = w.next_multiple_of(256); // UV 行字节数 = w（U/V 交错），UV 高度 = h/2
        let uv_data = vec![128u8; uv_bpr as usize * (h / 2) as usize];
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::Plane1,
            },
            &uv_data,
            wgpu::TexelCopyBufferLayout {
                offset: 0, bytes_per_row: Some(uv_bpr), rows_per_image: Some(h / 2),
            },
            wgpu::Extent3d { width: w, height: h / 2, depth_or_array_layers: 1 },
        );
        // sample_type 验证：NV12 两平面都是 filterable float，可作为 texture_2d<f32> 采样。
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // 建一个最小 shader 分别采样两平面，验证能绑定 texture_2d<f32> + sampler。
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("nv12-probe-shader"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(r#"
                @group(0) @binding(0) var y_tex: texture_2d<f32>;
                @group(0) @binding(1) var uv_tex: texture_2d<f32>;
                @group(0) @binding(2) var samp: sampler;
                @fragment
                fn fs_main() -> @location(0) vec4f {
                    let y = textureSample(y_tex, samp, vec2f(0.5, 0.5)).r;
                    let uv = textureSample(uv_tex, samp, vec2f(0.5, 0.5)).rg;
                    return vec4f(y, uv.x, uv.y, 1.0);
                }
            "#)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("nv12-probe-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0, visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1, visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2, visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("nv12-probe-bg"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&y_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&uv_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
            ],
        });
        let _ = (&shader, &bg);
        eprintln!(
            "[nv12-probe] backend={name} create_texture(NV12) + view(Plane0/Plane1) + write_texture(两平面) + sample_type(Float filterable) 全部通过 ⇒ S2 可行性成立，可进入色转实现"
        );
    }
}
