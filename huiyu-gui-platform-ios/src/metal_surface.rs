//! iOS 呈现表面：core [`PresentSurface`] 的 Metal 实现。
//!
//! softbuffer 无 iOS 后端，iOS 画面须经 `CAMetalLayer` 呈现。策略（自建 Metal 子层，
//! 不改 winit 源码）：
//! 1. 建窗后经 `raw-window-handle` 取 winit `WinitView`（一个 `UIView`）的指针，
//!    拿到其 backing `CALayer`，把我们的 `CAMetalLayer` 作为 **sublayer** 挂上去；
//! 2. 每帧：`render.render_to_buffer(&mut cpu_buf)` 得到 CPU 像素（u32，内存按 BGRA、
//!    alpha 字节为 0，见 tiny-skia `render_to_buffer`）→ `nextDrawable` 取纹理 →
//!    `replaceRegion` 整幅上传（drawable 内容不确定，必须全量，不能像 softbuffer 那样
//!    只提交脏区）→ `[drawable present]` 提交。
//!
//! 关于脏矩形：`nextDrawable` 返回的 drawable 是池化的、内容未定义，无法只更新脏区，
//! 故本实现始终整幅上传；仅当渲染层报告「本帧无变化」（`take_present_damage()` 返回
//! `Some(空)`）时跳过整次 present，避免空闲时白耗 GPU 与闪烁。
//!
//! 线程模型：`resize`/`present` 全部在 winit 主事件循环线程（`Window` 的 draw/present
//! 均发生于主线程回调内）调用，满足 UIKit/Metal 主线程要求。objc2 的 `CAMetalLayer` 为
//! `MainThreadOnly`（`!Send`），而 core 的 `Window.surface: Box<dyn PresentSurface>` 要求
//! `Send`（`Window` 跨线程存在于 `Arc<Mutex<Window>>`）。故用 [`MainThreadLayer`] 做
//! `unsafe impl Send` 封装——见其 SAFETY 注释。

use core::ffi::c_void;
use core::ptr::NonNull;

use huiyu_gui_core::window::window::PresentSurface;
use huiyu_gui_graphics::render::Render;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_foundation::NSUInteger;
use objc2_metal::{
    MTLCreateSystemDefaultDevice, MTLDevice, MTLOrigin, MTLPixelFormat, MTLRegion, MTLSize,
    MTLTexture,
};
use objc2_quartz_core::{CALayer, CAMetalDrawable, CAMetalLayer};
use std::sync::Arc;
use winit::window::Window as WinitWindow;

/// `CAMetalLayer` 的 `Send` 封装。
///
/// # SAFETY
/// core 的 `Window`（含本 surface）活在 `Arc<Mutex<Window>>` 里、可跨线程移动，故
/// `PresentSurface: Send` 要求实现 `Send`；而 objc2 的 `CAMetalLayer` 是
/// `MainThreadOnly`（`!Send`）。本类型的 `resize`/`present` 只在 winit 主事件循环线程被
/// 调用（draw/present 均发生在主线程回调），且 `Mutex` 保证同一时刻唯一持有者。据此约定
/// （与主流 winit+Metal glue 的既有做法一致），对该 objc2 句柄做 `Send` 封装。
struct MainThreadLayer(Retained<CAMetalLayer>);

// SAFETY: 见 [`MainThreadLayer`] 注释——仅在 main thread 触碰，且经 Mutex 独占。
unsafe impl Send for MainThreadLayer {}

/// iOS Metal 呈现表面。
pub struct MetalSurface {
    /// Metal 系统默认设备（`MTLDevice` 在 objc2 中声明为 `Send + Sync`）。
    #[allow(dead_code)]
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    /// 挂在 `WinitView` backing layer 上的 Metal 子层。
    layer: MainThreadLayer,
    /// CPU 侧像素缓冲（`width*height` 个 u32，BGRA 内存序、alpha=0）。
    cpu_buf: Vec<u32>,
    /// 当前物理尺寸。
    size: (u32, u32),
}

impl MetalSurface {
    /// 由 winit 窗口构建：取 `UIView` → 其 `layer` → 挂 `CAMetalLayer` 子层。
    ///
    /// 必须在主线程调用（winit `resumed`/建窗回调即主线程）。
    #[allow(clippy::new_ret_no_self)]
    pub fn new(window: Arc<WinitWindow>) -> Result<Self, String> {
        // 1. 取底层 UIView（winit iOS 经 raw-window-handle 暴露 ui_view 指针）。
        let view_ptr: NonNull<c_void> = {
            use raw_window_handle::HasWindowHandle;
            use raw_window_handle::RawWindowHandle;
            let handle = window
                .window_handle()
                .map_err(|e| format!("ios: window_handle 失败: {e:?}"))?;
            match handle.as_raw() {
                RawWindowHandle::UiKit(uikit) => uikit.ui_view,
                other => return Err(format!("ios: 非 UiKit 窗口句柄: {other:?}")),
            }
        };

        // 2. 系统默认 Metal 设备。
        let device =
            MTLCreateSystemDefaultDevice().ok_or_else(|| "ios: 无可用 Metal 设备".to_string())?;

        // 3. 配置 CAMetalLayer。
        let layer = CAMetalLayer::new();
        layer.setDevice(Some(&device));
        layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        // 允许对 drawable 纹理做 CPU replaceRegion 上传（framebufferOnly 会禁用该路径）。
        layer.setFramebufferOnly(false);
        // 与 UIKit 合成事务同步，避免子层与视图层级撕裂。
        layer.setPresentsWithTransaction(true);

        // 4. 初始尺寸：物理尺寸 + scale → drawableSize(像素) / frame(点)。
        let physical = window.inner_size();
        let scale = window.scale_factor();
        let (pw, ph) = (physical.width.max(1), physical.height.max(1));
        Self::apply_size(&layer, pw, ph, scale);

        // 5. 挂到 UIView 的 backing layer 上（view 在 iOS 恒为 layer-backed）。
        // SAFETY: view_ptr 源自 winit 持有的活 UIView，且当前处于主线程（建窗回调内）。
        unsafe {
            let view = &*(view_ptr.as_ptr() as *const objc2_ui_kit::UIView);
            let container: Retained<CALayer> = view.layer();
            container.addSublayer(&*layer);
        }

        Ok(Self {
            device,
            layer: MainThreadLayer(layer),
            cpu_buf: vec![0u32; (pw as usize) * (ph as usize)],
            size: (pw, ph),
        })
    }

