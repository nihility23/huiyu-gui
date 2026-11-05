//! Vello CPU 渲染器实现。
//!
//! 对外契约（[`Render`]）与 tiny-skia 后端逐项对齐，但内部模型完全不同：tiny-skia 先把图元
//! 堆进图层栈、呈现时才逐条光栅化；vello_cpu 是「编码 → 提交」两段式，图元以稀疏条带
//! （sparse strips）的形式即时编码进 [`RenderContext`]，呈现时才一次性光栅化进持久 pixmap。
//! 因此本实现**没有图层栈**：`draw_shape` 直接编码，[`flush_shapes`](Render::flush_shapes)
//! 负责把已编码的场景提交到 pixmap。
//!
//! 支撑这个取舍的三条实证结论：
//! 1. [`RenderContext`] 是 `Send`（内部 dispatcher 要求 `Send`），且 `render_with` 取
//!    `&self`——整块场景状态放进一把 `Mutex` 就能满足 `Render: Send + Sync`；
//! 2. `render_with` 断言「没有未弹出的 layer」，但**允许**残留 clip（`reset()` 一并清空），
//!    故裁剪只需在绘制期成对 push/pop，无需跨帧配平；
//! 3. `save_current_state`/`restore_state` 只保存画笔与描边，**不含变换**，所以每个图元都
//!    必须自己 `set_transform` + `reset_paint_transform`，绝不能依赖状态栈回复。
//!
//! 坐标口径：图元几何全部按**逻辑坐标**构造，DPI 缩放由 `set_transform(scale(sf))` 施加，
//! 用户变换则用 `scale(sf) · U` 一次性复合（与 tiny-skia 的 `Transform::from_row(...)` 同式）。
//! 唯一的例外是图像：它的画笔空间是单位正方形，故改用 `paint_transform` 把「逻辑目标矩形」
//! 映射到 `[0, 1]²`，几何仍是目标矩形本身。

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Style, Weight};
use huiyu_gui_common::util::font_util::load_msyh_font;
use huiyu_gui_graphics::attr::DrawAttr;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::rect::Rect;
use huiyu_gui_graphics::render::{DamageRect, Render};
use huiyu_gui_graphics::shape::Shape;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{FontStyle, FontWeight};
// `Shape` 是 kurbo 的扩展 trait（`bounding_box` 等方法在它上面），必须进作用域。
use vello_cpu::kurbo::{
    Affine as KurboAffine, BezPath, Rect as KurboRect, Shape as KurboShape, Stroke as KurboStroke,
};
use vello_cpu::peniko::{self, Fill, ImageAlphaType, ImageBrush, ImageQuality, ImageSampler};
use vello_cpu::{
    Glyph, ImageSource, PaintType, PixelMetadata, Pixmap, RasterizerSettings, RenderContext, Resources,
    TargetInit,
};

use crate::render::{paint, path};

/// 默认铺底颜色（深灰近黑），与 tiny-skia 后端的 `clear_rgba` 初值一致。
const DEFAULT_CLEAR_RGBA: [u8; 4] = [30, 30, 35, 255];

/// 单帧脏矩形上限：超过即升级为全量提交（与 tiny-skia 同值）。
const MAX_DAMAGE_RECTS: usize = 48;

/// 解码图像缓存容量（项）。满则整体清空——图像的像素集合通常很小且稳定，LRU 不值得。
const IMAGE_CACHE_CAP: usize = 64;

/// 合成斜体的倾斜系数（`tan(14°)`，与 cosmic-text / swash 的 `FAKE_ITALIC` 同角）。
///
/// 取**负值**：kurbo 的 `skew` 系数按 y 轴向上的口径推导（`x' = x + k·y`），而 vello 的
/// 字形轮廓是 y 轴向下——字顶在 y 更小的位置，只有 `k < 0` 才会把字顶推向右，得到正斜体。
const FAKE_ITALIC_SKEW: f64 = -0.2493;

/// 简体优先的 CJK 族候选：TTC 合集里 SC 与 JP/TC/KR/HK 是并列的多个 face，按此顺序命中。
/// 与 tiny-skia 后端的 `CJK_FAMILY_CANDIDATES` 逐项相同，保证两个后端选出同一个替身族。
const CJK_FAMILY_CANDIDATES: [&str; 12] = [
    "Noto Sans CJK SC",
    "Noto Sans SC",
    "Source Han Sans SC",
    "Microsoft YaHei UI",
    "Microsoft YaHei",
    "SimSun",
    "SimHei",
    "PingFang SC",
    "Hiragino Sans GB",
    "Noto Sans CJK TC",
    "Noto Sans CJK JP",
    "Droid Sans Fallback",
];

/// 图像缓存的键：`(像素 buffer 地址, 宽, 高, 是否已预乘)`。
///
/// 用 `Arc` 的地址做键是安全的：缓存值同时持有该 `Arc` 的强引用，源 `Vec` 在条目存活期间
/// 不会被释放，因此地址不可能被别的图像复用。
type ImageCacheKey = (usize, u32, u32, bool);

/// 场景状态：vello 的编码上下文、它的持久资源，以及已经累积了上一帧画面的目标像素图。
struct SceneState {
    ctx: RenderContext,
    resources: Resources,
    pixmap: Pixmap,
}

/// 本帧的提交决策（语义与 tiny-skia 后端的三态一致）。
enum FrameDamage {
    /// 画面无任何变化，呈现层应跳过提交。
    Skip,
    /// 整幅提交。
    Full,
    /// 逐矩形局部提交。
    Rects(Vec<DamageRect>),
}

/// 基于 vello_cpu 的 CPU 光栅化渲染器。
pub struct VelloCpuRender {
    /// 渲染区宽度（物理像素）
    width: u32,
    /// 渲染区高度（物理像素）
    height: u32,
    /// 缩放因子（物理像素 / 逻辑像素）
    scale_factor: f32,
    /// `clear()` / `clear_rect()` 铺底颜色（RGBA 0-255，非预乘）
    clear_rgba: [u8; 4],
    /// 场景编码状态 + 目标像素图（一把锁守住三者，避免 ctx 与 pixmap 尺寸脱节）
    scene: Mutex<SceneState>,
    /// 裁剪栈，存逻辑像素 `(x, y, w, h)`；生效裁剪是各层交集
    clip_stack: RwLock<Vec<(f32, f32, f32, f32)>>,
    /// `save_background` 保存的像素快照（预乘 RGBA8）
    saved_background: Mutex<Option<Vec<u8>>>,
    /// 本帧登记的脏矩形（物理像素）
    damage: Mutex<Vec<(i32, i32, i32, i32)>>,
    /// 强制全量提交标记
    full_damage: AtomicBool,
    /// 上一帧像素是否仍完整保留（增量渲染前提）
    frame_reusable: bool,
    /// 本帧的提交矩形（`take_present_damage` 取走）
    present_rects: Mutex<Option<Vec<DamageRect>>>,
    /// 所属窗口标识（3D 合成分流用）
    window_id: u64,
    /// 字体系统（shaping 与字形取数据共用）
    font_system: Mutex<FontSystem>,
    /// `fontdb::ID` → vello 的 `FontData`（按需构造并缓存）
    font_data_cache: Mutex<HashMap<fontdb::ID, Option<peniko::FontData>>>,
    /// 文本宽度缓存：`(文本, 字号 bits, 加粗, 斜体, 族名)`
    text_width_cache: Mutex<HashMap<(String, u32, bool, bool, Option<String>), f32>>,
    /// 字体库里实际存在的倾斜样式（缺项时退化为合成斜体）
    slant_styles: Vec<Style>,
    /// 简体优先的族名替身（请求族不在库中时使用）
    family_fallback: Option<String>,
    /// 字体库里真实存在的族名（含小写形式）
    known_families: HashSet<String>,
    /// 解码图像缓存
    image_cache: Mutex<HashMap<ImageCacheKey, (Arc<Vec<u8>>, Arc<Pixmap>)>>,
}

