//! Web(wasm) 专属呈现表面：直接驱动 `<canvas>` 2D 上下文，替代桌面/Android 的
//! [`SoftbufferSurface`] 在 web 上的角色。
//!
//! 为什么不用 softbuffer 的 web 后端：其 `present_with_damage` 取所有脏矩形的
//! **并集包围盒**，每次 present 都新建一块 `union_w*union_h*4` 字节的 `Vec` 做逐像素
//! 位移转换，再对每个子矩形 `putImageData`。交互帧的脏区往往是**分散的小矩形**
//! （几个按钮/悬停态），并集包围盒却常常横跨大半屏 → 白白转换+上传一大片，且每帧
//! 一次大块堆分配。本实现三点改动：
//! - **零拷贝取帧**：像素走 [`Render::present_rgba`]，渲染器（tiny-skia）把它的 pixmap
//!   本体直接交出，本表面不再持有任何全幅中转缓冲（旧版是一块常驻 `width*height*4`
//!   的 `rgba` 后备 + 每帧一次整幅 memcpy）；
//! - **常驻全屏 [`ImageData`] + 原位写入**：pixmap 与本表面的 ImageData 的 stride 都是
//!   `width*4`，故脏区行**原位**写入即可，无需再按矩形宽度压缩到 scratch；写 JS 侧只走
//!   `TypedArray.set`（[`Uint8ClampedArray::copy_from`]），不再逐帧新建 `ImageData`
//!   ——全帧提交时那是 8MB 的 JS 堆分配 + 逐字节 clamp；
//! - **逐矩形提交**：用 `putImageData` 的 dirty 参数只刷各脏区，分散小块不会被并集放大。
//!
//! `PresentSurface` 的尺寸契约由 core `Window::resize_surface` 统一驱动
//! （`surface.resize` 与 `render.resize` 同尺寸）。脏区契约与桌面 present 同源：
//! `present_rgba` 交出的 `damage` = `Some(空)=跳过 / Some(rects)=逐矩形 / None=整幅`；
//! 首帧/resize 后由本表面调 `force_full_damage` 走整幅提交。

use huiyu_gui_core::window::window::PresentSurface;
use huiyu_gui_graphics::render::{DamageRect, Render};
use js_sys::Uint8ClampedArray;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

// web_sys 的 `ImageData::data()` 签名是 `Clamped<Vec<u8>>`——把整幅像素**拷出**到 Rust，
// 拿不到可写的 JS 侧引用，无法实现「常驻 ImageData + 原位增量写入」。
// 此处按同一 JS 类补声明一个返回活视图（`Uint8ClampedArray`）的 getter：写它就写
// ImageData 的内部缓冲，随后的 `putImageData` 才能看到本帧新像素。
#[wasm_bindgen]
unsafe extern "C" {
    /// `ImageData` 的等价句柄类型（与 `web_sys::ImageData` 是同一个 JS 对象，经
    /// `unchecked_ref` 互转）。
    type ImageDataHandle;

    #[wasm_bindgen(method, getter, js_name = data)]
    fn data(this: &ImageDataHandle) -> Uint8ClampedArray;
}

/// 取 `ImageData` 的可写像素视图（长度 = `width*height*4`）。
fn pixels_of(img: &ImageData) -> Uint8ClampedArray {
    img.unchecked_ref::<ImageDataHandle>().data()
}

/// 把 wasm 线性内存中的 `[start, end)` 字节写入 JS 侧 `data` 的同一区间。
///
/// 两侧本就是同尺寸、同起点的 RGBA 行带（stride 均为 `width*4`），故偏移原样复用。
/// `copy_from` 编译成 `new Uint8Array(buf, off, len).set(src)`——一次 native memcpy，
/// 没有逐元素装箱/clamp；越界一律静默丢弃（宁可少刷一块，也不 panic 拖垮整个事件循环）。
fn write_rows(data: &Uint8ClampedArray, px: &[u8], start: usize, end: usize) {
    if start >= end || end > px.len() || end > data.length() as usize {
        return;
    }
    data.subarray(start as u32, end as u32).copy_from(&px[start..end]);
}

/// web `<canvas>` 呈现表面。
pub struct WebCanvasSurface {
    /// 目标 canvas 元素（尺寸/上传都写它）。
    canvas: HtmlCanvasElement,
    /// 缓存的 2D 上下文（避免每帧再 `get_context`）。
    ctx: CanvasRenderingContext2d,
    /// 常驻全屏 `ImageData`：始终镜像**最近一帧已提交的画面**。每帧只把脏区行原位
    /// 写入，再按脏区 `putImageData`；resize 后置空，下次 present 重新按新尺寸创建。
    img: Option<ImageData>,
    /// 当前物理宽（0 表示尚未 resize）。
    width: u32,
    /// 当前物理高（0 表示尚未 resize）。
    height: u32,
    /// 是否已至少提交过一帧（充当 softbuffer 的 `age()==1` 角色：首帧/resize 后置 false，
    /// 令下一次 present 走 `force_full_damage` 整幅提交）。
    presented: bool,
}

impl WebCanvasSurface {
    /// 由 winit 窗口的 canvas 元素构建（解析一次 2D 上下文并缓存）。
    pub fn new(canvas: HtmlCanvasElement) -> Self {
        let ctx: CanvasRenderingContext2d = canvas
            .get_context("2d")
            .ok()
            .flatten()
            .expect("wasm: 无法获取 canvas 的 2d 上下文")
            .dyn_into()
            .expect("wasm: getContext('2d') 未返回 CanvasRenderingContext2d");
        Self {
            canvas,
            ctx,
            img: None,
            width: 0,
            height: 0,
            presented: false,
        }
    }

