//! wgpu GPU 呈现表面（feature "gpu"，仅桌面目标；3D 合成分支另由 feature "3d" 门控）。
//!
//! 替代 [`SoftbufferSurface`](crate::window::window::SoftbufferSurface) 的 CPU 提交路径：
//! tiny-skia 仍负责离屏光栅化（UI 树 / Surface → 窗口 pixmap，**零改动**），本实现只接管
//! 「pixmap → 屏幕」这一步——每帧把 RGBA 像素经 staging buffer 上传为 GPU 纹理，
//! 用一个全屏三角形采样 shader 写入 swapchain 后 present，绕开 softbuffer 的
//! GDI 整幅拷贝 + BitBlt（实测 2160×1440 @200% DPI 下 present p50≈100ms）。
//!
//! 设计约束（与 softbuffer 路径行为对齐）：
//! - **字节级一致的颜色**：swapchain 优先选 `Bgra8Unorm`（非 sRGB，与 Windows DIB 的
//!   0RGB 呈现语义相同），base 纹理用 `Rgba8Unorm` 直接承载 tiny-skia pixmap 字节，
//!   RGBA→BGRA 换位由 fragment shader 完成，不经过任何色彩管理；
//! - **脏区契约**：与 softbuffer 一致地经 `render_to_rgba` + `take_present_damage`
//!   记账；`Some(空)`（画面无变化）时整帧跳过 GPU 提交；Phase 1 上传为整幅，
//!   局部上传是后续优化（记账语义已就绪）；
//! - **回退**：创建失败（无 GPU / 驱动异常 / RDP）由 [`create_present_surface`]
//!   在运行时回退 SoftbufferSurface，不做热切换。

use std::borrow::Cow;
use std::sync::Arc;

use huiyu_gui_graphics::render::Render;
use winit::window::Window as WinitWindow;

use crate::window::window::PresentSurface;

/// 窗口项类型别名（与 window.rs 一致）
type WindowItem = Arc<WinitWindow>;

/// 全屏三角形 blit shader：采样 base 纹理（RGBA8）输出到 BGRA swapchain。
///
/// uv 与 NDC 的对应：屏幕顶边 ndc.y=+1 对应 pixmap 第 0 行（uv.y=0），
/// 三角形超幅出屏（(−1,−3)、(−1,1)、(3,1)），仅 3 个顶点、无顶点缓冲。
const BLIT_SHADER: &str = r#"
@group(0) @binding(0) var base_tex: texture_2d<f32>;
@group(0) @binding(1) var base_samp: sampler;

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> @builtin(position) vec4f {
    var pos = array<vec2f, 3>(vec2f(-1.0, -3.0), vec2f(-1.0, 1.0), vec2f(3.0, 1.0));
    return vec4f(pos[idx], 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) frag_pos: vec4f) -> @location(0) vec4f {
    // frag_pos 即左上原点、y 向下的 swapchain 像素坐标；textureLoad 需要整数
    // texel 坐标（非归一化 uv），故直接用 frag_pos 取整，并与 base 尺寸取小防越界。
    let dims = textureDimensions(base_tex);
    let tc = min(
        vec2i(i32(frag_pos.x), i32(frag_pos.y)),
        vec2i(i32(dims.x) - 1, i32(dims.y) - 1),
    );
    let c = textureLoad(base_tex, tc, 0);
    // base_tex 为 Rgba8Unorm，承载 tiny-skia 预乘 alpha 像素。M8·F2：直接输出预乘
    // 颜色与真实 alpha（配合管线 ONE / ONE_MINUS_SRC_ALPHA 预乘混合），使 2D 层在
    // Scene3D z-order=below 打出的透明洞（c.a=0）上保留已先合成的 3D。不透明区域
    //（c.a=1，预乘 rgb 即实际色）混合结果与旧「强制不透明 + 无混合」逐位一致，零回归。
    // 字节序（Bgra8Unorm）换位由后端处理，此处**不得**手动交换 R/B。
    return vec4f(c.r, c.g, c.b, c.a);
}
"#;

