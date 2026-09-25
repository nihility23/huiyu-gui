use std::sync::Arc;
use crate::rect::Rect;

/// 解码后的图像数据，用于 Shape 渲染管线
#[derive(Clone)]
pub struct ImageData {
    /// RGBA 像素数据（共享引用，避免大量复制）
    pub data: Arc<Vec<u8>>,
    /// 图像原始宽度
    pub width: u32,
    /// 图像原始高度
    pub height: u32,
    /// 目标绘制区域 X 坐标
    pub dst_x: f32,
    /// 目标绘制区域 Y 坐标
    pub dst_y: f32,
    /// 目标绘制区域宽度
    pub dst_w: f32,
    /// 目标绘制区域高度
    pub dst_h: f32,
    /// 裁剪区域（可选）
    pub clip: Option<Rect>,
    /// 像素数据是否**已经是预乘 alpha 格式**。
    ///
    /// 为 true 时渲染后端可跳过每帧的 RGBA→预乘转换（该转换只与像素数据有关，
    /// 结果应由调用方缓存后复用），直接创建 Pixmap 绘制，显著降低图片渲染开销。
    pub premultiplied: bool,
}

impl ImageData {
    pub fn new(data: Arc<Vec<u8>>, width: u32, height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32) -> Self {
        Self { data, width, height, dst_x, dst_y, dst_w, dst_h, clip: None, premultiplied: false }
    }

    /// 构造"像素数据已预乘"的图像，渲染后端将跳过预乘转换
    pub fn new_premultiplied(data: Arc<Vec<u8>>, width: u32, height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32) -> Self {
        Self { data, width, height, dst_x, dst_y, dst_w, dst_h, clip: None, premultiplied: true }
    }
}
