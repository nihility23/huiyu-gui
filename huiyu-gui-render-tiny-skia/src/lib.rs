//! Huiyu GUI TinySkia 渲染后端
//! 
//! 基于 tiny-skia 库实现的 2D 图形渲染后端，
//! 提供高性能的矢量图形渲染能力，支持抗锯齿、渐变和文本渲染。
//! 
//! # 主要组件
//! - `render`: TinySkia 渲染器实现
//! - `renderer`: TinySkia 画布实现

pub mod perf;
pub mod render;
pub mod renderer;

/// 导出 TinySkia 渲染器和画布类型
pub use render::tiny_skia_render::TinySkiaRender;
pub use renderer::canvas::TinySkiaCanvas;
