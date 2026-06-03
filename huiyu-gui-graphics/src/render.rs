use crate::shape::Shape;

pub trait Render: Send + Sync {
    fn draw_shape(&mut self, shape: Shape);

    fn resize(&mut self, width: u32, height: u32);

    fn set_scale_factor(&mut self, scale_factor: f32);

    fn clear(&mut self);

    fn get_text_width(&self, text: &str, font_size: f32) -> f32;

    fn render_to_buffer(&mut self, buffer: &mut [u32]);

    /// 设置裁剪区域，后续绘制只在该矩形范围内可见
    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32);

    /// 弹出裁剪区域，恢复之前的裁剪状态
    fn pop_clip(&mut self);

    fn as_any(&self) -> &dyn std::any::Any;

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}
