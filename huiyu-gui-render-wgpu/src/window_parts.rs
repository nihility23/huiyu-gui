//! GPU 直出建窗工厂（呈现层外迁后的装配唯一入口）。
//!
//! 由 core 的 `window::create_window_parts`（桌面薄壳）与 platform-web handler（Web 异步）
//! 调用：一次建成**共享的** [`GpuContext`]，协同装配渲染器（[`WgpuRender`]，离屏 MSAA 光栅）
//! 与呈现面（[`GpuPresent`]，帧纹理 blit/copy 到 swapchain）——二者同 device 方能做纹理
//! copy（跨 device copy 非法）。
//!
//! 本 crate 不依赖 winit：桌面工厂对窗口类型泛型化，仅要求
//! [`raw_window_handle`] 的 `HasWindowHandle + HasDisplayHandle`（wgpu 30 的
//! `SurfaceTarget` 有 `impl<'a, T: DisplayAndWindowHandle + 'a> From<T>` blanket，
//! `Arc<W>` 经 rwh 0.6 对智能指针的 blanket impl 直接满足；winit 0.30 `Window` 实现 rwh 0.6）。

// `Arc` 供原生工厂（桌面 + Android/iOS，rwh 泛型签名）使用；wasm 工厂收 SurfaceTarget，不需窗口句柄。
#[cfg(any(
    windows,
    target_os = "macos",
    target_os = "linux",
    target_os = "android",
    target_os = "ios"
))]
use std::sync::Arc;

use huiyu_gui_graphics::render::{PresentSurface, Render};

use crate::gpu_present::GpuPresent;
use crate::{GpuContext, WgpuRender};
use crate::instance_from_env;

/// GPU 直出建窗（原生：桌面 / Android / iOS）：见模块注释。`width`/`height` 为物理像素（>0）。
///
/// 调用点（core `create_window_parts` 桌面薄壳 / `create_gpu_window_parts_mobile` 移动端薄壳）
/// 直接传 `Arc<winit::window::Window>`；winit 的 `HasWindowHandle` 在 Android 交付
/// `WindowHandle::Android`（ANativeWindow 指针）、iOS 交付 `WindowHandle::UiKit`（UIView），wgpu
/// 据各自后端（Vulkan/GLES、Metal）建 swapchain，与桌面同源。返回的 render 由调用方继续
/// `set_scale_factor` / `set_window_id`。
#[cfg(any(
    windows,
    target_os = "macos",
    target_os = "linux",
    target_os = "android",
    target_os = "ios"
))]
pub fn create_gpu_window_parts<W>(
    window: Arc<W>,
    width: u32,
    height: u32,
) -> (Box<dyn Render>, Box<dyn PresentSurface>)
where
    W: raw_window_handle::HasWindowHandle + raw_window_handle::HasDisplayHandle + Send + Sync + 'static,
{
    let (width, height) = (width.max(1), height.max(1));

    // G2：instance 走 `WGPU_BACKEND` 感知构造，未设置时与 `default()` 等价（全后端）。
    let instance = instance_from_env();
    let surface = instance
        .create_surface(window)
        .expect("GpuPresent: create_surface 失败");
    // adapter 以本窗口 surface 兼容为准（保证 device 可同时驱动离屏与 swapchain）。
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        compatible_surface: Some(&surface),
        ..Default::default()
    }))
    .expect("GpuPresent: request_adapter 失败（无可用 GPU）");
    // M104·S2：流层（GpuPresent::stream_hub）建在本 device 上，NV12 高频帧旁路需要
    // TEXTURE_FORMAT_NV12。仅申请 adapter 实际具备的 feature——不支持时交集为空，
    // 流层仍走 RGBA8 双缓冲（push_frame_nv12 回落），不因多要 feature 而开不了窗。
    let nv12_feature = if adapter.features().contains(wgpu::Features::TEXTURE_FORMAT_NV12) {
        wgpu::Features::TEXTURE_FORMAT_NV12
    } else {
        wgpu::Features::empty()
    };
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("huiyu-gui-gpu-direct"),
        required_features: nv12_feature,
        ..Default::default()
    }))
    .expect("GpuPresent: request_device 失败");

    // swapchain 格式：优先 Bgra8Unorm（非 sRGB，字节级对齐软渲 0RGB 呈现语义）。
    let caps = surface.get_capabilities(&adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| *f == wgpu::TextureFormat::Bgra8Unorm)
        .or_else(|| caps.formats.first().copied())
        .expect("GpuPresent: surface 无可用格式");
    let alpha_mode = caps
        .alpha_modes
        .first()
        .copied()
        .unwrap_or(wgpu::CompositeAlphaMode::Auto);

    let config = wgpu::SurfaceConfiguration {
        // 帧纹理整幅 copy 到此：需 RENDER_ATTACHMENT + COPY_DST。
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
        format,
        width,
        height,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: Default::default(),
    };
    surface.configure(&device, &config);

    let ctx = GpuContext::new(device, queue, format);
    let render = Box::new(WgpuRender::with_context(ctx.clone(), width, height));
    let present = Box::new(GpuPresent::from_parts(
        surface, ctx, config, width, height,
    ));
    (render, present)
}

