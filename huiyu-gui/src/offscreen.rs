//! 离屏光栅化：不建窗、不进组件树，把一段 `Canvas` 绘制指令直接画成位图。
//!
//! 适合「报告 / 缩略图 / 分享图 / 静态层预热」这类**没有窗口也要出图**的场景：调用方照常用
//! `Canvas` 的绘图原语排版（与屏上同一套 API、同一套坐标约定），本模块负责渲染器的创建、
//! 伸缩因子、`render → flush → readback` 三步与缓冲区分配。
//!
//! 在此之前的写法是业务自己拼 `TinySkiaRender::new` + `set_scale_factor` + `flush_shapes` +
//! `render_to_buffer_rgba`（ecg-mis 的报告出图），样板长、顺序易错，且把「桌面默认 CPU 后端」
//! 这个实现细节钉进了业务代码（`advice.md` §68 建议 4）。收进框架后业务只表达「画什么、多大」。
//!
//! 平台边界：本模块依赖 `tiny-skia` 软渲后端（`feature = "tiny-skia"`，桌面 / Android / iOS 默认；
//! Web 走 GPU 直出时该依赖不在图里，模块随之不存在）。要跨后端一致，可后续在此加 GPU readback
//! 回退——接口不变，只换内部实现。

use huiyu_gui_core::component::widget::canvas::Canvas;
use huiyu_gui_core::component::widget::widget_trait::Widget;
use huiyu_gui_graphics::render::Render;
use huiyu_gui_render_tiny_skia::TinySkiaRender;

/// 一次离屏光栅化的产物。
#[derive(Debug, Clone)]
pub struct OffscreenFrame {
    /// 位图宽（物理像素 = 逻辑宽 × 伸缩因子）
    pub width: u32,
    /// 位图高（物理像素）
    pub height: u32,
    /// 非预乘 RGBA8：每像素 4 字节、行序自上而下、无行对齐填充。
    ///
    /// 之所以是「非预乘」：`Render::render_to_buffer_rgba` 的默认实现把 alpha 一律写死 255
    /// （它只是 `render_to_buffer` 的 u32→字节重排），故三个颜色通道就是最终色，可直接取用。
    /// 前提是画布第一笔先铺满不透明底色——半透明叠加在 `alpha = 255` 的读回里会被当作已合成。
    pub rgba: Vec<u8>,
}

impl OffscreenFrame {
    /// 取 RGB 三通道（丢掉 alpha）。整页不透明时即为最终色，可直接喂 PNG / JPEG 编码器。
    pub fn into_rgb(self) -> Vec<u8> {
        let mut rgb = Vec::with_capacity(self.rgba.len() / 4 * 3);
        for p in self.rgba.as_chunks::<4>().0 {
            rgb.extend_from_slice(&p[..3]);
        }
        rgb
    }
}

/// 离屏光栅化：`logical_width × logical_height` 是**逻辑**尺寸（与 `.ui` 里的 px 同一口径），
/// `scale_factor` 是像素密度（A4 报告按 1.5 倍出图即传 1.5），位图实际尺寸为两者相乘。
///
/// `paint` 里画完即可，不必自己 `flush` / `readback`：
///
/// ```ignore
/// let frame = huiyu_gui::render_offscreen(1188.0, 840.0, 1.5, |canvas| {
///     canvas.draw_rect(0, 0, 1188, 840, Color::rgb(255, 255, 255));
///     // ……
/// })?;
/// let png = encode_png(&frame.rgb()...);
/// ```
///
/// 尺寸非正、伸缩因子非正、或乘积溢出时返回 `Err`（文案说明是哪一项不合法），不做静默钳制——
/// 悄悄把 0 当成 1 只会让调用方拿到一张 1×1 的图还以为成功。
pub fn render_offscreen(
    logical_width: f32,
    logical_height: f32,
    scale_factor: f32,
    paint: impl FnOnce(&mut Canvas),
) -> Result<OffscreenFrame, String> {
    if !logical_width.is_finite() || logical_width <= 0.0 || !logical_height.is_finite() || logical_height <= 0.0 {
        return Err(format!(
            "离屏光栅化的逻辑尺寸必须为正：{logical_width} × {logical_height}"
        ));
    }
    if !scale_factor.is_finite() || scale_factor <= 0.0 {
        return Err(format!("离屏光栅化的伸缩因子必须为正：{scale_factor}"));
    }
    let width = (logical_width * scale_factor) as u32;
    let height = (logical_height * scale_factor) as u32;
    if width == 0 || height == 0 {
        return Err(format!(
            "离屏光栅化尺寸过小，落不到像素：{logical_width} × {logical_height} @ {scale_factor}x"
        ));
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| format!("离屏光栅化尺寸过大，缓冲区溢出：{width} × {height}"))?;

    let mut canvas = Canvas::new(0.0, 0.0, logical_width, logical_height);
    paint(&mut canvas);

    let mut render = TinySkiaRender::new(width, height);
    render.set_scale_factor(scale_factor);
    canvas.render(&mut render);
    render.flush_shapes();
    let mut rgba = vec![0u8; pixels];
    render.render_to_buffer_rgba(&mut rgba);

    Ok(OffscreenFrame { width, height, rgba })
}

#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_core::theme::Color;

    /// 白底 + 一块红矩形：确认「画进去了」且读回是非预乘 RGB（alpha=255、颜色即最终色）。
    #[test]
    fn offscreen_draws_and_reads_back_rgb() {
        let frame = render_offscreen(40.0, 20.0, 1.0, |canvas| {
            canvas.draw_rect(0, 0, 40, 20, Color::rgb(255, 255, 255));
            canvas.draw_rect(0, 0, 10, 10, Color::rgb(255, 0, 0));
        })
        .expect("离屏光栅化应成功");
        assert_eq!((frame.width, frame.height), (40, 20));
        assert_eq!(frame.rgba.len(), 40 * 20 * 4);
        // 左上角落在红矩形内
        assert_eq!(&frame.rgba[..4], &[255, 0, 0, 255]);
        // 右下角仍是白底
        let last = (40 * 20 - 1) * 4;
        assert_eq!(&frame.rgba[last..last + 4], &[255, 255, 255, 255]);
        // RGB 拆包：长度 3/4，且不夹带 alpha
        let rgb = frame.into_rgb();
        assert_eq!(rgb.len(), 40 * 20 * 3);
    }

    /// 伸缩因子生效：逻辑 40×20 @2x ⇒ 80×40 的位图。
    #[test]
    fn offscreen_applies_scale_factor() {
        let frame = render_offscreen(40.0, 20.0, 2.0, |canvas| {
            canvas.draw_rect(0, 0, 40, 20, Color::rgb(0, 0, 0));
        })
        .expect("2 倍图应成功");
        assert_eq!((frame.width, frame.height), (80, 40));
        assert_eq!(frame.rgba.len(), 80 * 40 * 4);
    }

    /// 非法尺寸给可处置的 Err，不静默出图。
    #[test]
    fn offscreen_rejects_non_positive_size() {
        assert!(render_offscreen(0.0, 20.0, 1.0, |_| {}).is_err());
        assert!(render_offscreen(40.0, -1.0, 1.0, |_| {}).is_err());
        assert!(render_offscreen(40.0, 20.0, 0.0, |_| {}).is_err());
    }
}
