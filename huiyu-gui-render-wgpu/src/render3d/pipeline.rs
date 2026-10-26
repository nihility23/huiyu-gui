//! wgpu RenderPipeline 构建（feature "3d" 门控）。
//!
//! 包含完整 PBR WGSL shader（Cook-Torrance BRDF 简化版）与管线创建逻辑。

use std::borrow::Cow;
use crate::render3d::types::Vertex;
use crate::render3d::tangents::VertexTangent;

/// PBR 3D 渲染 WGSL shader 源码。
/// - 顶点着色器：MVP 变换 + 传递 world pos/normal/uv（UV 经材质平铺/偏移换算）
/// - 片元着色器：GGX 法线分布 + Schlick Fresnel，最多 4 盏光源（方向光/点光）累加，
///   环境光、自发光与 unlit 无光照模式
/// 字段布局与 uniforms.rs 的 SceneUniform/ModelUniform/GpuLight 逐字节对齐（改动须同步）。
pub const PBR_SHADER: &str = r#"
struct GpuLight {
    dir_or_pos: vec4<f32>,      // 方向光：传播方向；点光：光源位置。w=类型(0dir/1point)
    color_intensity: vec4<f32>, // rgb + 强度
    params: vec4<f32>,          // x=衰减半径(0=不衰减)
};

struct SceneUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec3<f32>,
    _pad0: f32,
    ambient: vec3<f32>,
    light_count: f32,
    lights: array<GpuLight, 4>,
    // M8·C4：解析式渐变天空三段色（线性 0-1）+ 强度；与 uniforms.rs 尾部字段逐字节对齐
    env_top: vec3<f32>,
    env_intensity: f32,
    env_horizon: vec3<f32>,
    _pad1: f32,
    env_ground: vec3<f32>,
    _pad2: f32,
    // M8·C3：光空间 View*Proj 与阴影参数（x=开关 y=纹素 z=深度bias w=法线偏移）
    light_view_proj: mat4x4<f32>,
    shadow_params: vec4<f32>,
};

struct ModelUniform {
    model: mat4x4<f32>,
    base_color: vec4<f32>,
    metallic: f32,
    roughness: f32,
    unlit: f32,
    mr_enabled: f32,
    uv_tiling: vec2<f32>,
    uv_offset: vec2<f32>,
    emissive: vec3<f32>,
    _pad_e: f32,
};

@group(0) @binding(0) var<uniform> scene: SceneUniform;
// M8·C3：shadow map（深度纹理）：PCF 用 textureLoad 整数纹素坐标显式采样
// （naga 拒纹理 depth+textureSampleLevel 组合；textureLoad 为全后端基础能力）。
// binding 4 sampler 槽保留以匹配 scene_bgl（shader 未引用合法，绑定多余允许）。
@group(0) @binding(3) var shadow_tex: texture_depth_2d;
@group(0) @binding(4) var shadow_samp: sampler;
@group(1) @binding(0) var<uniform> model: ModelUniform;
@group(1) @binding(1) var albedo_tex: texture_2d<f32>;
@group(1) @binding(2) var albedo_samp: sampler;
// M8·B3：法线贴图（切空间，RGB→[-1,1]）；无贴图时绑中性 (0.5,0.5,1) 1×1 → 扰动回退几何法线。
// 共用 albedo_samp（单 sampler 可服务多纹理，避免新增 sampler 绑定；GL 后端全绑定完整性无碍）。
@group(1) @binding(3) var normal_tex: texture_2d<f32>;
// M8·B3：metallic-roughness 贴图（glTF 打包：g=粗糙度、b=金属度）；mr_enabled=0 时不采样，
// 仍绑默认图保证 binding 完整性。
@group(1) @binding(4) var mr_tex: texture_2d<f32>;

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // M8·B3：world 空间切线（xyz=归一化 T，w=手性 ±1）；长度≈0 表示无切线→回退几何法线。
    @location(3) tangent: vec4<f32>,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) tangent: vec4<f32>,
) -> VertexOutput {
    var out: VertexOutput;
    let world_pos = (model.model * vec4<f32>(position, 1.0)).xyz;
    out.world_pos = world_pos;
    out.normal = normalize((model.model * vec4<f32>(normal, 0.0)).xyz);
    // 贴图 UV 平铺/偏移（sampler 为 Repeat 寻址，tiling>1 即重复贴图）
    out.uv = uv * model.uv_tiling + model.uv_offset;
    // world 空间切线：仅旋转/均匀缩放方向变换，归一化失败（退化零向量）时保留零作为哨兵
    var t_world = (model.model * vec4<f32>(tangent.xyz, 0.0)).xyz;
    let tl = length(t_world);
    if (tl > 0.0001) {
        t_world = t_world / tl;
    } else {
        t_world = vec3<f32>(0.0);
    }
    out.tangent = vec4<f32>(t_world, tangent.w);
    out.clip_pos = scene.view_proj * vec4<f32>(world_pos, 1.0);
    return out;
}