impl VelloCpuRender {
    /// 创建渲染器实例。
    ///
    /// 字体初始化与 tiny-skia 后端同构：先加载内嵌的微软雅黑（中文兜底），再探测库里实际
    /// 存在的倾斜样式与族名。探测结果决定后续是「直接用真斜体字面」还是「合成斜体」，以及
    /// 「请求族名是否要换成 CJK 替身」——两处若与参照实现不一致，同一份 UI 的字体观感会不同。
    pub fn new(width: u32, height: u32) -> Self {
        // 零尺寸防御：vello 的 `RenderContext` 吃 u16，0 尺寸的 pixmap 也画不出东西。
        let width = width.max(1);
        let height = height.max(1);
        let (sw, sh) = clamp_scene_size(width, height);

        let mut font_system = FontSystem::new();
        if let Ok(font_data) = load_msyh_font() {
            font_system.db_mut().load_font_data(font_data);
            tracing::debug!("vello-cpu: 已加载内嵌中文字体");
        } else {
            tracing::error!("vello-cpu: 加载内嵌中文字体失败，将依赖系统字体");
        }

        // 登记库里实际存在的倾斜样式。cosmic-text 的候选字面按 `face.style == attrs.style`
        // 硬过滤：请求库里没有的样式会让候选表为空，shaping 直接 panic。桌面有系统斜体兜底，
        // Web / 内嵌字体只有 Regular/Bold（均为 Normal），故这里探测一次后改走合成斜体。
        let mut slant_styles: Vec<Style> = Vec::with_capacity(3);
        for face in font_system.db().faces() {
            if !slant_styles.contains(&face.style) {
                slant_styles.push(face.style);
            }
            if slant_styles.len() == 3 {
                break; // Style 只有 Normal/Italic/Oblique 三个取值，凑齐即可停
            }
        }

        let known_families: HashSet<String> = font_system
            .db()
            .faces()
            .flat_map(|face| face.families.iter())
            .flat_map(|(name, _)| [name.clone(), name.to_ascii_lowercase()])
            .collect();
        let family_fallback = CJK_FAMILY_CANDIDATES
            .into_iter()
            .find(|candidate| known_families.contains(*candidate))
            .map(|candidate| candidate.to_string());
        match family_fallback.as_deref() {
            Some(fallback) => tracing::debug!(
                "vello-cpu: 字体族替身 '{}'（库内族名 {} 条）",
                fallback,
                known_families.len()
            ),
            None => tracing::debug!(
                "vello-cpu: 字体库中无已知 CJK 族名，请求族照原样交给 cosmic-text 兜底"
            ),
        }

        Self {
            width,
            height,
            scale_factor: 1.0,
            clear_rgba: DEFAULT_CLEAR_RGBA,
            scene: Mutex::new(SceneState {
                ctx: RenderContext::new(sw, sh),
                resources: Resources::new(),
                pixmap: Pixmap::new(sw, sh),
            }),
            clip_stack: RwLock::new(Vec::new()),
            saved_background: Mutex::new(None),
            damage: Mutex::new(Vec::new()),
            full_damage: AtomicBool::new(true),
            frame_reusable: false,
            present_rects: Mutex::new(None),
            window_id: 0,
            font_system: Mutex::new(font_system),
            font_data_cache: Mutex::new(HashMap::new()),
            text_width_cache: Mutex::new(HashMap::new()),
            slant_styles,
            family_fallback,
            known_families,
            image_cache: Mutex::new(HashMap::new()),
        }
    }

    /// 把已编码的场景光栅化进持久 pixmap。
    ///
    /// `TargetInit::SrcOver` 是增量渲染的关键：它让光栅化器把 pixmap 现有内容当作背景做
    /// src-over 混合，而不是先整幅清空——本帧没重绘的组件像素因此原样保留。顺带它也保留了
    /// pixmap 的透明度提示（不重算、不覆写），`punch_transparent` 打的洞不会被后续帧抹掉。
    fn flush_scene(&self) {
        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let SceneState { ctx, resources, pixmap } = &mut *guard;
        if ctx.width() == 0 || ctx.height() == 0 {
            return;
        }
        ctx.flush();
        ctx.render_with(
            pixmap.as_mut(),
            resources,
            RasterizerSettings {
                target_init: TargetInit::SrcOver,
                ..Default::default()
            },
        );
        // 编码状态清空，供下一帧复用同一份 ctx（内部条带缓冲也随之归还）。
        ctx.reset();
    }

    /// DPI 缩放矩阵：逻辑坐标 → 物理坐标。
    fn scale_affine(&self) -> KurboAffine {
        let sf = self.scale_factor as f64;
        KurboAffine::new([sf, 0.0, 0.0, sf, 0.0, 0.0])
    }

    /// 图元的实际绘制变换：`scale(sf) · U`（用户变换在右、先作用）。
    fn device_affine(&self, user: Option<&huiyu_gui_graphics::transform::Affine>) -> KurboAffine {
        match user {
            Some(u) => {
                let sf = self.scale_factor as f64;
                KurboAffine::new([
                    u.a as f64 * sf,
                    u.b as f64 * sf,
                    u.c as f64 * sf,
                    u.d as f64 * sf,
                    u.e as f64 * sf,
                    u.f as f64 * sf,
                ])
            }
            None => self.scale_affine(),
        }
    }

    /// 裁剪栈所有矩形的**交集**（逻辑坐标）；栈为空返回 `None`。
    fn clip_intersection(&self) -> Option<(f32, f32, f32, f32)> {
        let stack = self.clip_stack.read().ok()?;
        let mut iter = stack.iter();
        let (mut x, mut y, mut w, mut h) = *iter.next()?;
        for &(cx, cy, cw, ch) in iter {
            let x1 = x.max(cx);
            let y1 = y.max(cy);
            let x2 = (x + w).min(cx + cw);
            let y2 = (y + h).min(cy + ch);
            x = x1;
            y = y1;
            w = (x2 - x1).max(0.0);
            h = (y2 - y1).max(0.0);
        }
        Some((x, y, w, h))
    }

    /// 登记一个物理像素脏区（自动 clamp 到画布范围，丢弃空矩形）；超过上限改走全量提交。
    fn add_damage(&self, x: i32, y: i32, w: i32, h: i32) {
        let (mut x, mut y, mut w, mut h) = (x, y, w, h);
        if x < 0 {
            w += x;
            x = 0;
        }
        if y < 0 {
            h += y;
            y = 0;
        }
        let pw = self.width as i32;
        let ph = self.height as i32;
        w = w.min(pw - x);
        h = h.min(ph - y);
        if w <= 0 || h <= 0 {
            return;
        }
        let mut d = match self.damage.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        if d.len() >= MAX_DAMAGE_RECTS {
            self.full_damage.store(true, Ordering::Relaxed);
            return;
        }
        d.push((x, y, w, h));
    }

    /// 把逻辑像素矩形（可选与裁剪矩形求交）换算为物理脏区并登记。
    ///
    /// 口径与 tiny-skia 完全相同：向外取整（起点 floor、终点 ceil）并四边各留 1px 余量，
    /// 容纳抗锯齿与描边外扩——脏区宁可略大，绝不能漏。
    fn add_damage_logical(&self, x: f32, y: f32, w: f32, h: f32, clip: Option<(f32, f32, f32, f32)>) {
        let sf = self.scale_factor;
        let (mut x1, mut y1, mut x2, mut y2) = (x, y, x + w, y + h);
        if let Some((cx, cy, cw, ch)) = clip {
            x1 = x1.max(cx);
            y1 = y1.max(cy);
            x2 = x2.min(cx + cw);
            y2 = y2.min(cy + ch);
        }
        if !(x1.is_finite() && y1.is_finite() && x2.is_finite() && y2.is_finite()) || x2 <= x1 || y2 <= y1 {
            return;
        }
        let px = (x1.floor() * sf).floor() as i32 - 1;
        let py = (y1.floor() * sf).floor() as i32 - 1;
        let px2 = (x2.ceil() * sf).ceil() as i32;
        let py2 = (y2.ceil() * sf).ceil() as i32;
        self.add_damage(px, py, px2 - px + 1, py2 - py + 1);
    }

    /// 取出并清空本帧登记的脏区。
    fn take_damage_raw(&self) -> (bool, Vec<(i32, i32, i32, i32)>) {
        let full = self.full_damage.swap(false, Ordering::Relaxed);
        let rects = match self.damage.lock() {
            Ok(mut d) => std::mem::take(&mut *d),
            Err(poisoned) => std::mem::take(&mut *poisoned.into_inner()),
        };
        (full, rects)
    }

