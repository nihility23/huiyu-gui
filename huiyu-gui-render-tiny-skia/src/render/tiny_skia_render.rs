//! TinySkia 渲染器实现
//! 
//! 实现基于 tiny-skia 库的 2D 矢量图形渲染器，
//! 支持矩形、圆形、椭圆、多边形、线条、圆弧、扇形和文本等基本图形的绘制。
//! 使用 cosmic-text 库进行高质量文本渲染，支持字体加载和文本排版。

use huiyu_gui_graphics::render::{Render, DamageRect, StaticBitmap};
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::basic_shape::arc::Arc as GraphicsArc;
use huiyu_gui_graphics::basic_shape::circle::Circle;
use huiyu_gui_graphics::basic_shape::ellipse::{Ellipse, EllipseA};
use huiyu_gui_graphics::basic_shape::line::Line;
use huiyu_gui_graphics::basic_shape::polygon::Polygon;
use huiyu_gui_graphics::basic_shape::polyline::Polyline;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::sector::Sector;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::basic_shape::triangle::Triangle;
use huiyu_gui_graphics::layer::Layer;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::gradient::Gradient;
use tiny_skia::{FillRule, LinearGradient, Paint, Path, PathBuilder, Point, Pixmap, Rect, Shader, SpreadMode, Transform};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{RwLock, Mutex};
use cosmic_text::{FontSystem, SwashCache, Buffer, Metrics, Attrs, Shaping, Color as CosmicColor, Family, Weight, Style, CacheKey, CacheKeyFlags};
use huiyu_gui_ui::style::font::{FontWeight, FontStyle};
use huiyu_gui_common::util::font_util::load_msyh_font;

/// TinySkia 渲染器结构体
/// 
/// 核心渲染引擎，管理像素缓冲区、字体系统和图层栈，
/// 支持高 DPI 缩放和裁剪区域管理。
pub struct TinySkiaRender {
    /// 渲染区域宽度（逻辑像素）
    width: u32,
    /// 渲染区域高度（逻辑像素）
    height: u32,
    /// 缩放因子（用于高 DPI 显示）
    scale_factor: f32,
    /// 像素图缓冲区（线程安全）
    pixmap: RwLock<Pixmap>,
    /// 字体系统（用于文本渲染）
    font_system: Mutex<FontSystem>,
    /// Swash 字体缓存（加速字形光栅化）
    swash_cache: Mutex<SwashCache>,
    /// 图层栈
    layers: RwLock<Vec<Layer>>,
    /// 裁剪区域栈，存储逻辑像素坐标的 (x, y, width, height)。
    /// 用浮点而非整数：滚动条带需要「物理像素对齐」的裁剪边界（由物理整像素反除回
    /// 逻辑浮点），整数截断会让边界落在像素中间、与旧像素混合成接缝条纹。
    clip_stack: RwLock<Vec<(f32, f32, f32, f32)>>,
    /// 保存的背景像素缓冲区（用于 Overlay 渲染优化）
    saved_background: RwLock<Option<Pixmap>>,
    /// 裁剪 Mask 缓存（多槽 LRU）：每槽 = 遮罩本体 + clip 矩形签名 + 被写脏的区域。
    /// 避免每次带 clip 绘制都分配/整幅清零全屏 mask：同帧内多个 shape 共用同一 clip 矩形
    /// 时直接复用；不同视口（ScrollView + Table + Tab 等）交替裁剪时按 LRU 保留最近的几个
    /// 遮罩，命中即零重建、零重填（见 [`CLIP_MASK_SLOTS`]）。
    clip_mask: Mutex<Vec<ClipMaskCache>>,
    /// 裁剪遮罩的累计命中/未命中次数（M12·W5 插桩：确认槽数是否够用）。
    clip_mask_hits: AtomicUsize,
    clip_mask_misses: AtomicUsize,
    /// 上一次打印命中率时的访问总数（每新增 600 次才打一条 debug，不刷屏）。
    clip_stats_reported: usize,
    /// 文本宽度缓存：(文本内容, 字号 bits, 加粗, 斜体, 字体族) → 逻辑像素宽度
    /// 避免每次 render 都重新做完整的 cosmic-text shaping（极昂贵）
    text_width_cache: Mutex<std::collections::HashMap<(String, u32, bool, bool, Option<String>), f32>>,
    /// 文本光栅化位图缓存：(文本内容, 字体族, 字号 bits, 颜色 u32, 缩放因子 bits, 字重判别值, 样式判别值) → 已光栅化的 RGBA8 位图
    /// 滚动时同一行文本只是 y 坐标变化，字形位图完全相同，命中缓存可直接 blit，
    /// 跳过 font_system/shaping/swash 等极昂贵的逐字形光栅化过程，显著提升滚动流畅度。
    /// 字重/样式纳入 key，否则同字形/字号但不同字重（如正文 vs 加粗）会错误复用缓存位图。
    text_bitmap_cache: Mutex<std::collections::HashMap<(String, String, u32, u32, u32, u32, u32), CachedTextBitmap>>,
    /// 当前 pixmap 是否仍完整保留着上一帧已呈现的画面。
    /// pixmap 是持久画布：呈现后不清空、不交换，增量渲染直接在上一帧画面上覆盖绘制，
    /// ScrollView 滚动也直接在其上原地平移像素。`clear()`/`resize()` 后置 false，呈现后置 true。
    frame_reusable: bool,
    /// 本帧累积的脏区（物理像素 (x,y,w,h)）。由 clear_rect/blit_scroll（渲染阶段）与各
    /// draw_* 方法（光栅化阶段）登记，`render_to_buffer` 末尾取出并清空。
    damage: Mutex<Vec<(i32, i32, i32, i32)>>,
    /// 强制本帧全量拷贝+全量提交：首帧 / resize / clear / restore_background 置位。
    full_damage: AtomicBool,
    /// `clear()`/`clear_rect()` 铺底所用的底色 RGBA。默认近黑深灰；上层每帧同步为
    /// 主题窗口背景色（见 Render::set_clear_color），使未绘制区域（透明 padding 环、
    /// 根视图未铺满的剩余区）不再在浅色主题下呈现黑底。
    clear_rgba: [u8; 4],
    /// `render_to_buffer` 计算出的待提交矩形（供 `take_present_damage` 消费）。
    /// Some(vec)=局部提交，None=全量提交。
    present_rects: Mutex<Option<Vec<DamageRect>>>,
    /// 本渲染器归属的窗口标识（M8·F5 多窗口 3D 视口路由）。默认 0，
    /// 由建窗处 `set_window_id` 赋真实 winit 窗口 id（与 WindowMap key、
    /// GpuPresent drain 侧同源）。非 3D / 未置位平台保持 0。
    window_id: u64,
    /// 当前字体库中**实际存在**的倾斜样式集合（Normal/Italic/Oblique 的子集）。
    /// 由 [`TinySkiaRender::new`] 装完字体后探测一次，供 [`TinySkiaRender::style_attrs`]
    /// 判断能否按请求样式直接取字面。
    slant_styles: Vec<Style>,
}

/// 缓存的单行文本光栅化结果。
/// - 灰度模式（subpixel=false）：data 为物理像素 RGBA，长度 = w*h*4（沿用既有预乘约定）。
/// - 子像素模式（subpixel=true）：data 为每像素 3 字节的 R/G/B 子像素覆盖度，长度 = w*h*3；
///   text_rgb 保存文字颜色，blit 时按子像素通道分别混合到背景。
struct CachedTextBitmap {
    w: u32,
    h: u32,
    /// 像素数据（灰度 RGBA 4/像素，或子像素覆盖度 RGB 3/像素）
    data: Vec<u8>,
    /// 是否为子像素(ClearType 风格)光栅化结果
    subpixel: bool,
    /// 子像素模式下的文字颜色 RGB（灰度模式忽略）
    text_rgb: [u8; 3],
}

/// 子像素光栅化期间收集的单字形任务：从 buffer 布局阶段提取，用于在释放 font_system
/// 可变借用后，再以 swash 逐字形光栅化（get_font 需要 &mut font_system，与 buffer 借用冲突）。
struct GlyphJob {
    cache_key: CacheKey,
    /// 字形整数放置原点 X（物理像素，含行内偏移，未加 padding）
    x: i32,
    /// 字形整数放置原点 Y（物理像素，已含 baseline 行偏移）
    y: i32,
}

/// [`TinySkiaRender::clip_mask`] 的缓存槽数。
///
/// 单槽时，页内多个不同视口（ScrollView / Table / Tab）交替裁剪会互相把对方的遮罩
/// 打穿，每次都要清旧区域 + 重新 `fill_path` 整幅遮罩（与画布同尺寸，典型 2MB）；
/// 2–3 个槽即可覆盖常见的「主滚动区 + 内嵌表格/标签页」交替场景，再多只是白占
/// 全屏遮罩内存（每槽 width*height 字节），故取 3。
const CLIP_MASK_SLOTS: usize = 3;

/// [`TinySkiaRender::clip_mask`] 的缓存项。
struct ClipMaskCache {
    /// 全屏尺寸的裁剪遮罩（tiny-skia 要求遮罩与 pixmap 同尺寸，不能只开一块局部小遮罩）。
    mask: tiny_skia::Mask,
    /// 构建该遮罩所用的 clip 矩形签名（设备坐标 x/y/w/h 的 bits）；相同即整体复用。
    key: [u32; 4],
    /// 遮罩中当前**非零**的区域（设备像素，已含 AA 余量并 clamp 到画布）。
    /// 遮罩只有 `fill_path(clip 矩形)` 这一处写入口，故非零区永远落在该矩形内：切换到
    /// 新 clip 时只需清掉这一块再重填，不必再 `mask.clear()` 整幅 memset（典型 2MB/次，
    /// 是页内多个不同视口（ScrollView + Table + Tab 等）交替裁剪时每帧固定耗时的主因）。
    filled: (u32, u32, u32, u32),
}

/// 一帧的提交决策（由 [`TinySkiaRender::take_frame_damage`] 归一得出，与旧各呈现路径里的
/// `full_damage` / `use_full` / `out.is_empty()` 三段判定等价）。
enum FrameDamage {
    /// 画面无变化且上一帧像素仍可复用：呈现层应跳过本帧提交。
    Skip,
    /// 整幅提交（首帧 / resize / 清屏 / 脏区面积超阈值）。
    Full,
    /// 仅提交这些已裁剪到画布范围的物理像素矩形。
    Rects(Vec<DamageRect>),
}

/// 文本缓存位图四周预留的 padding（物理像素），用于容纳字形的 side bearing / 上下伸部，
/// 避免最后一个字或字符边缘被裁切。光栅化与 blit 必须共用同一值（blit 时目标坐标减 PAD）。
const TEXT_CACHE_PAD: i32 = 8;

/// 文字光栅化的超采样倍率。以 `TEXT_SUPERSAMPLE×` 物理分辨率先光栅化字形，再盒式降采样
/// 回物理尺寸缓存。
/// 实测结论：在 100% 屏上 2× 与 1× 视觉几乎无差（灰度 AA 发虚的根因是笔画落在像素之间被摊薄，
/// 超采样只是把摊薄算得更精确，并不会把笔画吸附回像素网格），对锐利度无可感知提升却多花约 ss² 的
/// 一次性光栅化开销，故默认置 1（等价原始 1× 路径，零开销）。渲染空间的基础设施保留于此，供后续
/// 直接驱动 swash 做 hinting / LCD 子像素（方案3）时复用。
const TEXT_SUPERSAMPLE: usize = 1;

/// 是否启用 ClearType 风格 LCD 子像素文字渲染（方案3 spike）。
/// 启用后仅在低 DPI（scale_factor < 1.5，典型 100% 屏）生效，高 DPI 仍走灰度 AA。
/// 假设物理子像素排列为 RGB（绝大多数 LCD）；若屏幕为 BGR 或非 RGB，小字边缘会出现
/// 方方向相反的彩色纹。如需关闭改回灰度，置 false 即可。
const TEXT_SUBPIXEL: bool = true;

/// 子像素彩边抑制强度（0~100）。把每个像素的 R/G/B 三子像素覆盖度向它们的均值靠拢：
/// 0 = 纯子像素（最锐利，但笔画边缘彩色纹最明显）；100 = 三通道等覆盖（等价灰度，无彩边但
/// 失去子像素锐度）。取中间值可在保留大部分横向锐度的同时压掉"毛刺"般的彩色描边。默认 40。
const TEXT_SUBPIXEL_FRINGE: u32 = 40;

/// 判断文本是否包含彩色位图字形（emoji / 符号象形）。
///
/// LCD 子像素光栅化路径（[`rasterize_text_subpixel`]）以每像素 3 字节灰度覆盖度存储，
/// 无法合成彩色位图字形——它对 `Content::Color` 直接跳过，导致 emoji 被画成空白（仍占位宽）。
/// 含此类字符的文本改走灰度 AA 路径（cosmic-text `Buffer::draw` 能绘制彩色 emoji）。代价仅是
/// 这些少量标签在低 DPI 下失去子像素横向锐度，普通中英文文本仍走子像素路径保持清晰。
fn contains_color_emoji(text: &str) -> bool {
    text.chars().any(|c| {
        let cp = c as u32;
        // 星平面码点几乎全是 emoji（📋🎨…）；BMP 内再覆盖技术/几何/装饰符号及变体选择符。
        // 注意：不纳入箭头区 0x2190..=0x21FF（→ ← ↑ ↔ 等）——该段全部为文本呈现的单色
        // 字形（无默认 emoji），子像素路径可正确光栅化；若误列入会让「进入 →」这类按钮
        // 在低 DPI（100% 扩展屏）退回灰度 AA，比相邻子像素文字明显发虚。
        cp > 0xFFFF
            || matches!(cp,
                0x200D            // ZWJ（组合 emoji）
                | 0x2300..=0x23FF // 杂项技术符号（⏳  等）
                | 0x25A0..=0x27BF // 几何图形/杂项符号与装饰符（★ ▶ ● ☑ ✍ 等）
                | 0x2B00..=0x2BFF // 杂项符号与箭头
                | 0xFE00..=0xFE0F // 变体选择符（emoji 呈现）
            )
    })
}

/// 把框架的字重枚举映射为 cosmic-text 的 Weight 常量。
fn map_weight(w: FontWeight) -> Weight {
    match w {
        FontWeight::Thin => Weight::THIN,
        FontWeight::ExtraLight => Weight::EXTRA_LIGHT,
        FontWeight::Light => Weight::LIGHT,
        FontWeight::Normal => Weight::NORMAL,
        FontWeight::Medium => Weight::MEDIUM,
        FontWeight::SemiBold => Weight::SEMIBOLD,
        FontWeight::Bold => Weight::BOLD,
        FontWeight::ExtraBold => Weight::EXTRA_BOLD,
        FontWeight::Black => Weight::BLACK,
    }
}

/// 把框架的字体样式枚举映射为 cosmic-text 的 Style。
fn map_style(s: FontStyle) -> Style {
    match s {
        FontStyle::Normal => Style::Normal,
        FontStyle::Italic => Style::Italic,
        FontStyle::Oblique => Style::Oblique,
    }
}

/// 计算裁剪矩形在遮罩上会被 `fill_path` 触及的设备像素区域（向四周各外扩 2px 容纳 AA
/// 覆盖，再 clamp 到遮罩范围）。与 [`clear_mask_region`] 配合，让 clip 切换时只需清理
/// 上一块真正被写过的像素。
fn mask_fill_region(r: tiny_skia::Rect, mw: u32, mh: u32) -> (u32, u32, u32, u32) {
    let lo = |v: f32, lim: i64| (v.floor() as i64 - 2).max(0).min(lim) as u32;
    let hi = |v: f32, lim: i64| (v.ceil() as i64 + 2).max(0).min(lim) as u32;
    let (mw, mh) = (mw as i64, mh as i64);
    let (x0, x1) = (lo(r.x(), mw), hi(r.right(), mw));
    let (y0, y1) = (lo(r.y(), mh), hi(r.bottom(), mh));
    (x0, y0, x1 - x0, y1 - y0)
}

/// 只把遮罩里 `[y, y+h) × [x, x+w)` 这段清回 0（逐行 memset），其余像素不动。
/// 调用方保证区域已 clamp 到遮罩尺寸；面积为 0 时直接返回。
fn clear_mask_region(mask: &mut tiny_skia::Mask, x: u32, y: u32, w: u32, h: u32) {
    if w == 0 || h == 0 {
        return;
    }
    let mw = mask.width() as usize;
    let data = mask.data_mut();
    for row in (y as usize)..(y as usize + h as usize) {
        let s = row * mw + x as usize;
        data[s..s + w as usize].fill(0);
    }
}

