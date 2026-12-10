//! GPU 光栅管线的 WGSL 着色器与每绘制 uniform 布局（纯色 / 线性渐变，预乘 alpha）。
//!
//! 顶点为物理像素坐标（y 向下、原点左上），顶点着色器换算到 NDC；片元据 `num_stops`
//! 分派：`0` → 平铺 `color`（纯色）；`>0` → 沿 `start→end`（过图形包围盒的渐变轴，物理像素）
//! 求插值参数 `t`，按 `stops_pos/stops_color` 采样。所有颜色以**预乘 alpha** 输出，管线用
//! `ONE / ONE_MINUS_SRC_ALPHA` over 混合（与既有 blit/软渲语义一致）。
//!
//! 一个 uniform 缓冲容纳多个 256 对齐槽位，逐绘制用 dynamic offset 取槽，免每帧重建 bind group。

use bytemuck::{Pod, Zeroable};

/// MSAA 采样数（离屏纹理 sample_count，配合 resolve 抗锯齿）。
pub const SAMPLE_COUNT: u32 = 4;

/// 单条绘制命令的 uniform（224 字节，槽位按 min_uniform_buffer_offset_alignment 向上取整）。
/// 字段顺序/填充与 WGSL `DrawUniform` 逐字节对齐（Rust 侧靠显式 `_pad*` 复刻 vec4 的 16 对齐）。
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct DrawUniform {
    /// 帧尺寸（物理像素），供 px→NDC 换算。
    pub resolution: [f32; 2],
    /// 渐变轴起点（物理像素）。
    pub start: [f32; 2],
    /// 渐变轴终点（物理像素）。
    pub end: [f32; 2],
    /// 色标数量（0 = 纯色）。上限 [`MAX_STOPS`]。
    pub num_stops: u32,
    pub _pad1: u32,
    /// 纯色（预乘 RGBA 0..1）；`num_stops==0` 时片元直接返回。
    pub color: [f32; 4],
    /// 色标颜色（预乘 RGBA 0..1），最多 8 个。vec4 数组天然 16 对齐（uniform 寻址要求）。
    pub stops_color: [[f32; 4]; MAX_STOPS],
    /// 色标位置（0..1，升序），存于每个 vec4 的 `.x`（uniform 标量数组需 16 对齐，故不用 `array<f32,N>`）。
    pub stops_pos: [[f32; 4]; MAX_STOPS],
}

/// uniform 内可容纳的最大色标数。
pub const MAX_STOPS: usize = 8;

/// WGSL 源码（单一 pipeline：顶点 + 片元，靠 uniform 分支区分纯色/渐变）。
pub const SHADER: &str = r#"
struct DrawUniform {
    resolution: vec2<f32>,
    start: vec2<f32>,
    end: vec2<f32>,
    num_stops: u32,
    _pad1: u32,
    color: vec4<f32>,
    stops_color: array<vec4<f32>, 8>,
    stops_pos: array<vec4<f32>, 8>,
};

@group(0) @binding(0)
var<uniform> u: DrawUniform;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec2<f32>,
};

@vertex
fn vs_main(@location(0) pos: vec2<f32>) -> VsOut {
    var out: VsOut;
    let ndc_x = (pos.x / u.resolution.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (pos.y / u.resolution.y) * 2.0;
    out.clip = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    out.world = pos;
    return out;
}

// 沿色标序列对 t∈[0,1] 求预乘颜色（首尾之外取端点色——等价 SpreadMode::Pad）。
fn sample_color(t: f32) -> vec4<f32> {
    let n = i32(u.num_stops);
    if (n <= 0) {
        return u.color;
    }
    var prev_p = u.stops_pos[0].x;
    var prev_c = u.stops_color[0];
    for (var i: i32 = 1; i < n; i = i + 1) {
        let p = u.stops_pos[i].x;
        let c = u.stops_color[i];
        if (t <= p) {
            let span = p - prev_p;
            let f = select(0.0, (t - prev_p) / span, span > 0.0);
            return mix(prev_c, c, f);
        }
        prev_p = p;
        prev_c = c;
    }
    return prev_c;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    if (u.num_stops == 0u) {
        return u.color;
    }
    let dir = u.end - u.start;
    let len2 = dot(dir, dir);
    var t = 0.0;
    if (len2 > 1e-6) {
        t = clamp(dot(in.world - u.start, dir) / len2, 0.0, 1.0);
    }
    return sample_color(t);
}
"#;

/// 由已编译着色器模块构建渲染管线（绑定/顶点布局与本模块 uniform、`[f32;2]` 顶点对齐）。
pub fn build_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    build_pipeline_with_samples(device, format, shader, bgl, SAMPLE_COUNT)
}

