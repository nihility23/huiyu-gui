//! iOS 呈现表面：core [`PresentSurface`] 的 Metal 实现。
//!
//! softbuffer 无 iOS 后端，iOS 画面须经 `CAMetalLayer` 呈现。策略（自建 Metal 子层，
//! 不改 winit 源码）：
//! 1. 建窗后经 `raw-window-handle` 取 winit `WinitView`（一个 `UIView`）的指针，
//!    拿到其 backing `CALayer`，把我们的 `CAMetalLayer` 作为 **sublayer** 挂上去；
//! 2. 每帧：`render.render_to_buffer(&mut cpu_buf)` 得到 CPU 像素（u32，内存按 BGRA、
//!    alpha 字节为 0，见 tiny-skia `render_to_buffer`）→ `nextDrawable` 取纹理 → 上传 → 提交。
//!
//! 上传有两条通路，由 `metal_resident_enabled()`（core
//! [`metal_resident_enabled`](huiyu_gui_core::window::window::metal_resident_enabled)）定档；
//! 原 `HYGUI_METAL_RESIDENT` 环境变量通道已删除，产品档位恒为**关**（未真机验收）：
//! - **关**：`replaceRegion` **整幅**直写 drawable → `[drawable present]`。drawable 是池化的、
//!   内容未定义，故只能全量上传，不能像 softbuffer 那样只提交脏区；
//! - **开**（M102 · T3）：CPU 只把本帧脏区写进自建**驻留纹理**（三重缓冲轮换），再用一条 blit
//!   **整幅**拷进 drawable、随命令缓冲 `presentDrawable:` 提交。脏区折算与降级判据取自
//!   [`upload_regions`](huiyu_gui_graphics::render::upload_regions)（与 mac 侧同源一份），于是 submit
//!   段从「整幅 CPU 直写」缩成「脏区 CPU 直写 + 一次 GPU blit」。
//! 任一 GPU 资源建不出来（队列 / 驻留纹理 / 命令缓冲 / 编码器）都就地退回直写通路——新路不许
//! 成为丢帧的理由。两通路都只在渲染层报告「本帧无变化」（`take_present_damage()` 返回
//! `Some(空)`）时跳过整次 present，避免空闲时白耗 GPU 与闪烁。
//!
//! ⚠ 开档的**真机验收**尚未取证（撕裂 / vsync 对齐 / 像素对照三条判据都要 iOS 设备，见
//! Roadmap M102）：本仓开发机为 Windows，iOS 侧只能 `cargo check --target aarch64-apple-ios`
//! 过类型，运行时行为一律未验。
//!
//! 线程模型：`resize`/`present` 全部在 winit 主事件循环线程（`Window` 的 draw/present
//! 均发生于主线程回调内）调用，满足 UIKit/Metal 主线程要求。objc2 的 `CAMetalLayer` 为
//! `MainThreadOnly`（`!Send`），而 core 的 `Window.surface: Box<dyn PresentSurface>` 要求
//! `Send`（`Window` 跨线程存在于 `Arc<Mutex<Window>>`）。故用 [`MainThreadLayer`] 做
//! `unsafe impl Send` 封装——见其 SAFETY 注释；驻留纹理与命令队列同理由 [`MainThreadGpu`] 封装。

use core::ffi::c_void;
use core::ptr::NonNull;

