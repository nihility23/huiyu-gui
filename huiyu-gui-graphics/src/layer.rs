use crate::shape::Shape;

/// 图层，用于组织和管理一组形状的容器
pub struct Layer{
    /// 图层中包含的形状列表
    pub shapes: Vec<Shape>,
    /// 图层宽度（像素）
    pub width: u32,
    /// 图层高度（像素）
    pub height: u32,
}

impl Layer {
    /// 创建新的图层实例
    pub fn new(width: u32, height: u32, shapes: Vec<Shape>) -> Layer {
        Layer{
            width,
            height,
            shapes
        }
    }
}
