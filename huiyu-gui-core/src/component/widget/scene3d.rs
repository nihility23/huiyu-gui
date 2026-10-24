//! Scene3D 三维场景组件（仅 `3d` feature 开启时存在，`3d` 自动开启 `render-wgpu`）。
//! - `3d` 开启：组件类型参与编译，`render()` 向全局收集器注册本帧视口，
//!   GpuPresent.present() 消费后在 swapchain pass 之前渲染 3D 并合成；
//! - `3d` 关闭：组件类型编译期剔除，DSL 工厂不识别 `Scene3D`
//!   标签（按未知控件跳过，不创建组件），页面上不会出现 Scene3D。
//!
//! 本文件的 3D 视口收集器/全树帧标志等辅助项与组件解耦，保持无条件可用
//! （widget_factory 的全树帧标记在两种配置下都会调用）。
//!
//! M8 组件能力（分档交付）：
//! - A1 图元：cube/sphere/plane/cylinder/cone/torus/capsule；A2 glTF：`model="x.glb"`；
//! - A3 多实体：`<Entity3D>` 子标签（缺省时顶层属性隐式建单实体，旧页面行为不变）；
//! - B1/B2 材质：texture 贴图、emissive 自发光、unlit、uv-tiling/uv-offset；
//! - C1 多光源：`<Light>` 子标签（方向光/点光，上限 4 盏）；C2 背景：`background` 属性，
//!   同时驱动 2D 占位底色与离屏清屏色（alpha<1 时与 2D 底层透明合成）；
//! - D1 相机：camera-position/target/near/far；E1/E2 动画：rotation-axis 转轴参数化。
//! - D2 交互轨道相机：`orbit: true` 后视口内拖拽旋转、滚轮缩放（球坐标绕 camera-target，
//!   顶层与 ScrollView 内两条事件路径均已接线，交互期间增量重绘持续合成新姿态）；
//! - F1 视口裁剪：collect 时读取渲染器当前裁剪窗（ScrollView 内容区/窗口交集），
//!   合成 quad 以 scissor 裁剪——Scene3D 部分滚出视口时 3D 不再覆盖表头等遮挡区域；
//!   完全滚出时由 ScrollView 注册 hidden 视口，本帧清位不再合成。

#[cfg(feature = "3d")]
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
#[cfg(feature = "3d")]
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
#[cfg(feature = "3d")]
use huiyu_gui_graphics::render::Render;
#[cfg(feature = "3d")]
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
#[cfg(feature = "3d")]
use huiyu_gui_ui::style::color::Color;
#[cfg(feature = "3d")]
use huiyu_gui_ui::style::color_style::ColorStyle;

#[cfg(feature = "3d")]
use crate::component::widget::widget_trait::Widget;

#[cfg(feature = "3d")]
use crate::render3d::types::{Camera, Entity3DData, EnvSky, Light, LightKind, PbrMaterial, Viewport3DEntry};

// 全局 3D 视口收集器与整树渲染标志已随 render3d 外迁至 render-wgpu（render3d::collector）：
// 本组件仅在 2D 树渲染阶段推入视口条目，present 侧（GpuPresent）按同窗 id drain/消费。
#[cfg(feature = "3d")]
use crate::render3d::collector::VIEWPORT_COLLECTOR;

// ============ 实体/光源描述（仅 3d feature） ============

/// 解析 `a,b,c` 三元组字符串。
#[cfg(feature = "3d")]
fn parse_tri(value: &str) -> Option<[f32; 3]> {
    let parts: Vec<f32> = value.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    if parts.len() == 3 { Some([parts[0], parts[1], parts[2]]) } else { None }
}

/// 解析 `a,b` 二元组字符串。
#[cfg(feature = "3d")]
fn parse_pair(value: &str) -> Option<[f32; 2]> {
    let parts: Vec<f32> = value.split(',').filter_map(|s| s.trim().parse().ok()).collect();
    if parts.len() == 2 { Some([parts[0], parts[1]]) } else { None }
}

/// sRGB 0-255 颜色转线性空间 0-1（PBR 着色在近似线性空间运算，回读时 shader 做 gamma 编码）。
#[cfg(feature = "3d")]
fn srgb_to_linear(c8: [u8; 3]) -> [f32; 3] {
    [
        (c8[0] as f32 / 255.0).powf(2.2),
        (c8[1] as f32 / 255.0).powf(2.2),
        (c8[2] as f32 / 255.0).powf(2.2),
    ]
}

/// 轨道相机俯仰角上限（弧度，≈85°）：防止翻过北极后 yaw/画面翻转。
#[cfg(feature = "3d")]
pub const ORBIT_PITCH_LIMIT: f32 = 1.483_529_7; // 85f32.to_radians()

/// 由轨道视角参数计算相机位置（球坐标，yaw=0/pitch=0 时位于目标 +Z 前方，
/// 与旧默认相机 (0,0,dist) look_at 惯例一致）。纯函数供单测锁定。
#[cfg(feature = "3d")]
pub fn orbit_camera_pose(yaw: f32, pitch: f32, dist: f32, target: [f32; 3]) -> [f32; 3] {
    let cp = pitch.cos();
    [
        target[0] + dist * cp * yaw.sin(),
        target[1] + dist * pitch.sin(),
        target[2] + dist * cp * yaw.cos(),
    ]
}

/// 反推：相机位置 → (yaw, pitch, 距离)。与 [`orbit_camera_pose`] 互逆；
/// 重合于目标时退化为前向默认机位（防除零）。
#[cfg(feature = "3d")]
pub fn orbit_angles_from(position: [f32; 3], target: [f32; 3]) -> (f32, f32, f32) {
    let v = [
        position[0] - target[0],
        position[1] - target[1],
        position[2] - target[2],
    ];
    let dist = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if dist < 1e-4 {
        return (0.0, 0.0, 1e-4);
    }
    let pitch = (v[1] / dist).clamp(-1.0, 1.0).asin();
    let yaw = v[0].atan2(v[2]);
    (yaw, pitch, dist)
}

/// 单个 3D 实体描述（`<Entity3D>` 子标签数据；顶层属性隐式作用于隐式单实体）。
#[cfg(feature = "3d")]
#[derive(Clone, PartialEq, Debug)]
pub struct EntityDesc {
    /// 实体名（`<Entity3D name="...">`）：M8·D3 拾取命中后作为 `@click` 事件 value。
    pub name: String,
    /// 网格类型："cube"|"sphere"|"plane"|"cylinder"|"cone"|"torus"|"capsule"|"gltf"
    pub mesh_type: String,
    /// glTF 模型资源路径（mesh_type 为 "gltf" 时生效）
    pub model_path: String,
    /// Albedo 贴图资源路径（空 = 纯色）
    pub texture: String,
    /// M8·B3：法线贴图资源路径（空 = 不启用，回退几何法线）
    pub normal_texture: String,
    /// M8·B3：metallic-roughness 贴图资源路径（空 = 不启用，用材质标量）
    pub mr_texture: String,
    /// 基础色 RGBA（0-255 sRGB）
    pub color: [u8; 4],
    pub metallic: f32,
    pub roughness: f32,
    /// 自发光 RGB（0-255 sRGB，叠加不受光照影响）
    pub emissive: [u8; 3],
    /// 无光照模式（直接输出基础色）
    pub unlit: bool,
    pub uv_tiling: [f32; 2],
    pub uv_offset: [f32; 2],
    /// 位置/均匀缩放/初始欧拉角（度，绕场景转轴）
    pub position: [f32; 3],
    pub scale: f32,
    pub rotation_offset: f32,
    /// 是否参与自转（继承顶层 auto-rotate 开关）
    pub auto_rotate: bool,
    /// 内部：自转累计角（弧度）
    pub angle: f32,
}

#[cfg(feature = "3d")]
impl Default for EntityDesc {
    fn default() -> Self {
        Self {
            name: String::new(),
            mesh_type: "cube".to_string(),
            model_path: String::new(),
            texture: String::new(),
            normal_texture: String::new(),
            mr_texture: String::new(),
            color: [64, 140, 242, 255],
            metallic: 0.3,
            roughness: 0.7,
            emissive: [0, 0, 0],
            unlit: false,
            uv_tiling: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
            position: [0.0, 0.0, 0.0],
            scale: 1.0,
            rotation_offset: 0.0,
            auto_rotate: true,
            angle: 0.0,
        }
    }
}

