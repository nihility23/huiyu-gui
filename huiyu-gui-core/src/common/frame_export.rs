//! Overlay 整帧离屏导出（P2-10）。
//!
//! 自动化取证（替代平台 `CopyFromScreen`）用的调试入口：把指定视图的**整帧**
//! （内容树 + 常驻层 + 全部 Overlay，含下拉/弹层/拖放指示/辅助线/徽标/通知）在离屏
//! 渲染器上按 `Window::draw()` 同一序列合成，输出**非预乘 RGBA8**并可选写 PNG。
//! 与平台无关：Linux/macOS/Windows 走同一光栅路径（tiny-skia / render-vello-cpu），
//! 不依赖窗口句柄、不要求应用已启动（无头单测可直接调用）。
//!
//! 门面入口见 [`crate::common::global_api::export_frame`] /
//! [`crate::common::global_api::export_frame_in_view`] /
//! [`crate::common::global_api::export_frame_rgba`]。
//!
//! 口径与限制：
//! - 合成顺序与 `Window::draw()` 逐段对齐（底色 → 内容树 → 常驻层 → 徽标 → Overlay
//!   背景快照 + Overlay → 通知），故导出像素与屏幕同源；
//! - 缩放与底色优先取活窗口渲染器的实际值（`get_logical_size` / `get_scale_factor` +
//!   `WindowAttr::clear_color`），无活窗口时回退视图注册表尺寸（scale = 1.0）与主题底色；
//! - 导出使用**独立**离屏渲染器，不改写、不消费屏幕渲染器的帧缓冲与脏区记账；
//! - 面积/边长有上限（`MAX_FRAME_PIXELS` / `MAX_FRAME_EDGE`），超限或视图未注册、
//!   尺寸为 0 时返回 `None` / `false` 而不是 panic。

use huiyu_gui_graphics::render::Render;

use crate::ui::widget_factory::{ViewId, WidgetFactory};

/// 单帧导出允许的最长边（物理像素）。
const MAX_FRAME_EDGE: u32 = 16_384;
/// 单帧导出允许的总像素数上限（≈ 32M 像素 × 4B ≈ 128 MB 缓冲）。
const MAX_FRAME_PIXELS: u64 = 32_000_000;

/// 解析后的帧参数：窗口归属、逻辑尺寸、缩放与铺屏底色。
struct FrameParams {
    /// 视图所在活窗口 id（无头/离线导出为 `None`）。
    window_id: Option<u64>,
    /// 逻辑尺寸（宽, 高）；与 `scale` 相乘即物理像素尺寸。
    logical: (f32, f32),
    /// 物理 / 逻辑 缩放因子（`render_device_scale` 同口径）。
    scale: f32,
    /// 铺屏底色 RGBA（`WindowAttr::clear_color` 优先，否则主题 `background_color`）。
    clear_color: (u8, u8, u8, u8),
}

/// 建一台离屏渲染器（物理像素尺寸）。无软渲后端（只开 GPU 直出）时返回 `None`。
fn create_offscreen_render(pw: u32, ph: u32) -> Option<Box<dyn Render>> {
    #[cfg(any(feature = "tiny-skia", feature = "render-vello-cpu"))]
    {
        Some(crate::window::window::create_render(pw, ph))
    }
    #[cfg(not(any(feature = "tiny-skia", feature = "render-vello-cpu")))]
    {
        let _ = (pw, ph);
        None
    }
}

/// 主题兜底底色 RGBA（与 `Window::sync_theme_clear_color` 的未声明分支同源）。
fn theme_clear_color() -> (u8, u8, u8, u8) {
    let bg = crate::theme::get_theme().background_color;
    (bg.red, bg.green, bg.blue, bg.alpha)
}

/// 活窗口渲染快照：`(逻辑宽高, 缩放因子, 背景 RGBA)`。
type LiveWindowFrame = ((f32, f32), f32, Option<(u8, u8, u8, u8)>);

/// 读活窗口渲染器的实际几何/缩放/底色（全 `try_*`、不持锁外溢，headless 安全）。
fn live_window_frame(window_id: u64) -> Option<LiveWindowFrame> {
    let windows = crate::app::app::Application::peek_windows()?;
    let handle = {
        let guard = windows.try_read().ok()?;
        guard.get(&window_id).cloned()?
    };
    let win = handle.try_lock().ok()?;
    let logical = win.render.get_logical_size();
    let scale = win.render.get_scale_factor();
    Some((logical, scale, win.window_attr.clear_color))
}

