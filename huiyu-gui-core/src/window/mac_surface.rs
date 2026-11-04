//! macOS Metal 呈现表面（N3）。
//!
//! 存在理由（见取证）：桌面默认 tiny-skia CPU 软渲的 present 走 softbuffer 的 CoreGraphics
//! 后端（`softbuffer-0.4.8/src/backends/cg.rs`），其 `present` 每帧：
//! - `buffer_mut` 新建整幅 `vec![0; w*h]`（不保留上帧内容）；
//! - `age()` 恒 0 → 上层每帧 `force_full_damage`（脏区复用被废）；
//! - `present_with_damage(_damage)` 丢弃脏区、转调整幅 `present`；
//! - `present` 每帧 `Box::into_raw` 整幅缓冲 → 新建 `CGDataProvider` + 全新整幅 `CGImage` →
//!   `layer.setContents(image)`，令 WindowServer **每帧重新解码 + 重合成整层**。
//! 三态实测坐实该「整幅 CGImage 重建 + 整层重解码」是 mac 上恒定 ~25ms 的 submit 地板。
//!
//! 本表面保留 tiny-skia CPU 光栅不变，只替换最后上屏提交：CPU 像素写入常驻 `cpu_buf` →
//! 挂到 `NSView` backing layer 上的 `CAMetalLayer` 取 `nextDrawable`（驻留 drawable 池即多
//! 重缓冲）→ `replaceRegion` 上传 → `present`。消除每帧整幅 CGImage 分配与 WindowServer 整层
//! 重解码，直击该地板。
//!
//! 与 iOS [`huiyu_gui_platform_ios`](../../huiyu_gui_platform_ios) 的 `MetalSurface` 近乎同构，
//! 差异仅：
//! 1. 取层走 AppKit（`RawWindowHandle::AppKit.ns_view` → `[view setWantsLayer:YES]` →
//!    `[view layer]`），照 softbuffer cg.rs 已验证写法，用 `NSObject` cast 免引 app-kit 类型；
//! 2. `resize` **不调 `window.scale_factor()`**——M19 mac 死锁教训：winit `scale_factor()`/
//!    `inner_size()` 会 `dispatch_sync` 回主线程，若在持窗口 Mutex 的非主线程调用即 ABBA 死锁。
//!    故改读自建 layer 的 `superlayer().bounds()`（一个 CALayer 属性，无 winit dispatch），
//!    与 iOS `apply_size_from_superlayer` 一致。
//!
//! v1 仍整幅 `replaceRegion`（drawable 内容未定义，无法只更新脏区，同 iOS）；真·脏矩形 / 自建
//! 驻留 IOSurface 双缓冲归后续 C+。空闲帧（`take_present_damage()` 返回 `Some(空)`）跳过整次
//! present，避免白耗 GPU 与闪烁。
//!
//! 线程模型：`resize`/`present` 均在 winit 主事件循环回调（draw/present）内调用，满足
//! Core Animation 主线程要求。objc2 的 `CAMetalLayer` 为 `MainThreadOnly`（`!Send`），而 core
//! 的 `Window.surface: Box<dyn PresentSurface>` 要求 `Send`（`Window` 跨线程存在于
//! `Arc<Mutex<Window>>`），故用 [`MainThreadLayer`] 做 `unsafe impl Send` 封装——见其 SAFETY 注释。

use core::ffi::c_void;
use core::ptr::NonNull;

use crate::common::perf;
use crate::common::time_compat::Instant;
use crate::window::window::PresentSurface;
use huiyu_gui_graphics::render::Render;
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, ProtocolObject};
use objc2::msg_send;
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_foundation::NSUInteger;
use objc2_metal::{
    MTLCreateSystemDefaultDevice, MTLDevice, MTLOrigin, MTLPixelFormat, MTLRegion, MTLSize,
    MTLTexture,
};
use objc2_quartz_core::{CALayer, CAMetalDrawable, CAMetalLayer};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::Arc;
use winit::window::Window as WinitWindow;

