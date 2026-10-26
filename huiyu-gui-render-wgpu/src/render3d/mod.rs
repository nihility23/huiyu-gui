//! 3D 渲染子系统（本 crate feature "3d" 门控）。
//!
//! 提供 GpuContext（共享 wgpu 设备/管线）与离屏渲染目标管理，
//! 供呈现层 `GpuPresent` 的 swapchain 3D 合成与 core 的 Scene3D 组件使用。

pub mod types;
pub mod uniforms;
pub mod primitives;
pub mod pipeline;
pub mod texture;
pub mod gltf_loader;
pub mod pick;
pub mod tangents;
pub mod asset_image;
pub mod collector;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use wgpu::util::DeviceExt;

use types::{Mesh, Viewport3DEntry};
use texture::TextureHandle;
use uniforms::{ModelUniform, QuadUniform, SceneShadow, SceneUniform, SHADOW_MAP_SIZE};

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
            // RENDER_ATTACHMENT 供 MSAA resolve 写入；TEXTURE_BINDING 供 MSAA 回读测试
            // 与合成共用；COPY_SRC 仅无头测试使用（生产不拷贝，开销可忽）。
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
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

/// 池化的「均匀缓冲 + 绑定组」对（M8·G1）：同 key 帧间复用同一 buffer/bind group，
/// 每帧仅 `queue.write_buffer` 更新数据，消除逐帧 create_buffer_init/create_bind_group。
struct PooledBind {
    buf: wgpu::Buffer,
    bg: wgpu::BindGroup,
}

/// M8·C3：为方向光构建光空间正交投影矩阵（View*Proj）：沿光线反方向距离原点 30
/// 单位处看向原点，覆盖 ±8 正交视锥（near 0.1 / far 60，场景惯例实体居中 ±4）。
/// 光向接近竖直时 up 切换到 Z 防 look_at 退化。纯函数供单测钉住。
pub fn shadow_light_matrix(direction: glam::Vec3) -> glam::Mat4 {
    let dir = direction.normalize_or_zero();
    let up = if dir.y.abs() > 0.99 { glam::Vec3::Z } else { glam::Vec3::Y };
    let eye = -dir * 30.0;
    let view = glam::Mat4::look_at_rh(eye, glam::Vec3::ZERO, up);
    let proj = glam::Mat4::orthographic_rh(-8.0, 8.0, -8.0, 8.0, 0.1, 60.0);
    proj * view
}

/// M8·G4：视口逻辑尺寸 → 物理像素尺寸（截断取整、至少 1 像素，与既有行为一致）。
/// 离屏分配与合成 scissor 共用同一入口，保证 DPI 分数缩放（1.25/1.5）下尺寸一致。
pub fn physical_size(rect: [f32; 4], scale: f32) -> (u32, u32) {
    (
        (rect[2] * scale).max(1.0) as u32,
        (rect[3] * scale).max(1.0) as u32,
    )
}

/// M8·G4：可见窗 = rect ∩ clip ∩ 物理目标边界的 scissor（物理像素）。
/// 返回 `(x, y, w, h)`；交集为空返回 None（整块被遮挡，不合成）。
///
/// 屏幕边界先折回逻辑坐标再与 rect/clip 求交（scale=1 时与原公式逐位一致），
/// 避免高 DPI 下 scissor 越过 attachment 触发 wgpu 校验错误。
pub fn visible_scissor(
    rect: [f32; 4],
    clip: [f32; 4],
    target_w: u32,
    target_h: u32,
    scale: f32,
) -> Option<(u32, u32, u32, u32)> {
    let inv = if scale > 0.0 { 1.0 / scale } else { 1.0 };
    let max_x = target_w as f32 * inv;
    let max_y = target_h as f32 * inv;
    let x1 = (rect[0].max(clip[0]).max(0.0) * scale) as u32;
    let y1 = (rect[1].max(clip[1]).max(0.0) * scale) as u32;
    let x2 = ((rect[0] + rect[2]).min(clip[0] + clip[2]).min(max_x).max(0.0) * scale).ceil() as u32;
    let y2 = ((rect[1] + rect[3]).min(clip[1] + clip[3]).min(max_y).max(0.0) * scale).ceil() as u32;
    let x1 = x1.min(target_w);
    let y1 = y1.min(target_h);
    let x2 = x2.min(target_w);
    let y2 = y2.min(target_h);
    if x2 <= x1 || y2 <= y1 {
        None
    } else {
        Some((x1, y1, x2 - x1, y2 - y1))
    }
}

/// GPU 3D 渲染上下文：持有设备、管线、共享资源。
/// 由 GpuPresent 创建，通过 Arc 共享；内部可变缓存用 `Mutex` 以支持 `&self` 渲染
/// 并满足 `Send`（UI 单线程语义下仅作类型层面载体）。
pub struct GpuContext {
    /// wgpu 设备（与 GpuPresent 共享同一逻辑设备）
    pub device: wgpu::Device,
    /// wgpu 队列
    pub queue: wgpu::Queue,
    /// PBR 渲染管线
    pub pipeline: wgpu::RenderPipeline,
    /// M8·G2：MSAA 4x PBR 管线（与主管线共用同一份 scene/model BGL 实例）。
    /// `None` = 设备/格式不支持 4x 或 `HYGUI_DISABLE_MSAA` 置位；此时视口
    /// `msaa: 4` 自动降级为 1x（见 [`GpuContext::effective_samples`]）。
    pub pipeline_msaa4: Option<wgpu::RenderPipeline>,
    /// M8·C3：阴影深度管线（复用同一份 scene/model layout，无片元阶段）
    pub shadow_pipeline: wgpu::RenderPipeline,
    /// M8·C3：shadow map 采样器（Nearest + ClampToEdge，shader 手动 3×3 PCF）
    pub shadow_sampler: wgpu::Sampler,
    /// M8·C3：1×1 默认深度图（恒为 1.0=无遮挡）；阴影关闭时占坑绑定，
    /// 保证 scene bind group 在任意开关态都满足 layout（GL 后端零风险）
    pub default_shadow_view: wgpu::TextureView,
    /// M8·C3：shadow map 缓存（视口序号 → (纹理, 视图)），固定分辨率不随视口尺寸
    pub shadow_cache: Mutex<HashMap<u32, (wgpu::Texture, wgpu::TextureView)>>,
    /// 视口 quad 合成管线（把 3D 离屏贴到 swapchain）
    pub quad_pipeline: wgpu::RenderPipeline,
    /// 3D 离屏目标颜色纹理格式（与 swapchain 一致）
    pub color_format: wgpu::TextureFormat,
    /// 深度纹理格式
    pub depth_format: wgpu::TextureFormat,
    /// 全局 sampler（线性过滤 + Repeat 寻址：材质 uv_tiling>1 即平铺贴图）
    pub sampler: wgpu::Sampler,
    /// 默认 1x1 白色纹理（无贴图时绑定；Arc 便于写入实体绑定池）
    pub default_texture: Arc<TextureHandle>,
    /// M8·B3：默认 1×1 中性法线纹理 (128,128,255,255 ≈ (0.5,0.5,1))——
    /// 无法线贴图时绑定，TBN 扰动后回退几何法线（零回归）。
    pub default_normal_texture: Arc<TextureHandle>,
    /// M8·B3：默认 1×1 metallic-roughness 占位纹理（mr_enabled=0 时不采样，仅保证绑定完整性）。
    pub default_mr_texture: Arc<TextureHandle>,
    /// 场景级 bind group layout
    pub scene_bgl: wgpu::BindGroupLayout,
    /// 模型级 bind group layout
    pub model_bgl: wgpu::BindGroupLayout,
    /// 视口 quad 合成的 bind group layout
    pub quad_bgl: wgpu::BindGroupLayout,
    /// 程序化网格缓存（mesh_type → Mesh），首次使用时惰性注册。
    /// 用 `Mutex` 而非 `RefCell`：GpuPresent 需满足 `PresentSurface: Send`（要求内部
    /// `Arc<GpuContext>: Sync`），而 wgpu 资源均为 `Send`，Mutex 可提供 Sync。
    mesh_cache: Mutex<HashMap<String, Mesh>>,
    /// glTF 自定义网格缓存（资源路径 → GPU Mesh），CPU 数据来自 gltf_loader 全局缓存。
    custom_mesh_cache: Mutex<HashMap<String, Mesh>>,
    /// Albedo 贴图缓存（资源路径 → GPU 纹理），首次使用时经 AssetProvider + image 解码上传。
    texture_cache: Mutex<HashMap<String, Arc<TextureHandle>>>,
    /// 离屏目标缓存（(视口序号,宽,高,采样数) → OffscreenTargets），按视口槽位+尺寸
    /// +采样数复用。必须含视口序号：多个同尺寸视口（如两个 320×240）若仅按尺寸作键
    /// 会共用同一张目标，后一个 `LoadOp::Clear` 覆盖前一个，导致所有 quad 都采样最后
    /// 渲染的内容。采样数也必须入键：1x/4x 的纹理与管线不可混用。
    offscreen_cache: Mutex<HashMap<(u32, u32, u32, u32), OffscreenTargets>>,
    /// G1 池：场景 uniform 缓冲+绑定组（按 (视口序号, 阴影绑定态)）——阴影开关切换
    /// 时绑定的深度纹理不同（真 shadow map vs 1×1 默认），换 key 重建防旧绑定冻结。
    scene_pool: Mutex<HashMap<(u32, bool), PooledBind>>,
    /// G1 池：模型 uniform 缓冲+绑定组（按 (视口序号, 实体序号, 网格类型, 贴图路径, 法线贴图路径, MR 贴图路径)）——
    /// 材质参数变化仅走 write_buffer；贴图/网格/法线/MR 贴图切换换 key 自动重建绑定。
    model_pool: Mutex<HashMap<(u32, u32, String, String, String, String), PooledBind>>,
    /// G1 池：合成 quad uniform+绑定组（按 (视口序号,宽,高,采样数)，尺寸/采样数变即换 key）
    quad_pool: Mutex<HashMap<(u32, u32, u32, u32), PooledBind>>,
}

