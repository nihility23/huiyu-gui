//! Vello CPU 渲染器实现。
//!
//! 对外契约（[`Render`]）与 tiny-skia 后端逐项对齐，但内部模型完全不同：tiny-skia 先把图元
//! 堆进图层栈、呈现时才逐条光栅化；vello_cpu 是「编码 → 提交」两段式，图元先编码成稀疏条带
//! （sparse strips），提交时才一次性光栅化进持久 pixmap。因此本实现**没有图层栈**：`draw_shape`
//! 只登记脏区并把图元压进待编码队列，[`flush_shapes`](Render::flush_shapes) / 三个呈现入口
//! 才统一编码并光栅化。
//!
//! 延迟编码不是为了好看，而是增量的前提：vello 的条带恒从场景第 0 行起算、`offset` 又只能
//! 向右下平移，想跳过脏区上方的行就必须**在编码时**就把整批图元上移。上移量（脏区上沿）
//! 只有等本批图元都登记完才知道，所以编码必须推迟（详见 `VelloCpuRender::flush_scene`）。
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

use cosmic_text::{
    Attrs, Buffer, Fallback, Family, FontSystem, Metrics, PlatformFallback, Shaping, Style, Weight,
};
use huiyu_gui_common::util::font_util::{
    fallback_font_families, family_chain, load_fallback_font_data, load_msyh_font,
    load_registered_font_data,
};
use unicode_script::Script as UnicodeScript;
use huiyu_gui_graphics::attr::DrawAttr;
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::rect::Rect;
use huiyu_gui_graphics::render::{DamageRect, PageMix, Render, ShapeKind};
// 行带并行的判据（带数 / 带高 / 等效工作量门槛）与 tiny-skia 后端共用同一份实现。
#[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
use huiyu_gui_graphics::render as page_adapt;
use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::{FontStyle, FontWeight};
// `Shape` 是 kurbo 的扩展 trait（`bounding_box` 等方法在它上面），必须进作用域。
use vello_cpu::kurbo::{
    Affine as KurboAffine, BezPath, Rect as KurboRect, Shape as KurboShape, Stroke as KurboStroke,
};
use vello_cpu::peniko::{self, Fill, ImageAlphaType, ImageBrush, ImageQuality, ImageSampler};
use vello_cpu::{
    Glyph, ImageSource, PaintType, PixelMetadata, Pixmap, PixmapMut, RasterizerSettings,
    RenderContext, Resources, TargetInit,
};

use crate::render::{paint, path};

/// 默认铺底颜色（深灰近黑），与 tiny-skia 后端的 `clear_rgba` 初值一致。
const DEFAULT_CLEAR_RGBA: [u8; 4] = [30, 30, 35, 255];

/// 单帧脏矩形上限：达到后把新矩形并入面积增量最小的已有矩形（保持逐矩形提交，
/// 不再降级为整帧全量）。与 tiny-skia 后端同值。
const MAX_DAMAGE_RECTS: usize = 128;

/// 把 `rect` 并入脏矩形列表：被包含则丢弃；相交或共边相邻则合并并移除被并项，
/// 重复至稳定；达上限时并入并集面积增量最小的已有矩形。
fn push_damage_rect(d: &mut Vec<(i32, i32, i32, i32)>, mut rect: (i32, i32, i32, i32)) {
    let area = |r: (i32, i32, i32, i32)| r.2 as i64 * r.3 as i64;
    let union = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        let x0 = a.0.min(b.0);
        let y0 = a.1.min(b.1);
        let x1 = (a.0 + a.2).max(b.0 + b.2);
        let y1 = (a.1 + a.3).max(b.1 + b.3);
        (x0, y0, x1 - x0, y1 - y0)
    };
    let contains = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        b.0 >= a.0 && b.1 >= a.1 && b.0 + b.2 <= a.0 + a.2 && b.1 + b.3 <= a.1 + a.3
    };
    let mergeable = |a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)| {
        let ax1 = a.0 + a.2;
        let ay1 = a.1 + a.3;
        let bx1 = b.0 + b.2;
        let by1 = b.1 + b.3;
        let x_overlap = a.0 < bx1 && b.0 < ax1;
        let y_overlap = a.1 < by1 && b.1 < ay1;
        let x_touch = a.0 <= bx1 && b.0 <= ax1;
        let y_touch = a.1 <= by1 && b.1 <= ay1;
        (x_overlap && y_touch) || (y_overlap && x_touch)
    };
    loop {
        let mut merged = false;
        let mut i = 0;
        while i < d.len() {
            let a = d[i];
            if contains(a, rect) {
                return;
            }
            if mergeable(a, rect) {
                rect = union(a, rect);
                d.swap_remove(i);
                merged = true;
                break;
            }
            i += 1;
        }
        if !merged {
            break;
        }
    }
    if d.len() < MAX_DAMAGE_RECTS {
        d.push(rect);
        return;
    }
    let mut best = 0usize;
    let mut best_growth = i64::MAX;
    let mut best_rect = rect;
    for (i, &a) in d.iter().enumerate() {
        let u = union(a, rect);
        let growth = area(u) - area(a);
        if growth < best_growth {
            best_growth = growth;
            best = i;
            best_rect = u;
        }
    }
    d[best] = best_rect;
}

/// 解码图像缓存容量（项）。满则整体清空——图像的像素集合通常很小且稳定，LRU 不值得。
const IMAGE_CACHE_CAP: usize = 64;

/// 已排版文本缓存容量（项）。满则整体清空（与图像缓存同策略）：UI 里同时出现的文本串
/// 通常只有几十到几百条，整清一次的代价远低于维护 LRU。
const TEXT_LAYOUT_CACHE_CAP: usize = 512;

/// 行带（靶面行区间）上下沿的安全余量（物理像素）。
///
/// 截断的依据是脏区记账「必须覆盖图元全部可见像素」：本后端的 `damage_rect_logical`
/// 按包围盒 + 描边外扩 + 1px AA 余量记账，文字按 layout 的 `width/height` 记账（下伸部
/// 靠行高兜底）。上下各留 8px 兜住字形/描边的取整误差，避免越界像素被截掉后留下残影。
const DIRTY_BAND_MARGIN: u32 = 8;

/// 单测用的并行开关覆写：0=按环境变量，1=强制启用，2=强制禁用。
///
/// 正确性测试要能「同一帧、同一实例参数，只切换并行开关」做逐像素对照，而环境变量是进程级、
/// 读一次就缓存的，改不动。
#[cfg(all(test, feature = "hy-par-raster", not(target_arch = "wasm32")))]
static PAR_RASTER_TEST_OVERRIDE: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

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

/// P2-9 字体回退实现（与 tiny-skia 后端同构）：`common_fallback` 返回 [`fallback_font_families`]
/// （CJK → 彩色 emoji → 符号/图标），其余委派平台默认实现。
struct HuiyuFallback;

impl Fallback for HuiyuFallback {
    fn common_fallback(&self) -> &'static [&'static str] {
        fallback_font_families()
    }

    fn forbidden_fallback(&self) -> &'static [&'static str] {
        PlatformFallback.forbidden_fallback()
    }

    fn script_fallback(&self, script: UnicodeScript, locale: &str) -> &'static [&'static str] {
        PlatformFallback.script_fallback(script, locale)
    }
}

/// 图像缓存的键：`(像素 buffer 地址, 宽, 高, 是否已预乘)`。
///
/// 用 `Arc` 的地址做键是安全的：缓存值同时持有该 `Arc` 的强引用，源 `Vec` 在条目存活期间
/// 不会被释放，因此地址不可能被别的图像复用。
type ImageCacheKey = (usize, u32, u32, bool, u8);

/// 已排版文本缓存的键：`(内容, 字号 bits, 字重, 样式, 族名, 最大宽度)`。
///
/// 位置（`Text::x/y`）**不进键**：缓存里存的是相对字形坐标，绘制时才整体平移，因此滚动、
/// 动画、拖拽这类只改坐标的帧照样命中。字重/样式取枚举判别值（均为无载荷枚举，可直接
/// 转换），族名与最大宽度照原样参与——它们都会改变断行与字形选择。
type TextLayoutKey = (String, u32, u8, u8, Option<String>, Option<i32>);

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

/// 一条待编码的绘制指令。
///
/// vello 的图元一经编码，设备坐标就固化了；而「本帧该光栅化哪几行像素」要等本批图元凑齐
/// 才完整（见 [`VelloCpuRender::flush_scene`]）。所以绘制期只做裁剪门禁、脏区登记与入队，
/// 编码留到提交期——但排版、字面取字节、图像解码这些**与提交无关**的准备工作仍在绘制期
/// 做完并入队，避免把字体/图像缓存的锁带进提交阶段。
enum PendingDraw {
    /// 已构造好的路径
    Path {
        path: BezPath,
        /// 逻辑空间包围盒（绘制期已算过，编码期还要用它定渐变端点）
        bounds: KurboRect,
        attr: DrawAttr,
        even_odd: bool,
    },
    /// 已排版并解析好字面的文本
    Text {
        text: Text,
        laid: Arc<LaidText>,
        /// 与 `laid.groups` 逐项对应；取不到字节的字面为 `None`（编码时跳过该组）
        fonts: Vec<Option<peniko::FontData>>,
        color: Color,
        clip: Option<(f32, f32, f32, f32)>,
    },
    /// 已解码的图像
    Image { img: ImageData, pixmap: Arc<Pixmap> },
}

impl PendingDraw {
    /// 成本类型：只用于页面适配的等效工作量统计（见 [`PageMix`]）。
    ///
    /// 与 `Shape` 的分类同口径，但提交期手里只有已解码的指令，故按变体自判一次。
    fn kind(&self) -> ShapeKind {
        match self {
            PendingDraw::Path { .. } => ShapeKind::Vector,
            PendingDraw::Text { .. } => ShapeKind::Text,
            PendingDraw::Image { .. } => ShapeKind::Image,
        }
    }
}

/// 待编码队列，附本批图元覆盖的物理行范围。
///
/// 行范围只由**图元**贡献：清屏、擦除、滚动搬运都是直接写像素的操作，落盘不经过 vello，
/// 因此不影响靶面该截到哪一行。
struct PendingScene {
    /// 每条指令连同它的脏区行区间 `[y, y + h)`。
    ///
    /// 串行提交只用队列整体的 `top..bottom`；行带并行时各带要靠**逐条**行区间筛掉不相干的
    /// 图元，否则每条带都要把全页图元的路径构建重跑一遍（几何多时这份重复开销随带数线性增长）。
    draws: Vec<(PendingDraw, (i32, i32))>,
    /// 本批图元的成本构成（供页面适配决定切几条带）
    mix: PageMix,
    /// 最小行号（含）
    top: i32,
    /// 最大行号（不含）
    bottom: i32,
}

/// 一条滚动 blit 压制记录：`(排队前沿, 源区, 目标区)`，均为物理像素矩形 `(x,y,w,h)`。
type ScrollSuppressEntry = (usize, (i32, i32, i32, i32), (i32, i32, i32, i32));

/// 两个物理像素矩形是否相交（贴边相切不算相交）。
fn scroll_rects_intersect(
    a: (i32, i32, i32, i32),
    b: (i32, i32, i32, i32),
) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// 待绘制批：`(图元与屏幕偏移, 顶行, 底行, 页面构成)`。
type PendingDrawBatch = (Vec<(PendingDraw, (i32, i32))>, i32, i32, PageMix);
impl PendingScene {
    fn new() -> Self {
        Self {
            draws: Vec::new(),
            mix: PageMix::default(),
            top: 0,
            bottom: 0,
        }
    }

