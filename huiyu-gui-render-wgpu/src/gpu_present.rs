//! wgpu GPU 直出呈现表面（本 crate 的呈现层，由 `window_parts` 工厂装配）。
//!
//! 配合 [`WgpuRender`](crate::WgpuRender)（GPU 光栅后端）使用的**呈现层**：光栅与出帧都在 GPU（"GPU 直出"），
//! present 不从渲染器读 CPU 像素（无 `render_to_rgba` 回读），而是把渲染器的持久 framebuffer
//! 帧纹理 blit 到 swapchain。
//!
//! 关键约束：纹理 copy / 采样的源（`WgpuRender` 的帧纹理）与目标（swapchain 纹理）必须同属一个
//! `wgpu::Device`。故本呈现面**不自建 device**，而是与 [`WgpuRender`] 共享同一 [`GpuContext`]
//! ——二者由 [`create_gpu_window_parts`](crate::window_parts::create_gpu_window_parts) 协同
//! 创建（adapter 以窗口 surface 兼容为准，surface/config 在此建）。
//!
//! 纯 2D（不开 `3d`）：据渲染器脏区做全幅 / 局部 `copy_texture_to_texture`（`as_any_mut` downcast
//! 取 WgpuRender 帧纹理，该 downcast 完全在 `render-wgpu` feature 内、feature-local）。
//!
//! 3D（开 `3d`）：present 改为**单一 swapchain render pass** 全帧合成——
//! `Clear → composite(below 3D) → 2D blit（采样 framebuffer、预乘混合保 punch 洞）→ composite(above 3D)`。
//! 3D 视口由 Scene3D 在树渲染阶段推入全局收集器，本 present 按本窗 `window_id` drain；离屏渲染 +
//! 合成经内嵌的 [`render3d::GpuContext`]（与 WgpuRender 同 device）完成。脏区/视口缓存语义与原
//! GPU 呈现面对齐：`Some(空) + 空收集` 整帧跳过；增量帧沿用缓存、整树帧清空/替换缓存防幽灵视口。

#[cfg(feature = "3d")]
use std::borrow::Cow;
#[cfg(feature = "3d")]
use std::sync::Arc;

#[cfg(not(feature = "3d"))]
use huiyu_gui_graphics::render::DamageRect;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::render::PresentSurface;

use crate::gpu_context::GpuContext;
use crate::wgpu_render::WgpuRender;

/// 全屏三角形 blit shader（仅 `3d` 合成路径）：采样 GPU 直出 framebuffer（单采样、格式 = swapchain
/// ctx.format）写入 swapchain。uv 与 NDC 的对应：屏幕顶边 ndc.y=+1 对应 framebuffer 第 0 行
/// （uv.y=0），三角形超幅出屏（(−1,−3)、(−1,1)、(3,1)），仅 3 个顶点、无顶点缓冲。
#[cfg(feature = "3d")]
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
    // frag_pos 即左上原点、y 向下的 swapchain 像素坐标；textureLoad 需整数 texel 坐标，
    // 与 base 尺寸取小防越界。base_tex 承载 WgpuRender 预乘 alpha 像素，直接输出预乘颜色
    // 与真实 alpha（配合管线 ONE / ONE_MINUS_SRC_ALPHA 预乘混合），使 2D 层在 Scene3D
    // z-order=below 打出的透明洞（c.a=0）上保留已先合成的 3D。不透明区（c.a=1）混合结果
    // 与旧无混合整幅 copy 逐位一致。字节序换位由后端处理，此处**不得**手动交换 R/B。
    let dims = textureDimensions(base_tex);
    let tc = min(
        vec2i(i32(frag_pos.x), i32(frag_pos.y)),
        vec2i(i32(dims.x) - 1, i32(dims.y) - 1),
    );
    let c = textureLoad(base_tex, tc, 0);
    return vec4f(c.r, c.g, c.b, c.a);
}
"#;