pub fn build_pipeline_with_samples(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
    samples: u32,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("huiyu-wgpu-raster-layout"),
        bind_group_layouts: &[Some(bgl)],
        ..Default::default()
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("huiyu-wgpu-raster-pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 8, // [f32;2]
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 0,
                    shader_location: 0,
                }],
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Cw, // y 向下屏幕坐标：顺时针为正面
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: samples,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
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
        multiview_mask: None,
        cache: None,
    })
}

/// 文字顶点：位置已 CPU 换算为 NDC，附 atlas UV 与**预乘**字形颜色。
/// 布局 = `pos: vec2` (0) + `uv: vec2` (8) + `color: vec4` (16)，`array_stride=32`。
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct TextVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

/// 文字管线 WGSL：从 **R8 灰度 atlas** 采样单通道覆盖度 `cov`，与逐顶点预乘色相乘
/// 得预乘输出（`color.rgb * cov`、`color.a * cov`），与图元/图像同一 `ONE/ONE_MINUS_SRC_ALPHA` over 混合。
/// 放弃 LCD 子像素（`TEXT_SUBPIXEL`）：字形以 cosmic-text `Format::Alpha` 灰度光栅，覆盖度自带 AA。
pub const TEXT_SHADER: &str = r#"
@group(0) @binding(0)
var tex_sampler: sampler;
@group(0) @binding(1)
var img_tex: texture_2d<f32>;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_text(
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
) -> VsOut {
    var out: VsOut;
    out.clip = vec4<f32>(pos, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    return out;
}

@fragment
fn fs_text(in: VsOut) -> @location(0) vec4<f32> {
    let cov = textureSample(img_tex, tex_sampler, in.uv).r;
    return in.color * cov;
}
"#;

/// 文字管线的 bind group layout：binding0 过滤采样器、binding1 2D atlas 纹理（R8 可过滤）。
pub fn build_text_bgl(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("huiyu-wgpu-text-bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    })
}

/// 由已编译文字着色器模块构建字形 atlas 采样管线（顶点 stride 32：pos vec2 + uv vec2 + color vec4）。
pub fn build_text_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    build_text_pipeline_with_samples(device, format, shader, bgl, SAMPLE_COUNT)
}

pub fn build_text_pipeline_with_samples(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
    samples: u32,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("huiyu-wgpu-text-layout"),
        bind_group_layouts: &[Some(bgl)],
        ..Default::default()
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("huiyu-wgpu-text-pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_text"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 32, // TextVertex
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 0,
                        shader_location: 0,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 8,
                        shader_location: 1,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x4,
                        offset: 16,
                        shader_location: 2,
                    },
                ],
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Cw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: samples,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_text"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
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
        multiview_mask: None,
        cache: None,
    })
}

/// 图像顶点：位置已 CPU 换算为 NDC（免图元管线那套 resolution uniform），附 UV。
/// 布局 = `pos: vec2` (offset 0) + `uv: vec2` (offset 8)，`array_stride=16`。
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct TextureVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
}

/// 图像采样管线 WGSL：顶点直通（NDC），片元采样**预乘 alpha** RGBA8 纹理。
/// 采样器用 `sampling` binding（Linear/ClampToEdge，在 host 侧建），与图元管线同一 over 混合。
pub const IMAGE_SHADER: &str = r#"
@group(0) @binding(0)
var tex_sampler: sampler;
@group(0) @binding(1)
var img_tex: texture_2d<f32>;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_img(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>) -> VsOut {
    var out: VsOut;
    out.clip = vec4<f32>(pos, 0.0, 1.0);
    out.uv = uv;
    return out;
}