    /// 入队并扩展行范围；`rows` 是脏区记账算出的物理行区间 `[y, y + h)`。
    fn push(&mut self, draw: PendingDraw, rows: (i32, i32)) {
        if self.draws.is_empty() {
            self.top = rows.0;
            self.bottom = rows.1;
        } else {
            self.top = self.top.min(rows.0);
            self.bottom = self.bottom.max(rows.1);
        }
        self.mix.add_kind(draw.kind());
        self.draws.push((draw, rows));
    }

    /// 取走本批图元、行范围与页面构成，队列恢复空态。
    fn take(&mut self) -> PendingDrawBatch {
        (
            std::mem::take(&mut self.draws),
            self.top,
            self.bottom,
            std::mem::take(&mut self.mix),
        )
    }

    fn clear(&mut self) {
        self.draws.clear();
        self.mix = PageMix::default();
        self.top = 0;
        self.bottom = 0;
    }
}

/// 行带并行的一条工作单元：独立的 vello 编码上下文与持久资源。
///
/// 两者都**不能**跨带共享：`RenderContext` 只编码一份场景，而 `Resources` 独占字形图集与
/// 图像注册表（`render_with` 取 `&mut`），共用会让各带互相踩。故每带一份，且池化跨帧复用——
/// 每帧重建等于把字形图集丢掉重来，那正是文本页最贵的一段。
#[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
struct BandWorker {
    ctx: RenderContext,
    resources: Resources,
}

#[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
impl BandWorker {
    /// 把编码上下文缩到最小，释放按画布尺寸分配的条带缓冲。
    ///
    /// 只缩 `ctx`，`Resources`（字形图集 + 图像注册表）必须原样留着——那是跨帧最贵的沉淀物，
    /// 缩掉等于让文本页每帧重新光栅化每个字形。调用时机也据此而定：只在单元**确定闲置**时缩，
    /// 正在用的单元下一帧多半是同样的带高，缩了反而白付一次重新分配。
    fn shrink(&mut self) {
        if self.ctx.width() > 1 || self.ctx.height() > 1 {
            self.ctx = RenderContext::new(1, 1);
        }
    }
}