#[cfg(feature = "3d")]
impl EntityDesc {
    /// 实体级属性入口（`<Entity3D>` 子标签与顶层隐式实体共用）。
    pub fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "name" | "id" => self.name = value.to_string(),
            "mesh" | "mesh-type" => self.mesh_type = value.to_string(),
            "model" => {
                self.model_path = value.to_string();
                self.mesh_type = "gltf".to_string();
            }
            "texture" | "image" => self.texture = value.to_string(),
            "normal-texture" | "normal_texture" | "normalMap" => self.normal_texture = value.to_string(),
            "mr-texture" | "mr_texture" | "metallic-roughness" => self.mr_texture = value.to_string(),
            "color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.color = [c.red, c.green, c.blue, c.alpha];
                }
            }
            "metallic" => self.metallic = value.parse().unwrap_or(self.metallic),
            "roughness" => self.roughness = value.parse().unwrap_or(self.roughness),
            "emissive" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.emissive = [c.red, c.green, c.blue];
                }
            }
            "unlit" => self.unlit = value == "true" || value == "1",
            "uv-tiling" | "uv_tiling" => {
                if let Some(t) = parse_pair(value) {
                    self.uv_tiling = t;
                }
            }
            "uv-offset" | "uv_offset" => {
                if let Some(o) = parse_pair(value) {
                    self.uv_offset = o;
                }
            }
            "position" => {
                if let Some(p) = parse_tri(value) {
                    self.position = p;
                }
            }
            "scale" => self.scale = value.parse().unwrap_or(self.scale),
            "rotation-offset" | "rotation_offset" => {
                self.rotation_offset = value.parse().unwrap_or(self.rotation_offset)
            }
            "auto-rotate" | "auto_rotate" => {
                self.auto_rotate = value == "true" || value == "1";
            }
            _ => {}
        }
    }

    /// 推进自转（欧拉角制，绕场景 rotation-axis）。
    fn advance(&mut self, speed: f32, axis: &[f32; 3]) {
        if !self.auto_rotate {
            return;
        }
        self.angle += speed;
        if self.angle > std::f32::consts::TAU {
            self.angle -= std::f32::consts::TAU;
        }
        let _ = axis; // 单转轴标量推进即可；转轴方向在 render 组装四元数时统一应用
    }
}

/// 光源描述（`<Light>` 子标签数据）。
#[cfg(feature = "3d")]
#[derive(Clone)]
pub struct LightDesc {
    /// "directional" | "point"
    pub kind: String,
    /// 方向光：传播方向；点光：光源位置
    pub vector: [f32; 3],
    /// 光色 RGB（0-255 sRGB）
    pub color: [u8; 3],
    pub intensity: f32,
    /// 点光衰减半径（0 = 不衰减）
    pub range: f32,
}

#[cfg(feature = "3d")]
impl Default for LightDesc {
    fn default() -> Self {
        Self {
            kind: "directional".to_string(),
            vector: [-0.5, -1.0, -0.3],
            color: [255, 255, 255],
            intensity: 1.0,
            range: 0.0,
        }
    }
}

#[cfg(feature = "3d")]
impl LightDesc {
    pub fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "type" | "light-type" => self.kind = value.to_string(),
            "direction" => {
                if let Some(v) = parse_tri(value) {
                    self.vector = v;
                }
            }
            "position" => {
                if let Some(v) = parse_tri(value) {
                    self.vector = v;
                }
            }
            "color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.color = [c.red, c.green, c.blue];
                }
            }
            "intensity" => self.intensity = value.parse().unwrap_or(self.intensity),
            "range" => self.range = value.parse().unwrap_or(self.range),
            _ => {}
        }
    }
}

// ============ Scene3D 组件（仅 3d feature） ============

/// Scene3D 三维场景组件结构体。
#[cfg(feature = "3d")]
#[derive(Clone)]
pub struct Scene3D {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub visible: bool,
    /// DSL 字符串 `id`（`Scene3D { id: "my_scene" }`）：供 [`WidgetFactory::with_scene3d_by_id`]
    /// 命令式定位实例（M8·F4）。与 `viewport_id`（u64 全局递增）无关，后者仅用于 present 侧
    /// 增量帧合并。
    pub id: String,
    /// 视口唯一序号（全局递增）：present 增量帧按此 id 合并视口缓存，
    /// 使未被本帧重收集的视口保持上帧姿态继续合成而非被整体替换丢弃。
    pub viewport_id: u64,
    /// 实体列表；无 `<Entity3D>` 子标签时含一个由顶层属性驱动的隐式实体
    pub entities: Vec<EntityDesc>,
    /// 光源列表；无 `<Light>` 子标签时由顶层 light-* 属性生成单方向光
    pub lights: Vec<LightDesc>,
    /// 环境光强度（RGB 均等）
    pub ambient_intensity: f32,
    /// 相机 FOV（度）
    pub camera_fov: f32,
    /// 相机距离（未显式给 camera-position 时的 z 位置）
    pub camera_distance: f32,
    /// 相机位置/注视点/近远裁剪面（D1）
    pub camera_position: [f32; 3],
    pub camera_target: [f32; 3],
    pub camera_near: f32,
    pub camera_far: f32,
    /// 是否自动旋转（场景总开关，实体另有各自 auto-rotate）
    pub auto_rotate: bool,
    /// 旋转速度（弧度/帧，tick 驱动）
    pub rotation_speed: f32,
    /// 自转转轴（E2 参数化）
    pub rotation_axis: [f32; 3],
    /// 离屏背景 RGBA（0-255 sRGB；alpha<1 时 3D 区域与 2D 底层透明合成）
    pub background: [u8; 4],
    /// M8·C4：渐变天空环境三段色（0-255 sRGB，收集时转线性）与强度；
    /// `env-intensity = 0`（默认）时 IBL 完全关闭，既有页面零回归。
    pub env_top: [u8; 3],
    pub env_horizon: [u8; 3],
    pub env_ground: [u8; 3],
    pub env_intensity: f32,
    /// M8·C3：方向光阴影映射（shadow map + 3×3 PCF）。`shadow: false`（默认）时
    /// 完全跳过 shadow pass，既有页面零回归；开启后仅第一盏方向光投影。
    pub shadow: bool,
    /// D2：交互轨道相机开关（`orbit: true`）。开启后相机位置由 yaw/pitch/distance 球坐标
    /// 决定（初值从当前 camera_position 反推），camera-position 不再直接生效。
    pub orbit_enabled: bool,
    /// 轨道角（弧度）：yaw 绕目标竖直轴、pitch 俯仰（clamp ±85°）
    pub orbit_yaw: f32,
    pub orbit_pitch: f32,
    /// 相机到目标中心距离（滚轮缩放，clamp [0.5, 50]）
    pub orbit_distance: f32,
    /// 拖拽态：按下命中视口置位，移动增量更新角，抬起复位
    pub orbit_dragging: bool,
    /// 上次拖拽采样点（坐标系与 begin 命中判定一致：顶层=屏幕、ScrollView 内容空间由入口决定）
    pub orbit_last: (f32, f32),
    /// M8·D3：拾取按下态（orbit 关闭态）——记录视口内按下的屏幕点，
    /// 抬起时若仍在视口内则射线拾取实体并派发 `@click`（value=命中实体名）。
    pub pick_press: Option<(f32, f32)>,
    /// M8·F2：z-order 层级。`false`（默认=above）3D 合成于 2D 之上（既有行为）；
    /// `true`（below）时 3D 先于 2D blit 合成，并在 2D base 打透明洞使 3D 穿透，
    /// 重叠于其上的 2D 控件正常遮盖 3D。
    pub z_below: bool,
    /// M8·G2：可选 MSAA 采样数（1=关闭，4=4x）。默认 1 保持既有页面逐位零回归；
    /// 渲染层在设备/格式不支持 4x 时自动降级为 1（见 `GpuContext::effective_samples`）。
    pub msaa: u32,
}