impl TinySkiaRender {
    /// 裁剪栈所有矩形的**交集**（逻辑坐标 x/y/w/h）；栈为空返回 None。
    /// 嵌套容器（ScrollView 内再嵌 List 等）各自 push 一层，生效裁剪是所有层的交集。
    /// 供 draw_shape 烘焙 clip_mask、clear_rect 防越界清除、以及 current_clip 查询三处复用。
    fn clip_intersection(&self) -> Option<(f32, f32, f32, f32)> {
        let s = self.clip_stack.read().ok()?;
        if s.is_empty() {
            return None;
        }
        let mut acc = s[0];
        for &(cx, cy, cw, ch) in s.iter().skip(1) {
            let x1 = acc.0.max(cx);
            let y1 = acc.1.max(cy);
            let x2 = (acc.0 + acc.2).min(cx + cw);
            let y2 = (acc.1 + acc.3).min(cy + ch);
            let w = (x2 - x1).max(0.0);
            let h = (y2 - y1).max(0.0);
            acc = (x1, y1, w, h);
        }
        Some(acc)
    }

    /// 光栅化本帧登记的全部图元并清空图层。
    ///
    /// 四条呈现路径（`render_to_buffer` / `render_to_rgba` / `render_to_buffer_rgba` /
    /// [`present_rgba`](Self::present_rgba)）共用的第一步，dispatch 顺序即 z 序，不得变动。
    fn flush_layers(&mut self) {
        {
            if let Ok(layers) = self.layers.read() {
                for layer in layers.iter() {
                    for shape in layer.shapes.iter() {
                        match shape {
                            Shape::Rectangle(rectangle) => self.draw_rectangle(&(rectangle.0), &rectangle.1),
                            Shape::Polygon(polygon) => self.draw_polygon(&(polygon.0), &polygon.1),
                            Shape::Polyline(polyline) => self.draw_polyline(&(polyline.0), &polyline.1),
                            Shape::Triangle(triangle) => self.draw_triangle(&(triangle.0), &triangle.1),
                            Shape::Circle(circle) => self.draw_circle(&(circle.0), &circle.1),
                            Shape::Line(line) => self.draw_line(&(line.0), &line.1),
                            Shape::Arc(arc) => self.draw_arc(&(arc.0), &arc.1),
                            Shape::Ellipse(ellipse) => self.draw_ellipse(&(ellipse.0), &ellipse.1),
                            Shape::EllipseA(ellipse_a) => self.draw_ellipse_a(&(ellipse_a.0), &ellipse_a.1),
                            Shape::Sector(sector) => self.draw_sector(&(sector.0), &sector.1),
                            Shape::Text(text) => self.draw_text_shape(&(text.0), &text.1),
                            Shape::Image(img_data) => self.draw_image_shape(img_data),
                        }
                    }
                }
            }
        }
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
    }

    /// 命中率日志间隔：每多少次遮罩访问打一条。默认 600（不刷屏）；
    /// 真实页面取证时可用 `HYGUI_CLIP_STATS_EVERY=20` 降低门槛（取一次、全局缓存）。
    fn clip_stats_interval() -> usize {
        static INTERVAL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *INTERVAL.get_or_init(|| {
            std::env::var("HYGUI_CLIP_STATS_EVERY")
                .ok()
                .and_then(|v| v.trim().parse::<usize>().ok())
                .filter(|v| *v > 0)
                .unwrap_or(600)
        })
    }

    /// M12·W5 插桩：每新增一个间隔周期（默认 600 次）的遮罩访问打一条命中率 debug（不刷屏），
    /// 用于确认 [`CLIP_MASK_SLOTS`] 是否够用（命中率低则加槽）。
    ///
    /// 三条呈现路径（softbuffer `render_to_buffer`、GPU `render_to_rgba`、
    /// Web canvas `present_rgba`）都调用它：此前只在 Web 路径里报，桌面跑满
    /// 一整页遮罩也不出一行日志，命中率在真实应用里根本无法观测。
    fn report_clip_stats(&mut self) {
        let hits = self.clip_mask_hits.load(Ordering::Relaxed);
        let seen = hits + self.clip_mask_misses.load(Ordering::Relaxed);
        if seen >= self.clip_stats_reported + Self::clip_stats_interval() {
            self.clip_stats_reported = seen;
            tracing::debug!(
                "clip_mask 缓存命中率 {}/{} ({:.1}%)，槽数 {}",
                hits,
                seen,
                hits as f32 * 100.0 / seen as f32,
                CLIP_MASK_SLOTS
            );
        }
    }

    /// 归一本帧的提交决策：取出并清空脏区登记，套用与历史一致的策略——
    /// 首帧/resize/清屏（`full_damage`）或脏区面积超画布 60% 或脏区为空但画面不可复用 →
    /// 整幅提交；无脏区且上一帧像素仍可复用 → 本帧无需提交；否则逐矩形局部提交。
    /// 矩形在此统一裁剪到画布范围（越界/空矩形丢弃），调用方拿到的坐标可直接用。
    fn take_frame_damage(&mut self) -> FrameDamage {
        self.report_clip_stats();
        let full = self.full_damage.swap(false, Ordering::Relaxed);
        let rects: Vec<(i32, i32, i32, i32)> = {
            let mut d = self.damage.lock().unwrap();
            std::mem::take(&mut *d)
        };
        let pw = self.width as usize;
        let ph = self.height as usize;

        // 无任何变化（无脏区、非强制全量、上一帧画面仍可复用）：本帧无需拷贝与提交。否则
        // 下面 use_full 会因 rects.is_empty() 成立而对未变化的画面做整幅拷贝 + 全屏上传，
        // 白白耗时数毫秒（表现为界面空闲时 present 仍高）。
        if rects.is_empty() && !full && self.frame_reusable {
            return FrameDamage::Skip;
        }
        let total_area: i64 = rects.iter().map(|&(_, _, w, h)| (w as i64) * (h as i64)).sum();
        if full || rects.is_empty() || total_area > (pw as i64 * ph as i64) * 6 / 10 {
            return FrameDamage::Full;
        }
        let mut out: Vec<DamageRect> = Vec::with_capacity(rects.len());
        for &(rx, ry, rw, rh) in &rects {
            let rx = rx.max(0) as usize;
            let ry = ry.max(0) as usize;
            let rw = (rw.max(0) as usize).min(pw.saturating_sub(rx));
            let rh = (rh.max(0) as usize).min(ph.saturating_sub(ry));
            if rw == 0 || rh == 0 {
                continue;
            }
            out.push(DamageRect { x: rx as u32, y: ry as u32, width: rw as u32, height: rh as u32 });
        }
        // 全部脏区都落在画布外：保守回退整幅提交（与旧实现 `out.is_empty() → None` 一致）。
        if out.is_empty() { FrameDamage::Full } else { FrameDamage::Rects(out) }
    }

    /// 创建新的 TinySkia 渲染器实例
    /// 
    /// 初始化字体系统、像素缓冲区和图层栈。
    /// 自动加载微软雅黑字体以支持中文显示。
    /// 
    /// # 参数
    /// * `width` - 初始渲染宽度
    /// * `height` - 初始渲染高度
    pub fn new(width: u32, height: u32) -> Self {
        // 零尺寸防御：tiny_skia::Pixmap::new 对 0×0 返回 None（wasm 首帧窗口尺寸尚未就绪、
        // 极端 resize 等）；钳位到 1×1 并与 self.width/height 保持一致，后续 resize 会纠正。
        let (width, height) = (width.max(1), height.max(1));
        let mut font_system = FontSystem::new();

        // 加载自定义字体
        if let Ok(font_data) = load_msyh_font() {
            font_system.db_mut().load_font_data(font_data);
            tracing::debug!("Font loaded successfully with cosmic-text");
        } else {
            tracing::error!("Failed to load font for cosmic-text");
        }

        // 登记库里实际存在的倾斜样式。cosmic-text 的 `get_font_matches` 用 `Attrs::matches`
        // （`face.style == attrs.style`）对候选字面做**硬过滤**：请求一个库里没有的样式，候选表
        // 就为空，`FontFallbackIter::next()` 返回 None，shaping 直接 `expect("no default font found")`
        // panic。桌面有系统字体（含各家族 Italic）兜底所以从不触发；Web 只内嵌 msyh.ttc
        // （Regular/Bold，均为 Normal），富文本工具栏那个斜体 "I" 图标第一帧就会踩中。
        // 因此这里探测一次，后续按请求回退为合成斜体（见 [`TinySkiaRender::style_attrs`]）。
        let mut slant_styles: Vec<Style> = Vec::with_capacity(3);
        for face in font_system.db().faces() {
            if !slant_styles.contains(&face.style) {
                slant_styles.push(face.style);
            }
            if slant_styles.len() == 3 {
                break; // Style 只有 Normal/Italic/Oblique 三个取值，凑齐即可停
            }
        }

        let swash_cache = SwashCache::new();

        Self {
            width,
            height,
            scale_factor: 1.0,
            pixmap: RwLock::new(Pixmap::new(width, height).unwrap()),
            font_system: Mutex::new(font_system),
            swash_cache: Mutex::new(swash_cache),
            layers: RwLock::new(vec![Layer::new(width, height, vec![])]),
            clip_stack: RwLock::new(vec![]),
            saved_background: RwLock::new(None),
            clip_mask: Mutex::new(Vec::new()),
            clip_mask_hits: AtomicUsize::new(0),
            clip_mask_misses: AtomicUsize::new(0),
            clip_stats_reported: 0,
            text_width_cache: Mutex::new(std::collections::HashMap::new()),
            text_bitmap_cache: Mutex::new(std::collections::HashMap::new()),
            frame_reusable: false,
            damage: Mutex::new(Vec::new()),
            full_damage: AtomicBool::new(true),
            clear_rgba: [30, 30, 35, 255],
            present_rects: Mutex::new(None),
            window_id: 0,
            slant_styles,
        }
    }

    pub fn clear_layers_only(&self) {
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
    }

    /// 裁剪遮罩缓存的累计 `(命中, 未命中)` 次数（M12·W5 插桩）。
    ///
    /// 命中率偏低说明 [`CLIP_MASK_SLOTS`] 不够或页面在更多视口间高频交替裁剪；
    /// 供性能诊断与单测断言使用。
    pub fn clip_mask_stats(&self) -> (usize, usize) {
        (
            self.clip_mask_hits.load(Ordering::Relaxed),
            self.clip_mask_misses.load(Ordering::Relaxed),
        )
    }

    fn scale_transform(&self) -> Transform {
        Transform::from_scale(self.scale_factor, self.scale_factor)
    }

    /// 滚动 blit 的取整规则单点定义：区域 (x, y, w, h) 按**截断**映射到物理像素，
    /// 纵向位移 dy 按**四舍五入**得到搬运行数，返回 `(px, py, pw, ph, pdy)`。
    ///
    /// `blit_scroll`（实际搬运）与 `scroll_blit_geometry`（告知调用方哪些行没被写入、
    /// 必须补绘）共用此函数，两者永不漂移，调用方据此算出的条带与搬运严格互补。
    fn scroll_geom(&self, x: i32, y: i32, w: u32, h: u32, dy: f32) -> (i32, i32, i32, i32, i32) {
        let sf = self.scale_factor;
        (
            (x as f32 * sf) as i32,
            (y as f32 * sf) as i32,
            (w as f32 * sf) as i32,
            (h as f32 * sf) as i32,
            (dy * sf).round() as i32,
        )
    }

    /// 把框架的字体样式映射为可安全用于 shaping 的 `(Style, CacheKeyFlags)`。
    ///
    /// 请求的倾斜样式在当前字体库中没有对应字面时，退回 `Style::Normal` 并打上
    /// [`CacheKeyFlags::FAKE_ITALIC`]，改由光栅化阶段倾斜 14° 合成斜体——cosmic-text 的
    /// `Buffer::draw` 与本文件的子像素路径都识别该标记。既避免候选字面被过滤为空导致
    /// panic（成因见 [`TinySkiaRender::new`] 里的说明），又保留视觉上的斜体效果。
    /// 合成斜体只变换轮廓、不改变 advance 宽度，故宽度测量取 `.0`（Normal）即与实际绘制一致。
    fn style_attrs(&self, s: FontStyle) -> (Style, CacheKeyFlags) {
        let want = map_style(s);
        if want == Style::Normal || self.slant_styles.contains(&want) {
            (want, CacheKeyFlags::empty())
        } else {
            (Style::Normal, CacheKeyFlags::FAKE_ITALIC)
        }
    }

    /// 文本宽度测量核心：按字号与可选加粗/斜体/字体族做 cosmic-text shaping，返回逻辑像素宽度。
    /// 带 (text, size, bold, italic, family) 缓存，避免重复 shaping。
    fn measure_text_width(&self, text: &str, font_size: f32, bold: bool, italic: bool, family: Option<&str>) -> f32 {
        // 缓存命中检查
        let cache_key = (text.to_string(), font_size.to_bits(), bold, italic, family.map(|s| s.to_string()));
        if let Some(&w) = self.text_width_cache.lock().unwrap().get(&cache_key) {
            return w;
        }

        // font_size是逻辑像素，需要转为物理像素给cosmic-text
        let physical_font_size = font_size * self.scale_factor;
        let line_height = physical_font_size * 1.2;
        let metrics = Metrics::new(physical_font_size, line_height);

        let mut font_system = self.font_system.lock().unwrap();
        let mut buffer = Buffer::new(&mut font_system, metrics);
        let mut buffer = buffer.borrow_with(&mut font_system);
        buffer.set_size(None, None);

        // 常规字重保持既有 Attrs::new() 行为（不设 family），避免影响 TextArea 等既有测量；
        // 仅在富文本请求加粗/斜体时叠加对应字重/样式，请求指定字体族时叠加 family。
        let mut attrs = Attrs::new();
        if bold {
            attrs = attrs.weight(Weight::BOLD);
        }
        if italic {
            // 经 style_attrs 而非直接写 Style::Italic：字体库无斜体字面时硬要 Italic 会 panic。
            attrs = attrs.style(self.style_attrs(FontStyle::Italic).0);
        }
        if let Some(fam) = family {
            attrs = attrs.family(Family::Name(fam));
        }
        buffer.set_text(text, &attrs, Shaping::Advanced);
        buffer.shape_until_scroll(true);

        let mut max_width = 0.0f32;
        for run in buffer.layout_runs() {
            let run_width = run.line_w;
            if run_width > max_width {
                max_width = run_width;
            }
        }
        // 返回逻辑像素宽度
        let logical_width = if max_width > 0.0 { max_width } else { (text.len() as f32) * physical_font_size * 0.6 };
        let result = logical_width / self.scale_factor;
        // 写入缓存
        self.text_width_cache.lock().unwrap().insert(cache_key, result);
        result
    }

    /// 登记一个物理像素脏区（自动 clamp 到画布范围，丢弃空矩形）。超过上限则改走全量提交。
    fn add_damage(&self, x: i32, y: i32, w: i32, h: i32) {
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        // 负坐标以 0 为起点（相应缩短宽高）
        if x < 0 { w += x; x = 0; }
        if y < 0 { h += y; y = 0; }
        let pw = self.width as i32;
        let ph = self.height as i32;
        w = w.min(pw - x);
        h = h.min(ph - y);
        if w <= 0 || h <= 0 {
            return;
        }
        let mut d = self.damage.lock().unwrap();
        // 脏矩形过多时直接升级为全量提交，避免逐矩形拷贝/提交反而慢于整幅。
        if d.len() >= 48 {
            self.full_damage.store(true, Ordering::Relaxed);
            return;
        }
        d.push((x, y, w, h));
    }

    /// 将逻辑像素矩形（可选与另一逻辑矩形求交）转为物理像素脏区并登记。
    fn add_damage_logical(&self, x: f32, y: f32, w: f32, h: f32, clip: Option<(f32, f32, f32, f32)>) {
        let sf = self.scale_factor;
        let (mut x1, mut y1, mut x2, mut y2) = (x, y, x + w, y + h);
        if let Some((cx, cy, cw, ch)) = clip {
            x1 = x1.max(cx);
            y1 = y1.max(cy);
            x2 = x2.min(cx + cw);
            y2 = y2.min(cy + ch);
        }
        if x2 <= x1 || y2 <= y1 {
            return;
        }
        // 向外取整（floor 起点、ceil 终点）+ 1px 余量容纳抗锯齿边缘
        let px = x1.floor() * sf;
        let py = y1.floor() * sf;
        let px2 = x2.ceil() * sf;
        let py2 = y2.ceil() * sf;
        let rx = px.floor() as i32 - 1;
        let ry = py.floor() as i32 - 1;
        let rw = (px2.ceil() as i32) - rx + 1;
        let rh = (py2.ceil() as i32) - ry + 1;
        self.add_damage(rx, ry, rw, rh);
    }