// M8·C3：shadow pass 顶点入口——world → 光空间 clip（无片元阶段，只写深度）。
// 顶点缓冲布局与主管线相同（position/normal/uv），后两个属性声明但不消费。
@vertex
fn vs_shadow(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
) -> @builtin(position) vec4<f32> {
    let world_pos = (model.model * vec4<f32>(position, 1.0)).xyz;
    return scene.light_view_proj * vec4<f32>(world_pos, 1.0);
}

// GGX/Torrance-Sparrow 法线分布函数
fn distribution_ggx(n_dot_h: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let n_dot_h2 = n_dot_h * n_dot_h;
    let denom = n_dot_h2 * (a2 - 1.0) + 1.0;
    return a2 / (3.14159265 * denom * denom);
}

// Schlick 近似 Fresnel
fn fresnel_schlick(cos_theta: f32, f0: vec3<f32>) -> vec3<f32> {
    return f0 + (1.0 - f0) * pow(1.0 - cos_theta, 5.0);
}

// Smith 几何函数（Schlick 近似）
fn geometry_schlick_ggx(n_dot_v: f32, roughness: f32) -> f32 {
    let r = roughness + 1.0;
    let k = (r * r) / 8.0;
    return n_dot_v / (n_dot_v * (1.0 - k) + k);
}

fn geometry_smith(n_dot_v: f32, n_dot_l: f32, roughness: f32) -> f32 {
    return geometry_schlick_ggx(n_dot_v, roughness) * geometry_schlick_ggx(n_dot_l, roughness);
}

// 点光 smooth 窗口衰减（range 内平滑到 0；range<=0 不衰减）
fn point_attenuation(dist: f32, range: f32) -> f32 {
    if (range <= 0.0) {
        return 1.0;
    }
    let t = clamp(1.0 - dist / range, 0.0, 1.0);
    return t * t;
}

// M8·C4：解析式渐变天空采样（three-color sky）：天顶→地平线→地面按 dir.y 开方插值，
// 地平线环带占比大符合真实大气分布；无高频细节，解析采样即物理充分（不建 cubemap）。
fn sky_color(dir: vec3<f32>) -> vec3<f32> {
    let y = clamp(dir.y, -1.0, 1.0);
    if (y >= 0.0) {
        return mix(scene.env_horizon, scene.env_top, sqrt(y));
    }
    return mix(scene.env_horizon, scene.env_ground, sqrt(-y));
}

// M8·C3：阴影可见度（3×3 PCF）：world→光空间→shadow map UV，逐纹素 textureLoad 比较深度。
// 开关（shadow_params.x）为 0 时直接返回 1.0——与无阴影行为逐位一致（零回归）；
// 法线偏移抗平面 acne，深度 bias 抗自遮蔽，光覆盖范围外不受影。
fn shadow_factor(world_pos: vec3<f32>, normal: vec3<f32>) -> f32 {
    if (scene.shadow_params.x < 0.5) {
        return 1.0;
    }
    let biased = world_pos + normal * scene.shadow_params.w;
    let sp = scene.light_view_proj * vec4<f32>(biased, 1.0);
    if (sp.w <= 0.0) {
        return 1.0;
    }
    let ndc = sp.xyz / sp.w;
    // NDC→UV：y 翻转（shadow pass 首行对应 ndc.y=+1）；wgpu 深度 ndc.z ∈ [0,1]
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
        return 1.0;
    }
    let dims = vec2<f32>(textureDimensions(shadow_tex));
    let base = vec2<i32>(uv * dims);
    let lo = vec2<i32>(0, 0);
    let hi = vec2<i32>(dims - vec2<f32>(1.0, 1.0));
    let ref_z = ndc.z - scene.shadow_params.z;
    var lit = 0.0;
    for (var dy: i32 = -1; dy <= 1; dy = dy + 1) {
        for (var dx: i32 = -1; dx <= 1; dx = dx + 1) {
            let coord = clamp(base + vec2<i32>(dx, dy), lo, hi);
            let d = textureLoad(shadow_tex, coord, 0);
            lit = lit + select(0.0, 1.0, ref_z <= d);
        }
    }
    return lit / 9.0;
}

