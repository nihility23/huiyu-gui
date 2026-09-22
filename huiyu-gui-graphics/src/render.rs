use crate::shape::Shape;

/// 渲染器 trait，定义图形渲染的核心抽象接口
pub trait Render: Send + Sync {
    /// 绘制指定形状到目标表面
    fn draw_shape(&mut self, shape: Shape);

    /// 绘制图像数据到指定矩形区域
    /// `data` 为解码后的 RGBA 像素数据，`img_width`/`img_height` 为图像原始尺寸
    /// `dst_x`/`dst_y`/`dst_w`/`dst_h` 为目标绘制区域（逻辑像素）
    fn draw_image(&mut self, data: &[u8], img_width: u32, img_height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32);

    /// 调整渲染区域尺寸
    fn resize(&mut self, width: u32, height: u32);

    /// 设置缩放因子（用于高 DPI 适配等场景）
    fn set_scale_factor(&mut self, scale_factor: f32);

    /// 清除渲染内容
    fn clear(&mut self);

    /// 清除指定矩形区域的渲染内容（用背景色填充）
    fn clear_rect(&mut self, x: i32, y: i32, width: u32, height: u32);

    /// 双缓冲滚动复用：从"上一帧已完成画面"（后台缓冲）中取出 (x, y, w, h) 区域，
    /// 按 (dx, dy) 平移后贴到当前帧的绘制目标上。
    ///
    /// 用于 ScrollView 滚动：内容本身没有变化、只是整体位移时，直接复用上一帧已光栅化
    /// 的像素（一次 memcpy），仅重绘新露出的窄条，避免每帧全量重绘整页组件。
    ///
    /// 参数均为**逻辑像素**。后台缓冲尚不可用时（首帧/尺寸刚变化）返回 false，
    /// 调用方应回退为全量重绘。
    fn blit_scroll(&mut self, x: i32, y: i32, w: u32, h: u32, dx: i32, dy: i32, from_front: bool) -> bool {
        let _ = (x, y, w, h, dx, dy, from_front);
        false
    }

    /// 将缓冲的图层形状渲染到像素缓冲区（不清除图层，不输出到屏幕）
    /// 用于在 save_background 前确保脏组件已渲染到 pixmap
    fn flush_shapes(&mut self);

    /// 根据文本内容和字体大小计算文本宽度
    fn get_text_width(&self, text: &str, font_size: f32) -> f32;

    /// 将渲染结果写入像素缓冲区
    fn render_to_buffer(&mut self, buffer: &mut [u32]);

    /// 设置裁剪区域，后续绘制只在该矩形范围内可见
    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32);

    /// 弹出裁剪区域，恢复之前的裁剪状态
    fn pop_clip(&mut self);

    /// 返回自身引用的 Any 类型，用于向下转型
    fn as_any(&self) -> &dyn std::any::Any;

    /// 返回可变自身引用的 Any 类型，用于向下转型
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    /// 保存当前像素缓冲区为背景（用于 Overlay 渲染优化）
    fn save_background(&mut self);

    /// 恢复之前保存的背景像素缓冲区
    fn restore_background(&mut self);

    /// 是否已保存背景
    fn has_saved_background(&self) -> bool;

    /// 清除已保存的背景
    fn clear_saved_background(&mut self);

    /// 获取渲染器的逻辑尺寸（宽度, 高度）
    fn get_logical_size(&self) -> (f32, f32);
}