/// `COPY_BYTES_PER_ROW_ALIGNMENT`（wgpu 对 buffer→texture 拷贝行跨距的对齐要求）。
const BYTES_PER_ROW_ALIGNMENT: u32 = 256;

/// wgpu GPU 呈现表面。
pub struct WgpuSurface {
    /// 窗口绑定 surface（'static：内部持有 Arc\<Window\> 句柄所有权）
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// swapchain 配置（resize / Outdated 重配置复用）
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// 底纹理：承载每帧窗口 pixmap（Rgba8Unorm），尺寸随窗口物理尺寸重建
    base_texture: wgpu::Texture,
    base_view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    /// staging buffer：CPU 像素 → GPU 的中转（行距 256 对齐）
    staging: wgpu::Buffer,
    /// 持久 CPU 像素暂存（render_to_rgba 目标，避免每帧分配）
    cpu: Vec<u8>,
    /// 行距对齐后的中转像素（紧凑行距 → 256 对齐行距的逐行拷贝目标，持久复用）
    pad_scratch: Vec<u8>,
    /// 当前物理尺寸（与 config 一致；0 已被钳位为 1）
    width: u32,
    height: u32,
    /// 3D GPU 渲染上下文（Scene3D 组件用，仅 `3d` feature；gpu-only 时无 3D 能力）。
    #[cfg(feature = "3d")]
    gpu_ctx: Option<Arc<crate::render3d::GpuContext>>,
    /// 上一帧有效的 3D 视口缓存（仅 `3d` feature）。
    ///
    /// Scene3D 只在被重渲染的那一帧才向收集器推入视口；hover 其它控件等
    /// 增量帧里收集器 drain 为空，若不兜底会把 3D 区域露出 2D 占位底色（闪烁）。
    /// 空收集 + 增量帧 → 沿用缓存合成（姿态冻结一帧，下个 tick 帧即更新）；
    /// 空收集 + 整树帧（full_tree 标志）→ 清缓存防幽灵视口。
    #[cfg(feature = "3d")]
    cached_viewports_3d: Vec<crate::render3d::types::Viewport3DEntry>,
}