    fn draw_rectangle(&self, rectangle: &Rectangle, draw_attr: &DrawAttr) {
        let w = rectangle.width as f32;
        let h = rectangle.height as f32;
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let has_radius = rectangle.radius.is_some() && !rectangle.radius.unwrap().is_zero();

        // 快速路径：轴对齐、无圆角、无描边、无用户变换的纯色/渐变矩形填充。
        // 本框架的裁剪区恒为轴对齐矩形（见 push_clip / clip_mask），故「矩形 ∩ 裁剪框」
        // 直接一次 fill_rect 即可，彻底省去通用路径里为每个 shape 分配 / 清零 / 填充整屏
        // clip mask 的巨额开销——这正是大量矩形背景被 ScrollView 视口裁剪时每帧耗时数十毫秒
        // 的主因（实测：42 个被裁剪矩形约占单帧光栅化耗时的一半）。
        // 渐变端点仍按原始矩形包围盒计算，仅把填充范围裁到交集，颜色分布与原路径完全一致。
        if !has_radius && draw_attr.stroke_attr.is_none() && draw_attr.transform.is_none() {
            if let Some(fill_attr) = &draw_attr.fill_attr {
                let clip = draw_attr
                    .clip_mask
                    .as_ref()
                    .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
                let (rx, ry, rw, rh) = match clip {
                    Some((cx, cy, cw, ch)) => {
                        let x0 = (rectangle.x as f32).max(cx);
                        let y0 = (rectangle.y as f32).max(cy);
                        let x1 = (rectangle.x as f32 + w).min(cx + cw);
                        let y1 = (rectangle.y as f32 + h).min(cy + ch);
                        (x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
                    }
                    None => (rectangle.x as f32, rectangle.y as f32, w, h),
                };
                if rw <= 0.0 || rh <= 0.0 {
                    return;
                }
                self.add_damage_logical(rx, ry, rw, rh, None);
                // 渐变按原始矩形求端点；填充只写交集区域（硬边裁剪，视口边界观感更正确）。
                let bounds = tiny_skia::Rect::from_xywh(rectangle.x as f32, rectangle.y as f32, w, h)
                    .or_else(|| tiny_skia::Rect::from_xywh(0.0, 0.0, 1.0, 1.0))
                    .unwrap();
                if let Some(paint) = self.paint_for(&fill_attr.color_style, bounds) {
                    if let Some(dst) = tiny_skia::Rect::from_xywh(rx, ry, rw, rh) {
                        self.pixmap
                            .write()
                            .unwrap()
                            .fill_rect(dst, &paint, self.scale_transform(), None);
                    }
                }
                return;
            }
        }

        let path;
        if !has_radius {
            path = PathBuilder::from_rect(tiny_skia::Rect::from_xywh(rectangle.x as f32, rectangle.y as f32, w, h).unwrap_or_else(|| {
                tiny_skia::Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap()
            }));
        } else {
            path = self.round_rectangle_path(rectangle);
        }
        self.draw_path(&path, draw_attr, false);
    }

    /// 生成圆角矩形的矢量路径
    /// 使用二次贝塞尔曲线近似四分之一圆弧
    /// 对于二次贝塞尔曲线近似 90° 圆弧，控制点距圆心距离 = r / cos(45°) = r * sqrt(2)
    /// 顺时针方向绘制：左上 → 右上 → 右下 → 左下
    fn round_rectangle_path(&self, rectangle: &Rectangle) -> Path {
        let radius = rectangle.radius.unwrap();
        let x = rectangle.x as f32;
        let y = rectangle.y as f32;
        let w = rectangle.width as f32;
        let h = rectangle.height as f32;
        let mut pb = PathBuilder::new();

        let tl = radius.top_left.to_f32();
        let tr = radius.top_right.to_f32();
        let br = radius.bottom_right.to_f32();
        let bl = radius.bottom_left.to_f32();

        // 从左上角圆弧的起点开始（顺时针方向）
        pb.move_to(x, y + tl);

        // 左上角圆弧：从 (x, y+tl) 到 (x+tl, y)
        // 圆心 (x+tl, y+tl)，控制点在圆心处（二次贝塞尔近似90°圆弧的控制点就是圆心）
        if tl > 0.0 {
            pb.quad_to(x, y, x + tl, y);
        } else {
            pb.line_to(x, y);
        }

        // 上边 → 右上角
        pb.line_to(x + w - tr, y);
        // 右上角：从 (x+w-tr, y) 到 (x+w, y+tr)
        // 圆心 (x+w-tr, y+tr)
        if tr > 0.0 {
            pb.quad_to(x + w, y, x + w, y + tr);
        } else {
            pb.line_to(x + w, y);
        }

        // 右边 → 右下角
        pb.line_to(x + w, y + h - br);
        // 右下角：从 (x+w, y+h-br) 到 (x+w-br, y+h)
        // 圆心 (x+w-br, y+h-br)
        if br > 0.0 {
            pb.quad_to(x + w, y + h, x + w - br, y + h);
        } else {
            pb.line_to(x + w, y + h);
        }

        // 下边 → 左下角
        pb.line_to(x + bl, y + h);
        // 左下角：从 (x+bl, y+h) 到 (x, y+h-bl)
        // 圆心 (x+bl, y+h-bl)
        if bl > 0.0 {
            pb.quad_to(x, y + h, x, y + h - bl);
        } else {
            pb.line_to(x, y + h);
        }

        // 左边回到起点
        pb.line_to(x, y + tl);
        pb.close();
        pb.finish().unwrap()
    }

    fn draw_circle(&self, circle: &Circle, draw_attr: &DrawAttr) {
        let path = PathBuilder::from_circle(circle.center_x, circle.center_y, circle.radius).unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    fn draw_ellipse(&self, ellipse: &Ellipse, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(ellipse.center.x as f32 - ellipse.radius_a, ellipse.center.y as f32);
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32 - ellipse.radius_a,
            ellipse.center.y as f32,
            ellipse.center.x as f32,
            ellipse.center.y as f32 - ellipse.radius_b,
            -180.0,
            ellipse.radius_a,
            ellipse.radius_b,
            false,
            true,
        );
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32,
            ellipse.center.y as f32 - ellipse.radius_b,
            ellipse.center.x as f32 + ellipse.radius_a,
            ellipse.center.y as f32,
            -90.0,
            ellipse.radius_b,
            ellipse.radius_a,
            false,
            true,
        );
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32 + ellipse.radius_a,
            ellipse.center.y as f32,
            ellipse.center.x as f32,
            ellipse.center.y as f32 + ellipse.radius_b,
            0.0,
            ellipse.radius_a,
            ellipse.radius_b,
            false,
            true,
        );
        Self::arc_to(
            &mut path_builder,
            ellipse.center.x as f32,
            ellipse.center.y as f32 + ellipse.radius_b,
            ellipse.center.x as f32 - ellipse.radius_a,
            ellipse.center.y as f32,
            -180.0,
            ellipse.radius_b,
            ellipse.radius_a,
            false,
            true,
        );
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    fn draw_ellipse_a(&self, ellipse_a: &EllipseA, draw_attr: &DrawAttr) {
        let path = PathBuilder::from_oval(Rect::from_xywh(ellipse_a.x as f32, ellipse_a.y as f32, ellipse_a.width as f32, ellipse_a.height as f32).unwrap()).unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    fn draw_triangle(&self, triangle: &Triangle, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(triangle.p1.x as f32, triangle.p1.y as f32);
        path_builder.line_to(triangle.p2.x as f32, triangle.p2.y as f32);
        path_builder.line_to(triangle.p3.x as f32, triangle.p3.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    fn draw_polygon(&self, polygon: &Polygon, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        let p = polygon.points.iter().next().unwrap();
        path_builder.move_to(p.x as f32, p.y as f32);
        for p in polygon.points.iter() {
            path_builder.line_to(p.x as f32, p.y as f32);
        }
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr, polygon.even_odd);
    }

    /// 绘制折线路径：多条子路径（线段/折线）合并为单个矢量路径，一次 stroke 完成。
    /// 相比逐条 draw_line，避免每段各自的 PathBuilder 构建、pixmap 写锁获取与脏区登记。
    fn draw_polyline(&self, polyline: &Polyline, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        let mut has_seg = false;
        for sub in polyline.subpaths.iter() {
            // 不足 2 点的子路径无法构成线段，跳过
            if sub.len() < 2 {
                continue;
            }
            path_builder.move_to(sub[0].x as f32, sub[0].y as f32);
            for p in sub.iter().skip(1) {
                path_builder.line_to(p.x as f32, p.y as f32);
            }
            has_seg = true;
        }
        if !has_seg {
            return;
        }
        // 开放折线：不调用 close()，避免首尾相连
        let path = match path_builder.finish() {
            Some(path) => path,
            None => return,
        };
        // 携带 fill_attr 时按几何上的奇偶标记选择填充规则（多子路径挖孔/圆环）
        self.draw_path(&path, draw_attr, polyline.even_odd);
    }

    /// 绘制扇形
    fn draw_sector(&self, sector: &Sector, draw_attr: &DrawAttr) {
        let radius_f = sector.radius as f32;
        let center_x_f = sector.center.x as f32;
        let center_y_f = sector.center.y as f32;
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(center_x_f, center_y_f);
        let x_start = center_x_f + radius_f * (sector.start_angle.cos());
        let y_start = center_y_f - radius_f * (sector.start_angle.sin());
        let x_end = center_x_f + radius_f * (sector.end_angle.cos());
        let y_end = center_y_f - radius_f * (sector.end_angle.sin());
        path_builder.line_to(x_start, y_start);
        Self::arc_to(
            &mut path_builder,
            x_start,
            y_start,
            x_end,
            y_end,
            sector.start_angle as f64,
            radius_f,
            radius_f,
            false,
            false,
        );
        path_builder.line_to(center_x_f, center_y_f);
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    fn draw_line(&self, line: &Line, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(line.p1.x as f32, line.p1.y as f32);
        path_builder.line_to(line.p2.x as f32, line.p2.y as f32);
        path_builder.close();
        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    /// 绘制圆弧
    fn draw_arc(&self, arc: &GraphicsArc, draw_attr: &DrawAttr) {
        let radius_f = arc.radius as f32;
        let cx = arc.center.x as f32;
        let cy = arc.center.y as f32;

        // 用线段近似圆弧，保证圆形精度
        let total_angle = arc.end_angle - arc.start_angle;
        let num_segments = ((total_angle.abs() * radius_f / 2.0).ceil() as usize).max(8);
        let step = total_angle / num_segments as f32;

        let mut path_builder = PathBuilder::new();
        let start_x = cx + radius_f * arc.start_angle.cos();
        let start_y = cy - radius_f * arc.start_angle.sin();
        path_builder.move_to(start_x, start_y);

        for i in 1..=num_segments {
            let angle = arc.start_angle + step * i as f32;
            let px = cx + radius_f * angle.cos();
            let py = cy - radius_f * angle.sin();
            path_builder.line_to(px, py);
        }

        let path = path_builder.finish().unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    /// 绘制文本（使用 cosmic-text 库进行高质量文本渲染）
    fn draw_image_shape(&self, img_data: &huiyu_gui_graphics::basic_shape::image_data::ImageData) {
        // RGBA → 预乘 alpha 转换。
        // 该转换只取决于像素数据本身（与目标位置/尺寸无关），因此当调用方已提供
        // 预乘数据（如 Image 控件缓存的缩放位图）时直接跳过，避免每次重绘都做
        // 整图的逐像素乘除运算与整块内存分配。
        let owned_premultiplied;
        let pixels: &[u8] = if img_data.premultiplied {
            &img_data.data
        } else {
            let mut premultiplied = Vec::with_capacity(img_data.data.len());
            for chunk in img_data.data.chunks(4) {
                let r = chunk[0] as u32;
                let g = chunk[1] as u32;
                let b = chunk[2] as u32;
                let a = chunk[3] as u32;
                premultiplied.push(((r * a + 128) / 255) as u8);
                premultiplied.push(((g * a + 128) / 255) as u8);
                premultiplied.push(((b * a + 128) / 255) as u8);
                premultiplied.push(chunk[3]);
            }
            owned_premultiplied = premultiplied;
            &owned_premultiplied
        };

        // 零拷贝：直接从像素切片构造 PixmapRef（Pattern 只需借用其数据），避免每帧对
        // 整幅（摄像头/大图可达数 MB）做 pixels.to_vec() 的无谓堆分配与内存拷贝。
        if let Some(src_ref) = tiny_skia::PixmapRef::from_bytes(pixels, img_data.width, img_data.height) {
            if let Ok(mut pixmap) = self.pixmap.write() {
                let sf = self.scale_factor;
                let img_w = img_data.width as f32;
                let img_h = img_data.height as f32;

                // 创建裁剪 Mask（与 draw_path 逻辑一致）
                let clip = if let Some(ref clip_rect) = img_data.clip {
                    let cw = clip_rect.get_width() * sf;
                    let ch = clip_rect.get_height() * sf;
                    if cw <= 0.0 || ch <= 0.0 {
                        return;
                    }
                    if let Some(tiny_rect) = tiny_skia::Rect::from_xywh(
                        clip_rect.get_x() * sf,
                        clip_rect.get_y() * sf,
                        cw,
                        ch
                    ) {
                        let mut mask = tiny_skia::Mask::new(self.width, self.height).unwrap();
                        let clip_path = PathBuilder::from_rect(tiny_rect);
                        mask.fill_path(
                            &clip_path,
                            tiny_skia::FillRule::Winding,
                            true,
                            Transform::identity()
                        );
                        Some(mask)
                    } else {
                        return;
                    }
                } else {
                    None
                };

                // 目标矩形（逻辑像素）
                let dst_rect = tiny_skia::Rect::from_xywh(
                    img_data.dst_x, img_data.dst_y,
                    img_data.dst_w, img_data.dst_h
                ).unwrap_or_else(|| tiny_skia::Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap());

                // Pattern transform: 将源图像素映射到逻辑坐标
                //   源图(0,0) → 逻辑(dst_x, dst_y)
                //   源图(img_w, img_h) → 逻辑(dst_x+dst_w, dst_y+dst_h)
                // 矩阵 = | dst_w/img_w  0  dst_x |
                //         | 0  dst_h/img_h  dst_y |
                //         | 0  0  1 |
                let pattern_transform = Transform::from_row(
                    img_data.dst_w / img_w, 0.0, 0.0, img_data.dst_h / img_h,
                    img_data.dst_x, img_data.dst_y,
                );
                // 重采样档按目标物理像素面积自适应：大图（摄像头/视频连续帧、放大铺满的
                // 预览）用 Bilinear——Bicubic 对数百万目标像素逐帧重采样是主要光栅开销，而大图
                // 放大场景下 Bilinear 与 Bicubic 视觉差异极小；小图（图标/头像）仍用 Bicubic 保住
                // 清晰度（其目标像素少，Bicubic 代价可忽略）。阈值 30 万物理像素（≈550×550）。
                let dst_phys_area = (img_data.dst_w * sf) * (img_data.dst_h * sf);
                let quality = if dst_phys_area >= 300_000.0 {
                    tiny_skia::FilterQuality::Bilinear
                } else {
                    tiny_skia::FilterQuality::Bicubic
                };
                let pattern = tiny_skia::Pattern::new(
                    src_ref,
                    tiny_skia::SpreadMode::Pad,
                    quality,
                    1.0,
                    pattern_transform,
                );

                let mut paint = Paint::default();
                paint.shader = pattern;

                // 登记脏区：目标绘制矩形（逻辑）与 clip 求交
                {
                    let clip = img_data
                        .clip
                        .as_ref()
                        .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
                    self.add_damage_logical(
                        img_data.dst_x,
                        img_data.dst_y,
                        img_data.dst_w,
                        img_data.dst_h,
                        clip,
                    );
                }

                // fill_rect 使用 scale_transform 处理 DPI 缩放，与其他 Shape 一致
                pixmap.fill_rect(dst_rect, &paint, self.scale_transform(), clip.as_ref());
            }
        }
    }

    fn draw_text_shape(&self, text: &Text, draw_attr: &DrawAttr) {
        let color = match &draw_attr.fill_attr {
            Some(fill_attr) => match &fill_attr.color_style {
                ColorStyle::Color(c) => CosmicColor::rgba(c.red, c.green, c.blue, c.alpha),
                _ => CosmicColor::rgb(0, 0, 0),
            },
            None => CosmicColor::rgb(0, 0, 0),
        };
        let color_bits = {
            let (r, g, b, a) = color.as_rgba_tuple();
            ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32)
        };

        // 将逻辑像素的clip_rect转为物理像素
        let clip_rect = draw_attr.clip_mask.as_ref().map(|rect| {
            let sf = self.scale_factor;
            ((rect.get_x() * sf) as i32, (rect.get_y() * sf) as i32,
             ((rect.get_x() + rect.get_width()) * sf) as i32,
             ((rect.get_y() + rect.get_height()) * sf) as i32)
        });

        // 文本位置转为物理像素
        let physical_x = (text.x as f32 * self.scale_factor) as i32;
        let physical_y = (text.y as f32 * self.scale_factor) as i32;

        // 缓存 key：文本内容 + 字体族 + 字号 + 颜色 + 缩放因子 + 字重 + 样式。必须包含字体族，否则不同组件
        // （如 collapse 用 "Microsoft YaHei"、label 用 theme.font_family）若文本/字号/颜色
        // 相同会复用错误的字形位图，导致 tree/collapse 等文本渲染不正确。含 scale_factor 是
        // 因为位图按物理字号光栅化——Per-Monitor V2 下窗口跨不同 DPI 的屏幕移动时，同一逻辑
        // 字号对应不同的物理光栅，若不纳入 key 会复用错误分辨率的位图（表现为文字发虚或过小）。
        // 含 weight/style 判别值是因为富文本的同一段文本可能以不同字重/样式绘制，需区分缓存。
        let cache_key = (
            text.content.clone(),
            text.font.family.clone(),
            text.font.size.to_bits(),
            color_bits,
            self.scale_factor.to_bits(),
            text.font.weight as u32,
            text.font.style as u32,
        );

        // 尝试命中文本位图缓存：命中则直接 blit 缓存位图到目标位置，跳过昂贵的 shaping/光栅化
        if let Some(cached) = self.text_bitmap_cache.lock().unwrap().get(&cache_key) {
            self.blit_cached_text(&cached, physical_x, physical_y, &clip_rect);
            return;
        }

        // 未命中：执行真实的字形光栅化
        // 缓存位图四周预留 TEXT_CACHE_PAD 像素，用于容纳字形的 side bearing /
        // 上下伸部（如 g、y、p 的下沉），避免最后一个字或字符边缘被裁切。
        // 文字超采样：以 TEXT_SUPERSAMPLE× 物理分辨率光栅化字形，再盒式降采样回物理尺寸。
        // 灰度 AA 在小字号 / 低 DPI（如 100% 屏）下边缘覆盖度计算粗糙、笔画发虚；先在更高分辨率
        // 求覆盖度再平均，可得到更平滑、更接近字形真实轮廓的边缘过渡，缓解发虚。位图仍按物理尺寸
        // 缓存与 blit，故对滚动、脏区、缓存 key 等下游逻辑完全透明。倍率为 1 时等价于原始 1× 路径。
        // 子像素分支：低 DPI（scale_factor < 1.5，典型 100% 屏）且开关开启时走 ClearType 风格
        // LCD 子像素光栅化；否则走原灰度 AA 路径（含超采样基础设施，ss 恒为 1）。
        // 含彩色 emoji/符号的文本强制走 AA 路径——子像素路径无法合成彩色位图字形会画成空白。
        let cached = if TEXT_SUBPIXEL && self.scale_factor < 1.5 && !contains_color_emoji(&text.content) {
            self.rasterize_text_subpixel(text, color)
        } else {
        let ss = TEXT_SUPERSAMPLE as f32;
        let physical_font_size = text.font.size * self.scale_factor;
        let render_font_size = physical_font_size * ss;
        let render_line_height = render_font_size * 1.2;
        let metrics = Metrics::new(render_font_size, render_line_height);

        let mut font_system = self.font_system.lock().unwrap();
        let mut buffer = Buffer::new(&mut font_system, metrics);

        let mut buffer = buffer.borrow_with(&mut font_system);

        // max_width 转为物理像素后再按超采样倍率放大（render 空间）
        let max_width = text.max_width.map(|w| w as f32 * self.scale_factor * ss);
        buffer.set_size(max_width, None);

        // 样式经 style_attrs 折算：无真斜体字面时退化为 Normal 字面 + FAKE_ITALIC 合成斜体。
        let (style, flags) = self.style_attrs(text.font.style);
        let attrs = Attrs::new()
            .family(Family::Name(&text.font.family))
            .weight(map_weight(text.font.weight))
            .style(style)
            .cache_key_flags(flags);
        buffer.set_text(&text.content, &attrs, Shaping::Advanced);
        buffer.shape_until_scroll(true);

        // 使用与实际光栅化完全相同的布局（同一字体、字号）测量精确行宽（render 空间），
        // 而非 get_text_width（其内部用默认字体族测量）。否则当文本字体与默认字体
        // 宽度不一致时，位图宽度会偏小，导致 tree/collapse 等组件文本末字被裁切。
        let mut text_line_w = 0.0f32;
        for run in buffer.layout_runs() {
            if run.line_w > text_line_w {
                text_line_w = run.line_w;
            }
        }

        // 高分辨率临时位图（render 空间）：尺寸 = render 文本尺寸 + 两侧各 PAD×ss 余量
        let pad_r = TEXT_CACHE_PAD * TEXT_SUPERSAMPLE as i32;
        let rw = ((text_line_w.ceil() as i32) + pad_r * 2).max(1) as u32;
        let rh = ((render_line_height.ceil() as i32) + pad_r * 2).max(1) as u32;
        let mut rdata = vec![0u8; (rw * rh * 4) as usize];

        let mut swash_cache = self.swash_cache.lock().unwrap();

        // 光栅化到 rdata（相对原点 (PAD×ss, PAD×ss)），而非直接写 pixmap。
        buffer.draw(&mut swash_cache, color, |x, y, w, h, color| {
            let (cr, cg, cb, ca) = color.as_rgba_tuple();
            if ca == 0 {
                return;
            }
            let bx = x + pad_r;
            let by = y + pad_r;
            let inv_a = 255u16.saturating_sub(ca as u16);
            for row in 0..h as i32 {
                let py = by + row;
                if py < 0 || py as u32 >= rh {
                    continue;
                }
                let row_start = (py as usize) * (rw as usize);
                for col in 0..w as i32 {
                    let px = bx + col;
                    if px < 0 || px as u32 >= rw {
                        continue;
                    }
                    let dst_idx = (row_start + px as usize) * 4;
                    rdata[dst_idx]     = ((inv_a as u32 * rdata[dst_idx]     as u32 + ca as u32 * cr as u32) >> 8) as u8;
                    rdata[dst_idx + 1] = ((inv_a as u32 * rdata[dst_idx + 1] as u32 + ca as u32 * cg as u32) >> 8) as u8;
                    rdata[dst_idx + 2] = ((inv_a as u32 * rdata[dst_idx + 2] as u32 + ca as u32 * cb as u32) >> 8) as u8;
                    rdata[dst_idx + 3] = ((inv_a as u32 * rdata[dst_idx + 3] as u32 + ca as u32 * ca as u32) >> 8) as u8;
                }
            }
        });
        drop(swash_cache);

        // 盒式降采样：render 空间 rw×rh → 物理空间 fw×fh（每 ss×ss 块求平均），保持位图与 blit 契约不变
        let fw = (rw / TEXT_SUPERSAMPLE as u32).max(1);
        let fh = (rh / TEXT_SUPERSAMPLE as u32).max(1);
        let mut bmp_data = vec![0u8; (fw * fh * 4) as usize];
        let n = (TEXT_SUPERSAMPLE * TEXT_SUPERSAMPLE) as u32;
        for fy in 0..fh {
            for fx in 0..fw {
                let mut acc = [0u32; 4];
                for sy in 0..TEXT_SUPERSAMPLE as u32 {
                    for sx in 0..TEXT_SUPERSAMPLE as u32 {
                        let ry = fy * TEXT_SUPERSAMPLE as u32 + sy;
                        let rx = fx * TEXT_SUPERSAMPLE as u32 + sx;
                        if ry < rh && rx < rw {
                            let i = ((ry as usize) * (rw as usize) + rx as usize) * 4;
                            for c in 0..4 {
                                acc[c] += rdata[i + c] as u32;
                            }
                        }
                    }
                }
                let o = ((fy as usize) * (fw as usize) + fx as usize) * 4;
                for c in 0..4 {
                    bmp_data[o + c] = (acc[c] / n) as u8;
                }
            }
        }

        CachedTextBitmap { w: fw, h: fh, data: bmp_data, subpixel: false, text_rgb: [0, 0, 0] }
        };
        // 先 blit 到目标（带 clip），再存入缓存供后续复用
        self.blit_cached_text(&cached, physical_x, physical_y, &clip_rect);
        self.text_bitmap_cache.lock().unwrap().insert(cache_key, cached);
    }

    /// 以 ClearType 风格 LCD 子像素（swash `Format::Subpixel`）光栅化单行文本，返回子像素缓存位图。
    ///
    /// 绕过 cosmic-text 的 `Buffer::draw`（其内部 `with_pixels` 只处理灰度 `Content::Mask`，
    /// 对 `Content::SubpixelMask` 直接忽略），改为逐字形自建 `ScaleContext` 并以 `hint(true)` +
    /// `Format::Subpixel` 渲染，得到每像素 R/G/B 三子像素覆盖度。因 `get_font` 需 `&mut font_system`
    /// 与 `buffer` 的可变借用冲突，故先在布局阶段把字形收集为 `GlyphJob` 列表、释放借用后再光栅化。
    fn rasterize_text_subpixel(&self, text: &Text, color: CosmicColor) -> CachedTextBitmap {
        let physical_font_size = text.font.size * self.scale_factor;
        let line_height = physical_font_size * 1.2;
        let metrics = Metrics::new(physical_font_size, line_height);

        // 布局阶段：收集字形任务 + 测量行宽。buffer 可变借用 font_system，故结束后再光栅化。
        let (jobs, text_line_w) = {
            let mut font_system = self.font_system.lock().unwrap();
            let mut buffer = Buffer::new(&mut font_system, metrics);
            let mut buffer = buffer.borrow_with(&mut font_system);
            let max_width = text.max_width.map(|w| w as f32 * self.scale_factor);
            buffer.set_size(max_width, None);
            // 样式经 style_attrs 折算：无真斜体字面时退化为 Normal 字面 + FAKE_ITALIC 合成斜体
            // （下方光栅化循环按该标记对轮廓做 14° 斜切）。
            let (style, flags) = self.style_attrs(text.font.style);
            let attrs = Attrs::new()
                .family(Family::Name(&text.font.family))
                .weight(map_weight(text.font.weight))
                .style(style)
                .cache_key_flags(flags);
            buffer.set_text(&text.content, &attrs, Shaping::Advanced);
            buffer.shape_until_scroll(true);

            let mut line_w = 0.0f32;
            let mut jobs: Vec<GlyphJob> = Vec::new();
            for run in buffer.layout_runs() {
                if run.line_w > line_w {
                    line_w = run.line_w;
                }
                let line_y = run.line_y as i32;
                for glyph in run.glyphs.iter() {
                    let pg = glyph.physical((0., 0.), 1.0);
                    jobs.push(GlyphJob {
                        cache_key: pg.cache_key,
                        x: pg.x,
                        y: line_y + pg.y,
                    });
                }
            }
            (jobs, line_w)
        }; // font_system 可变借用在此释放

        let bmp_w = ((text_line_w.ceil() as i32) + TEXT_CACHE_PAD * 2).max(1) as u32;
        let bmp_h = ((line_height.ceil() as i32) + TEXT_CACHE_PAD * 2).max(1) as u32;
        // 每像素 3 字节子像素覆盖度（R/G/B）
        let mut cov = vec![0u8; (bmp_w * bmp_h * 3) as usize];

        let mut font_system = self.font_system.lock().unwrap();
        let mut context = swash::scale::ScaleContext::new();
        for job in &jobs {
            let ck = job.cache_key;
            let font = match font_system.get_font(ck.font_id) {
                Some(f) => f,
                None => continue,
            };
            let sfont = font.as_swash();
            let size = f32::from_bits(ck.font_size_bits);
            let mut scaler = context.builder(sfont).size(size).hint(true).build();
            let offset = swash::zeno::Vector::new(ck.x_bin.as_float(), ck.y_bin.as_float());
            let transform = if ck.flags.contains(CacheKeyFlags::FAKE_ITALIC) {
                Some(swash::zeno::Transform::skew(
                    swash::zeno::Angle::from_degrees(14.0),
                    swash::zeno::Angle::from_degrees(0.0),
                ))
            } else {
                None
            };
            let image = swash::scale::Render::new(&[
                swash::scale::Source::ColorOutline(0),
                swash::scale::Source::ColorBitmap(swash::scale::StrikeWith::BestFit),
                swash::scale::Source::Outline,
            ])
            .format(swash::zeno::Format::Subpixel)
            .offset(offset)
            .transform(transform)
            .render(&mut scaler, ck.glyph_id);

            let img = match image {
                Some(i) => i,
                None => continue,
            };
            let gx = job.x + img.placement.left + TEXT_CACHE_PAD;
            let gy = job.y - img.placement.top + TEXT_CACHE_PAD;
            let w = img.placement.width as usize;
            let h = img.placement.height as usize;
            match img.content {
                // LCD 子像素掩码：每像素 4 字节（R/G/B 覆盖度 + A=0）
                swash::scale::image::Content::SubpixelMask => {
                    for oy in 0..h {
                        for ox in 0..w {
                            let px = gx + ox as i32;
                            let py = gy + oy as i32;
                            if px < 0 || py < 0 || px as u32 >= bmp_w || py as u32 >= bmp_h {
                                continue;
                            }
                            let si = (oy * w + ox) * 4;
                            let di = ((py as usize) * (bmp_w as usize) + px as usize) * 3;
                            for c in 0..3 {
                                let src = img.data[si + c];
                                if src > cov[di + c] {
                                    cov[di + c] = src;
                                }
                            }
                        }
                    }
                }
                // 灰度掩码（位图 emoji 等）：把单通道覆盖度复制到 R/G/B
                swash::scale::image::Content::Mask => {
                    for oy in 0..h {
                        for ox in 0..w {
                            let px = gx + ox as i32;
                            let py = gy + oy as i32;
                            if px < 0 || py < 0 || px as u32 >= bmp_w || py as u32 >= bmp_h {
                                continue;
                            }
                            let si = oy * w + ox;
                            let di = ((py as usize) * (bmp_w as usize) + px as usize) * 3;
                            let src = img.data[si];
                            for c in 0..3 {
                                if src > cov[di + c] {
                                    cov[di + c] = src;
                                }
                            }
                        }
                    }
                }
                // 彩色位图（emoji）：子像素路径无法处理，跳过（极少见）
                swash::scale::image::Content::Color => {}
            }
        }

        let (cr, cg, cb, _) = color.as_rgba_tuple();
        CachedTextBitmap {
            w: bmp_w,
            h: bmp_h,
            data: cov,
            subpixel: true,
            text_rgb: [cr, cg, cb],
        }
    }

    /// 将缓存的文本位图 blit 到 pixmap 的目标物理坐标，并应用 clip 裁剪
    fn blit_cached_text(&self, cached: &CachedTextBitmap, physical_x: i32, physical_y: i32, clip_rect: &Option<(i32, i32, i32, i32)>) {
        let mut pixmap = self.pixmap.write().unwrap();
        let pixmap_width = pixmap.width();
        let pixmap_height = pixmap.height();
        let pixmap_data = pixmap.data_mut();
        let bmp_w = cached.w as i32;
        let bmp_h = cached.h as i32;
        // 缓存内字形原点相对 (TEXT_CACHE_PAD, TEXT_CACHE_PAD)，blit 时目标坐标需减去该 padding
        let origin_x = physical_x - TEXT_CACHE_PAD;
        let origin_y = physical_y - TEXT_CACHE_PAD;

        // 登记脏区：实际 blit 的位图矩形（物理像素）与 clip 求交
        {
            let (mut x1, mut y1) = (origin_x, origin_y);
            let (mut x2, mut y2) = (origin_x + bmp_w, origin_y + bmp_h);
            if let Some((cx1, cy1, cx2, cy2)) = *clip_rect {
                x1 = x1.max(cx1);
                y1 = y1.max(cy1);
                x2 = x2.min(cx2);
                y2 = y2.min(cy2);
            }
            self.add_damage(x1, y1, x2 - x1, y2 - y1);
        }

        // 子像素分支：data 为每像素 3 字节 R/G/B 覆盖度，pixmap 为 RGBA 字节序（byte0=R）。
        // 把红/绿/蓝子像素覆盖度分别混合到背景对应通道：dst = dst*(255-cov)/255 + text*cov/255。
        if cached.subpixel {
            let [tr, tg, tb] = cached.text_rgb;
            for by in 0..bmp_h {
                let draw_y = origin_y + by;
                if draw_y < 0 || (draw_y as u32) >= pixmap_height {
                    continue;
                }
                if let Some((_, clip_y1, _, clip_y2)) = clip_rect {
                    if draw_y < *clip_y1 || draw_y >= *clip_y2 {
                        continue;
                    }
                }
                let dst_row_start = (draw_y as usize) * (pixmap_width as usize);
                let src_row_start = (by as usize) * (bmp_w as usize);
                for bx in 0..bmp_w {
                    let draw_x = origin_x + bx;
                    if draw_x < 0 || (draw_x as u32) >= pixmap_width {
                        continue;
                    }
                    if let Some((clip_x1, _, clip_x2, _)) = clip_rect {
                        if draw_x < *clip_x1 || draw_x >= *clip_x2 {
                            continue;
                        }
                    }
                    let src_idx = (src_row_start + bx as usize) * 3;
                    let (cov_r, cov_g, cov_b) =
                        (cached.data[src_idx], cached.data[src_idx + 1], cached.data[src_idx + 2]);
                    if cov_r == 0 && cov_g == 0 && cov_b == 0 {
                        continue;
                    }
                    // 彩边抑制：将三通道覆盖度向均值靠拢（fr=0 时保持纯子像素，fr=100 时退化为灰度）。
                    let (cr, cg, cb) = if TEXT_SUBPIXEL_FRINGE == 0 {
                        (cov_r as u32, cov_g as u32, cov_b as u32)
                    } else {
                        let fr = TEXT_SUBPIXEL_FRINGE;
                        let mean = (cov_r as u32 + cov_g as u32 + cov_b as u32) / 3;
                        (
                            (cov_r as u32 * (100 - fr) + mean * fr) / 100,
                            (cov_g as u32 * (100 - fr) + mean * fr) / 100,
                            (cov_b as u32 * (100 - fr) + mean * fr) / 100,
                        )
                    };
                    let dst_idx = (dst_row_start + draw_x as usize) * 4;
                    pixmap_data[dst_idx]     = ((pixmap_data[dst_idx]     as u32 * (255 - cr) + tr as u32 * cr) / 255) as u8;
                    pixmap_data[dst_idx + 1] = ((pixmap_data[dst_idx + 1] as u32 * (255 - cg) + tg as u32 * cg) / 255) as u8;
                    pixmap_data[dst_idx + 2] = ((pixmap_data[dst_idx + 2] as u32 * (255 - cb) + tb as u32 * cb) / 255) as u8;
                }
            }
            return;
        }

        for by in 0..bmp_h {
            let draw_y = origin_y + by;
            if draw_y < 0 || (draw_y as u32) >= pixmap_height {
                continue;
            }
            if let Some((_, clip_y1, _, clip_y2)) = clip_rect {
                if draw_y < *clip_y1 || draw_y >= *clip_y2 {
                    continue;
                }
            }
            let dst_row_start = (draw_y as usize) * (pixmap_width as usize);
            let src_row_start = (by as usize) * (bmp_w as usize);
            for bx in 0..bmp_w {
                let draw_x = origin_x + bx;
                if draw_x < 0 || (draw_x as u32) >= pixmap_width {
                    continue;
                }
                if let Some((clip_x1, _, clip_x2, _)) = clip_rect {
                    if draw_x < *clip_x1 || draw_x >= *clip_x2 {
                        continue;
                    }
                }
                let src_idx = (src_row_start + bx as usize) * 4;
                let sa = cached.data[src_idx + 3];
                if sa == 0 {
                    continue;
                }
                let dst_idx = (dst_row_start + draw_x as usize) * 4;
                let inv_a = 255u16.saturating_sub(sa as u16);
                let (sr, sg, sb) = (cached.data[src_idx] as u32, cached.data[src_idx + 1] as u32, cached.data[src_idx + 2] as u32);
                pixmap_data[dst_idx]     = ((inv_a as u32 * pixmap_data[dst_idx]     as u32 + sa as u32 * sr) >> 8) as u8;
                pixmap_data[dst_idx + 1] = ((inv_a as u32 * pixmap_data[dst_idx + 1] as u32 + sa as u32 * sg) >> 8) as u8;
                pixmap_data[dst_idx + 2] = ((inv_a as u32 * pixmap_data[dst_idx + 2] as u32 + sa as u32 * sb) >> 8) as u8;
                pixmap_data[dst_idx + 3] = ((inv_a as u32 * pixmap_data[dst_idx + 3] as u32 + sa as u32 * sa as u32) >> 8) as u8;
            }
        }
    }

    /// 绘制通用路径（支持填充和描边）
    ///
    /// `even_odd`：填充时是否使用奇偶规则（Even-Odd），由携带该属性的几何体
    /// （Polygon/Polyline）传入；仅对 fill 生效，描边不受影响。
    fn draw_path(&self, path: &Path, draw_attr: &DrawAttr, even_odd: bool) {
        // 用户变换矩阵（逻辑空间）与 DPI 缩放复合：device = S(scale_factor) · U
        let transform = match draw_attr.transform {
            Some(u) => {
                let sf = self.scale_factor;
                Transform::from_row(u.a * sf, u.b * sf, u.c * sf, u.d * sf, u.e * sf, u.f * sf)
            }
            None => self.scale_transform(),
        };
        // 构建裁剪 Mask：若与上一次构建所用的 clip 矩形完全相同，则直接复用已填充好
        // 的 mask，跳过 clear()+fill_path()。同一父容器视口下多个子 shape 共享同一
        // clip 极为常见（如 ScrollView 内的边框/滚动条/动画），原逻辑每个 shape 都清零
        // 一次全屏 mask，是"只重绘一小块动画、却仍耗时数毫秒"的主要来源。
        // clip 不同时也不再整幅 `clear()`：只清上一轮 `fill_path` 真正写过的那块区域，
        // 代价与裁剪窗口面积成正比而非与全屏面积成正比（见 [`ClipMaskCache::filled`]）。
        let (clip, clip_cache) = if let Some(rect) = &draw_attr.clip_mask {
            let sf = self.scale_factor;
            let cw = rect.get_width() * sf;
            let ch = rect.get_height() * sf;
            if cw <= 0.0 || ch <= 0.0 {
                return; // 裁剪区域无效，跳过绘制
            }
            let tiny_rect = match tiny_skia::Rect::from_xywh(
                rect.get_x() * sf,
                rect.get_y() * sf,
                cw,
                ch,
            ) {
                Some(r) => r,
                None => return, // 裁剪矩形无效，跳过绘制
            };
            // 全幅裁剪等价于无裁剪：直接走免遮罩直绘分支（省掉一次全屏 mask 建立/查找）。
            if tiny_rect.x() <= 0.0
                && tiny_rect.y() <= 0.0
                && cw >= self.width as f32
                && ch >= self.height as f32
            {
                (None, None)
            } else {
                let key = [
                    rect.get_x().to_bits(),
                    rect.get_y().to_bits(),
                    cw.to_bits(),
                    ch.to_bits(),
                ];
                let region = mask_fill_region(tiny_rect, self.width, self.height);
                let clip_path = PathBuilder::from_rect(tiny_rect);
                let mut slots = self.clip_mask.lock().unwrap();
                let entry = match slots.iter().position(|c| c.key == key) {
                    // 命中：取出该槽（绘制后放回末尾，维持 LRU 顺序），零成本复用。
                    Some(pos) => {
                        self.clip_mask_hits.fetch_add(1, Ordering::Relaxed);
                        slots.remove(pos)
                    }
                    // 未命中：优先复用最旧的槽（只清它自己写过的区域，代价与旧 clip 面积
                    // 成正比），不足槽数时新建。`Mask::new` 已是零填充，无需 clear。
                    None => {
                        self.clip_mask_misses.fetch_add(1, Ordering::Relaxed);
                        if slots.len() >= CLIP_MASK_SLOTS {
                            let mut c = slots.remove(0);
                            let (ox, oy, ow, oh) = c.filled;
                            clear_mask_region(&mut c.mask, ox, oy, ow, oh);
                            c.mask.fill_path(&clip_path, tiny_skia::FillRule::Winding, true, Transform::identity());
                            c.key = key;
                            c.filled = region;
                            c
                        } else {
                            ClipMaskCache {
                                mask: {
                                    let mut m = tiny_skia::Mask::new(self.width, self.height).unwrap();
                                    m.fill_path(&clip_path, tiny_skia::FillRule::Winding, true, Transform::identity());
                                    m
                                },
                                key,
                                filled: region,
                            }
                        }
                    }
                };
                // 缓存锁到此释放：绘制阶段只借 mask 本体（与 pixmap 各持一把锁）。
                drop(slots);
                let (mask, key, filled) = (entry.mask, entry.key, entry.filled);
                (Some(mask), Some((key, filled)))
            }
        } else {
            (None, None)
        };
        
        // 登记脏区：路径包围盒（含描边宽度，与 clip 求交）。所有矢量图形都经此方法，
        // 故一处登记即覆盖矩形/圆/椭圆/多边形/线/弧/扇形等全部填充与描边绘制。
        // 存在用户变换时：把包围盒四角经矩阵映射后取轴对齐外接盒；描边宽度也被
        // 矩阵放大，垫存量按最大缩放因子放大，保证旋转/缩放下脏区保守覆盖。
        {
            let b = path.bounds();
            let (bx, by, bw, bh) = match draw_attr.transform {
                Some(u) => {
                    let (x1, y1, x2, y2) = u.map_rect(b.x(), b.y(), b.width(), b.height());
                    (x1, y1, x2 - x1, y2 - y1)
                }
                None => (b.x(), b.y(), b.width(), b.height()),
            };
            let pad = draw_attr.stroke_attr.as_ref().map(|s| s.line_width as f32).unwrap_or(0.0)
                * draw_attr.transform.map(|u| u.max_scale()).unwrap_or(1.0)
                + 1.0;
            let clip = draw_attr
                .clip_mask
                .as_ref()
                .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
            self.add_damage_logical(
                bx - pad,
                by - pad,
                bw + pad * 2.0,
                bh + pad * 2.0,
                clip,
            );
        }

        if let Some(fill_attr) = &draw_attr.fill_attr {
            self.draw_fill_path_with_clip(path, fill_attr, clip.as_ref(), transform, even_odd);
        }
        if let Some(stroke_path) = &draw_attr.stroke_attr {
            self.draw_stroke_path_with_clip(path, stroke_path, clip.as_ref(), transform);
        }

        // 归还 mask 到缓存末尾（LRU 最新）；超出槽数时丢弃最旧一槽（防御）。
        if let (Some(mask), Some((key, filled))) = (clip, clip_cache) {
            let mut slots = self.clip_mask.lock().unwrap();
            slots.push(ClipMaskCache { mask, key, filled });
            if slots.len() > CLIP_MASK_SLOTS {
                slots.remove(0);
            }
        }
    }

    /// 带裁剪区域的描边路径绘制
    fn draw_stroke_path_with_clip(&self, path: &Path, stroke_attr: &StrokeAttr, clip: Option<&tiny_skia::Mask>, transform: Transform) {
        if let Some(paint) = self.paint_for(&stroke_attr.color_style, path.bounds()) {
            self.pixmap.write().unwrap().stroke_path(
                path,
                &paint,
                &tiny_skia::Stroke {
                    width: stroke_attr.line_width as f32,
                    ..Default::default()
                },
                transform,
                clip,
            );
        }
    }

    /// 带裁剪区域的填充路径绘制；`even_odd` 为 true 时采用奇偶填充规则
    fn draw_fill_path_with_clip(&self, path: &Path, fill_attr: &FillAttr, clip: Option<&tiny_skia::Mask>, transform: Transform, even_odd: bool) {
        let rule = if even_odd { FillRule::EvenOdd } else { FillRule::Winding };
        if let Some(paint) = self.paint_for(&fill_attr.color_style, path.bounds()) {
            self.pixmap.write().unwrap().fill_path(
                path,
                &paint,
                rule,
                transform,
                clip,
            );
        }
    }

    /// 无裁剪区域的描边路径绘制
    #[allow(dead_code)]
    fn draw_stroke_path(&self, path: &Path, stroke_attr: &StrokeAttr) {
        let transform = self.scale_transform();
        if let Some(paint) = self.paint_for(&stroke_attr.color_style, path.bounds()) {
            self.pixmap.write().unwrap().stroke_path(
                path,
                &paint,
                &tiny_skia::Stroke {
                    width: stroke_attr.line_width as f32,
                    ..Default::default()
                },
                transform,
                None,
            );
        }
    }

    #[allow(dead_code)]
    fn draw_fill_path(&self, path: &Path, fill_attr: &FillAttr) {
        let transform = self.scale_transform();
        if let Some(paint) = self.paint_for(&fill_attr.color_style, path.bounds()) {
            self.pixmap.write().unwrap().fill_path(
                path,
                &paint,
                FillRule::default(),
                transform,
                None,
            );
        }
    }

    /// 按颜色样式与图形包围盒构造 tiny-skia Paint。
    ///
    /// - 纯色/透明：与旧逻辑一致，直接设色或留默认。
    /// - 渐变：`bounds` 为路径自身坐标系（未含 DPI 变换）的包围盒；渐变端点在此空间计算，
    ///   再由 `fill_path`/`stroke_path` 把同一个 `transform` 同时作用于 path 几何与 shader
    ///   （见 tiny-skia painter.rs），从而让渐变随图形一起缩放到设备坐标、始终对齐包围盒。
    ///
    /// 返回 `None` 表示该渐变退化到无法绘制（无有效色标），调用方应跳过绘制而非回退黑色。
    fn paint_for(&self, color_style: &ColorStyle, bounds: Rect) -> Option<Paint<'static>> {
        let mut paint = Paint::default();
        paint.anti_alias = true;
        match color_style {
            ColorStyle::Gradient(grad) => {
                paint.shader = Self::gradient_shader(grad, bounds)?;
            }
            ColorStyle::Color(color) => {
                paint.set_color(tiny_skia::Color::from_rgba8(color.red, color.green, color.blue, color.alpha));
            }
            ColorStyle::None => {}
        }
        Some(paint)
    }

    /// 构造线性渐变的 tiny-skia 色标数组。
    /// `rates` 缺省或长度与颜色数不符时按 0..1 均匀分布兜底；单色时位置记 0。
    /// 因 `GradientStop::position` 非公开字段，先以 `(位置, 颜色)` 元组排序再转色标，保证升序。
    fn build_linear_stops(gradient: &Gradient) -> Vec<tiny_skia::GradientStop> {
        let n = gradient.colors.len();
        if n == 0 {
            return Vec::new();
        }
        let has_rates = gradient.rates.len() == n;
        let mut pairs: Vec<(f32, tiny_skia::Color)> = gradient
            .colors
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let pos = if has_rates {
                    gradient.rates[i].clamp(0.0, 1.0)
                } else if n == 1 {
                    0.0
                } else {
                    i as f32 / (n as f32 - 1.0)
                };
                (pos, tiny_skia::Color::from_rgba8(c.red, c.green, c.blue, c.alpha))
            })
            .collect();
        pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        pairs
            .into_iter()
            .map(|(pos, color)| tiny_skia::GradientStop::new(pos, color))
            .collect()
    }

    /// 沿 `dir` 过包围盒中心求渐变起止点（图像坐标：x 右、y 下）。
    /// 半程长取方向在各轴上的投影跨度，保证渐变覆盖整个包围盒；方向退化（零向量/非有限）时回退自上而下。
    fn linear_endpoints(dir: (f32, f32), bounds: Rect) -> (Point, Point) {
        let w = bounds.width();
        let h = bounds.height();
        let cx = bounds.x() + w / 2.0;
        let cy = bounds.y() + h / 2.0;
        let (mut dx, mut dy) = dir;
        let len = (dx * dx + dy * dy).sqrt();
        if !len.is_finite() || len < 1e-6 {
            dx = 0.0;
            dy = 1.0;
        } else {
            dx /= len;
            dy /= len;
        }
        let half = (dx.abs() * w + dy.abs() * h) / 2.0;
        (
            Point::from_xy(cx - dx * half, cy - dy * half),
            Point::from_xy(cx + dx * half, cy + dy * half),
        )
    }

    /// 按包围盒构造 tiny-skia 线性渐变着色器。无有效色标时返回 `None`。
    /// shader 自身不加额外变换（传 identity），DPI/用户变换交由 `fill_path`/`stroke_path` 的 transform 统一施加。
    fn gradient_shader(gradient: &Gradient, bounds: Rect) -> Option<Shader<'static>> {
        let stops = Self::build_linear_stops(gradient);
        if stops.is_empty() {
            return None;
        }
        let (start, end) = Self::linear_endpoints(gradient.dir, bounds);
        LinearGradient::new(start, end, stops, SpreadMode::Pad, Transform::identity())
    }

