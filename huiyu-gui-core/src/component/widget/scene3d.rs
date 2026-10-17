//! Scene3D 三维场景组件。
//!
//! 支持在 UI 树中嵌入 wgpu 渲染的 3D PBR 场景（立方体/球体/平面 + 方向光）。
//! - `gpu` feature 开启时：`render()` 向全局收集器注册本帧视口，WgpuSurface.present() 消费后
//!   在 swapchain pass 之前渲染 3D 并合成；
//! - `gpu` feature 关闭时：`render()` 绘制灰色背景 + "需要启用 gpu feature" 提示文字。

use huiyu_gui_graphics::attr::{DrawAttr, FillAttr};
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
#[cfg(not(feature = "gpu"))]
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
#[cfg(not(feature = "gpu"))]
use huiyu_gui_ui::style::font::Font;

use crate::component::widget::widget_trait::Widget;

#[cfg(feature = "gpu")]
use crate::render3d::types::{Camera, Entity3DData, Light, PbrMaterial, Viewport3DEntry};

// ============ 全局 3D 视口收集器 ============

/// 全局 3D 视口收集器：Scene3D.render() 在 2D 光栅化阶段注册视口数据，
/// WgpuSurface.present() 在 upload_base 后 drain 并进行 3D 渲染。
#[cfg(feature = "gpu")]
pub static VIEWPORT_COLLECTOR: std::sync::Mutex<Vec<Viewport3DEntry>> = std::sync::Mutex::new(Vec::new());

/// 开始新一帧收集（清空上帧残留）。present() 调 render_to_rgba 前调用。
#[cfg(feature = "gpu")]
pub fn begin_3d_frame() {
    if let Ok(mut v) = VIEWPORT_COLLECTOR.lock() {
        v.clear();
    }
}

/// 取出本帧所有注册的 3D 视口并清空收集器。
#[cfg(feature = "gpu")]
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

// ============ Scene3D 组件 ============

/// Scene3D 三维场景组件结构体。
#[derive(Clone)]
pub struct Scene3D {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub visible: bool,
    /// 网格类型："cube" | "sphere" | "plane"
    pub mesh_type: String,
    /// 基础颜色 RGBA (0-1 linear)
    pub color: [f32; 4],
    /// 金属度
    pub metallic: f32,
    /// 粗糙度
    pub roughness: f32,
    /// 相机 FOV（度）
    pub camera_fov: f32,
    /// 相机距离
    pub camera_distance: f32,
    /// 是否自动旋转
    pub auto_rotate: bool,
    /// 旋转速度（弧度/帧，tick 驱动）
    pub rotation_speed: f32,
    /// 方向光方向 (从光源指向场景)
    pub light_direction: [f32; 3],
    /// 方向光强度
    pub light_intensity: f32,
    /// 环境光强度
    pub ambient_intensity: f32,
    // 内部状态
    pub(crate) rotation_angle: f32,
    /// 预注册的网格 ID（gpu feature 下由首次 render 时惰性注册）
    #[cfg(feature = "gpu")]
    #[allow(dead_code)]
    pub(crate) mesh_id: Option<u64>,
}

impl Scene3D {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            visible: true,
            mesh_type: "cube".to_string(),
            color: [0.25, 0.55, 0.95, 1.0],
            metallic: 0.3,
            roughness: 0.7,
            camera_fov: 45.0,
            camera_distance: 4.0,
            auto_rotate: true,
            rotation_speed: 0.02,
            light_direction: [-0.5, -1.0, -0.3],
            light_intensity: 1.0,
            ambient_intensity: 0.3,
            rotation_angle: 0.0,
            #[cfg(feature = "gpu")]
            mesh_id: None,
        }
    }

    /// 推进动画（auto-rotate tick 调用）。
    pub fn tick(&mut self) {
        if self.auto_rotate {
            self.rotation_angle += self.rotation_speed;
            if self.rotation_angle > std::f32::consts::TAU {
                self.rotation_angle -= std::f32::consts::TAU;
            }
        }
    }

    /// 非 GPU 模式下的占位渲染。
    #[cfg(not(feature = "gpu"))]
    fn render_placeholder(&self, render: &mut dyn Render) {
        // 深灰背景
        let bg_color = Color::rgb(40, 40, 50);
        let bg_draw_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(bg_color)));
        let rect = Rectangle::new(
            self.x as i32,
            self.y as i32,
            self.width as i32,
            self.height as i32,
        );
        render.draw_shape(Shape::Rectangle(ShapeAttr(rect, bg_draw_attr)));

        // 提示文字居中
        let msg = "Scene3D: 需要启用 gpu feature";
        let font_size = 14.0;
        let text_width = render.get_text_width(msg, font_size);
        let tx = self.x + (self.width - text_width) / 2.0;
        let ty = self.y + (self.height - font_size) / 2.0;
        let text_color = Color::rgb(200, 200, 200);
        let text_shape = Text::new(tx as i32, ty as i32, msg.to_string())
            .with_font(Font::new("Microsoft YaHei".to_string(), font_size));
        let text_attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(text_color)));
        render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_attr)));
    }
}

