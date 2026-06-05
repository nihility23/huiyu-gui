//! 渲染核心模块
//! 
//! 组织渲染相关的子模块，包括渲染器、画布、图层、合成器和渲染 trait 等。
//! 
//! # 子模块
//! - `renderer`: 渲染器接口定义
//! - `composer`: 绘图合成器
//! - `canvas`: 画布绘制接口
//! - `layer`: 图层管理
//! - `render_trait`: 渲染后端创建工厂

pub mod renderer;
pub mod composer;
pub mod canvas;
pub mod layer;
pub mod render_trait;

/// 导出渲染器创建函数
pub use render_trait::create_render;