    /// 归一本帧的提交决策：无变化 → 跳过；首帧 / resize / 清屏 / 脏区为空 / 脏区面积超画布
    /// 60% → 整幅；否则逐矩形局部提交。矩形在此统一裁剪到画布范围。
    fn take_frame_damage(&self) -> FrameDamage {
        let (full, rects) = self.take_damage_raw();
        let pw = self.width as usize;
        let ph = self.height as usize;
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
            out.push(DamageRect {
                x: rx as u32,
                y: ry as u32,
                width: rw as u32,
                height: rh as u32,
            });
        }
        if out.is_empty() {
            FrameDamage::Full
        } else {
            FrameDamage::Rects(out)
        }
    }

    /// 按 z 序编码单个图元。
    fn draw_one(&self, shape: &Shape) {
        match shape {
            Shape::Rectangle(a) => {
                if a.0.width <= 0 || a.0.height <= 0 {
                    return;
                }
                self.draw_path(&path::rectangle_path(&a.0), &a.1, false);
            }
            Shape::Circle(a) => self.draw_path(&path::circle_path(&a.0), &a.1, false),
            Shape::Ellipse(a) => self.draw_path(&path::ellipse_path(&a.0), &a.1, false),
            Shape::EllipseA(a) => self.draw_path(&path::ellipse_a_path(&a.0), &a.1, false),
            Shape::Triangle(a) => self.draw_path(&path::triangle_path(&a.0), &a.1, false),
            Shape::Sector(a) => self.draw_path(&path::sector_path(&a.0), &a.1, false),
            Shape::Line(a) => self.draw_path(&path::line_path(&a.0), &a.1, false),
            Shape::Arc(a) => self.draw_path(&path::arc_path(&a.0), &a.1, false),
            Shape::Polygon(a) => {
                if let Some(p) = path::polygon_path(&a.0) {
                    self.draw_path(&p, &a.1, a.0.even_odd);
                }
            }
            Shape::Polyline(a) => {
                if let Some(p) = path::polyline_path(&a.0) {
                    self.draw_path(&p, &a.1, a.0.even_odd);
                }
            }
            Shape::Text(a) => self.draw_text_shape(&a.0, &a.1),
            Shape::Image(img) => self.draw_image_shape(img),
        }
    }

    /// 绘制（填充 + 描边）一条逻辑坐标路径。
    ///
    /// 顺序与 tiny-skia 一致：先填后描；两者共用同一份裁剪与变换。
    fn draw_path(&self, path: &BezPath, draw_attr: &DrawAttr, even_odd: bool) {
        // kurbo 的 `bounding_box` 返回的是 `Rect`（空路径为零矩形），故「是否有图元」另判。
        if path.elements().is_empty() {
            return;
        }
        let bounds = path.bounding_box();
        let clip = draw_attr.clip_mask.as_ref().map(|r| {
            (
                r.get_x(),
                r.get_y(),
                r.get_width(),
                r.get_height(),
            )
        });
        if let Some((_, _, cw, ch)) = clip {
            if cw <= 0.0 || ch <= 0.0 {
                return;
            }
        }

        // 脏区：包围盒（含用户变换后取轴对齐外接盒）+ 描边宽度外扩 + 1px AA 余量，再与裁剪求交。
        {
            let (bx, by, bw, bh) = match draw_attr.transform {
                Some(u) => {
                    let (x1, y1, x2, y2) = u.map_rect(
                        bounds.x0 as f32,
                        bounds.y0 as f32,
                        bounds.width() as f32,
                        bounds.height() as f32,
                    );
                    (x1, y1, x2 - x1, y2 - y1)
                }
                None => (
                    bounds.x0 as f32,
                    bounds.y0 as f32,
                    bounds.width() as f32,
                    bounds.height() as f32,
                ),
            };
            let pad = draw_attr
                .stroke_attr
                .as_ref()
                .map(|s| s.line_width as f32)
                .unwrap_or(0.0)
                * draw_attr.transform.map(|u| u.max_scale()).unwrap_or(1.0)
                + 1.0;
            self.add_damage_logical(bx - pad, by - pad, bw + pad * 2.0, bh + pad * 2.0, clip);
        }

        let device = self.device_affine(draw_attr.transform.as_ref());
        let scale = self.scale_affine();
        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let SceneState { ctx, .. } = &mut *guard;

        // 裁剪矩形先经 DPI 缩放烘进设备空间——vello 的 `clip_path_transform` 取当前
        // `transform`（不含 root），所以必须在切到 `device` 之前 push。
        let clipped = match &clip {
            Some((cx, cy, cw, ch)) => {
                ctx.set_transform(scale);
                ctx.push_clip_rect(&KurboRect::new(
                    *cx as f64,
                    *cy as f64,
                    (*cx + *cw) as f64,
                    (*cy + *ch) as f64,
                ));
                true
            }
            None => false,
        };

        ctx.set_transform(device);

        if let Some(fill_attr) = &draw_attr.fill_attr {
            if let Some(paint) = paint::paint_for(&fill_attr.color_style, bounds) {
                ctx.reset_paint_transform();
                ctx.set_fill_rule(if even_odd { Fill::EvenOdd } else { Fill::NonZero });
                ctx.set_paint(paint);
                ctx.fill_path(path);
            }
        }
        if let Some(stroke_attr) = &draw_attr.stroke_attr {
            if stroke_attr.line_width > 0 {
                if let Some(paint) = paint::paint_for(&stroke_attr.color_style, bounds) {
                    ctx.reset_paint_transform();
                    ctx.set_paint(paint);
                    // 线宽在**局部（逻辑）空间**：由变换统一放大，与 tiny-skia 传 width +
                    // transform 的口径一致。默认接头/端点（Miter / Butt / limit 4）也相同。
                    ctx.set_stroke(KurboStroke::new(stroke_attr.line_width as f64));
                    ctx.stroke_path(path);
                }
            }
        }

        if clipped {
            ctx.pop_clip();
        }
        ctx.reset_transform();
        ctx.reset_paint_transform();
    }

    /// 绘制图像：把像素图映射到逻辑目标矩形。
    ///
    /// 图像的画笔空间是**单位正方形**，故用 `paint_transform` 把「逻辑目标矩形 → [0,1]²」
    /// 的映射交给画笔，几何仍是目标矩形本身。这与 tiny-skia 的
    /// `fill_rect(dst, &paint, scale_transform(), None)` 等价，但少了一次纹理解码拷贝——
    /// 像素图按源 `Arc` 地址缓存，同一张图跨帧只转换一次。
    fn draw_image_shape(&self, img: &ImageData) {
        if img.dst_w <= 0.0 || img.dst_h <= 0.0 || img.width == 0 || img.height == 0 {
            return;
        }
        let Some(pixmap) = self.image_pixmap(img) else {
            return;
        };
        let clip = img.clip.as_ref().map(|r| {
            (
                r.get_x(),
                r.get_y(),
                r.get_width(),
                r.get_height(),
            )
        });
        if let Some((_, _, cw, ch)) = clip {
            if cw <= 0.0 || ch <= 0.0 {
                return;
            }
        }
        self.add_damage_logical(img.dst_x, img.dst_y, img.dst_w, img.dst_h, clip);

        let sf = self.scale_factor;
        let dst_rect = KurboRect::new(
            img.dst_x as f64,
            img.dst_y as f64,
            (img.dst_x + img.dst_w) as f64,
            (img.dst_y + img.dst_h) as f64,
        );
        // 采样质量按「目标物理尺寸 / 源尺寸」的偏差分档：1:1 用最近邻（快且不糊），
        // 大面积目标用双线性（像素多，双三次得不偿失），其余用双三次（小图标缩放更锐利）。
        let dev_w = img.dst_w as f64 * sf as f64;
        let dev_h = img.dst_h as f64 * sf as f64;
        let sx = dev_w / img.width as f64;
        let sy = dev_h / img.height as f64;
        let quality = if (sx - 1.0).abs() <= 0.02 && (sy - 1.0).abs() <= 0.02 {
            ImageQuality::Low
        } else if dev_w * dev_h >= 300_000.0 {
            ImageQuality::Medium
        } else {
            ImageQuality::High
        };

        let brush = ImageBrush {
            image: ImageSource::Pixmap(pixmap),
            sampler: ImageSampler {
                quality,
                ..Default::default()
            },
        };
        // 画笔空间 → 路径空间：把目标矩形铺成单位正方形。
        let paint_transform = KurboAffine::translate((img.dst_x as f64, img.dst_y as f64))
            * KurboAffine::scale_non_uniform(
                img.dst_w.max(1e-6) as f64,
                img.dst_h.max(1e-6) as f64,
            );

        let scale = self.scale_affine();
        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let SceneState { ctx, .. } = &mut *guard;
        let clipped = match &clip {
            Some((cx, cy, cw, ch)) => {
                ctx.set_transform(scale);
                ctx.push_clip_rect(&KurboRect::new(
                    *cx as f64,
                    *cy as f64,
                    (*cx + *cw) as f64,
                    (*cy + *ch) as f64,
                ));
                true
            }
            None => false,
        };
        ctx.set_transform(scale);
        ctx.set_paint_transform(paint_transform);
        ctx.set_fill_rule(Fill::NonZero);
        ctx.set_paint(PaintType::Image(brush));
        ctx.fill_rect(&dst_rect);
        if clipped {
            ctx.pop_clip();
        }
        ctx.reset_paint_transform();
        ctx.reset_transform();
    }

    /// 取（或构造）图像对应的 vello 像素图。
    fn image_pixmap(&self, img: &ImageData) -> Option<Arc<Pixmap>> {
        let w = u16::try_from(img.width).ok()?;
        let h = u16::try_from(img.height).ok()?;
        if w == 0 || h == 0 {
            return None;
        }
        let expected = img.width as usize * img.height as usize * 4;
        if img.data.len() != expected {
            tracing::warn!(
                "vello-cpu: 图像像素数与尺寸不符（{} != {}x{}x4），跳过绘制",
                img.data.len(),
                img.width,
                img.height
            );
            return None;
        }
        let key: ImageCacheKey = (
            Arc::as_ptr(&img.data) as usize,
            img.width,
            img.height,
            img.premultiplied,
        );
        if let Ok(cache) = self.image_cache.lock() {
            if let Some((_, pixmap)) = cache.get(&key) {
                return Some(Arc::clone(pixmap));
            }
        }
        // 源数据已标注预乘时直接建图，否则由 `from_parts` 就地预乘一次（结果入缓存）。
        let metadata = PixelMetadata::new(
            if img.premultiplied {
                ImageAlphaType::AlphaPremultiplied
            } else {
                ImageAlphaType::Alpha
            },
            true,
        );
        let pixmap = Arc::new(Pixmap::from_parts((*img.data).clone(), w, h, metadata));
        if let Ok(mut cache) = self.image_cache.lock() {
            if cache.len() >= IMAGE_CACHE_CAP {
                cache.clear();
            }
            cache.insert(key, (img.data.clone(), Arc::clone(&pixmap)));
        }
        Some(pixmap)
    }
}