    /// 设置 layer 的 drawableSize（物理像素）与 frame（点，= 物理/scale）。
    fn apply_size(layer: &CAMetalLayer, width: u32, height: u32, scale: f64) {
        let scale = if scale > 0.0 { scale } else { 1.0 };
        layer.setDrawableSize(CGSize::new(width as CGFloat, height as CGFloat));
        let w_pt = width as CGFloat / scale as CGFloat;
        let h_pt = height as CGFloat / scale as CGFloat;
        layer.setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(w_pt, h_pt)));
    }

    /// resize 路径：跟随 superlayer 的当前点尺寸设置 frame，drawableSize 用新物理尺寸。
    fn apply_size_from_superlayer(layer: &CAMetalLayer, width: u32, height: u32) {
        layer.setDrawableSize(CGSize::new(width as CGFloat, height as CGFloat));
        let sup = layer.superlayer();
        if let Some(superlayer) = sup {
            let bounds = superlayer.bounds();
            layer.setBounds(bounds);
            layer.setFrame(superlayer.frame());
        } else {
            // 无 superlayer（极端时序）：回退用 contentsScale 反推点尺寸。
            let scale = layer.contentsScale();
            let scale = if scale > 0.0 { scale } else { 1.0 };
            layer.setFrame(CGRect::new(
                CGPoint::ZERO,
                CGSize::new(width as CGFloat / scale, height as CGFloat / scale),
            ));
        }
    }
}

impl PresentSurface for MetalSurface {
    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.size = (width, height);
        self.cpu_buf.resize((width as usize) * (height as usize), 0);
        // drawableSize 用新物理尺寸；frame 跟随 superlayer 实际点尺寸以兼容旋转/分屏。
        let layer = &self.layer.0;
        Self::apply_size_from_superlayer(layer, width, height);
    }

    fn present(&mut self, render: &mut dyn Render) {
        let (w, h) = self.size;
        if w == 0 || h == 0 {
            return;
        }
        // 缓冲尺寸与 surface 对齐（首帧 / 尚未 resize 的兜底）。
        let need = (w as usize) * (h as usize);
        if self.cpu_buf.len() != need {
            self.cpu_buf.resize(need, 0);
        }

        // 整幅光栅化到 CPU 缓冲（pixmap 累积式：非脏区沿用缓冲内既有像素）。
        render.render_to_buffer(&mut self.cpu_buf);
        // 本帧无变化 → 跳过 present（不占用 drawable、不产生撕裂/闪烁）。
        if let Some(rects) = render.take_present_damage() {
            if rects.is_empty() {
                return;
            }
        }

        // u32 缓冲的 alpha 字节为 0（软渲产出 XRGB），BGRA8Unorm 会把 alpha=0 合成成
        // 全透明黑屏，故上传前把每个像素的高位字节（alpha）强制为 0xFF（不透明）。
        for px in self.cpu_buf.iter_mut() {
            *px |= 0xFF00_0000;
        }

        let layer = &self.layer.0;
        let Some(drawable) = layer.nextDrawable() else {
            return;
        };
        let texture = drawable.texture();

        let region = MTLRegion {
            origin: MTLOrigin { x: 0, y: 0, z: 0 },
            size: MTLSize {
                width: w as NSUInteger,
                height: h as NSUInteger,
                depth: 1,
            },
        };
        let bytes_per_row = (w as usize) * 4;
        // SAFETY: cpu_buf 非空（w*h>0 已保证），长度足够 region 覆盖；像素格式与
        // layer.pixelFormat（BGRA8Unorm，4 字节/像素）匹配；在主线程调用。
        unsafe {
            let ptr = NonNull::new(self.cpu_buf.as_mut_ptr() as *mut c_void)
                .expect("ios: cpu_buf 指针不应为空");
            texture.replaceRegion_mipmapLevel_withBytes_bytesPerRow(
                region,
                0,
                ptr,
                bytes_per_row as NSUInteger,
            );
        }
        // 提交 drawable 上屏。present 属 MTLDrawable（CAMetalDrawable 的父协议），
        // 跨协议父方法解析在 objc2 下不便，直接 msg_send（消息派发对实际对象生效）。
        // SAFETY: drawable 为有效 MTLDrawable 对象，present 无参、主线程调用。
        unsafe {
            let _: () = msg_send![&*drawable, present];
        }
    }
}