#[cfg(feature = "3d")]
impl Scene3D {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        static NEXT_VIEWPORT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        Self {
            x,
            y,
            width,
            height,
            visible: true,
            id: String::new(),
            viewport_id: NEXT_VIEWPORT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            entities: vec![EntityDesc::default()],
            lights: Vec::new(),
            ambient_intensity: 0.3,
            camera_fov: 45.0,
            camera_distance: 4.0,
            camera_position: [0.0, 1.0, 4.0],
            camera_target: [0.0, 0.0, 0.0],
            camera_near: 0.1,
            camera_far: 100.0,
            auto_rotate: true,
            rotation_speed: 0.02,
            rotation_axis: [0.0, 1.0, 0.0],
            // 与旧版离屏清屏色 (0.1,0.1,0.15) 视觉一致（≈26,26,38 sRGB）
            background: [26, 26, 38, 255],
            // M8·C4：缺省即一套天蓝渐变（仅 env-intensity>0 时生效；也可三色全自配）
            env_top: [110, 168, 220],
            env_horizon: [200, 203, 216],
            env_ground: [74, 66, 58],
            env_intensity: 0.0,
            shadow: false,
            orbit_enabled: false,
            orbit_yaw: 0.0,
            orbit_pitch: 0.0,
            orbit_distance: 4.0,
            orbit_dragging: false,
            orbit_last: (0.0, 0.0),
            pick_press: None,
            z_below: false,
            msaa: 1,
        }
    }

    /// 添加 `<Entity3D>` 子实体；首次添加且隐式实体未被顶层属性定制过时移除它。
    pub fn add_entity(&mut self, e: EntityDesc) {
        if self.entities.len() == 1 && self.entities[0] == EntityDesc::default() {
            // 尚未被顶层属性定制过 → 丢弃隐式实体
            self.entities.clear();
        }
        self.entities.push(e);
    }

    pub fn add_light(&mut self, l: LightDesc) {
        self.lights.push(l);
    }

    // ============ M8·F4 命令式实体增删 ============

    /// 当前实体数量（包含隐式默认实体）。顶层无 `<Entity3D>` 时至少为 1。
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// 按名字查找实体下标（首个命中）；空串或不命中返回 None。
    pub fn find_by_name(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        self.entities.iter().position(|e| e.name == name)
    }

    /// 按下标移除实体，返回被移除的 EntityDesc；下标越界返回 None（无副作用）。
    /// 注意：允许将 entities 清空至 0（下一帧 present 无实体可绘，合法）。
    pub fn remove_entity(&mut self, index: usize) -> Option<EntityDesc> {
        if index >= self.entities.len() {
            return None;
        }
        Some(self.entities.remove(index))
    }

    /// 按名字移除首个命中实体；命中返回 true 并删除，否则不动。名字空串不命中（避免多未命名项意外删除）。
    pub fn remove_by_name(&mut self, name: &str) -> bool {
        if let Some(i) = self.find_by_name(name) {
            self.entities.remove(i);
            true
        } else {
            false
        }
    }

    /// 清空全部实体（含隐式默认）；无实体后下帧 3D 区域仅背景清屏。
    pub fn clear_entities(&mut self) {
        self.entities.clear();
    }

    /// 命令式按名定位单实体并写属性（M8·F4）：与 DSL `<Entity3D>` 子标签同一 set_attr 入口，
    /// 保证属性名称/形式与静态声明一致。命中返回 true，否则 false（不隐式新建）。
    pub fn set_entity_attr_by_name(&mut self, name: &str, key: &str, value: &str) -> bool {
        if let Some(i) = self.find_by_name(name) {
            self.entities[i].set_attr(key, value);
            true
        } else {
            false
        }
    }

    /// 命令式按下标定位单实体并写属性；下标越界返回 false。用于拾取命中后回退下标定位。
    pub fn set_entity_attr_by_index(&mut self, index: usize, key: &str, value: &str) -> bool {
        if let Some(e) = self.entities.get_mut(index) {
            e.set_attr(key, value);
            true
        } else {
            false
        }
    }

    /// M8·E1：实体变换动画写入入口。
    /// - `entity`：目标实体名（None / 空串 回退为隐式实体 index 0）；
    /// - `prop`：必须是 `AnimatableProperty::is_entity3d()` 的五个变体之一，否则返回 false；
    /// - `value`：当前帧插值（世界坐标单位 / 缩放因子 / 欧拉角度）。
    /// 命中且写入成功返回 true；实体名不存在或实体列表为空返回 false，无任何副作用。
    pub fn apply_entity3d_transform(
        &mut self,
        entity: Option<&str>,
        prop: crate::component::widget::property_animation::AnimatableProperty,
        value: f32,
    ) -> bool {
        use crate::component::widget::property_animation::AnimatableProperty as AP;
        if !prop.is_entity3d() {
            return false;
        }
        // 名字为空时回退 index 0（隐式单实体页面直接可用）；否则按名定位。
        let idx: usize = match entity {
            None => 0,
            Some("") => 0,
            Some(name) => match self.find_by_name(name) {
                Some(i) => i,
                None => return false,
            },
        };
        let e = match self.entities.get_mut(idx) {
            Some(e) => e,
            None => return false,
        };
        match prop {
            AP::PositionX => e.position[0] = value,
            AP::PositionY => e.position[1] = value,
            AP::PositionZ => e.position[2] = value,
            AP::Scale => e.scale = value,
            AP::Rotate => e.rotation_offset = value,
            _ => return false,
        }
        true
    }

    /// 推进动画（auto-rotate tick 调用）。
    pub fn tick(&mut self) {
        if self.auto_rotate {
            for e in &mut self.entities {
                e.advance(self.rotation_speed, &self.rotation_axis);
            }
        }
    }

    /// 开启/关闭轨道交互。开启瞬间用当前 camera_position 反推初始球坐标姿态，
    /// 保证「先定机位、后开 orbit」的既有页面视角不跳变。
    pub fn set_orbit_enabled(&mut self, on: bool) {
        self.orbit_enabled = on;
        if on {
            self.orbit_sync_from_camera();
        }
    }

    /// 从 camera_position/camera_target 反推 orbit 球坐标（三轴同步）。
    fn orbit_sync_from_camera(&mut self) {
        let (yaw, pitch, dist) = orbit_angles_from(self.camera_position, self.camera_target);
        self.orbit_yaw = yaw;
        self.orbit_pitch = pitch;
        self.orbit_distance = dist;
    }

    /// 按下命中视口且 orbit 开启 → 进入拖拽态，返回是否消费本次按下。
    /// `x/y` 与组件当前 x/y 同一坐标系（顶层=屏幕、ScrollView 命中路径=内容空间）。
    pub fn begin_orbit_drag(&mut self, x: f32, y: f32) -> bool {
        if !self.orbit_enabled || self.width <= 0.0 || self.height <= 0.0 {
            return false;
        }
        if x < self.x || x > self.x + self.width || y < self.y || y > self.y + self.height {
            return false;
        }
        self.orbit_dragging = true;
        self.orbit_last = (x, y);
        true
    }

    /// 拖拽移动：按位移增量更新 yaw/pitch，返回姿态是否变化（变化则调用方标脏重绘）。
    /// 方向惯例「抓取场景随动」：右拖视角左移（yaw 减小）、下拖视角上移（pitch 增大）。
    pub fn orbit_drag(&mut self, x: f32, y: f32) -> bool {
        if !self.orbit_dragging {
            return false;
        }
        let dx = x - self.orbit_last.0;
        let dy = y - self.orbit_last.1;
        if dx == 0.0 && dy == 0.0 {
            return false;
        }
        self.orbit_last = (x, y);
        const SENS: f32 = 0.008;
        self.orbit_yaw -= dx * SENS;
        // 长期累积防精度漂移：wrap 到 ±TAU 即可（sin/cos 周期性不变）
        if self.orbit_yaw > std::f32::consts::TAU {
            self.orbit_yaw -= std::f32::consts::TAU;
        } else if self.orbit_yaw < -std::f32::consts::TAU {
            self.orbit_yaw += std::f32::consts::TAU;
        }
        self.orbit_pitch = (self.orbit_pitch + dy * SENS).clamp(-ORBIT_PITCH_LIMIT, ORBIT_PITCH_LIMIT);
        true
    }

    /// 滚轮缩放：`up_delta` 正值=向上滚=拉近。指数映射保证缩放速率与距离成正比。
    pub fn orbit_zoom(&mut self, up_delta: f32) -> bool {
        if !self.orbit_enabled || up_delta == 0.0 {
            return false;
        }
        self.orbit_distance =
            (self.orbit_distance * (-up_delta * 0.0015).exp()).clamp(0.5, 50.0);
        true
    }

    /// 结束拖拽（鼠标抬起）。
    pub fn end_orbit_drag(&mut self) {
        self.orbit_dragging = false;
    }

    /// 顶层属性统一入口（作用于隐式单实体/场景级参数），供 set_attr 与 DSL 工厂复用。
    pub fn apply_attr(&mut self, attr_name: &str, value: &str) {
        // 场景级属性
        match attr_name {
            "camera-fov" | "camera_fov" => {
                if let Ok(v) = value.parse::<f32>() { self.camera_fov = v; }
            }
            "camera-distance" | "camera_distance" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.camera_distance = v;
                    self.camera_position[2] = v;
                    if self.orbit_enabled {
                        self.orbit_sync_from_camera();
                    }
                }
            }
            "camera-position" | "camera_position" => {
                if let Some(p) = parse_tri(value) {
                    self.camera_position = p;
                    if self.orbit_enabled {
                        self.orbit_sync_from_camera();
                    }
                }
            }
            "camera-target" | "camera_target" => {
                if let Some(t) = parse_tri(value) {
                    self.camera_target = t;
                    // orbit 中心即注视点：目标移动后视角保持相对机位
                    if self.orbit_enabled {
                        self.orbit_sync_from_camera();
                    }
                }
            }
            "orbit" | "orbit-control" | "orbit-enabled" => {
                self.set_orbit_enabled(value == "true" || value == "1");
            }
            "camera-near" | "camera_near" => {
                if let Ok(v) = value.parse::<f32>() { self.camera_near = v; }
            }
            "camera-far" | "camera_far" => {
                if let Ok(v) = value.parse::<f32>() { self.camera_far = v; }
            }
            "auto-rotate" | "auto_rotate" => {
                self.auto_rotate = value == "true" || value == "1";
            }
            "rotation-speed" | "rotation_speed" => {
                if let Ok(v) = value.parse::<f32>() { self.rotation_speed = v; }
            }
            "rotation-axis" | "rotation_axis" => {
                if let Some(a) = parse_tri(value) { self.rotation_axis = a; }
            }
            "background" | "background-color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.background = [c.red, c.green, c.blue, c.alpha];
                }
            }
            "ambient-intensity" | "ambient_intensity" => {
                if let Ok(v) = value.parse::<f32>() { self.ambient_intensity = v; }
            }
            // M8·C4：渐变天空 IBL（三色 + 强度；强度 0=关闭，默认值零回归）
            "env-top" | "env_top" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.env_top = [c.red, c.green, c.blue];
                }
            }
            "env-horizon" | "env_horizon" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.env_horizon = [c.red, c.green, c.blue];
                }
            }
            "env-ground" | "env_ground" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.env_ground = [c.red, c.green, c.blue];
                }
            }
            "env-intensity" | "env_intensity" => {
                if let Ok(v) = value.parse::<f32>() { self.env_intensity = v.max(0.0); }
            }
            // M8·C3：方向光阴影映射（默认 false=关闭，零回归）
            "shadow" | "shadow-enabled" | "shadow_enabled" => {
                self.shadow = value == "true" || value == "1";
            }
            // M8·F2：z-order 层级（默认 above=零回归；below/under/back 使 3D 合成于 2D 之下）
            "z-order" | "zorder" | "z-index" | "z_index" => {
                self.z_below = matches!(value, "below" | "under" | "back" | "bottom");
            }
            // M8·G2：可选 MSAA（1=关闭，4=4x）。其余数值向最近的合法档归一：
            // >1 一律取 4（渲染层再按设备能力降级），避免非法采样数进入管线。
            "msaa" | "msaa-samples" | "samples" | "sample-count" | "sample_count" => {
                let on = matches!(value, "true" | "on" | "yes");
                let off = matches!(value, "false" | "off" | "no");
                self.msaa = if off {
                    1
                } else if on {
                    4
                } else {
                    match value.parse::<u32>() {
                        Ok(v) if v > 1 => 4,
                        Ok(_) => 1,
                        Err(_) => self.msaa,
                    }
                };
            }
            "light-direction" | "light_direction" => {
                if let Some(d) = parse_tri(value) {
                    if self.lights.is_empty() {
                        self.lights.push(LightDesc::default());
                    }
                    self.lights[0].vector = d;
                }
            }
            "light-intensity" | "light_intensity" => {
                if let Ok(v) = value.parse::<f32>() {
                    if self.lights.is_empty() {
                        self.lights.push(LightDesc::default());
                    }
                    self.lights[0].intensity = v;
                }
            }
            "visible" => {
                self.visible = value != "false" && value != "0";
            }
            // M8·F4：DSL 字符串 id 不落入“实体广播”，避免与 with_scene3d_by_id 同名字段冲突。
            "id" => self.id = value.to_string(),
            // 实体级属性 → 作用于全部顶层实体（无 <Entity3D> 时即唯一隐式实体；
            // 有子标签时顶层颜色等语义上广播给所有实体，便于统一换肤）
            _ => {
                for e in &mut self.entities {
                    e.set_attr(attr_name, value);
                }
            }
        }
    }

    /// 当前帧相机（orbit 开启走球坐标、否则用 camera_position）——collect 与拾取共用（D3）。
    fn current_camera(&self) -> Camera {
        let aspect = if self.height > 0.0 { self.width / self.height } else { 1.0 };
        let camera_position = if self.orbit_enabled {
            orbit_camera_pose(self.orbit_yaw, self.orbit_pitch, self.orbit_distance, self.camera_target)
        } else {
            self.camera_position
        };
        Camera {
            position: glam::Vec3::from_array(camera_position),
            target: glam::Vec3::from_array(self.camera_target),
            up: glam::Vec3::Y,
            fov_deg: self.camera_fov,
            near: self.camera_near,
            far: self.camera_far,
            aspect,
        }
    }

    /// 实体世界变换：T(position) * R(axis, offset°+angle) * S(scale)——collect 与拾取共用。
    fn entity_transform(&self, e: &EntityDesc) -> glam::Mat4 {
        let axis = glam::Vec3::from_array(self.rotation_axis);
        let axis = if axis.length_squared() > 1e-8 { axis.normalize() } else { glam::Vec3::Y };
        let total = e.rotation_offset.to_radians() + e.angle;
        glam::Mat4::from_translation(glam::Vec3::from_array(e.position))
            * glam::Mat4::from_axis_angle(axis, total)
            * glam::Mat4::from_scale(glam::Vec3::splat(e.scale))
    }

    /// M8·D3：屏幕点 `(sx, sy)`（与 self.x/self.y 同坐标系）射线拾取，返回命中实体下标
    /// （`self.entities` 顺序，未命中 None）。纯 CPU，供单测与事件链共用。
    pub fn pick_at(&self, sx: f32, sy: f32) -> Option<usize> {
        let camera = self.current_camera();
        let entities: Vec<Entity3DData> = self
            .entities
            .iter()
            .map(|e| Entity3DData {
                name: e.name.clone(),
                mesh_type: e.mesh_type.clone(),
                mesh_id: 0,
                mesh_key: if e.mesh_type == "gltf" && !e.model_path.is_empty() {
                    Some(e.model_path.clone())
                } else {
                    None
                },
                texture_path: None,
                normal_texture_path: None,
                mr_texture_path: None,
                material: PbrMaterial::default(),
                model_matrix: self.entity_transform(e),
            })
            .collect();
        crate::render3d::pick::pick_entity(
            &camera,
            [self.x, self.y, self.width, self.height],
            sx,
            sy,
            &entities,
        )
    }

    /// 命中实体名（未命名回退为下标字符串）；作为 `@click` 事件 value。
    pub fn pick_entity_name(&self, sx: f32, sy: f32) -> Option<String> {
        let idx = self.pick_at(sx, sy)?;
        Some(match self.entities.get(idx).map(|e| e.name.as_str()) {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => idx.to_string(),
        })
    }

    /// orbit 关闭态记录拾取按下：命中视口矩形则存坐标并返回 true，否则清空返回 false。
    pub fn note_pick_press(&mut self, x: f32, y: f32) -> bool {
        if self.width <= 0.0
            || self.height <= 0.0
            || x < self.x
            || x > self.x + self.width
            || y < self.y
            || y > self.y + self.height
        {
            self.pick_press = None;
            return false;
        }
        self.pick_press = Some((x, y));
        true
    }

    /// 把本帧场景数据注册到全局收集器（present 侧 drain 后渲染合成）。
    /// `clip` 为渲染器当前有效裁剪窗（屏幕逻辑坐标，F1）：合成 quad 按此 scissor，
    /// 使 Scene3D 部分滚出 ScrollView 视口时不覆盖表头/窗外区域；None 退化为 rect 本身。
    #[cfg(feature = "3d")]
    fn collect_viewport(&self, clip: Option<[f32; 4]>, window_id: u64) {
        let camera = self.current_camera();

        // 光源：无 <Light> 子标签时按默认方向光（顶层 light-* 属性已写进 lights[0] 或仍为空）
        let lights: Vec<Light> = if self.lights.is_empty() {
            vec![Light::default()]
        } else {
            self.lights
                .iter()
                .map(|ld| Light {
                    direction: glam::Vec3::from_array(ld.vector),
                    color: srgb_to_linear(ld.color),
                    intensity: ld.intensity,
                    kind: if ld.kind == "point" { LightKind::Point } else { LightKind::Directional },
                    range: ld.range,
                })
                .collect()
        };

        let bg_linear = srgb_to_linear([self.background[0], self.background[1], self.background[2]]);

        let entities: Vec<Entity3DData> = self
            .entities
            .iter()
            .map(|e| {
                let base_linear = srgb_to_linear([e.color[0], e.color[1], e.color[2]]);
                let material = PbrMaterial {
                    base_color: [base_linear[0], base_linear[1], base_linear[2], e.color[3] as f32 / 255.0],
                    metallic: e.metallic,
                    roughness: e.roughness,
                    emissive: srgb_to_linear(e.emissive),
                    unlit: if e.unlit { 1.0 } else { 0.0 },
                    uv_tiling: e.uv_tiling,
                    uv_offset: e.uv_offset,
                    _pad: [0.0; 3],
                };
                let transform = self.entity_transform(e);
                Entity3DData {
                    name: e.name.clone(),
                    mesh_type: e.mesh_type.clone(),
                    mesh_id: 0, // 由渲染层按 mesh_type/mesh_key 惰性解析
                    mesh_key: if e.mesh_type == "gltf" && !e.model_path.is_empty() {
                        Some(e.model_path.clone())
                    } else {
                        None
                    },
                    texture_path: if e.texture.is_empty() { None } else { Some(e.texture.clone()) },
                    normal_texture_path: if e.normal_texture.is_empty() { None } else { Some(e.normal_texture.clone()) },
                    mr_texture_path: if e.mr_texture.is_empty() { None } else { Some(e.mr_texture.clone()) },
                    material,
                    model_matrix: transform,
                }
            })
            .collect();

        let entry = Viewport3DEntry {
            id: self.viewport_id,
            rect: [self.x, self.y, self.width, self.height],
            clip: clip.unwrap_or([self.x, self.y, self.width, self.height]),
            hidden: false,
            camera,
            lights,
            ambient: [self.ambient_intensity; 3],
            entities,
            background: [bg_linear[0], bg_linear[1], bg_linear[2], self.background[3] as f32 / 255.0],
            env: EnvSky {
                top: srgb_to_linear(self.env_top),
                horizon: srgb_to_linear(self.env_horizon),
                ground: srgb_to_linear(self.env_ground),
                intensity: self.env_intensity,
            },
            shadow_enabled: self.shadow,
            z_below: self.z_below,
            msaa: self.msaa,
        };
        if let Ok(mut collector) = VIEWPORT_COLLECTOR.lock() {
            collector.push((window_id, entry));
        }
    }

    /// F1：Scene3D 完全滚出宿主视口时由 ScrollView 调用，注册一个 hidden 零尺寸视口：
    /// 本帧收集器非空→缓存整组刷新，旧姿态不会残留合成（否则滚出后 3D quad 悬窗）。
    #[cfg(feature = "3d")]
    pub fn collect_hidden_viewport(&self, window_id: u64) {
        let entry = Viewport3DEntry {
            id: self.viewport_id,
            rect: [self.x, self.y, 0.0, 0.0],
            clip: [self.x, self.y, 0.0, 0.0],
            hidden: true,
            camera: Camera::default(),
            lights: Vec::new(),
            ambient: [0.0; 3],
            entities: Vec::new(),
            background: [0.0; 4],
            env: EnvSky::default(),
            shadow_enabled: false,
            z_below: false,
            msaa: 1,
        };
        if let Ok(mut collector) = VIEWPORT_COLLECTOR.lock() {
            collector.push((window_id, entry));
        }
    }
}