    /// 取（必要时按当前尺寸重建）常驻 `ImageData`。重建只发生在首帧/resize，代价是一次
    /// `createImageData`；此后每帧只增量写入，不再有逐帧大块 JS 分配与 GC 压力。
    fn frame_image(&mut self, width: u32, height: u32) -> Option<ImageData> {
        let stale = match &self.img {
            Some(i) => i.width() != width || i.height() != height,
            None => true,
        };
        if stale {
            self.img = match self
                .ctx
                .create_image_data_with_sw_and_sh(width as f64, height as f64)
            {
                Ok(d) => Some(d),
                Err(e) => {
                    tracing::warn!("wasm present: createImageData 失败 {e:?}");
                    None
                }
            };
        }
        self.img.clone()
    }

    /// 整幅提交：把交出的像素一次性写入常驻 ImageData，再全量 `putImageData`。
    /// 返回是否真的提交成功（失败时调用方须保持「未提交」状态，下帧继续走整幅）。
    fn upload_full(&mut self, px: &[u8], width: u32, height: u32) -> bool {
        if width != self.width || height != self.height {
            // 渲染器与 surface 尺寸不一致（resize 时序异常）：本帧放弃，resize 后会有整幅帧。
            tracing::warn!("wasm present: 渲染尺寸 {width}x{height} 与 canvas 尺寸不符");
            return false;
        }
        let Some(img) = self.frame_image(width, height) else {
            return false;
        };
        write_rows(&pixels_of(&img), px, 0, px.len());
        if let Err(e) = self.ctx.put_image_data(&img, 0.0, 0.0) {
            tracing::warn!("wasm present: 整幅 putImageData 失败 {e:?}");
            return false;
        }
        true
    }

    /// 逐矩形提交：先把各脏区行原位写入常驻 ImageData，再对每个矩形按 dirty 区域上传。
    fn upload_rects(&mut self, px: &[u8], width: u32, height: u32, rects: &[DamageRect]) -> bool {
        if width != self.width || height != self.height {
            tracing::warn!("wasm present: 渲染尺寸 {width}x{height} 与 canvas 尺寸不符");
            return false;
        }
        let Some(img) = self.frame_image(width, height) else {
            return false;
        };
        let data = pixels_of(&img);
        let stride = width as usize * 4;
        let w_px = width as usize;
        let h_px = height as usize;
        // 1) 写入 ImageData。整行带（脏区横贯整幅，滚动帧的常见形态）合并成一次连续拷贝，
        //    其余按行拷贝——两侧 stride 相同，偏移原样复用。
        for r in rects {
            let (rx, ry, rw, rh) = (r.x as usize, r.y as usize, r.width as usize, r.height as usize);
            if rw == 0 || rh == 0 || rx + rw > w_px || ry + rh > h_px {
                continue;
            }
            if rx == 0 && rw == w_px {
                write_rows(&data, px, ry * stride, (ry + rh) * stride);
            } else {
                for row in 0..rh {
                    let off = (ry + row) * stride + rx * 4;
                    write_rows(&data, px, off, off + rw * 4);
                }
            }
        }
        // 2) 逐矩形上传：dirty 参数只刷各自小块，避免并集包围盒把小脏区放大成大块传输。
        for r in rects {
            if let Err(e) = self
                .ctx
                .put_image_data_with_dirty_x_and_dirty_y_and_dirty_width_and_dirty_height(
                    &img,
                    0.0,
                    0.0,
                    r.x as f64,
                    r.y as f64,
                    r.width as f64,
                    r.height as f64,
                )
            {
                tracing::warn!("wasm present: putImageData 失败 {e:?}");
                return false;
            }
        }
        true
    }
}

impl PresentSurface for WebCanvasSurface {
    fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        // 尺寸变化：canvas 后备缓冲重设（浏览器随之清空画布），旧像素与旧 ImageData 作废。
        self.canvas.set_width(width);
        self.canvas.set_height(height);
        self.width = width;
        self.height = height;
        self.img = None;
        self.presented = false;
    }

    fn present(&mut self, render: &mut dyn Render) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        // 首帧 / resize 后：目标画面不可复用，告知渲染层本帧整幅交出并全量提交。
        if !self.presented {
            render.force_full_damage();
        }
        // 零拷贝：`px` 即渲染器内部 pixmap 的当前帧（预乘 RGBA8，stride = width*4），
        // 仅在本次回调期间有效——写入 ImageData 必须在此完成，不得跨帧持有。
        let mut committed = false;
        render.present_rgba(&mut |px, w, h, damage| match damage {
            // Some(空)：本帧无变化（空闲帧），canvas 已持有上一帧画面，跳过提交。
            Some(rects) if rects.is_empty() => committed = true,
            // Some(rects)：逐矩形局部上传。
            Some(rects) => committed = self.upload_rects(px, w, h, &rects),
            // None：全量提交（整幅变化 / 脏区过多 / 画面不可复用）。
            None => committed = self.upload_full(px, w, h),
        });
        // 只在真提交后置位：尺寸不符/上传失败下保持 false，下一帧仍强制整幅提交，
        // 避免被跳过的帧之后长期只按脏区增量上传（canvas 上是旧画面）。
        self.presented = committed;
    }
}

/// 单线程 wasm（非 atomics）下 JS 引用类型可安全跨"线程"（本就没有线程）传递，
/// 与 softbuffer 的 web 后端满足同一 `Send` 约束同源，故此处显式补 `Send`。
///
/// 本模块仅在 `wasm32` 目标编译（见 lib.rs 的 `#[cfg(target_arch = "wasm32")]` 门控），
/// 该目标无真正的多线程，满足 `PresentSurface: Send` 是安全的。
unsafe impl Send for WebCanvasSurface {}
