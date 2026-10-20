//! Web(wasm) 专属呈现表面：直接驱动 `<canvas>` 2D 上下文，替代桌面/Android 的
//! [`SoftbufferSurface`] 在 web 上的角色。
//!
//! 为什么不用 softbuffer 的 web 后端：其 `present_with_damage` 取所有脏矩形的
//! **并集包围盒**，每次 present 都新建一块 `union_w*union_h*4` 字节的 `Vec` 做逐像素
//! 位移转换，再对每个子矩形 `putImageData`。交互帧的脏区往往是**分散的小矩形**
//! （几个按钮/悬停态），并集包围盒却常常横跨大半屏 → 白白转换+上传一大片，且每帧
//! 一次大块堆分配。本实现改为：
//! - **逐矩形**（面积之和）转换上传，分散小脏区只刷各自小块；
//! - 复用一块持久 `scratch: Vec<u8>` 做 RGBA 暂存（`resize` 到当前矩形所需，不逐帧新建）；
//! - 自带持久 `pixels: Vec<u32>` 后备缓冲（跨帧保留上一帧画面，增量帧 render_to_buffer
//!   只覆写脏区，其余像素沿用），语义与 softbuffer 的内部 buffer 一致。
//!
//! `Render` trait 只吃 `&mut [u32]`（不耦合 softbuffer 类型），故本 surface 完全自洽、
//! 无需改 core。缩放/尺寸契约由 core `Window::resize_surface` 统一驱动（`surface.resize`
//! 与 `render.resize` 同尺寸、`render_to_buffer` 切片长度 = `width*height`）。
//!
//! 像素字节序：core 渲染写入的是 `0x00RRGGBB`（tiny-skia `render_to_buffer` 约定），
//! 与 softbuffer web 后端一致地转成 RGBA（`R=p>>16, G=p>>8, B=p&0xFF, A=255`）。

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
    /// 持久像素后备（`0x00RRGGBB`，长度 = `width*height`）。跨帧保留上一帧画面。
    pixels: Vec<u32>,
    /// RGBA 暂存（逐矩形转换上传时复用，避免每帧堆分配）。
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
            pixels: Vec::new(),
            scratch: Vec::new(),
            width: 0,
            height: 0,
            presented: false,
        }
    }

    /// 把一个物理像素矩形从 `pixels`（`0x00RRGGBB`）转成 RGBA 并 `putImageData` 到 canvas。
    /// 越界自动裁剪；面积为 0 直接返回。`scratch` 按需 `resize`、复用，不逐帧新建。
    fn upload_rect(&mut self, rect: &DamageRect) {
        let w = self.width;
        let h = self.height;
        // 裁剪到缓冲边界（core 已 clamp，这里再兜底防越界 panic）。
        let x = rect.x.min(w) as usize;
        let y = rect.y.min(h) as usize;
        let rw = rect.width.min(w.saturating_sub(rect.x)) as usize;
        let rh = rect.height.min(h.saturating_sub(rect.y)) as usize;
        if rw == 0 || rh == 0 {
            return;
        }

        let need = rw * rh * 4;
        self.scratch.clear();
        self.scratch.resize(need, 0);
        // 逐行把 u32(0x00RRGGBB) 拆成 RGBA 字节写入 scratch（行主序、stride=rw）。
        for row in 0..rh {
            let base = (y + row) * w as usize + x;
            let src = &self.pixels[base..base + rw];
            let doff = row * rw * 4;
            for (i, &p) in src.iter().enumerate() {
                let o = doff + i * 4;
                self.scratch[o] = (p >> 16) as u8; // R
                self.scratch[o + 1] = (p >> 8) as u8; // G
                self.scratch[o + 2] = p as u8; // B
                self.scratch[o + 3] = 255; // A（画布不透明）
            }
        }

        // ImageData 单参构造：宽 = rw，高由字节数/(4*rw) 推得 = rh。
        let data = match ImageData::new_with_u8_clamped_array(Clamped(&self.scratch), rw as u32) {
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
        self.pixels
            .resize(width as usize * height as usize, 0xFF00_0000);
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
        // 把渲染结果按脏区写入持久后备缓冲（增量帧只覆写变化矩形，其余沿用上一帧）。
        render.render_to_buffer(&mut self.pixels);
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
            None => {
                let (w, h) = (self.width, self.height);
                self.upload_rect(&DamageRect {
                    x: 0,
                    y: 0,
                    width: w,
                    height: h,
                });
            }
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
