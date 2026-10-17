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
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct SceneUniform {
    /// View * Projection 矩阵 (column-major)
    pub view_proj: [[f32; 4]; 4],
    /// 相机世界坐标
    pub camera_pos: [f32; 3],
    pub _pad0: f32,
    /// 主方向光方向（归一化，从光源指向场景）
    pub light_dir: [f32; 3],
    pub light_intensity: f32,
    /// 主方向光颜色
    pub light_color: [f32; 3],
    pub _pad1: f32,
    /// 环境光颜色
    pub ambient: [f32; 3],
    pub _pad2: f32,
}

/// 模型级 uniform（group 1, binding 0）：每个实体帧更新。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct ModelUniform {
    /// Model 矩阵 (column-major)
    pub model: [[f32; 4]; 4],
    /// PBR 材质参数（对齐到 types::PbrMaterial）
    pub base_color: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub _pad: [f32; 2],
}

impl SceneUniform {
    /// 从相机与光照数据构建。
    pub fn from_scene(
        camera: &crate::render3d::types::Camera,
        light: &crate::render3d::types::Light,
        ambient: [f32; 3],
    ) -> Self {
        let vp = camera.view_proj();
        Self {
            view_proj: vp.to_cols_array_2d(),
            camera_pos: camera.position.to_array(),
            _pad0: 0.0,
            light_dir: light.direction.to_array(),
            light_intensity: light.intensity,
            light_color: light.color,
            _pad1: 0.0,
            ambient,
            _pad2: 0.0,
        }
    }
}

impl ModelUniform {
    /// 从 model 矩阵与材质构建。
    pub fn from_entity(
        model: glam::Mat4,
        material: &crate::render3d::types::PbrMaterial,
    ) -> Self {
        Self {
            model: model.to_cols_array_2d(),
            base_color: material.base_color,
            metallic: material.metallic,
            roughness: material.roughness,
            _pad: [0.0; 2],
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
        assert_eq!(std::mem::size_of::<SceneUniform>(), 128);
        assert_eq!(std::mem::size_of::<ModelUniform>(), 96);
        assert_eq!(std::mem::size_of::<QuadUniform>(), 32);
    }

    #[test]
    fn scene_uniform_maps_camera_and_light() {
        let cam = Camera {
            position: glam::Vec3::new(0.0, 1.0, 4.0),
            ..Camera::default()
        };
        let light = Light {
            direction: glam::Vec3::new(0.0, -1.0, 0.0),
            intensity: 0.7,
            ..Light::default()
        };
        let su = SceneUniform::from_scene(&cam, &light, [0.2, 0.2, 0.2]);
        assert_eq!(su.camera_pos, [0.0, 1.0, 4.0]);
        assert_eq!(su.light_dir, [0.0, -1.0, 0.0]);
        assert_eq!(su.light_intensity, 0.7);
        assert_eq!(su.ambient, [0.2, 0.2, 0.2]);
        // view_proj 为非零矩阵（透视投影应写入第四列的透视分量）
        assert_ne!(su.view_proj, [[0.0; 4]; 4]);
    }

    #[test]
    fn model_uniform_maps_material() {
        let m = PbrMaterial {
            base_color: [0.1, 0.2, 0.3, 1.0],
            metallic: 0.8,
            roughness: 0.25,
            _pad: [0.0; 2],
        };
        let mu = ModelUniform::from_entity(glam::Mat4::IDENTITY, &m);
        assert_eq!(mu.base_color, [0.1, 0.2, 0.3, 1.0]);
        assert_eq!(mu.metallic, 0.8);
        assert_eq!(mu.roughness, 0.25);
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