/// 解析导出参数：活窗口优先（真实屏幕几何/缩放/底色），否则回退视图注册表尺寸 + 主题底色。
fn resolve_frame_params(view_id: ViewId) -> Option<FrameParams> {
    let theme_bg = theme_clear_color();
    let window_id = crate::app::app::Application::try_window_id_of_view(view_id);
    if let Some(wid) = window_id
        && let Some((logical, scale, clear)) = live_window_frame(wid) {
            return Some(FrameParams {
                window_id: Some(wid),
                logical,
                scale,
                clear_color: clear.unwrap_or(theme_bg),
            });
        }
    let (w, h) = WidgetFactory::view_window_size(view_id)?;
    Some(FrameParams {
        window_id,
        logical: (w, h),
        scale: 1.0,
        clear_color: theme_bg,
    })
}

/// 预乘 RGBA8 → 非预乘 RGBA8（PNG / `image` 口径）。
///
/// 与 [`crate::common::asset_image`] 的 SVG 解码同口径：`alpha == 0` 保 RGB 为 0、
/// `alpha == 255` 无需处理，其余按 `255/a` 还原，避免半透明边缘二次乘 alpha 变暗。
fn unpremultiply_rgba(buf: &mut [u8]) {
    for px in buf.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a == 0 || a == 255 {
            continue;
        }
        let inv = 255.0f32 / a as f32;
        px[0] = (px[0] as f32 * inv).round().min(255.0) as u8;
        px[1] = (px[1] as f32 * inv).round().min(255.0) as u8;
        px[2] = (px[2] as f32 * inv).round().min(255.0) as u8;
    }
}

/// 把指定视图的整帧离屏合成成**非预乘 RGBA8**，返回 `(物理宽, 物理高, 像素)`。
///
/// - `scale_override = Some(s)`：强制以 `s`（物理/逻辑）导出（自动化想固定 1x/2x 时用）；
///   `None` 取活窗口实际缩放，无活窗口时 1.0。
/// - 视图未注册、逻辑尺寸非正/非有限、超面积上限、或无软渲后端 → `None`（不 panic）。
///
/// 合成序列与 `Window::draw()` 对齐；锁序遵守「短锁 `widget_registry` → 释放 →
/// `render_tree_for_view_sync`（内部自己取注册表锁）」，不得持锁重入。
pub fn render_view_frame_rgba(view_id: ViewId, scale_override: Option<f32>) -> Option<(u32, u32, Vec<u8>)> {
    // 视图未注册（含已销毁）→ 无帧可导。
    let registry = WidgetFactory::get_widget_registry_sync(view_id)?;
    let params = resolve_frame_params(view_id)?;

    let (lw, lh) = params.logical;
    if !(lw.is_finite() && lh.is_finite()) || lw <= 0.0 || lh <= 0.0 {
        return None;
    }
    let scale = match scale_override {
        Some(s) if s.is_finite() && s > 0.0 => s,
        _ => {
            if params.scale.is_finite() && params.scale > 0.0 {
                params.scale
            } else {
                1.0
            }
        }
    };
    let pw_f = (lw * scale).round();
    let ph_f = (lh * scale).round();
    if !(pw_f.is_finite() && ph_f.is_finite()) || pw_f < 1.0 || ph_f < 1.0 {
        return None;
    }
    if pw_f > MAX_FRAME_EDGE as f32 || ph_f > MAX_FRAME_EDGE as f32 {
        return None;
    }
    let pw = pw_f as u32;
    let ph = ph_f as u32;
    if (pw as u64) * (ph as u64) > MAX_FRAME_PIXELS {
        return None;
    }

    let mut render = create_offscreen_render(pw, ph)?;
    render.set_window_id(params.window_id.unwrap_or(0));
    render.set_scale_factor(scale);
    let (cr, cg, cb, ca) = params.clear_color;
    render.set_clear_color(cr, cg, cb, ca);
    render.clear();

    // ① 滚动偏移（短锁，及时释放——下面 render_tree_for_view_sync 自己会锁同一注册表）。
    {
        let reg = registry.lock().ok()?;
        reg.update_scroll_offsets(render.as_mut());
    }
    // ② 内容树（内部取注册表锁）。
    WidgetFactory::render_tree_for_view_sync(render.as_mut(), view_id);
    // ③ 常驻层（rail 等）。
    WidgetFactory::render_persistent_tree_sync(render.as_mut(), params.window_id, view_id);
    // ④ 徽标 + Overlay（先光栅化基底再快照背景，再画浮层）+ 通知。
    {
        let reg = registry.lock().ok()?;
        reg.render_badge_marks(render.as_mut());
        if reg.has_overlay() {
            render.flush_shapes();
            reg.save_background_smart(render.as_mut());
            reg.render_overlays(render.as_mut());
        }
        if reg.has_notifications() {
            reg.render_notifications(render.as_mut());
        }
    }

    // 取整幅像素：正常路径两后端都覆写 `render_to_rgba`（输出预乘 RGBA8 整幅）。
    let want = pw as usize * ph as usize * 4;
    let mut rgba = Vec::new();
    if let Some((rw, rh)) = render.render_to_rgba(&mut rgba)
        && rw == pw && rh == ph && rgba.len() == want {
            unpremultiply_rgba(&mut rgba);
            return Some((pw, ph, rgba));
        }
    // 兜底：`render_to_rgba` 未覆写（默认 None）或本帧被脏区记账跳过时，强制整幅走 u32 缓冲。
    render.force_full_damage();
    let mut buf = vec![0u8; want];
    render.render_to_buffer_rgba(&mut buf);
    unpremultiply_rgba(&mut buf);
    Some((pw, ph, buf))
}

