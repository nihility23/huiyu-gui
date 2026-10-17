//! Scene3D 三维场景组件（仅 `3d` feature 开启时存在，`3d` 自动开启 `gpu`）。
//! - `3d` 开启：组件类型参与编译，`render()` 向全局收集器注册本帧视口，
//!   WgpuSurface.present() 消费后在 swapchain pass 之前渲染 3D 并合成；
//! - `3d` 关闭（含仅开 gpu）：组件类型编译期剔除，DSL 工厂不识别 `Scene3D`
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
use crate::render3d::types::{Camera, Entity3DData, Light, LightKind, PbrMaterial, Viewport3DEntry};

// ============ 全局 3D 视口收集器 ============

/// 全局 3D 视口收集器：Scene3D.render() 在 2D 光栅化阶段注册视口数据，
/// WgpuSurface.present() 在 upload_base 后 drain 并进行 3D 渲染。
#[cfg(feature = "3d")]
pub static VIEWPORT_COLLECTOR: std::sync::Mutex<Vec<Viewport3DEntry>> = std::sync::Mutex::new(Vec::new());

/// 取出本帧所有注册的 3D 视口并清空收集器。
#[cfg(feature = "3d")]
pub fn drain_3d_viewports() -> Vec<Viewport3DEntry> {
    VIEWPORT_COLLECTOR.lock().map(|mut v| std::mem::take(&mut *v)).unwrap_or_default()
}

/// 「本帧跑过整树渲染」标志：`render_tree_for_view_sync` / `render_with_layout` 等
/// 全量入口在递归绘制前置位，`WgpuSurface::present()` 消费后清零。
///
/// 用途：present 收集器为空时区分两种语义——
/// - 整树帧没推视口 ⇒ Scene3D 确实不在页面上（切页/整树重建），视口缓存必须清空；
/// - 增量帧没推视口 ⇒ 只是 Scene3D 本帧不脏（如 hover 其它控件），必须沿用上一帧
///   缓存继续合成，否则 3D 区域闪回 2D 占位底色（hover 闪烁的根因）。
///
/// 此前用「damage=None（全量提交）」近似整树帧，但 hover 大脏区（>60% 面积）等
/// 增量帧同样产生 damage=None，近似不成立。
pub fn mark_full_tree_render() {
    FULL_TREE_RENDERED.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn take_full_tree_render() -> bool {
    FULL_TREE_RENDERED.swap(false, std::sync::atomic::Ordering::Relaxed)
}

static FULL_TREE_RENDERED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

// ============ 【临时取证-3D闪烁】present 调用来源标签，定位后删除 ============

/// 各渲染入口在调用 present 前设置自身的静态标签，WgpuSurface 面包屑日志
/// 读取它，用于定位 `dmg=None drained=0` 闪烁帧究竟出自哪个渲染分支。
#[allow(static_mut_refs)]
static mut PRESENT_SOURCE: &str = "unknown";

pub fn set_present_source(src: &'static str) {
    unsafe { PRESENT_SOURCE = src; }
}

pub fn present_source() -> &'static str {
    unsafe { PRESENT_SOURCE }
}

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

/// 单个 3D 实体描述（`<Entity3D>` 子标签数据；顶层属性隐式作用于隐式单实体）。
#[cfg(feature = "3d")]
#[derive(Clone, PartialEq)]
pub struct EntityDesc {
    /// 网格类型："cube"|"sphere"|"plane"|"cylinder"|"cone"|"torus"|"capsule"|"gltf"
    pub mesh_type: String,
    /// glTF 模型资源路径（mesh_type 为 "gltf" 时生效）
    pub model_path: String,
    /// Albedo 贴图资源路径（空 = 纯色）
    pub texture: String,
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
            mesh_type: "cube".to_string(),
            model_path: String::new(),
            texture: String::new(),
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
            "mesh" | "mesh-type" => self.mesh_type = value.to_string(),
            "model" => {
                self.model_path = value.to_string();
                self.mesh_type = "gltf".to_string();
            }
            "texture" | "image" => self.texture = value.to_string(),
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
}

#[cfg(feature = "3d")]
impl Scene3D {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            visible: true,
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

    /// 推进动画（auto-rotate tick 调用）。
    pub fn tick(&mut self) {
        if self.auto_rotate {
            for e in &mut self.entities {
                e.advance(self.rotation_speed, &self.rotation_axis);
            }
        }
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
                }
            }
            "camera-position" | "camera_position" => {
                if let Some(p) = parse_tri(value) { self.camera_position = p; }
            }
            "camera-target" | "camera_target" => {
                if let Some(t) = parse_tri(value) { self.camera_target = t; }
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
            // 实体级属性 → 作用于全部顶层实体（无 <Entity3D> 时即唯一隐式实体；
            // 有子标签时顶层颜色等语义上广播给所有实体，便于统一换肤）
            _ => {
                for e in &mut self.entities {
                    e.set_attr(attr_name, value);
                }
            }
        }
    }

    /// 把本帧场景数据注册到全局收集器（present 侧 drain 后渲染合成）。
    #[cfg(feature = "3d")]
    fn collect_viewport(&self) {
        let aspect = if self.height > 0.0 { self.width / self.height } else { 1.0 };
        let camera = Camera {
            position: glam::Vec3::from_array(self.camera_position),
            target: glam::Vec3::from_array(self.camera_target),
            up: glam::Vec3::Y,
            fov_deg: self.camera_fov,
            near: self.camera_near,
            far: self.camera_far,
            aspect,
        };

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

        let axis = glam::Vec3::from_array(self.rotation_axis);
        let axis = if axis.length_squared() > 1e-8 { axis.normalize() } else { glam::Vec3::Y };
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
                // 模型变换：T(position) * R(axis, offset°+angle) * S(scale)
                let total = e.rotation_offset.to_radians() + e.angle;
                let transform = glam::Mat4::from_translation(glam::Vec3::from_array(e.position))
                    * glam::Mat4::from_axis_angle(axis, total)
                    * glam::Mat4::from_scale(glam::Vec3::splat(e.scale));
                Entity3DData {
                    mesh_type: e.mesh_type.clone(),
                    mesh_id: 0, // 由渲染层按 mesh_type/mesh_key 惰性解析
                    mesh_key: if e.mesh_type == "gltf" && !e.model_path.is_empty() {
                        Some(e.model_path.clone())
                    } else {
                        None
                    },
                    texture_path: if e.texture.is_empty() { None } else { Some(e.texture.clone()) },
                    material,
                    model_matrix: transform,
                }
            })
            .collect();

        let entry = Viewport3DEntry {
            rect: [self.x, self.y, self.width, self.height],
            camera,
            lights,
            ambient: [self.ambient_intensity; 3],
            entities,
            background: [bg_linear[0], bg_linear[1], bg_linear[2], self.background[3] as f32 / 255.0],
        };
        if let Ok(mut collector) = VIEWPORT_COLLECTOR.lock() {
            collector.push(entry);
        }
    }
}

#[cfg(feature = "3d")]
impl Widget for Scene3D {
    fn render(&self, render: &mut dyn Render) {
        if !self.visible {
            return;
        }

        // 2D 层画背景占位色（与离屏背景一致，3D 缺失帧不闪烁、透明背景时铺底层色）。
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

        // 注册 3D 视口
        self.collect_viewport();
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
