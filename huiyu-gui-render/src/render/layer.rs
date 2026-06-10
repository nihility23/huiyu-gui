//! 图层模块
//! 
//! 实现图层管理功能，每个图层包含一组图形元素，
//! 支持图层的创建和管理。

use huiyu_gui_graphics::shape::Shape;

/// 图层结构体
/// 
/// 表示一个独立的绘图图层，包含该图层上的所有图形元素。
pub struct Layer{
    /// 图层中的图形元素列表
    pub shapes: Vec<Shape>,
    /// 图层宽度（像素）
    pub width: u32,
    /// 图层高度（像素）
    pub height: u32,
}

impl Layer {
    /// 创建新的图层实例
    /// 
    /// # 参数
    /// * `width` - 图层宽度
    /// * `height` - 图层高度
    /// * `shapes` - 初始图形元素列表
    pub fn new(width: u32, height: u32, shapes: Vec<Shape>) -> Layer {
        Layer{
            width,
            height,
            shapes
        }
    }
}