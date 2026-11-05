//! Huiyu GUI Vello CPU 渲染后端
//!
//! 基于 linebender `vello_cpu`（稀疏条带 CPU 光栅化器）实现的 2D 图形渲染后端，
//! 与 tiny-skia 后端并列、接口同为 [`huiyu_gui_graphics::Render`]。
//!
//! # 主要组件
//! - `render`：`VelloCpuRender` 渲染器实现
//!
//! 呈现层复用 core 的 `SoftbufferSurface`（`PresentSurface` 与光栅层正交），
//! 本 crate 只负责把 `Shape` 图元光栅化成预乘 RGBA 像素。

pub mod render;

pub use render::vello_cpu_render::VelloCpuRender;
