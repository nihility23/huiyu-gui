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
    /// M29·G6（`opacity` 接线）：整幅图像的额外透明度系数（0-255，255 = 不透明）。
    ///
    /// 由 [`crate::shape::Shape::with_alpha`] 在渲染层压栈时折算写入，后端据此对图片 paint
    /// 施加 global alpha（与像素自身 alpha 相乘）。默认 255 ⇒ 未启用 opacity 时逐位照旧。
    pub alpha: u8,
}

impl ImageData {
    pub fn new(data: Arc<Vec<u8>>, width: u32, height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32) -> Self {
        Self { data, width, height, dst_x, dst_y, dst_w, dst_h, clip: None, premultiplied: false, alpha: 255 }
    }

    /// 构造"像素数据已预乘"的图像，渲染后端将跳过预乘转换
    pub fn new_premultiplied(data: Arc<Vec<u8>>, width: u32, height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32) -> Self {
        Self { data, width, height, dst_x, dst_y, dst_w, dst_h, clip: None, premultiplied: true, alpha: 255 }
    }

    /// M29·G6：把整幅图像的透明度系数与已有值**相乘**（与像素自身 alpha 复合，非替换）。
    /// 恒等（255）时不产生新分配。
    pub fn with_alpha(mut self, alpha: u8) -> Self {
        if alpha != 255 {
            self.alpha = ((self.alpha as u32 * alpha as u32 + 127) / 255) as u8;
        }
        self
    }
}