// 单盏光源的 Cook-Torrance 贡献（方向光与点光共用，radiance 已含衰减）。
// albedo 为基础色（含贴图）；diffuse 为金属度衰减后的漫反射色；f0 由基础色直接 mix（glTF 规范，两者不可共用）。
fn light_contrib(normal: vec3<f32>, view_dir: vec3<f32>, light_dir: vec3<f32>,
                 albedo: vec3<f32>, diffuse: vec3<f32>, f0: vec3<f32>, metallic: f32, roughness: f32,
                 radiance: vec3<f32>) -> vec3<f32> {
    let half_vec = normalize(view_dir + light_dir);
    let n_dot_v = max(dot(normal, view_dir), 0.0001);
    let n_dot_l = max(dot(normal, light_dir), 0.0);
    let n_dot_h = max(dot(normal, half_vec), 0.0);
    let v_dot_h = max(dot(view_dir, half_vec), 0.0);

    let d = distribution_ggx(n_dot_h, roughness);
    let f = fresnel_schlick(v_dot_h, f0);
    let g = geometry_smith(n_dot_v, n_dot_l, roughness);

    let numerator = d * f * g;
    let denominator = 4.0 * n_dot_v * n_dot_l + 0.0001;
    let specular = numerator / denominator;

    let k_diff = (1.0 - f) * (1.0 - metallic);
    return (k_diff * albedo / 3.14159265 + specular) * radiance * n_dot_l;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let sampled = textureSample(albedo_tex, albedo_samp, in.uv);
    let base = model.base_color.rgb * sampled.rgb;

    // unlit 模式：直接输出基础色（仅 gamma 校正），跳过全部光照计算
    if (model.unlit > 0.5) {
        let c = pow(base, vec3<f32>(1.0 / 2.2));
        return vec4<f32>(c, model.base_color.a * sampled.a);
    }

    // M8·B3：metallic-roughness 贴图——启用时按 glTF 打包从 mr_tex 采样（g=粗糙度、b=金属度），
    // 否则沿用 uniform 标量（默认 mr_enabled=0 → 零回归）。
    var metallic = model.metallic;
    var roughness = model.roughness;
    if (model.mr_enabled > 0.5) {
        let mr = textureSample(mr_tex, albedo_samp, in.uv);
        roughness = mr.g;
        metallic = mr.b;
    }
    roughness = max(roughness, 0.043);

    let diffuse = base * (1.0 - metallic);
    let f0 = mix(vec3<f32>(0.04), base, metallic);

    var normal = normalize(in.normal);
    // M8·B3：法线贴图 TBN 扰动——有效切线时按 normal_tex 重建世界法线。
    // 中性贴图 (0.5,0.5,1)→切空间 (≈0,≈0,1) 时结果≈几何法线（零回归）；
    // 手性 w 还原副切线 B = cross(N,T)*w（镜像 UV 修正）。
    if (length(in.tangent.xyz) > 0.0001) {
        let T = normalize(in.tangent.xyz);
        let B = cross(normal, T) * in.tangent.w;
        let nts = textureSample(normal_tex, albedo_samp, in.uv).xyz * 2.0 - 1.0;
        normal = normalize(T * nts.x + B * nts.y + normal * nts.z);
    }
    let view_dir = normalize(scene.camera_pos - in.world_pos);

    // 多光源累加（方向光 + 点光）
    let count = min(u32(scene.light_count), 4u);
    var lo = vec3<f32>(0.0);
    for (var i: u32 = 0u; i < count; i = i + 1u) {
        let lt = scene.lights[i];
        var radiance = lt.color_intensity.rgb * lt.color_intensity.w;
        var light_dir = vec3<f32>(0.0);
        if (lt.dir_or_pos.w > 0.5) {
            // 点光：表面指向光源，距离 smooth 衰减
            let to_light = lt.dir_or_pos.xyz - in.world_pos;
            let dist = length(to_light);
            light_dir = to_light / max(dist, 0.0001);
            radiance = radiance * point_attenuation(dist, lt.params.x);
        } else {
            // 方向光：uniform 存传播方向，取反得表面向光源方向
            light_dir = normalize(-lt.dir_or_pos.xyz);
            // M8·C3：shadow map 由第一盏方向光投影，仅该光受遮蔽（点光/其余方向光无影）
            if (i == 0u) {
                radiance = radiance * shadow_factor(in.world_pos, normal);
            }
        }
        lo = lo + light_contrib(normal, view_dir, light_dir, base, diffuse, f0, metallic, roughness, radiance);
    }

    let ambient = scene.ambient * diffuse * 0.1;
    var color = ambient + lo + model.emissive;

    // M8·C4：渐变天空 IBL。intensity=0 时完全跳过（与无此特性行为逐位一致，零回归）。
    // 漫反射项 = sky(N)×diffuse×(1−F)；镜面项 = sky(粗化反射方向)×F（能量守恒）。
    // 纯金属 diffuse归零时仅剩镜面项——正是 metallic=1 材质此前视口近黑的根治手段。
    if (scene.env_intensity > 0.0) {
        let n_dot_v = max(dot(normal, view_dir), 0.0);
        let f_env = fresnel_schlick(n_dot_v, f0);
        let diff_env = sky_color(normal);
        // 粗化近似（Karis 经验式）：高粗糙度时反射方向向法线混合，采样环带变宽
        let reflect_dir = normalize(reflect(-view_dir, normal));
        let spec_dir = normalize(mix(reflect_dir, normal, roughness * roughness));
        let spec_env = sky_color(spec_dir);
        color = color + scene.env_intensity * (diff_env * diffuse * (1.0 - f_env) + spec_env * f_env);
    }

    // 简易 HDR 色调映射 (Reinhard)
    color = color / (color + vec3<f32>(1.0));
    // 简易 gamma 校正
    color = pow(color, vec3<f32>(1.0 / 2.2));

    return vec4<f32>(color, model.base_color.a * sampled.a);
}
"#;

