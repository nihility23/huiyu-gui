//! 3D 渲染核心数据结构（feature "3d" 门控）。
//!
//! 定义顶点格式、网格、PBR 材质、相机、光源与场景等类型，
//! 供 Scene3D 组件与 GpuPresent 统一渲染通路使用。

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

/// GPU 网格资源：顶点/切线/索引缓冲 + 图元数量。
/// M8·B3：切线走**独立第二顶点缓冲**（location 3, Float32x4, stride 16），
/// `Vertex` 布局保持 32B 不变——避免改动主顶点缓冲引发 glTF 无切线、
/// shadow 管线（仅消费 position）等通路连锁改动；切线由 CPU 侧
/// [`crate::render3d::tangents::generate_tangents`] 单一事实源生成，退化顶点为 [0,0,0,0]。
pub struct Mesh {
    pub vertex_buffer: wgpu::Buffer,
    /// 逐顶点切线（xyz=单位切线 + w=手性），供法线贴图 TBN 基底
    pub tangent_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

impl Mesh {
    /// 从顶点与索引数据创建 GPU 网格；同步在 CPU 生成平滑顶点切线并上传第二缓冲。
    pub fn new(device: &wgpu::Device, vertices: &[Vertex], indices: &[u32]) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh-vertex"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let tangents = crate::render3d::tangents::generate_tangents(vertices, indices);
        let tangent_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh-tangent"),
            contents: bytemuck::cast_slice(&tangents),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("mesh-index"),
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        Self {
            vertex_buffer,
            tangent_buffer,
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
    /// 自发光 RGB（叠加到最终颜色，不受光照影响）
    pub emissive: [f32; 3],
    /// 贴图 UV 平铺缩放（默认 [1,1]）
    pub uv_tiling: [f32; 2],
    /// 贴图 UV 偏移（默认 [0,0]）
    pub uv_offset: [f32; 2],
    /// 无光照模式：1=直接输出 base_color×贴图（跳过 PBR，用于 UI 感/纯色实体）
    pub unlit: f32,
    pub _pad: [f32; 3],
}

impl Default for PbrMaterial {
    fn default() -> Self {
        Self {
            base_color: [0.8, 0.8, 0.8, 1.0],
            metallic: 0.0,
            roughness: 0.5,
            emissive: [0.0; 3],
            uv_tiling: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
            unlit: 0.0,
            _pad: [0.0; 3],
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

/// 光源类型。Directional：`direction` 为光传播方向；Point：`direction` 字段存
/// 光源**位置**（世界坐标），按距离 smooth 衰减。
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum LightKind {
    Directional,
    Point,
}

/// 光源参数（单视口最多 4 盏，见 [`SceneUniform`] 上限）。
#[derive(Copy, Clone)]
pub struct Light {
    /// 光线方向（方向光，归一化）或光源位置（点光）
    pub direction: glam::Vec3,
    pub color: [f32; 3],
    pub intensity: f32,
    /// 光源类型
    pub kind: LightKind,
    /// 点光衰减半径（0 = 不衰减）
    pub range: f32,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            direction: glam::Vec3::new(-0.5, -1.0, -0.3).normalize(),
            color: [1.0, 1.0, 1.0],
            intensity: 1.0,
            kind: LightKind::Directional,
            range: 0.0,
        }
    }
}

// ================= 环境天空（M8·C4） =================

/// 解析式渐变天空环境（三段色 IBL，线性空间 0-1）。
/// 片元内直接按方向解析采样（天顶→地平线→地面），不建 cubemap/额外 pass，
/// 规避 wgpu GL 后端多 pass 不稳；`intensity = 0` 时着色器完全跳过 IBL 支路（零回归）。
#[derive(Copy, Clone, Debug, Default)]
pub struct EnvSky {
    /// 天顶色（dir.y=+1）
    pub top: [f32; 3],
    /// 地平线色（dir.y=0，漫反射与镜面采样的基准环带）
    pub horizon: [f32; 3],
    /// 地面色（dir.y=-1）
    pub ground: [f32; 3],
    /// 环境光强度（0=关闭 IBL，与无此特性行为逐位一致）
    pub intensity: f32,
}

// ================= 3D 视口条目 =================

/// Scene3D 组件在 render() 时向渲染上下文注册的 3D 视口条目。
/// GpuPresent.present() 收集这些条目进行独立 3D 渲染 pass。
pub struct Viewport3DEntry {
    /// 视口唯一标识（Scene3D 实例序号）：present 侧增量帧按此 id 将本帧新收集
    /// 合并进上帧缓存（同 id 覆盖、新 id 追加），避免部分重收集帧的 REFRESH
    /// 整体替换丢掉未被重绘视口（表现为其它区域 3D 闪烁/消失）。
    pub id: u64,
    /// 视口在窗口中的逻辑坐标 (x, y, width, height)
    pub rect: [f32; 4],
    /// F1：宿主可见裁剪窗（屏幕逻辑坐标 x/y/w/h，通常为 ScrollView 内容区∩窗口）。
    /// 合成 quad 前按 clip∩rect∩屏幕 scissor，使部分滚出视口的 3D 不覆盖遮挡区域；
    /// 无裁剪场景下等于 rect 本身（全量可见）。
    pub clip: [f32; 4],
    /// F1：隐藏标记（Scene3D 完全滚出宿主视口时由收集侧注册）：本帧跳过离屏与合成，
    /// 依靠「收集器非空→缓存整组刷新」语义消除旧姿态残留。
    pub hidden: bool,
    /// 相机
    pub camera: Camera,
    /// 光源列表（超过上限的部分被渲染层截断）
    pub lights: Vec<Light>,
    /// 环境光颜色
    pub ambient: [f32; 3],
    /// 待绘制的实体
    pub entities: Vec<Entity3DData>,
    /// 离屏背景 RGBA（0-1 线性；alpha<1 时 3D 区域与 2D 底层透明合成）
    pub background: [f32; 4],
    /// M8·C4：解析式渐变天空环境光（intensity=0 时不参与着色）
    pub env: EnvSky,
    /// M8·C3：方向光阴影映射开关（false=不建 shadow pass、着色不采样，零回归）
    pub shadow_enabled: bool,
    /// M8·F2：z-order 层级（true=2D 之下）。present 单 pass 内合成顺序按此分流：
    /// `below` 组 quad 先于 2D blit 合成（配合收集侧在 base 打透明洞使 3D 穿透），
    /// `above`（默认）组后于 2D blit 合成（既有行为，零回归）。
    pub z_below: bool,
    /// M8·G2：请求的 MSAA 采样数（1=关闭，4=4x）。渲染层按设备能力自动降级；
    /// 离屏目标与 PBR 管线均需按实际采样数匹配（示例数不一致会被 wgpu 校验拒绝）。
    pub msaa: u32,
}

/// 单个 3D 实体数据（网格引用 + 材质 + 变换）。
pub struct Entity3DData {
    /// 实体名（`<Entity3D name="...">`）：M8·D3 拾取命中后作为 `@click` 事件 value 回报；
    /// 空串 = 未命名（事件 value 回退为实体下标字符串）。
    pub name: String,
    /// 网格类型名称（"cube"/"sphere"/"plane"/"cylinder"/"cone"/"torus"/"gltf"），
    /// 由 GpuPresent 在首次渲染时解析为 GPU mesh。
    pub mesh_type: String,
    /// 已注册的 GPU mesh ID（0 = 未注册，由 GpuPresent 填充）。
    pub mesh_id: u64,
    /// glTF 模型资源路径（mesh_type == "gltf" 时有效；CPU 网格由全局缓存供给）
    pub mesh_key: Option<String>,
    /// Albedo 贴图资源路径（None = 绑定白色 1×1，等价于纯色 base_color）
    pub texture_path: Option<String>,
    /// M8·B3：法线贴图资源路径（None = 绑定中性法线 1×1 (0.5,0.5,1)，TBN 扰动回退几何法线）
    pub normal_texture_path: Option<String>,
    /// M8·B3：metallic-roughness 贴图资源路径（None = 不启用，用材质标量 metallic/roughness）
    pub mr_texture_path: Option<String>,
    pub material: PbrMaterial,
    pub model_matrix: glam::Mat4,
}