impl Widget for Scene3D {
    fn render(&self, render: &mut dyn Render) {
        if !self.visible {
            return;
        }

        #[cfg(not(feature = "gpu"))]
        {
            self.render_placeholder(render);
        }

        #[cfg(feature = "gpu")]
        {
            // gpu 模式：2D 层画透明背景（让 3D 纹理透出），并注册视口到全局收集器。
            // 不画任何实际 2D 内容——3D 纹理由 WgpuSurface 在 composite pass 中填入。
            // 画一个半透明底色作为 3D 渲染前的背景（防止完全透明区域显示白色）。
            let bg_color = Color::rgba(26, 26, 38, 255);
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
            let aspect = if self.height > 0.0 {
                self.width / self.height
            } else {
                1.0
            };
            let camera = Camera {
                position: glam::Vec3::new(0.0, 1.0, self.camera_distance),
                target: glam::Vec3::ZERO,
                up: glam::Vec3::Y,
                fov_deg: self.camera_fov,
                near: 0.1,
                far: 100.0,
                aspect,
            };
            let light_dir = glam::Vec3::from_array(self.light_direction).normalize();
            let light = Light {
                direction: light_dir,
                color: [1.0, 1.0, 1.0],
                intensity: self.light_intensity,
            };
            let material = PbrMaterial {
                base_color: self.color,
                metallic: self.metallic,
                roughness: self.roughness,
                _pad: [0.0; 2],
            };
            let model = glam::Mat4::from_quat(
                glam::Quat::from_rotation_y(self.rotation_angle)
                    * glam::Quat::from_rotation_x(0.3),
            );

            let entry = Viewport3DEntry {
                rect: [self.x, self.y, self.width, self.height],
                camera,
                lights: vec![light],
                ambient: [self.ambient_intensity; 3],
                entities: vec![Entity3DData {
                    mesh_type: self.mesh_type.clone(),
                    mesh_id: 0, // 由 WgpuSurface 在首次渲染时惰性分配
                    material,
                    model_matrix: model,
                }],
            };
            if let Ok(mut collector) = VIEWPORT_COLLECTOR.lock() {
                collector.push(entry);
            }
        }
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
        match attr_name {
            "mesh" | "mesh-type" => {
                self.mesh_type = value.to_string();
            }
            "color" => {
                if let Some(c) = crate::ui::builder::parse_color(value) {
                    self.color = [
                        c.red as f32 / 255.0,
                        c.green as f32 / 255.0,
                        c.blue as f32 / 255.0,
                        c.alpha as f32 / 255.0,
                    ];
                }
            }
            "metallic" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.metallic = v;
                }
            }
            "roughness" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.roughness = v;
                }
            }
            "camera-fov" | "camera_fov" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.camera_fov = v;
                }
            }
            "camera-distance" | "camera_distance" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.camera_distance = v;
                }
            }
            "auto-rotate" | "auto_rotate" => {
                self.auto_rotate = value == "true" || value == "1";
            }
            "rotation-speed" | "rotation_speed" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.rotation_speed = v;
                }
            }
            "light-direction" | "light_direction" => {
                let parts: Vec<f32> = value
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .collect();
                if parts.len() == 3 {
                    self.light_direction = [parts[0], parts[1], parts[2]];
                }
            }
            "light-intensity" | "light_intensity" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.light_intensity = v;
                }
            }
            "ambient-intensity" | "ambient_intensity" => {
                if let Ok(v) = value.parse::<f32>() {
                    self.ambient_intensity = v;
                }
            }
            "visible" => {
                self.visible = value != "false" && value != "0";
            }
            _ => widget_common_attr(self, attr_name, value),
        }
    }
}