/// wgpu GPU 直出呈现表面（M2：采本渲染器帧纹理 blit swapchain；`3d`：swapchain pass 内合成 3D）。
pub struct GpuPresent {
    surface: wgpu::Surface<'static>,
    ctx: GpuContext,
    config: wgpu::SurfaceConfiguration,
    width: u32,
    height: u32,
    // —— 3D 合成资源（仅 `3d` feature；尺寸无关的 blit 管线 + 与 WgpuRender 同 device 的 render3d 上下文）——
    /// 2D blit 管线：采样 framebuffer、预乘混合写入 swapchain。
    #[cfg(feature = "3d")]
    blit_pipeline: wgpu::RenderPipeline,
    /// blit 管线绑定组布局（帧纹理 + sampler）。
    #[cfg(feature = "3d")]
    blit_bgl: wgpu::BindGroupLayout,
    /// blit 采样器（Nearest，textureLoad 不做过滤）。
    #[cfg(feature = "3d")]
    blit_sampler: wgpu::Sampler,
    /// 3D GPU 渲染上下文（Scene3D 组件用，与 WgpuRender 共享 device/queue/format）。
    #[cfg(feature = "3d")]
    gpu_ctx: Option<Arc<crate::render3d::GpuContext>>,
    /// 上一帧有效的 3D 视口缓存（仅 `3d` feature）。
    ///
    /// Scene3D 只在被重渲染的那一帧才向收集器推入视口；hover 其它控件等增量帧里收集器
    /// drain 为空，若不兜底会把 3D 区域露出 2D 占位底色（闪烁）。空收集 + 增量帧 → 沿用缓存
    /// 合成（姿态冻结一帧，下个 tick 帧即更新）；空收集 + 整树帧（full_tree 标志）→ 清缓存防幽灵视口。
    #[cfg(feature = "3d")]
    cached_viewports_3d: Vec<crate::render3d::types::Viewport3DEntry>,
}

// wasm32 下 wgpu 走 WebGPU backend，`Surface/GpuContext(Device/Queue)` 内含 `Rc<..>` → 原生 `!Send`，
// 而 `PresentSurface: Send` 要求 Send。`wasm32-unknown-unknown` 单线程、无真并发，故补 `unsafe impl Send`
// 是 Sound 的（对齐 `WgpuRender` 与既有 `WebCanvasSurface`）。桌面原生类型 auto Send 生效，仅在 wasm 显式补。
// `PresentSurface` 只要求 `Send`（无 `Sync`），故此处不补 `Sync`。
#[cfg(target_arch = "wasm32")]
unsafe impl Send for GpuPresent {}

impl GpuPresent {
    /// 由已建 surface + 共享上下文 + 已选 config 组装（不新建 device）。
    pub fn from_parts(
        surface: wgpu::Surface<'static>,
        ctx: GpuContext,
        config: wgpu::SurfaceConfiguration,
        width: u32,
        height: u32,
    ) -> Self {
        // 3D blit 管线 + render3d 上下文（尺寸无关，只建一次）：render3d::GpuContext 复用
        // WgpuRender 的 device/queue/format（克隆 wgpu 内部 Arc，廉价），跨 device 采样/copy 才合法。
        #[cfg(feature = "3d")]
        let (blit_pipeline, blit_bgl, blit_sampler) = Self::build_blit(&ctx.device, ctx.format);
        #[cfg(feature = "3d")]
        let gpu_ctx = Some(Arc::new(crate::render3d::GpuContext::from_device(
            ctx.device.clone(),
            ctx.queue.clone(),
            ctx.format,
        )));

        Self {
            surface,
            ctx,
            config,
            width,
            height,
            #[cfg(feature = "3d")]
            blit_pipeline,
            #[cfg(feature = "3d")]
            blit_bgl,
            #[cfg(feature = "3d")]
            blit_sampler,
            #[cfg(feature = "3d")]
            gpu_ctx,
            #[cfg(feature = "3d")]
            cached_viewports_3d: Vec::new(),
        }
    }