    /// 向路径添加圆弧段（使用 kurbo 库进行 SVG 弧线到贝塞尔曲线的转换）
    fn arc_to(
        path: &mut PathBuilder,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        start_angle: f64,
        radius_a: f32,
        radius_b: f32,
        large_arc: bool,
        sweep: bool,
    ) {
        let svg_arc = kurbo::SvgArc {
            from: kurbo::Point::new(f64::from(x1), f64::from(y1)),
            to: kurbo::Point::new(f64::from(x2), f64::from(y2)),
            radii: kurbo::Vec2::new(f64::from(radius_a), f64::from(radius_b)),
            x_rotation: start_angle,
            large_arc,
            sweep,
        };

        match kurbo::Arc::from_svg_arc(&svg_arc) {
            Some(arc) => {
                arc.to_cubic_beziers(0.1, |p1, p2, p| {
                    path.cubic_to(
                        p1.x as f32,
                        p1.y as f32,
                        p2.x as f32,
                        p2.y as f32,
                        p.x as f32,
                        p.y as f32,
                    );
                });
            }
            None => {
                path.line_to(x2, y2);
            }
        }
    }
}

impl Render for TinySkiaRender {
    fn draw_shape(&mut self, mut shape: Shape) {
        // 将当前全局裁剪区域烘焙到该 shape 的 DrawAttr.clip_mask 中
        // 因为渲染是缓冲式的（先收集后批量绘制），运行时 clip 状态在绘制时已失效
        // 注意：clip 栈上所有矩形取**交集**（而非仅栈顶），确保嵌套容器
        // （如 ScrollView 内的 List）的子组件绘制始终受父容器视口约束，
        // 不会因子组件内部 push 自身 clip 而"逃逸"父容器、覆盖视口外内容。
        let clip_rect = self.clip_intersection();
        if let Some((cx, cy, cw, ch)) = clip_rect {
            use huiyu_gui_graphics::rect::Rect;
            let clip = Rect::new(cx, cy, cw, ch);
            shape = shape.with_clip(clip);
        }

        if let Ok(mut layers) = self.layers.write() {
            if !layers.is_empty() {
                layers[0].shapes.push(shape);
            }
        }
    }