#[cfg(feature = "3d")]
impl Widget for Scene3D {
    fn dsl_id(&self) -> &str { &self.id }
    fn set_dsl_id(&mut self, id: &str) { self.id = id.to_string(); }
    fn render(&self, render: &mut dyn Render) {
        if !self.visible {
            return;
        }

        // 2D 层画背景占位色（与离屏背景一致，3D 缺失帧不闪烁、透明背景时铺底层色）。
        // M8·F2：z-order=below 时不铺不透明占位，改在 base 打透明洞（预乘 alpha=0），
        // 使先于 2D blit 合成的 3D quad 从洞中穿透显示（present 侧 blit 走预乘混合）。
        if self.z_below {
            render.punch_transparent(
                self.x as i32,
                self.y as i32,
                self.width.max(0.0) as u32,
                self.height.max(0.0) as u32,
            );
        } else {
            let bg_color = Color::rgba(
                self.background[0],
                self.background[1],
                self.background[2],
                self.background[3],
            );
            let bg_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
            let rect = Rectangle::new(
                self.x as i32,
                self.y as i32,
                self.width as i32,
                self.height as i32,
            );
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, bg_attr)));
        }

        // 注册 3D 视口；F1：附带渲染器当前裁剪窗（ScrollView 内容区/窗口交集），
        // 供 present 侧合成 scissor。条带重绘路径由 ScrollView 临时换为内容区全裁剪
        // （见 render_template_content 的 Scene3D 特殊分支），此处拿到的是完整可见窗。
        let clip = render
            .current_clip()
            .map(|(cx, cy, cw, ch)| [cx, cy, cw, ch]);
        // M8·F5：以渲染器自带的 window_id 为本视口打标，present 侧同 id drain（采集/合成同源）。
        self.collect_viewport(clip, render.window_id());
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        use crate::component::widget::widget_trait::widget_common_attr;
        if matches!(attr_name, "x" | "y" | "width" | "height" | "left" | "top" | "right" | "bottom" | "margin" | "padding") {
            widget_common_attr(self, attr_name, value);
            return;
        }
        self.apply_attr(attr_name, value);
    }
}