    /// 建 2D blit 管线（采样 framebuffer 全屏三角、预乘 alpha 混合写入 `format`）+ 绑定组布局 + sampler。
    /// 管线尺寸无关，仅 `3d` 合成路径用（纯 2D 走 `copy_texture_to_texture` 无需管线）。
    #[cfg(feature = "3d")]
    fn build_blit(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
    ) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout, wgpu::Sampler) {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gpu-present-blit"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(BLIT_SHADER)),
        });
        let blit_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gpu-present-bgl"),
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
        let blit_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("gpu-present-sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gpu-present-layout"),
            bind_group_layouts: &[Some(&blit_bgl)],
            ..Default::default()
        });
        let blit_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("gpu-present-pipeline"),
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
                    // 预乘 alpha 混合（framebuffer 为 WgpuRender 预乘像素）：不透明区覆盖、
                    // 透明洞（Scene3D below 打洞）保留下方已合成的 3D。opaque 帧与旧 copy 等价。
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
        (blit_pipeline, blit_bgl, blit_sampler)
    }

    /// 用当前 config 重新 configure（Outdated / 尺寸失配恢复）。
    fn reconfigure(&self) {
        self.surface.configure(&self.ctx.device, &self.config);
    }

    /// 取当前帧纹理（surface 帧的底层 `wgpu::Texture`）。遇 Outdated/重配则重试一次，
    /// Occluded/Lost 丢帧返回 `None`。
    fn acquire_frame(&mut self) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            wgpu::CurrentSurfaceTexture::Outdated
            | wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Validation => {
                self.reconfigure();
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
                    other => {
                        tracing::warn!("GpuPresent: 重配置后仍无法取帧（{other:?}），丢弃本帧");
                        None
                    }
                }
            }
            other => {
                tracing::debug!("GpuPresent: 窗口不可呈现（{other:?}），丢弃本帧");
                None
            }
        }
    }
}

impl PresentSurface for GpuPresent {
    fn resize(&mut self, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if width == self.width && height == self.height {
            return;
        }
        self.width = width;
        self.height = height;
        self.config.width = width;
        self.config.height = height;
        self.reconfigure();
    }

