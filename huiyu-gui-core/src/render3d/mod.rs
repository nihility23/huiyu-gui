//! 3D 渲染子系统（feature "gpu" 门控）。
//!
//! 提供 GpuContext（共享 wgpu 设备/管线）与离屏渲染目标管理，
//! 供 Scene3D 组件与 WgpuSurface 统一渲染管线使用。

pub mod types;
pub mod uniforms;
pub mod primitives;
pub mod pipeline;
pub mod texture;

use std::collections::HashMap;
use std::sync::Mutex;

use wgpu::util::DeviceExt;

use types::{Mesh, Viewport3DEntry};
use texture::TextureHandle;
use uniforms::{ModelUniform, QuadUniform, SceneUniform};

/// 离屏渲染目标（3D pass 输出）：MSAA color + depth，并附带单采样 resolve 纹理供合成采样。
pub struct OffscreenTargets {
    /// 多重采样 color 纹理（PBR pass 写入；非 MSAA 时即为最终可采样结果）
    pub color_texture: wgpu::Texture,
    pub color_view: wgpu::TextureView,
    /// 单采样 resolve 纹理（仅 MSAA 时创建，供 quad 管线采样）
    pub resolve_texture: wgpu::Texture,
    pub resolve_view: wgpu::TextureView,
    /// 多重采样 depth 纹理
    pub depth_texture: wgpu::Texture,
    pub depth_view: wgpu::TextureView,
    /// 是否启用 MSAA（决定 render pass 的 resolve_target 与合成时采样的视图）
    pub msaa: bool,
    pub width: u32,
    pub height: u32,
}

impl OffscreenTargets {
    /// 供合成 quad 采样的视图：MSAA 时取 resolve 结果，否则直接取 color。
    pub fn sample_view(&self) -> &wgpu::TextureView {
        if self.msaa {
            &self.resolve_view
        } else {
            &self.color_view
        }
    }
}