// ============ 单测 ============

#[cfg(all(test, feature = "3d"))]
mod orbit_tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn pose_approx(p: [f32; 3], q: [f32; 3]) -> bool {
        p.iter().zip(q.iter()).all(|(a, b)| (a - b).abs() < 1e-3)
    }

    #[test]
    fn orbit_pose_matches_legacy_camera_convention() {
        // yaw=0/pitch=0 → 目标正前方 +Z（与旧默认相机 (0,0,4)  look_at 原点一致）
        let p = orbit_camera_pose(0.0, 0.0, 4.0, [0.0, 0.0, 0.0]);
        assert!(pose_approx(p, [0.0, 0.0, 4.0]));
        // 仰视 30°：相机升高、水平距离按 cos 收缩
        let p = orbit_camera_pose(0.0, 30f32.to_radians(), 4.0, [1.0, 2.0, 3.0]);
        assert!(approx(p[1], 2.0 + 4.0 * 0.5));
        assert!(approx(p[2], 3.0 + 4.0 * (30f32.to_radians().cos())));
    }

    #[test]
    fn orbit_angles_roundtrip() {
        // 反推↔正推互逆（包含带目标偏移的机位）
        let target = [1.0, -2.0, 0.5];
        let pos = [3.0, 2.5, -4.0];
        let (yaw, pitch, dist) = orbit_angles_from(pos, target);
        let back = orbit_camera_pose(yaw, pitch, dist, target);
        assert!(pose_approx(back, pos));
    }

    #[test]
    fn set_orbit_enabled_seeds_from_camera() {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.camera_position = [0.0, 1.0, 4.0];
        s.camera_target = [0.0, 0.0, 0.0];
        s.apply_attr("orbit", "true");
        assert!(s.orbit_enabled);
        assert!(approx(s.orbit_distance, (1.0f32 + 16.0).sqrt()));
        assert!(approx(s.orbit_yaw, 0.0));
        assert!(approx(s.orbit_pitch, (1.0 / s.orbit_distance).asin()));
        // 再改机位→三轴同步重算（不跳回默认）：camera-distance 只推 position.z=6，
        // y 分量 1 保留，反推距离为斜边 √(6²+1²)
        s.apply_attr("camera-distance", "6");
        assert!(approx(s.orbit_distance, (37.0f32).sqrt()));
    }

    #[test]
    fn orbit_drag_requires_hit_and_updates_incrementally() {
        let mut s = Scene3D::new(10.0, 20.0, 400.0, 300.0);
        // 未开启 orbit：按下不消费
        assert!(!s.begin_orbit_drag(100.0, 100.0));
        s.set_orbit_enabled(true);
        // 视口外不消费
        assert!(!s.begin_orbit_drag(2.0, 2.0));
        assert!(s.begin_orbit_drag(100.0, 100.0));
        assert!(s.orbit_dragging);
        let yaw0 = s.orbit_yaw;
        let pitch0 = s.orbit_pitch;
        // 右拖 → yaw 减小；下拖 → pitch 增大
        assert!(s.orbit_drag(150.0, 130.0));
        assert!(s.orbit_yaw < yaw0);
        assert!(s.orbit_pitch > pitch0);
        // 零位移不变化
        assert!(!s.orbit_drag(150.0, 130.0));
        s.end_orbit_drag();
        assert!(!s.orbit_dragging);
        assert!(!s.orbit_drag(999.0, 999.0));
    }

    #[test]
    fn orbit_pitch_clamped_and_zoom_clamped() {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.set_orbit_enabled(true);
        s.begin_orbit_drag(50.0, 50.0);
        // 连续下拖超限 → pitch 钉在 85°
        for i in 0..200 {
            s.orbit_drag(50.0, 50.0 + (i as f32) * 100.0);
        }
        assert!((s.orbit_pitch - ORBIT_PITCH_LIMIT).abs() < 1e-6);
        // 缩放：上滚拉近、下滚推远，且钳制在 [0.5, 50]
        let d0 = s.orbit_distance;
        s.orbit_zoom(30.0);
        assert!(s.orbit_distance < d0);
        for _ in 0..40 {
            s.orbit_zoom(120.0);
        }
        assert!(approx(s.orbit_distance, 0.5));
        for _ in 0..80 {
            s.orbit_zoom(-120.0);
        }
        assert!(approx(s.orbit_distance, 50.0));
    }
}

