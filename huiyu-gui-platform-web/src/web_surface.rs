//! Web(wasm) 专属呈现表面：直接驱动 `<canvas>` 2D 上下文，替代桌面/Android 的
//! [`SoftbufferSurface`] 在 web 上的角色。
//!
//! 为什么不用 softbuffer 的 web 后端：其 `present_with_damage` 取所有脏矩形的
//! **并集包围盒**，每次 present 都新建一块 `union_w*union_h*4` 字节的 `Vec` 做逐像素
//! 位移转换，再对每个子矩形 `putImageData`。交互帧的脏区往往是**分散的小矩形**
//! （几个按钮/悬停态），并集包围盒却常常横跨大半屏 → 白白转换+上传一大片，且每帧
//! 一次大块堆分配。本实现改为：
//! - **逐矩形**（面积之和）上传，分散小脏区只刷各自小块；
//! - 像素走 [`Render::render_to_buffer_rgba`]：渲染器（tiny-skia）的 pixmap 本就是
//!   RGBA8 字节，脏区**按行 memcpy** 进持久后备缓冲，上传时再按行拷入 `scratch`——
//!   全程无逐像素移位转换（旧 u32 `render_to_buffer` 路径要 RGBA→0RGB→RGBA 两道重排）；
//! - 复用持久 `rgba` / `scratch: Vec<u8>`（容量按需增长，不逐帧新建堆分配）。
//!
//! `PresentSurface` 的尺寸契约由 core `Window::resize_surface` 统一驱动
//! （`surface.resize` 与 `render.resize` 同尺寸、RGBA 缓冲长度 = `width*height*4`）。
//! 脏区契约与桌面 present 同源：`take_present_damage()` →
//! `Some(空)=跳过 / Some(rects)=逐矩形 / None=整幅`；首帧/resize 后 `force_full_damage`。

use huiyu_gui_core::window::window::PresentSurface;
use huiyu_gui_graphics::render::{DamageRect, Render};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, ImageData};

/// web `<canvas>` 呈现表面。
pub struct WebCanvasSurface {
    /// 目标 canvas 元素（尺寸/上传都写它）。
    canvas: HtmlCanvasElement,
    /// 缓存的 2D 上下文（避免每帧再 `get_context`）。
    ctx: CanvasRenderingContext2d,
    /// 持久 RGBA8 后备（stride = width*4，长度 = width*height*4）。跨帧保留上一帧
    /// 画面（增量帧渲染器只覆写脏区行，其余沿用），语义与旧 u32 后备一致。
    rgba: Vec<u8>,
    /// 单矩形 RGBA 打包暂存（把后备中 stride=width 的脏区行压成 ImageData 要求的
    /// stride=rect.width 连续行；复用容量，不逐帧新建）。
    scratch: Vec<u8>,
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
            rgba: Vec::new(),
            scratch: Vec::new(),
            width: 0,
            height: 0,
            presented: false,
        }
    }

    /// 把一个物理像素矩形从 RGBA 后备按行拷入 `scratch` 并 `putImageData` 到 canvas。
    /// 越界自动裁剪；面积为 0 直接返回。
    fn upload_rect(&mut self, rect: &DamageRect) {
        let w = self.width as usize;
        let h = self.height as usize;
        // 裁剪到缓冲边界（渲染层已 clamp，这里再兜底防越界 panic）。
        let x = (rect.x as usize).min(w);
        let y = (rect.y as usize).min(h);
        let rw = (rect.width as usize).min(w.saturating_sub(x));
        let rh = (rect.height as usize).min(h.saturating_sub(y));
        if rw == 0 || rh == 0 {
            return;
        }

        let need = rw * rh * 4;
        self.scratch.clear();
        self.scratch.resize(need, 0);
        // 逐行 memcpy：后备行 [x, x+rw) → scratch 连续行（无逐像素转换）。
        for row in 0..rh {
            let src = ((y + row) * w + x) * 4..((y + row) * w + x + rw) * 4;
            let dst_off = row * rw * 4;
            self.scratch[dst_off..dst_off + rw * 4].copy_from_slice(&self.rgba[src]);
        }

        // ImageData 单参构造：宽 = rw，高由字节数/(4*rw) 推得 = rh。
        let data = match ImageData::new_with_u8_clamped_array(Clamped(&self.scratch[..need]), rw as u32) {
            Ok(d) => d,
            Err(e) => {
                tracing::warn!("wasm present: ImageData 构造失败 {e:?}");
                return;
            }
        };
        if let Err(e) = self.ctx.put_image_data(&data, x as f64, y as f64) {
            tracing::warn!("wasm present: putImageData 失败 {e:?}");
        }
    }

    /// 整幅提交：后备本身就是紧凑 RGBA 帧（stride=width），直接构造全屏 ImageData 上传。
    fn upload_full(&mut self) {
        let w = self.width as usize;
        let len = w * self.height as usize * 4;
        if self.rgba.len() < len {
            return;
        }
        let data = match ImageData::new_with_u8_clamped_array(Clamped(&self.rgba[..len]), w as u32) {
            Ok(d) => d,
            Err(e) => {
                tracing::warn!("wasm present: 整幅 ImageData 构造失败 {e:?}");
                return;
            }
        };
        if let Err(e) = self.ctx.put_image_data(&data, 0.0, 0.0) {
            tracing::warn!("wasm present: 整幅 putImageData 失败 {e:?}");
        }
    }
}

impl PresentSurface for WebCanvasSurface {
    fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        // 尺寸变化：canvas 后备缓冲重设（浏览器随之清空画布），旧像素作废。
        self.canvas.set_width(width);
        self.canvas.set_height(height);
        self.width = width;
        self.height = height;
        self.rgba
            .resize(width as usize * height as usize * 4, 0);
        self.presented = false;
    }

    fn present(&mut self, render: &mut dyn Render) {
        if self.width == 0 || self.height == 0 {
            return;
        }
        // 首帧 / resize 后：目标画面不可复用，告知渲染层本帧整幅拷贝并全量提交。
        if !self.presented {
            render.force_full_damage();
        }
        // RGBA 直通：渲染器把脏区行 memcpy 进持久后备（其余沿用上一帧），无逐像素重排。
        render.render_to_buffer_rgba(&mut self.rgba);
        match render.take_present_damage() {
            // Some(空)：本帧无变化（空闲帧），canvas 已持有上一帧画面，跳过提交。
            Some(rects) if rects.is_empty() => {}
            // Some(rects)：逐矩形局部上传。
            Some(rects) => {
                for r in &rects {
                    self.upload_rect(r);
                }
            }
            // None：全量提交（整幅变化 / 脏区过多 / 画面不可复用）。
            None => self.upload_full(),
        }
        self.presented = true;
    }
}

/// 单线程 wasm（非 atomics）下 JS 引用类型可安全跨"线程"（本就没有线程）传递，
/// 与 softbuffer 的 web 后端满足同一 `Send` 约束同源，故此处显式补 `Send`。
///
/// 本模块仅在 `wasm32` 目标编译（见 lib.rs 的 `#[cfg(target_arch = "wasm32")]` 门控），
/// 该目标无真正的多线程，满足 `PresentSurface: Send` 是安全的。
unsafe impl Send for WebCanvasSurface {}