/// `CAMetalLayer` 的 `Send` 封装。
///
/// # SAFETY
/// core 的 `Window`（含本 surface）活在 `Arc<Mutex<Window>>` 里、可跨线程移动，故
/// `PresentSurface: Send` 要求实现 `Send`；而 objc2 的 `CAMetalLayer` 是 `MainThreadOnly`
/// （`!Send`）。本类型的 `resize`/`present` 只在 winit 主事件循环线程被调用（draw/present 均发生
/// 在主线程回调），且 `Mutex` 保证同一时刻唯一持有者。据此约定（与 softbuffer cg 后端、iOS
/// `MetalSurface` 的既有做法一致），对该 objc2 句柄做 `Send` 封装。
struct MainThreadLayer(Retained<CAMetalLayer>);

// SAFETY: 见 [`MainThreadLayer`] 注释——仅在 main thread 触碰，且经 Mutex 独占。
unsafe impl Send for MainThreadLayer {}

/// macOS Metal 呈现表面。
pub struct MacSurface {
    /// Metal 系统默认设备（`MTLDevice` 在 objc2 中声明为 `Send + Sync`）。
    #[allow(dead_code)]
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    /// 挂在 `NSView` backing layer 上的 Metal 子层。
    layer: MainThreadLayer,
    /// CPU 侧像素缓冲（`width*height` 个 u32，BGRA 内存序、alpha=0）。常驻复用，非每帧新建。
    cpu_buf: Vec<u32>,
    /// 当前物理尺寸。
    size: (u32, u32),
}

impl MacSurface {
    /// 由 winit 窗口构建：取 `NSView` → 强制 layer-backed → 其 backing `CALayer` 上挂
    /// `CAMetalLayer` 子层。
    ///
    /// 必须在主线程调用（winit `resumed`/建窗回调即主线程）。
    #[allow(clippy::new_ret_no_self)]
    pub fn new(window: Arc<WinitWindow>) -> Result<Self, String> {
        // 0. 主线程守卫：CAMetalLayer/NSView 仅主线程可碰；非主线程直接失败，由工厂回退 softbuffer。
        if objc2::MainThreadMarker::new().is_none() {
            return Err("mac: 非主线程，无法构建 CAMetalLayer 表面".to_string());
        }

        // 1. 取底层 NSView（winit macOS 经 raw-window-handle 暴露 ns_view 指针）。
        let view_ptr: NonNull<c_void> = {
            let handle = window
                .window_handle()
                .map_err(|e| format!("mac: window_handle 失败: {e:?}"))?;
            match handle.as_raw() {
                RawWindowHandle::AppKit(appkit) => appkit.ns_view,
                other => return Err(format!("mac: 非 AppKit 窗口句柄: {other:?}")),
            }
        };

        // 2. 系统默认 Metal 设备。
        let device =
            MTLCreateSystemDefaultDevice().ok_or_else(|| "mac: 无可用 Metal 设备".to_string())?;

        // 3. 配置 CAMetalLayer。
        let layer = CAMetalLayer::new();
        layer.setDevice(Some(&device));
        layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        // 允许对 drawable 纹理做 CPU replaceRegion 上传（framebufferOnly 会禁用该路径）。
        layer.setFramebufferOnly(false);
        // macOS 上作为视图层级内的子层呈现须与 AppKit 合成事务同步，否则不显示 / 撕裂。
        layer.setPresentsWithTransaction(true);

        // 4. 初始尺寸：物理尺寸 + scale → drawableSize(像素) / frame(点)。
        let physical = window.inner_size();
        let scale = window.scale_factor();
        let (pw, ph) = (physical.width.max(1), physical.height.max(1));
        Self::apply_size(&layer, pw, ph, scale);

        // 5. 挂到 NSView 的 backing layer 上（先强制 view 为 layer-backed）。
        // SAFETY: view_ptr 源自 winit 持有的活 NSView，且当前处于主线程（建窗回调内）。
        //   照 softbuffer cg.rs L147-154：以 NSObject 接收消息避免引 app-kit 类型；
        //   `setWantsLayer:` 令 view 变 layer-backed，`layer` 返回其 backing CALayer。
        unsafe {
            let view = &*(view_ptr.as_ptr() as *const NSObject);
            let _: () = msg_send![view, setWantsLayer: Bool::YES];
            let root_layer: Option<Retained<CALayer>> = msg_send![view, layer];
            match root_layer {
                Some(root) => root.addSublayer(&*layer),
                None => return Err("mac: NSView 未能变为 layer-backed".to_string()),
            }
        }

        Ok(Self {
            device,
            layer: MainThreadLayer(layer),
            cpu_buf: vec![0u32; (pw as usize) * (ph as usize)],
            size: (pw, ph),
        })
    }