// ============ M8·D3 拾取单测（纯 CPU，无需 GPU） ============

#[cfg(all(test, feature = "3d"))]
mod pick_tests {
    use super::*;

    /// 拾取用场景：400×400 视口、相机 (0,0,5) 看原点（aspect=1、fov=45°）、
    /// 关自转与 orbit，实体变换退化为纯平移，拾取结果可解析预测。
    fn pick_scene() -> Scene3D {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 400.0);
        s.camera_position = [0.0, 0.0, 5.0];
        s.camera_target = [0.0, 0.0, 0.0];
        s.auto_rotate = false;
        s.entities.clear();
        s
    }

    fn ent(name: &str, mesh: &str, pos: [f32; 3]) -> EntityDesc {
        let mut e = EntityDesc::default();
        e.name = name.to_string();
        e.mesh_type = mesh.to_string();
        e.position = pos;
        e.auto_rotate = false;
        e
    }

    #[test]
    fn pick_hit_returns_name() {
        let mut s = pick_scene();
        s.entities.push(ent("ball", "sphere", [0.0, 0.0, 0.0]));
        // 中心像素射线沿 -Z 穿过原点球体 → 命中下标 0、名字 ball
        assert_eq!(s.pick_at(200.0, 200.0), Some(0));
        assert_eq!(s.pick_entity_name(200.0, 200.0).as_deref(), Some("ball"));
        // 角落像素：NDC≈±1 → 世界偏移 ≈±2.06（5·tan22.5°），半径 1 球体必偏出
        assert_eq!(s.pick_at(1.0, 1.0), None);
        assert_eq!(s.pick_entity_name(1.0, 1.0), None);
    }

    #[test]
    fn pick_returns_nearest_entity_on_overlap() {
        let mut s = pick_scene();
        // 远端 cube（下标 0，z=-2）与近端 sphere（下标 1，z=+2）在中心重叠 → 取近的 1
        s.entities.push(ent("far", "cube", [0.0, 0.0, -2.0]));
        s.entities.push(ent("near", "sphere", [0.0, 0.0, 2.0]));
        assert_eq!(s.pick_at(200.0, 200.0), Some(1));
        assert_eq!(s.pick_entity_name(200.0, 200.0).as_deref(), Some("near"));
    }

    #[test]
    fn unnamed_entity_falls_back_to_index() {
        let mut s = pick_scene();
        s.entities.push(ent("", "cube", [0.0, 0.0, 0.0]));
        assert_eq!(s.pick_at(200.0, 200.0), Some(0));
        // 未命名 → @click value 回退下标字符串
        assert_eq!(s.pick_entity_name(200.0, 200.0).as_deref(), Some("0"));
    }

    #[test]
    fn note_pick_press_validates_viewport_rect() {
        let mut s = Scene3D::new(10.0, 20.0, 400.0, 300.0);
        // 视口内按下 → 记录坐标；视口外 → 清空并返回 false
        assert!(s.note_pick_press(100.0, 100.0));
        assert_eq!(s.pick_press, Some((100.0, 100.0)));
        assert!(!s.note_pick_press(5.0, 15.0));
        assert_eq!(s.pick_press, None);
        // 边缘外沿（右/下越界）同样拒绝
        assert!(!s.note_pick_press(410.1, 100.0));
        assert!(!s.note_pick_press(100.0, 320.1));
        assert_eq!(s.pick_press, None);
    }
}

// ============ M8·F4 命令式 API + 属性广播单测 ============

#[cfg(all(test, feature = "3d"))]
mod cmd_tests {
    use super::*;

    fn ent(name: &str, mesh: &str, pos: [f32; 3]) -> EntityDesc {
        let mut e = EntityDesc::default();
        e.name = name.to_string();
        e.mesh_type = mesh.to_string();
        e.position = pos;
        e.auto_rotate = false;
        e
    }

    /// 多实体场景：移除隐式默认后推入三个命名实体，广播/定位类测试都基于它。
    fn multi() -> Scene3D {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.entities.clear();
        s.entities.push(ent("red", "cube", [-2.0, 0.0, 0.0]));
        s.entities.push(ent("blue", "sphere", [0.0, 0.0, 0.0]));
        s.entities.push(ent("green", "torus", [2.0, 0.0, 0.0]));
        s
    }