/// 把渲染尺寸钳到 vello 能表达的 u16 范围（≥1）。
fn clamp_scene_size(width: u32, height: u32) -> (u16, u16) {
    let max = u16::MAX as u32;
    (
        width.max(1).min(max) as u16,
        height.max(1).min(max) as u16,
    )
}

/// 框架字重 → cosmic-text 字重。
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

/// 框架字体样式 → cosmic-text 样式。
fn map_style(s: FontStyle) -> Style {
    match s {
        FontStyle::Normal => Style::Normal,
        FontStyle::Italic => Style::Italic,
        FontStyle::Oblique => Style::Oblique,
    }
}

/// 一次文本布局的结果。
///
/// `groups` 按 `(字面 ID, 字号)` 分组：vello 的 `glyph_run` 一次只吃**同一字面、同一字号**
/// 的字形（字号与 hinting 都是 run 级参数），而 cosmic-text 的 fallback 会把一行文本拆成
/// 多个字面，故必须先分组再逐组提交。
struct LaidText {
    /// 逻辑宽度（最长行）
    width: f32,
    /// 逻辑高度（保守估计，用于脏区）
    height: f32,
    /// 请求的斜体字面不存在，需按 14° 合成斜体
    fake_italic: bool,
    /// `(fontdb ID, 字号, 字形)`
    groups: Vec<(fontdb::ID, f32, Vec<Glyph>)>,
}

impl VelloCpuRender {
    /// 把框架的字体样式映射为可安全用于 shaping 的 `(Style, 是否需合成斜体)`。
    ///
    /// 请求的倾斜样式在当前字体库中没有对应字面时退回 `Style::Normal` 并把第二个返回值置
    /// 真，改由光栅化阶段倾斜 14° 合成斜体。既避免候选字面被过滤为空导致 panic，又保留视觉
    /// 上的斜体效果。合成斜体只变换轮廓、不改变 advance 宽度，故宽度测量取 `.0` 即与实际绘制
    /// 一致。
    fn style_attrs(&self, s: FontStyle) -> (Style, bool) {
        let want = map_style(s);
        if want == Style::Normal || self.slant_styles.contains(&want) {
            (want, false)
        } else {
            (Style::Normal, true)
        }
    }

    /// 把请求的字体族解析为库中实际存在的族。
    ///
    /// 请求族不在库里时（Android 没有 `Microsoft YaHei`、Web 只内嵌了 msyh），直接用
    /// `Family::Name(请求名)` 会让 cosmic-text 走 fallback：按库内 face 顺序取第一个覆盖该
    /// 脚本的字面——Android 的 NotoSansCJK 合集首个 face 是 JP，汉字会画成日文字形。
    fn family_for<'a>(&'a self, requested: &'a str) -> Family<'a> {
        if self.known_families.contains(requested) {
            return Family::Name(requested);
        }
        match self.family_fallback.as_deref() {
            Some(fallback) => Family::Name(fallback),
            None => Family::Name(requested),
        }
    }

    /// 文本宽度测量核心：按字号与可选加粗/斜体/字体族做 shaping，返回**逻辑像素**宽度。
    ///
    /// 与 tiny-skia 的差别：那边按物理字号（`size * sf`）布局再除回 `sf`，本后端本身的文本
    /// 就从逻辑空间起算，故直接按逻辑字号测量——数字更稳，且不随 DPI 变化而抖动。
    fn measure_text_width(
        &self,
        text: &str,
        font_size: f32,
        bold: bool,
        italic: bool,
        family: Option<&str>,
    ) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let cache_key = (
            text.to_string(),
            font_size.to_bits(),
            bold,
            italic,
            family.map(|s| s.to_string()),
        );
        if let Ok(cache) = self.text_width_cache.lock() {
            if let Some(&w) = cache.get(&cache_key) {
                return w;
            }
        }

        let size = if font_size.is_finite() && font_size > 0.0 {
            font_size
        } else {
            1.0
        };
        let result = {
            let metrics = Metrics::new(size, size * 1.2);
            let mut font_system = match self.font_system.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            let mut buffer = Buffer::new(&mut font_system, metrics);
            let mut buffer = buffer.borrow_with(&mut font_system);
            buffer.set_size(None, None);
            let mut attrs = Attrs::new();
            if bold {
                attrs = attrs.weight(Weight::BOLD);
            }
            if italic {
                // 经 style_attrs 而非直接写 Style::Italic：库内无斜体字面时硬要 Italic 会 panic。
                attrs = attrs.style(self.style_attrs(FontStyle::Italic).0);
            }
            if let Some(fam) = family {
                attrs = attrs.family(self.family_for(fam));
            }
            buffer.set_text(text, &attrs, Shaping::Advanced);
            buffer.shape_until_scroll(true);
            let mut max_w = 0.0f32;
            for run in buffer.layout_runs() {
                if run.line_w > max_w {
                    max_w = run.line_w;
                }
            }
            if max_w > 0.0 {
                max_w
            } else {
                text.len() as f32 * size * 0.6
            }
        };