@fragment
fn fs_img(in: VsOut) -> @location(0) vec4<f32> {
    return textureSample(img_tex, tex_sampler, in.uv);
}
"#;

/// 图像管线的 bind group layout：binding0 过滤采样器、binding1 2D RGBA 纹理。
pub fn build_image_bgl(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("huiyu-wgpu-image-bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    })
}

/// 合成管线：把 MSAA resolve 结果（预乘 alpha、透明背景）**整幅 src-over 合成**到
/// **持久单采样 framebuffer**（真源画布）。与图像管线共用 `IMAGE_SHADER`/`image_bgl`
/// （采样纹理 + 直通 NDC 顶点），唯一区别是 `multisample.count = 1`（目标 framebuffer 是
/// 单采样纹理，管线采样数须与之一致，否则 wgpu 校验报 sample count 不匹配）。
/// 每帧：图元先渲进 msaa（透明清底）→ resolve → 本管线合成进 framebuffer；copy-back
/// （save/restore/滚动/resize 保留）则直接在 framebuffer 上做 `copy_texture_to_texture`。
pub fn build_composite_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("huiyu-wgpu-composite-layout"),
        bind_group_layouts: &[Some(bgl)],
        ..Default::default()
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("huiyu-wgpu-composite-pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_img"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 16, // TextureVertex
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 0,
                        shader_location: 0,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 8,
                        shader_location: 1,
                    },
                ],
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Cw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None,
        // 目标是单采样 framebuffer：采样数必须为 1（区别于 msaa 上的图元/图像/文字管线）。
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_img"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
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
        multiview_mask: None,
        cache: None,
    })
}

/// 打洞管线：把 framebuffer 指定矩形**擦为全透明**（预乘 RGBA 全 0），供 Scene3D
/// `z-order=below` 在 2D 层打洞（等价 tiny-skia `punch_transparent` 写 (0,0,0,0) 进 pixmap）。
///
/// 复用图元管线的 [`SHADER`]（`vs_main`/`fs_main`）与 `[f32;2]` 顶点布局、同一 uniform `bgl`
/// （片元输出被混合因子清零，着色器结果无关紧要）。关键区别：
/// - `multisample.count = 1`（目标 framebuffer 单采样，与 [`build_composite_pipeline`] 同理）；
/// - 混合 `src=Zero / dst=Zero`（`result = 0*src + 0*dst = 0`）：不覆盖为底色、而写 alpha=0，
///   令下层（先合成的 3D quad / 透明窗口背后的内容）从洞中穿透显示。绘制矩形由调用侧按裁剪
///   交集用 `set_scissor_rect` 限定，故只擦目标区、不动邻居像素。
pub fn build_punch_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("huiyu-wgpu-punch-layout"),
        bind_group_layouts: &[Some(bgl)],
        ..Default::default()
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("huiyu-wgpu-punch-pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 8, // [f32;2]
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 0,
                    shader_location: 0,
                }],
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Cw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None,
        // 目标是单采样 framebuffer：采样数须为 1（区别于 msaa 上的图元管线）。
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                // Zero/Zero：输出与目标皆乘 0 → 写 (0,0,0,0)，即擦为全透明（打洞）。
                blend: Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::Zero,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Zero,
                        dst_factor: wgpu::BlendFactor::Zero,
                        operation: wgpu::BlendOperation::Add,
                    },
                }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// 由已编译图像着色器模块构建纹理管线（顶点 stride 16：pos vec2 + uv vec2）。
pub fn build_image_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    build_image_pipeline_with_samples(device, format, shader, bgl, SAMPLE_COUNT)
}

pub fn build_image_pipeline_with_samples(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
    samples: u32,
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("huiyu-wgpu-image-layout"),
        bind_group_layouts: &[Some(bgl)],
        ..Default::default()
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("huiyu-wgpu-image-pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_img"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: 16, // TextureVertex
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &[
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 0,
                        shader_location: 0,
                    },
                    wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 8,
                        shader_location: 1,
                    },
                ],
            })],
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Cw,
            cull_mode: None,
            polygon_mode: wgpu::PolygonMode::Fill,
            unclipped_depth: false,
            conservative: false,
        },
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: samples,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_img"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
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
        multiview_mask: None,
        cache: None,
    })
}