    #[test]
    fn top_level_attr_broadcasts_to_all_entities() {
        // 验证 “绑定推送→广播” 行为：绑定链最终经 set_widget_attr 到达 apply_attr，
        // 实体级属性（color/metallic）语义上广播到全部实体（与 DSL 顶层同义）。
        let mut s = multi();
        s.apply_attr("color", "#FF0000");
        assert_eq!(s.entities[0].color, [255, 0, 0, 255]);
        assert_eq!(s.entities[1].color, [255, 0, 0, 255]);
        assert_eq!(s.entities[2].color, [255, 0, 0, 255]);
        s.apply_attr("metallic", "0.9");
        for e in &s.entities {
            assert!((e.metallic - 0.9).abs() < 1e-6);
        }
    }

    #[test]
    fn scene_level_attr_does_not_touch_entities() {
        // 场景级属性（camera-fov / shadow / env-intensity）仅改自身、不应“误广播”到实体。
        let mut s = multi();
        let before = s.entities.clone();
        s.apply_attr("camera-fov", "60");
        s.apply_attr("shadow", "true");
        s.apply_attr("env-intensity", "1.5");
        assert!((s.camera_fov - 60.0).abs() < 1e-6);
        assert!(s.shadow);
        assert!((s.env_intensity - 1.5).abs() < 1e-6);
        assert_eq!(s.entities, before, "场景级属性不应改变任何实体字段");
    }

    #[test]
    fn apply_attr_id_writes_scene_id() {
        // M8·F4：Scene3D.id 与 DSL `id` 同名字段，不落入实体广播。
        let mut s = multi();
        let before = s.entities.clone();
        s.apply_attr("id", "scene_a");
        assert_eq!(s.id, "scene_a");
        assert_eq!(s.entities, before, "id 不应误广播为实体的 name");
    }

    #[test]
    fn add_entity_replaces_implicit_default() {
        // 初始隐式单实体（未定制）→ add_entity 后它被自动丢弃。
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        assert_eq!(s.entities.len(), 1);
        s.add_entity(ent("ball", "sphere", [0.0, 0.0, 0.0]));
        assert_eq!(s.entities.len(), 1, "隐式默认应被新实体顶替");
        assert_eq!(s.entities[0].name, "ball");
    }

    #[test]
    fn remove_by_name_hit_and_miss() {
        let mut s = multi();
        assert!(s.remove_by_name("blue"));
        assert_eq!(s.entity_count(), 2);
        assert_eq!(s.find_by_name("blue"), None);
        assert!(!s.remove_by_name("blue"), "重复删除不命中");
        // 空串不命中，避免多未命名项意外删除
        assert!(!s.remove_by_name(""));
        // 未命名项 find_by_name("") 也永远 None
        s.entities.push(ent("", "cube", [9.0, 0.0, 0.0]));
        assert_eq!(s.find_by_name(""), None);
    }

    #[test]
    fn remove_entity_by_index_bounds() {
        let mut s = multi();
        let removed = s.remove_entity(1).expect("下标 1 存在");
        assert_eq!(removed.name, "blue");
        assert_eq!(s.entity_count(), 2);
        assert!(s.remove_entity(99).is_none(), "越界返回 None 无副作用");
        assert_eq!(s.entity_count(), 2);
    }

    #[test]
    fn clear_entities_leaves_empty() {
        let mut s = multi();
        s.clear_entities();
        assert_eq!(s.entity_count(), 0);
        // 幂等：重复 clear 不 panic
        s.clear_entities();
        assert_eq!(s.entity_count(), 0);
    }

    #[test]
    fn find_by_name_returns_position() {
        let s = multi();
        assert_eq!(s.find_by_name("red"), Some(0));
        assert_eq!(s.find_by_name("blue"), Some(1));
        assert_eq!(s.find_by_name("green"), Some(2));
        assert_eq!(s.find_by_name("missing"), None);
    }

    #[test]
    fn set_entity_attr_by_name_targets_only_one() {
        // 命名单实体定向改属性，不误改其他。
        let mut s = multi();
        assert!(s.set_entity_attr_by_name("blue", "scale", "2.5"));
        assert!((s.entities[1].scale - 2.5).abs() < 1e-6);
        assert!((s.entities[0].scale - 1.0).abs() < 1e-6);
        assert!((s.entities[2].scale - 1.0).abs() < 1e-6);
        // 不命中的名字 → false不新建
        assert!(!s.set_entity_attr_by_name("missing", "scale", "9"));
    }

    #[test]
    fn set_entity_attr_by_index_bounds() {
        let mut s = multi();
        assert!(s.set_entity_attr_by_index(0, "color", "#00FF00"));
        assert_eq!(s.entities[0].color, [0, 255, 0, 255]);
        assert!(!s.set_entity_attr_by_index(99, "color", "#0000FF"));
    }
}

/// M8·E1：实体变换动画写入入口（apply_entity3d_transform）行为钉住。
#[cfg(all(test, feature = "3d"))]
mod e1_transform_tests {
    use super::*;
    use crate::component::widget::property_animation::AnimatableProperty as AP;

    fn ent(name: &str, pos: [f32; 3]) -> EntityDesc {
        let mut e = EntityDesc::default();
        e.name = name.to_string();
        e.position = pos;
        e.auto_rotate = false;
        e
    }

    fn multi() -> Scene3D {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.entities.clear();
        s.entities.push(ent("red", [-2.0, 0.0, 0.0]));
        s.entities.push(ent("blue", [0.0, 0.0, 0.0]));
        s.entities.push(ent("green", [2.0, 0.0, 0.0]));
        s
    }

    #[test]
    fn position_axis_writes_only_target_axis() {
        let mut s = multi();
        assert!(s.apply_entity3d_transform(Some("blue"), AP::PositionY, 3.5));
        // 仅 Y 变，X/Z 保持
        assert_eq!(s.entities[1].position, [0.0, 3.5, 0.0]);
        // 不误改其它实体
        assert_eq!(s.entities[0].position, [-2.0, 0.0, 0.0]);
        assert_eq!(s.entities[2].position, [2.0, 0.0, 0.0]);

        assert!(s.apply_entity3d_transform(Some("red"), AP::PositionX, -9.0));
        assert_eq!(s.entities[0].position, [-9.0, 0.0, 0.0]);

        assert!(s.apply_entity3d_transform(Some("green"), AP::PositionZ, 1.25));
        assert_eq!(s.entities[2].position, [2.0, 0.0, 1.25]);
    }

    #[test]
    fn scale_and_rotate_write_corresponding_fields() {
        let mut s = multi();
        assert!(s.apply_entity3d_transform(Some("blue"), AP::Scale, 2.5));
        assert!((s.entities[1].scale - 2.5).abs() < 1e-6);
        assert!((s.entities[0].scale - 1.0).abs() < 1e-6, "不误改其它实体 scale");

        assert!(s.apply_entity3d_transform(Some("blue"), AP::Rotate, 45.0));
        assert!((s.entities[1].rotation_offset - 45.0).abs() < 1e-6);
        // Rotate 写 rotation_offset，不触碰 auto-rotate 累加的 angle
        assert!((s.entities[1].angle - 0.0).abs() < 1e-6);
    }

    #[test]
    fn empty_or_missing_entity_name_falls_back_or_noops() {
        // None / 空串 → index 0（隐式单实体页面直接可用）
        let mut s = multi();
        assert!(s.apply_entity3d_transform(None, AP::Scale, 3.0));
        assert!((s.entities[0].scale - 3.0).abs() < 1e-6);

        let mut s2 = multi();
        assert!(s2.apply_entity3d_transform(Some(""), AP::Scale, 4.0));
        assert!((s2.entities[0].scale - 4.0).abs() < 1e-6);

        // 名字不存在 → false，无任何副作用
        let before = s2.entities.clone();
        assert!(!s2.apply_entity3d_transform(Some("missing"), AP::Scale, 9.0));
        assert_eq!(s2.entities, before, "不命中时不写任何字段");
    }