/// M8·G2：可选 MSAA 的采样数上限（DSL `msaa: 4`）。默认 1（关闭）保持既有页面
/// 逐位零回归；显式开启后还需设备/格式支持 4x，否则渲染层自动降级。
/// 后端矩阵（真机取证，`WGPU_BACKEND=<vk|dx12|gl>` 逐后端跑本测试模块）：
/// Vulkan / DX12 下 4x 管线建成、resolve 回读与 1x 一致；GL 下根本走不到 MSAA——
/// `pbr-pipeline` 创建即失败（naga 不能把「depth texture 的 `textureLoad`」翻成 GLSL），
/// 故 Scene3D 在 GL 后端整体不可用，与采样数无关。`HYGUI_DISABLE_MSAA=1` 仍保留，
/// 用于在「管线能建、但 resolve 实测不生效」的驱动上强制回 1x（已验证降级链路）。
const MSAA_MAX_SAMPLE_COUNT: u32 = 4;

/// G2：4x MSAA 能力判定——颜色/深度格式均需保证支持 4x，颜色格式还需支持
/// 自动 resolve（否则合成只能读到多重采样附件），且未置 `HYGUI_DISABLE_MSAA`。
/// `guaranteed_format_features` 基于 WebGPU 规范的格式保证（不依赖 adapter 参数）。
fn msaa4_supported(color_format: wgpu::TextureFormat, depth_format: wgpu::TextureFormat) -> bool {
    let disabled = std::env::var_os("HYGUI_DISABLE_MSAA")
        .is_some_and(|v| !v.is_empty() && v.to_string_lossy() != "0");
    if disabled {
        return false;
    }
    let color_flags = color_format
        .guaranteed_format_features(wgpu::Features::empty())
        .flags;
    let depth_flags = depth_format
        .guaranteed_format_features(wgpu::Features::empty())
        .flags;
    color_flags.sample_count_supported(MSAA_MAX_SAMPLE_COUNT)
        && color_flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE)
        && depth_flags.sample_count_supported(MSAA_MAX_SAMPLE_COUNT)
}