    /// 设置 layer 的 drawableSize（物理像素）、contentsScale 与 frame（点，= 物理/scale）。
    fn apply_size(layer: &CAMetalLayer, width: u32, height: u32, scale: f64) {
        let scale = if scale > 0.0 { scale } else { 1.0 };
        layer.setDrawableSize(CGSize::new(width as CGFloat, height as CGFloat));
        let w_pt = width as CGFloat / scale;
        let h_pt = height as CGFloat / scale;
        layer.setFrame(CGRect::new(CGPoint::ZERO, CGSize::new(w_pt, h_pt)));
    }

    /// resize 路径：跟随 superlayer 的当前点尺寸设置 frame，drawableSize 用新物理尺寸。
    ///
    /// ⚠ 不读 `window.scale_factor()`（会 dispatch 回主线程、有 ABBA 死锁风险）——改读自建
    ///   layer 的 superlayer bounds（CALayer 属性，无 winit 调用）。
    fn apply_size_from_superlayer(layer: &CAMetalLayer, width: u32, height: u32) {
        layer.setDrawableSize(CGSize::new(width as CGFloat, height as CGFloat));
        let sup = layer.superlayer();
        if let Some(superlayer) = sup {
            let bounds = superlayer.bounds();
            layer.setBounds(bounds);
            layer.setFrame(superlayer.frame());
        } else {
            // 无 superlayer（极端时序）：回退用本层 contentsScale 反推点尺寸。
            let scale = layer.contentsScale();
            let scale = if scale > 0.0 { scale } else { 1.0 };
            layer.setFrame(CGRect::new(
                CGPoint::ZERO,
                CGSize::new(width as CGFloat / scale, height as CGFloat / scale),
            ));
        }
    }
}

impl PresentSurface for MacSurface {
    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.size = (width, height);
        self.cpu_buf.resize((width as usize) * (height as usize), 0);
        // drawableSize 用新物理尺寸；frame 跟随 superlayer 实际点尺寸。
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

        let perf_on = perf::enabled();
        let t0 = Instant::now();
        // 整幅光栅化到常驻 CPU 缓冲（pixmap 累积式：非脏区沿用缓冲内既有像素）。
        render.render_to_buffer(&mut self.cpu_buf);
        let t1 = Instant::now();

        // 本帧无变化 → 跳过 present（不占用 drawable、不产生撕裂/闪烁）。
        if let Some(rects) = render.take_present_damage() {
            if rects.is_empty() {
                return;
            }
        }

        // u32 缓冲的 alpha 字节为 0（软渲产出 XRGB），BGRA8Unorm 会把 alpha=0 合成成全透明
        // 黑屏，故上传前把每个像素的高位字节（alpha）强制为 0xFF（不透明）。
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
                .expect("mac: cpu_buf 指针不应为空");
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

        if perf_on {
            let end = Instant::now();
            // buffer_mut 恒 0us（自持常驻 cpu_buf，无外部后备缓冲等待）；
            // raster_copy = render_to_buffer；submit = replaceRegion 上传 + present。
            perf::mark(
                "present.surface",
                (end - t0).as_micros(),
                &format!(
                    "buffer_mut=0us,raster_copy={}us,submit={}us,buf={}x{}[mac-metal]",
                    (t1 - t0).as_micros(),
                    (end - t1).as_micros(),
                    w,
                    h,
                ),
            );
        }
    }
}