impl WgpuSurface {
    /// 创建并初始化 wgpu 呈现表面；任何一步失败返回 `Err(描述)`（调用方回退 softbuffer）。
    ///
    /// `width`/`height` 为窗口初始物理像素尺寸（>0）。
    pub fn new(window: WindowItem, width: u32, height: u32) -> Result<Self, String> {
        let (width, height) = (width.max(1), height.max(1));

        let instance = wgpu::Instance::default();
        // Arc<Window>: Has(Window|Display)Handle（rwh 0.6 blanket impl）→ owned 'static surface
        let surface = instance
            .create_surface(window)
            .map_err(|e| format!("create_surface: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(
            &wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            },
        ))
        .map_err(|e| format!("request_adapter: {e:?}"))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("huiyu-gui-present"),
            ..Default::default()
        }))
        .map_err(|e| format!("request_device: {e}"))?;

        // swapchain 格式：优先 Bgra8Unorm（非 sRGB，字节级对齐 softbuffer 0RGB 语义）。
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| *f == wgpu::TextureFormat::Bgra8Unorm)
            .or_else(|| caps.formats.first().copied())
            .ok_or_else(|| "surface has no supported format".to_string())?;
        // 窗口内容不透明（透明窗口场景与 softbuffer 一致：alpha 丢弃）。
        let alpha_mode = caps
            .alpha_modes
            .first()
            .copied()
            .unwrap_or(wgpu::CompositeAlphaMode::Auto);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            // 30 新增：默认 Auto（sRGB 同旧语义），不做色彩管理，与 softbuffer 字节级一致。
            color_space: Default::default(),
        };
        surface.configure(&device, &config);

        // —— blit 管线（尺寸无关，只建一次）——
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("present-blit"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(BLIT_SHADER)),
        });
        let bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("present-bgl"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                        count: None,
                    },
                ],
            });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("present-sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("present-layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("present-pipeline"),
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
                    format,
                    // M8·F2：预乘 alpha 混合（base 为 tiny-skia 预乘像素）——不透明区覆盖、
                    // 透明洞（Scene3D below 打洞）保留下方已合成的 3D。opaque 帧与旧 None 等价。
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

        // —— 尺寸相关资源（base 纹理 / bind group / staging）——
        let (base_texture, base_view, bind_group) =
            Self::build_base(&device, width, height, &bind_group_layout, &sampler);
        let staging = Self::build_staging(&device, width, height);
        let cpu = vec![0u8; (width as usize) * (height as usize) * 4];
        let pad_scratch = vec![0u8; Self::staging_size(width, height) as usize];

        // 3D GpuContext（仅 3d feature）：克隆 device/queue（wgpu 内部 Arc，廉价）后构建。
        #[cfg(feature = "3d")]
        let gpu_ctx = Some(Arc::new(crate::render3d::GpuContext::from_device(
            device.clone(),
            queue.clone(),
            format,
        )));

        Ok(Self {
            surface,
            device,
            queue,
            config,
            pipeline,
            bind_group_layout,
            sampler,
            base_texture,
            base_view,
            bind_group,
            staging,
            cpu,
            pad_scratch,
            width,
            height,
            #[cfg(feature = "3d")]
            gpu_ctx,
            #[cfg(feature = "3d")]
            cached_viewports_3d: Vec::new(),
        })
    }

    /// 行字节数对齐到 COPY_BYTES_PER_ROW_ALIGNMENT。
    fn padded_row_bytes(width: u32) -> u32 {
        let raw = width * 4;
        (raw + BYTES_PER_ROW_ALIGNMENT - 1) / BYTES_PER_ROW_ALIGNMENT * BYTES_PER_ROW_ALIGNMENT
    }

    /// 创建底纹理 + 视图 + bind group。
    fn build_base(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        bgl: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
    ) -> (wgpu::Texture, wgpu::TextureView, wgpu::BindGroup) {
        let base_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("present-base"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let base_view = base_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("present-bg"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&base_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        (base_texture, base_view, bind_group)
    }

    /// 创建 staging buffer（容量 = 对齐行距 × 高）。
    fn build_staging(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("present-staging"),
            size: Self::staging_size(width, height),
            usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// staging buffer 字节容量（行距 256 对齐，与 copy_buffer_to_texture layout 一致）。
    fn staging_size(width: u32, height: u32) -> u64 {
        Self::padded_row_bytes(width) as u64 * height as u64
    }

    /// 用当前 config 重新 configure（Outdated / 尺寸失配恢复）。
    fn reconfigure(&self) {
        self.surface.configure(&self.device, &self.config);
    }

    /// 把 cpu 暂存的 RGBA 像素（紧凑行距）上传到 base 纹理：
    /// 逐行重排到 256 对齐行距的 pad_scratch → write_buffer → copy_buffer_to_texture。
    ///
    /// Phase 1 恒整幅上传；脏矩形记账已由调用方消费（take_present_damage），
    /// 局部上传（只写脏行段）留作后续优化。
    fn upload_base(&mut self) {
        let row = Self::padded_row_bytes(self.width) as usize;
        let tight_row = (self.width as usize) * 4;
        self.pad_scratch.clear();
        self.pad_scratch.resize(row * self.height as usize, 0);
        for y in 0..self.height as usize {
            let src_start = y * tight_row;
            let src_end = src_start + tight_row;
            if src_end > self.cpu.len() {
                break;
            }
            let dst = y * row;
            self.pad_scratch[dst..dst + tight_row].copy_from_slice(&self.cpu[src_start..src_end]);
        }
        self.queue.write_buffer(&self.staging, 0, &self.pad_scratch);

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: &self.staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row as u32),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::TexelCopyTextureInfo {
                texture: &self.base_texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(std::iter::once(encoder.finish()));
    }
}

impl PresentSurface for WgpuSurface {
    fn resize(&mut self, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        self.config.width = width;
        self.config.height = height;
        // 不能在 get_current_texture 结果存活时 configure：present 内部不跨调用持有帧。
        self.surface.configure(&self.device, &self.config);
        let (base_texture, base_view, bind_group) = Self::build_base(
            &self.device,
            width,
            height,
            &self.bind_group_layout,
            &self.sampler,
        );
        self.base_texture = base_texture;
        self.base_view = base_view;
        self.bind_group = bind_group;
        self.staging = Self::build_staging(&self.device, width, height);
        self.cpu = vec![0u8; (width as usize) * (height as usize) * 4];
    }

    fn present(&mut self, render: &mut dyn Render) {
        let t0 = std::time::Instant::now();
        // 1) 光栅化 + 拷出整幅 RGBA（脏区记账同步完成）
        let (fw, fh) = match render.render_to_rgba(&mut self.cpu) {
            Some(s) => s,
            None => {
                tracing::error!("WgpuSurface: 渲染器不支持 render_to_rgba，本帧跳过");
                return;
            }
        };
        let t_raster = t0.elapsed();
        // Phase B（仅 3d feature）：取走本帧树渲染阶段（draw → Scene3D.render）推入的 3D 视口。
        // M8·F5：以本渲染器的 window_id 为键只 drain 本窗条目（采集侧 Scene3D.render 持
        // 同一渲染器打同键），多窗口各自 present 不再互窃取对方视口。
        // 视口 rect 为逻辑像素，离屏/合成需物理像素，取 DPI 缩放因子折算。
        #[cfg(feature = "3d")]
        let window_id_3d = render.window_id();
        #[cfg(feature = "3d")]
        let (drained, drained_empty) = {
            let d = crate::component::widget::scene3d::drain_3d_viewports_for(window_id_3d);
            let empty = d.is_empty();
            (d, empty)
        };
        // 消费「本帧跑过整树渲染」标志（按本窗 id，由 render_tree_for_view_sync 等全量入口置位）。
        #[cfg(feature = "3d")]
        let full_tree = crate::component::widget::scene3d::take_full_tree_render(window_id_3d);
        #[cfg(feature = "3d")]
        let scale_3d = render.get_scale_factor();
        // 2) 消费并提交决策：Some(空) = 2D 画面无变化。本帧无新视口推入且 2D 无
        //    变化时整帧跳过（屏幕保持上一帧，3D 也保持上一帧合成结果）。
        let damage = render.take_present_damage();
        let base_dirty = match &damage {
            Some(rects) => !rects.is_empty(),
            None => true,
        };
        #[cfg(feature = "3d")]
        {
            if !base_dirty && drained_empty {
                return;
            }
            // 视口缓存维护：本帧有新视口则刷新缓存；空收集且本帧跑过**整树渲染**，说明
            // Scene3D 已不在页面上（切页/整树重建），清缓存；空收集的增量帧（如 hover 其
            // 它控件触发重绘）沿用上一帧缓存继续合成，避免 3D 区域闪回 2D 占位底色。
            // 注意：不能用 damage 形态近似「整树帧」——hover 大脏区增量帧同样 damage=None，
            // 正是此前 hover 闪烁的误判根因。
            if !drained_empty {
                if full_tree {
                    // 整树帧：收集器即全页视口完整集合 → 整体替换，顺带天然清理
                    // 切页/移除组件后已无人重收集的旧视口。
                    self.cached_viewports_3d = drained;
                } else {
                    // 增量帧：drain 可能是部分集合（仅部分容器被重绘）。若照旧整体替换，
                    // 会把在页但本帧未被重收集的视口丢掉（表现为其它区域 3D 闪烁/消失）。
                    // 按视口 id 合并：同 id 覆盖为新姿态、新 id 追加；合并后剔除 hidden 项
                    // （其清位职责已完成，防跨页反复累积）。
                    for e in drained {
                        match self.cached_viewports_3d.iter_mut().find(|c| c.id == e.id) {
                            Some(slot) => *slot = e,
                            None => self.cached_viewports_3d.push(e),
                        }
                    }
                    self.cached_viewports_3d.retain(|c| !c.hidden);
                }
            } else if full_tree {
                self.cached_viewports_3d.clear();
            }
        }
        // gpu-only（不开 3d）：无 3D 合成能力，2D 无变化即整帧跳过。
        #[cfg(not(feature = "3d"))]
        if !base_dirty {
            return;
        }

        // 3) render 与 surface 尺寸失配的防御（正常时序下 resize_surface 已同步两者）。
        if fw != self.width || fh != self.height {
            let width = fw.max(1);
            let height = fh.max(1);
            self.resize(width, height);
        }

        // 4) 上传底纹理（Phase 1：整幅；含 write_buffer + copy_buffer_to_texture）。
        //    2D 未变化时跳过——base_texture 仍保留上一帧内容，blit 照常可用。
        if base_dirty {
            self.upload_base();
        }
        let t_upload = t0.elapsed() - t_raster;

        // 5) 取 swapchain 帧；Outdated/Timeout 重配置重试一次，Occluded/Lost 丢帧。
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Validation => {
                self.reconfigure();
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
                    other => {
                        tracing::warn!("WgpuSurface: 重配置后仍无法取帧（{other:?}），丢弃本帧");
                        None
                    }
                }
            }
            other => {
                // Occluded（最小化/遮挡）/ Lost：与 softbuffer 路径的跳过语义一致。
                tracing::debug!("WgpuSurface: 窗口不可呈现（{other:?}），丢弃本帧");
                None
            }
        };
        let Some(frame) = frame else { return };
        let t_acquire = t0.elapsed() - t_raster - t_upload;

        // 6) 若本帧有 3D 视口（仅 3d feature）：先把各视口渲染到离屏 MSAA 目标（独立 render pass，
        //    各自的 color/depth attachment），供随后 swapchain pass 采样。
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        #[cfg(feature = "3d")]
        if !self.cached_viewports_3d.is_empty() {
            if let Some(ctx) = self.gpu_ctx.as_ref() {
                ctx.render_offscreen(&self.cached_viewports_3d, scale_3d, &mut encoder);
            }
        }
        // 7) 单一 swapchain render pass：M8·F2 按 z-order 分流——
        //    Clear → composite(below 3D) → 2D blit（预乘混合）→ composite(above 3D)。
        //    仍在同一 pass、同一附件，规避 GL 后端跨 pass Load 内容未定义（白/花屏）。
        //    离屏按「视口在 cached_viewports_3d 中的原始下标」为槽位 key（与 render_offscreen
        //    对齐），故分流列表携带原始 idx，partition 后仍能命中正确的离屏纹理。
        {
            #[cfg(feature = "3d")]
            let (below, above): (
                Vec<(u32, &crate::render3d::types::Viewport3DEntry)>,
                Vec<(u32, &crate::render3d::types::Viewport3DEntry)>,
            ) = self
                .cached_viewports_3d
                .iter()
                .enumerate()
                .map(|(i, vp)| (i as u32, vp))
                .partition(|(_, vp)| vp.z_below);
            let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("present-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            // z-order=below 的 3D 先合成到清屏底色上（随后被 2D blit 覆盖不透明区、
            // 只在 Scene3D 打出的透明洞处穿透）。
            #[cfg(feature = "3d")]
            if !below.is_empty() {
                if let Some(ctx) = self.gpu_ctx.as_ref() {
                    ctx.composite_into_pass(&below, scale_3d, self.width, self.height, &mut pass);
                }
            }
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.draw(0..3, 0..1);
            // z-order=above（默认）的 3D 后合成于 2D 之上（既有行为）。
            #[cfg(feature = "3d")]
            if !above.is_empty() {
                if let Some(ctx) = self.gpu_ctx.as_ref() {
                    ctx.composite_into_pass(&above, scale_3d, self.width, self.height, &mut pass);
                }
            }
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(frame);
        let t_draw = t0.elapsed() - t_raster - t_upload - t_acquire;
        tracing::debug!(
            "[PERF-wgpu] raster={:.1}ms upload={:.1}ms acquire={:.1}ms draw+present={:.1}ms total={:.1}ms",
            t_raster.as_secs_f64() * 1e3,
            t_upload.as_secs_f64() * 1e3,
            t_acquire.as_secs_f64() * 1e3,
            t_draw.as_secs_f64() * 1e3,
            t0.elapsed().as_secs_f64() * 1e3,
        );
    }

    #[cfg(feature = "3d")]
    fn gpu_context(&self) -> Option<&Arc<crate::render3d::GpuContext>> {
        self.gpu_ctx.as_ref()
    }
}
