//! Android 专属呈现表面：直接锁 `ANativeWindow` 后备缓冲，把 tiny-skia 的预乘 RGBA
//! pixmap 拷进去，替代 core 的 `SoftbufferSurface`。
//!
//! 为什么不用 softbuffer 的 android 后端（`softbuffer-0.4.8/src/backends/android.rs`）：
//! - `Buffer::age()` 恒返回 `0`（实现就是 `fn age(&self) -> u8 { 0 }`），而 core 的
//!   `SoftbufferSurface::present` 以 `age() != 1` 判定「缓冲不含上一帧」，于是**每帧**
//!   都 `force_full_damage()`：滚动帧只补绘一条几十行的窄带，也必须整幅拷贝；
//! - `buffer_mut()` 每帧 `vec![0; w*h]` 重新分配并清零一块全幅 32bpp 缓冲；
//! - `present()` 逐像素 `to_le_bytes()` 后 4 次单字节写（上游注释自认 pretty slow），
//!   而我们这边还先做了一次整幅 RGBA8 → 0RGB 转换（`Render::render_to_buffer` 全量分支）。
//!   1080×2400 在桌面基准实测这条链路固定成本 ≈ 5.4ms/帧（手机 CPU 上成倍），与画面复杂度
//!   无关——这就是「全部组件」这类长页面滚动不跟手的直接原因。
//!
//! 本实现三点改动：
//! - **零拷贝取帧**：像素走 [`Render::present_rgba`]，渲染器把 pixmap 本体直接交出，
//!   不再经 `render_to_buffer` 的 u32 中转，也没有逐帧全幅分配；
//! - **整幅一次拷贝**：tiny-skia 的 pixmap 是预乘 RGBA8、stride = `width*4`，与 Android
//!   `R8G8B8A8_UNORM` 窗口缓冲的字节序完全一致（都是 R,G,B,A），锁到缓冲后按行
//!   `copy_nonoverlapping` 即可（stride 等于宽度时整块一次），省掉两次整幅遍历；
//!   预乘 alpha 也正是 SurfaceFlinger 期望的形式，透明窗口无需额外处理；
//! - **每次 present 现取 ANativeWindow**：Activity 暂停/恢复会换新的 `ANativeWindow`，
//!   缓存的指针会失效；改为每帧从 winit 窗口句柄重新取（一次引用计数增删，代价可忽略），
//!   并在指针或尺寸变化时重设缓冲几何（新 surface 的默认格式通常是 16bpp，不重设就写错）。
//!
//! 为什么不按脏区只拷变化的行：`ANativeWindow` 没有 buffer age 查询，锁到的可能是队列里
//! 任意一张缓冲（典型双缓冲即两帧前的内容），只写本帧脏区会让其余像素停留在旧帧。故每次
//! 都写满整幅——softbuffer 忽略 `present_with_damage` 也是同一原因。
//!
//! `PresentSurface` 的尺寸契约由 core `Window::resize_surface` 统一驱动；脏区契约与桌面
//! present 同源：`present_rgba` 交出的 `damage` = `Some(空)=跳过 / Some(rects) / None`。

use std::ptr;
use std::sync::Arc;

use huiyu_gui_graphics::render::{PresentSurface, Render};
use ndk::hardware_buffer_format::HardwareBufferFormat;
use ndk::native_window::NativeWindow;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tracing::{debug, error};
use winit::window::Window as WinitWindow;

/// 已生效的缓冲几何：`ANativeWindow` 指针 + 物理宽高。
///
/// 三者任一变化（新 surface、窗口缩放）都必须重设缓冲几何：`ANativeWindow` 的默认格式
/// 通常是 `R5G6B5`（16bpp），尺寸变化也会重建缓冲队列。
#[derive(Clone, Copy, PartialEq, Eq)]
struct Geometry {
    /// `ANativeWindow` 指针值（仅作身份比对，不解引用）。
    window: usize,
    width: u32,
    height: u32,
}