    #[test]
    fn non_entity3d_property_returns_false() {
        // 传入 2D 属性 (X/Y/W/H/Opacity) 时拒绝，避免误路由。
        let mut s = multi();
        let before = s.entities.clone();
        assert!(!s.apply_entity3d_transform(Some("blue"), AP::X, 1.0));
        assert!(!s.apply_entity3d_transform(Some("blue"), AP::Y, 1.0));
        assert!(!s.apply_entity3d_transform(Some("blue"), AP::Width, 1.0));
        assert!(!s.apply_entity3d_transform(Some("blue"), AP::Height, 1.0));
        assert!(!s.apply_entity3d_transform(Some("blue"), AP::Opacity, 1.0));
        assert_eq!(s.entities, before);
    }

    #[test]
    fn empty_scene_has_no_target_no_panic() {
        // 完全无实体时（clear_entities 后）：命中名字/回退 index 0 都安全返回 false。
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.clear_entities();
        assert!(!s.apply_entity3d_transform(None, AP::Scale, 2.0));
        assert!(!s.apply_entity3d_transform(Some("red"), AP::PositionX, 2.0));
    }

    #[test]
    fn coexists_with_auto_rotate_field_isolation() {
        // Rotate 动画 + auto-rotate 同实体并存：animation 写 rotation_offset（固定欧拉初值），
        // auto-rotate 写 angle（自转累加），两者互不干扰，渲染侧将叠加。
        let mut s = multi();
        s.auto_rotate = true;
        s.rotation_speed = 0.01;
        s.entities[1].auto_rotate = true;
        s.entities[1].angle = 0.5;

        assert!(s.apply_entity3d_transform(Some("blue"), AP::Rotate, 30.0));
        assert!((s.entities[1].rotation_offset - 30.0).abs() < 1e-6);
        assert!((s.entities[1].angle - 0.5).abs() < 1e-6, "Rotate 不动 auto-rotate 累加的 angle");

        s.tick();
        assert!((s.entities[1].angle - 0.51).abs() < 1e-6, "auto-rotate tick 只动 angle");
        assert!((s.entities[1].rotation_offset - 30.0).abs() < 1e-6, "tick 不动 rotation_offset");
    }
}

/// M8·F2：z-order 属性解析与视口 `z_below` 采集行为钉住。
#[cfg(all(test, feature = "3d"))]
mod f2_zorder_tests {
    use super::*;
    use crate::render3d::collector::drain_3d_viewports_for;

    #[test]
    fn default_is_above() {
        let s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        assert!(!s.z_below, "默认 z-order=above，零回归");
    }

    #[test]
    fn z_order_attr_parses_below_and_aliases() {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.apply_attr("z-order", "below");
        assert!(s.z_below);
        s.apply_attr("z-order", "above");
        assert!(!s.z_below, "above 回到默认层级");
        s.apply_attr("zorder", "under");
        assert!(s.z_below, "别名 zorder/under 同样识别");
        s.apply_attr("z-index", "back");
        assert!(s.z_below);
        s.apply_attr("z-index", "bottom");
        assert!(s.z_below);
        // 未知值归 above
        s.apply_attr("z-order", "middle");
        assert!(!s.z_below);
    }

    #[test]
    fn collect_viewport_carries_z_below() {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.z_below = true;
        s.collect_viewport(None, 7);
        let drained = drain_3d_viewports_for(7);
        let vp = drained.iter().find(|v| v.id == s.viewport_id).expect("本实例视口应已入集");
        assert!(vp.z_below, "below 场景采集应置 z_below");

        let s2 = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s2.collect_viewport(None, 7);
        let drained2 = drain_3d_viewports_for(7);
        let vp2 = drained2.iter().find(|v| v.id == s2.viewport_id).expect("本实例视口应已入集");
        assert!(!vp2.z_below, "above（默认）采集 z_below=false");
    }
}

/// M8·G2：可选 MSAA 属性解析与视口透传——默认 1（零回归），显式 4 才启用；
/// 非法/未知值不改变当前档位。
#[cfg(all(test, feature = "3d"))]
mod g2_msaa_tests {
    use super::*;
    use crate::render3d::collector::drain_3d_viewports_for;

    #[test]
    fn default_is_off() {
        let s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        assert_eq!(s.msaa, 1, "默认 msaa=1，既有页面逐位零回归");
    }

    #[test]
    fn msaa_attr_parses_all_forms() {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.apply_attr("msaa", "4");
        assert_eq!(s.msaa, 4);
        s.apply_attr("msaa", "1");
        assert_eq!(s.msaa, 1);
        // 布尔形式
        s.apply_attr("samples", "true");
        assert_eq!(s.msaa, 4);
        s.apply_attr("sample-count", "false");
        assert_eq!(s.msaa, 1);
        // 别名 + 非 1/4 数值归一（>1 → 4，≤1 → 1）
        s.apply_attr("sample_count", "8");
        assert_eq!(s.msaa, 4, "非法高采样数归一为 4");
        s.apply_attr("msaa", "0");
        assert_eq!(s.msaa, 1, "0 归一为关闭");
        s.apply_attr("msaa", "2");
        assert_eq!(s.msaa, 4, "2 归一为 4x（渲染层再按能力降级）");
        // 无法解析时保持当前档位，不静默抖动
        s.apply_attr("msaa", "high");
        assert_eq!(s.msaa, 4, "无法解析的值不应改变档位");
    }

    #[test]
    fn msaa_is_scene_level_not_entity_broadcast() {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.apply_attr("msaa", "4");
        // 不得落入 `_ =>` 实体广播：实体材质/变换均不受影响
        assert_eq!(s.entities.len(), 1);
        assert_eq!(s.entities[0], EntityDesc::default());
    }

    #[test]
    fn collect_viewport_carries_msaa() {
        let mut s = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s.msaa = 4;
        s.collect_viewport(None, 11);
        let drained = drain_3d_viewports_for(11);
        let vp = drained.iter().find(|v| v.id == s.viewport_id).expect("本实例视口应已入集");
        assert_eq!(vp.msaa, 4, "场景 msaa 应透传到视口条目");

        let s2 = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        s2.collect_viewport(None, 11);
        let drained2 = drain_3d_viewports_for(11);
        let vp2 = drained2.iter().find(|v| v.id == s2.viewport_id).expect("本实例视口应已入集");
        assert_eq!(vp2.msaa, 1, "默认视口 msaa=1");
    }
}

/// M8·F5：多窗口健壮性——视口收集器按 window_id 分桶，各窗 present 只 drain 本窗条目，
/// 整树标志按窗独立，跨窗不互窃取。
#[cfg(all(test, feature = "3d"))]
mod f5_multiwindow_tests {
    use super::*;
    use crate::render3d::collector::{drain_3d_viewports_for, mark_full_tree_render, take_full_tree_render};

    #[test]
    fn drain_filters_by_window_id() {
        // 两个不同窗 id 各推一个视口（viewport_id 全局递增，a 先于 b 故 id 不同）。
        let a = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        a.collect_viewport(None, 101);
        let b = Scene3D::new(0.0, 0.0, 400.0, 300.0);
        b.collect_viewport(None, 202);

        // drain 窗 101 → 仅拿到 a 的视口，且不清走 202。
        let d101 = drain_3d_viewports_for(101);
        assert_eq!(d101.len(), 1, "只应 drain 到本窗一个视口");
        assert_eq!(d101[0].id, a.viewport_id, "应为窗 101 的 a 视口");

        // 再 drain 窗 202 → 拿到 b，证明 101 的 drain 未误清 202 条目。
        let d202 = drain_3d_viewports_for(202);
        assert_eq!(d202.len(), 1, "另一窗条目应保留至其自身 present");
        assert_eq!(d202[0].id, b.viewport_id);

        // 同 id 再 drain → 空（本窗已取完）。
        assert!(drain_3d_viewports_for(101).is_empty(), "本窗条目已抽空");
    }

    #[test]
    fn full_tree_flag_is_per_window() {
        mark_full_tree_render(10);
        mark_full_tree_render(20);
        // 窗 10 取位不影响窗 20（各自独立）。
        assert!(take_full_tree_render(10), "窗 10 已置整树位");
        assert!(!take_full_tree_render(10), "同窗二次取位应已清除");
        assert!(take_full_tree_render(20), "窗 20 独立于窗 10 仍持整树位");
        assert!(!take_full_tree_render(999), "未置位的窗返回 false");
    }
}