/// 把 RGBA8 帧写为 PNG。空路径 / 零尺寸 / 长度不符 / 写盘失败均返回 `false`（不 panic）。
pub fn write_frame_png(path: &str, width: u32, height: u32, rgba: &[u8]) -> bool {
    if path.trim().is_empty() || width == 0 || height == 0 {
        return false;
    }
    if rgba.len() != width as usize * height as usize * 4 {
        return false;
    }
    match image::save_buffer_with_format(
        path,
        rgba,
        width,
        height,
        image::ExtendedColorType::Rgba8,
        image::ImageFormat::Png,
    ) {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!("export_frame: 写盘失败 '{path}': {e}");
            false
        }
    }
}

/// 指定视图整帧导出到 PNG（`scale_override` 语义同 [`render_view_frame_rgba`]）。
pub fn export_view_frame_scaled(view_id: ViewId, scale_override: Option<f32>, path: &str) -> bool {
    let Some((w, h, rgba)) = render_view_frame_rgba(view_id, scale_override) else {
        tracing::warn!("export_frame: 视图 {view_id} 无帧可导（未注册/尺寸为 0/超上限）");
        return false;
    };
    write_frame_png(path, w, h, &rgba)
}

/// 指定视图整帧导出到 PNG（活窗口实际缩放；无头时 1.0）。
pub fn export_view_frame(view_id: ViewId, path: &str) -> bool {
    export_view_frame_scaled(view_id, None, path)
}

// ============================================================================
//  P2-10 单测
// ============================================================================

/// P2-10 整帧导出单测：空/非法视图不 panic、含 Overlay 的导出确实带 Overlay 像素、
/// 不可写路径返回失败、可写路径落盘 PNG 可解回。
#[cfg(all(test, feature = "tiny-skia"))]
mod p2_10_frame_export_tests {
    use super::*;
    use crate::component::widget::widget_trait::{GuideAxis, GuideLineStyle};
    use huiyu_gui_ui::tree::locate::locate_with_size;
    use huiyu_gui_ui::tree::tokenizer::parse_layout;

    fn temp_png(name: &str) -> std::path::PathBuf {
        let stamp = crate::common::time_compat::SystemTime::now()
            .duration_since(crate::common::time_compat::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("huiyu_p2_10_{name}_{stamp}.png"))
    }

