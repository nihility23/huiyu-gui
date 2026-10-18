//! GPU Uniform Buffer 布局定义（feature "gpu" 门控）。
//!
//! 两组 uniform：
//! - `SceneUniform`（group 0）：per-viewport，含 view_proj 矩阵、相机位置、方向光参数、环境光
//! - `ModelUniform`（group 1）：per-entity，含 model 矩阵与 PBR 材质参数

use bytemuck::{Pod, Zeroable};

/// 视口合成 uniform（quad 管线 group 0, binding 2）：
/// 把某张 3D 离屏纹理作为矩形贴到目标（swapchain）的指定像素区域。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct QuadUniform {
    /// 视口矩形 (x, y, width, height)，像素坐标，左上原点
    pub rect: [f32; 4],
    /// 渲染目标尺寸 (width, height)，像素
    pub size: [f32; 2],
    pub _pad: [f32; 2],
}

/// 场景级 uniform（group 0, binding 0）：每个视口帧更新一次。
///
/// 多光源布局：固定容量 [`MAX_LIGHTS`] 个 [`GpuLight`]，实际数量由 `light_count` 给出，
/// shader 内循环前 count。字段布局与 WGSL `SceneUniform` 逐字节对齐（vec3 均与紧跟的
/// 标量配对凑满 16 字节，保证 Rust repr(C) 紧凑布局与 WGSL 对齐规则一致）。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct SceneUniform {
    /// View * Projection 矩阵 (column-major)
    pub view_proj: [[f32; 4]; 4],
    /// 相机世界坐标
    pub camera_pos: [f32; 3],
    pub _pad0: f32,
    /// 环境光颜色
    pub ambient: [f32; 3],
    /// 有效光源数（f32 存储，shader 内转 u32）
    pub light_count: f32,
    /// 光源数组（方向光 + 点光混合，未用槽位全零即可）
    pub lights: [GpuLight; MAX_LIGHTS],
    /// M8·C4：解析式渐变天空三段色（线性 0-1）+ 强度；每个 vec3 与紧跟标量配对凑 16B
    pub env_top: [f32; 3],
    pub env_intensity: f32,
    pub env_horizon: [f32; 3],
    pub _pad1: f32,
    pub env_ground: [f32; 3],
    pub _pad2: f32,
    /// M8·C3：第一盏方向光的光空间 View*Proj（正交投影），shadow pass 投影与
    /// 片元 world→shadow UV 映射共用同一矩阵
    pub light_view_proj: [[f32; 4]; 4],
    /// M8·C3：x=开关(1=启用)，y=纹素尺寸(1/SHADOW_MAP_SIZE)，z=深度 bias，w=法线偏移
    pub shadow_params: [f32; 4],
}

/// 单光源 GPU 布局。
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Pod, Zeroable)]
pub struct GpuLight {
    /// 方向光：光线传播方向（归一化）；点光：光源世界位置。w = 类型（0=dir, 1=point）
    pub dir_or_pos: [f32; 4],
    /// 光颜色 RGB + 强度 W
    pub color_intensity: [f32; 4],
    /// x = 衰减半径（0 = 不衰减），yzw = 保留
    pub params: [f32; 4],
}

/// 单视口最大光源数（与 WGSL 数组长度一致）。
pub const MAX_LIGHTS: usize = 4;

/// M8·C3：shadow map 固定分辨率（正方形，Depth32Float）。
pub const SHADOW_MAP_SIZE: u32 = 1024;

/// M8·C3：阴影光空间参数（CPU 侧载体，打包进 SceneUniform 尾部两字段）。
#[derive(Copy, Clone, Debug, Default)]
pub struct SceneShadow {
    /// 光空间 View*Proj（由 render3d::shadow_light_matrix 计算）
    pub light_view_proj: [[f32; 4]; 4],
    /// 本帧是否启用（false → shadow_params 全零，着色器完全跳过采样）
    pub enabled: bool,
}

/// 模型级 uniform（group 1, binding 0）：每个实体帧更新。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ModelUniform {
    /// Model 矩阵 (column-major)
    pub model: [[f32; 4]; 4],
    /// PBR 基础色 RGBA
    pub base_color: [f32; 4],
    /// 金属度 / 粗糙度 / 无光照标志 / M8·B3 metallic-roughness 贴图开关
    pub metallic: f32,
    pub roughness: f32,
    pub unlit: f32,
    /// M8·B3：>0.5 时片元从 mr_tex 采样金属度/粗糙度（g=粗糙度、b=金属度），
    /// 否则用上面 uniform 的标量 metallic/roughness（零回归）。
    pub mr_enabled: f32,
    /// 贴图 UV 平铺与偏移
    pub uv_tiling: [f32; 2],
    pub uv_offset: [f32; 2],
    /// 自发光 RGB + 保留
    pub emissive: [f32; 3],
    pub _pad_e: f32,
}