impl OffscreenTargets {
    /// 创建指定尺寸的离屏 color(MSAA)+resolve+depth 纹理组。
    pub fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        color_format: wgpu::TextureFormat,
        depth_format: wgpu::TextureFormat,
        sample_count: u32,
    ) -> Self {
        let color_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("3d-offscreen-color"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: color_format,
            // 非 MSAA 时 color 纹理既是渲染目标又是合成采样源，需 TEXTURE_BINDING；
            // COPY_SRC 供无头回读测试诊断几何是否光栅化（生产不拷贝，开销可忽）。
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let resolve_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("3d-offscreen-resolve"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: color_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("3d-offscreen-depth"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format: depth_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let color_view = color_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let resolve_view = resolve_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
        Self { color_texture, color_view, resolve_texture, resolve_view, depth_texture, depth_view, msaa: sample_count > 1, width, height }
    }
}

/// GPU 3D 渲染上下文：持有设备、管线、共享资源。
/// 由 WgpuSurface 创建，通过 Arc 共享；内部可变缓存用 `RefCell` 以支持 `&self` 渲染。
pub struct GpuContext {
    /// wgpu 设备（与 WgpuSurface 共享同一逻辑设备）
    pub device: wgpu::Device,
    /// wgpu 队列
    pub queue: wgpu::Queue,
    /// PBR 渲染管线
    pub pipeline: wgpu::RenderPipeline,
    /// 视口 quad 合成管线（把 3D 离屏贴到 swapchain）
    pub quad_pipeline: wgpu::RenderPipeline,
    /// 3D 离屏目标颜色纹理格式（与 swapchain 一致）
    pub color_format: wgpu::TextureFormat,
    /// 深度纹理格式
    pub depth_format: wgpu::TextureFormat,
    /// 全局 sampler（线性过滤）
    pub sampler: wgpu::Sampler,
    /// 默认 1x1 白色纹理（无贴图时绑定）
    pub default_texture: TextureHandle,
    /// 场景级 bind group layout
    pub scene_bgl: wgpu::BindGroupLayout,
    /// 模型级 bind group layout
    pub model_bgl: wgpu::BindGroupLayout,
    /// 视口 quad 合成的 bind group layout
    pub quad_bgl: wgpu::BindGroupLayout,
    /// 程序化网格缓存（mesh_type → Mesh），首次使用时惰性注册。
    /// 用 `Mutex` 而非 `RefCell`：WgpuSurface 需满足 `PresentSurface: Send`（要求内部
    /// `Arc<GpuContext>: Sync`），而 wgpu 资源均为 `Send`，Mutex 可提供 Sync。
    mesh_cache: Mutex<HashMap<String, Mesh>>,
    /// 离屏目标缓存（(视口序号,宽,高) → OffscreenTargets），按视口槽位+尺寸复用。
    /// 必须含视口序号：多个同尺寸视口（如两个 320×240）若仅按尺寸作键会共用同一张
    /// 目标，后一个 `LoadOp::Clear` 覆盖前一个，导致所有 quad 都采样最后渲染的内容。
    offscreen_cache: Mutex<HashMap<(u32, u32, u32), OffscreenTargets>>,
}

/// 离屏渲染目标采样数。设为 1 关闭 MSAA：wgpu 的 OpenGL 后端对
/// 「多重采样 color + resolve_target 到可采样纹理」支持不稳（resolve 可能不生效
/// → 合成只读到 clear 色），且嵌入式小视口对 MSAA 需求低。改回 >1 即启用 MSAA。
const MSAA_SAMPLE_COUNT: u32 = 1;

impl GpuContext {
    /// 从已有的 wgpu Device/Queue 创建 3D 上下文。
    /// 由 WgpuSurface::new() 在初始化成功后调用。
    pub fn from_device(
        device: wgpu::Device,
        queue: wgpu::Queue,
        color_format: wgpu::TextureFormat,
    ) -> Self {
        let depth_format = wgpu::TextureFormat::Depth32Float;

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("3d-sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let bundle = pipeline::create_pbr_pipeline(&device, color_format, depth_format, MSAA_SAMPLE_COUNT);
        let pipeline = bundle.pipeline;
        let scene_bgl = bundle.scene_bgl;
        let model_bgl = bundle.model_bgl;

        let quad_bundle = pipeline::create_quad_pipeline(&device, color_format);
        let quad_pipeline = quad_bundle.pipeline;
        let quad_bgl = quad_bundle.bgl;

        let default_texture = TextureHandle::solid_color(&device, &queue, 255, 255, 255, 255);

        Self {
            device,
            queue,
            pipeline,
            quad_pipeline,
            color_format,
            depth_format,
            sampler,
            default_texture,
            scene_bgl,
            model_bgl,
            quad_bgl,
            mesh_cache: Mutex::new(HashMap::new()),
            offscreen_cache: Mutex::new(HashMap::new()),
        }
    }

    /// 惰性注册程序化网格（按 mesh_type 去重）。
    fn ensure_mesh(&self, mesh_type: &str) {
        if self.mesh_cache.lock().unwrap().contains_key(mesh_type) {
            return;
        }
        let (vertices, indices) = match mesh_type {
            "sphere" => primitives::create_sphere(32, 32),
            "plane" => primitives::create_plane(4.0),
            _ => primitives::create_cube(), // 默认 cube
        };
        let mesh = Mesh::new(&self.device, &vertices, &indices);
        self.mesh_cache.lock().unwrap().insert(mesh_type.to_string(), mesh);
    }

    /// 确保指定视口槽位、指定尺寸的离屏目标存在（按 (序号,尺寸) 复用）。
    fn ensure_offscreen(&self, idx: u32, width: u32, height: u32) {
        let key = (idx, width, height);
        if self.offscreen_cache.lock().unwrap().contains_key(&key) {
            return;
        }
        let targets = OffscreenTargets::new(
            &self.device,
            width,
            height,
            self.color_format,
            self.depth_format,
            MSAA_SAMPLE_COUNT,
        );
        self.offscreen_cache.lock().unwrap().insert(key, targets);
    }

    /// 先把本帧所有 3D 视口渲染到各自的离屏 MSAA 目标（resolve 后得到单采样纹理）。
    ///
    /// 每个视口一个独立 render pass（attachment 为离屏 color/depth），追加到调用方 encoder。
    /// 必须在最终 swapchain pass（`composite_into_pass`）之前调用。
    /// `scale` 为 DPI 缩放（逻辑→物理），视口 rect 以逻辑像素给出，离屏尺寸按物理像素。
    pub fn render_offscreen(
        &self,
        viewports: &[Viewport3DEntry],
        scale: f32,
        encoder: &mut wgpu::CommandEncoder,
    ) {
        // —— 逐视口渲染 3D 到离屏（每视口占独立离屏槽位，避免同尺寸相互覆盖）——
        for (i, vp) in viewports.iter().enumerate() {
            let idx = i as u32;
            let rw = (vp.rect[2] * scale).max(1.0) as u32;
            let rh = (vp.rect[3] * scale).max(1.0) as u32;
            if rw == 0 || rh == 0 {
                continue;
            }
            for e in &vp.entities {
                self.ensure_mesh(&e.mesh_type);
            }
            self.ensure_offscreen(idx, rw, rh);

            // 场景 uniform（取首光源；无光源用默认）
            let light = vp.lights.first().cloned().unwrap_or_default();
            let scene_data = SceneUniform::from_scene(&vp.camera, &light, vp.ambient);
            let scene_buf = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("scene-uniform"),
                contents: bytemuck::bytes_of(&scene_data),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            let scene_bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("scene-bg"),
                layout: &self.scene_bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: scene_buf.as_entire_binding(),
                }],
            });

            // 锁定离屏缓存（pass 期间持有；ensure_* 已释放，不与其他锁交叉死锁）
            let offscreen = self.offscreen_cache.lock().unwrap();
            let targets = offscreen.get(&(idx, rw, rh)).unwrap();
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3d-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &targets.color_view,
                        depth_slice: None,
                        resolve_target: if targets.msaa { Some(&targets.resolve_view) } else { None },
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.1,
                                g: 0.1,
                                b: 0.15,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &targets.depth_view,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &scene_bg, &[]);

                let meshes = self.mesh_cache.lock().unwrap();
                for e in &vp.entities {
                    let Some(mesh) = meshes.get(&e.mesh_type) else { continue };
                    let model_data = ModelUniform::from_entity(e.model_matrix, &e.material);
                    let model_buf = self.device.create_buffer_init(
                        &wgpu::util::BufferInitDescriptor {
                            label: Some("model-uniform"),
                            contents: bytemuck::bytes_of(&model_data),
                            usage: wgpu::BufferUsages::UNIFORM,
                        },
                    );
                    let model_bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("model-bg"),
                        layout: &self.model_bgl,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: model_buf.as_entire_binding(),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::TextureView(
                                    &self.default_texture.view,
                                ),
                            },
                            wgpu::BindGroupEntry {
                                binding: 2,
                                resource: wgpu::BindingResource::Sampler(&self.sampler),
                            },
                        ],
                    });
                    pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    pass.set_bind_group(1, &model_bg, &[]);
                    pass.draw_indexed(0..mesh.index_count, 0, 0..1);
                }
            }
            drop(offscreen);
        }
    }

    /// 在已开始的 swapchain render pass 上，把每个视口的 3D 离屏结果作为矩形 quad 叠加绘制。
    ///
    /// 复用调用方的 pass（与 2D blit 同一 render pass、同一 color attachment），
    /// 避免在 GL 等后端上对 swapchain 做跨 pass `Load`（上一 pass 结束后 FBO 内容
    /// 可能被驱动丢弃 → 读到未定义值 → 白/花屏）。
    pub fn composite_into_pass(
        &self,
        viewports: &[Viewport3DEntry],
        scale: f32,
        target_w: u32,
        target_h: u32,
        pass: &mut wgpu::RenderPass<'_>,
    ) {
        pass.set_pipeline(&self.quad_pipeline);
        let offscreen = self.offscreen_cache.lock().unwrap();
        for (i, vp) in viewports.iter().enumerate() {
            let idx = i as u32;
            let rw = (vp.rect[2] * scale).max(1.0) as u32;
            let rh = (vp.rect[3] * scale).max(1.0) as u32;
            let Some(targets) = offscreen.get(&(idx, rw, rh)) else { continue };
            let quad_data = QuadUniform {
                // rect 折算到物理像素（与 target_w/h、离屏尺寸同一坐标系）。
                rect: [vp.rect[0] * scale, vp.rect[1] * scale, rw as f32, rh as f32],
                size: [target_w as f32, target_h as f32],
                _pad: [0.0; 2],
            };
            let quad_buf = self.device.create_buffer_init(
                &wgpu::util::BufferInitDescriptor {
                    label: Some("quad-uniform"),
                    contents: bytemuck::bytes_of(&quad_data),
                    usage: wgpu::BufferUsages::UNIFORM,
                },
            );
            let quad_bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("quad-bg"),
                layout: &self.quad_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(targets.sample_view()),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: quad_buf.as_entire_binding(),
                    },
                ],
            });
            pass.set_bind_group(0, &quad_bg, &[]);
            pass.draw(0..6, 0..1);
        }
    }
}