/// 跨 present 保留的少量状态（全部按「当前窗口」判定，窗口一变即失效）。
#[derive(Default)]
struct State {
    /// 生效中的缓冲几何；`None` 表示下次 present 需重设。
    geometry: Option<Geometry>,
    /// 已成功整幅写入过像素的窗口指针：用于「新 surface 首帧必须整幅交出」判定。
    written: Option<usize>,
}

/// Android 原生呈现面。
pub struct AndroidSurface {
    /// winit 窗口：每帧据此取**当前**的 `ANativeWindow`（见模块注释）。
    window: Arc<WinitWindow>,
    /// present 之间的少量缓存状态。
    state: State,
}

impl AndroidSurface {
    /// 由 winit 窗口构建（取句柄延后到 present，此处不会失败）。
    pub fn new(window: Arc<WinitWindow>) -> Self {
        Self { window, state: State::default() }
    }

    /// 取当前 `ANativeWindow` 的独立引用（`clone_from_ptr` 自增引用计数）。
    ///
    /// 不缓存指针：winit 的 `window_handle()` 每次都向 android-activity 取当前 surface
    /// 的窗口（`AndroidApp::native_window()` 返回已 acquire 的克隆），故 Activity
    /// 暂停/恢复换 surface 后这里自然拿到新指针，不会持有失效句柄。
    fn native_window(&self) -> Option<NativeWindow> {
        let handle = match self.window.window_handle() {
            Ok(handle) => handle,
            Err(e) => {
                // 暂停期间（Suspended 之后）本来就没有窗口：静默跳过本帧。
                debug!("android present: 取窗口句柄失败 {e:?}，跳过本帧");
                return None;
            }
        };
        match handle.as_raw() {
            RawWindowHandle::AndroidNdk(ndk_handle) => {
                // SAFETY: 句柄来自 winit/AndroidApp，指向当前 surface 的 ANativeWindow；
                // 该对象在此后至少存活到 surface 销毁，clone_from_ptr 又额外持有一个引用，
                // 故不受 `handle` 借用生命周期约束。
                Some(unsafe { NativeWindow::clone_from_ptr(ndk_handle.a_native_window.cast()) })
            }
            other => {
                error!("android present: 非 Android NDK 窗口句柄 {other:?}");
                None
            }
        }
    }
}

/// 确保窗口缓冲几何为 `width × height`、`RGBA_8888`（32bpp）。
fn ensure_geometry(native: &NativeWindow, state: &mut State, width: u32, height: u32) -> bool {
    let key = Geometry { window: native.ptr().as_ptr() as usize, width, height };
    if state.geometry == Some(key) {
        return true;
    }
    match native.set_buffers_geometry(
        width as i32,
        height as i32,
        Some(HardwareBufferFormat::R8G8B8A8_UNORM),
    ) {
        Ok(()) => {
            state.geometry = Some(key);
            true
        }
        Err(e) => {
            error!("android present: set_buffers_geometry({width}x{height}) 失败 {e:?}");
            state.geometry = None;
            false
        }
    }
}

