//! 3D 渲染核心数据结构（feature "gpu" 门控）。
//!
//! 定义顶点格式、网格、PBR 材质、相机、光源与场景等类型，
//! 供 Scene3D 组件与 WgpuSurface 统一渲染通路使用。

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

// ================= 顶点格式 =================

/// 3D 顶点（位置 + 法线 + UV），对应 GPU 顶点缓冲布局。
/// 总 32 字节：position(12) + normal(12) + uv(8)。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

impl Vertex {
    /// wgpu 顶点缓冲布局描述
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        use std::mem;
        wgpu::VertexBufferLayout {
            array_stride: mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                // position
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // normal
                wgpu::VertexAttribute {
                    offset: mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
                // uv
                wgpu::VertexAttribute {
                    offset: (mem::size_of::<[f32; 3]>() * 2) as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}

// ================= 网格 =================

/// GPU 网格资源：顶点/索引缓冲 + 图元数量。
pub struct Mesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

impl Mesh {
    /// 从顶点与索引数据创建 GPU 网格。
    pub fn new(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh-vertex"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh-index"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        }
    }
}

// ================= PBR 材质 =================

/// PBR 材质参数（金属度/粗糙度工作流）。
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct PbrMaterial {
    /// 基础色 RGBA（线性空间，0-1）
    pub base_color: [f32; 4],
    /// 金属度 0=dielectric, 1=metal
    pub metallic: f32,
    /// 粗糙度 0=镜面, 1=完全漫散
    pub roughness: f32,
    pub _pad: [f32; 2],
}

impl Default for PbrMaterial {
    fn default() -> Self {
        Self {
            base_color: [0.8, 0.8, 0.8, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            _pad: [0.0; 2],
        }
    }
}

// ================= 相机 =================

/// 透视相机参数。
pub struct Camera {
    pub position: glam::Vec3,
    pub target: glam::Vec3,
    pub up: glam::Vec3,
    pub fov_deg: f32,
    pub near: f32,
    pub far: f32,
    pub aspect: f32,
}

impl Camera {
    /// 构建 View * Projection 矩阵。
    pub fn view_proj(&self) -> glam::Mat4 {
        let view = glam::Mat4::look_at_rh(self.position, self.target, self.up);
        let proj = glam::Mat4::perspective_rh(
            self.fov_deg.to_radians(),
            self.aspect,
            self.near,
            self.far,
        );
        proj * view
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: glam::Vec3::new(0.0, 0.0, 5.0),
            target: glam::Vec3::ZERO,
            up: glam::Vec3::Y,
            fov_deg: 45.0,
            near: 0.1,
            far: 100.0,
            aspect: 1.0,
        }
    }
}

// ================= 光源 =================

/// 方向光参数。
#[derive(Copy, Clone)]
pub struct Light {
    /// 光线方向（从光源指向场景，归一化）
    pub direction: glam::Vec3,
    pub color: [f32; 3],
    pub intensity: f32,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            direction: glam::Vec3::new(-0.5, -1.0, -0.3).normalize(),
            color: [1.0, 1.0, 1.0],
            intensity: 1.0,
        }
    }
}

// ================= 3D 视口条目 =================

/// Scene3D 组件在 render() 时向渲染上下文注册的 3D 视口条目。
/// WgpuSurface.present() 收集这些条目进行独立 3D 渲染 pass。
pub struct Viewport3DEntry {
    /// 视口在窗口中的逻辑坐标 (x, y, width, height)
    pub rect: [f32; 4],
    /// 相机
    pub camera: Camera,
    /// 光源列表
    pub lights: Vec<Light>,
    /// 环境光颜色
    pub ambient: [f32; 3],
    /// 待绘制的实体
    pub entities: Vec<Entity3DData>,
}

/// 单个 3D 实体数据（网格引用 + 材质 + 变换）。
pub struct Entity3DData {
    /// 网格类型名称（"cube"/"sphere"/"plane"），由 WgpuSurface 在首次渲染时解析为 GPU mesh。
    pub mesh_type: String,
    /// 已注册的 GPU mesh ID（0 = 未注册，由 WgpuSurface 填充）。
    pub mesh_id: u64,
    pub material: PbrMaterial,
    pub model_matrix: glam::Mat4,
}