    #[tokio::test]
    async fn export_png_contains_overlay_pixels_and_decodes() {
        let components = parse_layout(r#"VLayout { width: 200px height: 120px }"#);
        let layouts = locate_with_size(&components, 200, 120);
        let id = WidgetFactory::register_view_with_components(
            "p2_10_overlay".into(),
            "ui/__p2_10_overlay".into(),
            components,
            layouts,
        )
        .await;
        WidgetFactory::set_view_window_size(id, 200, 120);

        // 基准帧：无 Overlay。
        let (bw, bh, base) = render_view_frame_rgba(id, None).expect("基准帧应可导出");
        assert_eq!((bw, bh), (200, 120));
        assert_eq!(base.len(), 200 * 120 * 4);

        // 注册一条辅助线（装饰型 Overlay）：竖直红线 x = 50。
        {
            let reg = WidgetFactory::get_widget_registry_sync(id).expect("视图注册表");
            let mut r = reg.lock().unwrap();
            r.set_guide_lines(
                &[(GuideAxis::Vertical, 50.0)],
                Some((0.0, 0.0, 200.0, 120.0)),
                GuideLineStyle { color: Some((255, 0, 0, 255)) },
            );
        }

        // 带 Overlay 的导出：必须与基准帧不同，且辅助线像素为红。
        let (ow, oh, with_overlay) = render_view_frame_rgba(id, None).expect("含 Overlay 帧应可导出");
        assert_eq!((ow, oh), (200, 120));
        assert_ne!(base, with_overlay, "导出帧必须包含 Overlay 像素");

        // render_guide_lines 以 x = pos - 0.5 截断为 49，宽 1 高满视口。
        let idx = (60 * 200 + 49) * 4;
        let (r, g, b) = (with_overlay[idx], with_overlay[idx + 1], with_overlay[idx + 2]);
        assert!(
            r >= 200 && g <= 60 && b <= 60,
            "辅助线像素应为红：({r}, {g}, {b})"
        );

        // 落盘 PNG + 读回校验。
        let path = temp_png("overlay");
        let path_str = path.to_string_lossy().into_owned();
        assert!(export_view_frame(id, &path_str), "可写路径应导出成功");
        let bytes = std::fs::read(&path).expect("导出文件应存在");
        let img = image::load_from_memory(&bytes).expect("导出 PNG 应可解码").to_rgba8();
        assert_eq!((img.width(), img.height()), (200, 120));
        let _ = std::fs::remove_file(&path);

        WidgetFactory::unregister_view(id).await;
    }

    #[tokio::test]
    async fn empty_or_invalid_view_export_does_not_panic() {
        // 未注册视图：返回 None/false，不 panic。
        assert!(render_view_frame_rgba(999_999, None).is_none());
        assert!(!export_view_frame(999_999, &temp_png("no_view").to_string_lossy()));

        // 零尺寸视图：可注册但无帧可导。
        let components = parse_layout(r#"VLayout { width: 100px height: 100px }"#);
        let layouts = locate_with_size(&components, 100, 100);
        let id = WidgetFactory::register_view_with_components(
            "p2_10_zero".into(),
            "ui/__p2_10_zero".into(),
            components,
            layouts,
        )
        .await;
        WidgetFactory::set_view_window_size(id, 0, 0);
        assert!(render_view_frame_rgba(id, None).is_none(), "零尺寸视图不应产出帧");
        assert!(!export_view_frame(id, &temp_png("zero").to_string_lossy()));
        WidgetFactory::unregister_view(id).await;

        // 写盘边界：空路径 / 尺寸为 0 / 缓冲长度不符 → false。
        assert!(!write_frame_png("", 1, 1, &[0, 0, 0, 255]));
        assert!(!write_frame_png("   ", 1, 1, &[0, 0, 0, 255]));
        assert!(!write_frame_png(&temp_png("zero_dim").to_string_lossy(), 0, 1, &[]));
        assert!(!write_frame_png(&temp_png("short").to_string_lossy(), 2, 2, &[0u8; 4]));
    }

    #[test]
    fn unwritable_path_returns_false() {
        // 目录路径（不可作为文件写入）。
        let dir = std::env::temp_dir().to_string_lossy().into_owned();
        assert!(!write_frame_png(&dir, 1, 1, &[255, 0, 0, 255]), "目录路径应写失败");

        // 父目录不存在。
        let missing = "target/__huiyu_p2_10_missing_dir__/frame.png";
        assert!(
            !write_frame_png(missing, 1, 1, &[255, 0, 0, 255]),
            "不存在的父目录应写失败"
        );
    }
}