/// GPU 直出建窗（**Web/wasm 版**）：与桌面 [`create_gpu_window_parts`] 同构，但 device/adapter
/// 获取走**真异步** `await`（浏览器单线程不可 `pollster::block_on`，会死锁/panic）——由调用点
/// （platform-web handler）在 `Executor::spawn` 的异步任务里 await，与非阻塞事件循环时序适配。
///
/// 与桌面版的差异只在 surface 来源：Web 无原生窗口句柄，surface 取自 `<canvas>` 元素。本 crate
/// 不依赖 `web-sys`，故由持有 canvas 的 web handler 构造 [`wgpu::SurfaceTarget`]
/// （`Canvas(canvas)`）传入，本函数仅消费 wgpu 类型、不命名 web 类型。`width`/`height` 为物理像素（>0）。
#[cfg(target_arch = "wasm32")]
pub async fn create_gpu_window_parts_wasm(
    target: wgpu::SurfaceTarget<'static>,
    width: u32,
    height: u32,
) -> (Box<dyn Render>, Box<dyn PresentSurface>) {
    let (width, height) = (width.max(1), height.max(1));

    let instance = instance_from_env();
    let surface = instance
        .create_surface(target)
        .expect("GpuPresent(wasm): create_surface 失败（canvas 无效）");
    // adapter 以本 canvas surface 兼容为准；WebGPU 下 request_adapter/request_device 为真异步 future，
    // 必须 await（无 block_on）。`WasmNotSend`：本 future 非 Send，须挂 LocalSet / spawn_local（web Executor 即如此）。
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        })
        .await
        .expect("GpuPresent(wasm): request_adapter 失败（浏览器无 WebGPU）");
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("huiyu-gui-gpu-direct-wasm"),
            ..Default::default()
        })
        .await
        .expect("GpuPresent(wasm): request_device 失败");

    // swapchain 格式：优先 Bgra8Unorm（与桌面 GPU 直出一致、离屏/回读同格式免转换）。
    let caps = surface.get_capabilities(&adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| *f == wgpu::TextureFormat::Bgra8Unorm)
        .or_else(|| caps.formats.first().copied())
        .expect("GpuPresent(wasm): surface 无可用格式");
    let alpha_mode = caps
        .alpha_modes
        .first()
        .copied()
        .unwrap_or(wgpu::CompositeAlphaMode::Auto);

    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_DST,
        format,
        width,
        height,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: Default::default(),
    };
    surface.configure(&device, &config);

    let ctx = GpuContext::new(device, queue, format);
    let render = Box::new(WgpuRender::with_context(ctx.clone(), width, height));
    let present = Box::new(GpuPresent::from_parts(
        surface, ctx, config, width, height,
    ));
    (render, present)
}