        if let Ok(mut cache) = self.text_width_cache.lock() {
            cache.insert(cache_key, result);
        }
        result
    }

    /// 取（或构造）某个字面的 vello `FontData`。
    ///
    /// vello/glifo 只认 peniko 的 `FontData`，而 cosmic-text 的内部依赖用的是另一份 peniko
    /// （0.3），两者类型不通，只能按字节重建。字面字节在 `Database` 里是借用视图，故这里做
    /// 一次拷贝并按 `fontdb::ID` 缓存——同一字面只拷一次。
    fn font_data_for(&self, id: fontdb::ID) -> Option<peniko::FontData> {
        if let Ok(cache) = self.font_data_cache.lock() {
            if let Some(hit) = cache.get(&id) {
                return hit.clone();
            }
        }
        let data = {
            let font_system = match self.font_system.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            font_system
                .db()
                .with_face_data(id, |bytes, index| {
                    peniko::FontData::new(peniko::Blob::from(bytes.to_vec()), index)
                })
        };
        if let Ok(mut cache) = self.font_data_cache.lock() {
            cache.insert(id, data.clone());
        }
        data
    }

    /// 在**逻辑空间**布局一段文本，返回分组字形与度量。
    ///
    /// 为什么是逻辑空间：字号与行高都按逻辑像素给 cosmic-text，再把整段文本连同 DPI 缩放一起
    /// 交给 `set_transform`。glifo 在「正向均匀缩放 + 无纵向倾斜」时会吸收缩放（`AbsorbScaleHinted`），
    /// 实际字号 = 逻辑字号 × sf，hinting 也发生在物理字号上——与 tiny-skia 按物理字号布局的
    /// 结果等价，但省掉了「物理坐标再除回逻辑」的取整抖动。
    ///
    /// 字形位置的算式来自 cosmic-text 的 `LayoutGlyph::physical`（x 取整、y 截断）去掉取整：
    /// `x = glyph.x + 字号·x_offset`、`y = run.line_y + glyph.y - 字号·y_offset`。
    fn layout_text(&self, text: &Text) -> LaidText {
        let size = if text.font.size.is_finite() && text.font.size > 0.0 {
            text.font.size
        } else {
            1.0
        };
        let (style, fake_italic) = self.style_attrs(text.font.style);
        let metrics = Metrics::new(size, size * 1.2);

        let mut width = 0.0f32;
        let mut last_baseline = 0.0f32;
        let mut groups: Vec<(fontdb::ID, f32, Vec<Glyph>)> = Vec::new();

        {
            let mut font_system = match self.font_system.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            let mut buffer = Buffer::new(&mut font_system, metrics);
            let mut buffer = buffer.borrow_with(&mut font_system);
            buffer.set_size(text.max_width.map(|w| w as f32), None);
            let attrs = Attrs::new()
                .family(self.family_for(&text.font.family))
                .weight(map_weight(text.font.weight))
                .style(style);
            buffer.set_text(&text.content, &attrs, Shaping::Advanced);
            buffer.shape_until_scroll(true);

            for run in buffer.layout_runs() {
                if run.line_w > width {
                    width = run.line_w;
                }
                if run.line_y > last_baseline {
                    last_baseline = run.line_y;
                }
                for glyph in run.glyphs.iter() {
                    let gx = text.x as f32 + glyph.x + glyph.font_size * glyph.x_offset;
                    let gy = text.y as f32 + run.line_y + glyph.y - glyph.font_size * glyph.y_offset;
                    let item = Glyph {
                        id: glyph.glyph_id as u32,
                        x: gx,
                        y: gy,
                    };
                    match groups
                        .iter_mut()
                        .find(|(id, s, _)| *id == glyph.font_id && *s == glyph.font_size)
                    {
                        Some((_, _, bucket)) => bucket.push(item),
                        None => groups.push((glyph.font_id, glyph.font_size, vec![item])),
                    }
                }
            }
        }

        if width <= 0.0 {
            width = text.content.len() as f32 * size * 0.6;
        }
        let line_height = size * 1.2;
        // 基线 + 半个行高的余量足够覆盖下伸部（g / y / p），再以行高兜底。
        let height = (last_baseline + line_height * 0.5).max(line_height);
        LaidText {
            width,
            height,
            fake_italic,
            groups,
        }
    }

    /// 文本颜色：纯色填充取该色，渐变/无色一律落成黑色（与 tiny-skia 的 `text_color_of` 一致）。
    fn text_color_of(draw_attr: &DrawAttr) -> Color {
        match &draw_attr.fill_attr {
            Some(fill_attr) => match &fill_attr.color_style {
                ColorStyle::Color(color) => *color,
                _ => Color::rgb(0, 0, 0),
            },
            None => Color::rgb(0, 0, 0),
        }
    }

    /// 绘制文本：布局 → 逐组提交矢量字形。
    ///
    /// 两段式是为了不嵌套两把锁：布局独占 `font_system`，提交独占 `scene`。若边布局边提交，
    /// 每次字形 run 都要在持 scene 锁时再抢 font_system，多窗口并发时死锁风险与竞争开销都白涨。
    fn draw_text_shape(&self, text: &Text, draw_attr: &DrawAttr) {
        if text.content.is_empty() {
            return;
        }
        let color = Self::text_color_of(draw_attr);
        let clip = draw_attr.clip_mask.as_ref().map(|r| {
            (
                r.get_x(),
                r.get_y(),
                r.get_width(),
                r.get_height(),
            )
        });
        if let Some((_, _, cw, ch)) = clip {
            if cw <= 0.0 || ch <= 0.0 {
                return;
            }
        }

        let laid = self.layout_text(text);
        self.add_damage_logical(text.x as f32, text.y as f32, laid.width, laid.height, clip);
        if laid.groups.is_empty() {
            return;
        }

        let paint = paint::to_vello_color(&color);
        let scale = self.scale_affine();
        let skew = KurboAffine::new([1.0, 0.0, FAKE_ITALIC_SKEW, 1.0, 0.0, 0.0]);

        for (font_id, font_size, glyphs) in laid.groups.iter() {
            let Some(font) = self.font_data_for(*font_id) else {
                tracing::warn!("vello-cpu: 字面 {:?} 取不到字节数据，跳过该组字形", font_id);
                continue;
            };
            let mut guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            let SceneState { ctx, resources, .. } = &mut *guard;

            let clipped = match &clip {
                Some((cx, cy, cw, ch)) => {
                    ctx.set_transform(scale);
                    ctx.push_clip_rect(&KurboRect::new(
                        *cx as f64,
                        *cy as f64,
                        (*cx + *cw) as f64,
                        (*cy + *ch) as f64,
                    ));
                    true
                }
                None => false,
            };

            ctx.set_transform(scale);
            ctx.reset_paint_transform();
            ctx.set_paint(paint);
            {
                // `glyph_run` 在构造时就把当前变换取走，故 `set_transform` 必须先于它。
                let mut builder = ctx.glyph_run(resources, &font);
                builder = builder.font_size(*font_size).hint(true);
                if laid.fake_italic {
                    builder = builder.glyph_transform(skew);
                }
                if let Err(err) = builder.fill_glyphs(glyphs.iter().copied()) {
                    tracing::warn!("vello-cpu: 字形光栅化失败: {:?}", err);
                }
            }

            if clipped {
                ctx.pop_clip();
            }
            ctx.reset_transform();
        }
    }

    /// 滚动复用的取整规则（与 tiny-skia 同式）：区域按**截断**映射到物理像素，纵向位移按
    /// **四舍五入**得到搬运行数。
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

    /// 用指定颜色整幅铺满当前 pixmap（颜色按预乘写入）。
    fn fill_pixmap(&self, guard: &mut SceneState, rgba: [u8; 4]) {
        let premul = premultiply(rgba);
        for px in guard.pixmap.data_as_u8_slice_mut().chunks_exact_mut(4) {
            px.copy_from_slice(&premul);
        }
        guard.pixmap.set_may_have_transparency(rgba[3] != 255);
    }

    /// 把逻辑矩形铺成指定颜色（预乘写入），几何先与裁剪栈交集。
    ///
    /// `clear_rect` 与 `punch_transparent` 共用：两者只差写入的颜色（底色 vs 全透明），
    /// 几何钳位、脏区登记、逐行 memcpy 的规则必须完全一致。
    fn fill_logical_rect(&self, x: i32, y: i32, width: u32, height: u32, rgba: [u8; 4]) {
        let sf = self.scale_factor;
        let mut sx = (x as f32 * sf) as i32;
        let mut sy = (y as f32 * sf) as i32;
        let mut sw = (width as f32 * sf) as i32;
        let mut sh = (height as f32 * sf) as i32;
        // 约束在裁剪栈交集内：嵌套容器（ScrollView 内再嵌 ScrollView）被滚动偏移定位后，
        // 越界清除会覆盖父视口之外的像素。
        if let Some((cx, cy, cw, ch)) = self.clip_intersection() {
            let csx = (cx * sf) as i32;
            let csy = (cy * sf) as i32;
            let csw = (cw * sf) as i32;
            let csh = (ch * sf) as i32;
            let ix1 = sx.max(csx);
            let iy1 = sy.max(csy);
            let ix2 = (sx + sw).min(csx + csw);
            let iy2 = (sy + sh).min(csy + csh);
            sx = ix1;
            sy = iy1;
            sw = (ix2 - ix1).max(0);
            sh = (iy2 - iy1).max(0);
        }
        if sx < 0 {
            sw += sx;
            sx = 0;
        }
        if sy < 0 {
            sh += sy;
            sy = 0;
        }
        if sw <= 0 || sh <= 0 {
            return;
        }
        self.add_damage(sx, sy, sw, sh);

        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let pixmap = &mut guard.pixmap;
        let pw = pixmap.width() as i32;
        let ph = pixmap.height() as i32;
        let col_end = (sx + sw).min(pw);
        let row_end = (sy + sh).min(ph);
        if sx >= col_end || sy >= row_end {
            return;
        }
        let premul = premultiply(rgba);
        let row_len = (col_end - sx) as usize * 4;
        let mut row = vec![0u8; row_len];
        for px in row.chunks_exact_mut(4) {
            px.copy_from_slice(&premul);
        }
        let stride = pw as usize * 4;
        let data = pixmap.data_as_u8_slice_mut();
        for row_i in sy..row_end {
            let off = row_i as usize * stride + sx as usize * 4;
            data[off..off + row_len].copy_from_slice(&row);
        }
        // 写入的是预乘值：底色半透明或打洞（alpha=0）都要保留透明度提示。
        pixmap.set_may_have_transparency(rgba[3] != 255);
    }
}

impl Render for VelloCpuRender {
    /// 编码单个图元：先把裁剪栈交集烘焙进图元自身的 `clip_mask`，再按类型分派。
    ///
    /// 与 tiny-skia 的唯一差别是**不做图层缓冲**：vello 的图元一经编码就带上了当时的
    /// 变换与裁剪，z 序即编码顺序，因此无需（也无法）在提交阶段改主意。
    fn draw_shape(&mut self, mut shape: Shape) {
        if let Some((cx, cy, cw, ch)) = self.clip_intersection() {
            if cw <= 0.0 || ch <= 0.0 {
                return;
            }
            shape = shape.with_clip(Rect::new(cx, cy, cw, ch));
        }
        self.draw_one(&shape);
    }

    /// 绘制解码后的 RGBA 位图。
    ///
    /// 与 tiny-skia 同构：封装成 `Shape::Image` 走统一管线，从而共享裁剪烘焙与 z 序，
    /// 避免直接在 `flush_scene` 之前写像素、被后续图元覆盖。
    fn draw_image(
        &mut self,
        data: &[u8],
        img_width: u32,
        img_height: u32,
        dst_x: f32,
        dst_y: f32,
        dst_w: f32,
        dst_h: f32,
    ) {
        if img_width == 0 || img_height == 0 || dst_w <= 0.0 || dst_h <= 0.0 {
            return;
        }
        // 像素数校验放在 `image_pixmap` 里做：`Pixmap::from_parts` 长度不符会直接 panic。
        let img = ImageData::new(
            Arc::new(data.to_vec()),
            img_width,
            img_height,
            dst_x,
            dst_y,
            dst_w,
            dst_h,
        );
        self.draw_shape(Shape::Image(img));
    }

    /// 重建渲染目标（丢弃全部像素）。
    fn resize(&mut self, width: u32, height: u32) {
        let (sw, sh) = clamp_scene_size(width.max(1), height.max(1));
        let (new_w, new_h) = (sw as u32, sh as u32);
        if self.width == new_w && self.height == new_h {
            return;
        }
        self.width = new_w;
        self.height = new_h;
        {
            let mut guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            // 尺寸与编码上下文必须同进退：ctx 记住的是画布尺寸，pixmap 记住的是像素数。
            guard.ctx.reset_and_resize(sw, sh);
            guard.pixmap = Pixmap::new(sw, sh);
        }
        // 画面已重建：上一帧像素不可复用，本帧必须整幅提交。
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
        // 文本排版虽在逻辑空间进行，但字宽缓存不随尺寸失效；这里只丢弃与画布无关的
        // 度量缓存会让断词边界漂移，故保守清空（与 tiny-skia 同策略）。
        if let Ok(mut cache) = self.text_width_cache.lock() {
            cache.clear();
        }
    }