impl GpuContext {
    /// 从已有的 wgpu Device/Queue 创建 3D 上下文。
    /// 由 GpuPresent::from_parts() 在初始化成功后调用。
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
            // Repeat 寻址：配合材质 uv_tiling/uv_offset，tiling>1 即平铺（M8·B2）。
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            ..Default::default()
        });

        let bundle = pipeline::create_pbr_pipeline(&device, color_format, depth_format, 1);
        let pipeline = bundle.pipeline;
        let scene_bgl = bundle.scene_bgl;
        let model_bgl = bundle.model_bgl;

        // M8·G2：4x 管线与主管线共享同一份 BGL 实例（绑定组可跨管线复用）；
        // 设备/格式不支持或显式禁用时保持 None，视口 msaa=4 自动降级。
        let pipeline_msaa4 = if msaa4_supported(color_format, depth_format) {
            Some(pipeline::create_pbr_pipeline_with_layout(
                &device,
                color_format,
                depth_format,
                MSAA_MAX_SAMPLE_COUNT,
                &scene_bgl,
                &model_bgl,
            ))
        } else {
            None
        };

        // M8·C3：阴影管线复用主管线同一份 layout 实例（绑定组共用，不变量 3）
        let shadow_pipeline =
            pipeline::create_shadow_pipeline(&device, depth_format, &scene_bgl, &model_bgl);
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("3d-shadow-sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        // 1×1 默认深度图：wgpu 禁止向 Depth32Float 做宿主拷贝（write_texture forbidden），
        // 改用 depth-only clear pass 初始化为 1.0（无遮挡）→ 采样比较恒通过
        let default_shadow = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("3d-shadow-default"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: depth_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let default_shadow_view = default_shadow.create_view(&wgpu::TextureViewDescriptor::default());
        {
            let mut enc = device.create_command_encoder(&Default::default());
            let init_pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("3d-shadow-default-init"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &default_shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            drop(init_pass);
            queue.submit(std::iter::once(enc.finish()));
        }

        let quad_bundle = pipeline::create_quad_pipeline(&device, color_format);
        let quad_pipeline = quad_bundle.pipeline;
        let quad_bgl = quad_bundle.bgl;

        let default_texture = Arc::new(TextureHandle::solid_color(&device, &queue, 255, 255, 255, 255));
        // M8·B3：中性法线 1×1（切空间 +Z），无 normal-texture 时绑定→零回归
        let default_normal_texture = Arc::new(TextureHandle::solid_color(&device, &queue, 128, 128, 255, 255));
        // M8·B3：MR 占位 1×1（mr_enabled=0 不采样，值无关）
        let default_mr_texture = Arc::new(TextureHandle::solid_color(&device, &queue, 0, 0, 0, 255));

        Self {
            device,
            queue,
            pipeline,
            pipeline_msaa4,
            shadow_pipeline,
            shadow_sampler,
            default_shadow_view,
            shadow_cache: Mutex::new(HashMap::new()),
            quad_pipeline,
            color_format,
            depth_format,
            sampler,
            default_texture,
            default_normal_texture,
            default_mr_texture,
            scene_bgl,
            model_bgl,
            quad_bgl,
            mesh_cache: Mutex::new(HashMap::new()),
            custom_mesh_cache: Mutex::new(HashMap::new()),
            texture_cache: Mutex::new(HashMap::new()),
            offscreen_cache: Mutex::new(HashMap::new()),
            scene_pool: Mutex::new(HashMap::new()),
            model_pool: Mutex::new(HashMap::new()),
            quad_pool: Mutex::new(HashMap::new()),
        }
    }

    /// 惰性注册程序化网格（按 mesh_type 去重，M8·A1 图元扩充）。
    fn ensure_mesh(&self, mesh_type: &str) {
        if mesh_type == "gltf" {
            return; // glTF 走 ensure_custom_mesh
        }
        if self.mesh_cache.lock().unwrap().contains_key(mesh_type) {
            return;
        }
        // 与 CPU 拾取共用同一 mesh_type→几何映射（单一事实源，分段数不漂移）。
        let Some((vertices, indices)) = primitives::primitive_cpu_mesh(mesh_type) else {
            return;
        };
        let mesh = Mesh::new(&self.device, &vertices, &indices);
        self.mesh_cache.lock().unwrap().insert(mesh_type.to_string(), mesh);
    }

    /// 惰性上传 glTF 自定义网格（按资源路径去重）；CPU 数据取自 gltf_loader 全局缓存。
    fn ensure_custom_mesh(&self, path: &str) {
        if self.custom_mesh_cache.lock().unwrap().contains_key(path) {
            return;
        }
        let Some(cpu) = gltf_loader::cpu_mesh(path) else { return };
        let mesh = Mesh::new(&self.device, &cpu.vertices, &cpu.indices);
        self.custom_mesh_cache.lock().unwrap().insert(path.to_string(), mesh);
    }

    /// 确保贴图已上传并返回其 GPU 纹理句柄（Arc 复用）；路径无效/解码失败返回 None
    /// （调用回退绑定白色 1×1，M8·B1）。
    fn ensure_texture(&self, path: &str) -> Option<Arc<TextureHandle>> {
        if let Some(hit) = self.texture_cache.lock().ok()?.get(path) {
            return Some(Arc::clone(hit));
        }
        let decoded = asset_image::load_rgba(path)?;
        let handle = Arc::new(TextureHandle::from_rgba(
            &self.device,
            &self.queue,
            decoded.width,
            decoded.height,
            &decoded.data,
        ));
        self.texture_cache
            .lock()
            .ok()
            .map(|mut c| c.insert(path.to_string(), Arc::clone(&handle)));
        Some(handle)
    }

    /// G1：取/建视口场景绑定组，并把本帧 SceneUniform 写入复用缓冲。
    /// key 含阴影绑定态：开关切换时绑定的深度纹理不同，换 key 重建绑定组。
    fn scene_bind(&self, idx: u32, data: &SceneUniform, shadow_view: &wgpu::TextureView, shadow_on: bool) -> wgpu::BindGroup {
        let key = (idx, shadow_on);
        let bytes = bytemuck::bytes_of(data);
        let mut pool = self.scene_pool.lock().unwrap();
        if let Some(hit) = pool.get(&key) {
            self.queue.write_buffer(&hit.buf, 0, bytes);
            return hit.bg.clone();
        }
        let buf = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("scene-uniform-pool"),
            contents: bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene-bg-pool"),
            layout: &self.scene_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() },
                // M8·C3：shadow map（或 1×1 默认全亮图）+ 非过滤 sampler
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&self.shadow_sampler),
                },
            ],
        });
        pool.insert(key, PooledBind { buf, bg: bg.clone() });
        bg
    }

    /// G1：取/建实体模型绑定组（key 含网格类型与贴图路径，切换即重建），
    /// 材质/变换数据每帧写入复用缓冲。
    fn model_bind(&self, vp_idx: u32, entity_idx: u32, entity: &types::Entity3DData, data: &ModelUniform) -> wgpu::BindGroup {
        let tex_key = entity.texture_path.clone().unwrap_or_default();
        let normal_key = entity.normal_texture_path.clone().unwrap_or_default();
        let mr_key = entity.mr_texture_path.clone().unwrap_or_default();
        let key = (vp_idx, entity_idx, entity.mesh_type.clone(), tex_key.clone(), normal_key.clone(), mr_key.clone());
        let bytes = bytemuck::bytes_of(data);
        let mut pool = self.model_pool.lock().unwrap();
        if let Some(hit) = pool.get(&key) {
            self.queue.write_buffer(&hit.buf, 0, bytes);
            return hit.bg.clone();
        }
        let buf = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("model-uniform-pool"),
            contents: bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        // B1 贴图接线：有路径且加载成功绑真实纹理，否则白色 1×1（乘 base_color 等价纯色）。
        let texture = if tex_key.is_empty() {
            Arc::clone(&self.default_texture)
        } else {
            self.ensure_texture(&tex_key).unwrap_or_else(|| Arc::clone(&self.default_texture))
        };
        // M8·B3：法线贴图——有路径绑真实切空间图，否则中性 1×1（TBN 回退几何法线）。
        let normal_texture = if normal_key.is_empty() {
            Arc::clone(&self.default_normal_texture)
        } else {
            self.ensure_texture(&normal_key).unwrap_or_else(|| Arc::clone(&self.default_normal_texture))
        };
        // M8·B3：metallic-roughness 贴图——有路径绑真实图（mr_enabled 由着色器据此开启），
        // 否则默认占位图（不采样）。
        let mr_texture = if mr_key.is_empty() {
            Arc::clone(&self.default_mr_texture)
        } else {
            self.ensure_texture(&mr_key).unwrap_or_else(|| Arc::clone(&self.default_mr_texture))
        };
        let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("model-bg-pool"),
            layout: &self.model_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&normal_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&mr_texture.view),
                },
            ],
        });
        pool.insert(key, PooledBind { buf, bg: bg.clone() });
        bg
    }

    /// M8·G2：把视口请求的采样数按能力降为实际可用档（仅 1 / 4 两档）。
    fn effective_samples(&self, requested: u32) -> u32 {
        if requested >= MSAA_MAX_SAMPLE_COUNT && self.pipeline_msaa4.is_some() {
            MSAA_MAX_SAMPLE_COUNT
        } else {
            1
        }
    }

    /// M8·G2：按实际采样数取 PBR 管线（降级时回落主管线）。
    fn pipeline_for(&self, samples: u32) -> &wgpu::RenderPipeline {
        if samples > 1 {
            self.pipeline_msaa4.as_ref().unwrap_or(&self.pipeline)
        } else {
            &self.pipeline
        }
    }

    /// 确保指定视口槽位、尺寸与采样数的离屏目标存在（按 key 复用）。
    fn ensure_offscreen(&self, idx: u32, width: u32, height: u32, samples: u32) {
        let key = (idx, width, height, samples);
        if self.offscreen_cache.lock().unwrap().contains_key(&key) {
            return;
        }
        let targets = OffscreenTargets::new(
            &self.device,
            width,
            height,
            self.color_format,
            self.depth_format,
            samples,
        );
        self.offscreen_cache.lock().unwrap().insert(key, targets);
    }

    /// M8·C3：确保视口序号对应的 shadow map 存在（固定 1024² Depth32Float，
    /// RENDER_ATTACHMENT 供 shadow pass 写、TEXTURE_BINDING 供 PBR 采样）。
    /// 按视口槽位而非尺寸缓存：阴影分辨率与视口大小解耦。
    fn ensure_shadow(&self, idx: u32) {
        if self.shadow_cache.lock().unwrap().contains_key(&idx) {
            return;
        }
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("3d-shadow-map"),
            size: wgpu::Extent3d {
                width: SHADOW_MAP_SIZE,
                height: SHADOW_MAP_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.depth_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        self.shadow_cache.lock().unwrap().insert(idx, (tex, view));
    }

    /// 先把本帧所有 3D 视口渲染到各自的离屏目标（非 MSAA 时 color 即可采样）。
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
            // F1：hidden/零尺寸视口（Scene3D 完全滚出宿主视口时注册的清位项）跳过离屏；
            // enumerate 序号照常递进，与 composite_into_pass 的槽位对齐保持一致。
            if vp.hidden || vp.rect[2] <= 0.0 || vp.rect[3] <= 0.0 {
                continue;
            }
            let idx = i as u32;
            let (rw, rh) = physical_size(vp.rect, scale);
            if rw == 0 || rh == 0 {
                continue;
            }
            // M8·G2：按视口请求的采样数选管线/离屏目标；能力不足时降级 1x。
            let samples = self.effective_samples(vp.msaa);
            // 惰性注册本视口用到的网格（程序化图元 / glTF 自定义）
            for e in &vp.entities {
                if e.mesh_type == "gltf" {
                    if let Some(key) = e.mesh_key.as_deref() {
                        self.ensure_custom_mesh(key);
                    }
                } else {
                    self.ensure_mesh(&e.mesh_type);
                }
            }
            self.ensure_offscreen(idx, rw, rh, samples);

            // M8·C3：shadow pass 规划——仅第一盏方向光（lights[0] 且 Directional）投影，
            // 与着色器 i==0u 受遮蔽语义严格一致；关闭/无方向光时绑 1×1 默认深度图占坑
            // （shadow_params.x=0 → 着色器完全跳过采样，与无阴影行为逐位一致）。
            let first_dir = vp
                .lights
                .first()
                .filter(|l| matches!(l.kind, types::LightKind::Directional))
                .map(|l| l.direction);
            let shadow_on = vp.shadow_enabled && first_dir.is_some();
            let scene_shadow = match first_dir {
                Some(d) if vp.shadow_enabled => SceneShadow {
                    light_view_proj: shadow_light_matrix(d).to_cols_array_2d(),
                    enabled: true,
                },
                _ => SceneShadow::default(),
            };
            if shadow_on {
                self.ensure_shadow(idx);
            }
            let shadow_view: Option<wgpu::TextureView> = if shadow_on {
                self.shadow_cache.lock().unwrap().get(&idx).map(|(_, v)| v.clone())
            } else {
                None
            };

            // 场景 uniform（多光源打包，超出上限截断）；G1 缓冲/绑定组池化复用
            let scene_data =
                SceneUniform::from_scene(&vp.camera, &vp.lights, vp.ambient, &vp.env, &scene_shadow);
            let scene_bg = self.scene_bind(
                idx,
                &scene_data,
                shadow_view.as_ref().unwrap_or(&self.default_shadow_view),
                shadow_on,
            );

            // M8·C3：shadow map 先写入（depth-only pass），结束后再进原 PBR pass——
            // 同一 encoder 内顺序提交。注意：shadow pass 内不能复用 scene_bg——它把
            // 本帧要写深度的同一张纹理绑为采样源，触发 wgpu usage-scope 独占冲突
            // （DEPTH_STENCIL_WRITE 与 RESOURCE 不可共存于单 pass）；改用键 (idx,false)
            // 的池化绑定组（同一 uniform 缓冲内容、binding 3 绑 1×1 占位图），
            // depth-only 管线无片元阶段，多余绑定不被采样，行为等价。
            if let Some(sv) = shadow_view {
                let shadow_pass_bg =
                    self.scene_bind(idx, &scene_data, &self.default_shadow_view, false);
                let mut spass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3d-shadow-pass"),
                    color_attachments: &[],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &sv,
                        depth_ops: Some(wgpu::Operations {
                            load: wgpu::LoadOp::Clear(1.0),
                            store: wgpu::StoreOp::Store,
                        }),
                        stencil_ops: None,
                    }),
                    ..Default::default()
                });
                spass.set_pipeline(&self.shadow_pipeline);
                spass.set_bind_group(0, &shadow_pass_bg, &[]);
                let s_meshes = self.mesh_cache.lock().unwrap();
                let s_customs = self.custom_mesh_cache.lock().unwrap();
                for (ei, e) in vp.entities.iter().enumerate() {
                    let Some(mesh) = (if e.mesh_type == "gltf" {
                        e.mesh_key.as_deref().and_then(|k| s_customs.get(k))
                    } else {
                        s_meshes.get(&e.mesh_type)
                    }) else {
                        continue;
                    };
                    let mr_enabled = e.mr_texture_path.as_deref().is_some_and(|p| !p.is_empty());
                    let model_data = ModelUniform::from_entity(e.model_matrix, &e.material, mr_enabled);
                    let model_bg = self.model_bind(idx, ei as u32, e, &model_data);
                    spass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    spass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    spass.set_bind_group(1, &model_bg, &[]);
                    spass.draw_indexed(0..mesh.index_count, 0, 0..1);
                }
            }

            // 锁定离屏缓存（pass 期间持有；ensure_* 已释放，不与其他锁交叉死锁）
            let offscreen = self.offscreen_cache.lock().unwrap();
            let Some(targets) = offscreen.get(&(idx, rw, rh, samples)) else { continue };
            // C2/F3：背景色可配；alpha<1 时离屏透明，合成 quad 与 2D 底层 alpha 混合
            let bg = vp.background;
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("3d-pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &targets.color_view,
                        depth_slice: None,
                        resolve_target: if targets.msaa { Some(&targets.resolve_view) } else { None },
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: bg[0] as f64,
                                g: bg[1] as f64,
                                b: bg[2] as f64,
                                a: bg[3] as f64,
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
                pass.set_pipeline(self.pipeline_for(samples));
                pass.set_bind_group(0, &scene_bg, &[]);

                let meshes = self.mesh_cache.lock().unwrap();
                let customs = self.custom_mesh_cache.lock().unwrap();
                for (ei, e) in vp.entities.iter().enumerate() {
                    let Some(mesh) = (if e.mesh_type == "gltf" {
                        e.mesh_key.as_deref().and_then(|k| customs.get(k))
                    } else {
                        meshes.get(&e.mesh_type)
                    }) else {
                        continue;
                    };
                    let mr_enabled = e.mr_texture_path.as_deref().is_some_and(|p| !p.is_empty());
                    let model_data = ModelUniform::from_entity(e.model_matrix, &e.material, mr_enabled);
                    let model_bg = self.model_bind(idx, ei as u32, e, &model_data);
                    pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    // M8·B3：第二顶点缓冲（逐顶点切线）供 TBN 法线采样
                    pass.set_vertex_buffer(1, mesh.tangent_buffer.slice(..));
                    pass.set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    pass.set_bind_group(1, &model_bg, &[]);
                    pass.draw_indexed(0..mesh.index_count, 0, 0..1);
                }
            }
            drop(offscreen);
        }
    }

    /// G1：取/建合成 quad 的 uniform 缓冲+绑定组（key 含离屏尺寸与采样数，任一变化即重建），
    /// rect/目标尺寸每帧写入复用缓冲。采样数必须入 key：1x/4x 切换时绑定的视图不同
    /// （color_view vs resolve_view），复用旧绑定组会采样到未 resolve 的纹理。
    fn quad_bind(&self, idx: u32, w: u32, h: u32, samples: u32, view: &wgpu::TextureView, data: &QuadUniform) -> wgpu::BindGroup {
        let key = (idx, w, h, samples);
        let bytes = bytemuck::bytes_of(data);
        let mut pool = self.quad_pool.lock().unwrap();
        if let Some(hit) = pool.get(&key) {
            self.queue.write_buffer(&hit.buf, 0, bytes);
            return hit.bg.clone();
        }
        let buf = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("quad-uniform-pool"),
            contents: bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("quad-bg-pool"),
            layout: &self.quad_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry { binding: 2, resource: buf.as_entire_binding() },
            ],
        });
        pool.insert(key, PooledBind { buf, bg: bg.clone() });
        bg
    }

    /// 在已开始的 swapchain render pass 上，把每个视口的 3D 离屏结果作为矩形 quad 叠加绘制。
    ///
    /// 复用调用方的 pass（与 2D blit 同一 render pass、同一 color attachment），
    /// 避免在 GL 等后端上对 swapchain 做跨 pass `Load`（上一 pass 结束后 FBO 内容
    /// 可能被驱动丢弃 → 读到未定义值 → 白/花屏）。
    pub fn composite_into_pass(
        &self,
        viewports: &[(u32, &Viewport3DEntry)],
        scale: f32,
        target_w: u32,
        target_h: u32,
        pass: &mut wgpu::RenderPass<'_>,
    ) {
        pass.set_pipeline(&self.quad_pipeline);
        let offscreen = self.offscreen_cache.lock().unwrap();
        for (idx, vp) in viewports.iter() {
            // F1：hidden/零尺寸视口不合成（序号与 render_offscreen 保持对齐）
            if vp.hidden || vp.rect[2] <= 0.0 || vp.rect[3] <= 0.0 {
                continue;
            }
            let idx = *idx;
            let (rw, rh) = physical_size(vp.rect, scale);
            // G2：与 render_offscreen 同一降级规则，保证取到同一份离屏目标。
            let samples = self.effective_samples(vp.msaa);
            let Some(targets) = offscreen.get(&(idx, rw, rh, samples)) else { continue };
            // F1：可见窗 = rect ∩ clip ∩ 屏幕换算物理像素后 scissor。
            // 离屏仍按全视口渲染（透视正确不畸变），仅裁剪显示区域；交集为空则整块
            // 被遮挡，跳过本 quad。
            let Some((sx, sy, sw, sh)) =
                visible_scissor(vp.rect, vp.clip, target_w, target_h, scale)
            else {
                continue;
            };
            // M8·G4：实机 DPI 折算可观测点。分数缩放下的错位/越界裁剪只能从「逻辑 rect →
            // 物理尺寸/scissor」这一跳看出，而 GPU 直出画面在远程/无桌面会话里抓不到
            // （PrintWindow 只拿到空白客户区），故把四个量一起记进 DEBUG 日志。
            tracing::debug!(
                "Scene3D 视口 #{idx} 合成：rect={:?} clip={:?} scale={scale:.3} → 物理 {rw}x{rh} \
                 scissor=({sx},{sy},{sw},{sh}) 目标={target_w}x{target_h}",
                vp.rect, vp.clip
            );
            pass.set_scissor_rect(sx, sy, sw, sh);
            let quad_data = QuadUniform {
                // rect 折算到物理像素（与 target_w/h、离屏尺寸同一坐标系）。
                rect: [vp.rect[0] * scale, vp.rect[1] * scale, rw as f32, rh as f32],
                size: [target_w as f32, target_h as f32],
                _pad: [0.0; 2],
            };
            // G1：uniform 缓冲与绑定组按 (序号,尺寸,采样数) 池化，每帧仅写 rect/size
            let quad_bg = self.quad_bind(idx, rw, rh, samples, targets.sample_view(), &quad_data);
            pass.set_bind_group(0, &quad_bg, &[]);
            pass.draw(0..6, 0..1);
        }
        // 恢复全屏 scissor（pass 后续若有其他绘制不受最后一个 quad 裁剪窗影响）。
        pass.set_scissor_rect(0, 0, target_w, target_h);
    }
}