impl SceneUniform {
    /// 从相机与光照数据构建（光源截断到 [`MAX_LIGHTS`]）。
    pub fn from_scene(
        camera: &crate::render3d::types::Camera,
        lights: &[crate::render3d::types::Light],
        ambient: [f32; 3],
        env: &crate::render3d::types::EnvSky,
        shadow: &SceneShadow,
    ) -> Self {
        use crate::render3d::types::LightKind;
        let vp = camera.view_proj();
        let mut out = Self {
            view_proj: vp.to_cols_array_2d(),
            camera_pos: camera.position.to_array(),
            _pad0: 0.0,
            ambient,
            light_count: 0.0,
            lights: [GpuLight::default(); MAX_LIGHTS],
            env_top: env.top,
            env_intensity: env.intensity,
            env_horizon: env.horizon,
            _pad1: 0.0,
            env_ground: env.ground,
            _pad2: 0.0,
            light_view_proj: shadow.light_view_proj,
            // 开关/纹素尺寸/深度 bias/法线偏移（后两值为经验常量，随开关一起生效）
            shadow_params: [
                shadow.enabled as u8 as f32,
                1.0 / SHADOW_MAP_SIZE as f32,
                0.0025,
                0.03,
            ],
        };
        for (slot, l) in out.lights.iter_mut().zip(lights.iter()) {
            let point = matches!(l.kind, LightKind::Point);
            *slot = GpuLight {
                dir_or_pos: [l.direction.x, l.direction.y, l.direction.z, if point { 1.0 } else { 0.0 }],
                color_intensity: [l.color[0], l.color[1], l.color[2], l.intensity],
                params: [if point { l.range } else { 0.0 }, 0.0, 0.0, 0.0],
            };
            out.light_count += 1.0;
        }
        out
    }
}