    /// 调整尺寸并保留旧像素：新面先铺底色，再把新旧重叠区逐行拷回。
    ///
    /// 用于窗口最大化/拖拽期间的过渡帧——OS 已把表面放大，而整树重建还要等去抖，
    /// 期间旧画面必须原位保留，新暴露的右/下条带用主题底色而非未初始化黑填充。
    fn resize_preserving(&mut self, width: u32, height: u32) {
        let (sw, sh) = clamp_scene_size(width.max(1), height.max(1));
        let (new_w, new_h) = (sw as u32, sh as u32);
        if self.width == new_w && self.height == new_h {
            return;
        }
        self.width = new_w;
        self.height = new_h;
        {
            let mut guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.ctx.reset_and_resize(sw, sh);
            let mut next = Pixmap::new(sw, sh);
            let premul = premultiply(self.clear_rgba);
            for px in next.data_as_u8_slice_mut().chunks_exact_mut(4) {
                px.copy_from_slice(&premul);
            }
            next.set_may_have_transparency(self.clear_rgba[3] != 255);
            // 重叠区逐行拷贝（两面的 stride 不同，必须按行而不是整块 memcpy）。
            let old = &guard.pixmap;
            let cw = old.width().min(sw) as usize;
            let ch = old.height().min(sh) as usize;
            if cw > 0 && ch > 0 {
                let src_stride = old.width() as usize * 4;
                let dst_stride = sw as usize * 4;
                let row_bytes = cw * 4;
                let src = old.data_as_u8_slice();
                let dst = next.data_as_u8_slice_mut();
                for row in 0..ch {
                    let s = row * src_stride;
                    let d = row * dst_stride;
                    dst[d..d + row_bytes].copy_from_slice(&src[s..s + row_bytes]);
                }
            }
            guard.pixmap = next;
        }
        // 像素虽仍有效（旧内容 + 底色），但缓冲已重建，保守标记不可复用，待本帧提交后恢复。
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
    }

    fn set_scale_factor(&mut self, scale_factor: f32) {
        let changed = (self.scale_factor - scale_factor).abs() > 1e-6;
        self.scale_factor = scale_factor;
        if changed {
            // DPI 变化时字形 hinting 与像素网格全变，宽度缓存保守丢弃（对齐 tiny-skia）。
            if let Ok(mut cache) = self.text_width_cache.lock() {
                cache.clear();
            }
        }
    }

    fn set_clear_color(&mut self, r: u8, g: u8, b: u8, a: u8) {
        let next = [r, g, b, a];
        if self.clear_rgba != next {
            self.clear_rgba = next;
            // 底色变更（典型：运行时切主题）：此前铺过的底色像素已过时，本帧整幅提交。
            self.full_damage.store(true, Ordering::Relaxed);
        }
    }

    /// 清屏：丢弃已编码但未提交的图元，并把 pixmap 整幅铺成底色。
    ///
    /// `ctx.reset()` 等价于 tiny-skia 的「清空图层缓冲」——它把 dispatcher 里已编码的
    /// 条带连同画笔/变换/裁剪状态一起归零，故随后提交的是一张干净画布。
    fn clear(&mut self) {
        {
            let mut guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.ctx.reset();
            let rgba = self.clear_rgba;
            self.fill_pixmap(&mut guard, rgba);
        }
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
    }

    /// 用底色填充指定逻辑矩形。
    ///
    /// 先提交已编码图元再写像素：vello 是编码→提交两段式，像素写入无法「垫在」已编码图元
    /// 之下，先落盘才能让「擦除」作用于当前画面（与 render-wgpu 后端的 flush 后擦除一致）。
    fn clear_rect(&mut self, x: i32, y: i32, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.flush_scene();
        let rgba = self.clear_rgba;
        self.fill_logical_rect(x, y, width, height, rgba);
    }

    /// 把指定逻辑矩形擦为全透明（预乘全 0），供 Scene3D `z-order=below` 打洞。
    fn punch_transparent(&mut self, x: i32, y: i32, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.flush_scene();
        self.fill_logical_rect(x, y, width, height, [0, 0, 0, 0]);
    }

    fn window_id(&self) -> u64 {
        self.window_id
    }

    fn set_window_id(&mut self, id: u64) {
        self.window_id = id;
    }

    fn can_reuse_frame(&self) -> bool {
        self.frame_reusable
    }

    /// 滚动复用：把 (x, y, w, h) 区域在 pixmap 上按 (dx, dy) 原地平移。
    ///
    /// 不先提交已编码图元：这些图元带的是**绝对坐标**，提交前平移不会影响它们，最终落在
    /// 与 tiny-skia（先平移像素、后光栅化缓冲图元）完全相同的位置。
    fn blit_scroll(&mut self, x: i32, y: i32, w: u32, h: u32, dx: f32, dy: f32) -> bool {
        if !self.frame_reusable {
            return false;
        }
        let sf = self.scale_factor;
        let (px, py, pw, ph, pdy) = self.scroll_geom(x, y, w, h, dy);
        let pdx = (dx * sf).round() as i32;
        if pdx == 0 && pdy == 0 {
            return true;
        }
        if px < 0 || py < 0 || pw <= 0 || ph <= 0 {
            return false;
        }
        // 平移改写源区与目标区两块像素，两者都登记为脏区（取并集的保守超集）。
        self.add_damage(px, py, pw, ph);
        self.add_damage(px + pdx, py + pdy, pw, ph);

        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let pixmap = &mut guard.pixmap;
        let dw = pixmap.width() as i32;
        let dh = pixmap.height() as i32;
        let stride = dw as usize * 4;
        let data = pixmap.data_as_u8_slice_mut();
        // 源/目标列范围都收在区域与画布内，不向区域外溢出像素。
        let dxs = (px + pdx).max(px);
        let dxe = (px + pdx + pw).min(px + pw).min(dw).min(dw + pdx);
        let count = dxe - dxs;
        if count <= 0 {
            return true;
        }
        let len = count as usize * 4;
        // 内容下移（pdy>0）时从末行往前拷，上移时从首行往后拷，避免覆盖尚未读取的源行。
        for i in 0..ph {
            let row = if pdy > 0 { ph - 1 - i } else { i };
            let dst_row = py + row;
            let src_row = dst_row - pdy;
            if src_row < py || src_row >= py + ph || dst_row < 0 || dst_row >= dh || src_row >= dh {
                continue;
            }
            let s_off = src_row as usize * stride + (dxs - pdx) as usize * 4;
            let d_off = dst_row as usize * stride + dxs as usize * 4;
            data.copy_within(s_off..s_off + len, d_off);
        }
        true
    }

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

    /// 把已编码的场景提交到 pixmap（vello 无图层栈，这里就是唯一的「落盘」动作）。
    fn flush_shapes(&mut self) {
        self.flush_scene();
    }

    fn get_text_width(&self, text: &str, font_size: f32) -> f32 {
        self.measure_text_width(text, font_size, false, false, None)
    }

    fn get_text_width_style(&self, text: &str, font_size: f32, bold: bool, italic: bool) -> f32 {
        self.measure_text_width(text, font_size, bold, italic, None)
    }

    fn get_text_width_font(
        &self,
        text: &str,
        font_size: f32,
        family: &str,
        bold: bool,
        italic: bool,
    ) -> f32 {
        self.measure_text_width(text, font_size, bold, italic, Some(family))
    }

    /// 光栅化本帧并写入 softbuffer 风格的 `0x00RRGGBB` u32 缓冲。
    fn render_to_buffer(&mut self, buffer: &mut [u32]) {
        self.flush_scene();
        let decision = self.take_frame_damage();
        if matches!(decision, FrameDamage::Skip) {
            if let Ok(mut slot) = self.present_rects.lock() {
                *slot = Some(Vec::new());
            }
            return;
        }
        {
            let guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            let pixmap = &guard.pixmap;
            let pw = pixmap.width() as usize;
            let ph = pixmap.height() as usize;
            let data = pixmap.data_as_u8_slice();
            match decision {
                FrameDamage::Full => {
                    let len = buffer.len().min(pw * ph).min(data.len() / 4);
                    // pixmap 是预乘 RGBA8（R,G,B,A 字节序），softbuffer 要 0x00RRGGBB：
                    // 丢掉 alpha、把 R 抬到高位。chunks_exact 让编译器自动向量化。
                    for (dst, src) in buffer[..len].iter_mut().zip(data.chunks_exact(4)) {
                        *dst = ((src[0] as u32) << 16) | ((src[1] as u32) << 8) | src[2] as u32;
                    }
                    if let Ok(mut slot) = self.present_rects.lock() {
                        *slot = None;
                    }
                }
                FrameDamage::Rects(rects) => {
                    let buf_len = buffer.len();
                    let mut out: Vec<DamageRect> = Vec::with_capacity(rects.len());
                    for rect in rects {
                        let (rx, ry) = (rect.x as usize, rect.y as usize);
                        let (rw, rh) = (rect.width as usize, rect.height as usize);
                        if rw == 0 || rh == 0 {
                            continue;
                        }
                        // 越界保护：区间末像素必须同时落在 buffer 与 pixmap 内。
                        let last = (ry + rh - 1) * pw + rw;
                        if last > buf_len || last * 4 > data.len() || ry * pw + rx >= pw * ph {
                            continue;
                        }
                        for row in ry..ry + rh {
                            let base = row * pw + rx;
                            let src = &data[base * 4..(base + rw) * 4];
                            for (i, px) in src.chunks_exact(4).enumerate() {
                                buffer[base + i] =
                                    ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | px[2] as u32;
                            }
                        }
                        out.push(rect);
                    }
                    if let Ok(mut slot) = self.present_rects.lock() {
                        *slot = if out.is_empty() { None } else { Some(out) };
                    }
                }
                FrameDamage::Skip => unreachable!("已在上面提前返回"),
            }
        }
        // 提交完成后 pixmap 就是「上一帧画面」：不清空、不交换，下一帧在其上增量覆盖。
        self.frame_reusable = true;
    }