    fn draw_image(&mut self, data: &[u8], img_width: u32, img_height: u32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32) {
        if img_width == 0 || img_height == 0 || dst_w <= 0.0 || dst_h <= 0.0 {
            return;
        }
        // 关键：把位图封装为 Shape::Image 推入图层走延迟合成，而非直接写 pixmap。
        // 本方法若在 flush_shapes 之前直接写 pixmap，随后被合成的 draw_shape 图层
        // （如 ColorPicker 面板背景矩形）会覆盖其上，表现为 SV 色卡/色相条一片空白。
        // 与 Image/Slider/Carousel 等组件一致（见 image.rs 中「纳入 Shape 渲染管线，
        // 避免被后续 flush 覆盖」）。预乘转换与 DPI 缩放交由 draw_image_shape 统一处理。
        let img_data = huiyu_gui_graphics::basic_shape::image_data::ImageData::new(
            std::sync::Arc::new(data.to_vec()),
            img_width, img_height,
            dst_x, dst_y, dst_w, dst_h,
        );
        self.draw_shape(Shape::Image(img_data));
    }

    fn resize(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        if let Ok(mut pixmap) = self.pixmap.write() {
            *pixmap = Pixmap::new(width, height).unwrap();
        }
        // 尺寸变化，画面已重建，上一帧像素不可再复用
        self.frame_reusable = false;
        // 尺寸变化：buffer 也被重建，必须整幅拷贝+全量提交
        self.full_damage.store(true, Ordering::Relaxed);
        // 尺寸变化，丢弃旧尺寸的 mask 缓存
        self.clip_mask.lock().unwrap().clear();
        // DPI/尺寸变化时文本宽度缓存失效
        self.text_width_cache.lock().unwrap().clear();
    }

