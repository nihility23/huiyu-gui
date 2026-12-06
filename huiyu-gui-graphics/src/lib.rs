//! 图形渲染模块
//!
//! 提供图形绘制所需的核心数据结构和渲染接口，包括：
//! - 基本形状（矩形、圆形、椭圆、线段、三角形、多边形、扇形、弧形、文本等）
//! - 画布（Canvas）及其绘制特性（CanvasTrait）
//! - 图层（Layer）与形状（Shape）管理
//! - 渲染器（Render）抽象接口
//! - 绘制属性（DrawAttr）、尺寸（Size）、矩形（Rect）、变换（Transform）等基础类型

pub mod basic_shape;
pub mod layer;
pub mod canvas;
pub mod canvas_trait;
pub mod image;
pub mod shape;
pub mod attr;
pub mod rect;
pub mod size;
pub mod transform;
pub mod render;

pub use render::{Render, PresentSurface, StreamSurface, StreamHandle};
pub use layer::Layer;
pub use canvas_trait::{CanvasTrait, CanvasState, CanvasImplTrait, Path, PathBuilder};