/// 视口合成管线：把一张 3D 离屏纹理作为矩形 quad 贴到目标（swapchain）的指定像素区域。
/// 返回 pipeline + bind group layout（供每个视口创建 bind group）。
pub struct QuadBundle {
    pub pipeline: wgpu::RenderPipeline,
    pub bgl: wgpu::BindGroupLayout,
}

pub fn create_quad_pipeline(
    device: &wgpu::Device,
    color_format: wgpu::TextureFormat,
) -> QuadBundle {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("quad-composite-shader"),
        source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(QUAD_SHADER_SRC)),
    });

    let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("quad-composite-bgl"),
        entries: &[
            // 3D 离屏纹理（单采样 resolve 结果）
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
            // Sampler
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            // QuadUniform（rect + size）
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    });

    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("quad-composite-layout"),
        bind_group_layouts: &[Some(&bgl)],
        ..Default::default()
    });

    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("quad-composite-pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_quad"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_quad"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                // 3D 离屏不透明（alpha=1），直接覆盖视口矩形区域。
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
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

    QuadBundle { pipeline, bgl }
}

/// 视口 quad 合成 shader：由 QuadUniform.rect/size 将像素矩形映射到 NDC，
/// 采样 3D 离屏纹理直接输出（目标与离屏同格式，无色彩管理）。
const QUAD_SHADER_SRC: &str = r#"
struct QuadUniform {
    rect: vec4<f32>,   // x, y, w, h（像素，左上原点）
    size: vec2<f32>,   // 渲染目标宽高（像素）
    _pad: vec2<f32>,
};

@group(0) @binding(0) var tex_3d: texture_2d<f32>;
@group(0) @binding(1) var tex_samp: sampler;
@group(0) @binding(2) var<uniform> u: QuadUniform;

struct VertexOutput {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_quad(@builtin(vertex_index) idx: u32) -> VertexOutput {
    var unit = array<vec2<f32>, 6>(
        vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0),
        vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)
    );
    var out: VertexOutput;
    let l = unit[idx];
    // 左上原点像素坐标 → NDC（y 翻转）
    let px = u.rect.x + l.x * u.rect.z;
    let py = u.rect.y + l.y * u.rect.w;
    let ndc_x = (px / u.size.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (py / u.size.y) * 2.0;
    out.pos = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    // uv.y=0 对应 quad 顶边，与离屏纹理首行（wgpu 纹理坐标原点左上）一致
    out.uv = l;
    return out;
}