/// 无头离屏回读测试：不依赖窗口/surface，直接验证 PBR pass 是否把几何光栅化进了
/// 离屏 color 纹理（区分「PBR pass 没画」与「合成了但没贴对」两类黑底问题）。
#[cfg(test)]
mod readback_tests {
    use super::*;
    use crate::render3d::types::{Camera, Entity3DData, EnvSky, Light, LightKind, PbrMaterial, Viewport3DEntry};

    fn headless_ctx() -> Option<GpuContext> {
        // G2：尊重 `WGPU_BACKEND`，让 GL/Vulkan/DX12 各自跑一遍同一批 MSAA 回读测试。
        let instance = crate::instance_from_env();
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;
        // 后端矩阵登记用：`-- --nocapture` 时可见本次跑在哪个后端/设备上，
        // 以及 4x 管线是否建成（None = 能力不足或被 HYGUI_DISABLE_MSAA 降级）。
        let info = adapter.get_info();
        eprintln!(
            "adapter: backend={:?} device=\"{}\"",
            info.backend, info.name
        );
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("3d-test"),
            ..Default::default()
        }))
        .ok()?;
        let ctx = GpuContext::from_device(device, queue, wgpu::TextureFormat::Bgra8Unorm);
        eprintln!("msaa4 pipeline = {}", ctx.pipeline_msaa4.is_some());
        Some(ctx)
    }

    /// 基线测试视口：全屏 rect + 前向相机 + 中心红立方体（clip 缺省＝全量可见）。
    fn test_vp(w: u32, h: u32) -> Viewport3DEntry {
        Viewport3DEntry {
            id: 1,
            rect: [0.0, 0.0, w as f32, h as f32],
            clip: [0.0, 0.0, w as f32, h as f32],
            hidden: false,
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
            background: [0.1, 0.1, 0.15, 1.0],
            env: EnvSky::default(),
            shadow_enabled: false,
            z_below: false,
            msaa: 1,
            entities: vec![Entity3DData {
                name: String::new(),
                mesh_type: "cube".to_string(),
                mesh_id: 0,
                mesh_key: None,
                texture_path: None,
                normal_texture_path: None,
                mr_texture_path: None,
                material: PbrMaterial {
                    base_color: [0.9, 0.2, 0.2, 1.0],
                    metallic: 0.0,
                    roughness: 0.5,
                    ..Default::default()
                },
                model_matrix: glam::Mat4::IDENTITY,
            }],
        }
    }

    /// 离屏渲染单视口并回读整幅 RGBA（行主序，stride=w*4）。
    /// `samples` 需与视口实际生效的采样数一致：MSAA 时回读 resolve 纹理
    /// （多重采样 color 纹理不可直接拷贝）。
    fn render_and_readback_with_samples(
        ctx: &GpuContext,
        vp: &Viewport3DEntry,
        w: u32,
        h: u32,
        samples: u32,
    ) -> Vec<u8> {
        let mut encoder = ctx.device.create_command_encoder(&Default::default());
        ctx.render_offscreen(std::slice::from_ref(vp), 1.0, &mut encoder);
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
            let t = targets.get(&(0, w, h, samples)).expect("offscreen target missing");
            let src = if samples > 1 { &t.resolve_texture } else { &t.color_texture };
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
        data
    }

    /// 单采样（默认）回读：绝大多数测试走此入口。
    fn render_and_readback(ctx: &GpuContext, vp: &Viewport3DEntry, w: u32, h: u32) -> Vec<u8> {
        render_and_readback_with_samples(ctx, vp, w, h, 1)
    }

    #[test]
    fn offscreen_renders_geometry() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let vp = test_vp(w, h);
        let data = render_and_readback(&ctx, &vp, w, h);
        let bpr = (w * 4).next_multiple_of(256);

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
    /// `scale` 同时作用于离屏尺寸与合成插入点（DPI 分数缩放验证用）。
    fn composite_to_target_and_readback_scaled(
        ctx: &GpuContext,
        vp: &Viewport3DEntry,
        w: u32,
        h: u32,
        scale: f32,
    ) -> Vec<u8> {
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
        ctx.render_offscreen(std::slice::from_ref(vp), scale, &mut enc);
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
            ctx.composite_into_pass(&[(0u32, vp)], scale, w, h, &mut pass);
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
        data
    }

    /// 单采样、scale=1 的合成回读包装。
    fn composite_to_target_and_readback(ctx: &GpuContext, vp: &Viewport3DEntry, w: u32, h: u32) -> Vec<u8> {
        composite_to_target_and_readback_scaled(ctx, vp, w, h, 1.0)
    }

    #[test]
    fn composite_renders_quad() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let vp = test_vp(w, h);
        let data = composite_to_target_and_readback(&ctx, &vp, w, h);

        // target 初始为黑；quad 合成后应非黑（离屏 navy 底 + 红立方体）。
        let bpr = (w * 4).next_multiple_of(256);
        let mut nonblack = 0u32;
        for px in data.chunks_exact(bpr as usize).flat_map(|row| row.chunks_exact(4)) {
            if px[0] > 8 || px[1] > 8 || px[2] > 8 {
                nonblack += 1;
            }
        }
        eprintln!("composite target non-black pixels: {nonblack} / {}", w * h);
        assert!(nonblack > 2000, "合成 quad 未贴出离屏内容（nonblack={nonblack}）");
    }

    /// F1：合成 quad 按 clip 窗 scissor——只要求可见半屏贴出，被裁剪侧保持 target 黑底。
    #[test]
    fn composite_scissor_respects_clip() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let mut vp = test_vp(w, h);
        // 左半可见（模拟 ScrollView 内容区只露出视口左半边）
        vp.clip = [0.0, 0.0, (w / 2) as f32, h as f32];
        let data = composite_to_target_and_readback(&ctx, &vp, w, h);
        let bpr = (w * 4).next_multiple_of(256);

        let is_visible = |x: u32, y: u32| -> bool {
            let i = (y * bpr + x * 4) as usize;
            data[i] > 8 || data[i + 1] > 8 || data[i + 2] > 8
        };
        let left: u32 = (0..h).map(|y| (0..w / 2).filter(|x| is_visible(*x, y)).count() as u32).sum();
        let right: u32 = (0..h).map(|y| (w / 2 + 4..w).filter(|x| is_visible(*x, y)).count() as u32).sum();
        eprintln!("clip 合成：左半可见={left}，右半泄漏={right}");
        assert!(left > 4000, "可见半屏应大面积贴出离屏内容（left={left}）");
        assert!(right < 200, "被裁剪半屏泄漏合成内容（right={right}）");
    }

    /// C1 验收细化：两盏不同色点光分居左右，同一白立方体左半偏红、右半偏蓝，
    /// 证明点光按位置独立逐盏参与着色（而非退化成一盂均光）。
    #[test]
    fn two_point_lights_are_distinguishable() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let mut vp = test_vp(w, h);
        vp.camera.position = glam::Vec3::new(0.0, 0.0, 6.0);
        vp.ambient = [0.05, 0.05, 0.05];
        vp.lights = vec![
            Light {
                direction: glam::Vec3::new(-2.5, 0.0, 2.0), // 点光：字段存光源位置
                color: [1.0, 0.15, 0.15],
                intensity: 6.0,
                kind: LightKind::Point,
                range: 20.0,
            },
            Light {
                direction: glam::Vec3::new(2.5, 0.0, 2.0),
                color: [0.15, 0.3, 1.0],
                intensity: 6.0,
                kind: LightKind::Point,
                range: 20.0,
            },
        ];
        vp.entities = vec![Entity3DData {
            name: String::new(),
            mesh_type: "cube".to_string(),
            mesh_id: 0,
            mesh_key: None,
            texture_path: None,
            normal_texture_path: None,
            mr_texture_path: None,
            material: PbrMaterial {
                base_color: [0.8, 0.8, 0.8, 1.0],
                metallic: 0.0,
                roughness: 0.6,
                ..Default::default()
            },
            model_matrix: glam::Mat4::IDENTITY,
        }];
        let data = render_and_readback(&ctx, &vp, w, h);
        let bpr = (w * 4).next_multiple_of(256);

        // 立方体投影中 x∈[60,140]：取左右两块内部采样区均值（排除背景/边缘）。
        // 离屏格式 Bgra8Unorm：回读 byte0=B、byte1=G、byte2=R（既有亮度类断言不受
        // 通道序影响，本测试是首个区分 R/B 的，必须按 BGRA 解包否则红蓝颠倒）。
        let region_mean = |x0: u32, x1: u32| -> (f64, f64, f64) {
            let (mut r, mut g, mut b) = (0f64, 0f64, 0f64);
            let mut n = 0f64;
            for y in 80..120u32 {
                for x in x0..x1 {
                    let i = (y * bpr + x * 4) as usize;
                    r += data[i + 2] as f64;
                    g += data[i + 1] as f64;
                    b += data[i] as f64;
                    n += 1.0;
                }
            }
            (r / n, g / n, b / n)
        };
        let (lr, _lg, lb) = region_mean(66, 90);
        let (rr, _rg, rb) = region_mean(110, 134);
        eprintln!("左区 R={lr:.1} B={lb:.1}，右区 R={rr:.1} B={rb:.1}");
        assert!(lr > lb + 12.0, "左半球面应偏红（R={lr:.1} B={lb:.1}）");
        assert!(rb > rr + 12.0, "右半球面应偏蓝（R={rr:.1} B={rb:.1}）");
    }

    /// M8·C4 验收：metallic=1 纯金属立方体在无直射光、零环境光场景下，
    /// env_intensity=0 时视口近黑（旧行为零回归复现）；开启渐变天空 IBL 后
    /// 镜面环境项点亮金属面，立方体区域亮度显著抬升。
    #[test]
    fn metallic_entity_lit_by_env_ibl() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let mut vp = test_vp(w, h);
        // 全黑干扰源：无光源、零环境光、清屏全黑（线性），画面非黑像素只能来自 IBL
        vp.lights = Vec::new();
        vp.ambient = [0.0, 0.0, 0.0];
        vp.background = [0.0, 0.0, 0.0, 1.0];
        vp.entities = vec![Entity3DData {
            name: String::new(),
            mesh_type: "cube".to_string(),
            mesh_id: 0,
            mesh_key: None,
            texture_path: None,
            normal_texture_path: None,
            mr_texture_path: None,
            material: PbrMaterial {
                base_color: [0.9, 0.9, 0.95, 1.0],
                metallic: 1.0,
                roughness: 0.25,
                ..Default::default()
            },
            model_matrix: glam::Mat4::IDENTITY,
        }];

        // 立方体正面投影覆盖区（仿 two_point_lights 取内部采样区，排除背景/边缘）
        let bpr = (w * 4).next_multiple_of(256);
        let face_mean = |data: &[u8]| -> f64 {
            let mut s = 0f64;
            let mut n = 0f64;
            for y in 90..110u32 {
                for x in 80..120u32 {
                    let i = (y * bpr + x * 4) as usize;
                    s += data[i] as f64 + data[i + 1] as f64 + data[i + 2] as f64;
                    n += 1.0;
                }
            }
            s / n / 3.0
        };

        // 关闭态：逐位复现旧行为（无 IBL 的任何贡献）→ 金属面应仍近黑
        vp.env = EnvSky::default();
        let dark = render_and_readback(&ctx, &vp, w, h);
        let mean_off = face_mean(&dark);

        // 开启态：亮地平线天空被纯金属镜面反射点亮
        vp.env = EnvSky {
            top: [0.2, 0.35, 0.8],
            horizon: [0.8, 0.8, 0.9],
            ground: [0.1, 0.08, 0.06],
            intensity: 1.0,
        };
        let lit = render_and_readback(&ctx, &vp, w, h);
        let mean_on = face_mean(&lit);
        eprintln!("C4 金属 IBL：关闭均亮={mean_off:.1}，开启均亮={mean_on:.1}");
        assert!(mean_off < 10.0, "env_intensity=0 应保持旧行为近黑（mean={mean_off:.1}）");
        assert!(mean_on > 60.0, "渐变天空 IBL 应显著点亮纯金属面（mean={mean_on:.1}）");
    }

    /// M8·C3：光空间矩阵纯函数单测——原点应落在光空间 NDC 有效区（±8 正交视锥、
    /// eye 距 30 在 [0.1,60] 内）；光向近竖直时 up 切 Z 防 look_at 退化，矩阵元素有限。
    #[test]
    fn shadow_light_matrix_maps_origin_into_ndc_range() {
        for d in [
            glam::Vec3::new(-0.4, -1.0, -0.5),
            glam::Vec3::new(0.0, -1.0, 0.0),
            glam::Vec3::new(0.0, 1.0, 0.0),
            glam::Vec3::new(1.0, 0.2, -0.3),
        ] {
            let m = shadow_light_matrix(d);
            for col in m.to_cols_array_2d() {
                assert!(col.iter().all(|v| v.is_finite()), "光矩阵含非有限元素（look_at 退化）");
            }
            let p = m.project_point3(glam::Vec3::ZERO);
            assert!(
                p.x.abs() < 1.0 && p.y.abs() < 1.0,
                "原点应落在光空间 XY 视锥内: {p}"
            );
            assert!(p.z > 0.0 && p.z < 1.0, "原点深度应落在 [0,1] 内: {}", p.z);
        }
    }

    /// M8·C3 验收：方向光阴影映射。灰球悬浮于平面上方，斜向方向光把球影投到平面：
    /// 开启后与关闭态回读对比——阴影区域像素显著变暗（差异像素达量级）且整体均亮
    /// 下降；关闭态不分配 shadow map、行为逐位不变（开关打包另有 uniforms 单测钉住）。
    #[test]
    fn directional_shadow_darks_occluded_region() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let mut vp = test_vp(w, h);
        // 俯视机位：平面与悬浮球同时入镜
        vp.camera.position = glam::Vec3::new(0.0, 6.0, 9.0);
        vp.camera.target = glam::Vec3::ZERO;
        vp.lights = vec![Light {
            direction: glam::Vec3::new(0.35, -1.0, 0.15).normalize(),
            color: [1.0, 1.0, 1.0],
            intensity: 1.2,
            kind: LightKind::Directional,
            range: 0.0,
        }];
        vp.ambient = [0.1, 0.1, 0.1];
        let gray = PbrMaterial {
            base_color: [0.75, 0.75, 0.78, 1.0],
            metallic: 0.0,
            roughness: 0.7,
            ..Default::default()
        };
        vp.entities = vec![
            Entity3DData {
                name: String::new(),
                mesh_type: "plane".to_string(),
                mesh_id: 0,
                mesh_key: None,
                texture_path: None,
                normal_texture_path: None,
                mr_texture_path: None,
                material: gray,
                model_matrix: glam::Mat4::from_translation(glam::Vec3::new(0.0, -1.2, 0.0)),
            },
            Entity3DData {
                name: String::new(),
                mesh_type: "sphere".to_string(),
                mesh_id: 0,
                mesh_key: None,
                texture_path: None,
                normal_texture_path: None,
                mr_texture_path: None,
                material: gray,
                model_matrix: glam::Mat4::IDENTITY,
            },
        ];

        // 关闭态基准（零回归路径）
        vp.shadow_enabled = false;
        let off = render_and_readback(&ctx, &vp, w, h);
        // 开启态（shadow pass + PCF）
        vp.shadow_enabled = true;
        let on = render_and_readback(&ctx, &vp, w, h);

        let bpr = (w * 4).next_multiple_of(256);
        let mut changed = 0u32;
        let (mut s_off, mut s_on) = (0f64, 0f64);
        for y in 0..h {
            for x in 0..w {
                let i = (y * bpr + x * 4) as usize;
                let dmax = (off[i] as i32 - on[i] as i32)
                    .abs()
                    .max((off[i + 1] as i32 - on[i + 1] as i32).abs())
                    .max((off[i + 2] as i32 - on[i + 2] as i32).abs());
                if dmax > 12 {
                    changed += 1;
                }
                s_off += off[i] as f64 + off[i + 1] as f64 + off[i + 2] as f64;
                s_on += on[i] as f64 + on[i + 1] as f64 + on[i + 2] as f64;
            }
        }
        let n = (w * h) as f64;
        let mean_off = s_off / n / 3.0;
        let mean_on = s_on / n / 3.0;
        eprintln!("C3 阴影：差异像素={changed}，关闭均亮={mean_off:.2}，开启均亮={mean_on:.2}");
        assert!(changed > 500, "球体应在平面上投出可见阴影（changed={changed}）");
        assert!(
            mean_on < mean_off - 0.2,
            "阴影变暗应拉低整体均亮（off={mean_off:.2} on={mean_on:.2}）"
        );
    }

    /// M8·B3 验收辅助：编码 1×1 RGBA PNG 字节（经 `image` PNG 编码器），
    /// 注册为动态资产供 `ensure_texture` → `asset_image::load_rgba` 解码取回。
    fn register_solid_tex(path: &str, rgba: [u8; 4]) -> String {
        use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
        let mut buf = Vec::new();
        {
            let mut cur = std::io::Cursor::new(&mut buf);
            PngEncoder::new(&mut cur)
                .write_image(&rgba, 1, 1, ExtendedColorType::Rgba8)
                .expect("encode png");
        }
        huiyu_gui_common::asset::register_dynamic_asset(path, buf)
    }

    /// 取立方体正面投影中心区均亮（BGRA 顺序无关亮度）。
    fn face_mean(data: &[u8], w: u32, bpr: u32) -> f64 {
        let (mut s, mut n) = (0f64, 0f64);
        for y in (h_range().0)..(h_range().1) {
            for x in 90..110u32 {
                let i = (y * bpr + x * 4) as usize;
                s += data[i] as f64 + data[i + 1] as f64 + data[i + 2] as f64;
                n += 1.0;
            }
        }
        let _ = w;
        s / n / 3.0
    }
    fn h_range() -> (u32, u32) {
        (90, 110)
    }

    /// M8·B3 验收：反转发线贴图（切空间 (0,0,-1)）把正面世界法线翻到背面 →
    /// n·l 钉 0 → 正面漫反射塔灭。取同于 tangent 符号，仅验证 TBN 采样链路生效。
    #[test]
    fn normal_map_inverted_darkens_front_face() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let bpr = (w * 4).next_multiple_of(256);
        let mut vp = test_vp(w, h);
        // 正面直射：沿 -Z 传播（向屏幕内），正面法线 +Z → to_light=+Z → n·l=1 亮基线；
        // 关闭 env/ambient，消除旁路光照。
        vp.env = EnvSky::default();
        vp.ambient = [0.0, 0.0, 0.0];
        vp.lights = vec![Light {
            direction: glam::Vec3::new(0.0, 0.0, -1.0),
            color: [1.0, 1.0, 1.0],
            intensity: 1.0,
            kind: LightKind::Directional,
            range: 0.0,
        }];
        vp.entities[0].material = PbrMaterial {
            base_color: [0.8, 0.8, 0.8, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            ..Default::default()
        };

        // 基线：无反转发线贴图（默认中性）→ 正面亮
        let bright = render_and_readback(&ctx, &vp, w, h);
        let mean_bright = face_mean(&bright, w, bpr);

        // 注入反转发线贴图 (128,128,0)→nts=(0,0,-1)→世界法线翻反→正面塔灭
        let key = register_solid_tex("hy3d_test/normal_inv.png", [128, 128, 0, 255]);
        vp.entities[0].normal_texture_path = Some(key);
        let dark = render_and_readback(&ctx, &vp, w, h);
        let mean_dark = face_mean(&dark, w, bpr);

        eprintln!("B3 反转发线：中性均亮={mean_bright:.1}，反向均亮={mean_dark:.1}");
        assert!(mean_bright > 40.0, "中性基线正面应被直射点亮（mean={mean_bright:.1}）");
        assert!(
            mean_dark < mean_bright - 20.0,
            "反转发线应显著塔灭正面（bright={mean_bright:.1} dark={mean_dark:.1}）"
        );
    }

    /// M8·B3 验收：metallic-roughness 贴图——glTF 打包 g=粗糙度、b=金属度。
    /// 注入 (0,255,255)→metallic=1、roughness=1 → 漫反射项归零、高粗糙镜面极暗 →
    /// 正面显著压暗（与标量 metallic=0 亮基线对比），证明 b/g 双通道路由生效。
    #[test]
    fn mr_texture_metallic_darkens_front_face() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let bpr = (w * 4).next_multiple_of(256);
        let mut vp = test_vp(w, h);
        vp.env = EnvSky::default();
        vp.ambient = [0.0, 0.0, 0.0];
        vp.lights = vec![Light {
            direction: glam::Vec3::new(0.0, 0.0, -1.0),
            color: [1.0, 1.0, 1.0],
            intensity: 1.0,
            kind: LightKind::Directional,
            range: 0.0,
        }];
        vp.entities[0].material = PbrMaterial {
            base_color: [0.8, 0.8, 0.8, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            ..Default::default()
        };

        // 基线：无 MR 贴图（mr_enabled=0）→ 用标量 metallic=0 → 漫反射亮
        let bright = render_and_readback(&ctx, &vp, w, h);
        let mean_bright = face_mean(&bright, w, bpr);

        // 注入 MR 贴图 (0,255,255)→roughness=1、metallic=1 → 正面压暗
        let key = register_solid_tex("hy3d_test/mr_metal.png", [0, 255, 255, 255]);
        vp.entities[0].mr_texture_path = Some(key);
        let dark = render_and_readback(&ctx, &vp, w, h);
        let mean_dark = face_mean(&dark, w, bpr);

        eprintln!("B3 MR 金属：基线均亮={mean_bright:.1}，MR金属均亮={mean_dark:.1}");
        assert!(mean_bright > 40.0, "基线正面应点亮（mean={mean_bright:.1}）");
        assert!(
            mean_dark < mean_bright - 20.0,
            "MR 金属通道应显著压暗正面（bright={mean_bright:.1} dark={mean_dark:.1}）"
        );
    }

    /// M8·G4：逻辑→物理尺寸的分数缩放折算（截断取整 + 至少 1px）。
    #[test]
    fn physical_size_scales_fractionally() {
        assert_eq!(physical_size([0.0, 0.0, 320.0, 240.0], 1.0), (320, 240));
        assert_eq!(physical_size([0.0, 0.0, 320.0, 240.0], 1.25), (400, 300));
        assert_eq!(physical_size([0.0, 0.0, 320.0, 240.0], 1.5), (480, 360));
        assert_eq!(physical_size([0.0, 0.0, 320.0, 240.0], 2.0), (640, 480));
        // 非整数结果截断（与既有行为一致，避免离屏多分配 1px）
        assert_eq!(physical_size([0.0, 0.0, 333.0, 100.0], 1.25), (416, 125));
        // 零/负尺寸收敛到 1px，不产生 0 尺寸纹理
        assert_eq!(physical_size([0.0, 0.0, 0.0, -5.0], 1.0), (1, 1));
    }

    /// M8·G4：scissor 交集与物理目标边界截断——分数缩放下不得越界（wgpu 校验
    /// 要求 scissor 完全落在 attachment 内），越界部分被裁到屏幕边界。
    #[test]
    fn visible_scissor_clamps_at_fractional_scale() {
        // 全可见、scale=1：与原公式逐位一致
        assert_eq!(
            visible_scissor([0.0, 0.0, 320.0, 240.0], [0.0, 0.0, 320.0, 240.0], 320, 240, 1.0),
            Some((0, 0, 320, 240))
        );
        // 1.25 倍：原点向下取整、右/下边界向上取整（避免裁掉半个像素）
        assert_eq!(
            visible_scissor([10.0, 20.0, 160.0, 120.0], [0.0, 0.0, 1000.0, 1000.0], 800, 600, 1.25),
            Some((12, 25, 201, 150))
        );
        // clip 只露左侧 → 交集按逻辑坐标先求交再折算
        assert_eq!(
            visible_scissor([10.0, 20.0, 160.0, 120.0], [0.0, 0.0, 90.0, 1000.0], 800, 600, 1.25),
            Some((12, 25, 101, 150))
        );
        // 视口右/下越过物理目标：截到 target 边界（不得越界触发校验错误）
        assert_eq!(
            visible_scissor([300.0, 200.0, 200.0, 200.0], [0.0, 0.0, 1000.0, 1000.0], 400, 300, 1.25),
            Some((375, 250, 25, 50))
        );
        // 完全在屏幕外 → 不合成
        assert_eq!(
            visible_scissor([500.0, 0.0, 100.0, 100.0], [0.0, 0.0, 1000.0, 1000.0], 400, 300, 1.25),
            None
        );
        // 零尺寸视口 → 不合成
        assert_eq!(
            visible_scissor([0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 100.0, 100.0], 100, 100, 1.0),
            None
        );
    }

    /// M8·G2：`msaa: 4` 时离屏 4x color 经 resolve 可回读出完整几何（证明
    /// 4x 管线与离屏目标采样数匹配、resolve 链路生效）；设备不支持时
    /// `pipeline_msaa4` 为 None，自动降级 1x 同样回读成功。
    #[test]
    fn msaa4_resolve_readback_produces_geometry_or_degrades() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (200u32, 200u32);
        let mut vp = test_vp(w, h);
        vp.msaa = 4;
        let samples = ctx.effective_samples(vp.msaa);
        eprintln!(
            "MSAA 实际采样数={samples}（pipeline_msaa4={}）",
            ctx.pipeline_msaa4.is_some()
        );
        let data = render_and_readback_with_samples(&ctx, &vp, w, h, samples);
        let bpr = (w * 4).next_multiple_of(256);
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
        eprintln!("MSAA 回读：偏离 clear 像素={diff} / {}", w * h);
        assert!(diff > 2000, "MSAA 回读未得到几何（samples={samples} diff={diff}）");
    }

    /// M8·G2：4x resolve 结果与 1x 的几何覆盖应基本一致（仅边缘抗锯齿差异），
    /// 排除「resolve 未生效、合成只读到 clear 色」的 GL 后端回归。
    #[test]
    fn msaa4_resolve_matches_single_sample_coverage() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        if ctx.pipeline_msaa4.is_none() {
            eprintln!("SKIP: 4x MSAA 不支持，已走降级路径");
            return;
        }
        let (w, h) = (200u32, 200u32);
        let mut vp = test_vp(w, h);
        let single = render_and_readback(&ctx, &vp, w, h);
        vp.msaa = 4;
        let aa = render_and_readback_with_samples(&ctx, &vp, w, h, 4);
        let bpr = (w * 4).next_multiple_of(256);
        let mut diff_px = 0u32;
        for y in 0..h {
            for x in 0..w {
                let i = (y * bpr + x * 4) as usize;
                let d = (0..3)
                    .map(|c| (single[i + c] as i32 - aa[i + c] as i32).abs())
                    .max()
                    .unwrap_or(0);
                if d > 40 {
                    diff_px += 1;
                }
            }
        }
        eprintln!("MSAA 与 1x 差异像素={diff_px} / {}", w * h);
        assert!(
            diff_px < (w * h) / 12,
            "4x resolve 应与 1x 覆盖一致（仅边缘差异），diff_px={diff_px}"
        );
    }

    /// M8·G4：scale=1.25 下离屏按物理尺寸分配、quad 插到物理位置——
    /// 视口内应有内容，视口外与屏幕外保持 target 黑底。
    #[test]
    fn fractional_scale_composites_at_physical_position() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        // target 300×300 物理；视口逻辑 [100,50,160,120] → 物理 [125,62.5,200,150]
        let (w, h) = (300u32, 300u32);
        let mut vp = test_vp(160, 120);
        vp.rect = [100.0, 50.0, 160.0, 120.0];
        vp.clip = vp.rect;
        vp.camera.aspect = 160.0 / 120.0;
        let data = composite_to_target_and_readback_scaled(&ctx, &vp, w, h, 1.25);
        let bpr = (w * 4).next_multiple_of(256);
        let px = |x: u32, y: u32| -> [u8; 3] {
            let i = (y * bpr + x * 4) as usize;
            [data[i], data[i + 1], data[i + 2]]
        };
        let nonblack = |p: [u8; 3]| p[0] > 8 || p[1] > 8 || p[2] > 8;
        assert!(nonblack(px(160, 100)), "quad 物理落点内应有离屏内容（{:?}）", px(160, 100));
        assert!(!nonblack(px(20, 20)), "quad 左上角之前应保持黑底（{:?}）", px(20, 20));
        assert!(!nonblack(px(290, 290)), "视口下边界之外应保持黑底（{:?}）", px(290, 290));
    }

    /// M8·G2：同一视口动态切换 msaa（1x→4x）时，合成绑定组必须按采样数重建——
    /// 否则会复用绑定到旧 color_view 的组，合成出上一帧的旧内容（采样视图错位）。
    /// 用「首帧红色 → 切 4x 改绿色」对比中心像素验证；4x 不可用时走降级路径，
    /// 同一 1x 离屏目标被覆写，断言同样成立。
    #[test]
    fn quad_bind_key_tracks_sample_count() {
        let Some(ctx) = headless_ctx() else { eprintln!("SKIP: no wgpu adapter"); return };
        let (w, h) = (160u32, 120u32);
        let mut vp = test_vp(w, h);
        vp.rect = [0.0, 0.0, w as f32, h as f32];
        vp.clip = vp.rect;
        vp.camera.aspect = w as f32 / h as f32;
        let bpr = (w * 4).next_multiple_of(256);
        // headless 上下文 color_format = Bgra8Unorm：回读字节序为 B,G,R,A → 返回 RGB 便于断言。
        let center = |data: &[u8]| -> [u8; 3] {
            let i = ((h / 2) * bpr + (w / 2) * 4) as usize;
            [data[i + 2], data[i + 1], data[i]]
        };

        // 第一帧：1x + 红色，绑定组落池
        let first = composite_to_target_and_readback_scaled(&ctx, &vp, w, h, 1.0);
        let c1 = center(&first);
        assert!(c1[0] > c1[1] + 20, "1x 红色帧中心应偏红（{c1:?}）");

        // 切到 4x + 绿色：若 key 未含采样数，会复用旧 color_view → 仍读到红色帧
        vp.msaa = 4;
        vp.entities[0].material.base_color = [0.1, 0.9, 0.1, 1.0];
        let second = composite_to_target_and_readback_scaled(&ctx, &vp, w, h, 1.0);
        let c2 = center(&second);
        assert!(
            c2[1] > c2[0] + 20,
            "切换 msaa 后应合成新离屏内容（绿），实际 {c2:?}"
        );
    }
}
