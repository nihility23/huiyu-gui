//! 窗口模块
//! 提供窗口创建、管理和渲染的功能，基于 winit 和 softbuffer 实现

pub mod window;

// macOS Metal 呈现后端（N3）：保留 tiny-skia CPU 光栅、只换上屏提交，绕开 softbuffer CG
// 后端每帧整幅 CGImage 重建 + WindowServer 整层重解码的 submit 地板。见 create_present_surface
// 的 mac 分支装配；非 mac 目标不编译本模块。
#[cfg(target_os = "macos")]
pub mod mac_surface;

// GPU 直出呈现表面（GpuPresent）已随呈现层外迁至 huiyu-gui-render-wgpu（gpu_present.rs），
// 由该 crate 的 window_parts 工厂与 WgpuRender 共享 GpuContext 协同装配。