impl ModelUniform {
    /// 从 model 矩阵与材质构建。
    pub fn from_entity(
        model: glam::Mat4,
        material: &crate::render3d::types::PbrMaterial,
        mr_enabled: bool,
    ) -> Self {
        Self {
            model: model.to_cols_array_2d(),
            base_color: material.base_color,
            metallic: material.metallic,
            roughness: material.roughness,
            unlit: material.unlit,
            mr_enabled: if mr_enabled { 1.0 } else { 0.0 },
            uv_tiling: material.uv_tiling,
            uv_offset: material.uv_offset,
            emissive: material.emissive,
            _pad_e: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render3d::types::{Camera, Light, PbrMaterial};

    /// WGSL `struct` 与 shader 内声明必须逐字节对齐，这里钉死三个 uniform 的内存布局尺寸
    /// （改动字段顺序/新增 padding 会立即破坏这些断言）。
    #[test]
    fn uniform_struct_sizes() {
        assert_eq!(std::mem::size_of::<GpuLight>(), 48);
        assert_eq!(
            std::mem::size_of::<SceneUniform>(),
            64 + 16 + 16 + 48 * MAX_LIGHTS + 48 + 64 + 16
        );
        assert_eq!(std::mem::size_of::<ModelUniform>(), 128);
        assert_eq!(std::mem::size_of::<QuadUniform>(), 32);
    }

    #[test]
    fn scene_uniform_maps_camera_and_lights() {
        let cam = Camera {
            position: glam::Vec3::new(0.0, 1.0, 4.0),
            ..Camera::default()
        };
        let dir = Light {
            direction: glam::Vec3::new(0.0, -1.0, 0.0),
            intensity: 0.7,
            ..Light::default()
        };
        let point = Light {
            direction: glam::Vec3::new(2.0, 3.0, 0.0),
            color: [1.0, 0.5, 0.0],
            intensity: 2.0,
            kind: crate::render3d::types::LightKind::Point,
            range: 8.0,
        };
        let su = SceneUniform::from_scene(&cam, &[dir, point], [0.2, 0.2, 0.2], &crate::render3d::types::EnvSky::default(), &SceneShadow::default());
        assert_eq!(su.camera_pos, [0.0, 1.0, 4.0]);
        assert_eq!(su.light_count, 2.0);
        assert_eq!(su.ambient, [0.2, 0.2, 0.2]);
        // 第一盏：方向光，kind=0
        assert_eq!(su.lights[0].dir_or_pos, [0.0, -1.0, 0.0, 0.0]);
        assert_eq!(su.lights[0].color_intensity, [1.0, 1.0, 1.0, 0.7]);
        // 第二盏：点光，位置存 dir_or_pos，kind=1，半径存 params.x
        assert_eq!(su.lights[1].dir_or_pos, [2.0, 3.0, 0.0, 1.0]);
        assert_eq!(su.lights[1].color_intensity, [1.0, 0.5, 0.0, 2.0]);
        assert_eq!(su.lights[1].params[0], 8.0);
        // view_proj 为非零矩阵（透视投影应写入第四列的透视分量）
        assert_ne!(su.view_proj, [[0.0; 4]; 4]);
    }

    /// M8·C4：渐变天空三段色与强度透传到 GPU 布局尾部。
    #[test]
    fn scene_uniform_maps_env_sky() {
        let env = crate::render3d::types::EnvSky {
            top: [0.2, 0.4, 0.9],
            horizon: [0.7, 0.7, 0.75],
            ground: [0.1, 0.08, 0.06],
            intensity: 1.5,
        };
        let su = SceneUniform::from_scene(&Camera::default(), &[], [0.0; 3], &env, &SceneShadow::default());
        assert_eq!(su.env_top, [0.2, 0.4, 0.9]);
        assert_eq!(su.env_horizon, [0.7, 0.7, 0.75]);
        assert_eq!(su.env_ground, [0.1, 0.08, 0.06]);
        assert_eq!(su.env_intensity, 1.5);
    }

    /// 超出 MAX_LIGHTS 的光源被截断，不会溢出数组。
    #[test]
    fn scene_uniform_clamps_light_count() {
        let cam = Camera::default();
        let lights = vec![Light::default(); MAX_LIGHTS + 3];
        let su = SceneUniform::from_scene(&cam, &lights, [0.0; 3], &crate::render3d::types::EnvSky::default(), &SceneShadow::default());
        assert_eq!(su.light_count, MAX_LIGHTS as f32);
    }

    /// M8·C3：阴影开关与光矩阵透传；关闭时 shadow_params.x 归零（着色器据此跳过）。
    #[test]
    fn scene_uniform_maps_shadow_switch() {
        let m = glam::Mat4::from_translation(glam::Vec3::new(1.0, 2.0, 3.0)).to_cols_array_2d();
        let on = SceneUniform::from_scene(
            &Camera::default(), &[], [0.0; 3],
            &crate::render3d::types::EnvSky::default(),
            &SceneShadow { light_view_proj: m, enabled: true },
        );
        assert_eq!(on.shadow_params[0], 1.0);
        assert_eq!(on.light_view_proj, m);
        // 纹素尺寸 = 1/分辨率，与 SHADOW_MAP_SIZE 一致
        assert!((on.shadow_params[1] - 1.0 / SHADOW_MAP_SIZE as f32).abs() < 1e-7);
        let off = SceneUniform::from_scene(
            &Camera::default(), &[], [0.0; 3],
            &crate::render3d::types::EnvSky::default(),
            &SceneShadow::default(),
        );
        assert_eq!(off.shadow_params[0], 0.0);
        assert_eq!(off.light_view_proj, [[0.0; 4]; 4]);
    }

    #[test]
    fn model_uniform_maps_material() {
        let m = PbrMaterial {
            base_color: [0.1, 0.2, 0.3, 1.0],
            metallic: 0.8,
            roughness: 0.25,
            emissive: [0.4, 0.5, 0.6],
            uv_tiling: [2.0, 3.0],
            uv_offset: [0.5, 0.25],
            unlit: 0.0,
            _pad: [0.0; 3],
        };
        let mu = ModelUniform::from_entity(glam::Mat4::IDENTITY, &m, false);
        assert_eq!(mu.base_color, [0.1, 0.2, 0.3, 1.0]);
        assert_eq!(mu.metallic, 0.8);
        assert_eq!(mu.roughness, 0.25);
        assert_eq!(mu.emissive, [0.4, 0.5, 0.6]);
        assert_eq!(mu.uv_tiling, [2.0, 3.0]);
        assert_eq!(mu.uv_offset, [0.5, 0.25]);
        assert_eq!(mu.model, glam::Mat4::IDENTITY.to_cols_array_2d());
    }

    /// Pod 安全性：字节视图长度必须等于结构体大小（bytemuck 转换前提）。
    #[test]
    fn pod_cast_roundtrip() {
        let q = QuadUniform { rect: [1.0, 2.0, 3.0, 4.0], size: [5.0, 6.0], _pad: [0.0; 2] };
        let bytes = bytemuck::bytes_of(&q);
        assert_eq!(bytes.len(), std::mem::size_of::<QuadUniform>());
        let back: QuadUniform = *bytemuck::from_bytes(bytes);
        assert_eq!(back.rect, [1.0, 2.0, 3.0, 4.0]);
    }
}