@fragment
fn fs_quad(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(tex_3d, tex_samp, in.uv);
}
"#;

/// 构建 3D PBR 渲染管线及其绑组布局。
///
/// 返回的 `scene_bgl` / `model_bgl` 必须与管线内部一致，/// 外部创建 BindGroup 时须使用这些 layout。
pub struct PipelineBundle {
    pub pipeline: wgpu::RenderPipeline,
    pub scene_bgl: wgpu::BindGroupLayout,
    pub model_bgl: wgpu::BindGroupLayout,
}

pub fn create_pbr_pipeline(
    device: &wgpu::Device,
    color_format: wgpu::TextureFormat,
    depth_format: wgpu::TextureFormat,
    sample_count: u32,
) -> PipelineBundle {
    let scene_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("scene-uniform-bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // M8·C3：shadow map 深度纹理（非过滤采样 + shader 手动 PCF）
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            // M8·C3：非过滤 sampler（depth 纹理不可线性过滤，Nearest 比较即可）
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                count: None,
            },
        ],
    });

    let model_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("model-uniform-texture-bgl"),
        entries: &[
            // ModelUniform
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            // Albedo texture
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
            // Sampler
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
            // M8·B3：法线贴图（共用 binding 2 sampler；无贴图时绑中性 1×1）
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            // M8·B3：metallic-roughness 贴图（mr_enabled=0 时不采样，仍绑默认图）
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    });

    let pipeline = create_pbr_pipeline_with_layout(
        device,
        color_format,
        depth_format,
        sample_count,
        &scene_bgl,
        &model_bgl,
    );

    PipelineBundle { pipeline, scene_bgl, model_bgl }
}

/// G2：以既有 scene/model 绑定组布局创建指定采样数的 PBR 管线。
///
/// 必须复用主管线返回的那份 BGL 实例：wgpu 按布局对象身份判定绑定组兼容性，
/// 相同内容另建一份也会使已有绑定组与新管线不匹配。`sample_count` 需与离屏
/// color/depth 纹理的采样数一致，否则 pass 编码时触发校验错误。
pub fn create_pbr_pipeline_with_layout(
    device: &wgpu::Device,
    color_format: wgpu::TextureFormat,
    depth_format: wgpu::TextureFormat,
    sample_count: u32,
    scene_bgl: &wgpu::BindGroupLayout,
    model_bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("pbr-3d-shader"),
        source: wgpu::ShaderSource::Wgsl(PBR_SHADER.into()),
    });

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("pbr-layout"),
        bind_group_layouts: &[Some(scene_bgl), Some(model_bgl)],
        ..Default::default()
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("pbr-pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(Vertex::desc()), Some(VertexTangent::desc())],
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: depth_format,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: sample_count,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}

/// 构建 M8·C3 阴影深度管线：复用主管线的 scene/model bind group layout 与顶点缓冲
/// 布局（同一份绑定组直接共用），无片元阶段只写深度；投影矩阵取 SceneUniform.light_view_proj。
///
/// layout 必须传入 `create_pbr_pipeline` 返回的那份（约束：管线与外部绑定同一实例）。
pub fn create_shadow_pipeline(
    device: &wgpu::Device,
    depth_format: wgpu::TextureFormat,
    scene_bgl: &wgpu::BindGroupLayout,
    model_bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("pbr-3d-shader"),
        source: wgpu::ShaderSource::Wgsl(PBR_SHADER.into()),
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("shadow-layout"),
        bind_group_layouts: &[Some(scene_bgl), Some(model_bgl)],
        ..Default::default()
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("shadow-pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_shadow"),
            compilation_options: Default::default(),
            buffers: &[Some(Vertex::desc())],
        },
        // 深度-only：无颜色目标、无片元阶段
        fragment: None,
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: depth_format,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    })
}

/// 构建 3D 场景级 bind group layout（供外部创建 bind group 使用）。
pub fn create_scene_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("scene-bgl"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}

/// 构建模型+纹理 bind group layout。
pub fn create_model_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("model-bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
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
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}