    fn resize_preserving(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        if let Ok(mut pixmap) = self.pixmap.write() {
            if let Some(mut next) = Pixmap::new(width, height) {
                // 新面先整幅铺底色，再把新旧重叠区逐行拷回：旧内容原位保留，
                // 新暴露的右/下条带是主题底色而非未初始化的黑（最大化过渡黑边修复）。
                let [r, g, b, a] = self.clear_rgba;
                next.fill(tiny_skia::Color::from_rgba8(r, g, b, a));
                let cw = (pixmap.width().min(width)) as usize;
                let ch = (pixmap.height().min(height)) as usize;
                if cw > 0 && ch > 0 {
                    let src_stride = pixmap.width() as usize * 4;
                    let dst_stride = width as usize * 4;
                    let row_bytes = cw * 4;
                    let src = pixmap.data();
                    let dst = next.data_mut();
                    for row in 0..ch {
                        let s = row * src_stride;
                        let d = row * dst_stride;
                        dst[d..d + row_bytes].copy_from_slice(&src[s..s + row_bytes]);
                    }
                }
                *pixmap = next;
            }
        }
        // buffer 被重建，本帧需整幅拷贝 + 全量提交；画面像素虽仍有效（旧内容+底色），
        // 但保守标记不可复用，待本次提交后恢复。文本缓存不失效（缩放因子未变）。
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
        self.clip_mask.lock().unwrap().clear();
    }

    fn set_scale_factor(&mut self, scale_factor: f32) {
        let changed = (self.scale_factor - scale_factor).abs() > 1e-6;
        self.scale_factor = scale_factor;
        if changed {
            // scale_factor 变化时文本缓存失效
            self.text_width_cache.lock().unwrap().clear();
            self.text_bitmap_cache.lock().unwrap().clear();
        }
    }

    fn set_clear_color(&mut self, r: u8, g: u8, b: u8, a: u8) {
        let next = [r, g, b, a];
        if self.clear_rgba != next {
            self.clear_rgba = next;
            // 底色变更（典型：运行时切换主题）：此前 clear/clear_rect 铺过的
            // 底色像素已过时，本帧整幅提交，让未绘制区域立即以新底色重铺。
            self.full_damage.store(true, Ordering::Relaxed);
        }
    }

    fn clear(&mut self) {
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
        if let Ok(mut pixmap) = self.pixmap.write() {
            let [r, g, b, a] = self.clear_rgba;
            pixmap.fill(tiny_skia::Color::from_rgba8(r, g, b, a));
        }
        // 整幅清空后上一帧画面不存在，直到下次呈现前都不可复用
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
    }

    fn clear_rect(&mut self, x: i32, y: i32, width: u32, height: u32) {
        let mut sx = (x as f32 * self.scale_factor) as i32;
        let mut sy = (y as f32 * self.scale_factor) as i32;
        let mut sw = (width as f32 * self.scale_factor) as i32;
        let mut sh = (height as f32 * self.scale_factor) as i32;
        // 将清除范围约束在 clip 栈交集内，避免嵌套容器（如 ScrollView 内再嵌 ScrollView）
        // 在被滚动偏移定位后，clear_rect 越界清除父视口外像素、覆盖不该覆盖的内容。
        if let Some(acc) = self.clip_intersection() {
            let (cx, cy, cw, ch) = acc;
            let scale = self.scale_factor;
            let csx = (cx * scale) as i32;
            let csy = (cy * scale) as i32;
            let csw = (cw * scale) as i32;
            let csh = (ch * scale) as i32;
            // 与 clip 交集
            let ix1 = sx.max(csx);
            let iy1 = sy.max(csy);
            let ix2 = (sx + sw).min(csx + csw);
            let iy2 = (sy + sh).min(csy + csh);
            sx = ix1;
            sy = iy1;
            sw = (ix2 - ix1).max(0);
            sh = (iy2 - iy1).max(0);
        }
        // 负坐标以 0 为起点（相应缩短宽高），避免转 u32 时回绕
        if sx < 0 { sw += sx; sx = 0; }
        if sy < 0 { sh += sy; sy = 0; }
        if sw <= 0 || sh <= 0 {
            return;
        }
        // 清除区也是本帧变化区，登记为脏区（物理像素）。
        self.add_damage(sx, sy, sw, sh);
        let sx = sx as u32;
        let sy = sy as u32;
        let sw = sw as u32;
        let sh = sh as u32;
        if let Ok(mut guard) = self.pixmap.write() {
            let pixmap: &mut Pixmap = &mut guard;
            let pw = pixmap.width();
            let ph = pixmap.height();
            let col_end = sx.saturating_add(sw).min(pw);
            let row_end = sy.saturating_add(sh).min(ph);
            if sx >= col_end || sy >= row_end {
                return;
            }
            // 底色 RGBA → little-endian u32（与 pixmap 每像素 R,G,B,A 字节序一致），
            // 取自 set_clear_color 同步的主题底色（默认仍为近黑深灰 0xFF231E1E）。
            let [cr, cg, cb, ca] = self.clear_rgba;
            let bg_pixel: u32 =
                (ca as u32) << 24 | (cb as u32) << 16 | (cg as u32) << 8 | cr as u32;
            let bpp = 4; // bytes per pixel
            // 先凑出一行背景像素，再逐行整块拷贝：相比逐像素写 4 字节，
            // 大面积清除（如 ScrollView 全量重绘前清空内容区）开销降低一个量级。
            let row_len = (col_end - sx) as usize * bpp;
            let mut row_pixels = vec![0u8; row_len];
            for px in row_pixels.chunks_exact_mut(bpp) {
                px.copy_from_slice(&bg_pixel.to_le_bytes());
            }
            let stride = pw as usize * bpp;
            let data = pixmap.data_mut();
            for row in sy..row_end {
                let offset = row as usize * stride + sx as usize * bpp;
                data[offset..offset + row_len].copy_from_slice(&row_pixels);
            }
        }
    }

    /// M8·F2：把指定逻辑矩形擦为全透明（预乘 RGBA 全 0）。几何裁剪/脏区记账与 clear_rect 一致，
    /// 仅写入像素从主题底色改为 `0`——tiny-skia Pixmap 存预乘 alpha，(0,0,0,0) 即完全透明，
    /// 使先合成的 3D 从该洞穿透显示（present 侧 blit 走预乘混合）。供 Scene3D `z-order=below` 使用。
    fn punch_transparent(&mut self, x: i32, y: i32, width: u32, height: u32) {
        let mut sx = (x as f32 * self.scale_factor) as i32;
        let mut sy = (y as f32 * self.scale_factor) as i32;
        let mut sw = (width as f32 * self.scale_factor) as i32;
        let mut sh = (height as f32 * self.scale_factor) as i32;
        // 与 clear_rect 同：把擦除范围约束在 clip 栈交集内，避免越界擦除父视口外像素。
        if let Some(acc) = self.clip_intersection() {
            let (cx, cy, cw, ch) = acc;
            let scale = self.scale_factor;
            let csx = (cx * scale) as i32;
            let csy = (cy * scale) as i32;
            let csw = (cw * scale) as i32;
            let csh = (ch * scale) as i32;
            let ix1 = sx.max(csx);
            let iy1 = sy.max(csy);
            let ix2 = (sx + sw).min(csx + csw);
            let iy2 = (sy + sh).min(csy + csh);
            sx = ix1;
            sy = iy1;
            sw = (ix2 - ix1).max(0);
            sh = (iy2 - iy1).max(0);
        }
        if sx < 0 { sw += sx; sx = 0; }
        if sy < 0 { sh += sy; sy = 0; }
        if sw <= 0 || sh <= 0 {
            return;
        }
        self.add_damage(sx, sy, sw, sh);
        let sx = sx as u32;
        let sy = sy as u32;
        let sw = sw as u32;
        let sh = sh as u32;
        if let Ok(mut guard) = self.pixmap.write() {
            let pixmap: &mut Pixmap = &mut guard;
            let pw = pixmap.width();
            let ph = pixmap.height();
            let col_end = sx.saturating_add(sw).min(pw);
            let row_end = sy.saturating_add(sh).min(ph);
            if sx >= col_end || sy >= row_end {
                return;
            }
            let bpp = 4;
            let row_len = (col_end - sx) as usize * bpp;
            let row_pixels = vec![0u8; row_len];
            let stride = pw as usize * bpp;
            let data = pixmap.data_mut();
            for row in sy..row_end {
                let offset = row as usize * stride + sx as usize * bpp;
                data[offset..offset + row_len].copy_from_slice(&row_pixels);
            }
        }
    }

    /// M8·F5：本渲染器归属窗口标识（采集/合成两侧同源，见 trait 文档）。
    fn window_id(&self) -> u64 {
        self.window_id
    }

    /// M8·F5：建窗时置为真实 winit 窗口 id（与 WindowMap key、GpuPresent 侧一致）。
    fn set_window_id(&mut self, id: u64) {
        self.window_id = id;
    }

    fn can_reuse_frame(&self) -> bool {
        self.frame_reusable
    }

    /// 滚动复用：在持久 pixmap 上把 (x, y, w, h) 区域按 (dx, dy) 原地平移。
    /// 参数均为逻辑像素，内部按 scale_factor 转换为物理像素后逐行 memmove。
    /// 源与目标是同一块缓冲区：纵向平移时按与位移相反的行序拷贝，行内用 copy_within，
    /// 保证重叠区域不会在读取前被覆盖。顶层与嵌套 ScrollView 共用同一逻辑：嵌套时
    /// 父已先把包含本组件的像素平移到位，在当前画面上继续自我平移即可。
    fn blit_scroll(&mut self, x: i32, y: i32, w: u32, h: u32, dx: f32, dy: f32) -> bool {
        if !self.frame_reusable {
            return false;
        }
        let sf = self.scale_factor;
        // 区域与位移的取整规则集中在 scroll_geom（与 scroll_blit_geometry 共用）
        let (px, py, pw, ph, pdy) = self.scroll_geom(x, y, w, h, dy);
        let pdx = (dx * sf).round() as i32;
        if pdx == 0 && pdy == 0 {
            return true;
        }
        if px < 0 || py < 0 || pw <= 0 || ph <= 0 {
            return false;
        }
        // 平移会改写源区与目标区两块像素，两者都登记为脏区（取并集的保守超集）。
        self.add_damage(px, py, pw, ph);
        self.add_damage(px + pdx, py + pdy, pw, ph);

        let mut dst = match self.pixmap.write() {
            Ok(g) => g,
            Err(_) => return false,
        };
        let dw = dst.width() as i32;
        let dh = dst.height() as i32;
        let stride = dw as usize * 4;
        let data = dst.data_mut();
        // 源/目标列范围均限制在区域与画布内，不向区域外溢出像素
        let dxs = (px + pdx).max(px);
        let dxe = (px + pdx + pw).min(px + pw).min(dw).min(dw + pdx);
        let count = dxe - dxs;
        if count <= 0 {
            return true;
        }
        let len = count as usize * 4;
        macro_rules! copy_rows {
            ($rows:expr) => {
                for row in $rows {
                    // 目标行与源行都必须落在区域内：移出区域的行丢弃，避免覆盖区域外邻居像素
                    let dst_row = py + row;
                    let src_row = dst_row - pdy;
                    if src_row < py || src_row >= py + ph || dst_row < 0 || dst_row >= dh || src_row >= dh {
                        continue;
                    }
                    let s_off = (src_row as usize * stride) + ((dxs - pdx) as usize * 4);
                    let d_off = (dst_row as usize * stride) + (dxs as usize * 4);
                    data.copy_within(s_off..s_off + len, d_off);
                }
            };
        }
        // 内容下移（pdy>0）时从底部行往上拷，上移时从顶部行往下拷，避免覆盖尚未读取的源行
        if pdy > 0 {
            copy_rows!((0..ph).rev());
        } else {
            copy_rows!(0..ph);
        }
        true
    }

    /// 报告本次滚动 blit 的物理几何，供调用方把「未被写入、必须补绘」的条带边界
    /// 算在物理像素网格上（见 trait 文档）。`pdy == 0` 或区域无效时返回 None。
    fn scroll_blit_geometry(
        &self,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        dy: f32,
    ) -> Option<(i32, i32, i32, i32, i32)> {
        let (px, py, pw, ph, pdy) = self.scroll_geom(x, y, w, h, dy);
        if pw <= 0 || ph <= 0 || pdy == 0 {
            return None;
        }
        Some((px, py, pw, ph, pdy))
    }

    fn flush_shapes(&mut self) {
        // 将缓冲的图层形状渲染到 pixmap，然后清除图层
        if let Ok(layers) = self.layers.read() {
            for layer in layers.iter() {
                for shape in layer.shapes.iter() {
                    match shape {
                        Shape::Rectangle(rectangle) => self.draw_rectangle(&(rectangle.0), &rectangle.1),
                        Shape::Polygon(polygon) => self.draw_polygon(&(polygon.0), &polygon.1),
                        Shape::Polyline(polyline) => self.draw_polyline(&(polyline.0), &polyline.1),
                        Shape::Triangle(triangle) => self.draw_triangle(&(triangle.0), &triangle.1),
                        Shape::Circle(circle) => self.draw_circle(&(circle.0), &circle.1),
                        Shape::Line(line) => self.draw_line(&(line.0), &line.1),
                        Shape::Arc(arc) => self.draw_arc(&(arc.0), &arc.1),
                        Shape::Ellipse(ellipse) => self.draw_ellipse(&(ellipse.0), &ellipse.1),
                        Shape::EllipseA(ellipse_a) => self.draw_ellipse_a(&(ellipse_a.0), &ellipse_a.1),
                        Shape::Sector(sector) => self.draw_sector(&(sector.0), &sector.1),
                        Shape::Text(text) => self.draw_text_shape(&(text.0), &text.1),
                        Shape::Image(img_data) => self.draw_image_shape(img_data),
                    }
                }
            }
        }
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
    }

