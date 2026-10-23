//! [`GpuContext`] —— 渲染器与呈现层共享的 GPU 上下文（device / queue / swapchain 像素格式）。
//!
//! GPU 直出要求「光栅用的离屏纹理」与「present 的 swapchain」同属一个 `wgpu::Device`
//! （跨 device 的 `copy_texture_to_texture` 非法）。故 [`WgpuRender`](crate::WgpuRender) 与
//! core 的 `GpuPresent` 必须共用同一 device/queue——由 core 的 `create_gpu_window_parts`
//! 建一次（adapter 以窗口 surface 兼容为准），把 device/queue 句柄（wgpu 内部 Arc、克隆廉价）
//! 分发给二者。`format` 是所选 swapchain 格式，离屏/resolve 纹理须与之同格式方能整幅 copy。

/// 渲染与呈现共享的 GPU 上下文。`Clone` 是句柄克隆（非重建 device）。
#[derive(Clone)]
pub struct GpuContext {
    /// 逻辑设备（离屏纹理、管线、命令编码器均建于此）。
    pub device: wgpu::Device,
    /// 提交队列。
    pub queue: wgpu::Queue,
    /// 呈现所选的 swapchain 像素格式（离屏/resolve 纹理与之同格式，供无转换整幅 copy）。
    pub format: wgpu::TextureFormat,
}

impl GpuContext {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        Self { device, queue, format }
    }
}