/// 基于 vello_cpu 的 CPU 光栅化渲染器。
/// 文本宽度缓存键：`(文本, 字号 bits, 加粗, 斜体, 族名)`。
type TextWidthCacheKey = (String, u32, bool, bool, Option<String>);
/// 解码图像缓存值：原始字节 + 解码后的像素图。
type DecodedImage = (Arc<Vec<u8>>, Arc<Pixmap>);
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
    /// 待编码图元队列：绘制期只登记脏区，编码与光栅化留到提交期（见 `flush_scene`）
    pending: Mutex<PendingScene>,
    /// `(排队前沿, blit 源区, blit 目标区)` —— 前沿 = blit 时刻 `pending.draws.len()`。
    /// 提交期跳过「索引 < 前沿 且与 blit 源/目标区相交」的冗余图元（见 `blit_scroll`），
    /// 防止祖先面板底色重铺盖掉已平移的像素；帧末 flush / 画布重置时清空。
    scroll_blit_suppress: Mutex<Vec<ScrollSuppressEntry>>,
    /// 裁剪栈，存逻辑像素 `(x, y, w, h)`；生效裁剪是各层交集
    clip_stack: RwLock<Vec<(f32, f32, f32, f32)>>,
    /// （`opacity`）：透明度栈。与 [`clip_stack`](Self::clip_stack) 同因——图元一经
    /// `draw_shape` 登记就要带上完整语义（提交期 `flush_scene` 才编码，届时栈已 pop 回），
    /// 故 alpha 在此处烘焙进图元。只需 `&mut self` 压弹，无需 `RwLock`。
    alpha_stack: huiyu_gui_graphics::render::AlphaStack,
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
    text_width_cache: Mutex<HashMap<TextWidthCacheKey, f32>>,
    /// 已排版文本缓存：`(内容, 字号 bits, 字重, 样式, 族名, max_width)` → 字形分组
    ///
    /// 与 `text_width_cache` 的分工：那个只存一行宽度（供布局测量），这里存**整份字形
    /// 分组**，供 `encode_text` 直接复用。本后端没有 tiny-skia 那样的整行文本位图缓存，
    /// 若每帧都重新 shaping，文本密集页面会被排版成本吃满（实测 1080p / 14px 中文行
    /// ≈ 0.1ms/行）；命中后这段只剩遍历字形 + 提交编码。
    text_layout_cache: Mutex<HashMap<TextLayoutKey, Arc<LaidText>>>,
    /// 字体库里实际存在的倾斜样式（缺项时退化为合成斜体）
    slant_styles: Vec<Style>,
    /// 简体优先的族名替身（请求族不在库中时使用）
    family_fallback: Option<String>,
    /// 字体库里真实存在的族名（含小写形式）
    known_families: HashSet<String>,
    /// 自定义字体注册名（全小写）→ 库内真实族名（`font_util::register_font` 登记）。
    /// `family_for` 先查本表换成真实族名。
    font_aliases: HashMap<String, String>,
    /// 解码图像缓存
    image_cache: Mutex<HashMap<ImageCacheKey, DecodedImage>>,
    /// 行带并行的工作单元池（仅整帧重绘的并行帧使用；按需增长，跨帧复用）。
    ///
    /// 池里保留的是 [`BandWorker`] 的 `Resources`——字形图集沉淀在那里，一旦每帧重建，
    /// 文本页就退化成「每帧重新光栅化每个字形」，并行收益立刻被吃掉。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    band_pool: Mutex<Vec<BandWorker>>,
    /// 单测观测点：上一次提交实际切了几条带（0 = 没走并行）。
    #[cfg(all(test, feature = "hy-par-raster", not(target_arch = "wasm32")))]
    last_bands: std::sync::atomic::AtomicUsize,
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

        let mut db = cosmic_text::fontdb::Database::new();
        db.load_system_fonts();
        db.set_monospace_family("Noto Sans Mono");
        db.set_sans_serif_family("Open Sans");
        db.set_serif_family("DejaVu Serif");
        if let Ok(font_data) = load_msyh_font() {
            db.load_font_data(font_data);
            tracing::debug!("vello-cpu: 已加载内嵌中文字体");
        } else {
            tracing::error!("vello-cpu: 加载内嵌中文字体失败，将依赖系统字体");
        }

        // P2-9：加载符号/图标/彩色 emoji 回退字体（库里已有同族则跳过）。
        for (family, data) in load_fallback_font_data() {
            let fam_lower = family.to_ascii_lowercase();
            let already = db
                .faces()
                .flat_map(|face| face.families.iter())
                .any(|(name, _)| name.to_ascii_lowercase() == fam_lower);
            if !already {
                db.load_font_data(data);
            }
        }

        // 自定义字体（`font_util::register_font`）：加载并按注册名建别名映射。
        let mut font_aliases: HashMap<String, String> = HashMap::new();
        let mut registered_path_family: HashMap<String, String> = HashMap::new();
        for (alias, path, data) in load_registered_font_data() {
            if let Some(actual) = registered_path_family.get(&path) {
                font_aliases.insert(alias.to_ascii_lowercase(), actual.clone());
                continue;
            }
            let before: HashSet<fontdb::ID> = db.faces().map(|face| face.id).collect();
            db.load_font_data(data);
            let actual = db
                .faces()
                .find(|face| !before.contains(&face.id))
                .and_then(|face| face.families.first().map(|(name, _)| name.clone()));
            if let Some(actual) = actual {
                tracing::debug!(
                    "vello-cpu: 注册字体 '{}' 已加载（路径 {}，实际族名 '{}'）",
                    alias,
                    path,
                    actual
                );
                registered_path_family.insert(path, actual.clone());
                font_aliases.insert(alias.to_ascii_lowercase(), actual);
            } else { tracing::warn!(
                "vello-cpu: 注册字体 '{}'（路径 {}）未在字体库中产生新字面，已忽略",
                alias,
                path
            ) }
        }
        let font_system = FontSystem::new_with_locale_and_db_and_fallback(
            "zh-CN".to_string(),
            db,
            HuiyuFallback,
        );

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
        if let Some(fallback) = family_fallback.as_deref() { tracing::debug!(
            "vello-cpu: 字体族替身 '{}'（库内族名 {} 条）",
            fallback,
            known_families.len()
        ) } else { tracing::debug!(
            "vello-cpu: 字体库中无已知 CJK 族名，请求族照原样交给 cosmic-text 兜底"
        ) }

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
            alpha_stack: huiyu_gui_graphics::render::AlphaStack::default(),
            pending: Mutex::new(PendingScene::new()),
            scroll_blit_suppress: Mutex::new(Vec::new()),
            saved_background: Mutex::new(None),
            damage: Mutex::new(Vec::new()),
            full_damage: AtomicBool::new(true),
            frame_reusable: false,
            present_rects: Mutex::new(None),
            window_id: 0,
            font_system: Mutex::new(font_system),
            font_data_cache: Mutex::new(HashMap::new()),
            text_width_cache: Mutex::new(HashMap::new()),
            text_layout_cache: Mutex::new(HashMap::new()),
            slant_styles,
            family_fallback,
            known_families,
            font_aliases,
            image_cache: Mutex::new(HashMap::new()),
            #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
            band_pool: Mutex::new(Vec::new()),
            #[cfg(all(test, feature = "hy-par-raster", not(target_arch = "wasm32")))]
            last_bands: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// 把已编码的场景光栅化进持久 pixmap。
    ///
    /// `TargetInit::SrcOver` 是增量渲染的关键：它让光栅化器把 pixmap 现有内容当作背景做
    /// src-over 混合，而不是先整幅清空——本帧没重绘的组件像素因此原样保留。顺带它也保留了
    /// pixmap 的透明度提示（不重算、不覆写），`punch_transparent` 打的洞不会被后续帧抹掉。
    ///
    /// 这里是**唯一**的编码点，也是本后端能做「真增量」的地方。vello 的条带（稀疏条带 +
    /// 4px 高的细光栅化带）恒从场景第 0 行起算，`RasterizerSettings::offset` 又是无符号的
    /// `(u16, u16)`（只能把场景往右下推），所以想跳过脏区**上方**的行，只能反过来把场景
    /// 整体上移：先由队列里各图元的脏区记账求出本批的 `[top, bottom)`，再用 `dy = -top`
    /// 编码、用 `[top, bottom)` 作靶面。脏区落在屏幕中下部时，原本白跑的整屏空转就此消掉。
    ///
    /// 位移是整数设备像素，字形 hinting 与图像采样相位都不受影响，成品像素与整帧重绘一致
    /// （回归用例 `banded_partial_frame_matches_full_composite` 逐像素比对）。
    ///
    /// 整帧重绘（靶面覆盖整幅）时若开了 `hy-par-raster`，改走 [`Self::flush_scene_bands`]
    /// 按水平行带并行；增量帧始终串行——切带的前提是每条带的行切片本身就是最终画面的一段。
    fn flush_scene(&self) {
        // 滚动帧图元压制：本帧若发生过 blit_scroll，blit 之前排队且与 blit 区域相交的
        // 图元是冗余重画（合成结果已由 blit 携带），跳过以免盖掉平移好的像素。
        // 压制表只对紧随其后的这一批图元生效，取出后立即清空（含提前返回路径）。
        let suppress = self.suppress_snapshot();
        self.clear_scroll_suppress();
        // 页面构成只喂给行带并行的页面适配：feature 关掉时它没人消费。
        #[allow(unused_variables)]
        let (draws, top, bottom, mix) = match self.pending.lock() {
            Ok(mut p) => p.take(),
            Err(poisoned) => poisoned.into_inner().take(),
        };
        if draws.is_empty() {
            // 没有待编码图元：清屏/擦除/滚动搬运都是直接写像素的，一次光栅化都不需要。
            return;
        }
        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let SceneState {
            ctx,
            resources,
            pixmap,
        } = &mut *guard;
        if ctx.width() == 0 || ctx.height() == 0 {
            return;
        }

        // 行带并行只在「靶面就是整幅画布」的帧上做：切带的前提是每条带的行切片本身就是
        // 最终画面的一部分。增量帧的靶面只是脏区所在的行段，切开来各带仍要写同一段局部
        // 像素、只是换成多个线程争这块内存，固定成本净增、收益为零。
        #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
        if top <= 0 && bottom >= i32::from(pixmap.height()) {
            if self.flush_scene_bands(&draws, mix, pixmap, suppress.as_deref()) {
                return;
            }
        }

        // 以 pixmap 实际高度为准：场景尺寸在构造时已被 `clamp_scene_size` 收过。
        let (top, bottom) = band_rows(top, bottom, u32::from(pixmap.height()));
        let dy = -f64::from(top);
        let keep = |i: usize, draw: &PendingDraw, rows: (i32, i32)| {
            let bounds = self.pending_draw_bounds(draw);
            let y_span = if bounds.is_none() { Some(rows) } else { None };
            !suppress.as_ref().is_some_and(|t| {
                Self::draw_suppressed(t, i, bounds, y_span)
            })
        };
        self.encode_batch(
            ctx,
            resources,
            draws.iter().enumerate()
                .filter(|(i, (draw, rows))| keep(*i, draw, *rows))
                .map(|(_, (draw, _))| draw),
            dy,
        );
        ctx.flush();
        ctx.render_with(
            band_target(pixmap, top, bottom),
            resources,
            RasterizerSettings {
                target_init: TargetInit::SrcOver,
                ..Default::default()
            },
        );
        // 编码状态清空，供下一帧复用同一份 ctx（内部条带缓冲也随之归还）。
        ctx.reset();
    }

    /// 整帧重绘时把靶面按水平行带切开并行光栅化；返回 `false` = 不值得切，调用方走串行。
    ///
    /// vello 在这里比 tiny-skia 省了两笔固定开销：靶面直接就是画布的行切片（`PixmapMut::new`
    /// 只校验长度、行距恒为 `width * 4`，无需带画布中转），而且每条带只编码与本带相交的
    /// 图元（`PendingScene` 逐条记了脏区行区间），不会把全页路径构建重跑 N 遍。
    ///
    /// 代价是每带必须独占一份 `RenderContext` + `Resources`：字形图集与图像注册表都挂在
    /// `Resources` 上且 `render_with` 取 `&mut`，跨带共享必然打架。故工作单元池化，
    /// 跨帧复用——重建一次就等于把图集丢掉重来。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn flush_scene_bands(
        &self,
        draws: &[(PendingDraw, (i32, i32))],
        mix: PageMix,
        pixmap: &mut Pixmap,
        suppress: Option<&[ScrollSuppressEntry]>,
    ) -> bool {
        if !self.par_raster_requested() {
            return false;
        }
        let pw = pixmap.width();
        let ph = u32::from(pixmap.height());
        if pw == 0 || ph < 2 {
            return false;
        }
        let want = match Self::par_band_override() {
            Some(n) => n,
            None => {
                page_adapt::target_bands(mix, u32::from(pw), ph, page_adapt::full_band_count())
            }
        };
        let Some((bands, band_h)) = page_adapt::band_plan(want, ph) else {
            return false;
        };

        // 从池里取够工作单元（不够就补建）。池只增不减，`Resources` 里的字形图集因此跨帧存活。
        let mut pool = match self.band_pool.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        while pool.len() < bands {
            pool.push(BandWorker {
                ctx: RenderContext::new(pw, band_h.min(ph) as u16),
                resources: Resources::new(),
            });
        }
        let mut workers: Vec<BandWorker> = pool.drain(..bands).collect();
        drop(pool);

        let mut heights: Vec<u32> = Vec::with_capacity(bands);
        let mut left = ph;
        while left > 0 {
            let h = band_h.min(left);
            heights.push(h);
            left -= h;
        }

        // 按带的字节区间把画布切成互不相交的行切片。`mem::take` 让每次切分拿到切片的所有权
        // （而不是临时重借），切出来的 head 才能活满整个 scope。
        let stride = usize::from(pw) * 4;
        let mut spans: Vec<&mut [u8]> = Vec::with_capacity(heights.len());
        let mut rest: &mut [u8] = pixmap.data_as_u8_slice_mut();
        for &h in &heights {
            let (head, tail) = std::mem::take(&mut rest).split_at_mut(h as usize * stride);
            spans.push(head);
            rest = tail;
        }

        let margin = DIRTY_BAND_MARGIN as i32;
        std::thread::scope(|s| {
            let mut band_top = 0i32;
            for ((worker, chunk), &h) in workers.iter_mut().zip(spans).zip(&heights) {
                let lo = band_top;
                let hi = lo + h as i32;
                band_top = hi;
                let BandWorker { ctx, resources } = worker;
                // 带外图元即便编码也会被 vello 按靶面高度裁掉，白跑一遍路径构建；
                // 上下各放宽一个余量，与脏区记账的取整误差对齐。
                // 同时按滚动帧压制表跳过 blit 前排队且与 blit 区域相交的冗余图元。
                let keep = move |i: usize, draw: &PendingDraw, rows: (i32, i32)| {
                    let bounds = self.pending_draw_bounds(draw);
                    let y_span = if bounds.is_none() { Some(rows) } else { None };
                    rows.1 + margin > lo && rows.0 - margin < hi
                        && !suppress.is_some_and(|t| {
                            Self::draw_suppressed(t, i, bounds, y_span)
                        })
                };
                let dy = -f64::from(lo);
                s.spawn(move || {
                    ctx.reset_and_resize(pw, h as u16);
                    self.encode_batch(
                        ctx,
                        resources,
                        draws.iter().enumerate()
                            .filter(|(i, (draw, rows))| keep(*i, draw, *rows))
                            .map(|(_, (draw, _))| draw),
                        dy,
                    );
                    ctx.flush();
                    ctx.render_with(
                        PixmapMut::new(pw, h as u16, chunk)
                            .expect("行带靶面长度必须等于 width * band * 4"),
                        resources,
                        RasterizerSettings {
                            target_init: TargetInit::SrcOver,
                            ..Default::default()
                        },
                    );
                    ctx.reset();
                });
            }
        });

        // 工作单元还池，图集与注册表随之留到下一帧。还池前池里剩下的就是本帧没用到的闲置
        // 单元（池容量 = 历史最大带数），把它们缩到最小——否则 4K 窗口缩回小窗后，多出来的
        // 那几条带仍按大画布尺寸常驻条带缓冲。本帧用过的不缩：下一帧多半还是同样的带高。
        if let Ok(mut pool) = self.band_pool.lock() {
            let idle = pool.len();
            pool.append(&mut workers);
            for worker in pool.iter_mut().take(idle) {
                worker.shrink();
            }
        }
        #[cfg(test)]
        self.last_bands.store(bands, Ordering::Relaxed);
        true
    }

    /// 把池内工作单元全部缩到最小尺寸。
    ///
    /// 只在画布尺寸真的变了时调用：旧尺寸的条带缓冲对新画布没有用处，留着就是「4K 窗口缩回
    /// 小窗后仍按 4K 占内存」。此时池里剩下的必然都是闲置单元——并行绘制要做的事是把要用的
    /// 单元 `drain` 出池，池内留着的不会被任何线程持有，故这里无需与 `flush_scene_bands` 抢锁。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn shrink_band_pool(&self) {
        let mut pool = match self.band_pool.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        for worker in pool.iter_mut() {
            worker.shrink();
        }
    }

    /// 运行时是否允许走行带并行（与编译期 feature 分离，便于 `HYGUI_PAR_RASTER=0` 一键回退做 A/B）。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn par_raster_requested(&self) -> bool {
        #[cfg(test)]
        {
            match PAR_RASTER_TEST_OVERRIDE.load(Ordering::Relaxed) {
                1 => return true,
                2 => return false,
                _ => {}
            }
        }
        static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *WANTED.get_or_init(|| {
            huiyu_gui_common::knob::env_flag("HYGUI_PAR_RASTER").unwrap_or(true)
        })
    }

    /// 带数覆盖：`HYGUI_PAR_RASTER_BANDS=<n>`（`1` 表示不切带）。
    ///
    /// 与 tiny-skia 后端共用同一对旋钮：`available_parallelism()` 给的是逻辑核数，2 物理核 /
    /// 4 逻辑核的机器按逻辑核切会超订，最优带数没有普适解，故留运行期旋钮供实测标定。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn par_band_override() -> Option<usize> {
        static OVERRIDE: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
        *OVERRIDE.get_or_init(|| {
            huiyu_gui_common::knob::env_parsed::<usize>("HYGUI_PAR_RASTER_BANDS")
        })
    }

    /// 把队列里的图元按整体位移 `dy` 编码进 vello 上下文（`dy` 为 `-top`，设备像素）。
    ///
    /// 取 `&PendingDraw` 迭代器而不是按值消费整批：行带并行时同一批图元要被多条带各自筛选
    /// 后编码，共用一份只读队列既省掉克隆，也保证各带的 z 序与串行完全一致。
    fn encode_batch<'a>(
        &self,
        ctx: &mut RenderContext,
        resources: &mut Resources,
        draws: impl IntoIterator<Item = &'a PendingDraw>,
        dy: f64,
    ) {
        for draw in draws {
            match draw {
                PendingDraw::Path {
                    path,
                    bounds,
                    attr,
                    even_odd,
                } => self.encode_path(ctx, path, *bounds, attr, *even_odd, dy),
                PendingDraw::Text {
                    text,
                    laid,
                    fonts,
                    color,
                    clip,
                } => self.encode_text(ctx, resources, text, laid, fonts, *color, *clip, dy),
                PendingDraw::Image { img, pixmap } => {
                    self.encode_image(ctx, img, pixmap, dy);
                }
            }
        }
    }

    /// 丢弃待编码图元（`FrameDamage::Skip` 帧用）：那些图元本帧不会落盘。
    fn discard_scene(&self) {
        self.clear_pending();
        let mut guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.ctx.reset();
    }

    /// 清空待编码队列（画面被整体重建/清屏时，队列里的图元已不该落盘）。
    fn clear_pending(&self) {
        match self.pending.lock() {
            Ok(mut p) => p.clear(),
            Err(poisoned) => poisoned.into_inner().clear(),
        }
        self.clear_scroll_suppress();
    }

    /// 取滚动帧压制表快照；空表返回 `None`（非滚动帧热路径零开销）。
    fn suppress_snapshot(&self) -> Option<Vec<ScrollSuppressEntry>> {
        let guard = self.scroll_blit_suppress.lock().ok()?;
        if guard.is_empty() {
            None
        } else {
            Some(guard.clone())
        }
    }

    fn clear_scroll_suppress(&self) {
        if let Ok(mut t) = self.scroll_blit_suppress.lock() {
            t.clear();
        }
    }

    /// 计算一条待编码指令的物理像素包围盒（用于滚动帧压制判定）。
    ///
    /// 与 `queue_path`/`queue_image` 的脏区口径同源（含描边外扩与 1px AA 余量）；
    /// `PendingDraw::Text` 恒返回 `None`，改由排队时的精确物理行区间 `rows` 判定纵向相交
    /// （与 tiny-skia `shape_device_bounds` 对文本的处理一致，保证文本与背景对称压制）。
    fn pending_draw_bounds(&self, draw: &PendingDraw) -> Option<(i32, i32, i32, i32)> {
        match draw {
            PendingDraw::Path { path, attr, .. } => {
                let bounds = path.bounding_box();
                let (bx, by, bw, bh) = match attr.transform {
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
                let pad = attr
                    .stroke_attr
                    .as_ref()
                    .map(|s| s.line_width as f32)
                    .unwrap_or(0.0)
                    * attr.transform.map(|u| u.max_scale()).unwrap_or(1.0)
                    + 1.0;
                let clip = attr
                    .clip_mask
                    .as_ref()
                    .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
                self.damage_rect_logical(bx - pad, by - pad, bw + pad * 2.0, bh + pad * 2.0, clip)
            }
            PendingDraw::Text { .. } => None,
            PendingDraw::Image { img, .. } => {
                let clip = img
                    .clip
                    .as_ref()
                    .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
                self.damage_rect_logical(img.dst_x, img.dst_y, img.dst_w, img.dst_h, clip)
            }
        }
    }

    /// 该序号的图元是否应被本帧滚动 blit 压制：序号在 blit 排队前沿之前，
    /// 有二维包围盒时按矩形相交判定；文本图元（`bounds = None`）改用精确物理行区间
    /// `y_span` 判定纵向相交（水平方向保守放行，不可判定时保守放行），与 tiny-skia 同口径。
    fn draw_suppressed(
        table: &[ScrollSuppressEntry],
        index: usize,
        bounds: Option<(i32, i32, i32, i32)>,
        y_span: Option<(i32, i32)>,
    ) -> bool {
        if let Some(b) = bounds {
            return table.iter().any(|&(frontier, src, dst)| {
                index < frontier && (scroll_rects_intersect(b, src) || scroll_rects_intersect(b, dst))
            });
        }
        let Some((lo, hi)) = y_span else { return false };
        if lo == i32::MIN && hi == i32::MAX {
            return false;
        }
        let span_hits = |(_, ry, _, rh): (i32, i32, i32, i32)| lo < ry.saturating_add(rh) && ry < hi;
        table.iter().any(|&(frontier, src, dst)| {
            index < frontier && (span_hits(src) || span_hits(dst))
        })
    }

    /// 当前 pixmap 的物理像素尺寸。
    fn pixmap_size(&self) -> (u32, u32) {
        let guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        (guard.pixmap.width() as u32, guard.pixmap.height() as u32)
    }

    /// DPI 缩放矩阵：逻辑坐标 → 物理坐标；`dy` 是本批图元的整体纵向位移（设备像素）。
    ///
    /// 一切图元（含裁剪矩形、字形、图像目标矩形）都靠这一个矩阵落到设备空间，故增量提交
    /// 只需在这里加一个平移，无需逐个图元改坐标。
    fn scale_affine(&self, dy: f64) -> KurboAffine {
        let sf = self.scale_factor as f64;
        KurboAffine::new([sf, 0.0, 0.0, sf, 0.0, dy])
    }

    /// 图元的实际绘制变换：`scale(sf) · U`（用户变换在右、先作用），再叠加整体位移。
    fn device_affine(
        &self,
        user: Option<&huiyu_gui_graphics::transform::Affine>,
        dy: f64,
    ) -> KurboAffine {
        match user {
            Some(u) => {
                let sf = self.scale_factor as f64;
                KurboAffine::new([
                    u.a as f64 * sf,
                    u.b as f64 * sf,
                    u.c as f64 * sf,
                    u.d as f64 * sf,
                    u.e as f64 * sf,
                    u.f as f64 * sf + dy,
                ])
            }
            None => self.scale_affine(dy),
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

    /// 把一个物理像素矩形钳到画布内并丢弃空矩形。
    fn clamp_damage(&self, x: i32, y: i32, w: i32, h: i32) -> Option<(i32, i32, i32, i32)> {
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
            return None;
        }
        Some((x, y, w, h))
    }

    /// 登记一个已钳位的脏矩形：与已有矩形相交/相邻/被包含时先合并，达上限时
    /// 并入面积增量最小的一项，避免碎矩形堆积或退化整帧。
    fn register_damage(&self, rect: (i32, i32, i32, i32)) {
        let mut d = match self.damage.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        push_damage_rect(&mut d, rect);
    }

    /// 登记一个物理像素脏区（自动 clamp 到画布范围，丢弃空矩形）。
    fn add_damage(&self, x: i32, y: i32, w: i32, h: i32) {
        if let Some(rect) = self.clamp_damage(x, y, w, h) {
            self.register_damage(rect);
        }
    }

    /// 把逻辑像素矩形（可选与裁剪矩形求交）换算为物理脏矩形，不登记。
    ///
    /// 口径与 tiny-skia 完全相同：向外取整（起点 floor、终点 ceil）并四边各留 1px 余量，
    /// 容纳抗锯齿与描边外扩——脏区宁可略大，绝不能漏。
    fn damage_rect_logical(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        clip: Option<(f32, f32, f32, f32)>,
    ) -> Option<(i32, i32, i32, i32)> {
        let sf = self.scale_factor;
        let (mut x1, mut y1, mut x2, mut y2) = (x, y, x + w, y + h);
        if let Some((cx, cy, cw, ch)) = clip {
            x1 = x1.max(cx);
            y1 = y1.max(cy);
            x2 = x2.min(cx + cw);
            y2 = y2.min(cy + ch);
        }
        if !(x1.is_finite() && y1.is_finite() && x2.is_finite() && y2.is_finite())
            || x2 <= x1
            || y2 <= y1
        {
            return None;
        }
        let px = (x1.floor() * sf).floor() as i32 - 1;
        let py = (y1.floor() * sf).floor() as i32 - 1;
        let px2 = (x2.ceil() * sf).ceil() as i32;
        let py2 = (y2.ceil() * sf).ceil() as i32;
        self.clamp_damage(px, py, px2 - px + 1, py2 - py + 1)
    }

    /// 逻辑矩形的脏区**行范围** `[y, y + h)`，顺带登记脏区（图元入队时用）。
    ///
    /// 返回行范围而不是整矩形，是因为提交期只关心靶面该截成哪几行（见 `flush_scene`）。
    fn damage_rows(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        clip: Option<(f32, f32, f32, f32)>,
    ) -> Option<(i32, i32)> {
        let rect = self.damage_rect_logical(x, y, w, h, clip)?;
        self.register_damage(rect);
        Some((rect.1, rect.1 + rect.3))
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
        let total_area: i64 = rects
            .iter()
            .map(|&(_, _, w, h)| (w as i64) * (h as i64))
            .sum();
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

    /// 按 z 序登记单个图元：拆包 → 登记脏区 → 入队（编码推迟到提交期）。
    ///
    /// 按值接收 `Shape` 是为了把 `DrawAttr` 直接**移动**进队列，逐帧零克隆。
    fn draw_one(&self, shape: Shape) {
        match shape {
            Shape::Rectangle(ShapeAttr(a, attr)) => {
                if a.width <= 0 || a.height <= 0 {
                    return;
                }
                // 与 tiny-skia 同口径：描边矩形路径内缩半线宽，外缘对齐原矩形边界（advice #64）。
                let stroke_width = attr
                    .stroke_attr
                    .as_ref()
                    .map(|s| s.line_width as f32)
                    .unwrap_or(0.0);
                self.queue_path(path::stroked_rectangle_path(&a, stroke_width), attr, false);
            }
            Shape::Circle(ShapeAttr(a, attr)) => {
                self.queue_path(path::circle_path(&a), attr, false)
            }
            Shape::Ellipse(ShapeAttr(a, attr)) => {
                self.queue_path(path::ellipse_path(&a), attr, false)
            }
            Shape::EllipseA(ShapeAttr(a, attr)) => {
                self.queue_path(path::ellipse_a_path(&a), attr, false)
            }
            Shape::Triangle(ShapeAttr(a, attr)) => {
                self.queue_path(path::triangle_path(&a), attr, false)
            }
            Shape::Sector(ShapeAttr(a, attr)) => {
                self.queue_path(path::sector_path(&a), attr, false)
            }
            Shape::Line(ShapeAttr(a, attr)) => self.queue_path(path::line_path(&a), attr, false),
            Shape::Arc(ShapeAttr(a, attr)) => self.queue_path(path::arc_path(&a), attr, false),
            Shape::Polygon(ShapeAttr(a, attr)) => {
                if let Some(p) = path::polygon_path(&a) {
                    self.queue_path(p, attr, a.even_odd);
                }
            }
            Shape::Polyline(ShapeAttr(a, attr)) => {
                if let Some(p) = path::polyline_path(&a) {
                    self.queue_path(p, attr, a.even_odd);
                }
            }
            Shape::Text(ShapeAttr(text, attr)) => self.queue_text(text, attr),
            Shape::Image(img) => self.queue_image(img),
        }
    }

    /// 登记一条路径的脏区并入队（不编码）。
    fn queue_path(&self, path: BezPath, attr: DrawAttr, even_odd: bool) {
        // kurbo 的 `bounding_box` 返回的是 `Rect`（空路径为零矩形），故「是否有图元」另判。
        if path.elements().is_empty() {
            return;
        }
        let bounds = path.bounding_box();
        let clip = attr
            .clip_mask
            .as_ref()
            .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
        if let Some((_, _, cw, ch)) = clip
            && (cw <= 0.0 || ch <= 0.0) {
                return;
            }

        // 脏区：包围盒（含用户变换后取轴对齐外接盒）+ 描边宽度外扩 + 1px AA 余量，再与裁剪求交。
        let (bx, by, bw, bh) = match attr.transform {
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
        let pad = attr
            .stroke_attr
            .as_ref()
            .map(|s| s.line_width as f32)
            .unwrap_or(0.0)
            * attr.transform.map(|u| u.max_scale()).unwrap_or(1.0)
            + 1.0;
        let Some(rows) = self.damage_rows(bx - pad, by - pad, bw + pad * 2.0, bh + pad * 2.0, clip)
        else {
            return;
        };
        self.push_pending(
            PendingDraw::Path {
                path,
                bounds,
                attr,
                even_odd,
            },
            rows,
        );
    }

    /// 入队一条绘制指令并扩展本批的行范围。
    fn push_pending(&self, draw: PendingDraw, rows: (i32, i32)) {
        match self.pending.lock() {
            Ok(mut p) => p.push(draw, rows),
            Err(poisoned) => poisoned.into_inner().push(draw, rows),
        }
    }

    /// 编码（填充 + 描边）一条逻辑坐标路径。
    ///
    /// 顺序与 tiny-skia 一致：先填后描；两者共用同一份裁剪与变换。
    fn encode_path(
        &self,
        ctx: &mut RenderContext,
        path: &BezPath,
        bounds: KurboRect,
        draw_attr: &DrawAttr,
        even_odd: bool,
        dy: f64,
    ) {
        let clip = draw_attr
            .clip_mask
            .as_ref()
            .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
        let device = self.device_affine(draw_attr.transform.as_ref(), dy);
        let scale = self.scale_affine(dy);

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

        if let Some(fill_attr) = &draw_attr.fill_attr
            && let Some(paint) = paint::paint_for(&fill_attr.color_style, bounds) {
                ctx.reset_paint_transform();
                ctx.set_fill_rule(if even_odd {
                    Fill::EvenOdd
                } else {
                    Fill::NonZero
                });
                ctx.set_paint(paint);
                ctx.fill_path(path);
            }
        if let Some(stroke_attr) = &draw_attr.stroke_attr
            && stroke_attr.line_width > 0
                && let Some(paint) = paint::paint_for(&stroke_attr.color_style, bounds) {
                    ctx.reset_paint_transform();
                    ctx.set_paint(paint);
                    // 线宽在**局部（逻辑）空间**：由变换统一放大，与 tiny-skia 传 width +
                    // transform 的口径一致。默认接头/端点（Miter / Butt / limit 4）也相同。
                    ctx.set_stroke(KurboStroke::new(stroke_attr.line_width as f64));
                    ctx.stroke_path(path);
                }

        if clipped {
            ctx.pop_clip();
        }
        ctx.reset_transform();
        ctx.reset_paint_transform();
    }

    /// 登记一张图像的脏区并入队（解码在此完成，编码推迟到提交期）。
    fn queue_image(&self, img: ImageData) {
        if img.dst_w <= 0.0 || img.dst_h <= 0.0 || img.width == 0 || img.height == 0 {
            return;
        }
        let Some(pixmap) = self.image_pixmap(&img) else {
            return;
        };
        let clip = img
            .clip
            .as_ref()
            .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
        if let Some((_, _, cw, ch)) = clip
            && (cw <= 0.0 || ch <= 0.0) {
                return;
            }
        let Some(rows) = self.damage_rows(img.dst_x, img.dst_y, img.dst_w, img.dst_h, clip) else {
            return;
        };
        self.push_pending(PendingDraw::Image { img, pixmap }, rows);
    }

    /// 编码一张图像：把像素图映射到逻辑目标矩形。
    ///
    /// 图像的画笔空间是**单位正方形**，故用 `paint_transform` 把「逻辑目标矩形 → [0,1]²」
    /// 的映射交给画笔，几何仍是目标矩形本身。这与 tiny-skia 的
    /// `fill_rect(dst, &paint, scale_transform(), None)` 等价，但少了一次纹理解码拷贝——
    /// 像素图按源 `Arc` 地址缓存，同一张图跨帧只转换一次。
    fn encode_image(
        &self,
        ctx: &mut RenderContext,
        img: &ImageData,
        pixmap: &Arc<Pixmap>,
        dy: f64,
    ) {
        let clip = img
            .clip
            .as_ref()
            .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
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
            image: ImageSource::Pixmap(Arc::clone(pixmap)),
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

        let scale = self.scale_affine(dy);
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
            // （`opacity`）：系数入键——同一张图在 opacity=128 与 opacity=255 下
            // 是两张不同的预乘位图，共用缓存会互相污染（255 时恒为原图，与改造前同一路径）。
            img.alpha,
        );
        if let Ok(cache) = self.image_cache.lock()
            && let Some((_, pixmap)) = cache.get(&key) {
                return Some(Arc::clone(pixmap));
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
        let mut pixmap = Pixmap::from_parts((*img.data).clone(), w, h, metadata);
        if img.alpha != 255 {
            // `from_parts` 出的像素已是**预乘**格式 ⇒ 四通道整体乘 k 恰等于「对该图施加
            // 不透明度 k」，与 tiny-skia 用 Pattern opacity 的结果同一数学口径。
            let k = img.alpha as f32 / 255.0;
            for px in pixmap.data_as_u8_slice_mut().as_chunks_mut::<4>().0 {
                for ch in px.iter_mut() {
                    *ch = (*ch as f32 * k + 0.5) as u8;
                }
            }
        }
        let pixmap = Arc::new(pixmap);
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
    (width.max(1).min(max) as u16, height.max(1).min(max) as u16)
}

/// 由本批图元的行覆盖范围 `[top, bottom)` 算出可提交的靶面行区间（含安全余量，钳到画布）。
///
/// 上下各放 [`DIRTY_BAND_MARGIN`] 行余量兜住取整/AA 误差；再钳到 `[0, ph]`。返回值恒满足
/// `top < bottom`，故靶面至少有一行高（vello 对零高靶面不做任何事）。
fn band_rows(top: i32, bottom: i32, ph: u32) -> (u16, u16) {
    let last = ph.max(1) as i32 - 1;
    let margin = DIRTY_BAND_MARGIN as i32;
    let top = (top - margin).clamp(0, last);
    let bottom = (bottom + margin).clamp(top + 1, last + 1);
    (top as u16, bottom as u16)
}

/// 构造行区间 `[top, bottom)` 的靶面视图。
///
/// 整幅提交时直接用 pixmap 本体；否则按「行距 = `width * 4`」精确切出这段像素——
/// `PixmapMut::new` 只要求长度等于 `width * height * 4`，行距恒等于宽度，因此任意行区间
/// 都能作为独立靶面（不必从第 0 行开始）。
fn band_target(pixmap: &mut Pixmap, top: u16, bottom: u16) -> PixmapMut<'_> {
    let (pw, ph) = (pixmap.width(), pixmap.height());
    if top == 0 && bottom >= ph {
        return pixmap.as_mut();
    }
    let stride = usize::from(pw) * 4;
    let start = usize::from(top) * stride;
    let len = usize::from(bottom - top) * stride;
    let buf = &mut pixmap.data_as_u8_slice_mut()[start..start + len];
    // 长度按 `pw * (bottom - top) * 4` 精确截取，`PixmapMut::new` 的前置条件必然成立。
    PixmapMut::new(pw, bottom - top, buf).expect("行带视图长度必须等于 width * band * 4")
}

/// 把预乘 RGBA8 重排成 softbuffer 的 `0x00RRGGBB`（丢 alpha、把 R 抬到最高字节）。
///
/// 整幅提交与逐矩形提交共用同一段转换，避免两处各写一遍、日后改颜色口径时漏掉一边。
/// 性能上这条循环已贴着内存带宽跑（1080p 整幅 ≈1.9ms，与裸 memcpy 同量级），
/// 调写法（`zip` / `enumerate` / 手工展开）实测无差别，真正的加速只能靠并行或跳过整幅。
fn swizzle_rgba_to_bgrx(src: &[u8], dst: &mut [u32]) {
    debug_assert_eq!(src.len(), dst.len() * 4, "源字节数必须是目标像素数的 4 倍");
    for (i, px) in src.as_chunks::<4>().0.iter().enumerate() {
        dst[i] = ((px[0] as u32) << 16) | ((px[1] as u32) << 8) | px[2] as u32;
    }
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
    /// **逗号回退链**：先经 [`family_chain`] 将 `"A, B, sans-serif"` 切成候选序列，沿链
    /// 取第一个库里实际存在的族；请求族不在库里时（Android 没有 `Microsoft YaHei`、Web 只内嵌
    /// 了 msyh）直接用 `Family::Name(请求名)` 会让 cosmic-text 走 fallback：按库内 face 顺序取第一个
    /// 覆盖该脚本的字面——Android 的 NotoSansCJK 合集首个 face 是 JP，汉字会画成日文字形。
    /// 缺失字形的逐 codepoint 回退（emoji / 图标字体按 run 切段）由 cosmic-text `FontFallbackIter`
    /// 自动完成，本函数只产出首选族、不用 `Family::Owned`。
    fn family_for<'a>(&'a self, requested: &'a str) -> Family<'a> {
        for fam in family_chain(requested) {
            // 自定义字体注册名先换成库内真实族名（用户显式别名优先于同名系统族）。
            if let Some(actual) = self.font_aliases.get(&fam.to_ascii_lowercase()) {
                return Family::Name(actual.as_str());
            }
            if self.known_families.contains(fam) || self.known_families.contains(&fam.to_ascii_lowercase()) {
                return Family::Name(fam);
            }
        }
        match self.family_fallback.as_deref() {
            Some(fallback) => Family::Name(fallback),
            None => Family::Name(family_chain(requested).into_iter().next().unwrap_or(requested)),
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
        if let Ok(cache) = self.text_width_cache.lock()
            && let Some(&w) = cache.get(&cache_key) {
                return w;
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

    /// 取（或构造）某段文本的排版结果（带缓存）。
    ///
    /// 命中路径只做一次 HashMap 查找 + `Arc` 克隆；未命中才走 cosmic-text 的 shaping。
    /// 缓存键不含 DPI：布局在**逻辑空间**完成，缩放由 `set_transform` 施加，故改 DPI 不会
    /// 让字形坐标失效（判据见 [`layout_text`](Self::layout_text) 的说明）。
    fn laid_text_cached(&self, text: &Text) -> Arc<LaidText> {
        let key: TextLayoutKey = (
            text.content.clone(),
            text.font.size.to_bits(),
            text.font.weight as u8,
            text.font.style as u8,
            Some(text.font.family.clone()),
            text.max_width,
        );
        if let Ok(cache) = self.text_layout_cache.lock()
            && let Some(hit) = cache.get(&key) {
                return Arc::clone(hit);
            }
        let laid = Arc::new(self.layout_text(text));
        if let Ok(mut cache) = self.text_layout_cache.lock() {
            if cache.len() >= TEXT_LAYOUT_CACHE_CAP {
                cache.clear();
            }
            cache.insert(key, Arc::clone(&laid));
        }
        laid
    }

    /// 取（或构造）某个字面的 vello `FontData`。
    ///
    /// vello/glifo 只认 peniko 的 `FontData`，而 cosmic-text 的内部依赖用的是另一份 peniko
    /// （0.3），两者类型不通，只能按字节重建。字面字节在 `Database` 里是借用视图，故这里做
    /// 一次拷贝并按 `fontdb::ID` 缓存——同一字面只拷一次。
    fn font_data_for(&self, id: fontdb::ID) -> Option<peniko::FontData> {
        if let Ok(cache) = self.font_data_cache.lock()
            && let Some(hit) = cache.get(&id) {
                return hit.clone();
            }
        let data = {
            let font_system = match self.font_system.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            font_system.db().with_face_data(id, |bytes, index| {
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
    ///
    /// **产出的字形坐标是相对文本原点的**（不含 `Text::x/y`）：平移量在绘制时再叠加，
    /// 这样同一段文本在滚动/动画中换位置仍能命中 [`laid_text_cached`](Self::laid_text_cached)。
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
                for glyph in run.glyphs {
                    let item = Glyph {
                        id: glyph.glyph_id as u32,
                        x: glyph.x + glyph.font_size * glyph.x_offset,
                        y: run.line_y + glyph.y - glyph.font_size * glyph.y_offset,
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

    /// 登记一段文本的脏区并入队（排版与字面取数在此完成，编码推迟到提交期）。
    ///
    /// 两段式是为了不嵌套两把锁：排版独占 `font_system`，提交独占 `scene`。所有会抢字体锁
    /// 的活都在绘制期做完，提交阶段只碰 `scene` 一把锁。
    fn queue_text(&self, text: Text, draw_attr: DrawAttr) {
        if text.content.is_empty() {
            return;
        }
        let color = Self::text_color_of(&draw_attr);
        let clip = draw_attr
            .clip_mask
            .as_ref()
            .map(|r| (r.get_x(), r.get_y(), r.get_width(), r.get_height()));
        if let Some((_, _, cw, ch)) = clip
            && (cw <= 0.0 || ch <= 0.0) {
                return;
            }

        let laid = self.laid_text_cached(&text);
        let Some(rows) =
            self.damage_rows(text.x as f32, text.y as f32, laid.width, laid.height, clip)
        else {
            return;
        };
        if laid.groups.is_empty() {
            return;
        }
        // 字面字节按 `fontdb::ID` 缓存，这里提前解析好，避免提交期再抢 `font_data_cache`。
        let fonts: Vec<Option<peniko::FontData>> = laid
            .groups
            .iter()
            .map(|(font_id, ..)| self.font_data_for(*font_id))
            .collect();
        self.push_pending(
            PendingDraw::Text {
                text,
                laid,
                fonts,
                color,
                clip,
            },
            rows,
        );
    }

    /// 编码一段文本：逐组（同一字面 + 同一字号）提交字形。
    ///
    /// 字形坐标是相对文本原点的，这里补上文本原点；整体纵向位移由 `scale_affine(dy)`
    /// 带入——位移是整数设备像素，故字形 hinting 的像素相位不变。
    ///
    /// **字形位图缓存（atlas）**：`atlas_cache(true)` 让 glifo 优先按
    /// `(字面 id, 字形 id, 字号, 是否 hint, 亚像素相位)` 查跨帧持久的位图图集，命中即用
    /// 「图像 + alpha 上色」贴图，未命中才走轮廓光栅化并把结果登记进图集。这正是本后端
    /// 缺失的「字形位图复用」能力——vello_cpu 0.3 已内置（`Resources::glyph_resources`），
    /// 只是默认关闭，且它挂在 `Resources` 上而非文本排版结果上，因而同一字形在不同文本串、
    /// 不同位置之间也能共享。
    ///
    /// 安全性由 glifo 内部的 `supports_atlas_caching` 兜底，本后端无需自行判定：
    /// - 变换含斜切（合成斜体的 14° skew）或非单位缩放时，拒绝复用并原地回退轮廓光栅，
    ///   故斜体字形不会被画成直体、任意用户变换也不会被贴错尺寸；
    /// - 只有纯色填充才走位图分支（上色靠 image tint），渐变文本自动落到轮廓路径。
    ///
    /// 位图是在**物理像素**上光栅化的：`hint(true)` 下 glifo 把 `set_transform` 里的 DPI
    /// 缩放吸收进 `font_size`（`AbsorbScaleHinted`），缓存键因此含物理字号，贴图时变换
    /// 退化为整数平移——与本后端「逻辑排版 + 编码期整体平移」的坐标口径天然一致。
    #[allow(clippy::too_many_arguments)]
    fn encode_text(
        &self,
        ctx: &mut RenderContext,
        resources: &mut Resources,
        text: &Text,
        laid: &LaidText,
        fonts: &[Option<peniko::FontData>],
        color: Color,
        clip: Option<(f32, f32, f32, f32)>,
        dy: f64,
    ) {
        let paint = paint::to_vello_color(&color);
        let scale = self.scale_affine(dy);
        let skew = KurboAffine::new([1.0, 0.0, FAKE_ITALIC_SKEW, 1.0, 0.0, 0.0]);
        // 缓存里的字形坐标是相对文本原点的，这里一次性补上原点。
        let (ox, oy) = (text.x as f32, text.y as f32);

        for ((font_id, font_size, glyphs), font) in laid.groups.iter().zip(fonts.iter()) {
            let Some(font) = font else {
                tracing::warn!("vello-cpu: 字面 {:?} 取不到字节数据，跳过该组字形", font_id);
                continue;
            };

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
                let mut builder = ctx.glyph_run(resources, font);
                builder = builder
                    .font_size(*font_size)
                    .hint(true)
                    // 位图图集：命中即贴图，不可缓存时由 glifo 自行回退轮廓光栅。
                    .atlas_cache(true);
                if laid.fake_italic {
                    builder = builder.glyph_transform(skew);
                }
                // 逐字形加原点偏移、不落中间 Vec：缓存命中时这条路径是纯遍历，无分配。
                let placed = glyphs.iter().map(|g| Glyph {
                    id: g.id,
                    x: g.x + ox,
                    y: g.y + oy,
                });
                if let Err(err) = builder.fill_glyphs(placed) {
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
        for px in guard.pixmap.data_as_u8_slice_mut().as_chunks_mut::<4>().0 {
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
        for px in row.as_chunks_mut::<4>().0 {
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
    /// 登记单个图元：先把裁剪栈交集烘焙进图元自身的 `clip_mask`，再按类型分派。
    ///
    /// 与 tiny-skia 的唯一差别是**不做图层缓冲**：vello 的图元一经编码就带上了当时的
    /// 变换与裁剪，z 序即编码顺序，因此无需（也无法）在提交阶段改主意。裁剪烘焙之后
    /// `Shape` 自带完整语义，故可以整体搬进待编码队列等提交期再编码。
    fn draw_shape(&mut self, mut shape: Shape) {
        if let Some((cx, cy, cw, ch)) = self.clip_intersection() {
            if cw <= 0.0 || ch <= 0.0 {
                return;
            }
            shape = shape.with_clip(Rect::new(cx, cy, cw, ch));
        }
        // （`opacity`）：与 clip 同一处烘焙（提交期才编码，届时栈已 pop 回）。
        // 折算只改色标 alpha，故 `paint_for` / 文本取色 / 图像缓存三处均自然生效。
        let alpha = self.alpha_stack.top();
        if alpha != 255 {
            shape = shape.with_alpha(alpha);
        }
        self.draw_one(shape);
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
        // 旧队列里的图元属于上一种尺寸，不能再落盘。
        self.clear_pending();
        // 旧尺寸的浮层背景快照与画布步幅不再兼容，一并丢弃（对齐 tiny-skia resize）。
        self.clear_saved_background();
        // 画面已重建：上一帧像素不可复用，本帧必须整幅提交。
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
        // 文本排版虽在逻辑空间进行，但字宽缓存不随尺寸失效；这里只丢弃与画布无关的
        // 度量缓存会让断词边界漂移，故保守清空（与 tiny-skia 同策略）。
        if let Ok(mut cache) = self.text_width_cache.lock() {
            cache.clear();
        }
        // 行带工作单元里存的是上一种尺寸的条带缓冲，已无用。
        #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
        self.shrink_band_pool();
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
            for px in next.data_as_u8_slice_mut().as_chunks_mut::<4>().0 {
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
        self.clear_pending();
        // 与 resize 同因：旧尺寸浮层背景快照不可再回贴。
        self.clear_saved_background();
        // 像素虽仍有效（旧内容 + 底色），但缓冲已重建，保守标记不可复用，待本帧提交后恢复。
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
        // 把窗口从小拖大也走这条路径：旧尺寸的条带缓冲同样作废，一并缩掉。
        #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
        self.shrink_band_pool();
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
    /// 条带连同画笔/变换/裁剪状态一起归零，故随后提交的是一张干净画布。待编码队列也要一并
    /// 清空：清屏意味着「此前登记的图元不再需要」，留着会让本该消失的组件在提交时又画回来。
    fn clear(&mut self) {
        self.clear_pending();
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
    /// 先提交待编码图元再写像素：vello 是编码→提交两段式，像素写入无法「垫在」未提交的图元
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
    /// 不先提交待编码图元：这些图元带的是**绝对坐标**，提交前平移不会影响它们，最终落在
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

        // 与 tiny-skia 同口径：记录 blit 时刻的排队前沿，帧末提交期跳过「前沿之前且
        // 与 blit 源/目标区相交」的冗余图元（典型是脏祖先面板底色整块重铺），否则会把
        // 刚平移好的像素盖成白屏；前沿之后的条带补绘/装饰/滚动条不受影响。
        let queued = match self.pending.lock() {
            Ok(p) => p.draws.len(),
            Err(poisoned) => poisoned.into_inner().draws.len(),
        };
        if let Ok(mut t) = self.scroll_blit_suppress.lock() {
            t.push((queued, (px, py, pw, ph), (px + pdx, py + pdy, pw, ph)));
        }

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

    /// 把待编码队列编码并光栅化进 pixmap（vello 无图层栈，这里就是唯一的「落盘」动作）。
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
        // 先定决策再光栅化：局部提交能把靶面截到脏区所在的行段，无变化时连一次光栅化都省掉。
        // 决策只看脏区登记，而登记在 `draw_shape` 阶段就已完成，与提交顺序无关。
        let decision = self.take_frame_damage();
        if matches!(decision, FrameDamage::Skip) {
            self.discard_scene();
            if let Ok(mut slot) = self.present_rects.lock() {
                *slot = Some(Vec::new());
            }
            return;
        }
        self.flush_scene();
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
                    swizzle_rgba_to_bgrx(&data[..len * 4], &mut buffer[..len]);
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
                            swizzle_rgba_to_bgrx(
                                &data[base * 4..(base + rw) * 4],
                                &mut buffer[base..base + rw],
                            );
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
        // 与 `render_to_buffer` 同序：先定决策（局部提交可截靶面），跳过帧不做光栅化。
        let decision = self.take_frame_damage();
        if matches!(decision, FrameDamage::Skip) {
            self.discard_scene();
            if let Ok(mut slot) = self.present_rects.lock() {
                *slot = Some(Vec::new());
            }
            return Some(self.pixmap_size());
        }
        self.flush_scene();
        let guard = match self.scene.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let pixmap = &guard.pixmap;
        let (pw, ph) = (pixmap.width() as usize, pixmap.height() as usize);
        let size = (pw as u32, ph as u32);
        match decision {
            FrameDamage::Skip => unreachable!("已在上面提前返回"),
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
        // 与另外两条呈现路径同序：先定决策（局部提交可截靶面），跳过帧不做光栅化。
        let decision = self.take_frame_damage();
        if matches!(decision, FrameDamage::Skip) {
            self.discard_scene();
            // 无变化：交出空切片 + `Some(空)`，呈现层据此跳过提交。
            let (w, h) = self.pixmap_size();
            sink(&[], w, h, Some(Vec::new()));
            return;
        }
        self.flush_scene();
        {
            let guard = match self.scene.lock() {
                Ok(g) => g,
                Err(poisoned) => poisoned.into_inner(),
            };
            let pixmap = &guard.pixmap;
            let (w, h) = (pixmap.width() as u32, pixmap.height() as u32);
            let data = pixmap.data_as_u8_slice();
            match decision {
                FrameDamage::Skip => unreachable!("已在上面提前返回"),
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

    // ===== （`opacity`）：透明度栈转发（栈本体实现见 `AlphaStack`，三家共用）=====
    fn push_alpha(&mut self, alpha: u8) {
        self.alpha_stack.push(alpha);
    }

    fn pop_alpha(&mut self) {
        self.alpha_stack.pop();
    }

    fn current_alpha(&self) -> u8 {
        self.alpha_stack.top()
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
    /// 否则快照里不含刚刚登记的图元。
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
        // 尺寸变更后旧快照长度与画布步幅不再一致：若按连续前缀强贴会把旧行错铺到新画布
        // （甚至长度不等 panic）。此时整幅铺主题底色，由随后的 full_damage 全帧重画
        // （与 tiny-skia restore_background 同口径）。
        if bg.len() == guard.pixmap.data_as_u8_slice().len() {
            guard.pixmap.data_as_u8_slice_mut().copy_from_slice(bg.as_slice());
        } else {
            let rgba = self.clear_rgba;
            self.fill_pixmap(&mut guard, rgba);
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
        let dmg = r.take_present_damage().expect("局部脏区不应退化为整幅");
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

    /// 行带截断的正确性（脏区在上部）：靶面被截短，成品像素必须与整帧重绘逐像素一致。
    ///
    /// 增量侧先在整幅帧里铺上下两条色带，之后每帧只追加顶部一张小卡（脏区下沿 ≈18 行）；
    /// 参照侧把同样三件图元一次整帧提交。两组图元都是整数对齐的实心矩形，逐帧重复 SrcOver
    /// 与原位保留都必须是精确的，故这里要求**完全相等**（不留容差）。
    #[test]
    fn banded_partial_frame_matches_full_composite() {
        let bottom_y = H as i32 - 12;

        let mut inc = renderer();
        let mut got = buffer(W, H);
        inc.draw_shape(rect_shape(0, 0, W as i32, 12, Color::rgb(0, 128, 255)));
        inc.draw_shape(rect_shape(
            0,
            bottom_y,
            W as i32,
            12,
            Color::rgb(255, 128, 0),
        ));
        inc.render_to_buffer(&mut got);
        for _ in 0..3 {
            inc.draw_shape(rect_shape(8, 4, 16, 6, Color::rgb(255, 255, 0)));
            inc.render_to_buffer(&mut got);
        }

        let mut full = renderer();
        let mut want = buffer(W, H);
        full.draw_shape(rect_shape(0, 0, W as i32, 12, Color::rgb(0, 128, 255)));
        full.draw_shape(rect_shape(
            0,
            bottom_y,
            W as i32,
            12,
            Color::rgb(255, 128, 0),
        ));
        full.draw_shape(rect_shape(8, 4, 16, 6, Color::rgb(255, 255, 0)));
        full.render_to_buffer(&mut want);

        assert_eq!(got, want, "行带截断后的像素必须与整帧重绘完全一致");
    }

    /// 行带截断的正确性（脏区在**下部**）：这才是「整体上移 + 任意行段靶面」的关键用例。
    ///
    /// 增量侧首帧铺好上下两条色带后，每帧只补画靠近画布底部的一张卡：此时靶面的起止行都
    /// 远离画布原点，只要上移量或行区间的截取算错一行，下面的逐像素比对就会失败。
    #[test]
    fn banded_bottom_partial_frame_matches_full_composite() {
        let top_band = 12;
        let card = (8, H as i32 - 18, 16, 6);

        let mut inc = renderer();
        let mut got = buffer(W, H);
        inc.draw_shape(rect_shape(
            0,
            0,
            W as i32,
            top_band,
            Color::rgb(0, 128, 255),
        ));
        inc.draw_shape(rect_shape(
            0,
            H as i32 - 12,
            W as i32,
            12,
            Color::rgb(255, 128, 0),
        ));
        inc.render_to_buffer(&mut got);
        for _ in 0..3 {
            inc.draw_shape(rect_shape(
                card.0,
                card.1,
                card.2,
                card.3,
                Color::rgb(255, 255, 0),
            ));
            inc.render_to_buffer(&mut got);
        }

        let mut full = renderer();
        let mut want = buffer(W, H);
        full.draw_shape(rect_shape(
            0,
            0,
            W as i32,
            top_band,
            Color::rgb(0, 128, 255),
        ));
        full.draw_shape(rect_shape(
            0,
            H as i32 - 12,
            W as i32,
            12,
            Color::rgb(255, 128, 0),
        ));
        full.draw_shape(rect_shape(
            card.0,
            card.1,
            card.2,
            card.3,
            Color::rgb(255, 255, 0),
        ));
        full.render_to_buffer(&mut want);

        assert_eq!(got, want, "下部脏区的行段靶面必须与整帧重绘完全一致");
    }

    /// 文本在**下部**脏区里被上移编码时，字形落点必须与整帧重绘一致。
    ///
    /// 位移取整数设备像素，字形 hinting 的像素相位不变，故这里只留取整级容差（`TOL`）——
    /// 真出错（截掉字形或偏一行）会是整片像素的大偏差。
    #[test]
    fn banded_text_at_bottom_matches_full_frame() {
        let text = || {
            Shape::Text(ShapeAttr(
                Text::new(6, H as i32 - 24, "带截断Ab".to_string())
                    .with_font(Font::new(String::new(), 14.0)),
                DrawAttr::new().fill_attr(
                    FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))),
                ),
            ))
        };

        let mut inc = renderer();
        let mut got = buffer(W, H);
        inc.draw_shape(rect_shape(0, 0, W as i32, 12, Color::rgb(0, 64, 128)));
        inc.render_to_buffer(&mut got);
        inc.draw_shape(text());
        inc.render_to_buffer(&mut got);

        let mut full = renderer();
        let mut want = buffer(W, H);
        full.draw_shape(rect_shape(0, 0, W as i32, 12, Color::rgb(0, 64, 128)));
        full.draw_shape(text());
        full.render_to_buffer(&mut want);

        for i in 0..(W * H) as usize {
            for ch in 0..3 {
                let a = ((got[i] >> (16 - ch * 8)) & 0xff) as i32;
                let b = ((want[i] >> (16 - ch * 8)) & 0xff) as i32;
                assert!(
                    (a - b).abs() <= TOL,
                    "像素 {i} 通道 {ch} 偏差超限：行带 {a} vs 整帧 {b}"
                );
            }
        }
        let lit = want.iter().filter(|&&p| ((p >> 16) & 0xff) > 100).count();
        assert!(lit > 20, "用例自身必须真的画出字形，实得 {lit}");
    }

    /// 靶面行区间只由本批图元的行覆盖决定：上下留余量、钳到画布、且恒非空。
    #[test]
    fn band_rows_follows_dirty_rows_and_clamps() {
        let m = DIRTY_BAND_MARGIN as u16;
        assert_eq!(band_rows(100, 120, 1080), (100 - m, 120 + m));
        assert_eq!(band_rows(2, 10, 1080), (0, 10 + m), "上沿不得越过画布顶部");
        assert_eq!(
            band_rows(1000, 1075, 1080),
            (1000 - m, 1080),
            "下沿不得越过画布底部"
        );
        assert_eq!(band_rows(0, 1080, 1080), (0, 1080), "整幅覆盖时不截断");
        assert_eq!(band_rows(5, 6, 1), (0, 1), "画布只有一行时仍须给出非空区间");
    }

    // ---------------- 行带并行（hy-par-raster） ----------------

    /// 并行开关是进程级静态量，用到它的用例必须串行化。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    static PAR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// 画布取 128×384：最小带高 96，4 逻辑核正好切满 4 条带；12 条矩形横跨全部带边界，
    /// 再掺一条纵向渐变与两段文本，压「跨带图元被相邻两带各画一半」「渐变端点落在带外行号」
    /// 「每带一份独立字形图集」这三条最容易静默出错的假设。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn build_banded_frame(r: &mut VelloCpuRender) {
        const BW: u32 = 128;
        const BH: u32 = 384;
        r.set_clear_color(20, 20, 30, 255);
        r.clear();
        // 铺满全幅：这是「靶面覆盖整幅」判据的前提，也是后绘图元的底色。
        r.draw_shape(rect_shape(0, 0, BW as i32, BH as i32, Color::rgb(20, 20, 30)));
        let gradient = huiyu_gui_ui::style::gradient::Gradient::linear(
            (0.0, 1.0),
            &[
                (Color::rgb(255, 40, 40), 0.0),
                (Color::rgb(40, 40, 255), 1.0),
            ],
        );
        r.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(0, 0, BW as i32, BH as i32),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Gradient(gradient))),
        )));
        for i in 0..12 {
            let y = 8 + i * 30;
            r.draw_shape(rect_shape(6, y, 110, 26, Color::rgb(200, 40, 40)));
        }
        for i in 0..2 {
            let text = Text::new(10, 60 + i * 180, "带并行Ab".to_string())
                .with_font(Font::new(String::new(), 16.0));
            r.draw_shape(Shape::Text(ShapeAttr(
                text,
                DrawAttr::new().fill_attr(
                    FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))),
                ),
            )));
        }
    }

    /// 行带并行的成品像素必须与串行**逐字节一致**。
    ///
    /// 位移是整数设备像素，同一图元在两条路径上的编码坐标完全相同，所以这里不留容差：
    /// 任何一处带边界算错、图元被漏筛、字形图集串用，都会立刻表现为整片像素不同。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    #[test]
    fn parallel_bands_match_serial_bytes() {
        const BW: u32 = 128;
        const BH: u32 = 384;
        let _guard = PAR_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        PAR_RASTER_TEST_OVERRIDE.store(2, Ordering::Relaxed);
        let mut seq = VelloCpuRender::new(BW, BH);
        build_banded_frame(&mut seq);
        seq.flush_scene();
        let seq_bands = seq.last_bands.load(Ordering::Relaxed);
        let seq_bytes = seq
            .scene
            .lock()
            .unwrap()
            .pixmap
            .data_as_u8_slice()
            .to_vec();

        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        let mut par = VelloCpuRender::new(BW, BH);
        build_banded_frame(&mut par);
        par.flush_scene();
        let par_bands = par.last_bands.load(Ordering::Relaxed);
        let par_bytes = par
            .scene
            .lock()
            .unwrap()
            .pixmap
            .data_as_u8_slice()
            .to_vec();
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);

        assert_eq!(seq_bands, 0, "串行路径不得切带");
        assert!(
            par_bands >= 2,
            "整帧重绘的并行帧应当切带（实际 {par_bands} 条）"
        );
        if let Some((i, (a, b))) = seq_bytes
            .iter()
            .zip(&par_bytes)
            .enumerate()
            .find(|(_, (a, b))| a != b)
        {
            let row = i / (BW as usize * 4);
            let col = (i / 4) % BW as usize;
            panic!("并行与串行不一致：第 {row} 行第 {col} 列，并行={b} 串行={a}");
        }
    }

    /// 增量帧（靶面只覆盖脏区行段）不切带：并行只在整帧重绘时启用。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    #[test]
    fn incremental_frame_stays_serial() {
        const BW: u32 = 128;
        const BH: u32 = 384;
        let _guard = PAR_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);

        let mut r = VelloCpuRender::new(BW, BH);
        build_banded_frame(&mut r);
        r.flush_scene();
        let first = r.last_bands.load(Ordering::Relaxed);
        assert!(first >= 2, "首帧整帧重绘应切带（实际 {first} 条）");

        // 第二帧只补一张小卡：靶面收窄到卡片所在行段，切带只会多付线程起停。
        r.last_bands.store(0, Ordering::Relaxed);
        r.draw_shape(rect_shape(20, 150, 40, 20, Color::rgb(0, 255, 0)));
        r.flush_scene();
        let bands = r.last_bands.load(Ordering::Relaxed);
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        assert_eq!(bands, 0, "增量帧不应切带（实际 {bands} 条）");
    }

    /// 池容量只增不减，但**闲置**单元必须在还池时缩回最小：窗口从大画布退回小窗后，多出来的
    /// 那几条带若仍按大画布尺寸留着条带缓冲，就是纯浪费；而本帧用过的单元要留着尺寸，
    /// 下一帧多半还是同样的带高。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    #[test]
    fn idle_band_workers_are_shrunk() {
        const BW: u32 = 128;
        const BH: u32 = 384;
        let _guard = PAR_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);

        let mut r = VelloCpuRender::new(BW, BH);
        build_banded_frame(&mut r);
        r.flush_scene();
        let first = r.last_bands.load(Ordering::Relaxed) as usize;
        assert_eq!(first, 4, "首帧应切满 4 条带（最小带高 96）");
        {
            // 满带帧没有闲置单元，条带缓冲必须原样留着——否则同尺寸的连续帧会每帧重新分配。
            let pool = r.band_pool.lock().unwrap();
            assert_eq!(pool.len(), first);
            assert!(
                pool.iter()
                    .all(|w| w.ctx.width() as u32 == BW && w.ctx.height() as u32 == 96),
                "满带帧用过的单元应保留 128×96 的条带缓冲"
            );
        }

        // 次帧压到 3 个几何图元：128×384 的 scale ≈ 0.0237，门槛 90×≈2.13 / 205×≈4.86，
        // 故落在「2 带」档。铺满全幅的底矩形保证靶面覆盖整帧（并行的前提）。
        r.last_bands.store(0, Ordering::Relaxed);
        r.clear();
        r.draw_shape(rect_shape(0, 0, BW as i32, BH as i32, Color::rgb(10, 10, 10)));
        r.draw_shape(rect_shape(8, 8, 40, 20, Color::rgb(255, 0, 0)));
        r.draw_shape(rect_shape(8, 300, 40, 20, Color::rgb(0, 255, 0)));
        r.flush_scene();
        let used = r.last_bands.load(Ordering::Relaxed) as usize;
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        assert_eq!(used, 2, "次帧应退到 2 带（实际 {used} 条）");

        let pool = r.band_pool.lock().unwrap();
        assert_eq!(pool.len(), first, "池容量按历史最大带数保留");
        let shrunk = pool
            .iter()
            .filter(|w| w.ctx.width() == 1 && w.ctx.height() == 1)
            .count();
        assert_eq!(
            shrunk,
            first - used,
            "闲置单元缩到 1×1，用过的留条带缓冲（池 {} 个 / 用 {used} 个）",
            pool.len()
        );
    }

    /// 画布尺寸一变，池内单元一律缩掉：上一种尺寸的条带缓冲对新画布毫无用处。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    #[test]
    fn resize_shrinks_band_pool() {
        const BW: u32 = 128;
        const BH: u32 = 384;
        let _guard = PAR_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);

        let mut r = VelloCpuRender::new(BW, BH);
        build_banded_frame(&mut r);
        r.flush_scene();
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);

        assert_eq!(r.last_bands.load(Ordering::Relaxed) as usize, 4);
        r.resize_preserving(BW, BH * 2);

        let pool = r.band_pool.lock().unwrap();
        assert_eq!(pool.len(), 4, "缩容不改变池容量");
        assert!(
            pool.iter().all(|w| w.ctx.width() == 1 && w.ctx.height() == 1),
            "尺寸变化后池内单元应全部缩到 1×1"
        );
    }

    /// 清屏必须连同待编码队列一起丢弃：清屏前登记的图元不能在本帧又画回来。
    #[test]
    fn clear_drops_pending_draws() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        r.draw_shape(rect_shape(8, 8, 16, 16, Color::rgb(255, 0, 0)));
        r.clear();
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 16, 16, [0, 0, 0], "清屏后不应残留清屏前登记的图元");
    }

    /// 布局缓存命中：同一段文本重复绘制必须复用同一份排版结果（不重新 shaping）。
    #[test]
    fn text_layout_cache_hits_across_frames() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        let shape = Shape::Text(ShapeAttr(
            Text::new(4, 4, "缓存命中检测".to_string()),
            DrawAttr::new(),
        ));

        r.draw_shape(shape.clone());
        r.render_to_buffer(&mut buf);
        let first = {
            let cache = r.text_layout_cache.lock().unwrap();
            assert_eq!(cache.len(), 1, "首次绘制应写入一条排版缓存");
            Arc::as_ptr(cache.values().next().unwrap())
        };

        r.draw_shape(shape);
        r.render_to_buffer(&mut buf);
        let cache = r.text_layout_cache.lock().unwrap();
        assert_eq!(cache.len(), 1, "相同文本不应产生第二条缓存");
        assert_eq!(
            first,
            Arc::as_ptr(cache.values().next().unwrap()),
            "第二次绘制必须命中同一份排版结果"
        );
    }

    /// 打洞写的是 alpha=0，只能经 RGBA 通道验证（`render_to_buffer` 丢弃 alpha）。
    #[test]
    fn punch_transparent_zeroes_alpha_in_place() {
        let mut r = renderer();
        r.draw_shape(rect_shape(0, 0, 32, 32, Color::rgb(255, 0, 0)));
        let mut rgba = Vec::new();
        assert_eq!(
            r.render_to_rgba(&mut rgba),
            Some((W, H)),
            "首帧必须产出像素"
        );
        assert_eq!(rgba[((10 * W + 10) * 4 + 3) as usize], 255, "打洞前不透明");

        r.punch_transparent(0, 0, 16, 16);
        let mut rgba = Vec::new();
        r.render_to_rgba(&mut rgba).expect("第二帧");
        let hole = ((8 * W + 8) * 4) as usize;
        assert_eq!(&rgba[hole..hole + 4], &[0, 0, 0, 0], "打洞区应擦成全透明");
        assert_eq!(
            rgba[((24 * W + 24) * 4 + 3) as usize],
            255,
            "打洞区外必须保留"
        );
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

        assert!(r.blit_scroll(0, 0, W, H, 0.0, 8.0), "已提交的帧应可复用");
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
        assert_rgb(
            &buf,
            W,
            30,
            30,
            [0, 255, 0],
            "逻辑 16px 在 2× 下覆盖到物理 32px",
        );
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
            &[(Color::rgb(255, 0, 0), 0.0), (Color::rgb(0, 0, 255), 1.0)],
        );
        r.draw_shape(Shape::Rectangle(ShapeAttr(
            Rectangle::new(8, 8, 32, 32),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Gradient(gradient))),
        )));
        r.render_to_buffer(&mut buf);
        let top = rgb(&buf, W, 24, 10);
        let bottom = rgb(&buf, W, 24, 38);
        assert!(
            top[0] > bottom[0] + 100,
            "渐变顶应偏红：顶 {top:?} 底 {bottom:?}"
        );
        assert!(
            bottom[2] > top[2] + 100,
            "渐变底应偏蓝：顶 {top:?} 底 {bottom:?}"
        );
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
            DrawAttr::new().fill_attr(
                FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))),
            ),
        )));
        r.render_to_buffer(&mut buf);
        let lit = buf.iter().filter(|&&p| ((p >> 16) & 0xff) > 100).count();
        assert!(lit > 20, "文本应画出可见字形像素，实得 {lit}");
    }

    /// 字形位图图集：命中帧贴图的结果必须与首帧（轮廓光栅化 + 入图集）逐像素一致。
    ///
    /// 首帧 `draw_shape` 时图集为空，走的是轮廓细分 + 扫描线；第二帧起命中位图，走的是
    /// image tint 贴图。两条路径必须落在同一批像素、同一个覆盖率上——否则图集的亚像素
    /// 分桶（4 档）或 bearing 取整一旦有偏差，滚动中的文字就会「跳一下」。
    ///
    /// 每帧都 `clear()` 重画，避免 SrcOver 二次叠加掩盖差异。
    #[test]
    fn glyph_atlas_hit_matches_outline_raster() {
        let text = || {
            Shape::Text(ShapeAttr(
                Text::new(4, 6, "图集Ab中".to_string()).with_font(Font::new(String::new(), 16.0)),
                DrawAttr::new().fill_attr(
                    FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))),
                ),
            ))
        };

        let mut r = renderer();
        let mut buf = buffer(W, H);
        // 首帧：图集冷启动，轮廓光栅化。
        r.clear();
        r.draw_shape(text());
        r.render_to_buffer(&mut buf);
        let first = buf.clone();

        // 第二帧：同字同位置，图集必然命中。
        r.clear();
        r.draw_shape(text());
        r.render_to_buffer(&mut buf);

        let lit = first.iter().filter(|&&p| ((p >> 16) & 0xff) > 100).count();
        assert!(lit > 20, "用例自身必须真的画出字形，实得 {lit}");
        for (i, (a, b)) in first.iter().zip(buf.iter()).enumerate() {
            let (a, b) = (*a, *b);
            for ch in 0..3 {
                let (pa, pb) = ((a >> (16 - ch * 8)) & 0xff, (b >> (16 - ch * 8)) & 0xff);
                assert!(
                    (pa as i32 - pb as i32).abs() <= TOL,
                    "像素 {i} 通道 {ch} 偏差超限：轮廓 {pa} vs 图集 {pb}"
                );
            }
        }
    }

    /// 合成斜体带着 14° 斜切，glifo 会拒绝复用图集并原地回退轮廓光栅——字形不能被画成直体。
    #[test]
    fn fake_italic_text_still_slanted_with_atlas() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        let mut text =
            Text::new(4, 6, "斜体Ii".to_string()).with_font(Font::new(String::new(), 20.0));
        text.font.style = FontStyle::Italic;
        r.draw_shape(Shape::Text(ShapeAttr(
            text,
            DrawAttr::new().fill_attr(
                FillAttr::new().color_style(ColorStyle::Color(Color::rgb(255, 255, 255))),
            ),
        )));
        r.render_to_buffer(&mut buf);
        let lit = buf.iter().filter(|&&p| ((p >> 16) & 0xff) > 100).count();
        assert!(lit > 20, "斜体文本应画出可见像素，实得 {lit}");
    }

    /// advice #64：与 tiny-skia 同口径，描边矩形路径内缩半线宽，使居中描边外缘对齐原矩形。
    #[test]
    fn stroked_round_rect_insets_path_by_half_stroke_width() {
        use huiyu_gui_ui::style::radius::Radius;
        use huiyu_gui_ui::style::unit::Unit;

        let rect = Rectangle::new_with_radius(10, 20, 100, 40, Radius::new_with_same(Unit::Px(6)));
        let bb = crate::render::path::stroked_rectangle_path(&rect, 2.0).bounding_box();
        assert!((bb.x0 - 11.0).abs() < 1e-4 && (bb.y0 - 21.0).abs() < 1e-4);
        assert!((bb.x1 - 109.0).abs() < 1e-4 && (bb.y1 - 59.0).abs() < 1e-4);
        // 1px 描边半像素内缩保留 f32 精度，取整后左右仍对称。
        let bb1 = crate::render::path::stroked_rectangle_path(&rect, 1.0).bounding_box();
        assert!((bb1.x0 - 10.5).abs() < 1e-4 && (bb1.x1 - 109.5).abs() < 1e-4);
        // 无描边时路径与原矩形一致。
        let bb0 = crate::render::path::stroked_rectangle_path(&rect, 0.0).bounding_box();
        assert!((bb0.x0 - 10.0).abs() < 1e-4 && (bb0.x1 - 110.0).abs() < 1e-4);
    }

    /// 窗口 resize 时浮层背景快照必须失效：旧尺寸字节缓冲按连续前缀回贴会错行甚至 panic。
    #[test]
    fn resize_discards_stale_saved_background_and_restore_is_safe() {
        let mut r = renderer();
        r.save_background();
        assert!(r.has_saved_background());
        r.resize(W, H + 16);
        assert!(!r.has_saved_background(), "resize 必须丢弃旧尺寸快照");
        r.restore_background();

        // 防御性校验：旧尺寸快照绕过 resize 残留时，restore 铺底色而非错行回贴。
        *r.saved_background.lock().unwrap() = Some(vec![0u8; (W as usize) * (H as usize) * 4]);
        r.restore_background();
    }

    #[test]
    fn resize_preserving_discards_stale_saved_background() {
        let mut r = renderer();
        r.save_background();
        assert!(r.has_saved_background());
        r.resize_preserving(W + 16, H);
        assert!(!r.has_saved_background(), "resize_preserving 必须丢弃旧快照");
        r.restore_background();
    }

    /// 滚动帧图元压制：blit 之前排队的祖先不透明背景若被放行，会用旧背景盖掉刚平移好的
    /// 内容像素（真机「滚动后内容区成片变白」）；blit 之后排队的条带补绘则必须保留。
    #[test]
    fn scroll_blit_suppresses_pre_blit_background_and_keeps_post_blit_strip() {
        let mut r = renderer();
        let mut buf = buffer(W, H);
        let yellow = Color::rgb(255, 255, 0);
        r.draw_shape(rect_shape(4, 4, 16, 8, yellow));
        r.render_to_buffer(&mut buf);
        assert_rgb(&buf, W, 8, 6, [255, 255, 0], "滚动前内容");

        // 第二帧：先排一整块不透明背景（脏祖先重铺），再滚动，再补绘顶部条带。
        r.draw_shape(rect_shape(0, 0, W as i32, H as i32, Color::rgb(0, 0, 0)));
        assert!(r.blit_scroll(0, 0, W, H, 0.0, 8.0));
        r.draw_shape(rect_shape(4, 0, 16, 4, Color::rgb(255, 0, 0)));
        r.render_to_buffer(&mut buf);

        assert_rgb(&buf, W, 8, 14, [255, 255, 0], "平移后的内容不得被 blit 前排队背景盖掉");
        assert_rgb(&buf, W, 8, 2, [255, 0, 0], "blit 后补绘的顶部条带必须保留");
    }

    /// 与 tiny-skia 同口径：文本没有二维包围盒，按精确物理行区间与背景对称压制，
    /// 否则滚动后工具栏/代码区静态文字反复 source-over 会逐渐变粗。
    #[test]
    fn scroll_suppress_applies_to_text_y_span_like_background_rect() {
        let table = vec![(10usize, (0, 40, 100, 40), (0, 36, 100, 40))];
        assert!(VelloCpuRender::draw_suppressed(&table, 3, None, Some((36, 56))));
        assert!(!VelloCpuRender::draw_suppressed(&table, 3, None, Some((10, 30))));
        assert!(!VelloCpuRender::draw_suppressed(&table, 10, None, Some((36, 56))));
        assert!(!VelloCpuRender::draw_suppressed(&table, 3, None, Some((i32::MIN, i32::MAX))));
        assert!(VelloCpuRender::draw_suppressed(&table, 3, Some((0, 40, 100, 20)), None));
        assert!(!VelloCpuRender::draw_suppressed(&table, 3, Some((0, 0, 100, 20)), None));
    }
}