    /// GPU 呈现路径（wgpu staging 上传）用：整幅预乘 RGBA 拷入 `dst`，脏区照常记账。
    fn render_to_rgba(&mut self, dst: &mut Vec<u8>) -> Option<(u32, u32)> {
        self.flush_scene();
        let decision = self.take_frame_damage();
        let guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let pixmap = &guard.pixmap;
        let (pw, ph) = (pixmap.width() as usize, pixmap.height() as usize);
        let size = (pw as u32, ph as u32);
        match decision {
            FrameDamage::Skip => {
                if let Ok(mut slot) = self.present_rects.lock() {
                    *slot = Some(Vec::new());
                }
                return Some(size);
            }
            FrameDamage::Full => {
                dst.clear();
                dst.extend_from_slice(pixmap.data_as_u8_slice());
                if let Ok(mut slot) = self.present_rects.lock() {
                    *slot = None;
                }
            }
            FrameDamage::Rects(rects) => {
                // 局部提交时仍整幅拷满（呈现层按整幅上传），只把提交矩形交出去。
                dst.clear();
                dst.extend_from_slice(pixmap.data_as_u8_slice());
                let mut out: Vec<DamageRect> = Vec::with_capacity(rects.len());
                for rect in rects {
                    let (ry, rh) = (rect.y as usize, rect.height as usize);
                    let rw = rect.width as usize;
                    if rw == 0 || rh == 0 || (ry + rh - 1) * pw + rw > pw * ph {
                        continue;
                    }
                    out.push(rect);
                }
                if let Ok(mut slot) = self.present_rects.lock() {
                    *slot = if out.is_empty() { None } else { Some(out) };
                }
            }
        }
        drop(guard);
        self.frame_reusable = true;
        Some(size)
    }

    /// Web(`<canvas>`) 零拷贝呈现：把 pixmap 本体交给 `sink`。
    fn present_rgba(&mut self, sink: &mut dyn FnMut(&[u8], u32, u32, Option<Vec<DamageRect>>)) {
        self.flush_scene();
        let decision = self.take_frame_damage();
        {
            let guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            let pixmap = &guard.pixmap;
            let (w, h) = (pixmap.width() as u32, pixmap.height() as u32);
            let data = pixmap.data_as_u8_slice();
            match decision {
                // 无变化：交出空切片 + `Some(空)`，呈现层据此跳过提交。
                FrameDamage::Skip => sink(&[], w, h, Some(Vec::new())),
                FrameDamage::Full => sink(data, w, h, None),
                FrameDamage::Rects(rects) => sink(data, w, h, Some(rects)),
            }
        }
        self.frame_reusable = true;
    }

    fn push_clip(&mut self, x: i32, y: i32, width: u32, height: u32) {
        if let Ok(mut stack) = self.clip_stack.write() {
            stack.push((x as f32, y as f32, width as f32, height as f32));
        }
    }

    /// 浮点逻辑坐标裁剪：供滚动条带按物理像素网格设定边界。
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

    fn current_clip(&self) -> Option<(f32, f32, f32, f32)> {
        self.clip_intersection()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    /// 快照当前画面像素（预乘 RGBA8），供 Overlay 收起时整体还原。
    ///
    /// 与 tiny-skia 一致**不主动提交**：调用方约定先 `flush_shapes()` 再快照，
    /// 否则快照里不含刚刚编码的图元。
    fn save_background(&mut self) {
        let bytes = {
            let guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            guard.pixmap.data_as_u8_slice().to_vec()
        };
        if let Ok(mut saved) = self.saved_background.lock() {
            *saved = Some(bytes);
        }
    }

    fn restore_background(&mut self) {
        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let Ok(saved) = self.saved_background.lock() else {
            return;
        };
        let Some(bg) = saved.as_ref() else {
            return;
        };
        // 尺寸变更后旧快照长度对不上，此时只还原重叠前缀，其余保持现状。
        let dst = guard.pixmap.data_as_u8_slice_mut();
        let n = dst.len().min(bg.len());
        if n > 0 {
            dst[..n].copy_from_slice(&bg[..n]);
        }
        drop(saved);
        drop(guard);
        // 整幅恢复背景，画面全变，需全量提交。
        self.full_damage.store(true, Ordering::Relaxed);
    }

    fn has_saved_background(&self) -> bool {
        match self.saved_background.lock() {
            Ok(saved) => saved.is_some(),
            Err(poisoned) => poisoned.into_inner().is_some(),
        }
    }

    fn clear_saved_background(&mut self) {
        if let Ok(mut saved) = self.saved_background.lock() {
            *saved = None;
        }
    }

    fn get_logical_size(&self) -> (f32, f32) {
        let sf = self.scale_factor;
        if sf <= 0.0 {
            return (self.width as f32, self.height as f32);
        }
        (self.width as f32 / sf, self.height as f32 / sf)
    }

    fn get_scale_factor(&self) -> f32 {
        self.scale_factor
    }

    fn force_full_damage(&mut self) {
        self.full_damage.store(true, Ordering::Relaxed);
    }

    fn take_present_damage(&mut self) -> Option<Vec<DamageRect>> {
        match self.present_rects.lock() {
            Ok(mut slot) => slot.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        }
    }
}

/// RGBA（非预乘，0-255）→ 预乘 RGBA，供直接写像素的路径使用。
///
/// vello 的 `Pixmap` 与 tiny-skia 一样存预乘 alpha，直接 memcpy 的路径必须自己折算。
fn premultiply(rgba: [u8; 4]) -> [u8; 4] {
    let [r, g, b, a] = rgba;
    if a == 255 {
        return rgba;
    }
    let m = |c: u8| ((c as u16 * a as u16 + 127) / 255) as u8;
    [m(r), m(g), m(b), a]
}

/// 后端自测：像素级回归 + 脏区契约。
///
/// 全部用例都从真实 [`Render`] 入口进入（无需开窗），把「vello 两段式编码 → 光栅化」
/// 的行为钉在可回归的断言上，重点覆盖三处最容易静默出错的约定：
/// 1. 三态脏区（`None`=整幅 / `Some(空)`=跳过 / `Some(rects)`=局部）与 tiny-skia 一致；
/// 2. 增量合成依赖 `TargetInit::SrcOver` —— 本帧未重绘的旧像素必须原位保留；
/// 3. 逻辑 / 物理坐标的换算（DPI 缩放、图像目标矩形、滚动搬运行数）不偏半像素。
#[cfg(test)]
mod tests {
    use super::*;
    use huiyu_gui_graphics::attr::FillAttr;
    use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
    use huiyu_gui_graphics::shape::ShapeAttr;
    use huiyu_gui_ui::style::font::Font;

    const W: u32 = 64;
    const H: u32 = 48;
    /// 允许的通道误差：8 位 → f32（非预乘）→ 预乘 → 8 位有一次往返取整。
    const TOL: i32 = 2;

    /// 黑底渲染器：底色固定为不透明黑，方便断言「未被覆盖」的像素。
    fn renderer() -> VelloCpuRender {
        let mut r = VelloCpuRender::new(W, H);
        r.set_clear_color(0, 0, 0, 255);
        r.clear();
        r
    }