/// 把一帧预乘 RGBA8 像素整幅写入锁定的窗口缓冲，guard 析构即 `unlockAndPost`。
///
/// 返回是否已写入。false 表示本帧放弃（格式/尺寸/地址异常）：锁到的缓冲会原样提交回去，
/// 窗口可能短暂显示旧帧，下一帧会重设几何并整幅重写纠正（异常极其罕见，不值得引入额外状态）。
fn write_frame(native: &NativeWindow, state: &mut State, px: &[u8], width: u32, height: u32) -> bool {
    let mut guard = match native.lock(None) {
        Ok(guard) => guard,
        Err(e) => {
            // surface 已被销毁/断开：让几何缓存失效，恢复后第一帧会重设并整幅写入。
            debug!("android present: lock 失败 {e:?}，跳过本帧");
            state.geometry = None;
            state.written = None;
            return false;
        }
    };
    // 只接受 32bpp 的 RGBA/RGBX 两种格式（与 softbuffer android 后端同一白名单）。
    // `bytes_per_pixel() == 4` 不够精确：R10G10B10A2 也是 4 字节，但字节布局不同。
    let format = guard.format();
    if !matches!(
        format,
        HardwareBufferFormat::R8G8B8A8_UNORM | HardwareBufferFormat::R8G8B8X8_UNORM
    ) {
        error!("android present: 缓冲格式 {format:?} 非 RGBA/RGBX 8888，跳过本帧");
        // 几何缓存与「已写入」标记一并作废：下帧重设几何并整幅重写（指针被复用的新 surface
        // 会落到这里，不能让下一帧因为「已写过」而走无变化早退）。
        state.geometry = None;
        state.written = None;
        return false;
    }
    let (buf_w, buf_h, stride) = (guard.width(), guard.height(), guard.stride());
    let (cols, rows) = ((width as usize).min(buf_w), (height as usize).min(buf_h));
    let src_stride = width as usize * 4;
    if cols == 0 || rows == 0 || px.len() < width as usize * height as usize * 4 {
        return false;
    }
    if cols != width as usize || rows != height as usize {
        // 几何尚未跟到窗口（resize 时序）：按交集拷贝，避免越界写。
        debug!("android present: 缓冲 {buf_w}x{buf_h} 与渲染尺寸 {width}x{height} 不符，按交集写入");
    }
    let dst = guard.bits() as *mut u8;
    if dst.is_null() {
        error!("android present: 锁定的缓冲无像素地址");
        return false;
    }
    // SAFETY: `bits()` 指向 stride*height*bytes_per_pixel 字节的可写缓冲（ndk 文档保证），
    // 下面写入的行数/列数均不超过该范围；`px` 是同一帧的 pixmap，长度已按宽高校验。
    unsafe {
        if stride == width as usize && cols == width as usize && rows == height as usize {
            // 绝大多数情况：stride 与宽度一致，整块一次拷贝（比逐行快一倍以上）。
            ptr::copy_nonoverlapping(px.as_ptr(), dst, cols * rows * 4);
        } else {
            for row in 0..rows {
                ptr::copy_nonoverlapping(
                    px.as_ptr().add(row * src_stride),
                    dst.add(row * stride * 4),
                    cols * 4,
                );
            }
        }
    }
    true
}

impl PresentSurface for AndroidSurface {
    fn resize(&mut self, _width: u32, _height: u32) {
        // 缓冲几何在 present 时按渲染器实际交出的尺寸设置（见 ensure_geometry）。
        // 此处只需让缓存失效，保证窗口缩放后一定重设几何并重建缓冲队列。
        self.state.geometry = None;
        self.state.written = None;
    }

    fn present(&mut self, render: &mut dyn Render) {
        let Some(native) = self.native_window() else {
            return;
        };
        let key = native.ptr().as_ptr() as usize;
        // 新 surface / 首帧：窗口缓冲里没有本帧像素，不能走「无变化跳过」的早退，
        // 否则画面会停在空白（活动恢复后尤其明显）。
        if self.state.written != Some(key) {
            render.force_full_damage();
        }
        // 像素只在回调期间有效（下一帧会被渲染器改写），锁-写-解锁全部在回调内完成。
        let state = &mut self.state;
        let mut written = false;
        render.present_rgba(&mut |px, w, h, _damage| {
            // `Some(空)`：本帧无变化，窗口缓冲已持有上一帧画面——不锁、不提交。
            if px.is_empty() || w == 0 || h == 0 || !ensure_geometry(&native, state, w, h) {
                return;
            }
            written = write_frame(&native, state, px, w, h);
        });
        if written {
            state.written = Some(key);
        }
    }
}
