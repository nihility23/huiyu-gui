//! 窗口模块
//! 提供窗口创建、管理和渲染的功能，基于 winit 和 softbuffer 实现

pub mod window;

// GPU 呈现表面（feature "gpu" + 桌面目标）：WgpuSurface 实现 PresentSurface，
// 由 window::create_present_surface 在运行时择用（失败回退 softbuffer）。
#[cfg(all(feature = "gpu", any(windows, target_os = "macos", target_os = "linux")))]
pub(crate) mod wgpu_surface;