    /// 计算文本宽度（返回逻辑像素值）
    /// 使用缓存避免每次都做完整的 cosmic-text shaping（HarfBuzz 复杂文字布局，极昂贵）
    fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
        self.measure_text_width(text, font_size, false, false, None)
    }

    /// 按指定字重/样式测量文本宽度。富文本的加粗/斜体 run 需据此做软换行与光标命中。
    fn get_text_width_style(&self, text: &str, font_size: f32, bold: bool, italic: bool) -> f32 {
        self.measure_text_width(text, font_size, bold, italic, None)
    }

    /// 按指定字体族/字号/字重/样式测量文本宽度。富文本逐 run 字体族需据此做软换行与光标命中。
    fn get_text_width_font(&self, text: &str, font_size: f32, family: &str, bold: bool, italic: bool) -> f32 {
        self.measure_text_width(text, font_size, bold, italic, Some(family))
    }

    fn render_to_buffer(&mut self, buffer: &mut [u32]) {
        {
            if let Ok(layers) = self.layers.read() {
                for layer in layers.iter() {
                    for shape in layer.shapes.iter() {
                        match shape {
                            Shape::Rectangle(rectangle) => self.draw_rectangle(&(rectangle.0), &rectangle.1),
                            Shape::Polygon(polygon) => self.draw_polygon(&(polygon.0), &polygon.1),
                            Shape::Polyline(polyline) => self.draw_polyline(&(polyline.0), &polyline.1),
                            Shape::Triangle(triangle) => self.draw_triangle(&(triangle.0), &triangle.1),
                            Shape::Circle(circle) => self.draw_circle(&(circle.0), &circle.1),
                            Shape::Line(line) => self.draw_line(&(line.0), &line.1),
                            Shape::Arc(arc) => self.draw_arc(&(arc.0), &arc.1),
                            Shape::Ellipse(ellipse) => self.draw_ellipse(&(ellipse.0), &ellipse.1),
                            Shape::EllipseA(ellipse_a) => self.draw_ellipse_a(&(ellipse_a.0), &ellipse_a.1),
                            Shape::Sector(sector) => self.draw_sector(&(sector.0), &sector.1),
                            Shape::Text(text) => self.draw_text_shape(&(text.0), &text.1),
                            Shape::Image(img_data) => self.draw_image_shape(img_data),
                        }
                    }
                }
            }
        }
        
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }

        // 计算本帧脏区：full_damage（首帧/resize/清屏/矩形过多）或无脏区时整幅拷贝，
        // 否则只把变化的矩形从 pixmap 转换写入 buffer，供上层 present_with_damage 局部提交。
        self.report_clip_stats();
        let full = self.full_damage.swap(false, Ordering::Relaxed);
        let rects: Vec<(i32, i32, i32, i32)> = {
            let mut d = self.damage.lock().unwrap();
            std::mem::take(&mut *d)
        };
        let pw = self.width as usize;
        let ph = self.height as usize;
        let total_area: i64 = rects.iter().map(|&(_, _, w, h)| (w as i64) * (h as i64)).sum();
        let use_full = full || rects.is_empty() || total_area > (pw as i64 * ph as i64) * 6 / 10;

        // 无任何变化（无脏区、非强制全量、上一帧画面仍可复用）：本帧无需拷贝与提交。
        // 置空提交矩形列表（Some(空)）并直接返回，交上层据此跳过 present；否则下面
        // use_full 会因 rects.is_empty() 成立而对未变化的画面做整幅拷贝 + 全屏 BitBlt，
        // 白白耗时数毫秒（表现为界面空闲时 present 仍高）。
        if rects.is_empty() && !full && self.frame_reusable {
            *self.present_rects.lock().unwrap() = Some(Vec::new());
            return;
        }

        if let Ok(pix) = self.pixmap.read() {
            let pixmap_data = pix.data();
            if use_full {
                let len = buffer.len().min(pixmap_data.len() / 4);
                let src = &pixmap_data[..len * 4];
                let dst = &mut buffer[..len];
                // 批量处理：用 chunks_exact(4) 让编译器自动向量化，
                // 远快于逐指针循环；颜色重排 RGBA8 → 0RGB（softbuffer 要求）。
                for (i, rgba) in src.chunks_exact(4).enumerate() {
                    dst[i] = (rgba[2] as u32)          // R
                        | ((rgba[1] as u32) << 8)      // G
                        | ((rgba[0] as u32) << 16);    // B
                }
                *self.present_rects.lock().unwrap() = None;
            } else {
                let buf_len = buffer.len();
                let mut out: Vec<DamageRect> = Vec::with_capacity(rects.len());
                for &(rx, ry, rw, rh) in &rects {
                    let rx = rx.max(0) as usize;
                    let ry = ry.max(0) as usize;
                    let rw = (rw.max(0) as usize).min(pw.saturating_sub(rx));
                    let rh = (rh.max(0) as usize).min(ph.saturating_sub(ry));
                    if rw == 0 || rh == 0 {
                        continue;
                    }
                    // 越界保护：确保 [base, base+rw) 落在 buffer 与 pixmap 内
                    if (ry + rh - 1) * pw + rw > buf_len || ((ry + rh - 1) * pw + rw) * 4 > pixmap_data.len() {
                        continue;
                    }
                    for row in ry..ry + rh {
                        let base = row * pw + rx;
                        let s = &pixmap_data[base * 4..(base + rw) * 4];
                        let d = &mut buffer[base..base + rw];
                        for (i, rgba) in s.chunks_exact(4).enumerate() {
                            d[i] = (rgba[2] as u32)
                                | ((rgba[1] as u32) << 8)
                                | ((rgba[0] as u32) << 16);
                        }
                    }
                    out.push(DamageRect { x: rx as u32, y: ry as u32, width: rw as u32, height: rh as u32 });
                }
                *self.present_rects.lock().unwrap() = if out.is_empty() { None } else { Some(out) };
            }
        } else {
            tracing::error!("Failed to read pixmap");
        }

        // 呈现完成后 pixmap 就是"上一帧画面"，保持原样不清空、不交换：
        // 下一帧增量渲染只需在其上覆盖重绘发生变化的组件，滚动也直接原地平移像素。
        // （此前采用前后缓冲交换：交换后绘制目标里是"上上一帧"，上一帧中变化但本帧未重绘的
        // 组件会隔帧回退，表现为滚动/悬停状态闪烁，且每帧多一次整幅拷贝。）
        self.frame_reusable = true;
    }

    /// GPU 呈现路径（见 `Render::render_to_rgba`）：与 `render_to_buffer` 同构的
    /// 「光栅化 + 脏区记账」，但不写 softbuffer 的 u32 缓冲，而是把 pixmap 整幅预乘
    /// RGBA8 拷入 dst 供 wgpu staging 上传。字节内容 = 同一张 pixmap，仅无 RGBA→0RGB
    /// 重排（颜色换位交给呈现层的 shader，保证与 softbuffer 路径字节级一致）。
    fn render_to_rgba(&mut self, dst: &mut Vec<u8>) -> Option<(u32, u32)> {
        // 与 render_to_buffer 相同的图元光栅化 dispatch（写入同一持久 pixmap）。
        {
            if let Ok(layers) = self.layers.read() {
                for layer in layers.iter() {
                    for shape in layer.shapes.iter() {
                        match shape {
                            Shape::Rectangle(rectangle) => self.draw_rectangle(&(rectangle.0), &rectangle.1),
                            Shape::Polygon(polygon) => self.draw_polygon(&(polygon.0), &polygon.1),
                            Shape::Polyline(polyline) => self.draw_polyline(&(polyline.0), &polyline.1),
                            Shape::Triangle(triangle) => self.draw_triangle(&(triangle.0), &triangle.1),
                            Shape::Circle(circle) => self.draw_circle(&(circle.0), &circle.1),
                            Shape::Line(line) => self.draw_line(&(line.0), &line.1),
                            Shape::Arc(arc) => self.draw_arc(&(arc.0), &arc.1),
                            Shape::Ellipse(ellipse) => self.draw_ellipse(&(ellipse.0), &ellipse.1),
                            Shape::EllipseA(ellipse_a) => self.draw_ellipse_a(&(ellipse_a.0), &ellipse_a.1),
                            Shape::Sector(sector) => self.draw_sector(&(sector.0), &sector.1),
                            Shape::Text(text) => self.draw_text_shape(&(text.0), &text.1),
                            Shape::Image(img_data) => self.draw_image_shape(img_data),
                        }
                    }
                }
            }
        }
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }

        // 脏区记账与 render_to_buffer 完全同策略：无变化 → Some(空)（呈现层跳过提交）；
        // 整幅/超 60% → None（全量）；否则 Some(rects)（局部）。
        self.report_clip_stats();
        let full = self.full_damage.swap(false, Ordering::Relaxed);
        let rects: Vec<(i32, i32, i32, i32)> = {
            let mut d = self.damage.lock().unwrap();
            std::mem::take(&mut *d)
        };
        let pw = self.width as usize;
        let ph = self.height as usize;

        if rects.is_empty() && !full && self.frame_reusable {
            *self.present_rects.lock().unwrap() = Some(Vec::new());
            return Some((self.width, self.height));
        }

        let total_area: i64 = rects.iter().map(|&(_, _, w, h)| (w as i64) * (h as i64)).sum();
        let use_full = full || rects.is_empty() || total_area > (pw as i64 * ph as i64) * 6 / 10;

        // Phase 1：无论局部/全量，dst 始终整幅拷满（呈现层据此整幅上传）；
        // present_rects 仍按脏区语义记账，供呈现层做提交决策与后续局部上传优化。
        if let Ok(pix) = self.pixmap.read() {
            dst.clear();
            dst.extend_from_slice(pix.data());
            if use_full {
                *self.present_rects.lock().unwrap() = None;
            } else {
                let mut out: Vec<DamageRect> = Vec::with_capacity(rects.len());
                for &(rx, ry, rw, rh) in &rects {
                    let rx = rx.max(0) as usize;
                    let ry = ry.max(0) as usize;
                    let rw = (rw.max(0) as usize).min(pw.saturating_sub(rx));
                    let rh = (rh.max(0) as usize).min(ph.saturating_sub(ry));
                    if rw == 0 || rh == 0 {
                        continue;
                    }
                    if (ry + rh - 1) * pw + rw > pw * ph {
                        continue;
                    }
                    out.push(DamageRect { x: rx as u32, y: ry as u32, width: rw as u32, height: rh as u32 });
                }
                *self.present_rects.lock().unwrap() = if out.is_empty() { None } else { Some(out) };
            }
        } else {
            tracing::error!("render_to_rgba: 读取 pixmap 失败");
            return None;
        }

        self.frame_reusable = true;
        Some((self.width, self.height))
    }

    /// Web(`<canvas>`) 呈现路径（见 `Render::present_rgba`）：光栅化本帧后把 **pixmap 本体**
    /// 直接交给 `sink`，呈现层因此无需再维护一份全幅 RGBA 后备（旧的
    /// `render_to_buffer_rgba` 路径每帧多一次整幅 memcpy，并常驻一块 `width*height*4` 缓冲）。
    ///
    /// pixmap 本身就是预乘 RGBA8（stride = width*4），不透明清底下 alpha 恒为 255，与 canvas
    /// `ImageData` 期望的字节形式完全一致，无需任何重排；脏区判定与其余呈现路径同一策略。
    fn present_rgba(&mut self, sink: &mut dyn FnMut(&[u8], u32, u32, Option<Vec<DamageRect>>)) {
        self.flush_layers();
        match self.take_frame_damage() {
            // 本帧无变化：交出空像素切片 + `Some(空)`，呈现层据此跳过提交。
            FrameDamage::Skip => sink(&[], self.width, self.height, Some(Vec::new())),
            FrameDamage::Full => match self.pixmap.read() {
                Ok(pix) => sink(pix.data(), self.width, self.height, None),
                Err(_) => {
                    tracing::error!("present_rgba: 读取 pixmap 失败");
                    sink(&[], self.width, self.height, Some(Vec::new()));
                }
            },
            FrameDamage::Rects(rects) => match self.pixmap.read() {
                Ok(pix) => sink(pix.data(), self.width, self.height, Some(rects)),
                Err(_) => {
                    tracing::error!("present_rgba: 读取 pixmap 失败");
                    sink(&[], self.width, self.height, Some(Vec::new()));
                }
            },
        }
        // 呈现完成后 pixmap 就是"上一帧画面"，保持原样不清空、不交换：
        // 下一帧增量渲染只需在其上覆盖重绘发生变化的组件，滚动也直接原地平移像素。
        self.frame_reusable = true;
    }

    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32) {
        if let Ok(mut stack) = self.clip_stack.write() {
            stack.push((x as f32, y as f32, width as f32, height as f32));
        }
    }

    /// 浮点逻辑坐标裁剪：供滚动条带按物理像素网格设定边界（见 trait 文档）。
    fn push_clip_f32(&mut self, x: f32, y: f32, width: f32, height: f32) {
        if let Ok(mut stack) = self.clip_stack.write() {
            stack.push((x, y, width.max(0.0), height.max(0.0)));
        }
    }

    fn pop_clip(&mut self) {
        if let Ok(mut stack) = self.clip_stack.write() {
            stack.pop();
        }
    }

    /// 当前生效裁剪窗：裁剪栈交集（逻辑坐标）。供 Scene3D 等组件把自身矩形
    /// 折算为屏幕实际可见部分（F1 视口裁剪）。
    fn current_clip(&self) -> Option<(f32, f32, f32, f32)> {
        self.clip_intersection()
    }

    /// 返回 Any trait 引用（用于向下转型）
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    /// 返回可变 Any trait 引用（用于向下转型）
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn save_background(&mut self) {
        if let Ok(pixmap) = self.pixmap.read() {
            let clone = pixmap.clone();
            if let Ok(mut saved) = self.saved_background.write() {
                *saved = Some(clone);
            }
        }
    }

    fn restore_background(&mut self) {
        if let Ok(saved) = self.saved_background.read() {
            if let Some(bg) = saved.as_ref() {
                if let Ok(mut pixmap) = self.pixmap.write() {
                    pixmap.data_mut().copy_from_slice(bg.data());
                }
                // 整幅恢复背景，画面全变，需全量提交
                self.full_damage.store(true, Ordering::Relaxed);
            }
        }
    }

    fn has_saved_background(&self) -> bool {
        if let Ok(saved) = self.saved_background.read() {
            saved.is_some()
        } else {
            false
        }
    }

    fn clear_saved_background(&mut self) {
        if let Ok(mut saved) = self.saved_background.write() {
            *saved = None;
        }
    }

    fn get_logical_size(&self) -> (f32, f32) {
        let logical_w = self.width as f32 / self.scale_factor;
        let logical_h = self.height as f32 / self.scale_factor;
        (logical_w, logical_h)
    }

    fn get_scale_factor(&self) -> f32 {
        self.scale_factor
    }

    fn force_full_damage(&mut self) {
        self.full_damage.store(true, Ordering::Relaxed);
    }

    fn take_present_damage(&mut self) -> Option<Vec<DamageRect>> {
        self.present_rects.lock().unwrap().take()
    }

    /// 把一批已预平移到画布局部坐标的矢量图元离屏光栅化为一张 `pw×ph`（物理像素）预乘位图。
    ///
    /// 实现：临时把持久 `pixmap` 换出、装入一块透明的 scratch，用与各 draw_* 相同的路径直接
    /// 光栅化进 scratch（这些 shape 未烘焙 clip_mask，走无裁剪分支、不触碰全屏 mask 缓存），
    /// 取出其预乘 RGBA 字节后原样换回真实 pixmap——真实画面（上一帧可复用像素）全程不受影响。
    /// 捕获期间登记的脏区属于 scratch 局部坐标、与真实画面无关，故进出时暂存/还原 `damage` 与
    /// `full_damage`，丢弃捕获产生的脏区。仅在 Canvas 静态层失效重烘焙时调用一次。
    fn rasterize_static_bitmap(&mut self, shapes: &[Shape], logical_w: f32, logical_h: f32) -> Option<StaticBitmap> {
        let sf = self.scale_factor;
        if sf <= 0.0 || logical_w <= 0.0 || logical_h <= 0.0 {
            return None;
        }
        let pw = ((logical_w * sf) as u32).max(1);
        let ph = ((logical_h * sf) as u32).max(1);
        // 尺寸上限防御：异常巨大的画布不缓存（回退逐帧矢量重绘），避免一次占用过多内存。
        if (pw as u64) * (ph as u64) > 40_000_000 {
            return None;
        }
        let scratch = Pixmap::new(pw, ph)?;
        // 隔离脏区/全量标记：捕获只写 scratch，不污染真实画面的提交脏区。
        let saved_damage = std::mem::take(&mut *self.damage.lock().unwrap());
        let saved_full = self.full_damage.swap(false, Ordering::Relaxed);
        // 换出真实 pixmap、装入 scratch；捕获结束后原样换回。
        let real = {
            let mut guard = self.pixmap.write().ok()?;
            std::mem::replace(&mut *guard, scratch)
        };
        for shape in shapes {
            match shape {
                Shape::Rectangle(rectangle) => self.draw_rectangle(&rectangle.0, &rectangle.1),
                Shape::Polygon(polygon) => self.draw_polygon(&polygon.0, &polygon.1),
                Shape::Polyline(polyline) => self.draw_polyline(&polyline.0, &polyline.1),
                Shape::Triangle(triangle) => self.draw_triangle(&triangle.0, &triangle.1),
                Shape::Circle(circle) => self.draw_circle(&circle.0, &circle.1),
                Shape::Line(line) => self.draw_line(&line.0, &line.1),
                Shape::Arc(arc) => self.draw_arc(&arc.0, &arc.1),
                Shape::Ellipse(ellipse) => self.draw_ellipse(&ellipse.0, &ellipse.1),
                Shape::EllipseA(ellipse_a) => self.draw_ellipse_a(&ellipse_a.0, &ellipse_a.1),
                Shape::Sector(sector) => self.draw_sector(&sector.0, &sector.1),
                Shape::Text(text) => self.draw_text_shape(&text.0, &text.1),
                Shape::Image(img_data) => self.draw_image_shape(img_data),
            }
        }
        // 取出 scratch 内容（预乘 RGBA），再把真实 pixmap 换回。
        let out = {
            let guard = self.pixmap.read().ok()?;
            StaticBitmap { width: pw, height: ph, premul_rgba: guard.data().to_vec() }
        };
        {
            let mut guard = self.pixmap.write().ok()?;
            *guard = real;
        }
        *self.damage.lock().unwrap() = saved_damage;
        self.full_damage.store(saved_full, Ordering::Relaxed);
        Some(out)
    }
}