/// 无头离屏回读测试：不依赖窗口/surface，直接验证 PBR pass 是否把几何光栅化进了
/// 离屏 color 纹理（区分「PBR pass 没画」与「合成了但没贴对」两类黑底问题）。
#[cfg(test)]
mod readback_tests {
    use super::*;
    use crate::render3d::types::{Camera, Entity3DData, Light, PbrMaterial, Viewport3DEntry};

    fn headless_ctx() -> Option<GpuContext> {
        let instance = wgpu::Instance::default();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("3d-test"),
            ..Default::default()
        }))
        .ok()?;
        Some(GpuContext::from_device(device, queue, wgpu::TextureFormat::Bgra8Unorm))
    }

    #[test]
    fn offscreen_renders_geometry() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let vp = Viewport3DEntry {
            rect: [0.0, 0.0, w as f32, h as f32],
            camera: Camera {
                position: glam::Vec3::new(0.0, 0.0, 4.0),
                target: glam::Vec3::ZERO,
                up: glam::Vec3::Y,
                fov_deg: 45.0,
                near: 0.1,
                far: 100.0,
                aspect: 1.0,
            },
            lights: vec![Light::default()],
            ambient: [0.3, 0.3, 0.3],
            entities: vec![Entity3DData {
                mesh_type: "cube".to_string(),
                mesh_id: 0,
                material: PbrMaterial { base_color: [0.9, 0.2, 0.2, 1.0], metallic: 0.0, roughness: 0.5, _pad: [0.0; 2] },
                model_matrix: glam::Mat4::IDENTITY,
            }],
        };
        let mut encoder = ctx.device.create_command_encoder(&Default::default());
        ctx.render_offscreen(std::slice::from_ref(&vp), 1.0, &mut encoder);
        ctx.queue.submit(std::iter::once(encoder.finish()));

        let bpr = (w * 4).next_multiple_of(256);
        let buf = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (bpr * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        {
            let targets = ctx.offscreen_cache.lock().unwrap();
            let t = targets.get(&(0, w, h)).expect("offscreen target missing");
            let mut enc = ctx.device.create_command_encoder(&Default::default());
            enc.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &t.color_texture,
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
        }

        let slice = buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| { let _ = tx.send(r); });
        ctx.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        rx.recv().unwrap().expect("map");
        let data = {
            let view = slice.get_mapped_range().expect("mapped range");
            view.to_vec()
        };
        buf.unmap();

        // 离屏 clear 色 (0.1,0.1,0.15) 在 Rgba8Unorm 下≈ (26,26,38)。
        // 统计与 clear 明显不同的像素（几何应覆盖中心大块）。
        let mut diff = 0u32;
        for y in 0..h {
            for x in 0..w {
                let i = (y * bpr + x * 4) as usize;
                let (r, g, b) = (data[i] as i32, data[i + 1] as i32, data[i + 2] as i32);
                if (r - 26).abs() > 12 || (g - 26).abs() > 12 || (b - 38).abs() > 12 {
                    diff += 1;
                }
            }
        }
        eprintln!("offscreen pixels differing from clear: {diff} / {}", w * h);
        assert!(diff > 2000, "PBR pass 未向离屏写入几何（diff={diff}）");
    }

    /// 复刻 present() 的真实时序：同一 encoder 内先 render_offscreen、再在
    /// 一个 swapchain 风格的 target 上 begin pass + composite_into_pass，回读 target。
    /// target 初始 Clear 黑；若 quad 正常合成，应覆盖为离屏内容（navy+几何）。
    #[test]
    fn composite_renders_quad() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let vp = Viewport3DEntry {
            rect: [0.0, 0.0, w as f32, h as f32],
            camera: Camera {
                position: glam::Vec3::new(0.0, 0.0, 4.0),
                target: glam::Vec3::ZERO,
                up: glam::Vec3::Y,
                fov_deg: 45.0,
                near: 0.1,
                far: 100.0,
                aspect: 1.0,
            },
            lights: vec![Light::default()],
            ambient: [0.3, 0.3, 0.3],
            entities: vec![Entity3DData {
                mesh_type: "cube".to_string(),
                mesh_id: 0,
                material: PbrMaterial { base_color: [0.9, 0.2, 0.2, 1.0], metallic: 0.0, roughness: 0.5, _pad: [0.0; 2] },
                model_matrix: glam::Mat4::IDENTITY,
            }],
        };

        let target = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("swap-like"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.color_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let tview = target.create_view(&Default::default());

        let mut enc = ctx.device.create_command_encoder(&Default::default());
        ctx.render_offscreen(std::slice::from_ref(&vp), 1.0, &mut enc);
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("swap-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &tview,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            ctx.composite_into_pass(std::slice::from_ref(&vp), 1.0, w, h, &mut pass);
        }
        ctx.queue.submit(std::iter::once(enc.finish()));

        let bpr = (w * 4).next_multiple_of(256);
        let buf = ctx.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rb2"),
            size: (bpr * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        {
            let mut enc2 = ctx.device.create_command_encoder(&Default::default());
            enc2.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo { texture: &target, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bpr), rows_per_image: Some(h) } },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            ctx.queue.submit(std::iter::once(enc2.finish()));
        }
        let slice = buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| { let _ = tx.send(r); });
        ctx.device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        rx.recv().unwrap().expect("map");
        let data = slice.get_mapped_range().expect("mapped range").to_vec();
        buf.unmap();

        // target 初始为黑；quad 合成后应非黑（离屏 navy 底 + 红立方体）。
        let mut nonblack = 0u32;
        for px in data.chunks_exact(bpr as usize).flat_map(|row| row.chunks_exact(4)) {
            if px[0] > 8 || px[1] > 8 || px[2] > 8 {
                nonblack += 1;
            }
        }
        eprintln!("composite target non-black pixels: {nonblack} / {}", w * h);
        assert!(nonblack > 2000, "合成 quad 未贴出离屏内容（nonblack={nonblack}）");
    }
}