    fn present(&mut self, render: &mut dyn Render) {
        // 采本渲染器帧纹理：downcast 到 WgpuRender（`frame_texture` 内部落帧 flush 后返回持久
        // framebuffer 纹理句柄）。该 downcast 完全在 `render-wgpu` feature 内、feature-local。
        let Some(w) = render.as_any_mut().downcast_mut::<WgpuRender>() else { return };

        // —— 纯 2D（不开 3d）：全幅 / 逐脏矩形 copy_texture_to_texture，保留脏区优化 ——
        #[cfg(not(feature = "3d"))]
        {
            // `take_present_damage` 归一本帧提交脏区：`Some(空)`=无变化（跳过提交）、
            // `None`=全幅、`Some(rects)`=逐矩形局部 copy。
            let src = w.frame_texture();
            let rects: Option<Vec<DamageRect>> = match w.take_present_damage() {
                Some(v) if v.is_empty() => return, // 画面无变化：不取帧、不提交（免无效全屏拷贝）。
                other => other,
            };

            let Some(frame) = self.acquire_frame() else { return };

            let mut encoder = self
                .ctx
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("gpu-present-blit"),
                });
            // 源（framebuffer，格式=ctx.format、单采样）→ 目标（swapchain 帧纹理，同格式）。
            match rects {
                // 全幅：整幅 copy（首帧/resize/清屏/脏区过多）。
                None => encoder.copy_texture_to_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &src,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::TexelCopyTextureInfo {
                        texture: &frame.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::Extent3d {
                        width: self.width,
                        height: self.height,
                        depth_or_array_layers: 1,
                    },
                ),
                // 局部：逐脏矩形 copy（源/目标同坐标、同尺寸），仅搬运变化区。
                Some(rs) => {
                    for r in rs {
                        // 裁到 swapchain 尺寸：防瞬态尺寸失配时 copy 越界触发验证错（硬 panic）。
                        let x = r.x.min(self.width);
                        let y = r.y.min(self.height);
                        let width = r.width.min(self.width - x);
                        let height = r.height.min(self.height - y);
                        if width == 0 || height == 0 {
                            continue;
                        }
                        let origin = wgpu::Origin3d { x, y, z: 0 };
                        encoder.copy_texture_to_texture(
                            wgpu::TexelCopyTextureInfo {
                                texture: &src,
                                mip_level: 0,
                                origin,
                                aspect: wgpu::TextureAspect::All,
                            },
                            wgpu::TexelCopyTextureInfo {
                                texture: &frame.texture,
                                mip_level: 0,
                                origin,
                                aspect: wgpu::TextureAspect::All,
                            },
                            wgpu::Extent3d {
                                width,
                                height,
                                depth_or_array_layers: 1,
                            },
                        );
                    }
                }
            }
            self.ctx.queue.submit(std::iter::once(encoder.finish()));
            self.ctx.queue.present(frame);
        }

        // —— 3D（开 `3d`）：单 swapchain render pass 全帧合成（2D blit 采样 framebuffer + 3D 离屏合成）——
        #[cfg(feature = "3d")]
        {
            let window_id = w.window_id();
            let scale_3d = w.get_scale_factor();
            // 取走本帧树渲染阶段（draw → Scene3D.render）推入的 3D 视口，以本渲染器 window_id
            // 为键只 drain 本窗条目（采集侧 Scene3D.render 持同一渲染器打同键），多窗互不窃取。
            let drained = crate::render3d::collector::drain_3d_viewports_for(window_id);
            let drained_empty = drained.is_empty();
            // 消费「本帧跑过整树渲染」标志（按本窗 id，由全量渲染入口置位）。
            let full_tree = crate::render3d::collector::take_full_tree_render(window_id);
            let src = w.frame_texture();

            let base_dirty = match w.take_present_damage() {
                Some(rects) => !rects.is_empty(),
                None => true,
            };
            // 2D 无变化且本帧无新视口推入 → 整帧跳过（屏幕保持上一帧，3D 亦保持上一帧合成结果）。
            if !base_dirty && drained_empty {
                return;
            }
            // 视口缓存维护：本帧有新视口刷新缓存；空收集且本帧跑过**整树渲染** → 清缓存（Scene3D
            // 已不在页面）；空收集的增量帧沿用缓存继续合成（防 3D 区闪回 2D 占位底色）。不能用
            // damage 形态近似「整树帧」——hover 大脏区增量帧同样 damage=None，正是此前误判闪烁根因。
            if !drained_empty {
                if full_tree {
                    self.cached_viewports_3d = drained;
                } else {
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

            let Some(frame) = self.acquire_frame() else { return };

            let mut encoder = self
                .ctx
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("gpu-present-3d"),
                });
            // 有 3D 视口：先把各视口渲染到离屏（独立 render pass），供随后 swapchain pass 采样。
            if !self.cached_viewports_3d.is_empty() {
                if let Some(ctx) = self.gpu_ctx.as_ref() {
                    ctx.render_offscreen(&self.cached_viewports_3d, scale_3d, &mut encoder);
                }
            }
            // 采样 framebuffer 的绑定组每帧重建（framebuffer 随 resize 重建，每帧建天然跟随新纹理）。
            let base_view = src.create_view(&wgpu::TextureViewDescriptor::default());
            let bind_group =
                self.ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("gpu-present-3d-bg"),
                    layout: &self.blit_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&base_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.blit_sampler),
                        },
                    ],
                });
            // 单一 swapchain render pass：按 z-order 分流——
            // Clear → composite(below 3D) → 2D blit（预乘混合）→ composite(above 3D)。
            // 同一 pass、同一附件，规避 GL 后端跨 pass Load 内容未定义（白/花屏）。离屏按「视口在
            // cached_viewports_3d 中的原始下标」为槽位 key（与 render_offscreen 对齐），分流携带原始 idx。
            {
                let (below, above): (
                    Vec<(u32, &crate::render3d::types::Viewport3DEntry)>,
                    Vec<(u32, &crate::render3d::types::Viewport3DEntry)>,
                ) = self
                    .cached_viewports_3d
                    .iter()
                    .enumerate()
                    .map(|(i, vp)| (i as u32, vp))
                    .partition(|(_, vp)| vp.z_below);
                let swap_view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("gpu-present-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &swap_view,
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
                if !below.is_empty() {
                    if let Some(ctx) = self.gpu_ctx.as_ref() {
                        ctx.composite_into_pass(&below, scale_3d, self.width, self.height, &mut pass);
                    }
                }
                pass.set_pipeline(&self.blit_pipeline);
                pass.set_bind_group(0, &bind_group, &[]);
                pass.draw(0..3, 0..1);
                // z-order=above（默认）的 3D 后合成于 2D 之上。
                if !above.is_empty() {
                    if let Some(ctx) = self.gpu_ctx.as_ref() {
                        ctx.composite_into_pass(&above, scale_3d, self.width, self.height, &mut pass);
                    }
                }
            }
            self.ctx.queue.submit(std::iter::once(encoder.finish()));
            self.ctx.queue.present(frame);
        }
    }
}