/// 阶段0 后端原生渐变渲染层单测：验证色标构造、包围盒端点计算与 shader 可构造。
#[cfg(test)]
mod gradient_tests {
    use super::*;
    use huiyu_gui_ui::style::color::Color;

    #[test]
    fn build_stops_uses_rates_when_matched() {
        let g = Gradient::linear((0.0, 1.0), &[
            (Color::rgb(0, 0, 0), 0.0),
            (Color::rgb(255, 255, 255), 1.0),
        ]);
        let stops = TinySkiaRender::build_linear_stops(&g);
        assert_eq!(stops.len(), 2);
    }

    #[test]
    fn build_stops_uniform_fallback_when_rates_absent() {
        // rates 与 colors 长度不符时按均匀分布兜底，不应 panic，且色标数与颜色数一致。
        let mut g = Gradient::linear((0.0, 1.0), &[
            (Color::rgb(255, 0, 0), 0.0),
            (Color::rgb(0, 255, 0), 0.0),
            (Color::rgb(0, 0, 255), 0.0),
        ]);
        g.rates.clear();
        let stops = TinySkiaRender::build_linear_stops(&g);
        assert_eq!(stops.len(), 3);
    }

    #[test]
    fn build_stops_sorts_and_clamps_out_of_range() {
        // 乱序 + 越界位置（1.5 / -0.2），应被排序并 clamp 到 0..=1 而不 panic。
        let g = Gradient::linear((0.0, 1.0), &[
            (Color::rgb(255, 0, 0), 1.5),
            (Color::rgb(0, 0, 255), -0.2),
        ]);
        let stops = TinySkiaRender::build_linear_stops(&g);
        assert_eq!(stops.len(), 2);
    }

    #[test]
    fn build_stops_empty_for_no_colors() {
        let g = Gradient::linear((0.0, 1.0), &[]);
        assert!(TinySkiaRender::build_linear_stops(&g).is_empty());
    }

    #[test]
    fn endpoints_to_bottom_span_full_height() {
        // dir=(0,1) 自上而下：端点 x 取中心，y 从包围盒顶到底完整跨越。
        let b = Rect::from_xywh(10.0, 20.0, 100.0, 40.0).unwrap();
        let (s, e) = TinySkiaRender::linear_endpoints((0.0, 1.0), b);
        assert!((s.x - 60.0).abs() < 1e-3);
        assert!((s.y - 20.0).abs() < 1e-3);
        assert!((e.x - 60.0).abs() < 1e-3);
        assert!((e.y - 60.0).abs() < 1e-3);
    }

    #[test]
    fn endpoints_to_right_span_full_width() {
        // dir=(1,0) 自左而右：端点 y 取中心，x 从包围盒左到右完整跨越。
        let b = Rect::from_xywh(0.0, 0.0, 80.0, 30.0).unwrap();
        let (s, e) = TinySkiaRender::linear_endpoints((1.0, 0.0), b);
        assert!((s.x - 0.0).abs() < 1e-3);
        assert!((s.y - 15.0).abs() < 1e-3);
        assert!((e.x - 80.0).abs() < 1e-3);
        assert!((e.y - 15.0).abs() < 1e-3);
    }

    #[test]
    fn endpoints_degenerate_dir_falls_back_vertical() {
        // 零向量方向应回退自上而下（x 相同、y 递增），不因除零产生 NaN。
        let b = Rect::from_xywh(0.0, 0.0, 10.0, 10.0).unwrap();
        let (s, e) = TinySkiaRender::linear_endpoints((0.0, 0.0), b);
        assert!((s.x - e.x).abs() < 1e-3);
        assert!(s.y < e.y);
        assert!(s.y.is_finite() && e.y.is_finite());
    }

    #[test]
    fn gradient_shader_constructs_for_two_stops() {
        let b = Rect::from_xywh(0.0, 0.0, 100.0, 50.0).unwrap();
        let g = Gradient::linear((0.0, 1.0), &[
            (Color::rgb(0, 0, 0), 0.0),
            (Color::rgb(255, 255, 255), 1.0),
        ]);
        assert!(TinySkiaRender::gradient_shader(&g, b).is_some());
    }

    #[test]
    fn gradient_shader_none_for_empty_stops() {
        let b = Rect::from_xywh(0.0, 0.0, 100.0, 50.0).unwrap();
        let g = Gradient::linear((0.0, 1.0), &[]);
        assert!(TinySkiaRender::gradient_shader(&g, b).is_none());
    }
}

/// 斜体字面缺失时的 shaping 兜底回归：复刻 Web 端的字体环境（只内嵌 msyh.ttc、无 Italic 字面），
/// 验证 [`TinySkiaRender::style_attrs`] 折算出的「Normal 字面 + FAKE_ITALIC」配方能正常排版，
/// 不再触发 cosmic-text 的 `no default font found` panic。
#[cfg(test)]
mod text_style_tests {
    use super::*;

    #[test]
    fn italic_request_survives_font_db_without_italic_face() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/fonts/msyh.ttc"))
            .expect("仓库内嵌的字体文件应可读");
        let mut db = cosmic_text::fontdb::Database::new();
        db.load_font_data(data);
        let mut font_system = FontSystem::new_with_locale_and_db("zh-CN".to_string(), db);

        // 前提：这份字体不含任何斜体字面——正是 Web/移动端与桌面（有系统字体）的差异所在
        assert!(
            !font_system.db().faces().any(|f| f.style == Style::Italic),
            "msyh.ttc 若已带 Italic 字面，需重新评估本用例的前提"
        );

        // 复刻 style_attrs 在无斜体字面时给出的配方（等价于 self.style_attrs(FontStyle::Italic)）
        let metrics = Metrics::new(14.0, 17.0);
        let mut buffer = Buffer::new(&mut font_system, metrics);
        let mut buffer = buffer.borrow_with(&mut font_system);
        buffer.set_size(None, None);
        let attrs = Attrs::new()
            .family(Family::Name("Microsoft YaHei"))
            .weight(Weight::NORMAL)
            .style(Style::Normal)
            .cache_key_flags(CacheKeyFlags::FAKE_ITALIC);
        buffer.set_text("斜体 Italic", &attrs, Shaping::Advanced);
        buffer.shape_until_scroll(true);

        let mut width = 0.0f32;
        let mut flags = None;
        for run in buffer.layout_runs() {
            width = width.max(run.line_w);
            if let Some(glyph) = run.glyphs.first() {
                flags = Some(glyph.physical((0., 0.), 1.0).cache_key.flags);
            }
        }
        assert!(width > 0.0, "无斜体字面时应用 Normal 字面排出宽度，而不是 panic");
        assert_eq!(
            flags.map(|f| f.contains(CacheKeyFlags::FAKE_ITALIC)),
            Some(true),
            "FAKE_ITALIC 需随字形进入缓存键，光栅化阶段才会做 14° 斜切合成斜体"
        );
    }
}

/// M12·W5：裁剪遮罩区域记账/清理单测——钉住「切换 clip 时只清旧遮罩写过的区域、
/// 且不残留旧内容」（防增量渲染残影回归）。
#[cfg(test)]
mod clip_mask_region_tests {
    use super::*;
    use tiny_skia::Mask;

    /// 在遮罩上填一个矩形，返回与生产代码同一函数算出的写入区域。
    fn fill_rect(mask: &mut Mask, x: f32, y: f32, w: f32, h: f32) -> (u32, u32, u32, u32) {
        let rect = tiny_skia::Rect::from_xywh(x, y, w, h).unwrap();
        mask.fill_path(
            &PathBuilder::from_rect(rect),
            tiny_skia::FillRule::Winding,
            true,
            Transform::identity(),
        );
        mask_fill_region(rect, mask.width(), mask.height())
    }

    #[test]
    fn mask_fill_region_pads_for_aa_and_clamps() {
        // 外扩 2px 容纳 AA：x0=4-2=2, y0=6-2=4, x1=12+2=14, y1=16+2=18。
        let rect = tiny_skia::Rect::from_xywh(4.0, 6.0, 8.0, 10.0).unwrap();
        assert_eq!(mask_fill_region(rect, 64, 64), (2, 4, 12, 14));
        // 越界矩形必须先 clamp 到遮罩范围，否则 clear_mask_region 会越界写。
        let edge = tiny_skia::Rect::from_xywh(-5.0, -5.0, 10.0, 10.0).unwrap();
        assert_eq!(mask_fill_region(edge, 4, 4), (0, 0, 4, 4));
    }

    #[test]
    fn clear_mask_region_removes_only_target() {
        let mut mask = Mask::new(16, 16).unwrap();
        let (x, y, w, h) = fill_rect(&mut mask, 4.0, 4.0, 6.0, 6.0);
        assert!(mask.data().iter().any(|&v| v != 0), "前提：矩形已写入遮罩");
        clear_mask_region(&mut mask, x, y, w, h);
        assert!(
            mask.data().iter().all(|&v| v == 0),
            "cleared region 不得残留旧遮罩"
        );
    }

    #[test]
    fn switching_clip_leaves_no_stale_mask() {
        // 模拟槽位复用：填 A → 只清 A 的已写区域 → 填 B；A 与 B 不重叠处必须为 0，
        // 否则增量渲染会在 B 的裁剪窗中残留 A 的旧掩码（表现为鬼影/裁剪失效）。
        let mut mask = Mask::new(32, 32).unwrap();
        let a = fill_rect(&mut mask, 2.0, 2.0, 8.0, 8.0);
        clear_mask_region(&mut mask, a.0, a.1, a.2, a.3);
        let b = fill_rect(&mut mask, 18.0, 18.0, 8.0, 8.0);
        let (bw, bh) = (mask.width(), mask.height());
        for y in a.1..(a.1 + a.3) {
            for x in a.0..(a.0 + a.2) {
                let overlaps_b = x >= b.0 && x < b.0 + b.2 && y >= b.1 && y < b.1 + b.3;
                if !overlaps_b {
                    let idx = (y * bw + x) as usize;
                    assert_eq!(
                        mask.data()[idx], 0,
                        "旧 clip 区域 ({x},{y}) 不得残留遮罩"
                    );
                }
            }
        }
        assert!(
            mask.data().iter().any(|&v| v != 0),
            "新 clip 区域应已重新填充"
        );
        assert!(bh >= b.1 + b.3, "新区域需落在遮罩范围内");
    }
}

/// M12·W5：多槽 LRU 的端到端像素回归——走真实 [`Render::draw_path`] 路径交替使用多个
/// clip 矩形，断言各区域最终颜色正确、换槽重建后旧遮罩不残留（防增量渲染残影）。
#[cfg(test)]
mod clip_mask_render_tests {
    use super::*;
    use huiyu_gui_graphics::rect::Rect as ClipRect;
    use huiyu_gui_ui::style::color::Color;

    const SIDE: u32 = 32;

    fn render() -> TinySkiaRender {
        let r = TinySkiaRender::new(SIDE, SIDE);
        r.pixmap.write().unwrap().fill(tiny_skia::Color::TRANSPARENT);
        r
    }

    /// 以整幅矩形为路径，按 `clip`（逻辑坐标；scale_factor=1 时与设备坐标相同）填 `color`。
    fn fill_clipped(r: &TinySkiaRender, clip: (f32, f32, f32, f32), color: Color) {
        let path = PathBuilder::from_rect(
            tiny_skia::Rect::from_xywh(0.0, 0.0, SIDE as f32, SIDE as f32).unwrap(),
        );
        let attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(color)))
            .clip_mask(ClipRect::new(clip.0, clip.1, clip.2, clip.3));
        r.draw_path(&path, &attr, false);
    }

    fn pixel(r: &TinySkiaRender, x: u32, y: u32) -> [u8; 4] {
        let p = r.pixmap.read().unwrap();
        let i = ((y * p.width() + x) * 4) as usize;
        [p.data()[i], p.data()[i + 1], p.data()[i + 2], p.data()[i + 3]]
    }

    #[test]
    fn alternating_clips_hit_cache_and_keep_regions_correct() {
        let r = render();
        let red = Color::rgb(255, 0, 0);
        let green = Color::rgb(0, 255, 0);
        let blue = Color::rgb(0, 0, 255);

        // A 左半 / B 右半：模拟同帧内两个视口交替裁剪。
        let a = (0.0, 0.0, 16.0, 32.0);
        let b = (16.0, 0.0, 16.0, 32.0);
        fill_clipped(&r, a, red);
        assert_eq!(pixel(&r, 8, 16), [255, 0, 0, 255], "A 区应为红色");
        fill_clipped(&r, b, green);
        assert_eq!(pixel(&r, 24, 16), [0, 255, 0, 255], "B 区应为绿色");
        assert_eq!(pixel(&r, 8, 16), [255, 0, 0, 255], "B 的裁剪不得污染 A 区");

        // 回到 A：命中缓存槽（LRU 中 A 仍存在），且不得把 B 区擦成 A 的内容。
        fill_clipped(&r, a, blue);
        assert_eq!(pixel(&r, 8, 16), [0, 0, 255, 255], "A 区应被重绘为蓝色");
        assert_eq!(pixel(&r, 24, 16), [0, 255, 0, 255], "重绘 A 不得覆盖 B 区");
        let (hits, _) = r.clip_mask_stats();
        assert!(hits >= 1, "第三次交替使用同一 clip 应命中缓存，实际命中 {hits}");
    }

    #[test]
    fn slot_eviction_rebuilds_mask_without_stale_pixels() {
        // 四个互不重叠的象限 > CLIP_MASK_SLOTS（3）：第 4 个 clip 会驱逐最旧槽。
        let r = render();
        let clips = [
            ((0.0, 0.0, 16.0, 16.0), Color::rgb(255, 0, 0), (8, 8)),
            ((16.0, 0.0, 16.0, 16.0), Color::rgb(0, 255, 0), (24, 8)),
            ((0.0, 16.0, 16.0, 16.0), Color::rgb(0, 0, 255), (8, 24)),
            ((16.0, 16.0, 16.0, 16.0), Color::rgb(255, 255, 0), (24, 24)),
        ];
        for &(clip, color, _) in clips.iter() {
            fill_clipped(&r, clip, color);
        }
        // 第一块再画一次：它的槽已被驱逐，必须重建遮罩且只影响自己的象限。
        fill_clipped(&r, clips[0].0, Color::rgb(255, 0, 255));
        let expected = [
            [255, 0, 255, 255], // 象限 1 已被重绘为品红
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [255, 255, 0, 255],
        ];
        for (i, (_, _, (x, y))) in clips.iter().enumerate() {
            assert_eq!(
                pixel(&r, *x as u32, *y as u32),
                expected[i],
                "象限 {i} 颜色错误（槽驱逐后遮罩未正确重建或残留旧内容）"
            );
        }
        let (_, misses) = r.clip_mask_stats();
        assert!(misses >= 4, "4 个不同 clip 至少各建槽一次，实际未命中 {misses}");
    }

    #[test]
    fn full_canvas_clip_skips_mask_cache() {
        // 全幅裁剪等价无裁剪：不得占用/查询遮罩槽（否则每帧白建一次全屏 mask）。
        let r = render();
        fill_clipped(&r, (0.0, 0.0, SIDE as f32, SIDE as f32), Color::rgb(255, 0, 0));
        assert_eq!(pixel(&r, 16, 16), [255, 0, 0, 255]);
        assert_eq!(r.clip_mask_stats(), (0, 0), "全幅 clip 不应触碰遮罩缓存");
    }
}