    fn rect_shape(x: i32, y: i32, w: i32, h: i32, color: Color) -> Shape {
        Shape::Rectangle(ShapeAttr(
            Rectangle::new(x, y, w, h),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(color))),
        ))
    }

    fn buffer(width: u32, height: u32) -> Vec<u32> {
        vec![0u32; (width * height) as usize]
    }

    /// 取物理像素 RGB（`render_to_buffer` 的排布是 `0x00RRGGBB`，与 tiny-skia 后端同式）。
    fn rgb(buf: &[u32], width: u32, x: u32, y: u32) -> [i32; 3] {
        let p = buf[(y * width + x) as usize];
        [
            ((p >> 16) & 0xff) as i32,
            ((p >> 8) & 0xff) as i32,
            (p & 0xff) as i32,
        ]
    }

    fn assert_rgb(buf: &[u32], width: u32, x: u32, y: u32, want: [u8; 3], what: &str) {
        let got = rgb(buf, width, x, y);
        for (ch, (g, w)) in got.iter().zip(want.iter()).enumerate() {
            assert!(
                (*g - *w as i32).abs() <= TOL,
                "{what}：像素 ({x},{y}) 通道 {ch} 偏差超限，期望 {w} 实得 {g}"
            );
        }
    }

    #[test]
    fn solid_rect_lands_on_device_pixels() {
        let mut r = renderer();
        r.draw_shape(rect_shape(10, 10, 20, 20, Color::rgb(255, 0, 0)));
        let mut buf = buffer(W, H);
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 20, 20, [255, 0, 0], "矩形内部");
        assert_rgb(&buf, W, 2, 2, [0, 0, 0], "矩形外部");
    }

    /// 三态脏区契约 + 增量合成：第二帧之所以能「跳过」，前提是上一帧像素原位保留。
    #[test]
    fn damage_contract_is_full_then_skip_then_partial() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        r.draw_shape(rect_shape(4, 4, 16, 16, Color::rgb(255, 0, 0)));
        r.render_to_buffer(&mut buf);
        assert!(r.take_present_damage().is_none(), "首帧必须整幅提交");

        // 第二帧没有任何新图元：必须跳过提交，而不是整幅重传。
        r.render_to_buffer(&mut buf);
        assert_eq!(
            r.take_present_damage(),
            Some(Vec::new()),
            "无变化的帧应跳过提交"
        );

        // 第三帧只补画右下角一小块：脏区必须局部，且完整覆盖该块。
        r.draw_shape(rect_shape(44, 28, 8, 8, Color::rgb(0, 255, 0)));
        r.render_to_buffer(&mut buf);
        let dmg = r
            .take_present_damage()
            .expect("局部脏区不应退化为整幅");
        assert!(!dmg.is_empty(), "局部脏区不能为空");
        let covered = dmg
            .iter()
            .any(|d| d.x <= 44 && d.y <= 28 && d.x + d.width >= 52 && d.y + d.height >= 36);
        assert!(covered, "脏区必须覆盖新画的小块：{dmg:?}");
        let area: u32 = dmg.iter().map(|d| d.width * d.height).sum();
        assert!(area < W * H / 2, "小块更新不应整幅提交（面积 {area}）");
        // 旧像素未被擦掉、新图元已落盘——这正是 `TargetInit::SrcOver` 要保证的。
        assert_rgb(&buf, W, 10, 10, [255, 0, 0], "旧图元必须保留");
        assert_rgb(&buf, W, 48, 32, [0, 255, 0], "新图元必须绘制");
    }

    #[test]
    fn clear_rect_erases_previous_pixels() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        r.draw_shape(rect_shape(0, 0, 32, 32, Color::rgb(0, 0, 255)));
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 10, 10, [0, 0, 255], "清除前");

        r.clear_rect(0, 0, 16, 16);
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 10, 10, [0, 0, 0], "清除区应铺回底色");
        assert_rgb(&buf, W, 24, 24, [0, 0, 255], "清除区外必须保留");
    }

    /// 打洞写的是 alpha=0，只能经 RGBA 通道验证（`render_to_buffer` 丢弃 alpha）。
    #[test]
    fn punch_transparent_zeroes_alpha_in_place() {
        let mut r = renderer();
        r.draw_shape(rect_shape(0, 0, 32, 32, Color::rgb(255, 0, 0)));
        let mut rgba = Vec::new();
        assert_eq!(r.render_to_rgba(&mut rgba), Some((W, H)), "首帧必须产出像素");
        assert_eq!(rgba[((10 * W + 10) * 4 + 3) as usize], 255, "打洞前不透明");

        r.punch_transparent(0, 0, 16, 16);
        let mut rgba = Vec::new();
        r.render_to_rgba(&mut rgba).expect("第二帧");
        let hole = ((8 * W + 8) * 4) as usize;
        assert_eq!(&rgba[hole..hole + 4], &[0, 0, 0, 0], "打洞区应擦成全透明");
        assert_eq!(rgba[((24 * W + 24) * 4 + 3) as usize], 255, "打洞区外必须保留");
    }

    /// 滚动复用：位移只搬像素，未被源覆盖的条带保留旧像素（由调用方按条带补绘）。
    #[test]
    fn blit_scroll_shifts_pixels_down() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        assert!(
            !r.blit_scroll(0, 0, W, H, 0.0, 8.0),
            "尚未提交任何帧时不可复用"
        );

        r.draw_shape(rect_shape(4, 4, 16, 8, Color::rgb(255, 255, 0)));
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 8, 6, [255, 255, 0], "滚动前");

        assert!(
            r.blit_scroll(0, 0, W, H, 0.0, 8.0),
            "已提交的帧应可复用"
        );
        // 滚动本身只搬像素，不需要任何图元；再出一帧把位移落进缓冲。
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 8, 14, [255, 255, 0], "内容应下移 8 行");
        assert_rgb(
            &buf,
            W,
            8,
            6,
            [255, 255, 0],
            "顶部条带无源像素可搬，保留旧内容（由调用方补绘）",
        );
        assert_rgb(&buf, W, 56, 40, [0, 0, 0], "区域外不受影响");
    }

    #[test]
    fn clip_stack_limits_shape() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        r.push_clip(0, 0, 16, 16);
        r.draw_shape(rect_shape(0, 0, W as i32, H as i32, Color::rgb(255, 0, 0)));
        r.pop_clip();
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 8, 8, [255, 0, 0], "裁剪区内");
        assert_rgb(&buf, W, 40, 40, [0, 0, 0], "裁剪区外");
        assert_eq!(r.current_clip(), None, "clip 栈应已弹空");
    }

    /// DPI：几何全按逻辑坐标编码，物理落点由 `set_transform(scale)` 决定。
    #[test]
    fn scale_factor_maps_logical_to_device() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        r.set_scale_factor(2.0);
        assert_eq!(r.get_logical_size(), (W as f32 / 2.0, H as f32 / 2.0));
        r.draw_shape(rect_shape(0, 0, 16, 16, Color::rgb(0, 255, 0)));
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 30, 30, [0, 255, 0], "逻辑 16px 在 2× 下覆盖到物理 32px");
        assert_rgb(&buf, W, 34, 34, [0, 0, 0], "物理 32px 之外不应被覆盖");
    }

    /// 过渡帧：旧画面原位保留，新暴露条带以底色填充（不能出现未初始化黑）。
    #[test]
    fn resize_preserving_keeps_overlap_and_fills_new_area() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        r.draw_shape(rect_shape(4, 4, 16, 16, Color::rgb(255, 0, 0)));
        r.render_to_buffer(&mut buf);

        let (nw, nh) = (W + 16, H + 12);
        r.resize_preserving(nw, nh);
        let mut bigger = buffer(nw, nh);
        r.render_to_buffer(&mut bigger);
        assert_rgb(&bigger, nw, 8, 8, [255, 0, 0], "重叠区必须原位保留");
        assert_rgb(&bigger, nw, nw - 4, nh - 4, [0, 0, 0], "新暴露区应铺底色");
    }

    /// 渐变端点取路径包围盒（画笔空间 = 路径空间），上下两端必须呈现色标两端。
    #[test]
    fn vertical_gradient_spans_shape_bounds() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        let gradient = huiyu_gui_ui::style::gradient::Gradient::linear(
            (0.0, 1.0),
            &[
                (Color::rgb(255, 0, 0), 0.0),
                (Color::rgb(0, 0, 255), 1.0),
            ],
        );
        r.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(8, 8, 32, 32),
            DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Gradient(gradient))),
        )));
        r.render_to_buffer(&mut buf);
        let top = rgb(&buf, W, 24, 10);
        let bottom = rgb(&buf, W, 24, 38);
        assert!(top[0] > bottom[0] + 100, "渐变顶应偏红：顶 {top:?} 底 {bottom:?}");
        assert!(bottom[2] > top[2] + 100, "渐变底应偏蓝：顶 {top:?} 底 {bottom:?}");
    }

    /// 图像画笔空间是单位正方形，靠 `paint_transform` 铺满目标矩形——映射错了就会画到别处。
    #[test]
    fn image_maps_to_target_rect() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        let img = [0u8, 255, 0, 255].repeat(4); // 2×2 纯绿
        r.draw_image(&img, 2, 2, 8.0, 8.0, 16.0, 16.0);
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 16, 16, [0, 255, 0], "图像目标矩形内部");
        assert_rgb(&buf, W, 2, 2, [0, 0, 0], "图像目标矩形外部");
    }

    /// 文本走 glifo 矢量字形，验证 shaping → 字面取数 → 光栅化整条链路能出可见像素。
    #[test]
    fn text_renders_glyph_pixels() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        assert!(r.get_text_width("中文字形", 18.0) > 0.0, "测量必须为正");
        let text = Text::new(4, 4, "中Ab".to_string()).with_font(Font::new(String::new(), 18.0));
        r.draw_shape(Shape::Text(ShapeAttr(
            text,
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(
                255, 255, 255,
            )))),
        )));
        r.render_to_buffer(&mut buf);
        let lit = buf.iter().filter(|&&p| ((p >> 16) & 0xff) > 100).count();
        assert!(lit > 20, "文本应画出可见字形像素，实得 {lit}");
    }
}