use huiyu_gui_core::common::perf;
use huiyu_gui_core::common::time_compat::Instant;
use huiyu_gui_core::window::window::{metal_resident_enabled, PresentSurface};
use huiyu_gui_graphics::render::{force_opaque_in_damage, upload_regions, DamageRect, Render};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_foundation::NSUInteger;
use objc2_metal::{
    MTLBlitCommandEncoder, MTLCommandBuffer, MTLCommandEncoder, MTLCommandQueue,
    MTLCreateSystemDefaultDevice, MTLDevice, MTLDrawable, MTLOrigin, MTLPixelFormat, MTLRegion,
    MTLSize, MTLStorageMode, MTLTexture, MTLTextureDescriptor, MTLTextureUsage,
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

/// 驻留纹理的缓冲份数。
///
/// 取 3 而不是 2：`CAMetalLayer.drawableCount` 默认 3，即最多 3 帧的 blit 可能在飞。驻留纹理是
/// **CPU 直写**的，Metal 的 hazard tracking 不覆盖 CPU 写——写某一张时必须确保它上一次被 blit 读取
/// 已经结束；份数与在飞深度同量级就不必额外插 fence 或等命令缓冲（多一张纹理换掉一次同步，
/// 1170×2532 约 11MB，值）。
const RESIDENT_BACKINGS: usize = 3;

/// Metal 命令队列 + 驻留纹理池的 `Send` 封装（口径同 [`MainThreadLayer`]）。
struct MainThreadGpu {
    /// 命令队列：驻留通路那条 blit 的载体。建队列失败 ⇒ `None`，整条驻留通路不可用、present 走直写。
    queue: Option<Retained<ProtocolObject<dyn MTLCommandQueue>>>,
    /// 驻留纹理池（[`RESIDENT_BACKINGS`] 份，逐帧轮换）；尺寸一变即整池重建。
    resident: Vec<Retained<ProtocolObject<dyn MTLTexture>>>,
    /// 本帧要写入的池内下标（轮换，防 CPU 写撞上了仍在飞的 blit 读）。
    idx: usize,
    /// 池内纹理的当前物理尺寸；与表面尺寸不符即重建。
    tex_size: (u32, u32),
    /// 池内容是否与 `cpu_buf` 等价。新建 / 重建后、或走过直写通路后为假 ⇒ 下一帧必须整幅上传。
    synced: bool,
}

// SAFETY: 同 [`MainThreadLayer`]——只在 winit 主事件循环线程触碰，且经 `Mutex` 独占。
unsafe impl Send for MainThreadGpu {}

/// iOS Metal 呈现表面。
pub struct MetalSurface {
    /// Metal 系统默认设备（`MTLDevice` 在 objc2 中声明为 `Send + Sync`）；建命令队列与驻留纹理都用它。
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    /// 挂在 `WinitView` backing layer 上的 Metal 子层。
    layer: MainThreadLayer,
    /// 命令队列 + 驻留纹理池（M102 · T3 驻留通路的 GPU 侧状态）。
    gpu: MainThreadGpu,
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

        // 队列建不出来只意味着驻留通路不可用（present 照旧整幅直写），不是建面失败的理由，
        // 故此处不 `?` 上抛——与「新路绝不成为丢帧/建窗失败源头」的总口径一致。
        let queue = device.newCommandQueue();

        Ok(Self {
            device,
            layer: MainThreadLayer(layer),
            gpu: MainThreadGpu {
                queue,
                resident: Vec::new(),
                idx: 0,
                tex_size: (0, 0),
                synced: false,
            },
            cpu_buf: vec![0u32; (pw as usize) * (ph as usize)],
            size: (pw, ph),
        })
    }

    /// 取回本帧该写的驻留纹理（池按需重建）；返 `None` = 驻留通路不可用，调用方走直写通路。
    fn resident_target(
        &mut self,
        width: u32,
        height: u32,
    ) -> Option<Retained<ProtocolObject<dyn MTLTexture>>> {
        if self.gpu.queue.is_none() {
            return None;
        }
        if self.gpu.tex_size != (width, height) || self.gpu.resident.len() != RESIDENT_BACKINGS {
            self.rebuild_resident(width, height)?;
        }
        let len = self.gpu.resident.len();
        let idx = self.gpu.idx % len;
        self.gpu.idx = (idx + 1) % len;
        self.gpu.resident.get(idx).cloned()
    }

    /// 重建驻留纹理池到 `width`×`height`（首帧 / 尺寸变化走这一条）。
    ///
    /// 任一张建不出来即整体返 `None`（池保持原样、下一帧重来），调用方退回直写通路。
    fn rebuild_resident(&mut self, width: u32, height: u32) -> Option<()> {
        // SAFETY: 宽高 > 0（present 入口已挡 0 尺寸）；BGRA8Unorm 与层的 `pixelFormat` 同款，
        //   故驻留纹理与 drawable 之间的 blit 是同格式拷贝；该类方法只构造一个描述符。
        let desc = unsafe {
            MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(
                MTLPixelFormat::BGRA8Unorm,
                width as NSUInteger,
                height as NSUInteger,
                false,
            )
        };
        // Shared 而非 Private：驻留纹理要承受 CPU `replaceRegion`，Private 没有 CPU 后备、该路径
        // 非法；iOS 全程统一内存，Shared 不会因此多付一次拷贝。
        desc.setStorageMode(MTLStorageMode::Shared);
        // Unknown（不声明用法）：本纹理只吃 CPU 写、只作 blit 源，从不进 shader 与渲染管线。
        // 声明用法是按声明收紧驱动校验，这里没有可换的收益（iOS 无损压缩那条只在采样时有用）。
        desc.setUsage(MTLTextureUsage::Unknown);
        let mut pool = Vec::with_capacity(RESIDENT_BACKINGS);
        for _ in 0..RESIDENT_BACKINGS {
            pool.push(self.device.newTextureWithDescriptor(&desc)?);
        }
        self.gpu.resident = pool;
        self.gpu.tex_size = (width, height);
        self.gpu.idx = 0;
        // 新纹理内容是未定义的：下一帧必须整幅上传。
        self.gpu.synced = false;
        Some(())
    }

    /// 把 CPU 缓冲的若干矩形搬进目标纹理（`rects = None` ⇒ 整幅一次）。
    ///
    /// `bytesPerRow` 恒按**源缓冲行宽** `width*4` 计，与矩形的左边界无关——`replaceRegion` 用它
    /// 索引源内存，这正是「能安全只搬一块」的依据，也是此处最容易写错的一格。
    fn upload(
        dst: &ProtocolObject<dyn MTLTexture>,
        buf: &mut [u32],
        width: u32,
        height: u32,
        rects: Option<&[DamageRect]>,
    ) {
        let whole = [DamageRect { x: 0, y: 0, width, height }];
        let list = rects.unwrap_or(&whole);
        let bytes_per_row = (width as usize) * 4;
        for r in list {
            if r.width == 0 || r.height == 0 {
                continue;
            }
            let region = MTLRegion {
                origin: MTLOrigin { x: r.x as NSUInteger, y: r.y as NSUInteger, z: 0 },
                size: MTLSize {
                    width: r.width as NSUInteger,
                    height: r.height as NSUInteger,
                    depth: 1,
                },
            };
            // SAFETY: 源指针落在 buf 内——偏移 (r.y*width + r.x)*4、每行 width*4 步长、行内
            //   r.width*4 字节，矩形已由 upload_regions 钳进 width×height，故末行末字节不越尾；
            //   BGRA8Unorm 与 u32 缓冲同布局；在主线程调用。
            unsafe {
                let off = (r.y as usize) * bytes_per_row + (r.x as usize) * 4;
                let src = buf.as_ptr().cast::<u8>().add(off).cast::<c_void>();
                let ptr = NonNull::new(src.cast_mut()).expect("ios: cpu_buf 指针不应为空");
                dst.replaceRegion_mipmapLevel_withBytes_bytesPerRow(
                    region,
                    0,
                    ptr,
                    bytes_per_row as NSUInteger,
                );
            }
        }
    }

    /// 整幅 blit 驻留纹理 → drawable 并提交；返 `false` = 未能提交，调用方须退回直写。
    fn blit_present(
        &self,
        src: &ProtocolObject<dyn MTLTexture>,
        dst: &ProtocolObject<dyn MTLTexture>,
        width: u32,
        height: u32,
        drawable: &ProtocolObject<dyn CAMetalDrawable>,
    ) -> bool {
        let Some(queue) = self.gpu.queue.as_ref() else {
            return false;
        };
        let Some(cb) = queue.commandBuffer() else {
            return false;
        };
        let Some(enc) = cb.blitCommandEncoder() else {
            return false;
        };
        // SAFETY: src 由调用方自驻留池 clone（本调用内存活）、dst 为 drawable 自持纹理；两者
        //   slice/level 恒 0（2D 单 mip）、尺寸为全幅且不超过任一纹理。
        unsafe {
            enc.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                src,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
                MTLSize {
                    width: width as NSUInteger,
                    height: height as NSUInteger,
                    depth: 1,
                },
                dst,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
            );
        }
        enc.endEncoding();
        // present 挂在命令缓冲上（而不是旧通路的 `[drawable present]`）：blit 与上屏同属一次提交，
        // Metal 因此保证 blit 完成后才上屏。`presentDrawable:` 收 `id<MTLDrawable>`，而
        // CAMetalDrawable 继承 MTLDrawable，ProtocolObject 可直接向上转型。
        let as_drawable: &ProtocolObject<dyn MTLDrawable> = ProtocolObject::from_ref(drawable);
        cb.presentDrawable(as_drawable);
        cb.commit();
        true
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
        // 尺寸变了 ⇒ 驻留池必然不同幅（下一帧在 resident_target 里重建），标脏以便整幅重传。
        self.gpu.synced = false;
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
            self.gpu.synced = false;
        }

        let perf_on = perf::enabled();
        let t0 = Instant::now();
        // 整幅光栅化到 CPU 缓冲（pixmap 累积式：非脏区沿用缓冲内既有像素）。
        render.render_to_buffer(&mut self.cpu_buf);
        let t1 = Instant::now();
        // 本帧无变化 → 跳过 present（不占用 drawable、不产生撕裂/闪烁）。
        let damage = render.take_present_damage();
        if matches!(damage, Some(ref rects) if rects.is_empty()) {
            return;
        }

        // u32 缓冲的 alpha 字节为 0（软渲产出 XRGB），BGRA8Unorm 会把 alpha=0 合成成全透明黑屏，
        // 故上传前把本帧实际写入像素的高位字节强制为 0xFF（不透明）。
        // C6（与 mac 侧同源后补齐 iOS）：旧实现每帧扫全幅；未脏区上一帧已补过、本帧也不重写，
        // 故只扫 damage。首帧 / resize 的 full damage（`None`）仍覆盖全幅，语义不变。
        match damage {
            Some(ref rects) => force_opaque_in_damage(&mut self.cpu_buf, w, h, rects),
            None => {
                for px in self.cpu_buf.iter_mut() {
                    *px |= 0xFF00_0000;
                }
            }
        }
        let t_fix = Instant::now();

        // 先取 drawable：占用失败即早退，此时驻留池尚未改动，`synced` 保持为真（不欠整幅重传）。
        let layer = &self.layer.0;
        let Some(drawable) = layer.nextDrawable() else {
            return;
        };
        let dtex = drawable.texture();
        let t_draw = Instant::now();

        // 驻留通路（环境变量已删除、产品档位恒关）：只把脏区搬进驻留纹理，再整幅 blit 到 drawable。
        // 仍需整幅 blit 是因为 drawable 内容未定义；`synced` 为假时按整幅上传（新池内容未定义）。
        let mut regions = 1usize;
        let mut resident_hit = false;
        let mut t_up = t_draw;
        if metal_resident_enabled() {
            if let Some(tex) = self.resident_target(w, h) {
                let rects =
                    if self.gpu.synced { upload_regions(damage.as_deref(), w, h) } else { None };
                Self::upload(&tex, &mut self.cpu_buf, w, h, rects.as_deref());
                self.gpu.synced = true;
                regions = rects.as_ref().map_or(1, Vec::len);
                t_up = Instant::now();
                resident_hit = self.blit_present(&tex, &dtex, w, h, &drawable);
            }
        }
        if !resident_hit {
            // 旧通路 / 新路降级：整幅直写 drawable 后 `[drawable present]`。驻留池这一帧没跟着写，
            // 就此失去与 cpu_buf 的等价性 ⇒ 下一帧若切回驻留通路必须整幅重传。
            self.gpu.synced = false;
            Self::upload(&dtex, &mut self.cpu_buf, w, h, None);
            t_up = Instant::now();
            // 提交 drawable 上屏。present 属 MTLDrawable（CAMetalDrawable 的父协议），此处按旧
            // 写法直接 msg_send：它没有命令缓冲参与，drawable 自持提交即可（与 blit 通路的
            // `presentDrawable:` 分属两种提交形态）。
            // SAFETY: drawable 为有效 MTLDrawable 对象，present 无参、主线程调用。
            unsafe {
                let _: () = msg_send![&*drawable, present];
            }
        }
        let end = Instant::now();

        if perf_on {
            // 分相口径（Roadmap M102 判据 1 的读数来源）：buffer_mut 恒 0（自持常驻 cpu_buf）；
            // raster_copy = render_to_buffer；alpha_fixup = C6 补 alpha；wait_drawable = nextDrawable
            // （`presentsWithTransaction(true)` 下会阻塞，是真机卡顿的独立嫌疑段）；
            // upload = CPU→纹理（驻留通路只搬脏区）；submit = blit 编码 + present + commit。
            perf::mark(
                "present.surface",
                (end - t0).as_micros(),
                &format!(
                    "buffer_mut=0us,raster_copy={}us,alpha_fixup={}us,wait_drawable={}us,upload={}us,submit={}us,buf={}x{},regions={},path={}[ios-metal]",
                    (t1 - t0).as_micros(),
                    (t_fix - t1).as_micros(),
                    (t_draw - t_fix).as_micros(),
                    (t_up - t_draw).as_micros(),
                    (end - t_up).as_micros(),
                    w,
                    h,
                    regions,
                    if resident_hit { "resident" } else { "direct" },
                ),
            );
        }
    }
}
