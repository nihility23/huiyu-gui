//! Huiyu GUI wgpu 渲染后端
//!
//! 与 [`huiyu_gui_render_tiny_skia`] 平级、**完全隔离**的第二个 `Render` 实现：用 wgpu 做
//! GPU 光栅化、把逐帧栅格从 CPU/主线程卸载。由 core 的 `create_gpu_window_parts`（桌面）/
//! `create_gpu_window_parts_wasm`（Web）工厂按 feature `"render-wgpu"`（用户侧经门面 feature
//! `"wgpu"` 开启）装配：**桌面默认 tiny-skia、Web 默认 wgpu**，开 `wgpu` 时走本后端。
//! 本 crate 不依赖 tiny-skia，开本 feature 时依赖图内无 CPU 光栅（两者互斥）。
//!
//! ## GPU 直出 + 共享上下文
//! [`WgpuRender`] 与 core 的 `GpuPresent` **共享同一 [`GpuContext`]**（device/queue/格式，
//! 由建窗工厂一次建成——跨 device 的纹理 copy 非法）。`WgpuRender` 在其上建离屏 MSAA 纹理，
//! 图元先渲进 msaa→resolve、再 1:1 合成进**单采样持久 framebuffer**（真源画布）；`GpuPresent`
//! 据 `take_present_damage` 脏区把 framebuffer 全幅/局部 copy 到 swapchain，无 CPU 回读。
//!
//! ## 已实现能力（对齐 tiny-skia 语义）
//! - **矢量图元**：矩形/圆角矩形/圆/椭圆/椭圆内接/三角/多边形/折线/线/弧/扇形的填充与描边
//!   （`StrokeAttr`/`line_width`），lyon 三角剖分 + 单条 WGSL 管线批量绘纯色/线性/径向渐变；
//!   裁剪走 GPU scissor rect（裁剪栈求交）。
//! - **图像**：纹理上传缓存（按 `Arc` 指针/尺寸复用）+ 采样四边形（`Shape::Image`/`draw_image`），
//!   与图元同处一条按提交顺序混排的延迟流以保 z-order。
//! - **文字**：cosmic-text CPU shaping + swash 灰度光栅 → R8 GPU atlas 纹理四边形（分 size/行打包，
//!   命中即复用不重栅）；放弃 LCD 子像素，走灰度 AA。测量 `get_text_width*` 纯 CPU、与光栅解耦。
//! - **CPU 帧缓冲语义的 GPU 等价**：`save/restore_background`（离屏↔备份纹理 copy）、
//!   `blit_scroll`（`copy_texture_to_texture` 区平移）、`resize_preserving`（新纹理 + 旧画面原位 copy）、
//!   脏区记账（`force_full_damage`/`take_present_damage`）。
//! - **增量渲染与多窗口**：`render_dirty_window` 增量分支接通 framebuffer 复用；`punch_transparent`
//!   以 `Zero/Zero` 混合把区域擦为全透明（供 Scene3D `below` 打洞）；`window_id` 采集/合成同源。
//! - **Web(wasm32)**：异步 `request_device`（去 `pollster::block_on`）+ 由 `<canvas>` 建 WebGPU
//!   Surface、走同一 `GpuPresent` WebGPU 直出（M8）。
//!
//! 注：wasm32 下 WebGPU backend 的 `Device/Buffer/Texture` 含 `Rc<..>` 而非 `Send + Sync`；本
//! crate 单线程世界无真并发，故对 [`WgpuRender`] 在 `#[cfg(target_arch = "wasm32")]` 下补
//! `unsafe impl Send + Sync`（桌面原生类型 auto impl 仍生效，不覆盖）。

pub mod gpu_context;
pub mod gpu_present;
pub mod pipeline;
pub mod wgpu_render;
pub mod window_parts;

// 3D 渲染子系统（本 crate feature "3d" 门控）：GpuContext / PBR pipeline / 程序化几何 /
// 纹理 / 视口收集器。由 core 的 feature "3d" 透传开启（Scene3D 组件 + GpuPresent 3D 合成）。
#[cfg(feature = "3d")]
pub mod render3d;

pub use gpu_context::GpuContext;
pub use wgpu_render::WgpuRender;
