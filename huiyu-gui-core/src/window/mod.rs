//! 窗口模块
//! 提供窗口创建、管理和渲染的功能，基于 winit 和 softbuffer 实现

pub mod window;

// GPU 直出呈现表面（GpuPresent）已随呈现层外迁至 huiyu-gui-render-wgpu（gpu_present.rs），
// 由该 crate 的 window_parts 工厂与 WgpuRender 共享 GpuContext 协同装配。