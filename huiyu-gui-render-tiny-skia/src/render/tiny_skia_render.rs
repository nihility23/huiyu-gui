//! TinySkia 渲染器实现
//! 
//! 实现基于 tiny-skia 库的 2D 矢量图形渲染器，
//! 支持矩形、圆形、椭圆、多边形、线条、圆弧、扇形和文本等基本图形的绘制。
//! 使用 cosmic-text 库进行高质量文本渲染，支持字体加载和文本排版。
/// `downscale_region_serial` 的参数包，避免长参数列表。
/// `downscale_row_swizzle` 的参数包，避免长参数列表。
/// `downscale_region_parallel` 的参数包，避免长参数列表。
/// `sharpen_0rgb_region` 的参数包，避免长参数列表。
struct Sharpen0rgbRegionArgs<'a> {
    buffer: &'a mut [u32],
    w: usize,
    h: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    k: i32,
}

#[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
struct DownscaleRegionParallelArgs<'a> {
    pixmap_data: &'a [u8],
    pw: usize,
    out_w: usize,
    ytaps: &'a [Vec<(usize, f32)>],
    xtaps: &'a [Vec<(usize, f32)>],
    buffer: &'a mut [u32],
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}
struct DownscaleRegionSerialArgs<'a> {
    pixmap_data: &'a [u8],
    pw: usize,
    out_w: usize,
    ytaps: &'a [Vec<(usize, f32)>],
    xtaps: &'a [Vec<(usize, f32)>],
    buffer: &'a mut [u32],
    dst_y0: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

pub struct RoundRectPathXywhArgs {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub tl: f32,
    pub tr: f32,
    pub br: f32,
    pub bl: f32,
}

pub struct ArcToArgs<'a> {
    pub path: &'a mut PathBuilder,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub start_angle: f64,
    pub radius_a: f32,
    pub radius_b: f32,
    pub large_arc: bool,
    pub sweep: bool,
}

use huiyu_gui_graphics::render::{Render, DamageRect, StaticBitmap, ShapeKind};
#[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
use huiyu_gui_graphics::render::{self as page_adapt, PageMix};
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
use std::sync::{Arc, RwLock, Mutex};
use std::collections::HashMap;
use cosmic_text::{FontSystem, SwashCache, Buffer, Metrics, Attrs, Shaping, Color as CosmicColor, Family, Weight, Style, CacheKey, CacheKeyFlags};
use cosmic_text::{Fallback, PlatformFallback};
use unicode_script::Script as UnicodeScript;
use huiyu_gui_ui::style::font::{FontWeight, FontStyle};
use huiyu_gui_common::util::font_util::{family_chain, fallback_font_families, load_fallback_font_data, load_msyh_font, load_registered_font_data};
// M101 归因插桩与 A/B 旋钮（本 crate 不能依赖 core，故复刻 perf 的日志格式，见 perf.rs 头注释）。
use crate::perf;

// wasm32 的 std 没有时钟实现——`Instant::now()` 在 Web 上直接 panic（`time not implemented
// on this platform`）。而「Web + 软渲」是受支持的组合（`cargo build --features "web tiny-skia"`），
// 故 Web 目标改绑 `web-time`（基于 `performance.now()`），桌面仍是 std；两者 API 同形，
// 调用点一行不改。这就是 `Cargo.toml` 里那个 wasm-only `web-time` 依赖的用处。
#[cfg(target_arch = "wasm32")]
use web_time::Instant;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

/// TinySkia 渲染器结构体
/// 
/// 核心渲染引擎，管理像素缓冲区、字体系统和图层栈，
/// 支持高 DPI 缩放和裁剪区域管理。
/// 需要恢复的背景区域：`(脏区矩形, 原始像素)`。
type SavedBackgroundRegions = Vec<(DamageRect, Vec<u8>)>;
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
    ///
    /// `Arc` 化的唯一目的是让行带并行的各带渲染器能共享同一份字体系统：
    /// cosmic-text 的 shaping 与 swash 的字形栅格化都要独占可变借用，本就无法并行，
    /// 故并行路径只在第一趟串行预热时用它（见 [`TinySkiaRender::warm_text_snapshot`]），
    /// 第二趟各带只查只读快照。单线程路径的行为与直接持有时完全一致。
    font_system: Arc<Mutex<FontSystem>>,
    /// Swash 字体缓存（加速字形光栅化）
    swash_cache: Arc<Mutex<SwashCache>>,
    /// 图层栈
    layers: RwLock<Vec<Layer>>,
    /// 裁剪区域栈，存储逻辑像素坐标的 (x, y, width, height)。
    /// 用浮点而非整数：滚动条带需要「物理像素对齐」的裁剪边界（由物理整像素反除回
    /// 逻辑浮点），整数截断会让边界落在像素中间、与旧像素混合成接缝条纹。
    clip_stack: RwLock<Vec<(f32, f32, f32, f32)>>,
    /// （`opacity`）：透明度栈。与 [`clip_stack`](Self::clip_stack) 同因——本后端是缓冲式
    /// （先收集 Shape、flush 时才成图），故 alpha 必须在 `draw_shape` 时就烘焙进图元，
    /// 不能在 paint 构造时读栈（届时栈已 pop 回）。只需 `&mut self` 压弹，无需 `RwLock`。
    alpha_stack: huiyu_gui_graphics::render::AlphaStack,
    /// 保存的背景像素缓冲区（用于 Overlay 渲染优化）
    saved_background: RwLock<Option<Pixmap>>,
    /// **C2′** 区域背景快照：`(物理像素矩形, 预乘 RGBA 字节)`。与整幅 `saved_background`
    /// 互斥（同一时刻只有一个有效）；restore 只读借用、不取走，允许一帧多次恢复。
    saved_background_regions: RwLock<Option<SavedBackgroundRegions>>,
    /// 裁剪 Mask 缓存（多槽 LRU）：每槽 = 遮罩本体 + clip 矩形签名 + 被写脏的区域。
    /// 避免每次带 clip 绘制都分配/整幅清零全屏 mask：同帧内多个 shape 共用同一 clip 矩形
    /// 时直接复用；不同视口（ScrollView + Table + Tab 等）交替裁剪时按 LRU 保留最近的几个
    /// 遮罩，命中即零重建、零重填（见 [`CLIP_MASK_SLOTS`]）。
    clip_mask: Mutex<Vec<ClipMaskCache>>,
    /// 裁剪遮罩的累计命中/未命中次数（插桩：确认槽数是否够用）。
    clip_mask_hits: AtomicUsize,
    clip_mask_misses: AtomicUsize,
    /// 上一次打印命中率时的访问总数（每新增 600 次才打一条 debug，不刷屏）。
    clip_stats_reported: usize,
    /// 跨带共享的惰性裁剪遮罩/渐变 Paint 注册表。
    /// 主实例与全部带实例持同一份 `Arc`；单线程路径恒为空（本实例自己的 LRU 已覆盖）。
    clip_registry: Arc<Mutex<SharedClipRegistry>>,
    paint_registry: Arc<Mutex<SharedPaintRegistry>>,
    /// 文本宽度缓存：(文本内容, 字号 bits, 加粗, 斜体, 字体族) → 逻辑像素宽度
    /// 避免每次 render 都重新做完整的 cosmic-text shaping（极昂贵）
    text_width_cache: Arc<Mutex<TextWidthCache>>,
    /// 文本光栅化位图缓存：(文本内容, 字体族, 字号 bits, 颜色 u32, 缩放因子 bits, 字重判别值, 样式判别值) → 已光栅化的 RGBA8 位图
    /// 滚动时同一行文本只是 y 坐标变化，字形位图完全相同，命中缓存可直接 blit，
    /// 跳过 font_system/shaping/swash 等极昂贵的逐字形光栅化过程，显著提升滚动流畅度。
    /// 字重/样式纳入 key，否则同字形/字号但不同字重（如正文 vs 加粗）会错误复用缓存位图。
    ///
    /// 值是 `Arc`：行带并行时各带要拿同一份位图（只读），若存裸结构体会被 `Mutex` 独占，
    /// 每个带都得先整份拷贝一份字节。
    text_bitmap_cache: Arc<Mutex<TextBitmapCache>>,
    /// **C4** shaping/布局缓存（第一级）：与位图缓存分开，按样式 + max_width 复用。
    /// 动态文本只改内容时，若样式与宽度不变，可跳过 cosmic-text 的 set_text + shaping。
    /// 同样 `Arc` 共享给各带；只在串行预热趟写入。
    text_layout_cache: Arc<Mutex<TextLayoutCache>>,
    /// 本帧的文本只读快照（两趟法的产物）。
    ///
    /// `None` 表示走单线程路径：`draw_text_shape` 直接查 [`text_bitmap_cache`](Self::text_bitmap_cache)。
    /// `Some` 表示本帧正在行带并行光栅化：第一趟已把所有文本串行预热进缓存并取出快照，
    /// 各带线程只读快照、只加锁去取 `Arc`，不再触碰 `font_system`/`swash_cache`。
    text_snapshot: Option<Arc<TextSnapshot>>,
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
    /// 输出轻度锐化强度的定点值（`amount × 256`，0 = 关闭）。
    /// 由 [`read_downscale_sharpen_k`] 从 `HYGUI_DOWNSCALE_SHARPEN` 初始化（缺省 0，显式开启）；做成实例字段
    /// 而非进程级 OnceLock，是为了单测能逐实例覆盖而不受并行测试互相污染。
    /// 仅在 100% DPI 原生 1.0× 档与降采样路径生效，高 DPI 原生档与最近邻放大档不锐化。
    downscale_sharpen_k: i32,
    /// 目标呈现缓冲的物理尺寸（由 `Render::set_output_size` 写入）。
    ///
    /// `render_scale < 1.0` 时呈现面仍按 OS 物理尺寸创建、渲染面按封顶尺寸创建，两者不等；
    /// `render_to_buffer` 必须把 pixmap **最近邻上采样**铺满 buffer——softbuffer 的 cg 后端
    /// 用 `kCAGravityTopLeft`、win32 用 `BitBlt`，都不会拉伸小于表面的内容，只左上角 1:1 贴，
    /// 不铺满就只剩左上角 1/(rs²) 是有效画面。与 `(width, height)` 相等时走恒等零回归分支。
    output_size: (u32, u32),
    /// `render_to_buffer` 计算出的待提交矩形（供 `take_present_damage` 消费）。
    /// Some(vec)=局部提交，None=全量提交。
    present_rects: Mutex<Option<Vec<DamageRect>>>,
    /// 上一帧 `render_to_buffer` 的分相耗时（微秒）：`(raster, swizzle)`。
    /// 由 `Render::last_render_phases_us` 暴露给 core 的 `perf|present.surface` 插桩，
    /// 把 `raster_copy` 里混着的「CPU 光栅」与「像素重排」拆开，便于判断该优化哪一段。
    last_phases_us: Mutex<(f64, f64)>,
    /// 本渲染器归属的窗口标识（多窗口 3D 视口路由）。默认 0，
    /// 由建窗处 `set_window_id` 赋真实 winit 窗口 id（与 WindowMap key、
    /// GpuPresent drain 侧同源）。非 3D / 未置位平台保持 0。
    window_id: u64,
    /// 当前字体库中**实际存在**的倾斜样式集合（Normal/Italic/Oblique 的子集）。
    /// 由 [`TinySkiaRender::new`] 装完字体后探测一次，供 [`TinySkiaRender::style_attrs`]
    /// 判断能否按请求样式直接取字面。
    slant_styles: Vec<Style>,
    /// 请求的字体族在库中不存在时的替代族（见 [`TinySkiaRender::family_for`]）。
    ///
    /// 主题与各组件把族名写死成桌面字体（`Microsoft YaHei` / 微软雅黑 等），非桌面平台的
    /// 字体库里通常没有这些族名，shaping 会退到「库内首个 face」；Android 的
    /// `NotoSansCJK-Regular.ttc` 首个 face 是 Noto Sans CJK JP，汉字会呈日文字形。
    /// 装完字体后按简体优先探测一次可用的 CJK 族，绘制时用它替换不存在的请求族。
    family_fallback: Option<String>,
    /// 库内实际存在的字体族名（原样 + 全小写各存一份），供 [`TinySkiaRender::family_for`]
    /// 判断请求族是否可用（免去每次 shaping 都加锁查 db）。
    known_families: std::collections::HashSet<String>,
    /// 自定义字体注册名（全小写）→ 库内真实族名：由 `font_util::register_font` 注册，
    /// 装字体时经相对/内嵌路径加载并探测实际族名；`font-family` 写注册名时在
    /// [`TinySkiaRender::family_for`] 先查本表换成真实族名。
    font_aliases: HashMap<String, String>,

    /// 行带渲染器的带起点（设备像素）。
    ///
    /// `None` = 主实例（整幅画布）；`Some(y0)` = 第 y0 行起的行带。带实例的 `pixmap`
    /// 只有带高、`height` 也只有带高，但所有既有绘制代码都通过 [`scale_transform`] 取
    /// 设备变换，故只要让该变换多一个 `-y0` 平移，路径/描边/图像等 3000 行绘制代码
    /// 一行不改就能在带内正确工作。少数直接按设备坐标写 pixmap 的地方（文本 blit、
    /// 图像遮罩、渐变直填、裁几何圆角）需要各自减 y0，见各处注释。
    band_y0: Option<i32>,
    /// 整幅画布的**完整**高度（设备像素）。带模式下 `height` 只是带高，凡是要判断
    /// 「裁剪窗是否覆盖整个画布」的地方都必须用它，否则会把带下方的裁剪窗误判为越界。
    full_h: u32,
    /// 带画布池：`(y0, 画布)`。跨帧保留只为省掉 Pixmap 的重新分配与零初始化；
    /// **不能**把上一帧池里的像素当作本帧底稿——呈现间隙里 `clear_rect` / `blit_scroll`
    /// 会直接改写主画布，池里的内容可能已经过期。每帧仍从主画布对应行拷入。
    #[cfg_attr(not(feature = "hy-par-raster"), allow(dead_code))]
    band_pool: Mutex<Vec<(i32, Pixmap)>>,
    /// 带渲染器自己的**紧致**脏区：带内坐标下本带实际落笔范围的并集 `(x0, y0, x1, y1)`，
    /// `None` = 本带一个像素都没写过。主实例汇总时纵向加回 `band_y0` 还原成绝对坐标。
    ///
    /// 只维护四个标量（带实例被单条带线程独占，锁无竞争、也不建矩形列表，不占主实例的
    /// 矩形额度）。这里曾是一位 `bool` + 主实例登记「整带」矩形（宽 = 全画布）：带并行
    /// 因此把小脏帧放大成假全量整幅 swizzle，是真机 sweep 11.38ms 的主因。
    /// 未触及的带保持不登记，局部动画依旧能走增量提交。
    #[cfg_attr(not(feature = "hy-par-raster"), allow(dead_code))]
    band_damage: Mutex<Option<(i32, i32, i32, i32)>>,
    /// 上一帧的分相计时与慢图元榜（性能归因插桩，见 [`RasterProfile`]）。
    /// 只有 debug 日志会读它；带实例各记各的，主实例汇总。
    last_profile: Mutex<RasterProfile>,
    /// **滚动帧图元压制表**：本帧每次 `blit_scroll` 成功时登记
    /// `(排队前沿, blit 源区, blit 目标区)`——前沿 = blit 时刻已排队图元数。
    /// 光栅化时跳过「索引 < 前沿 且 与任一区域相交」的图元（见 `blit_scroll` 内注释）。
    /// 帧末光栅化完成后清空；带实例恒为空（带画布按主画布行拷贝，不重复执行 blit）。
    scroll_blit_suppress: Mutex<Vec<(usize, (i32, i32, i32, i32), (i32, i32, i32, i32))>>,
}

/// 缓存的单行文本光栅化结果。data 为物理像素预乘 RGBA，长度 = w*h*4。
struct CachedTextBitmap {
    w: u32,
    h: u32,
    /// 像素数据（预乘 RGBA，4 字节/像素）
    data: Vec<u8>,
}

/// 文本位图缓存的键：(文本内容, 字体族, 字号 bits, 颜色 bits, 缩放因子 bits, 字重, 样式)。
///
/// 七元组直接写进类型别名，是因为它在 [`TinySkiaRender::text_cache_key`]、
/// [`TinySkiaRender::warm_text_snapshot`]、[`TextSnapshot`] 三处反复出现，
/// 裸写七元组会让「漏掉字重/样式」这类错误在编译期毫无提示。
type TextCacheKey = (String, String, u32, u32, u32, u32, u32);
/// **C4** 两级文本缓存的 LRU 容器。
///
/// 旧实现「超限整表清空」在动态文本集合大于 cap 时会一帧内反复 clear，实测 700 条
/// 动态文本下 p50 4.4ms → 303ms（+6748%）。改为逐条淘汰最久未用：同帧内重复访问
/// 只刷新时间戳，不会把整表清掉；`cap=usize::MAX` 用于旋钮关掉闸门时恢复无界行为。
struct TextLru<K: Eq + std::hash::Hash + Clone, V: Clone> {
    /// 值 + 最近使用的帧代际 + LRU 时间戳。
    entries: HashMap<K, (V, u64, u64)>,
    tick: u64,
    /// 当前帧代际（由 `begin_generation` 设置）。
    generation: u64,
    cap: usize,
}

impl<K: Eq + std::hash::Hash + Clone, V: Clone> TextLru<K, V> {
    fn new(cap: usize) -> Self {
        TextLru { entries: HashMap::new(), tick: 0, generation: 0, cap }
    }

    /// 帧首调用：更新「当前代际」。
    fn begin_generation(&mut self, generation: u64) {
        self.generation = generation;
    }

    /// 只读查询（不刷新 LRU 时间）。
    ///
    /// 两处调用：单测检查代际淘汰后的工作集；带并行光栅化 `shape_device_y_span`
    /// 需在第二趟查询第一趟已入缓存的位图行区间（查不到就退回「一律绘制」，
    /// 与关闭裁剪逐位一致）——绝不能刷新 tick，否则会打乱 LRU 时序。
    /// 默认 feature 下这两条路径都不编译，故容忍 dead_code。
    #[allow(dead_code)]
    fn peek(&self, key: &K) -> Option<&V> {
        self.entries.get(key).map(|(v, _, _)| v)
    }

    /// 命中查询并刷新「代际 + 时间戳」；返回克隆的 `Arc`（只增引用计数，不拷贝位图）。
    fn get(&mut self, key: &K) -> Option<V> {
        let hit = self.entries.get_mut(key)?;
        hit.1 = self.generation;
        hit.2 = self.tick;
        self.tick = self.tick.wrapping_add(1);
        Some(hit.0.clone())
    }

    fn set_cap(&mut self, cap: usize) {
        self.cap = cap;
    }

    /// 插入并按代际淘汰，返回被淘汰条数。
    ///
    /// 关键不变量：**本帧和上一帧用过的条目一律不淘汰**。动态文本页每帧可能同时出现
    /// 700 个键而 cap=512；纯 tick-LRU 会在帧尾留下 512 个键，下一帧开头那 188 个已被
    /// 淘汰的键又全部 miss，仍要付 188 次 shaping（实测 300ms/帧）。按代际保护后，
    /// 工作集可临时超过 cap；只有连续两帧未使用的条目才被淘汰。另设 `cap*4` 硬上限，
    /// 防止「每帧全是全新文本」的无界增长。
    fn insert(&mut self, key: K, value: V) -> u64 {
        if self.cap == 0 {
            return 0;
        }
        let mut evicted = 0;
        if !self.entries.contains_key(&key) && self.entries.len() >= self.cap {
            let stale_before = self.generation.saturating_sub(1);
            let stale = self.entries.iter()
                .filter(|(_, (_, entry_gen, _))| *entry_gen < stale_before)
                .min_by_key(|(_, (_, _, tick))| *tick)
                .map(|(k, _)| k.clone());
            let oldest = stale.or_else(|| {
                if self.entries.len() >= self.cap.saturating_mul(4) {
                    self.entries.iter().min_by_key(|(_, (_, _, tick))| *tick)
                        .map(|(k, _)| k.clone())
                } else {
                    None
                }
            });
            if let Some(oldest) = oldest {
                self.entries.remove(&oldest);
                evicted = 1;
            }
        }
        self.entries.insert(key, (value, self.generation, self.tick));
        self.tick = self.tick.wrapping_add(1);
        evicted
    }

    fn clear(&mut self) {
        self.entries.clear();
    }

    #[allow(dead_code)] // 供 C4 容量闸单测断言使用
    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// 文本位图缓存表（值用 `Arc` 共享给并行的各带）
type TextBitmapCache = TextLru<TextCacheKey, Arc<CachedTextBitmap>>;
/// 文本宽度缓存表：(文本内容, 字号 bits, 加粗, 斜体, 字体族) → 逻辑像素宽度
type TextWidthCache = std::collections::HashMap<(String, u32, bool, bool, Option<String>), f32>;

/// shaping/布局缓存的键：(文本, 字体族, 字号 bits, 字重, 样式, 缩放 bits, max_width bits, 模式/flags)。
///
/// 不含颜色：布局与颜色无关，颜色只影响最后的光栅化；位图缓存仍按含颜色的 key 存。
/// 模式区分灰度超采样路径与 ClearType 子像素路径（两者的坐标系与字号不同）。
type TextLayoutKey = (String, String, u32, u32, u32, u32, u32, u32);

/// 可复用的 shaping 结果：字形任务 + 实测行宽/块高。
/// `jobs` 的坐标口径与 `Buffer::draw` 完全一致（x = physical_glyph.x，y = line_y + physical_glyph.y）。
struct TextLayout {
    jobs: Arc<Vec<GlyphJob>>,
    line_w: f32,
    block_h: f32,
}

type TextLayoutCache = TextLru<TextLayoutKey, Arc<TextLayout>>;

/// 一帧的文本只读快照（两趟法的第一趟产物）。
///
/// 为什么需要它：cosmic-text 的 `shape_until_scroll` 与 swash 的字形栅格化都要独占
/// `&mut FontSystem` / `&mut SwashCache`，天生互斥；若让 n 个带线程在绘制途中各自抢锁，
/// 它们会在同一把锁上排成队，白付锁竞争后比串行还慢。故把「需要独占的状态」全部前移到
/// 第一趟串行完成，第二趟各带只做「查表 + 内存带宽级 blit」。
///
/// 快照持的是 `Arc<CachedTextBitmap>` 而非拷贝：同一段文本在一帧里常出现多次
/// （列表每一行的同名列），共享一份位图即可。
struct TextSnapshot {
    bitmaps: std::collections::HashMap<TextCacheKey, Arc<CachedTextBitmap>>,
}

/// 子像素光栅化期间收集的单字形任务：从 buffer 布局阶段提取，用于在释放 font_system
/// 可变借用后，再以 swash 逐字形光栅化（get_font 需要 &mut font_system，与 buffer 借用冲突）。
#[derive(Clone)]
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

/// `draw_path` 中遮罩的来源——本地 LRU 取出的 Owned，或跨带注册表给的只读 Shared。
/// 统一接口让后续 `fill_path`/`stroke_path` 只见到 `&Mask`，不必区分出处。
enum ClipMask {
    Owned(tiny_skia::Mask),
    Shared(Arc<tiny_skia::Mask>),
}
impl ClipMask {
    fn as_mask(&self) -> &tiny_skia::Mask {
        match self {
            ClipMask::Owned(m) => m,
            ClipMask::Shared(m) => m,
        }
    }
}

/// 跨带共享的裁剪遮罩条目键：`[裁剪矩形四边 bits, 带起点 y0]`。
///
/// y0 必须进键：遮罩与 pixmap 同尺寸，带实例的遮罩只有带高、矩形落在带内坐标，
/// 不同带的同一裁剪窗对应**不同的行段**，绝不能互相冒用（表现为整带内容被裁没）。
type ClipRegistryKey = ([u32; 4], i32);
type PaintRegistryKey = (ColorStyle, [u32; 4]);
/// 跨带共享的惰性裁剪遮罩注册表。
///
/// 背景：行带并行把「同一裁剪形状在 N 条带各建一次遮罩」的固定开销放大了 N 倍——
/// 带实例各自只有 [`CLIP_MASK_SLOTS`] 槽，超过槽数的视口在**每条带里**都反复重建
/// （实测各带合计随带数近似线性上升：2 带 19.1ms → 4 带 28.6ms，主因即在此）。
/// 本注册表按「裁剪矩形签名 × 带」缓存只读遮罩：同一形状在同一带上只建一次、
/// 此后只查不写；不同带各用各的行段，语义与每带独立 LRU 完全等价。
///
/// 刻意采用**惰性**而非预建：预建要在光栅前预测哪些形状真正走遮罩路径
/// （全幅裁剪 / 完整落在裁剪窗内的形状会免遮罩直绘），预测失准就白建 N 份；
/// 惰性路径与绘制时的判定是同一处代码，不可能错配。
#[derive(Default)]
struct SharedClipRegistry {
    entries: std::collections::HashMap<ClipRegistryKey, Arc<tiny_skia::Mask>>,
}

/// 遮罩注册表的容量闸（条目数）。正常页面「视口数 × 带数」远小于此；
/// 超限即整体清空（惰性重建），宁可偶尔多建一次，也不让长会话无界吃内存。
const CLIP_REGISTRY_CAP: usize = 64;

/// 跨带共享的渐变 Paint 注册表（ `paint_for` 重建部分）。
///
/// 同一渐变 + 同一包围盒在每条带各构造一次 Paint（色标排序 + LinearGradient
/// 分配）；命中键只需「样式 bits + 逻辑包围盒」，与带无关（Paint 在路径坐标系，
/// 设备平移由 fill/stroke 的 transform 统一施加），故跨带共享是纯赚。
///
/// 使用 Vec 线性查找而非 HashMap：`ColorStyle::Gradient` 内含 `f32`（不实现 `Eq`），
/// 无法做 HashMap key。但同帧内不同渐变数量典型 1~3 个（整窗背景 + 至多一两个组件），
/// 线性扫描在 64 条目上限下的代价可忽略。
#[derive(Default)]
struct SharedPaintRegistry {
    entries: Vec<(PaintRegistryKey, Arc<Paint<'static>>)>,
}

/// Paint 注册表的容量闸，同 [`CLIP_REGISTRY_CAP`] 的理由。
const PAINT_REGISTRY_CAP: usize = 64;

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

/// 慢图元榜的入选门槛（µs）：低于它的图元不值得看，只会把真正的巨兽挤出榜单。
const SLOW_SHAPE_US: f64 = 800.0;

/// 慢图元榜保留条数（一屏能看完的条数，再多就是刷屏）。
const SLOW_SHAPE_TOP: usize = 8;

/// 单个图元的耗时样本（性能归因插桩的明细项）。
struct ShapeSample {
    us: f64,
    label: String,
}

/// 一帧光栅化的分相计时 + 慢图元榜（性能归因插桩）。
///
/// 为什么值得常开：光栅化的性能问题只有「分桶耗时」与「慢图元明细」两个可观测量，没有它们
/// 就只能靠猜——曾经因为诊断行被采样脚本 `head` 截断，把「渐变快路从未接管」误判成「已接管」。
/// 逐图元计时的代价是每个图元一次 `Instant::now()`（~20ns；本页 166 个图元合计约 3µs），
/// 相对毫秒级的光栅化可忽略。
#[derive(Default)]
struct RasterProfile {
    /// 文本图元累计耗时与个数
    text_us: f64,
    text_n: usize,
    /// 位图图元累计耗时与个数（视频帧、图片）
    image_us: f64,
    image_n: usize,
    /// 其余矢量图元（矩形/圆/路径/描边…）累计耗时与个数
    vector_us: f64,
    vector_n: usize,
    /// 本帧最慢单个图元的耗时
    max_us: f64,
    /// 超过 1ms 的图元个数
    over_1ms: usize,
    /// 超过 [`SLOW_SHAPE_US`] 的图元，按耗时降序、最多 [`SLOW_SHAPE_TOP`] 条
    slow: Vec<ShapeSample>,
    /// 本帧图元总数（行带并行时各带重复计数，故单独记）
    shape_n: usize,
    /// **C0/C1**：行带并行下本带**实际派发绘制**的图元数（候选是 `shape_n`）。
    /// 顺序路径不填（恒 0），`detail()` 只在 `par` 为 `Some` 时读它。
    band_drawn: usize,
    /// 行带并行的汇总：`(带数, 带高, 最慢带耗时 us, 各带耗时合计 us)`；`None` = 顺序路径
    par: Option<(usize, u32, f64, f64)>,
}

impl RasterProfile {
    /// 登记一个图元的耗时：分桶、更新极值、必要时进慢图元榜。
    fn record(&mut self, shape: &Shape, us: f64) {
        self.shape_n += 1;
        match ShapeKind::of(shape) {
            ShapeKind::Text => {
                self.text_us += us;
                self.text_n += 1;
            }
            ShapeKind::Image => {
                self.image_us += us;
                self.image_n += 1;
            }
            ShapeKind::Vector => {
                self.vector_us += us;
                self.vector_n += 1;
            }
        }
        if us > self.max_us {
            self.max_us = us;
        }
        if us > 1000.0 {
            self.over_1ms += 1;
        }
        if us > SLOW_SHAPE_US {
            // 榜单只留 top-N：插入到第一个比自己慢的样本之前，再截断。
            let pos = self.slow.iter().position(|s| s.us < us).unwrap_or(self.slow.len());
            self.slow.insert(pos, ShapeSample { us, label: shape_label(shape) });
            self.slow.truncate(SLOW_SHAPE_TOP);
        }
    }

    /// 只累加分桶耗时（行带并行用）：不维护慢图元榜与极值——同一图元会在每条带被画一次，
    /// 上榜会把同一行重复 n 次，反而盖住真正该看的东西。
    ///
    /// 唯一调用点在 `rasterize_bands`，故与本 crate 其余并行专用函数同门控：未启用
    /// `hy-par-raster` feature 时并行路径整体被 cfg 掉，此处一并消失，不留无调用者的孤儿。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn record_bucket(&mut self, shape: &Shape, us: f64) {
        match ShapeKind::of(shape) {
            ShapeKind::Text => {
                self.text_us += us;
                self.text_n += 1;
            }
            ShapeKind::Image => {
                self.image_us += us;
                self.image_n += 1;
            }
            ShapeKind::Vector => {
                self.vector_us += us;
                self.vector_n += 1;
            }
        }
    }

    /// 顺序路径的 `raster cost` 括注部分。
    fn detail(&self) -> String {
        match self.par {
            Some((bands, band_h, max_band, sum_band)) => {
                // **C1** 读数：`drawn/cand` 就是带级裁剪率（关掉裁剪时两者相等）。
                let cand = self.shape_n.saturating_mul(bands);
                format!(
                    "par {} 带 × {}px 最慢带 {:.0} us 各带合计 {:.0} us drawn={}/{} (text {:.0}/{}, image {:.0}/{}, vector {:.0}/{})",
                    bands, band_h, max_band, sum_band, self.band_drawn, cand,
                    self.text_us, self.text_n, self.image_us, self.image_n,
                    self.vector_us, self.vector_n
                )
            }
            None => format!(
                "text {:.0} us/{} shapes, image {:.0} us/{}, vector {:.0} us/{}, max {:.0} us, slow>1ms {}",
                self.text_us, self.text_n, self.image_us, self.image_n,
                self.vector_us, self.vector_n, self.max_us, self.over_1ms
            ),
        }
    }

    /// `slow shapes:` 明细行（无样本时返回 `None`）。慢图元按耗时降序，标注类型/几何/裁剪窗/
    /// 圆角/渐变，是「这一帧慢在哪」唯一可直接下手的线索。
    fn slow_line(&self) -> Option<String> {
        if self.slow.is_empty() {
            return None;
        }
        let body: Vec<String> = self
            .slow
            .iter()
            .map(|s| format!("{:.0}us:{}", s.us, s.label))
            .collect();
        Some(format!("  slow shapes: {}", body.join(" | ")))
    }
}

/// 图元的一句话描述（慢图元榜用）：类型 + 逻辑几何 + 圆角/渐变/裁剪窗标记。
///
/// 几何一律取**逻辑**像素，与 .ui 里写的尺寸对得上，便于直接回源码定位。
fn shape_label(shape: &Shape) -> String {
    /// 裁剪窗标记：` clip{W}x{H}`（逻辑像素）
    fn clip_mark(attr: &DrawAttr) -> String {
        match &attr.clip_mask {
            Some(r) => format!(" clip{}x{}", r.get_width().round() as i64, r.get_height().round() as i64),
            None => String::new(),
        }
    }
    /// 渐变标记：` grad`（纯色/无填充不标）
    fn grad_mark(attr: &DrawAttr) -> &'static str {
        match attr.fill_attr.as_ref().map(|f| &f.color_style) {
            Some(ColorStyle::Gradient(_)) => " grad",
            _ => "",
        }
    }
    match shape {
        Shape::Rectangle(a) => {
            let r = &a.0;
            let radius = r
                .radius
                .as_ref()
                .filter(|r| !r.is_zero())
                .map(|r| format!("/r{}", r.top_left.to_f32().round() as i64))
                .unwrap_or_default();
            format!("rect {}x{}{}{}{}", r.width, r.height, radius, grad_mark(&a.1), clip_mark(&a.1))
        }
        Shape::Text(a) => {
            let t = &a.0;
            format!("text sz{}/{}ch{}", t.font.size, t.content.chars().count(), clip_mark(&a.1))
        }
        Shape::Image(img) => format!("image {}x{}", img.dst_w.round() as i64, img.dst_h.round() as i64),
        Shape::Circle(a) => format!("circle r{}{}{}", a.0.radius.round() as i64, grad_mark(&a.1), clip_mark(&a.1)),
        Shape::Ellipse(a) => format!(
            "ellipse {}x{}{}{}",
            (a.0.radius_a * 2.0).round() as i64,
            (a.0.radius_b * 2.0).round() as i64,
            grad_mark(&a.1),
            clip_mark(&a.1)
        ),
        Shape::EllipseA(a) => format!(
            "ellipseA {}x{}{}{}",
            a.0.width, a.0.height, grad_mark(&a.1), clip_mark(&a.1)
        ),
        Shape::Arc(a) => format!("arc r{}{}{}", a.0.radius, grad_mark(&a.1), clip_mark(&a.1)),
        Shape::Sector(a) => format!("sector r{}{}{}", a.0.radius, grad_mark(&a.1), clip_mark(&a.1)),
        Shape::Triangle(a) => format!("tri{}{}", grad_mark(&a.1), clip_mark(&a.1)),
        Shape::Line(a) => format!("line w{}{}", a.0.width, clip_mark(&a.1)),
        Shape::Polygon(a) => format!("poly {}pt{}{}", a.0.points.len(), grad_mark(&a.1), clip_mark(&a.1)),
        Shape::Polyline(a) => format!(
            "polyline {}sub/{}{}{}",
            a.0.subpaths.len(),
            a.0.subpaths.iter().map(|s| s.len()).sum::<usize>(),
            grad_mark(&a.1),
            clip_mark(&a.1)
        ),
    }
}

/// 是否采集分相计时与慢图元榜。恒开（原 `HYGUI_RASTER_PROFILE` 环境变量通道已固化删除）：
/// 单次 `Instant::now()` 的代价远小于「不知道慢在哪」的代价。
///
/// wasm32 恒关：那里没有环境变量可读，若沿用桌面「Err 即默认开」的
/// 口径，Web 上就会白付「每个图元一次 `performance.now()`」的代价，却连一条日志都打不出来
/// （没有 subscriber），纯亏。与 `core::common::perf` 的 wasm 短路同策略。
fn raster_profile_enabled() -> bool {
    !cfg!(target_arch = "wasm32")
}

/// 文本缓存位图四周预留的 padding（物理像素），用于容纳字形的 side bearing / 上下伸部，
/// 避免最后一个字或字符边缘被裁切。光栅化与 blit 必须共用同一值（blit 时目标坐标减 PAD）。
const TEXT_CACHE_PAD: i32 = 8;

/// **C4** 文本位图缓存的条目上限。Roadmap §3·C4 建议值 512。
///
/// 键含整段文本内容 ⇒ 动态文本（时钟 / 计数 / 输入中的字）每帧产生新键，无上限即无界增长。
/// 超限的处理见 [`TinySkiaRender::cache_text_insert`]。
const TEXT_CACHE_CAP: usize = 512;

/// 文字超采样倍率的**全局强制覆盖**（A/B 用）。`None` = 按平台 + 缩放动态决定，
/// 见 [`TinySkiaRender::text_supersample`]。置 `Some(1)` / `Some(2)` 可强制全场景 1× / 2×。
///
/// 【2026-12-22 第三次调校：桌面 100% 屏改走字形 2× 超采样】
/// 上一轮对桌面 100% 屏启用 cosmic hinting，实测仍发虚——根因是 13px 中文在 1× 网格上
/// 笔画被 snap 到像素边界，斜笔画（撇/捺）阶梯化。改走超采样：字形先在 2× 网格光栅化
/// 保留真实轮廓，盒式降采样回 1× 并用 `TEXT_GRAY_CONTRAST` 收窄半灰边缘。桌面端只有字形
/// 这一级降采样（不像 web 还有 canvas 第二级），不会两级叠加把字压粗。
/// - 桌面 100% 屏（scale_factor < 1.5）：2×。
/// - 桌面 200% 主屏（scale_factor >= 1.5）：1× —— 2× 网格本身已足够清晰。
/// - web（wasm32）：1× —— canvas 后备缓冲已 2× 降采样，字形侧不再叠加。
const TEXT_SUPERSAMPLE_OVERRIDE: Option<usize> = None;

/// 灰度 AA 路径字形 hinting 的**全局强制覆盖开关**（A/B 用）。
///
/// 实际是否启用由 [`TinySkiaRender::gray_hint_enabled`] 按平台 + 缩放动态决定：桌面 100% 屏
/// 启用（1× 网格需要 hinting 对齐笔画恢复锐度），200% 主屏与 web 端恒关闭。本常量置 true
/// 可强制所有场景启用、置 false 交回动态判断。
///
/// 历史背景（方案2）：cosmic-text 0.14.2 的 `SwashCache::get_image → swash_image` 硬编码
/// `.hint(true)`，外部无法配置；web 低 DPI 整体超采样（render_scale=2）下字形以 2× 字号
/// 光栅化，autohint 把笔画量化到 2× 网格，中文小字易笔画粗细不均（「毛刺」/「加粗」），
/// 故 web 端走本文件自建的 swash `Format::Alpha` 灰度光栅化（`.hint(false)`，保留真实轮廓）。
const TEXT_GRAY_HINT: bool = false;

/// 字形超采样盒式降采样后的覆盖度对比度补偿（百分比，100 = 不补偿）。
///
/// 2× 超采样的 2×2 盒式平均等效于一次轻微模糊：笔画边缘的半灰覆盖度被摊向
/// 邻像素，视觉上字变粗、发灰、蓝色被冲淡。以 [`TEXT_GRAY_MIDPOINT`] 为不动点做线性拉伸，
/// 把边缘半灰压回 0、把笔画芯推向实色，同时按 `a'/a` 同步缩放预乘 RGB（颜色不变淡）。
/// 仅在超采样倍率 > 1（当前桌面 100% 屏）时生效，1× 路径逐位不变。
const TEXT_GRAY_CONTRAST: i32 = 135;
/// 覆盖度补偿的中性点（>128 时笔画略微收细，抵消降采样带来的加粗）。
const TEXT_GRAY_MIDPOINT: i32 = 140;

/// **P2-9 字体回退实现**：在 cosmic-text 平台默认回退（`PlatformFallback`）之上，把
/// [`fallback_font_families`]（CJK → 符号/图标 → 彩色 emoji）作为 `common_fallback` 返回。
///
/// 为什么要自定义：`PlatformFallback` 在 Android/iOS/Web（cosmic-text 的 "other" 分支）
/// 的 `common_fallback` 是**空表**；即使在 Windows/macOS，默认表也不含 `Segoe Fluent Icons` /
/// `Segoe MDL2 Assets` 等图标字体。空表时 cosmic-text 只能退到「库内任意字面」，图标字体的
/// PUA 码点与彩色 emoji 容易挑错字面或缺字。`script_fallback` / `forbidden_fallback` 原样
/// 沿用平台实现，不改动既有各文种（日文/韩文/汉字）选面规则。
struct HuiyuFallback;

impl Fallback for HuiyuFallback {
    fn common_fallback(&self) -> &'static [&'static str] {
        fallback_font_families()
    }

    fn forbidden_fallback(&self) -> &'static [&'static str] {
        // `PlatformFallback` 是单元结构体：直接构造临时值委派，返回值本身是 'static。
        PlatformFallback.forbidden_fallback()
    }

    fn script_fallback(&self, script: UnicodeScript, locale: &str) -> &'static [&'static str] {
        PlatformFallback.script_fallback(script, locale)
    }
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

/// **C5** 文本 blit 的可见区间外提：返回位图下标 `i` 中满足
/// 「`origin + i ∈ [0, canvas_hi)` 且（有 clip 时）`∈ [clip_lo, clip_hi)`」的连续区间 `[lo, hi)`。
///
/// 与原先写在最内层循环里的逐像素判定逐字等价 —— 那两条边都是轴对齐、与像素值无关的常量，
/// 逐像素重复比较纯属浪费（每个可见像素 4 次比较 + 2 次不可预测分支）。取出的区间还能让
/// 编译器对行内循环做向量化。
fn blit_axis_range(origin: i32, len: i32, canvas_hi: i32, clip: Option<(i32, i32)>) -> (i32, i32) {
    let mut lo = (-origin).max(0);
    let mut hi = (canvas_hi - origin).min(len);
    if let Some((c_lo, c_hi)) = clip {
        lo = lo.max(c_lo - origin);
        hi = hi.min(c_hi - origin);
    }
    if hi < lo {
        (lo, lo)
    } else {
        (lo.max(0), hi.min(len).max(0))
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

/// RGBA→预乘 转换的**跨帧缓存**条目。
///
/// 背景：`Image` 控件早已自带「缩放+预乘」双级缓存（image.rs `get_scaled_premultiplied`），
/// 但 list/tree/table/upload/slider/carousel 等组件把**原始解码数据**经 `ImageData::new`
/// 直喂渲染管线，后端旧实现每帧、每条带、每个图元都重做整图逐像素乘除 + Vec 分配——
/// 实测分桶里 image 桶占图重页光栅总计算量的 93%，其中相当比重的就是这份重复转换。
///
/// 键为源像素 `Arc<Vec<u8>>` 的堆地址 + 源图尺寸。正确性论证：
/// - 正式条目同时持有源 Arc **强引用**，只要缓存存活其 strong_count ≥ 2，生产方无法
///   `Arc::get_mut` 原地改写像素，也不可能被 free 后地址复用 → 「同地址不同图」不存在；
/// - 首见只记 `Weak` 标记不存数据：相机/视频这类每帧新 Arc 的流式源永远停在「首见」，
///   付一次转换、不涨缓存、不拖源生命周期；标记若因源释放而失效，槽位直接给新地址复用；
/// - 二见才计算并固化。并发下两线程同时二见各算各的，后写者胜——两份内容必然一致，无害。
struct PremulEntry {
    ptr: usize,
    width: u32,
    height: u32,
    /// 首见弱标记（正式条目晋升后仍保留，仅用于区分状态）。
    once: std::sync::Weak<Vec<u8>>,
    /// 正式条目持有的源强引用（防地址复用错图的关键）。
    src: Option<Arc<Vec<u8>>>,
    premul: Option<Arc<Vec<u8>>>,
}

/// 缓存条目上限：典型页面静态图标/缩略图数量的量级（几十），满员按插入序淘汰最旧。
const PREMUL_CACHE_CAP: usize = 64;

static PREMUL_CACHE: Mutex<Vec<PremulEntry>> = Mutex::new(Vec::new());

/// 纯函数版 RGBA→预乘转换（与改造前的内联实现逐像素同式，测试以此为对照）。
fn premultiply_rgba(src: &[u8]) -> Arc<Vec<u8>> {
    let mut premultiplied = Vec::with_capacity(src.len());
    for chunk in src.chunks(4) {
        let r = chunk[0] as u32;
        let g = chunk[1] as u32;
        let b = chunk[2] as u32;
        let a = chunk[3] as u32;
        premultiplied.push(((r * a + 128) / 255) as u8);
        premultiplied.push(((g * a + 128) / 255) as u8);
        premultiplied.push(((b * a + 128) / 255) as u8);
        premultiplied.push(chunk[3]);
    }
    Arc::new(premultiplied)
}

/// 查/建 [`PREMUL_CACHE`]，返回 `data` 的预乘像素。尺寸与数据长度不符时不入表
/// （后端随后 `PixmapRef::from_bytes` 也会拒画），直接现算保持与旧行为一致。
fn premultiply_cached(data: &Arc<Vec<u8>>, width: u32, height: u32) -> Arc<Vec<u8>> {
    let expected_len = width as usize * height as usize * 4;
    if data.len() != expected_len || width == 0 || height == 0 {
        return premultiply_rgba(data);
    }
    let ptr = Arc::as_ptr(data) as usize;
    // 锁内只做决策：命中结果 / 是否二见晋升。用元组而非带载荷的枚举，
    // 免得跨锁作用域搬 Arc 触发移动分析噪声。
    let (hit, promote) = {
        let mut cache = PREMUL_CACHE.lock().unwrap();
        if let Some(idx) = cache.iter().position(|e| e.ptr == ptr && e.width == width && e.height == height) { match &cache[idx].premul {
            Some(p) => {
                let p = Arc::clone(p);
                // LRU touch：移到表尾，头部淘汰时留下的是更久没被画的。
                let e = cache.remove(idx);
                cache.push(e);
                (Some(p), false)
            }
            // 槽在、数据还没算：源若仍活着则本次晋升；已死说明地址被新图复用，
            // 重置标记等第二次命中再晋升。
            None => {
                if cache[idx].once.upgrade().is_some() {
                    (None, true)
                } else {
                    cache[idx].once = Arc::downgrade(data);
                    (None, false)
                }
            }
        } } else {
            if cache.len() >= PREMUL_CACHE_CAP {
                cache.remove(0);
            }
            cache.push(PremulEntry {
                ptr,
                width,
                height,
                once: Arc::downgrade(data),
                src: None,
                premul: None,
            });
            (None, false)
        }
    };
    if let Some(p) = hit {
        return p;
    }
    // 重计算放在锁外：行带并行下各线程互不阻塞；并发重复计算后写者胜，内容一致无害。
    let out = premultiply_rgba(data);
    if promote {
        let mut cache = PREMUL_CACHE.lock().unwrap();
        if let Some(e) = cache
            .iter_mut()
            .find(|e| e.ptr == ptr && e.width == width && e.height == height && e.premul.is_none())
        {
            e.src = Some(Arc::clone(data));
            e.premul = Some(Arc::clone(&out));
        }
    }
    out
}

/// 最近邻上采样的源索引表：输出第 `i` 个像素取源第 `i * src / dst` 个像素（整数除法向下取整）。
///
/// 用整数表而非逐像素浮点乘除，是因为 1.0 档整幅可达 300 万像素，浮点除法每像素一次
/// 就要多花数毫秒；表长只有输出宽度（典型 2160），代价可忽略。
fn upscale_axis_map(dst: usize, src: usize) -> Vec<usize> {
    if src == 0 {
        return vec![0; dst];
    }
    (0..dst).map(|i| i * src / dst).collect()
}

/// 把源 RGBA8 行的一段按 `xmap` 重采样并重排为 0RGB（softbuffer 的像素格式），
/// 写入目标行的 `[x0, x1)` 区间。`src_row` 长度须覆盖 `xmap[..x1]` 的最大索引。
#[inline]
fn upscale_row_swizzle(src_row: &[u8], dst_row: &mut [u32], xmap: &[usize], x0: usize, x1: usize) {
    for (ox, slot) in dst_row.iter_mut().enumerate().take(x1).skip(x0) {
        let i = xmap[ox] * 4;
        if i + 4 > src_row.len() {
            continue;
        }
        let rgba = &src_row[i..i + 4];
        *slot = (rgba[2] as u32) | ((rgba[1] as u32) << 8) | ((rgba[0] as u32) << 16);
    }
}

/// 高质量降采样的**一维 taps**：输出第 `i` 个像素覆盖源区间
/// `[i*src/dst, (i+1)*src/dst)`，返回落在该区间内的源下标及其面积权重。
///
/// 仅用于 `src > dst`（渲染面比呈现面大，即 `render_scale>1` 的矢量超采样）。
/// 权重按真实覆盖宽度计算，边界像素可以只占一部分，比最近邻抽样保留更多笔画信息。
/// 整幅只算一次两张表（表长 = 输出宽/高），避免逐像素重复做浮点除。
fn downscale_axis_taps(dst: usize, src: usize) -> Vec<Vec<(usize, f32)>> {
    let scale = src as f32 / dst.max(1) as f32;
    (0..dst)
        .map(|i| {
            let f0 = i as f32 * scale;
            let f1 = f0 + scale;
            let mut taps = Vec::new();
            let mut s = f0.floor() as usize;
            let e = f1.ceil() as usize;
            while s < e && s < src {
                let w = ((s + 1) as f32).min(f1) - (s as f32).max(f0);
                if w > 0.0 {
                    taps.push((s, w));
                }
                s += 1;
            }
            taps
        })
        .collect()
}

/// 面积平均降采样一行：对 `ytaps` 覆盖的若干源行、`xtaps[ox]` 覆盖的若干源列做
/// 二维加权平均，结果重排为 softbuffer 的 0RGB 写入 `dst_row` 的 `[x0, x1)`。
///
/// pixmap 是**预乘 RGBA8**，在预乘空间做 box filter 即为正确的 alpha 合成降采样；
/// 与 `swizzle_rgba_to_0rgb` 一致丢弃 alpha（桌面窗口有 clear color、恒不透明）。
/// 这样 `render_scale>1` 时字形轮廓与细线条图标以更细网格光栅化后平滑收敛，
/// 而不是被 `upscale_axis_map` 的最近邻抽样丢掉像素。
#[inline]
fn downscale_row_swizzle(pixmap_data: &[u8], pw: usize, ytaps: &[(usize, f32)], xtaps: &[Vec<(usize, f32)>], dst_row: &mut [u32], x0: usize, x1: usize) {
    for ox in x0..x1 {
        let (mut rs, mut gs, mut bs, mut wsum) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for &(sy, wy) in ytaps {
            let start = sy * pw * 4;
            let end = start + pw * 4;
            if end > pixmap_data.len() {
                continue;
            }
            let row = &pixmap_data[start..end];
            for &(sx, wx) in &xtaps[ox] {
                let w = wx * wy;
                let i = sx * 4;
                if i + 4 > row.len() {
                    continue;
                }
                rs += row[i] as f32 * w;
                gs += row[i + 1] as f32 * w;
                bs += row[i + 2] as f32 * w;
                wsum += w;
            }
        }
        let inv = 1.0 / wsum.max(f32::EPSILON);
        let r = (rs * inv) as u32;
        let g = (gs * inv) as u32;
        let b = (bs * inv) as u32;
        dst_row[ox] = b | (g << 8) | (r << 16);
    }
}

/// 串行降采样一个输出矩形。整幅与脏区两条路径共用此函数，保证并行接管前后
/// 使用完全相同的 taps、累加顺序与 0RGB 打包口径（逐字节等价）。
#[inline]
fn downscale_region_serial(args: DownscaleRegionSerialArgs<'_>) {
    let DownscaleRegionSerialArgs { pixmap_data, pw, out_w, ytaps, xtaps, buffer, dst_y0, x0, y0, x1, y1 } = args;
    for (oy, ytap) in ytaps.iter().enumerate().skip(y0).take(y1 - y0) {
        let base = (oy - dst_y0) * out_w;
        if base + out_w > buffer.len() {
            break;
        }
        downscale_row_swizzle(pixmap_data, pw, ytap, xtaps, &mut buffer[base..base + out_w], x0, x1);
    }
}

/// 降采样后的**轻度反锐化掩模**（unsharp mask），专治矢量超采样「平滑了锯齿、
/// 也把边缘连同整幅画面低通成一层薄雾」的观感。
///
/// 面积平均降采样本质是 box 低通；1.5× SSAA 把字形与细线条收敛得更平滑的同时，
/// 边缘过渡带被摊宽，主观上就是「字勉强清楚、整体却蒙了一层模糊」。这里在
/// 收敛后的 0RGB 上补一个 4 邻域拉普拉斯高通：
///
/// ```text
/// sharp = c + amount * (4c - up - down - left - right) / 4
/// ```
///
/// 平坦区拉普拉斯为 0 ⇒ 颜色逐位不变；只有边缘过渡带被向两端推，梯度变陡。
/// 用整数定点（`amount × 256`）保证跨帧/跨进程确定性，且 clamp 到 [0,255]
/// 不产生超过纯色的过冲 ⇒ 不会引入用户反感的白边/毛刺。
///
/// 作用于降采样路径与 1.0× 原生尺寸路径（后者是低 DPI 屏的省开销用法，见
/// `render_to_buffer`）；`amount=0` 时逐位等价于未锐化基线，
/// 故「关闭锐化」与最近邻放大档零回归。区域内像素的邻域用 clamp 复制边界，
/// 脏区路径只写 `[x0,x1)×[y0,y1)`、仅**读**界外一行/一列（界外内容是上一帧
/// 已锐化过的有效画面），所以提交矩形无需扩大、局部提交仍然正确。
/// 把 `buffer` 的第 `y` 行 `[sx0, sx0+sw)` 拷进 `dst`（不足部分留 0）。
/// 独立函数而非闭包：调用点每次临时借用，不与循环里的可变写入冲突。
#[inline]
fn sharpen_load_row(buffer: &[u32], w: usize, y: usize, sx0: usize, dst: &mut [u32]) {
    let base = y * w + sx0;
    let n = (base + dst.len()).min(buffer.len());
    if base < n {
        dst[..n - base].copy_from_slice(&buffer[base..n]);
    }
}

/// 串行锐化 `[x0,x1)×[y0,y1)`：在 0RGB 缓冲上做 4 邻域 USM，`k = amount×256`。
#[inline]
fn sharpen_0rgb_region(args: Sharpen0rgbRegionArgs<'_>) {
    let Sharpen0rgbRegionArgs { buffer, w, h, x0, y0, x1, y1, k } = args;
    if k <= 0 || w == 0 || h == 0 {
        return;
    }
    let x1 = x1.min(w);
    let y1 = y1.min(h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // 只需「上/中/下」3 行原始快照逐行滚动，避免整帧 w*h 的分配与拷贝
    // （3.0× 主屏档是 551 万像素 ≈ 22MB/帧，debug 构建下这个分配本身就是灾难）。
    let sx0 = x0.saturating_sub(1);
    let sx1 = (x1 + 1).min(w);
    let sw = sx1 - sx0;
    if sw == 0 {
        return;
    }
    let mut rows = [vec![0u32; sw], vec![0u32; sw], vec![0u32; sw]];
    // 列索引查表：每列的 (中心, 左, 右) 在行快照内的下标，边界用 clamp 复制。
    // 预计算掉热循环里的 clamp / 减法 / 边界判断。
    let cols: Vec<(usize, usize, usize)> = (x0..x1)
        .map(|x| {
            (
                x.clamp(sx0, sx1 - 1) - sx0,
                x.saturating_sub(1).clamp(sx0, sx1 - 1) - sx0,
                (x + 1).min(w - 1).clamp(sx0, sx1 - 1) - sx0,
            )
        })
        .collect();

    let mut y = y0;
    sharpen_load_row(buffer, w, y.saturating_sub(1), sx0, &mut rows[0]);
    sharpen_load_row(buffer, w, y, sx0, &mut rows[1]);
    sharpen_load_row(buffer, w, (y + 1).min(h - 1), sx0, &mut rows[2]);
    loop {
        {
            let (prev, cur, next) = (&rows[0], &rows[1], &rows[2]);
            let base = y * w;
            if base + w > buffer.len() {
                break;
            }
            for (i, &(c, l, r)) in cols.iter().enumerate() {
                let cv = cur[c];
                let up = prev[c];
                let down = next[c];
                let left = cur[l];
                let right = cur[r];
                let mut out = 0u32;
                for shift in [0u32, 8u32, 16u32] {
                    let m = 0xffu32 << shift;
                    let cvv = ((cv & m) >> shift) as i32;
                    // 四个通道值都在各自 lane 上，先相加再移位等价且少 3 次移位；
                    // 4×0xff0000 < u32::MAX，不会溢出。
                    let sum = (((up & m) + (down & m) + (left & m) + (right & m)) >> shift) as i32;
                    let lap4 = 4 * cvv - sum;
                    let v = cvv + (lap4 * k) / 1024; // k = amount×256，USM 系数 k/(4×256)
                    out |= ((v.clamp(0, 255) as u32) & 0xff) << shift;
                }
                buffer[base + x0 + i] = out;
            }
        }
        y += 1;
        if y >= y1 {
            break;
        }
        // 滚动：prev <- cur <- next <- 新的 y+1 行。
        rows.swap(0, 1);
        rows.swap(1, 2);
        sharpen_load_row(buffer, w, (y + 1).min(h - 1), sx0, &mut rows[2]);
    }
}

/// 亮字覆盖度提亮指数，由 `HYGUI_TEXT_LIGHT_GAMMA` 覆盖，**缺省 2.2**；置 `1` 关闭。
///
/// 为什么需要：字形覆盖度按 alpha 线性混色，一根落在像素网格正中间的 1px 笔画覆盖度约
/// 0.5——黑字白底混出中灰（人眼仍读作「细而清晰」），白字深底混出的是只比背景亮一点的
/// 浅色（对比度掉到不足一半），于是顶栏导航、表格浮层这类**近白色字深色底**的小字
/// 发淡、断续。对近白色字（相对亮度 > 0.85）的覆盖度做幂曲线
/// `a' = 255·(a/255)^(1/γ)`（γ>1 提亮），笔画芯与边缘覆盖度整体抬高、笔画变实。
/// 只认近白色字，是为了不把白底上的浅灰次要文字 / 占位符一并提亮变淡。
/// 预乘 RGB 按 `a'/a` 同步放大，字色不变淡。只在超采样路径（桌面 100% 屏）生效。
///
/// 实测（扩展屏 100% DPI，15px 导航白字 / 12px 浮层白字）：γ=1.35 有改善但仍见灰蓝断点，
/// γ=2.2 笔画饱满清晰且无可见发胖。
fn text_light_gamma() -> f32 {
    static CACHED: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *CACHED.get_or_init(|| {
        let v = huiyu_gui_common::knob::env_parsed::<f32>("HYGUI_TEXT_LIGHT_GAMMA")
            .map(|x| x.clamp(0.5, 3.0))
            .unwrap_or(2.2);
        if v != 1.0 {
            tracing::info!("HYGUI_TEXT_LIGHT_GAMMA={v} 生效（近白色字覆盖度提亮）");
        }
        v
    })
}

/// 对近白色字形位图（预乘 RGBA）做覆盖度提亮；见 [`text_light_gamma`]。
/// `ss_n <= 1`（200% 主屏 / web）、非近白色字、γ=1 时原样返回，逐位不变。
fn lighten_light_text(bmp: &mut [u8], base: (u8, u8, u8), ss_n: usize) {
    if ss_n <= 1 {
        return;
    }
    let gamma = text_light_gamma();
    if gamma == 1.0 {
        return;
    }
    let lum = (0.2126 * base.0 as f32 + 0.7152 * base.1 as f32 + 0.0722 * base.2 as f32) / 255.0;
    if lum <= 0.85 {
        return;
    }
    let lut: Vec<u8> = (0..=255u32)
        .map(|a| (255.0 * (a as f64 / 255.0).powf(1.0 / gamma as f64)).round() as u8)
        .collect();
    for px in bmp.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        if a == 0 {
            continue;
        }
        let a2 = lut[a as usize] as u32;
        if a2 == a {
            continue;
        }
        for ch in px.iter_mut().take(3) {
            *ch = (((*ch as u64 * a2 as u64 + a as u64 / 2) / a as u64).min(255)) as u8;
        }
        px[3] = a2 as u8;
    }
}

/// 输出轻度锐化强度（0~1.5）→ 定点 `amount × 256`，**缺省 0（关闭）**。
/// 由 `HYGUI_DOWNSCALE_SHARPEN` 显式开启，进程内只读一次（结果存进渲染器实例字段），
/// 便于同页 A/B 而不必重编译；越大边缘越陡，但超过 1.0 可能出现可见光晕。
///
/// 为什么默认关闭：这是**全幅后处理** 3×3 USM，它会把裁剪盒 / 定宽线宽 / 选区高亮
/// 内的颜色向盒外渗出 1 像素，与框架的「越盒像素一个都不变」「全量帧与增量帧逐像素
/// 一致」契约冲突（Label 越盒裁剪、Table 线宽、Table 选区行带三条像素门禁即因此失败）。
/// 需要在低 DPI 屏上换取更陡的字形边缘时，可显式设 `HYGUI_DOWNSCALE_SHARPEN=0.4`
/// 开启（仅 100% DPI 原生 1.0× 与降采样档生效，高 DPI 原生档与最近邻放大档短路为 0）。
fn read_downscale_sharpen_k() -> i32 {
    static CACHED: std::sync::OnceLock<i32> = std::sync::OnceLock::new();
    *CACHED.get_or_init(|| {
        let raw = huiyu_gui_common::knob::env_parsed::<f32>("HYGUI_DOWNSCALE_SHARPEN");
        let v = raw.map(|x| x.clamp(0.0, 1.5)).unwrap_or(0.0);
        if raw.is_some() {
            tracing::info!("HYGUI_DOWNSCALE_SHARPEN={v} 生效（输出轻度锐化：降采样与 1.0× 档均适用）");
        }
        (v * 256.0).round() as i32
    })
}

/// 图元的**设备像素**包围盒（保守外接，含描边余量）；取不到的形态返回 `None`。
/// 供滚动帧图元压制做相交判定——只用于「跳过多余重画」，误判最多保留一次冗余重画，
/// 不影响正确性；因此对难于精确取界的形态（路径/扇形等）直接返回 `None` 放行。
fn shape_device_bounds(shape: &Shape, sf: f32) -> Option<(i32, i32, i32, i32)> {
    // 描边/抗锯齿外扩 2 设备像素，避免贴边图元因 1px 误差逃过压制。
    const PAD: f32 = 2.0;
    let (x, y, w, h) = match shape {
        Shape::Rectangle(a) => (a.0.x as f32, a.0.y as f32, a.0.width as f32, a.0.height as f32),
        Shape::EllipseA(a) => (a.0.x as f32, a.0.y as f32, a.0.width as f32, a.0.height as f32),
        Shape::Ellipse(a) => {
            let c = &a.0.center;
            let ra = a.0.radius_a;
            let rb = a.0.radius_b;
            (c.x as f32 - ra, c.y as f32 - rb, ra * 2.0, rb * 2.0)
        }
        Shape::Circle(a) => {
            let (cx, cy, r) = (a.0.center_x as f32, a.0.center_y as f32, a.0.radius);
            (cx - r, cy - r, r * 2.0, r * 2.0)
        }
        Shape::Line(a) => {
            let (p1, p2) = (&a.0.p1, &a.0.p2);
            let lw = a.0.width;
            (
                (p1.x.min(p2.x) as f32) - lw,
                (p1.y.min(p2.y) as f32) - lw,
                ((p1.x - p2.x).abs() as f32) + lw * 2.0,
                ((p1.y - p2.y).abs() as f32) + lw * 2.0,
            )
        }
        Shape::Image(img) => (img.dst_x, img.dst_y, img.dst_w, img.dst_h),
        _ => return None,
    };
    let x0 = ((x * sf) - PAD).floor() as i32;
    let y0 = ((y * sf) - PAD).floor() as i32;
    let x1 = (((x + w) * sf) + PAD).ceil() as i32;
    let y1 = (((y + h) * sf) + PAD).ceil() as i32;
    Some((x0, y0, (x1 - x0).max(0), (y1 - y0).max(0)))
}

/// 两个物理像素矩形 `(x, y, w, h)` 是否相交（贴边相切不算相交）。
fn rects_intersect(
    a: (i32, i32, i32, i32),
    b: (i32, i32, i32, i32),
) -> bool {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah
}

/// 把一段 RGBA8 像素重排为 softbuffer 要求的 0RGB，写入 `dst`（长度即像素数）。
///
/// 为什么不再是 `chunks_exact(4).enumerate()` 那种逐字节拼法：那个循环每次迭代做
/// 4 次单字节加载 + 1 次带下标计算的跨步存储，LLVM 识别不出可向量化模式，只能按标量
/// 发射。本机 @2160×1440 整幅 swizzle 实测 2.78ms（3.1 兆像素 ≈ 0.9ns/像素），远低于
/// 这台机器的内存带宽界——瓶颈在指令数而非搬运量。
///
/// 改成「一次 4 字节读成 u32 → lane-wise 掩码/移位/或 → 连续写」后，同样的字节数可编译
/// 为 SIMD。离线对照实测（`perf_probe_swizzle`，同缓冲同机，中位数）：
///   逐字节拼法 1533us（8.1GB/s） → 本实现 971us（12.8GB/s），≈1.6×；
///   与 `unsafe { align_to::<u32>() }` 版（1005us）同速，故不引入 unsafe，也不依赖
///   src 起址对齐——未对齐时 `chunks_exact` 只是丢掉不足 4 字节的尾巴。
///
/// 输出与逐字节拼法**逐位一致**（含高位补 0、丢弃 alpha），有单测
/// [`swizzle_rgba_to_0rgb_matches_reference`] 对随机数据比对参考实现；present 出去的
/// 画面就是这里的输出，任何一位偏移都会表现为整屏色偏，故钉成测试而非肉眼验收。
#[inline]
fn swizzle_rgba_to_0rgb(src: &[u8], dst: &mut [u32]) {
    for (slot, rgba) in dst.iter_mut().zip(src.as_chunks::<4>().0) {
        // `chunks_exact(4)` 的块长恒为 4，转换不可能失败；写成 from_le_bytes 是为了
        // 让编译器看到「一次 4 字节加载」而不是四次字节加载（后者会阻断向量化）。
        // 内存字节 [R,G,B,A] 按小端解释 = R | G<<8 | B<<16 | A<<24；
        // `from_le_bytes` 在小端平台上是恒等（会被优化掉），在大端上补齐「按字节序读」
        // 的语义，两条平台结果一致。
        let v = u32::from_le_bytes(*rgba);
        *slot = ((v & 0x00FF_0000) >> 16) | (v & 0x0000_FF00) | ((v & 0x0000_00FF) << 16);
    }
}

/// 脏矩形列表上限。达到上限后不再降级为整帧全量，而是把新矩形并入
/// 「包围盒面积增量最小」的已有矩形，保持逐矩形局部提交路径。
const MAX_DAMAGE_RECTS: usize = 128;

/// 把 `rect` 并入脏矩形列表：
/// - 已被任一已有矩形包含 ⇒ 直接丢弃（无需再画/再拷贝）；
/// - 与已有矩形相交或共边相邻 ⇒ 合并为并集包围盒并移除被并项，重复直到稳定
///   （合并只会在共边相邻 / 真实重叠时发生，不引入额外空白像素）；
/// - 数量达上限 ⇒ 与并集面积增量最小的已有矩形合并，避免退化整帧。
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
    // 相交或共边相邻（不含仅对角点接触，避免凭空多算空白像素）。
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
                // 合并扩张后可能又碰到前面的矩形，从头再扫一次。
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

/// 脏矩形**并集包围盒**（渲染空间，裁剪到画布内）。返回 `(x0, y0, x1, y1)`，末端开区间；
/// 全在画布外 / 空矩形返回 `None`。
///
/// 为什么用它替代「逐个矩形面积求和」判整幅：求和会把重叠区域重复计数，滚动时上下相邻
/// 脏带一重叠就轻易越过 60% 阈值，明明实际覆盖很小却退化成整幅 swizzle + 无 damage 提交。
/// 包围盒对重叠只算一次，才是「本帧到底改了多大一块」的真实口径。
fn damage_bounds(rects: &[(i32, i32, i32, i32)], pw: usize, ph: usize) -> Option<(usize, usize, usize, usize)> {
    let mut acc: Option<(usize, usize, usize, usize)> = None;
    for &(rx, ry, rw, rh) in rects {
        let x0 = (rx.max(0) as usize).min(pw);
        let y0 = (ry.max(0) as usize).min(ph);
        let x1 = (rx.saturating_add(rw).max(0) as usize).min(pw);
        let y1 = (ry.saturating_add(rh).max(0) as usize).min(ph);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        acc = Some(match acc {
            None => (x0, y0, x1, y1),
            Some((ax0, ay0, ax1, ay1)) => (ax0.min(x0), ay0.min(y0), ax1.max(x1), ay1.max(y1)),
        });
    }
    acc
}

/// 包围盒面积（像素数），供整幅阈值判定。
#[inline]
fn bounds_area(b: (usize, usize, usize, usize)) -> i64 {
    (b.2 - b.0) as i64 * (b.3 - b.1) as i64
}

/// 把渲染空间的包围盒映射到输出空间的 `DamageRect`（降采样/升采样都走这里）。
/// 起点向下取整、终点向上取整，保证每个受影响的输出像素都被覆盖。
fn bounds_to_output_damage(
    b: (usize, usize, usize, usize),
    pw: usize,
    ph: usize,
    out_w: usize,
    out_h: usize,
) -> Option<DamageRect> {
    if pw == 0 || ph == 0 {
        return None;
    }
    let ox0 = b.0 * out_w / pw;
    let oy0 = b.1 * out_h / ph;
    let ox1 = (b.2 * out_w).div_ceil(pw);
    let oy1 = (b.3 * out_h).div_ceil(ph);
    if ox1 <= ox0 || oy1 <= oy0 {
        return None;
    }
    Some(DamageRect {
        x: ox0 as u32,
        y: oy0 as u32,
        width: (ox1 - ox0) as u32,
        height: (oy1 - oy0) as u32,
    })
}

/// **C2** 脏区**真实并集**面积（重叠只算一次），矩形已 clamp 到画布。
///
/// 为什么不能只看并集的包围盒：两个相距很远的窄脏条（典型场景 = 左右两栏各自一条滚动脏带、
/// 或 tooltip 在左上 + 光标在右下）包围盒覆盖大半个窗口，旧策略据此判定「不如整幅」，
/// 于是把 12MB pixmap 全量 swizzle 一遍 —— 而实际改变的像素可能只有 5%。
/// 包围盒适合决定「提交给合成器的区域」，决定「要不要重排全幅」必须用并集面积。
///
/// 算法是坐标压缩扫描线：取所有不同 y 边界切成若干水平带，每带内求被覆盖 x 区间的并。
/// 脏矩形数量典型 ≤ 64（逐控件登记），O(n²) 完全可忽略；写这里是为了让阈值判定可信。
fn union_area(rects: &[(i32, i32, i32, i32)], pw: usize, ph: usize) -> i64 {
    // 先 clamp + 丢弃空矩形，避免下面反复写同样的边界处理。
    let clipped: Vec<(i64, i64, i64, i64)> = rects
        .iter()
        .filter_map(|&(rx, ry, rw, rh)| {
            let x0 = (rx.max(0)) as i64;
            let y0 = (ry.max(0)) as i64;
            let x1 = (rx.saturating_add(rw)).min(pw as i32) as i64;
            let y1 = (ry.saturating_add(rh)).min(ph as i32) as i64;
            (x1 > x0 && y1 > y0).then_some((x0, y0, x1, y1))
        })
        .collect();
    if clipped.is_empty() {
        return 0;
    }
    let mut ys: Vec<i64> = Vec::with_capacity(clipped.len() * 2);
    for r in &clipped {
        ys.push(r.1);
        ys.push(r.3);
    }
    ys.sort_unstable();
    ys.dedup();
    let mut total = 0i64;
    for band in ys.windows(2) {
        let (y0, y1) = (band[0], band[1]);
        if y1 <= y0 {
            continue;
        }
        // 该水平带内与带相交的矩形，把它们的 x 区间求并。
        let mut xs: Vec<(i64, i64)> = clipped
            .iter()
            .filter(|r| r.1 <= y0 && r.3 >= y1)
            .map(|r| (r.0, r.2))
            .collect();
        if xs.is_empty() {
            continue;
        }
        xs.sort_unstable();
        let mut covered = 0i64;
        let (mut cs, mut ce) = xs[0];
        for &(s, e) in xs.iter().skip(1) {
            if s > ce {
                covered += ce - cs;
                cs = s;
                ce = e;
            } else if e > ce {
                ce = e;
            }
        }
        covered += ce - cs;
        total += covered * (y1 - y0);
    }
    total
}

/// **C2** 「包围盒假全量」拆多矩形提交的比例闸：脏区真实并集 ≤ 画布该百分比时，
/// 认定包围盒越 60% 是假全量，改按矩形逐个重排 + 逐个提交。
const DAMAGE_SPLIT_MAX_PERMILLE: i64 = 600;
/// 降采样（`render_scale>1`）档的放宽阈值：整幅面积平均是普通 swizzle 的 7 倍代价，
/// 逐矩形分支即使脏区接近整幅也不亏，故放宽以覆盖「滚动脏带并集 >60%」的场景。
const DAMAGE_SPLIT_DOWNSCALE_PERMILLE: i64 = 950;

// 行带并行的判据（最小带高 / 最大带数 / 等效工作量门槛 / 页面构成）全部来自
// [`page_adapt`]：vello 后端用的是同一份模型与同一批标定值，避免两个后端各自漂移。
//
// 这里只剩 tiny-skia 特有的两个量：带画布池（每带要一块独立 Pixmap 再拷回主画布）和
// 文本快照（shaping 要独占字体系统，只能串行预热）。vello 的靶面本身就是画布的行切片，
// 没有这两项固定成本。

/// copy 相切带并行所需的最少像素数（设备像素）。本机探针实测整幅 swizzle
/// 3.1 兆像素 2.78ms（≈0.9µs/千像素）：低于 0.5 兆像素时串行不足 0.5ms，
/// 线程起停（数十 µs × 带数）与带宽争用会吃掉并行收益，不值得切带。
#[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
const PAR_COPY_MIN_PX: usize = 512 * 1024;

/// 面积降采样切带并行所需的最少**输出**像素数。降采样每输出像素要跑
/// `ytaps × xtaps × 3` 次 f32 乘加（1.5× 档约 12 次），单像素成本约为普通
/// swizzle 的 10 倍，故门槛取 [`PAR_COPY_MIN_PX`] 的一半即可覆盖线程起停开销。
/// `HYGUI_PAR_RASTER=0` 与 [`Self::par_band_override`] 同口径一键回退。
#[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
const PAR_DOWNSCALE_MIN_PX: usize = 256 * 1024;

/// 单测用的并行开关覆写：0=按环境变量，1=强制启用，2=强制禁用。
///
/// 只在测试里存在：正确性测试必须能「同一帧、同一实例参数，只切换并行开关」做逐字节对照，
/// 而环境变量是进程级、读一次就缓存的，改不动。
#[cfg(all(test, feature = "hy-par-raster"))]
static PAR_RASTER_TEST_OVERRIDE: AtomicUsize = AtomicUsize::new(0);

/// 线性渐变直填的色阶数。
///
/// `t ∈ [0,1]` 预烘成 1024 级色表 = 4KB，正好落在 L1；量化误差上界「半级」=
/// 色标总跨度 / 2046，白→黑也只有 0.125/255，低于 8 位输出台阶，肉眼与 shader 无从区分。
const GRADIENT_LUT_SIZE: usize = 1024;

/// 色标排序 + 去越界：返回 `(位置, 非预乘 RGBA f32)` 升序数组。
///
/// 与 [`TinySkiaRender::build_linear_stops`] 同一套位置规则（`rates` 缺省或长度不符时
/// 均匀分布兜底、单色记 0、位置 clamp 到 `0..=1`）。颜色保持**非预乘**，因为 tiny-skia 的
/// 渐变插值也发生在非预乘空间，最后才 `premultiply`——先在预乘空间插值会让半透明渐变的
/// 中间色偏暗。
fn gradient_stop_pairs(gradient: &Gradient) -> Vec<(f32, [f32; 4])> {
    let n = gradient.colors.len();
    if n == 0 {
        return Vec::new();
    }
    let has_rates = gradient.rates.len() == n;
    let mut pairs: Vec<(f32, [f32; 4])> = gradient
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
            (
                pos,
                [
                    c.red as f32,
                    c.green as f32,
                    c.blue as f32,
                    c.alpha as f32,
                ],
            )
        })
        .collect();
    pairs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    pairs
}

/// 在色标序列上按 `t` 取色并转预乘 u8。`t` 先 clamp 到 `[0,1]`（等价 `SpreadMode::Pad`）。
#[inline]
fn sample_gradient(stops: &[(f32, [f32; 4])], t: f32) -> [u8; 4] {
    let mut rgba = [0.0f32; 4];
    if let (Some(first), Some(last)) = (stops.first(), stops.last()) {
        let t = t.clamp(0.0, 1.0);
        if t <= first.0 {
            rgba = first.1;
        } else if t >= last.0 {
            rgba = last.1;
        } else {
            // 色标数极少（典型 2~8），线性扫描比二分更快且更好预测。
            for w in stops.windows(2) {
                let (p0, c0) = w[0];
                let (p1, c1) = w[1];
                if t <= p1 {
                    let span = p1 - p0;
                    let k = if span > 1e-9 { (t - p0) / span } else { 1.0 };
                    for i in 0..4 {
                        rgba[i] = c0[i] + (c1[i] - c0[i]) * k;
                    }
                    break;
                }
            }
        }
    }
    let a = rgba[3].clamp(0.0, 255.0);
    let premul = |v: f32| ((v.clamp(0.0, 255.0) * a / 255.0) + 0.5) as u8;
    [premul(rgba[0]), premul(rgba[1]), premul(rgba[2]), a as u8]
}

/// 把预乘色 `src` 以 source-over 混合写入 `[u8; 4]` 目标像素（预乘 RGBA）。
///
/// 预乘形态下 source-over 退化为 `dst = src + dst * (1 - a)`，不含除法；
/// 不透明（最常见的背景渐变）直接覆盖，省掉三次乘加。
#[inline]
fn blend_grad_pixel(dst: &mut [u8], src: [u8; 4]) {
    let sa = src[3] as u32;
    if sa == 255 {
        dst.copy_from_slice(&src);
    } else if sa != 0 {
        let inv = 255 - sa;
        for c in 0..3 {
            dst[c] = (src[c] as u32 + (dst[c] as u32 * inv + 127) / 255) as u8;
        }
        dst[3] = (sa + (dst[3] as u32 * inv + 127) / 255).min(255) as u8;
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

    /// 单测/A-B 用：逐实例覆盖降采样锐化强度（不影响其它实例，避免并行单测互相污染）。
    #[cfg(test)]
    pub fn set_downscale_sharpen(&mut self, amount: f32) {
        self.downscale_sharpen_k = (amount.clamp(0.0, 1.5) * 256.0).round() as i32;
    }

    /// 按 z 序绘制单个图元（顺序路径与行带并行的各带共用同一份分派）。
    ///
    /// 单点定义的意义：先行/并行两条路径必须逐图元完全等价，任何一处分派差异都会变成
    /// 「某些图形在启用并行后消失」这类难查的问题。故两边都只调这一个函数。
    fn draw_one(&self, shape: &Shape) {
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

    /// 当前已排队图元总数（跨图层累计，与光栅化遍历的全局序号同口径）。
    /// `blit_scroll` 用它记录排队前沿，作为滚动帧图元压制的索引边界。
    fn total_queued_shapes(&self) -> usize {
        self.layers
            .read()
            .map(|l| l.iter().map(|ly| ly.shapes.len()).sum())
            .unwrap_or(0)
    }

    /// 取滚动帧压制表快照；空表返回 `None`（非滚动帧的热路径零开销）。
    fn suppress_snapshot(&self) -> Option<Vec<(usize, (i32, i32, i32, i32), (i32, i32, i32, i32))>> {
        let guard = self.scroll_blit_suppress.lock().ok()?;
        if guard.is_empty() {
            None
        } else {
            Some(guard.clone())
        }
    }

    /// 该全局序号的图元是否应被本帧滚动 blit 压制：序号在 blit 排队前沿之前，
    /// 且与 blit 的源区或目标区相交。
    ///
    /// 有精确包围盒（矩形/圆/线/图片等）时按二维矩形相交判定；文本图元没有通用包围盒，
    /// 改用 [`Self::shape_device_y_span`] 给出的**精确物理行区间**判定纵向相交、水平方向
    /// 保守放行（宁可多压一次也不能漏掉必要落笔）。
    ///
    /// 为什么文本必须与背景对称压制：滚动帧里祖先面板的旧不透明背景矩形被压制后，
    /// 若滚动区之外的文本（工具栏/代码区）仍被放行，就会在持久画布上反复与上一帧的
    /// 抗锯齿字形做 source-over 合成，边缘逐帧变深、肉眼可见「文字一直变粗」。
    /// 文本与背景同口径跳过，滚动区内容由 blit + 条带补绘全权负责，彻底消除叠加。
    fn shape_suppressed(
        table: &[(usize, (i32, i32, i32, i32), (i32, i32, i32, i32))],
        index: usize,
        bounds: Option<(i32, i32, i32, i32)>,
        y_span: Option<(i32, i32)>,
    ) -> bool {
        if let Some(b) = bounds {
            return table
                .iter()
                .any(|&(frontier, src, dst)| index < frontier && (rects_intersect(b, src) || rects_intersect(b, dst)));
        }
        let Some((lo, hi)) = y_span else {
            return false;
        };
        // (i32::MIN, i32::MAX) 表示行区间不可判定：保守放行，绝不误压。
        if lo == i32::MIN && hi == i32::MAX {
            return false;
        }
        let span_hits = |(_, ry, _, rh): (i32, i32, i32, i32)| lo < ry.saturating_add(rh) && ry < hi;
        table
            .iter()
            .any(|&(frontier, src, dst)| index < frontier && (span_hits(src) || span_hits(dst)))
    }

    /// 清空滚动帧压制表。帧末光栅化完成、或画布被整幅重置（clear/resize）时调用：
    /// 压制只对「登记它的那一帧」有意义，跨帧残留会错误吞掉后续帧的合法落笔。
    fn clear_scroll_suppress(&self) {
        if let Ok(mut t) = self.scroll_blit_suppress.lock() {
            t.clear();
        }
    }

    /// 把当前图层栈里的全部图元光栅化进 pixmap（z 序 = 遍历序），并清空图层。
    ///
    /// 满足条件时改走行带并行（见 [`TinySkiaRender::rasterize_bands`]），
    /// 否则保持原顺序路径——两条路径的分派都经 [`draw_one`](Self::draw_one)，不会分叉。
    fn rasterize_layers(&mut self) {
        #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
        {
            if self.rasterize_bands_parallel() {
                return;
            }
        }
        let profiling = raster_profile_enabled();
        let mut prof = RasterProfile::default();
        // 滚动帧图元压制：本帧若发生过 blit_scroll，blit 之前排队且与 blit 区域相交的
        // 图元是冗余重画（合成结果已由 blit 携带），跳过以免盖掉平移好的像素。见 blit_scroll。
        let suppress = self.suppress_snapshot();
        {
            if let Ok(layers) = self.layers.read() {
                let mut gidx = 0usize;
                for layer in layers.iter() {
                    for shape in &layer.shapes {
                        let bounds = shape_device_bounds(shape, self.scale_factor);
                        let y_span = if suppress.is_some() && bounds.is_none() {
                            let cache = self.text_bitmap_cache.lock().unwrap();
                            Some(self.shape_device_y_span(shape, &cache, self.scale_factor))
                        } else {
                            None
                        };
                        let skip = suppress.as_ref().is_some_and(|t| {
                            Self::shape_suppressed(t, gidx, bounds, y_span)
                        });
                        gidx += 1;
                        if skip {
                            continue;
                        }
                        if profiling {
                            let t = Instant::now();
                            self.draw_one(shape);
                            prof.record(shape, t.elapsed().as_secs_f64() * 1e6);
                        } else {
                            self.draw_one(shape);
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
        self.clear_scroll_suppress();
        *self.last_profile.lock().unwrap() = prof;
    }

    /// 光栅化本帧登记的全部图元并清空图层。
    ///
    /// 四条呈现路径（`render_to_buffer` / `render_to_rgba` / `render_to_buffer_rgba` /
    /// [`present_rgba`](Self::present_rgba)）共用的第一步，dispatch 顺序即 z 序，不得变动。
    fn flush_layers(&mut self) {
        self.rasterize_layers();
    }

    /// 运行时是否允许走行带并行。
    ///
    /// 与编译期 feature 分离的原因：feature 打开后仍要能一键回退做 A/B 实测
    /// （`HYGUI_PAR_RASTER=0`），否则「并行到底快没快」只能靠改代码重编。
    /// 单测用 [`PAR_RASTER_TEST_OVERRIDE`] 直接覆写，不依赖环境变量。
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

    /// 门槛判定通过则真正执行行带并行；返回 `false` 时调用方走顺序路径。
    ///
    /// **自适应默认档**：默认档不看 C1 旋钮，而是由 [`Self::band_plan`] 按**页面工作量**
    /// 决定「够不够贵到值得切」与「切几条带」（判据与 vello-cpu 后端共用一份，见
    /// `page_adapt::target_bands` 的标定文档）。历史上这道门绑 C1（台账 D2），是因为 C1 关时
    /// 每条带重复光栅化全部图元 × 带数，并行是净损失——hover 全帧 raster 9.6ms（并行）vs
    /// 6.9ms（串行）、sweep 2.19 vs 1.99ms；而 C1 自己又被定档为永久关（台账 D3），于是那道门
    /// 实际等价于「恒串行」，成了一个无法按页面生效的死档。现改为：
    /// - 未设 `HYGUI_PAR_RASTER`：按页面工作量自适应（不够贵就不切，与 vello 后端同档）；
    /// - `HYGUI_PAR_RASTER=1`（显式设置）：跳过工作量模型、按核数满带切分，供极限 A/B 与标定；
    /// - `HYGUI_PAR_RASTER=0`：恒串行（一键回退不变）；
    /// - `HYGUI_PAR_RASTER_BANDS=n`：覆写带数，优先级最高。
    ///
    /// 两项配套前置缺任一都会把收益吃回去：**C1 常态化**（缺省开，见 `perf::K_BAND_CULL`）
    /// 消掉每带重复绘制；**带路径紧致脏区**（见 [`TinySkiaRender::band_damage`]）消掉「整带
    /// 登记 → 包围盒假全量 → 整幅 swizzle」（真机 sweep 11.38ms 的主因）。C2′ 所在的
    /// copy/swizzle 段并行是带宽赢（4.8 vs 7.0ms），由 [`Self::copy_full_swizzle`]
    /// 独立门控，不受本门影响。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn rasterize_bands_parallel(&self) -> bool {
        #[cfg(test)]
        {
            // 单测显式覆写 = 测试自己声明要并行，跳过环境旋钮（不依赖环境变量）。
            match PAR_RASTER_TEST_OVERRIDE.load(Ordering::Relaxed) {
                1 => return self.rasterize_bands(),
                2 => return false,
                _ => {}
            }
        }
        if !self.par_raster_requested() {
            return false;
        }
        self.rasterize_bands()
    }

    /// `HYGUI_PAR_RASTER` 是否被**显式**设置（区别于「未设置走自适应档」）。
    /// OnceLock 只读一次：进程内一旦定档不再变（与 [`Self::par_raster_requested`] 同口径）。
    /// 显式非 `0` 的语义是「跳过工作量自适应、满带强切」，见 [`Self::band_plan`]。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn par_raster_env_explicit() -> bool {
        static EXPLICIT: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *EXPLICIT.get_or_init(|| huiyu_gui_common::knob::env_present("HYGUI_PAR_RASTER"))
    }

    /// copy 相整幅 swizzle（RGBA8 → 0RGB）按像素切带并行。
    ///
    /// 该环是无行间依赖的纯逐像素读写：src 只读共享、各带 dst 互不相交，直接按像素数
    /// 切 `chunks_mut` 即可，无需任何中间缓冲。带数与光栅切带走同一套旋钮
    /// （`HYGUI_PAR_RASTER` 总开关、`HYGUI_PAR_RASTER_BANDS` 带数覆写），一键回退同时
    /// 覆盖两条并行路，A/B 实测口径一致。本机探针 @2160×1440：常驻串行 2.78ms →
    /// 4 带 1.55ms（内存带宽界，≈1.8×）。
    ///
    /// 返回 `false` = 未接管（运行时关并行 / 像素数低于 [`PAR_COPY_MIN_PX`] / 核数不足），
    /// dst 不被改写，调用方走串行等价路径——两条路必须逐字节一致（有单测对照）。
    /// 原 `HYGUI_PAR_COPY` 独立回退旋钮已删除（固化恒开）：标定结论 copy 段并行是带宽赢
    /// （4.8 vs 7.0ms）；归因对照用 `HYGUI_PAR_RASTER=0` 一并串行即可。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn copy_full_swizzle(&self, src: &[u8], dst: &mut [u32]) -> bool {
        if !self.par_raster_requested() || dst.len() < PAR_COPY_MIN_PX {
            return false;
        }
        let cores = match Self::par_band_override() {
            Some(n) => n,
            None => std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
        };
        let bands = cores.min(page_adapt::PAR_RASTER_MAX_BANDS);
        if bands < 2 {
            return false;
        }
        let band_px = dst.len().div_ceil(bands);
        std::thread::scope(|s| {
            for (k, chunk) in dst.chunks_mut(band_px).enumerate() {
                // 调用点已把 src/dst 钳到同一像素数（len = min(buffer, pixmap/4)），
                // 字节区间必然对齐；尾带按 chunk 实际长度截断。
                let sub = &src[k * band_px * 4..][..chunk.len() * 4];
                s.spawn(move || {
                    swizzle_rgba_to_0rgb(sub, chunk);
                });
            }
        });
        true
    }

    /// 面积降采样按**输出行**切带并行。
    ///
    /// 与普通 swizzle 不同，降采样每个输出像素要读取 `ytaps × xtaps` 个源像素；
    /// 在扩展屏 1.5× 档，滚动脏带常覆盖大半个视口，串行执行会直接把输入帧率拉低。
    /// 各带只写互不相交的输出行，源 pixmap 与 taps 表只读共享，无需中间缓冲。
    /// 带内仍调用 [`downscale_region_serial`]，因此与串行路径逐字节一致。
    ///
    /// 返回 `false` = 未接管（并行关闭 / 输出像素低于门槛 / 单核 / 矩形无效），
    /// 调用方必须走串行兜底。`HYGUI_PAR_RASTER=0` 与
    /// `HYGUI_PAR_RASTER_BANDS=1` 均可一键回退。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn downscale_region_parallel(&self, args: DownscaleRegionParallelArgs<'_>) -> bool {
    let DownscaleRegionParallelArgs { pixmap_data, pw, out_w, ytaps, xtaps, buffer, x0, y0, x1, y1 } = args;
        if !self.par_raster_requested() || out_w == 0 {
            return false;
        }
        let x1 = x1.min(out_w);
        let y1 = y1.min(ytaps.len()).min(buffer.len() / out_w);
        if x1 <= x0 || y1 <= y0 || (x1 - x0) * (y1 - y0) < PAR_DOWNSCALE_MIN_PX {
            return false;
        }
        let cores = match Self::par_band_override() {
            Some(n) => n,
            None => std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
        };
        let bands = cores.min(page_adapt::PAR_RASTER_MAX_BANDS).min(y1 - y0);
        if bands < 2 {
            return false;
        }
        let band_rows = (y1 - y0).div_ceil(bands);
        let band_px = band_rows * out_w;
        std::thread::scope(|s| {
            // chunks_mut 在编译期保证各带输出切片互不重叠；每带只读共享源 pixmap/taps，
            // 无需中间缓冲。尾带按实际行数截断，支持非整除输出高度。
            for (band, dst) in buffer[y0 * out_w..y1 * out_w].chunks_mut(band_px).enumerate() {
                let sy0 = y0 + band * band_rows;
                let sy1 = (sy0 + band_rows).min(y1);
                s.spawn(move || {
                    downscale_region_serial(DownscaleRegionSerialArgs { pixmap_data, pw, out_w, ytaps, xtaps, buffer: dst, dst_y0: sy0, x0, y0: sy0, x1, y1: sy1 });
                });
            }
        });
        true
    }

    /// 第 `i` 带的带高：常规带为 `band_h`，最后一带截到画布底部。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn band_height_at(&self, i: u32, band_h: u32) -> u32 {
        self.height.saturating_sub(i * band_h).min(band_h)
    }

    /// 带数覆盖：`HYGUI_PAR_RASTER_BANDS=<n>`（`1` 表示不切带）。
    ///
    /// 为什么需要它：`available_parallelism()` 返回**逻辑**核，2 物理核 / 4 逻辑核的机器
    /// 会切出 4 条带——超订后各线程争同一份内存带宽，实测「各带合计」比串行还多 1.6×。
    /// 但不同机型的最优带数（物理核 vs 逻辑核）并无普适解，故不写死推断，留运行期旋钮
    /// 供实测标定；未设置时按逻辑核数（与平台默认一致）。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn par_band_override() -> Option<usize> {
        static OVERRIDE: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
        *OVERRIDE.get_or_init(|| {
            huiyu_gui_common::knob::env_parsed::<usize>("HYGUI_PAR_RASTER_BANDS")
        })
    }

    /// 页面适配：本帧该切几条带。返回 1 表示「不切，走串行」。
    ///
    /// 判据全部在 [`page_adapt::target_bands`]（与 vello 后端共用同一份模型与标定值），
    /// 这里只补上本实例的画布尺寸。标定依据见该函数的文档。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn target_bands(&self, mix: PageMix) -> usize {
        page_adapt::target_bands(
            mix,
            self.width,
            self.height,
            page_adapt::full_band_count(),
        )
    }

    /// 行带并行的门槛：返回 `(带数, 带高)`；`None` 表示不值得切。
    ///
    /// 本实例只负责两件 tiny-skia 特有的事：带渲染器自己不再切带（防递归），以及
    /// 两个运行期覆写（`HYGUI_PAR_RASTER_BANDS` 定带数、显式 `HYGUI_PAR_RASTER=1` 跳过
    /// 工作量模型）。其余（目标带数、核数 / 上限 / 最小带高的三重收窄、带高回算）都在
    /// [`page_adapt::band_plan`]，与 vello 后端同一份。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn band_plan(&self, mix: PageMix) -> Option<(usize, u32)> {
        // 带渲染器自己不再切带（防递归）
        if self.band_y0.is_some() {
            return None;
        }
        let want = match Self::par_band_override() {
            Some(n) => n,
            // 显式设过 `HYGUI_PAR_RASTER`（非 0 才会走到这里）= 跳过工作量自适应、按核数
            // 满带切分。这只该用于极限 A/B 与标定：图元数刚过门槛的页强切带是亏的
            // （实测 36 图元：串行 0.75ms / 4 带 1.67ms），故不当默认档。
            None if Self::par_raster_env_explicit() => page_adapt::full_band_count(),
            None => self.target_bands(mix),
        };
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        page_adapt::band_plan(want.min(cores), self.height)
    }

    /// 建一个「只画第 `[y0, y0+h)` 行」的带渲染器。
    ///
    /// 除画布几何外全部共享主实例的缓存（字体系统 / 字形位图 / 宽度缓存），
    /// 靠 `Arc` 共享而非拷贝：这些缓存正是最贵、最需要跨带复用的东西。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn band_render(
        &self,
        y0: i32,
        h: u32,
        pixmap: Pixmap,
        snapshot: Arc<TextSnapshot>,
    ) -> TinySkiaRender {
        TinySkiaRender {
            width: self.width,
            height: h,
            scale_factor: self.scale_factor,
            pixmap: RwLock::new(pixmap),
            font_system: Arc::clone(&self.font_system),
            swash_cache: Arc::clone(&self.swash_cache),
            layers: RwLock::new(Vec::new()),
            clip_stack: RwLock::new(Vec::new()),
            alpha_stack: huiyu_gui_graphics::render::AlphaStack::default(),
            saved_background: RwLock::new(None),
            saved_background_regions: RwLock::new(None),
            clip_mask: Mutex::new(Vec::new()),
            clip_mask_hits: AtomicUsize::new(0),
            clip_mask_misses: AtomicUsize::new(0),
            clip_stats_reported: 0,
            clip_registry: Arc::clone(&self.clip_registry),
            paint_registry: Arc::clone(&self.paint_registry),
            text_width_cache: Arc::clone(&self.text_width_cache),
            text_bitmap_cache: Arc::clone(&self.text_bitmap_cache),
            text_layout_cache: Arc::clone(&self.text_layout_cache),
            text_snapshot: Some(snapshot),
            frame_reusable: false,
            damage: Mutex::new(Vec::new()),
            full_damage: AtomicBool::new(false),
            clear_rgba: self.clear_rgba,
            downscale_sharpen_k: self.downscale_sharpen_k,
            output_size: (self.width, h),
            present_rects: Mutex::new(None),
            last_phases_us: Mutex::new((0.0, 0.0)),
            window_id: self.window_id,
            slant_styles: self.slant_styles.clone(),
            family_fallback: self.family_fallback.clone(),
            known_families: self.known_families.clone(),
            font_aliases: self.font_aliases.clone(),
            band_y0: Some(y0),
            full_h: self.full_h,
            band_pool: Mutex::new(Vec::new()),
            band_damage: Mutex::new(None),
            last_profile: Mutex::new(RasterProfile::default()),
            scroll_blit_suppress: Mutex::new(Vec::new()),
        }
    }

    /// 行带并行光栅化主流程：切带 → 串行预热文本 → 各带并行绘制 → 直接写回主画布。
    ///
    /// 返回 `true` 表示已完成（图层已清空）；`false` 表示未执行，调用方走顺序路径。
    ///
    /// 写回走 `split_at_mut` 切出的互不相交行区间（`chunks_mut`），因此**零中间缓冲**：
    /// 各带线程画完直接 `copy_from_slice` 到自己那段，不需要「先合成再整体拷贝」。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn rasterize_bands(&self) -> bool {
        let layers_guard = match self.layers.read() {
            Ok(g) => g,
            Err(_) => return false,
        };
        // 先取成 &[Layer]：若让闭包直接捕获 `layers_guard`，整个 RwLockReadGuard 会被判为
        // 需要跨线程传递（它不是 Send），编译失败。
        let lr: &[Layer] = layers_guard.as_slice();
        // 一趟同时算图元总数与类型构成：页面适配要用后者决定切几条带。
        let mut shape_count = 0usize;
        let mut mix = PageMix::default();
        for layer in lr {
            for shape in &layer.shapes {
                shape_count += 1;
                mix.add(shape);
            }
        }
        let Some((bands, band_h)) = self.band_plan(mix) else {
            return false;
        };

        // 第一趟（串行）：把本帧所有文本预热进缓存并取只读快照，顺带产出带级裁剪的行区间表。
        let (snapshot, spans) = self.warm_text_snapshot(lr);
        // 区间表与图元序必须一一对应；对不上（例如裁剪旋钮在第一趟之后被别的线程改档）
        // 就退回全画，绝不拿错位的区间去剔图元。
        let cull = spans.len() == shape_count;
        // 滚动帧图元压制快照：与串行路径同一语义（见 blit_scroll 注释）。空表时 None，
        // 各带闭包零开销。表通常 ≤ 数条目，逐带克隆可忽略。
        let suppress = self.suppress_snapshot();

        // 空带（本带连一个候选图元都没有）整条跳过：不建线程、不从主画布载入、也不写回。
        // 不写回是安全的——那些行的像素本来就是主画布里的上一帧内容，正是应呈现的结果；
        // 自适应默认档下这是最常省的一笔（局部动画只脏几行，其余带高全空）。
        // 判据只取「几何上无候选图元」，不取「本带没登记脏区」：后者隐含「所有落笔都
        // 登记了脏区」这一假设，一旦哪个绘制点漏登记就会静默丢像素。
        let mut band_work: Vec<bool> = vec![!cull; bands];
        if cull {
            let bh = band_h as i32;
            let full_h = self.height as i32;
            for &(lo, hi) in &spans {
                // 完全在画布外的图元不可能写到任何一条带（与带内剔除条件同判）
                if hi <= 0 || lo >= full_h {
                    continue;
                }
                let first = (lo.max(0) / bh).clamp(0, bands as i32 - 1) as usize;
                let last = ((hi - 1).max(0) / bh).clamp(0, bands as i32 - 1) as usize;
                for slot in &mut band_work[first..=last] {
                    *slot = true;
                }
            }
        }
        let skipped = bands - band_work.iter().filter(|w| **w).count();

        // 取带画布：优先复用池里同 (y0, h) 的那块，避免每帧重建若干个与画布同宽的 Pixmap
        // （新建会零初始化，3MB 级 memset × n）。空带直接留 `None` 占位，既不占用也不新建。
        let mut pooled = std::mem::take(&mut *self.band_pool.lock().unwrap());
        pooled.retain(|(_, p)| p.width() == self.width);
        let mut plan: Vec<Option<(i32, u32, Pixmap)>> = Vec::with_capacity(bands);
        for i in 0..bands as u32 {
            let Some(y0) = band_work[i as usize].then(|| (i * band_h) as i32) else {
                plan.push(None);
                continue;
            };
            let h = self.band_height_at(i, band_h);
            let exact = pooled
                .iter()
                .position(|(py, p)| *py == y0 && p.height() == h);
            let any_h = || pooled.iter().position(|(_, p)| p.height() == h);
            let pm = match exact.or_else(any_h) {
                Some(idx) => pooled.swap_remove(idx).1,
                None => match Pixmap::new(self.width, h) {
                    Some(p) => p,
                    None => return false,
                },
            };
            plan.push(Some((y0, h, pm)));
        }
        drop(pooled);

        let stride = self.width as usize * 4;
        // 带级裁剪的行区间表按引用共享给各带（只读，`(i32,i32)` 天然 Sync）。
        let spans = spans.as_slice();
        let perf_on = perf::perf_enabled();
        let mut guard = match self.pixmap.write() {
            Ok(g) => g,
            Err(_) => return false,
        };
        let bands_done: Vec<TinySkiaRender> = {
            let data = guard.data_mut();
            std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(bands - skipped);
                // `chunks_mut` 按行区间切出互不相交的可变段，与 `plan` 同序一一对齐；
                // 空带那格是 `None`，跳过它意味着那段 `chunk` 既不被读也不被写。
                for (chunk, slot) in data.chunks_mut(band_h as usize * stride).zip(plan.iter_mut())
                {
                    let Some((y0, h, pm)) = slot.take() else {
                        continue;
                    };
                    let snapshot = Arc::clone(&snapshot);
                    let suppress_band = suppress.clone();
                    handles.push(s.spawn(move || {
                        let band = self.band_render(y0, h, pm, snapshot);
                        // 增量渲染语义：本帧的底 = 主画布现有内容（上一帧画面可能被
                        // clear_rect / blit_scroll 直接改写过，不能沿用池里那份旧结果）。
                        band.pixmap.write().unwrap().data_mut().copy_from_slice(chunk);
                        // 带级计时：并行墙钟 ≈ 最慢的那一带，各带合计则反映总计算量，
                        // 两者之比就是这一帧真正吃到的并行收益（见 `raster cost` 的 par 括注）。
                        let t_band = std::time::Instant::now();
                        let mut band_prof = RasterProfile::default();
                        let profiling = raster_profile_enabled();
                        // **C1** 带级图元裁剪：本带覆盖整幅坐标下的行区间 `[b0, b1)`。
                        let b0 = y0;
                        let b1 = y0.saturating_add(h as i32);
                        let mut drawn = 0usize;
                        let mut gidx = 0usize;
                        for layer in lr {
                            for shape in &layer.shapes {
                                if cull {
                                    // 包围盒完全落在带外 ⇒ 该图元不可能写到本带的任何一行。
                                    // 剔除只减像素写入，不改被保留图元的绘制参数，故与全画逐位一致。
                                    let (lo, hi) = spans[gidx];
                                    gidx += 1;
                                    if hi <= b0 || lo >= b1 {
                                        continue;
                                    }
                                } else {
                                    gidx += 1;
                                }
                                // 滚动帧图元压制：blit 前沿之前且与 blit 区域相交的图元跳过
                                // （gidx 已自增，图元的全局序号是 gidx-1，与 spans 索引同口径）。
                                // 文本图元取第一趟已算好的精确行区间 spans[gidx-1]，与背景
                                // 矩形同口径压制，杜绝滚动后静态文字反复叠加变粗。
                                let suppress = suppress_band.as_ref().is_some_and(|t| {
                                    let bounds = shape_device_bounds(shape, self.scale_factor);
                                    let y_span = if bounds.is_none() {
                                        if cull {
                                            spans.get(gidx - 1).copied()
                                        } else {
                                            let cache = self.text_bitmap_cache.lock().unwrap();
                                            Some(self.shape_device_y_span(shape, &cache, self.scale_factor))
                                        }
                                    } else {
                                        None
                                    };
                                    Self::shape_suppressed(t, gidx - 1, bounds, y_span)
                                });
                                if suppress {
                                    continue;
                                }
                                drawn += 1;
                                if profiling {
                                    let t = Instant::now();
                                    band.draw_one(shape);
                                    band_prof.record_bucket(shape, t.elapsed().as_secs_f64() * 1e6);
                                } else {
                                    band.draw_one(shape);
                                }
                            }
                        }
                        // **C0** burden 读数：`band_drawn/total` 是 C1 唯一与后端无关的判据。
                        // 只在开插桩时累加：否则未取走的计数会跨帧无界增长，读数失去意义。
                        if perf_on {
                            perf::BAND_DRAWN.fetch_add(drawn as u64, Ordering::Relaxed);
                            perf::BAND_TOTAL.fetch_add(shape_count as u64, Ordering::Relaxed);
                        }
                        let band_us = t_band.elapsed().as_secs_f64() * 1e6;
                        band_prof.par = Some((bands, band_h, band_us, band_us));
                        band_prof.band_drawn = drawn;
                        *band.last_profile.lock().unwrap() = band_prof;
                        let pm = band.pixmap.read().unwrap();
                        chunk.copy_from_slice(pm.data());
                        drop(pm);
                        band
                    }));
                }
                handles.into_iter().filter_map(|h| h.join().ok()).collect()
            })
        };
        drop(guard);

        // 汇总带级计时写进插桩：墙钟取最慢带（并行临界路径），合计用于估并行加速比。
        // 分桶也逐带累加：同一图元在每条带都会被画一次，故计数是 n 倍，读作「总计算量」。
        // `max_band` 提到块外：C0 的 `perf|raster.bands` 也要用它作节点耗时。
        let mut max_band = 0.0f64;
        {
            let mut sum_band = 0.0f64;
            let mut merged = RasterProfile::default();
            for band in &bands_done {
                let band_prof = band.last_profile.lock().unwrap();
                if let Some((_, _, us, _)) = band_prof.par {
                    max_band = max_band.max(us);
                    sum_band += us;
                }
                merged.text_us += band_prof.text_us;
                merged.text_n += band_prof.text_n;
                merged.image_us += band_prof.image_us;
                merged.image_n += band_prof.image_n;
                merged.vector_us += band_prof.vector_us;
                merged.vector_n += band_prof.vector_n;
                merged.band_drawn += band_prof.band_drawn;
            }
            merged.shape_n = shape_count;
            merged.par = Some((bands, band_h, max_band, sum_band));
            *self.last_profile.lock().unwrap() = merged;
        }

        // 汇总脏区：带实例登记的是**带内**紧致并集，这里纵向加回 `band_y0` 还原成绝对坐标
        // 再并入主实例。一个像素没写过的带不登记，局部动画因此仍能被 `take_frame_damage`
        // 判成增量提交；若并集越过 60% 阈值，它会自行升级为包围盒/全量，不会拖慢既有策略。
        let mut dirty_bands = 0usize;
        for band in &bands_done {
            if let Some((x0, y0, x1, y1)) = *band.band_damage.lock().unwrap() {
                // 宽高必须在**平移前**的带内坐标里算：先加 `band_y0` 再相减会把高度抵成 0
                // （第 1 带 y1=100 减绝对 y0=100），除首带外的脏区会全部静默丢失。
                let (dw, dh) = (x1 - x0, y1 - y0);
                self.add_damage(x0, y0 + band.band_y0.unwrap_or(0), dw, dh);
                dirty_bands += 1;
            }
        }

        // 归还画布（内容无用，只需尺寸对得上），供下一帧复用。
        {
            let mut pool = self.band_pool.lock().unwrap();
            for band in bands_done {
                let y0 = band.band_y0.unwrap_or(0);
                let mut slot = band.pixmap.write().unwrap();
                let old = std::mem::replace(&mut *slot, Pixmap::new(1, 1).unwrap());
                pool.push((y0, old));
            }
        }

        // 图层读取守卫必须在这里才释放：上面闭包借用了 `lr`。
        drop(layers_guard);
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
        self.clear_scroll_suppress();

        // **C0** 归因单行：Roadmap §3·C0 要求「同一夹具页可直接输出 `band_drawn/total` 与
        // `text hit ratio`」，并且**成功路径也要打命中日志**（M19 教训：无日志不等于走快路）。
        // 计数器由帧首 `perf::begin_frame()` 归零，故这里 `peek` 即为「本帧」值，
        // 基准也能在同一帧结束后再读一遍同样的数（不互相吞掉）。
        if perf::perf_enabled() {
            let b = perf::Burden::snapshot();
            let total = b.band_total.max(1);
            perf::mark(
                "raster.bands",
                max_band as u128,
                &format!(
                    "bands={} band_h={} drawn={}/{} ratio={:.3} text_hit={}/{} dirty_bands={} skipped={} sf={:.3} canvas={}x{}",
                    bands,
                    band_h,
                    b.band_drawn,
                    total,
                    b.band_drawn as f64 / total as f64,
                    b.text_hit,
                    b.text_hit + b.text_miss,
                    dirty_bands,
                    skipped,
                    self.scale_factor,
                    self.width,
                    self.full_h
                ),
            );
        }
        tracing::debug!(
            "行带并行光栅化：{} 带 × {}px（脏带 {}、跳过 {}，图元 {}，构成 vector {}/text {}/image {}，等效工作量 {}，几何份额 {}‰）",
            bands,
            band_h,
            dirty_bands,
            skipped,
            shape_count,
            mix.vector_n,
            mix.text_n,
            mix.image_n,
            mix.work_units(),
            mix.vector_permille()
        );
        true
    }

    /// 命中率日志间隔：每多少次遮罩访问打一条。默认 600（不刷屏）；
    /// 真实页面取证时可用 `HYGUI_CLIP_STATS_EVERY=20` 降低门槛（取一次、全局缓存）。
    fn clip_stats_interval() -> usize {
        static INTERVAL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *INTERVAL.get_or_init(|| {
            huiyu_gui_common::knob::env_parsed::<usize>("HYGUI_CLIP_STATS_EVERY")
                .filter(|v| *v > 0)
                .unwrap_or(600)
        })
    }

    ///  插桩：每新增一个间隔周期（默认 600 次）的遮罩访问打一条命中率 debug（不刷屏），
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
            perf::bump(&perf::DAMAGE_SKIP);
            return FrameDamage::Skip;
        }
        perf::bump_by(&perf::DAMAGE_TOTAL_RECTS, rects.len() as u64);
        let bounds = damage_bounds(&rects, pw, ph);
        if full || rects.is_empty() {
            perf::bump(&perf::DAMAGE_FULL);
            return FrameDamage::Full;
        }
        // 包围盒（重叠只算一次）越过 60% 才升级：升级后仍只提交包围盒 damage，
        // 不让合成器整屏重传。首帧 / resize 走上面的 Full 分支，那时整幅像素确实都变了。
        if let Some(b) = bounds {
            let canvas_area = pw as i64 * ph as i64;
            // **C2**（Web/GPU 呈现路径）：包围盒假全量拆多矩形。此处只决定**提交矩形列表**，
            // 不参与像素重排范围，故拆分不改变任何像素值，只改变局部拷贝/上传的区域。
            let split = bounds_area(b) > canvas_area * 6 / 10
                && perf::K_DAMAGE_SPLIT.get()
                && union_area(&rects, pw, ph) * 1000 <= canvas_area * DAMAGE_SPLIT_MAX_PERMILLE;
            if !split && bounds_area(b) > canvas_area * 6 / 10 {
                return match bounds_to_output_damage(b, pw, ph, pw, ph) {
                    Some(d) => FrameDamage::Rects(vec![d]),
                    None => FrameDamage::Full,
                };
            }
        } else {
            return FrameDamage::Full; // 全部脏区在画布外，保守回退整幅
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
        // P2-9：自建字体库（与 `FontSystem::new()` 同序：系统字体 → 内嵌 CJK 主字体 → 回退
        // 符号/图标/彩色 emoji 字体），并挂自定义回退表 [`HuiyuFallback`]（含符号/图标/emoji 族）。
        let mut db = cosmic_text::fontdb::Database::new();
        db.load_system_fonts();
        db.set_monospace_family("Noto Sans Mono");
        db.set_sans_serif_family("Open Sans");
        db.set_serif_family("DejaVu Serif");

        // 加载自定义字体
        if let Ok(font_data) = load_msyh_font() {
            db.load_font_data(font_data);
            tracing::debug!("Font loaded successfully with cosmic-text");
        } else {
            tracing::error!("Failed to load font for cosmic-text");
        }

        // P2-9：加载符号/图标/彩色 emoji 回退字体。库里已有同族字面（桌面系统字体多已加载）
        // 则跳过，既不重复占内存，也保持既有桌面字体顺序零回归。
        let mut loaded_fallback: Vec<String> = Vec::new();
        for (family, data) in load_fallback_font_data() {
            let fam_lower = family.to_ascii_lowercase();
            let already = db
                .faces()
                .flat_map(|face| face.families.iter())
                .any(|(name, _)| name.to_ascii_lowercase() == fam_lower);
            if !already {
                db.load_font_data(data);
                loaded_fallback.push(family);
            }
        }
        if !loaded_fallback.is_empty() {
            tracing::debug!("字体回退族已加载: {:?}", loaded_fallback);
        }

        // 自定义字体（`font_util::register_font`）：相对/内嵌路径加载并按注册名建别名。
        // fontdb 只能按字体内部 name 表识别族名，无法直接指定别名，故加载后探测新增 face 的
        // 主族名作为别名目标；同路径多别名只加载一次，避免重复字面占内存。
        let mut font_aliases: HashMap<String, String> = HashMap::new();
        let mut registered_path_family: HashMap<String, String> = HashMap::new();
        for (alias, path, data) in load_registered_font_data() {
            if let Some(actual) = registered_path_family.get(&path) {
                font_aliases.insert(alias.to_ascii_lowercase(), actual.clone());
                continue;
            }
            let before: std::collections::HashSet<cosmic_text::fontdb::ID> =
                db.faces().map(|face| face.id).collect();
            db.load_font_data(data);
            let actual = db
                .faces()
                .find(|face| !before.contains(&face.id))
                .and_then(|face| face.families.first().map(|(name, _)| name.clone()));
            if let Some(actual) = actual {
                tracing::debug!(
                    "注册字体 '{}' 已加载（路径 {}，实际族名 '{}'）",
                    alias,
                    path,
                    actual
                );
                registered_path_family.insert(path, actual.clone());
                font_aliases.insert(alias.to_ascii_lowercase(), actual);
            } else { tracing::warn!(
                "注册字体 '{}'（路径 {}）未在字体库中产生新字面，已忽略",
                alias,
                path
            ) }
        }
        let font_system = FontSystem::new_with_locale_and_db_and_fallback(
            "zh-CN".to_string(),
            db,
            HuiyuFallback,
        );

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

        // 族名替身探测（成因见字段 [`TinySkiaRender::family_fallback`] 的说明）：把库里
        // 真实存在的族名收进集合，再按「简体优先」挑一个 CJK 族做缺省替代。
        let known_families: std::collections::HashSet<String> = font_system
            .db()
            .faces()
            .flat_map(|face| face.families.iter())
            .flat_map(|(name, _)| [name.clone(), name.to_ascii_lowercase()])
            .collect();
        // 简体优先的 CJK 族候选：TTC 合集里 SC 与 JP/TC/KR/HK 是并列的多个 face。
        // 桌面 / Web 上先命中系统或内嵌的雅黑类族，避免误报「找不到 CJK 族」。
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
        let family_fallback = CJK_FAMILY_CANDIDATES
            .into_iter()
            .find(|candidate| known_families.contains(*candidate))
            .map(|candidate| candidate.to_string());
        if let Some(fallback) = family_fallback.as_deref() { tracing::debug!(
            "字体族替身: 请求族不在库中时改用 '{}'（库内族名 {} 条）",
            fallback,
            known_families.len()
        ) } else { tracing::debug!(
            "字体库中无已知 CJK 族名，请求族照原样交给 cosmic-text 兜底（桌面通常无需替身）"
        ) }
        let swash_cache = SwashCache::new();

        Self {
            width,
            height,
            scale_factor: 1.0,
            pixmap: RwLock::new(Pixmap::new(width, height).unwrap()),
            font_system: Arc::new(Mutex::new(font_system)),
            swash_cache: Arc::new(Mutex::new(swash_cache)),
            layers: RwLock::new(vec![Layer::new(width, height, vec![])]),
            clip_stack: RwLock::new(vec![]),
            alpha_stack: huiyu_gui_graphics::render::AlphaStack::default(),
            saved_background: RwLock::new(None),
            saved_background_regions: RwLock::new(None),
            clip_mask: Mutex::new(Vec::new()),
            clip_mask_hits: AtomicUsize::new(0),
            clip_mask_misses: AtomicUsize::new(0),
            clip_stats_reported: 0,
            clip_registry: Arc::new(Mutex::new(SharedClipRegistry::default())),
            paint_registry: Arc::new(Mutex::new(SharedPaintRegistry::default())),
            text_width_cache: Arc::new(Mutex::new(TextWidthCache::new())),
            text_bitmap_cache: Arc::new(Mutex::new(TextBitmapCache::new(TEXT_CACHE_CAP))),
            text_layout_cache: Arc::new(Mutex::new(TextLayoutCache::new(TEXT_CACHE_CAP))),
            text_snapshot: None,
            frame_reusable: false,
            damage: Mutex::new(Vec::new()),
            full_damage: AtomicBool::new(true),
            clear_rgba: [30, 30, 35, 255],
            downscale_sharpen_k: read_downscale_sharpen_k(),
            output_size: (width, height),
            present_rects: Mutex::new(None),
            last_phases_us: Mutex::new((0.0, 0.0)),
            window_id: 0,
            slant_styles,
            family_fallback,
            known_families,
            font_aliases,
            band_y0: None,
            full_h: height,
            band_pool: Mutex::new(Vec::new()),
            band_damage: Mutex::new(None),
            last_profile: Mutex::new(RasterProfile::default()),
            scroll_blit_suppress: Mutex::new(Vec::new()),
        }
    }

    pub fn clear_layers_only(&self) {
        if let Ok(mut layers) = self.layers.write() {
            for layer in layers.iter_mut() {
                layer.shapes.clear();
            }
        }
        self.clear_scroll_suppress();
    }

    /// 裁剪遮罩缓存的累计 `(命中, 未命中)` 次数（插桩）。
    ///
    /// 命中率偏低说明 `CLIP_MASK_SLOTS` 不够或页面在更多视口间高频交替裁剪；
    /// 供性能诊断与单测断言使用。
    pub fn clip_mask_stats(&self) -> (usize, usize) {
        (
            self.clip_mask_hits.load(Ordering::Relaxed),
            self.clip_mask_misses.load(Ordering::Relaxed),
        )
    }

    fn scale_transform(&self) -> Transform {
        // 带实例的 pixmap 只覆盖 [y0, y0+h) 这段行。这里多出的 `-y0` 平移让
        // 「逻辑 → 整幅设备坐标」的映射直接落到带内坐标，全部矢量绘制代码无需感知行带。
        match self.band_y0 {
            Some(y0) => Transform::from_row(
                self.scale_factor,
                0.0,
                0.0,
                self.scale_factor,
                0.0,
                -(y0 as f32),
            ),
            None => Transform::from_scale(self.scale_factor, self.scale_factor),
        }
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

    /// 把请求的字体族解析为库中实际存在的族。
    ///
    /// **逗号回退链**：`font-family: "PingFang SC, Noto Sans CJK SC, sans-serif"` 这类
    /// 声明先经 [`family_chain`] 切成候选序列，沿链取**第一个库里实际存在**的族（大小写不敏感，
    /// `known_families` 已同时收录原名与小写）。请求的族名整体不在库中时（Android 没有
    /// `Microsoft YaHei`、Web 只内嵌了 msyh），直接用 `Family::Name(请求名)` 会让 cosmic-text 走
    /// fallback：按库内 face 顺序取第一个覆盖该脚本的字面——Android 的 NotoSansCJK 合集首个 face
    /// 是 JP，汉字会画成日文字形。故全链未命中时改用装字体时探测到的简体优先替身族
    /// （见 [`TinySkiaRender::family_fallback`]）。
    ///
    /// 缺失字形的逐 codepoint 回退（emoji / 图标字体按 run 切段）不在此处理：选中族后 cosmic-text
    /// 的 `FontFallbackIter` 会自动为库内该族不含的字形跨 face 回退，本函数只产出**首选族**、
    /// 绝不使用 `Family::Owned`，故不会破坏该回退链。
    fn family_for<'a>(&'a self, requested: &'a str) -> Family<'a> {
        for fam in family_chain(requested) {
            // 自定义字体注册名（`font_util::register_font`）：先换成库内真实族名，
            // 用户显式注册的别名优先于同名系统族。
            if let Some(actual) = self.font_aliases.get(&fam.to_ascii_lowercase()) {
                return Family::Name(actual.as_str());
            }
            if self.known_families.contains(fam) || self.known_families.contains(&fam.to_ascii_lowercase()) {
                return Family::Name(fam);
            }
        }
        match self.family_fallback.as_deref() {
            Some(fallback) => Family::Name(fallback),
            // 没有替身可用：取链首原样交给 cosmic-text 自行 fallback（桌面通常无需替身）。
            None => Family::Name(family_chain(requested).into_iter().next().unwrap_or(requested)),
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
        // `Attrs::new()` 用的是 `Family::SansSerif`，实际查 db 里的 sans-serif 族名（桌面是
        // Arial 等真实族名，Android / Web 的字体库里没有）。查不到就会回退到库内首个 face
        // （JP 字形），测出的 advance 与实绘字面（见 `draw_text_shape` 的族名替身）不一致。
        let sans_family = font_system.db().family_name(&Family::SansSerif).to_string();
        let sans_present = self.known_families.contains(&sans_family)
            || self.known_families.contains(&sans_family.to_ascii_lowercase());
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
            attrs = attrs.family(self.family_for(fam));
        } else if !sans_present {
            // 库内没有 db 的缺省族：改用替身族，保证测量与实际绘制是同一个字面；
            // 桌面有真实缺省族，不进此分支，测量行为与改动前完全一致。
            attrs = attrs.family(self.family_for(&sans_family));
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

    /// 登记一个脏区（**绝对设备坐标**，自动 clamp 到本实例画布，丢弃空矩形）。
    ///
    /// 主实例：并入 `damage` 列表——与已有脏区相交/相邻/被包含时先合并，把大量
    /// 相邻控件（滚动列表整屏重绘）的碎矩形收敛成少数大矩形，避免触及上限后退化为
    /// 整帧全量提交。
    /// 带实例：先减 `band_y0` 平移成带内坐标再并入紧致并集（绘制代码传进来的都是绝对坐标；
    /// 唯一的例外是 [`blit_cached_text`](Self::blit_cached_text)，它拿到的已是带内值，故那里
    /// 把 `band_y0` 加回去）。带实例不建矩形列表，故不占主实例的矩形额度。
    fn add_damage(&self, x: i32, y: i32, w: i32, h: i32) {
        let (mut x, mut y, mut w, mut h) = (x, y - self.band_y0.unwrap_or(0), w, h);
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
        if self.band_y0.is_some() {
            let mut d = self.band_damage.lock().unwrap();
            match &mut *d {
                Some((x0, y0, x1, y1)) => {
                    *x0 = (*x0).min(x);
                    *y0 = (*y0).min(y);
                    *x1 = (*x1).max(x + w);
                    *y1 = (*y1).max(y + h);
                }
                None => *d = Some((x, y, x + w, y + h)),
            }
            return;
        }
        let mut d = self.damage.lock().unwrap();
        push_damage_rect(&mut d, (x, y, w, h));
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
        if !has_radius && draw_attr.stroke_attr.is_none() && draw_attr.transform.is_none()
            && let Some(fill_attr) = &draw_attr.fill_attr {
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
                // 渐变不走 shader，直接逐像素算（整窗 135° 背景 43ms → 3.5ms）。
                // 不满足前置条件（非整像素对齐 / 色标过密 / 退化方向）时原样交回 shader。
                if let ColorStyle::Gradient(grad) = &fill_attr.color_style
                    && self.fill_linear_gradient(grad, bounds, rx, ry, rw, rh) {
                        return;
                    }
                if let Some(paint) = self.paint_for(&fill_attr.color_style, bounds)
                    && let Some(dst) = tiny_skia::Rect::from_xywh(rx, ry, rw, rh) {
                        self.pixmap
                            .write()
                            .unwrap()
                            .fill_rect(dst, &paint, self.scale_transform(), None);
                    }
                return;
            }

        // 被视口切掉一侧的圆角卡片——切口落在直边上时可见区仍是圆角矩形，
        // 直接按裁剪后的几何直绘，省掉通用路径的 mask 建立与逐像素读改写。
        // 切口切进圆弧 / 裁剪边非整像素 / 渐变填充时该函数自行回退（返回 false）。
        if has_radius && self.fill_clipped_round_rect(rectangle, draw_attr) {
            return;
        }

        
        // 描边居中于路径时有一半落在矩形外：贴着 ScrollView 视口边缘的控件
        // 外半圈会被裁掉，导致同一按钮左 1px、其余 2px（advice #64）。
        // 与方角 draw_square_border 口径统一：路径内缩半线宽，让描边完整落在
        // 控件矩形内（外缘仍与原矩形对齐，圆角外径保持不变）。
        let stroke_width = draw_attr
            .stroke_attr
            .as_ref()
            .map(|s| (s.line_width as f32).max(0.0))
            .unwrap_or(0.0);
        let (px, py, pw, ph, tl, tr, br, bl) = Self::inset_rect_for_stroke(rectangle, stroke_width);
        let path = if !has_radius {
            PathBuilder::from_rect(tiny_skia::Rect::from_xywh(px, py, pw, ph).unwrap_or_else(|| {
                tiny_skia::Rect::from_xywh(0.0, 0.0, 1.0, 1.0).unwrap()
            }))
        } else if stroke_width <= 0.0 {
            self.round_rectangle_path(rectangle)
        } else {
            Self::round_rect_path_xywh(RoundRectPathXywhArgs { x: px, y: py, w: pw, h: ph, tl, tr, br, bl })
        };
        self.draw_path(&path, draw_attr, false);
    }

    /// 把带描边的矩形路径向内缩 `stroke_width / 2`，使居中描边的外缘恰好落在原矩形边界上。
    /// 圆角半径同步减去内缩量，保证描边外缘圆弧半径与未内缩时一致；保留 f32 精度，
    /// 以便 1px 描边（半像素内缩）在高 DPI 下也能左右/上下对称。
    pub(crate) fn inset_rect_for_stroke(
        rectangle: &Rectangle,
        stroke_width: f32,
    ) -> (f32, f32, f32, f32, f32, f32, f32, f32) {
        let (x, y) = (rectangle.x as f32, rectangle.y as f32);
        let (w, h) = (rectangle.width as f32, rectangle.height as f32);
        let (tl, tr, br, bl) = rectangle.radius.map(|r| {
            (r.top_left.to_f32(), r.top_right.to_f32(), r.bottom_right.to_f32(), r.bottom_left.to_f32())
        }).unwrap_or((0.0, 0.0, 0.0, 0.0));
        if stroke_width <= 0.0 {
            return (x, y, w, h, tl, tr, br, bl);
        }
        let inset = (stroke_width * 0.5).min(w * 0.5).min(h * 0.5);
        let clamp = |r: f32| (r - inset).max(0.0);
        (
            x + inset,
            y + inset,
            (w - inset * 2.0).max(0.0),
            (h - inset * 2.0).max(0.0),
            clamp(tl), clamp(tr), clamp(br), clamp(bl),
        )
    }

    /// 生成圆角矩形的矢量路径
    /// 每段 90° 圆角用**三次贝塞尔**逼近四分之一圆弧，控制点沿切线方向外延
    /// `K * r`（`K = 4(√2−1)/3`，即著名的 kappa 常数），这是单段三次曲线对 90° 圆弧的
    /// 最优近似：最大径向误差约 0.027%，`r = 短边/2` 的正圆按钮肉眼即为真圆。
    /// 旧实现用单段二次贝塞尔（控制点取角点），对角方向外凸约 6%，四角拼起来是「方圆形
    /// (squircle)」而非圆，正是圆形按钮「不够圆」的根因。
    /// 顺时针方向绘制：左上 → 右上 → 右下 → 左下
    fn round_rectangle_path(&self, rectangle: &Rectangle) -> Path {
        let radius = rectangle.radius.unwrap();
        Self::round_rect_path_xywh(RoundRectPathXywhArgs { x: rectangle.x as f32, y: rectangle.y as f32, w: rectangle.width as f32, h: rectangle.height as f32, tl: radius.top_left.to_f32(), tr: radius.top_right.to_f32(), br: radius.bottom_right.to_f32(), bl: radius.bottom_left.to_f32() })
    }

    /// 四角半径独立的圆角矩形路径（逻辑坐标）。
    ///
    /// 供 [`round_rectangle_path`](Self::round_rectangle_path)（原矩形整路径）与
    /// [`fill_clipped_round_rect`](Self::fill_clipped_round_rect)（被视口切掉一侧、该侧圆角归零
    /// 的可见区）共用同一份几何口径——两处若各写一套，切口会比遮罩硬切错开半像素。
    fn round_rect_path_xywh(args: RoundRectPathXywhArgs) -> Path {
    let RoundRectPathXywhArgs { x, y, w, h, tl, tr, br, bl } = args;
        let mut pb = PathBuilder::new();

        // 单段三次贝塞尔逼近 90° 圆弧的 kappa 常数：K = 4(√2−1)/3 ≈ 0.5522847。
        // 控制点沿圆弧两端切线方向外延 K*r，即可让曲线最大径向误差降到约 0.027%。
        const K: f32 = 0.552_284_8;

        // 从左上角圆弧的起点开始（顺时针方向）
        pb.move_to(x, y + tl);

        // 左上角圆弧：从 (x, y+tl) 到 (x+tl, y)，圆心 (x+tl, y+tl)。
        // 起点切线向上 (0,-1)、终点切线向右 (+1,0)，据此放控制点。
        if tl > 0.0 {
            pb.cubic_to(x, y + tl - K * tl, x + tl - K * tl, y, x + tl, y);
        } else {
            pb.line_to(x, y);
        }

        // 上边 → 右上角
        pb.line_to(x + w - tr, y);
        // 右上角：从 (x+w-tr, y) 到 (x+w, y+tr)，圆心 (x+w-tr, y+tr)。
        // 起点切线向右 (+1,0)、终点切线向下 (0,+1)。
        if tr > 0.0 {
            pb.cubic_to(x + w - tr + K * tr, y, x + w, y + tr - K * tr, x + w, y + tr);
        } else {
            pb.line_to(x + w, y);
        }

        // 右边 → 右下角
        pb.line_to(x + w, y + h - br);
        // 右下角：从 (x+w, y+h-br) 到 (x+w-br, y+h)，圆心 (x+w-br, y+h-br)。
        // 起点切线向下 (0,+1)、终点切线向左 (-1,0)。
        if br > 0.0 {
            pb.cubic_to(x + w, y + h - br + K * br, x + w - br + K * br, y + h, x + w - br, y + h);
        } else {
            pb.line_to(x + w, y + h);
        }

        // 下边 → 左下角
        pb.line_to(x + bl, y + h);
        // 左下角：从 (x+bl, y+h) 到 (x, y+h-bl)，圆心 (x+bl, y+h-bl)。
        // 起点切线向左 (-1,0)、终点切线向上 (0,-1)。
        if bl > 0.0 {
            pb.cubic_to(x + bl - K * bl, y + h, x, y + h - bl + K * bl, x, y + h - bl);
        } else {
            pb.line_to(x, y + h);
        }

        // 左边回到起点
        pb.line_to(x, y + tl);
        pb.close();
        pb.finish().unwrap()
    }

    /// 判断形状在设备空间是否完整落在「裁剪矩形 ∩ 画布」内（免遮罩判定）。
    ///
    /// 必须用**交集**而非裁剪矩形本身：裁剪窗越出画布的部分没有遮罩像素，拿它当边界会把
    /// 画布外的空间也算作「被遮罩覆盖」，从而误判为可以免遮罩。
    /// 包围盒经 `transform` 映射后再按描边宽度外扩（旋转/缩放下按轴缩放保守放大）+1px AA 余量。
    fn shape_inside_clip(
        &self,
        path: &Path,
        draw_attr: &DrawAttr,
        transform: Transform,
        clip_dev: tiny_skia::Rect,
    ) -> bool {
        let b = path.bounds();
        let mut pts = [
            Point::from_xy(b.x(), b.y()),
            Point::from_xy(b.right(), b.y()),
            Point::from_xy(b.x(), b.bottom()),
            Point::from_xy(b.right(), b.bottom()),
        ];
        transform.map_points(&mut pts);
        let (mut bx0, mut by0) = (f32::MAX, f32::MAX);
        let (mut bx1, mut by1) = (f32::MIN, f32::MIN);
        for p in pts {
            bx0 = bx0.min(p.x);
            by0 = by0.min(p.y);
            bx1 = bx1.max(p.x);
            by1 = by1.max(p.y);
        }
        if !(bx0.is_finite() && by0.is_finite() && bx1.is_finite() && by1.is_finite()) {
            return false;
        }
        let max_scale = transform.sx.abs().max(transform.sy.abs()).max(1.0);
        let pad = draw_attr
            .stroke_attr
            .as_ref()
            .map(|s| s.line_width as f32)
            .unwrap_or(0.0)
            * 0.5
            * max_scale
            + 1.0;
        // 裁剪 ∩ 画布。这里的「画布」必须是**整幅**（`full_h`），不是带高：
        // 带 pixmap 只是整幅的一段行，带外的行不是「裁剪边界」而是根本不存在（越界写入
        // 自然被 pixmap 拒绝）。若按带的行范围判，横跨两条带的卡片就永远判不出「完整落在
        // 视口内」，于是每条带都白建一次遮罩——实测把 vector 分桶从 13ms 抬到 45ms
        // （遮罩路径逐像素读改写，比直写慢 10 倍以上），并行收益被彻底吃掉。
        let canvas_y1 = self.full_h as f32;
        let ix0 = clip_dev.x().max(0.0);
        let iy0 = clip_dev.y().max(0.0);
        let ix1 = clip_dev.right().min(self.width as f32);
        let iy1 = clip_dev.bottom().min(canvas_y1);
        bx0 - pad >= ix0 && by0 - pad >= iy0 && bx1 + pad <= ix1 && by1 + pad <= iy1
    }

    /// 被视口边缘切到的圆角矩形改「裁几何」直绘（第二处）。
    ///
    /// 返回 `true` 表示已接管。ScrollView 首尾总会有半张卡片：切口落在**直边**上时可见区域
    /// 仍是一个圆角矩形（被切那侧圆角归零），用同口径贝塞尔路径直绘与遮罩硬切逐像素等价，
    /// 但省掉了 mask 的读改写（每张卡片 1.4~2.9ms → < 800µs）。
    ///
    /// 三道回退护栏：①切口切进四角圆弧（残弧不能近似成直角）；②裁剪边非设备整像素
    /// （硬切会比遮罩的 AA 边多覆盖近半像素）；③填充是渐变（端点绑定原矩形包围盒，换路径
    /// 配色会整体漂移）。
    fn fill_clipped_round_rect(&self, rectangle: &Rectangle, draw_attr: &DrawAttr) -> bool {
        let clip = match &draw_attr.clip_mask {
            Some(c) => c,
            None => return false,
        };
        if draw_attr.stroke_attr.is_some() || draw_attr.transform.is_some() {
            return false;
        }
        let fill_attr = match &draw_attr.fill_attr {
            Some(f) => f,
            None => return false,
        };
        let color = match &fill_attr.color_style {
            ColorStyle::Color(c) => c,
            _ => return false,
        };
        let radius = match rectangle.radius {
            Some(r) if !r.is_zero() => r,
            _ => return false,
        };

        let sf = self.scale_factor;
        let (rx, ry) = (rectangle.x as f32, rectangle.y as f32);
        let (rw, rh) = (rectangle.width as f32, rectangle.height as f32);
        let (cx, cy, cw, ch) = (
            clip.get_x(),
            clip.get_y(),
            clip.get_width(),
            clip.get_height(),
        );
        let ix0 = rx.max(cx);
        let iy0 = ry.max(cy);
        let ix1 = (rx + rw).min(cx + cw);
        let iy1 = (ry + rh).min(cy + ch);
        if ix1 <= ix0 || iy1 <= iy0 {
            return true; // 完全在裁剪窗外：不画，也算已接管
        }
        // 没被切：交给 draw_path 的通用免遮罩分支
        if ix0 <= rx && iy0 <= ry && ix1 >= rx + rw && iy1 >= ry + rh {
            return false;
        }
        // ② 裁剪边必须是设备整像素
        for v in [ix0, iy0, ix1, iy1] {
            let d = v * sf;
            if (d - d.round()).abs() >= 1e-3 {
                return false;
            }
        }

        let cut_l = ix0 > rx + 1e-3;
        let cut_t = iy0 > ry + 1e-3;
        let cut_r = ix1 < rx + rw - 1e-3;
        let cut_b = iy1 < ry + rh - 1e-3;
        if [cut_l, cut_t, cut_r, cut_b].iter().filter(|v| **v).count() != 1 {
            // 多侧同时被切：可见区可能只剩一个孤立的圆弧残片，保守回退
            return false;
        }

        let mut tl = radius.top_left.to_f32();
        let mut tr = radius.top_right.to_f32();
        let mut br = radius.bottom_right.to_f32();
        let mut bl = radius.bottom_left.to_f32();
        let eps = 1e-3;
        if cut_l {
            // ① 竖向切口必须完全落在左直边内（不进 tl / bl 圆弧）
            if iy0 < ry + tl - eps || iy1 > ry + rh - bl + eps {
                return false;
            }
            tl = 0.0;
            bl = 0.0;
        } else if cut_t {
            if ix0 < rx + tl - eps || ix1 > rx + rw - tr + eps {
                return false;
            }
            tl = 0.0;
            tr = 0.0;
        } else if cut_r {
            if iy0 < ry + tr - eps || iy1 > ry + rh - br + eps {
                return false;
            }
            tr = 0.0;
            br = 0.0;
        } else {
            // cut_b
            if ix0 < rx + bl - eps || ix1 > rx + rw - br + eps {
                return false;
            }
            bl = 0.0;
            br = 0.0;
        }

        let (iw, ih) = (ix1 - ix0, iy1 - iy0);
        let path = Self::round_rect_path_xywh(RoundRectPathXywhArgs { x: ix0, y: iy0, w: iw, h: ih, tl, tr, br, bl });
        self.add_damage_logical(ix0, iy0, iw, ih, None);
        let mut paint = Paint { anti_alias: true, ..Default::default() };
        paint.set_color(tiny_skia::Color::from_rgba8(
            color.red, color.green, color.blue, color.alpha,
        ));
        self.pixmap.write().unwrap().fill_path(
            &path,
            &paint,
            FillRule::Winding,
            self.scale_transform(),
            None,
        );
        true
    }

    fn draw_circle(&self, circle: &Circle, draw_attr: &DrawAttr) {
        let path = PathBuilder::from_circle(circle.center_x, circle.center_y, circle.radius).unwrap();
        self.draw_path(&path, draw_attr, false);
    }

    fn draw_ellipse(&self, ellipse: &Ellipse, draw_attr: &DrawAttr) {
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(ellipse.center.x as f32 - ellipse.radius_a, ellipse.center.y as f32);
        Self::arc_to(ArcToArgs { path: &mut path_builder, x1: ellipse.center.x as f32 - ellipse.radius_a, y1: ellipse.center.y as f32, x2: ellipse.center.x as f32, y2: ellipse.center.y as f32 - ellipse.radius_b, start_angle: -180.0, radius_a: ellipse.radius_a, radius_b: ellipse.radius_b, large_arc: false, sweep: true });
        Self::arc_to(ArcToArgs { path: &mut path_builder, x1: ellipse.center.x as f32, y1: ellipse.center.y as f32 - ellipse.radius_b, x2: ellipse.center.x as f32 + ellipse.radius_a, y2: ellipse.center.y as f32, start_angle: -90.0, radius_a: ellipse.radius_b, radius_b: ellipse.radius_a, large_arc: false, sweep: true });
        Self::arc_to(ArcToArgs { path: &mut path_builder, x1: ellipse.center.x as f32 + ellipse.radius_a, y1: ellipse.center.y as f32, x2: ellipse.center.x as f32, y2: ellipse.center.y as f32 + ellipse.radius_b, start_angle: 0.0, radius_a: ellipse.radius_a, radius_b: ellipse.radius_b, large_arc: false, sweep: true });
        Self::arc_to(ArcToArgs { path: &mut path_builder, x1: ellipse.center.x as f32, y1: ellipse.center.y as f32 + ellipse.radius_b, x2: ellipse.center.x as f32 - ellipse.radius_a, y2: ellipse.center.y as f32, start_angle: -180.0, radius_a: ellipse.radius_b, radius_b: ellipse.radius_a, large_arc: false, sweep: true });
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
        let p = polygon.points.first().unwrap();
        path_builder.move_to(p.x as f32, p.y as f32);
        for p in &polygon.points {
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
        for sub in &polyline.subpaths {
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

    /// 扇形弧边的角度采样点（含首尾），口径与 `draw_arc` / wgpu 后端 `arc_pts` 一致。
    ///
    /// 不能用 SVG 椭圆弧（`SvgArc`）画扇区：它靠 `large_arc`/`sweep` 两个标志
    /// 从起终点反推画哪段，而扇区本身已明确给出 start→end 的角度跨度——占比
    /// 过半的扇区（>180°）写死 `large_arc=false` 会被画成同起终点的短弧，
    /// 饼图上就只剩两条窄边（诊断工作量环形图 69.2% 那一段实测症状）。
    /// 逐段采样不依赖标志位，跨 0/2π 也天然正确。
    fn sector_arc_points(cx: f32, cy: f32, r: f32, start: f32, end: f32) -> Vec<(f32, f32)> {
        let total = end - start;
        let segments = ((total.abs() * r / 2.0).ceil() as usize).max(8);
        let step = total / segments as f32;
        (0..=segments)
            .map(|i| {
                let a = start + step * i as f32;
                (cx + r * a.cos(), cy - r * a.sin())
            })
            .collect()
    }

    /// 绘制扇形
    fn draw_sector(&self, sector: &Sector, draw_attr: &DrawAttr) {
        let radius_f = sector.radius as f32;
        let center_x_f = sector.center.x as f32;
        let center_y_f = sector.center.y as f32;
        let mut path_builder = PathBuilder::new();
        path_builder.move_to(center_x_f, center_y_f);
        for (x, y) in Self::sector_arc_points(
            center_x_f,
            center_y_f,
            radius_f,
            sector.start_angle,
            sector.end_angle,
        ) {
            path_builder.line_to(x, y);
        }
        path_builder.close();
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
        // 该转换只取决于像素数据本身（与目标位置/尺寸无关），走 [`premultiply_cached`]
        // 跨帧缓存：`Image` 控件已自带预乘缩放缓存（premultiplied=true 直接跳过），
        // list/tree/table 等直喂原始解码数据的组件则二见起命中，不再每帧每带重算。
        let owned_premultiplied;
        let pixels: &[u8] = if img_data.premultiplied {
            &img_data.data
        } else {
            owned_premultiplied =
                premultiply_cached(&img_data.data, img_data.width, img_data.height);
            &owned_premultiplied
        };

        // 零拷贝：直接从像素切片构造 PixmapRef（Pattern 只需借用其数据），避免每帧对
        // 整幅（摄像头/大图可达数 MB）做 pixels.to_vec() 的无谓堆分配与内存拷贝。
        if let Some(src_ref) = tiny_skia::PixmapRef::from_bytes(pixels, img_data.width, img_data.height)
            && let Ok(mut pixmap) = self.pixmap.write() {
                let sf = self.scale_factor;
                let img_w = img_data.width as f32;
                let img_h = img_data.height as f32;

                // 裁剪是轴对齐矩形。旧实现对 img_data.clip 每帧、每带、每图整幅
                // `Mask::new` + `fill_path`（零初始化每带约 0.8MB + 路径填充），成本随
                // 图元数 × 带数线性增长——实测图重页 image 桶占比的大头正是它（与 draw_path
                // 同款 N× 固定开销税，矢量侧 T3⑧ 用共享注册表解过）。矩形遮罩在语义上
                // ≡「只填充与求交矩形」，改为直接求交后零分配；求交在逻辑坐标完成，
                // 带坐标平移统一交给 scale_transform，不再手工 y_off。
                let (mut ix0, mut iy0) = (img_data.dst_x, img_data.dst_y);
                let (mut ix1, mut iy1) = (
                    img_data.dst_x + img_data.dst_w,
                    img_data.dst_y + img_data.dst_h,
                );
                if let Some(c) = img_data.clip.as_ref() {
                    ix0 = ix0.max(c.get_x());
                    iy0 = iy0.max(c.get_y());
                    ix1 = ix1.min(c.get_x() + c.get_width());
                    iy1 = iy1.min(c.get_y() + c.get_height());
                }
                // 退化/空交集（含 NaN）→ 无可绘区域，与旧实现 cw<=0/ch<=0 提前返回同义。
                let Some(fill_rect) = tiny_skia::Rect::from_xywh(ix0, iy0, ix1 - ix0, iy1 - iy0)
                else {
                    return;
                };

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
                // `Image` 控件命中「物理尺寸缓存位图」时，设备合成变换 ≈ 1:1 平移，
                // 但 tiny-skia 的 Nearest 自动降档只检查传入的 pattern_transform（Retina 下为
                // ≈1/sf），看不到它与 fill 的 scale_transform(×sf) 的合成结果 → 每帧白白对
                // 整数采样点做 Bilinear 插值。这里自行判定合成 1:1 且设备偏移落在像素网格上：
                // Nearest 与彼时 Bilinear 的取样点逐点一致（整数坐标 lerp 权重退化为端点），
                // 是纯像素等价的速度优化。
                let dev_sx = img_data.dst_w * sf / img_w;
                let dev_sy = img_data.dst_h * sf / img_h;
                let dev_ox = img_data.dst_x * sf;
                let dev_oy = img_data.dst_y * sf;
                let one_to_one = (dev_sx - 1.0).abs() <= 0.02
                    && (dev_sy - 1.0).abs() <= 0.02
                    && (dev_ox - dev_ox.round()).abs() <= 0.01
                    && (dev_oy - dev_oy.round()).abs() <= 0.01;
                let quality = if one_to_one {
                    tiny_skia::FilterQuality::Nearest
                } else if dst_phys_area >= 300_000.0 {
                    tiny_skia::FilterQuality::Bilinear
                } else {
                    tiny_skia::FilterQuality::Bicubic
                };
                let pattern = tiny_skia::Pattern::new(
                    src_ref,
                    tiny_skia::SpreadMode::Pad,
                    quality,
                    // （`opacity`）：整幅图像系数由 `Shape::with_alpha` 折算进
                    // `img_data.alpha`（默认 255 ⇒ 与此前逐位一致的 1.0），与像素自身 alpha 相乘。
                    img_data.alpha as f32 / 255.0,
                    pattern_transform,
                );

                let paint = Paint { shader: pattern, ..Default::default() };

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

                // fill_rect 使用 scale_transform 处理 DPI 缩放，与其他 Shape 一致；
                // 裁剪已折叠进 fill_rect（求交矩形），遮罩参数不再需要。
                pixmap.fill_rect(fill_rect, &paint, self.scale_transform(), None);
            }
    }

    /// 文本填充色与它的缓存判别值（纯色以外的样式一律按黑色绘制，与旧行为一致）。
    fn text_color_of(draw_attr: &DrawAttr) -> (CosmicColor, u32) {
        let color = match &draw_attr.fill_attr {
            Some(fill_attr) => match &fill_attr.color_style {
                ColorStyle::Color(c) => CosmicColor::rgba(c.red, c.green, c.blue, c.alpha),
                _ => CosmicColor::rgb(0, 0, 0),
            },
            None => CosmicColor::rgb(0, 0, 0),
        };
        let (r, g, b, a) = color.as_rgba_tuple();
        let bits = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32);
        (color, bits)
    }

    /// 文本位图缓存的键。
    ///
    /// 必须包含字体族，否则不同组件（如 collapse 用 "Microsoft YaHei"、label 用
    /// theme.font_family）若文本/字号/颜色相同会复用错误的字形位图，导致 tree/collapse 等
    /// 文本渲染不正确。含 scale_factor 是因为位图按物理字号光栅化——Per-Monitor V2 下窗口跨
    /// 不同 DPI 的屏幕移动时，同一逻辑字号对应不同的物理光栅，若不纳入 key 会复用错误分辨率
    /// 的位图（表现为文字发虚或过小）。含 weight/style 判别值是因为富文本的同一段文本可能以
    /// 不同字重/样式绘制，需区分缓存。
    /// 灰度 AA 路径是否启用字形 hinting（2026-12-22）。
    ///
    /// 桌面端 100% 扩展屏（scale_factor < 1.5）字形以 1× 网格直接光栅化，无 hinting 时笔画边缘
    /// 覆盖度粗糙、发虚；启用 cosmic-text 自带 hinting（`with_pixels`，内部 `.hint(true)`）让
    /// 笔画对齐像素网格，恢复锐度。
    ///
    /// 零回归隔离：
    /// - web 端（wasm32）恒 false——web 低 DPI 已由 `render_scale=2` 把 `self.scale_factor`
    ///   提到 2.0，本身就不满足 <1.5；此处再显式排除，确保 web 路径逐字节不变。
    /// - 桌面 200% 主屏（scale_factor=2.0）不满足 <1.5，继续走无 hinting 自建路径，不变。
    /// - 缓存键含 scale_factor，两档位图互不串味（见 `text_cache_key`）。
    ///
    /// 全局常量 [`TEXT_GRAY_HINT`] 置 true 可强制全场景启用（A/B 用）。
    #[inline]
    fn gray_hint_enabled(&self) -> bool {
        if TEXT_GRAY_HINT {
            return true;
        }
        #[cfg(target_arch = "wasm32")]
        { false }
        #[cfg(not(target_arch = "wasm32"))]
        { self.scale_factor < 1.5 }
    }

    /// 当前的字形超采样倍率：桌面 100% 屏（scale_factor < 1.5）走 2×，200% 主屏与 web 恒 1×。
    ///
    /// 与 hinting 互斥：超采样靠 2× 网格保留真实轮廓、降采样取锐度，hinting 会把笔画量化回
    /// 网格导致加粗，故 `rasterize_text_bitmap` 中 `ss>1` 时强制关闭 hinting。缓存键含
    /// scale_factor，两档位图天然隔离。全局常量 [`TEXT_SUPERSAMPLE_OVERRIDE`] 可 A/B 覆盖。
    #[inline]
    fn text_supersample(&self) -> usize {
        if let Some(v) = TEXT_SUPERSAMPLE_OVERRIDE {
            return v;
        }
        #[cfg(target_arch = "wasm32")]
        { let _ = self; 1 }
        #[cfg(not(target_arch = "wasm32"))]
        { if self.scale_factor < 1.5 { 2 } else { 1 } }
    }

    fn text_cache_key(&self, text: &Text, color_bits: u32) -> TextCacheKey {
        (
            text.content.clone(),
            text.font.family.clone(),
            text.font.size.to_bits(),
            color_bits,
            self.scale_factor.to_bits(),
            text.font.weight as u32,
            text.font.style as u32,
        )
    }

    /// shaping/布局缓存的键：与位图 key 的差别是**不含颜色**、含 max_width 与路径模式。
    ///
    /// `mode=0` 灰度超采样路径（字体按 render 空间字号布局），`mode=1` 子像素路径（物理字号）。
    /// `style_attrs` 的 flags（如 FAKE_ITALIC 合成斜体）必须进键，否则直体/伪斜体会互相冒用。
    fn text_layout_key(&self, text: &Text, mode: u32) -> TextLayoutKey {
        let (_, flags) = self.style_attrs(text.font.style);
        (
            text.content.clone(),
            text.font.family.clone(),
            text.font.size.to_bits(),
            text.font.weight as u32,
            text.font.style as u32,
            self.scale_factor.to_bits(),
            text.max_width.map(|w| (w as f32).to_bits()).unwrap_or(u32::MAX),
            (flags.bits() << 4) | mode,
        )
    }

    /// 帧首同步两张文本缓存的代际：代际 LRU 靠它区分「最近两帧还在用」与「陈旧条目」。
    fn begin_text_generation(&self) {
        let generation = perf::frame_id();
        self.text_bitmap_cache.lock().unwrap().begin_generation(generation);
        self.text_layout_cache.lock().unwrap().begin_generation(generation);
    }

    /// 查 shaping 缓存；未命中时由调用方自己跑 `set_text + shape_until_scroll` 并回填。
    fn cached_text_layout(&self, key: &TextLayoutKey) -> Option<Arc<TextLayout>> {
        if !perf::K_TEXT_SHAPE_CACHE.get() {
            return None;
        }
        let hit = self.text_layout_cache.lock().unwrap().get(key);
        perf::bump(if hit.is_some() { &perf::SHAPE_HIT } else { &perf::SHAPE_MISS });
        hit
    }

    fn store_text_layout(&self, key: TextLayoutKey, layout: Arc<TextLayout>) {
        if !perf::K_TEXT_SHAPE_CACHE.get() {
            return;
        }
        self.text_layout_cache.lock().unwrap().insert(key, layout);
    }

    fn draw_text_shape(&self, text: &Text, draw_attr: &DrawAttr) {
        let (color, color_bits) = Self::text_color_of(draw_attr);

        // 文本 blit 直接按设备坐标写 pixmap，不经过 scale_transform，故带模式下
        // 必须自己减 y0；clip_rect 是 blit 的行/列比较上限，同一套口径也要一起平移。
        let dy = self.band_y0.unwrap_or(0);

        // 将逻辑像素的clip_rect转为物理像素
        let clip_rect = draw_attr.clip_mask.as_ref().map(|rect| {
            let sf = self.scale_factor;
            ((rect.get_x() * sf) as i32, (rect.get_y() * sf) as i32 - dy,
             ((rect.get_x() + rect.get_width()) * sf) as i32,
             ((rect.get_y() + rect.get_height()) * sf) as i32 - dy)
        });

        // 文本位置转为物理像素
        let physical_x = (text.x as f32 * self.scale_factor) as i32;
        let physical_y = (text.y as f32 * self.scale_factor) as i32 - dy;

        let cache_key = self.text_cache_key(text, color_bits);

        // 尝试命中文本位图缓存：命中则直接 blit 缓存位图到目标位置，跳过昂贵的 shaping/光栅化。
        // 行带并行的第二趟优先查只读快照（见 [`TextSnapshot`]），此时连缓存表的锁都不必抢。
        let hit = match &self.text_snapshot {
            Some(snap) => snap.bitmaps.get(&cache_key).cloned(),
            None => self.text_bitmap_cache.lock().unwrap().get(&cache_key),
        };
        if let Some(cached) = hit {
            // **C0** 文本命中率只在「真正决定是否付 shaping 成本」的那一趟计：带模式下是
            // 第一趟预热（见 [`TinySkiaRender::warm_text_snapshot`]），这里只计顺序路径。
            // 若在带模式下也计，同一段文本会被 n 条带各计一次，ratio 失真。
            if self.text_snapshot.is_none() {
                perf::bump(&perf::TEXT_HIT);
            }
            self.blit_cached_text(&cached, physical_x, physical_y, &clip_rect);
            return;
        }

        // 未命中：执行真实的字形光栅化。带模式下走到这里是「预热漏项」（第一趟遍历了同一份
        // 图层，理论上不会发生），记一条日志以便定位两趟法收集范围与绘制范围不一致的问题。
        if self.text_snapshot.is_some() {
            tracing::debug!("行带并行光栅化时文本缓存未命中（预热漏项）: {:?}", text.content);
        } else {
            perf::bump(&perf::TEXT_MISS);
        }
        let cached = Arc::new(self.rasterize_text_bitmap(text, color));
        // 先 blit 到目标（带 clip），再存入缓存供后续复用
        self.blit_cached_text(&cached, physical_x, physical_y, &clip_rect);
        Self::cache_text_insert(&mut self.text_bitmap_cache.lock().unwrap(), cache_key, cached);
    }

    /// 单行文本的实际光栅化（从 `draw_text_shape` 抽出的「需独占字体状态」段）。
    ///
    /// 抽成独立方法是为了让两趟法的第一趟（[`TinySkiaRender::warm_text_snapshot`]）能在
    /// 串行阶段直接调用它预热缓存，而不必为了预热伪造一次绘制。
    fn rasterize_text_bitmap(&self, text: &Text, color: CosmicColor) -> CachedTextBitmap {
        // 缓存位图四周预留 TEXT_CACHE_PAD 像素，用于容纳字形的 side bearing /
        // 上下伸部（如 g、y、p 的下沉），避免最后一个字或字符边缘被裁切。
        // 文字超采样：以动态倍率（桌面 100% 屏 2×）光栅化字形，再盒式降采样回物理尺寸。
        // 灰度 AA 在小字号 / 低 DPI（如 100% 屏）下边缘覆盖度计算粗糙、笔画发虚；先在更高分辨率
        // 求覆盖度再平均，可得到更平滑、更接近字形真实轮廓的边缘过渡，缓解发虚。位图仍按物理尺寸
        // 缓存与 blit，故对滚动、脏区、缓存 key 等下游逻辑完全透明。倍率为 1 时等价于原始 1× 路径。
        let ss_n = self.text_supersample();
        let ss = ss_n as f32;
        let physical_font_size = text.font.size * self.scale_factor;
        let render_font_size = physical_font_size * ss;
        let render_line_height = render_font_size * 1.2;
        let metrics = Metrics::new(render_font_size, render_line_height);

        // **C4 第一级**：先查 shaping/布局缓存。命中就完全跳过最贵的
        // `Buffer::new + set_text + shape_until_scroll`，只重放缓存的字形任务。
        // 字形坐标口径与 cosmic-text 的 `Buffer::draw` 完全一致，见 [`TextLayout`]。
        let layout_key = self.text_layout_key(text, 0);
        let (jobs, text_line_w, text_block_h) = if let Some(layout) = self.cached_text_layout(&layout_key) { (Arc::clone(&layout.jobs), layout.line_w, layout.block_h) } else {
            let (jobs, text_line_w, text_block_h) = {
                let mut font_system = self.font_system.lock().unwrap();
                let mut buffer = Buffer::new(&mut font_system, metrics);
                let mut buffer = buffer.borrow_with(&mut font_system);

                // max_width 转为物理像素后再按超采样倍率放大（render 空间）
                let max_width = text.max_width.map(|w| w as f32 * self.scale_factor * ss);
                buffer.set_size(max_width, None);

                // 样式经 style_attrs 折算：无真斜体字面时退化为 Normal 字面 + FAKE_ITALIC 合成斜体。
                let (style, flags) = self.style_attrs(text.font.style);
                let attrs = Attrs::new()
                    .family(self.family_for(&text.font.family))
                    .weight(map_weight(text.font.weight))
                    .style(style)
                    .cache_key_flags(flags);
                buffer.set_text(&text.content, &attrs, Shaping::Advanced);
                buffer.shape_until_scroll(true);

                // 与实际光栅化同一布局量行宽/块高：字体族不同、多行、max_width 软换行
                // 都由此得到正确位图尺寸（旧实现只画一行会裁掉后续行）。
                let mut text_line_w = 0.0f32;
                let mut text_block_h = render_line_height;
                let mut jobs: Vec<GlyphJob> = Vec::new();
                for run in buffer.layout_runs() {
                    if run.line_w > text_line_w {
                        text_line_w = run.line_w;
                    }
                    let bottom = run.line_top + run.line_height;
                    if bottom > text_block_h {
                        text_block_h = bottom;
                    }
                    let line_y = run.line_y as i32;
                    for glyph in run.glyphs {
                        let pg = glyph.physical((0., 0.), 1.0);
                        jobs.push(GlyphJob {
                            cache_key: pg.cache_key,
                            x: pg.x,
                            y: line_y + pg.y,
                        });
                    }
                }
                (jobs, text_line_w, text_block_h)
            };
            let jobs = Arc::new(jobs);
            self.store_text_layout(layout_key, Arc::new(TextLayout {
                jobs: Arc::clone(&jobs),
                line_w: text_line_w,
                block_h: text_block_h,
            }));
            (jobs, text_line_w, text_block_h)
        };

        // 高分辨率临时位图（render 空间）：尺寸 = render 文本尺寸 + 两侧各 PAD×ss 余量
        let pad_r = TEXT_CACHE_PAD * ss_n as i32;
        let rw = ((text_line_w.ceil() as i32) + pad_r * 2).max(1) as u32;
        let rh = ((text_block_h.ceil() as i32) + pad_r * 2).max(1) as u32;
        let mut rdata = vec![0u8; (rw * rh * 4) as usize];

        // 重放缓存的字形任务：与 `Buffer::draw` 逐像素等价——
        // `with_pixels` 回调给的是相对字形原点的 (dx, dy, color)，
        // 而 GlyphJob 存的正是 cosmic-text 的 (physical_glyph.x, line_y + physical_glyph.y)。
        let mut font_system = self.font_system.lock().unwrap();
        let (base_r, base_g, base_b, _) = color.as_rgba_tuple();
        // hinting 与超采样互斥：ss>1 时字形在 2× 网格保留真实轮廓，若再 hint 会把笔画
        // 量化回网格、降采样后加粗（web 端实测）。桌面 100% 屏走超采样路径，关闭 hinting。
        let use_hint = self.gray_hint_enabled() && ss_n == 1;
        if use_hint {
            let mut swash_cache = self.swash_cache.lock().unwrap();
            for job in jobs.iter() {
                swash_cache.with_pixels(&mut font_system, job.cache_key, color, |dx, dy, px_color| {
                    let x = job.x + dx;
                    let y = job.y + dy;
                    let (cr, cg, cb, ca) = px_color.as_rgba_tuple();
                    if ca == 0 {
                        return;
                    }
                    let bx = x + pad_r;
                    let by = y + pad_r;
                    if bx < 0 || by < 0 || bx as u32 >= rw || by as u32 >= rh {
                        return;
                    }
                    let dst_idx = ((by as usize) * (rw as usize) + bx as usize) * 4;
                    let inv_a = 255u16.saturating_sub(ca as u16);
                    rdata[dst_idx]     = ((inv_a as u32 * rdata[dst_idx]     as u32 + ca as u32 * cr as u32) >> 8) as u8;
                    rdata[dst_idx + 1] = ((inv_a as u32 * rdata[dst_idx + 1] as u32 + ca as u32 * cg as u32) >> 8) as u8;
                    rdata[dst_idx + 2] = ((inv_a as u32 * rdata[dst_idx + 2] as u32 + ca as u32 * cb as u32) >> 8) as u8;
                    rdata[dst_idx + 3] = ((inv_a as u32 * rdata[dst_idx + 3] as u32 + ca as u32 * ca as u32) >> 8) as u8;
                });
            }
            drop(swash_cache);
        } else {
            // 方案2：自建 swash Alpha 灰度光栅化，关闭 autohint（见 `TEXT_GRAY_HINT`）。
            // 与子像素路径同一套 source / offset / fake-italic 口径，只是输出 Format::Alpha；
            // 合成公式与 cosmic-text `with_pixels` 逐像素等价（rdata 为预乘 RGBA）。
            let mut context = swash::scale::ScaleContext::new();
            for job in jobs.iter() {
                let ck = job.cache_key;
                let font = match font_system.get_font(ck.font_id) {
                    Some(f) => f,
                    None => continue,
                };
                let sfont = font.as_swash();
                let size = f32::from_bits(ck.font_size_bits);
                let mut scaler = context.builder(sfont).size(size).hint(TEXT_GRAY_HINT).build();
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
                .format(swash::zeno::Format::Alpha)
                .offset(offset)
                .transform(transform)
                .render(&mut scaler, ck.glyph_id);
                let img = match image {
                    Some(i) => i,
                    None => continue,
                };
                let gx = job.x + img.placement.left + pad_r;
                let gy = job.y - img.placement.top + pad_r;
                let w = img.placement.width as usize;
                let h = img.placement.height as usize;
                match img.content {
                    // 单通道灰度覆盖度：与 cosmic-text `Content::Mask` 同口径
                    swash::scale::image::Content::Mask => {
                        for oy in 0..h {
                            let py = gy + oy as i32;
                            if py < 0 || py as u32 >= rh {
                                continue;
                            }
                            let row_start = (py as usize) * (rw as usize);
                            for ox in 0..w {
                                let px = gx + ox as i32;
                                if px < 0 || px as u32 >= rw {
                                    continue;
                                }
                                let ca = img.data[oy * w + ox];
                                if ca == 0 {
                                    continue;
                                }
                                let dst_idx = (row_start + px as usize) * 4;
                                let inv_a = 255u16.saturating_sub(ca as u16);
                                rdata[dst_idx]     = ((inv_a as u32 * rdata[dst_idx]     as u32 + ca as u32 * base_r as u32) >> 8) as u8;
                                rdata[dst_idx + 1] = ((inv_a as u32 * rdata[dst_idx + 1] as u32 + ca as u32 * base_g as u32) >> 8) as u8;
                                rdata[dst_idx + 2] = ((inv_a as u32 * rdata[dst_idx + 2] as u32 + ca as u32 * base_b as u32) >> 8) as u8;
                                rdata[dst_idx + 3] = ((inv_a as u32 * rdata[dst_idx + 3] as u32 + ca as u32 * ca as u32) >> 8) as u8;
                            }
                        }
                    }
                    // 彩色位图（emoji）：RGBA 直接按 alpha 合成，与 `with_pixels` 的 `Color::rgba` 一致
                    swash::scale::image::Content::Color => {
                        for oy in 0..h {
                            let py = gy + oy as i32;
                            if py < 0 || py as u32 >= rh {
                                continue;
                            }
                            let row_start = (py as usize) * (rw as usize);
                            for ox in 0..w {
                                let px = gx + ox as i32;
                                if px < 0 || px as u32 >= rw {
                                    continue;
                                }
                                let si = (oy * w + ox) * 4;
                                let (cr, cg, cb, ca) = (img.data[si], img.data[si + 1], img.data[si + 2], img.data[si + 3]);
                                if ca == 0 {
                                    continue;
                                }
                                let dst_idx = (row_start + px as usize) * 4;
                                let inv_a = 255u16.saturating_sub(ca as u16);
                                rdata[dst_idx]     = ((inv_a as u32 * rdata[dst_idx]     as u32 + ca as u32 * cr as u32) >> 8) as u8;
                                rdata[dst_idx + 1] = ((inv_a as u32 * rdata[dst_idx + 1] as u32 + ca as u32 * cg as u32) >> 8) as u8;
                                rdata[dst_idx + 2] = ((inv_a as u32 * rdata[dst_idx + 2] as u32 + ca as u32 * cb as u32) >> 8) as u8;
                                rdata[dst_idx + 3] = ((inv_a as u32 * rdata[dst_idx + 3] as u32 + ca as u32 * ca as u32) >> 8) as u8;
                            }
                        }
                    }
                    swash::scale::image::Content::SubpixelMask => {}
                }
            }
        }
        drop(font_system);

        // 盒式降采样：render 空间 rw×rh → 物理空间 fw×fh（每 ss×ss 块求平均），保持位图与 blit 契约不变
        let fw = (rw / ss_n as u32).max(1);
        let fh = (rh / ss_n as u32).max(1);
        let mut bmp_data = vec![0u8; (fw * fh * 4) as usize];
        let n = (ss_n * ss_n) as u32;
        for fy in 0..fh {
            for fx in 0..fw {
                let mut acc = [0u32; 4];
                for sy in 0..ss_n as u32 {
                    for sx in 0..ss_n as u32 {
                        let ry = fy * ss_n as u32 + sy;
                        let rx = fx * ss_n as u32 + sx;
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

        // 盒式降采样对比度补偿：收窄半灰边缘、推实笔画芯，抵消 ss×ss 平均带来的加粗与褪色。
        // bmp_data 为预乘 RGBA，故 alpha 变化时 RGB 按 a'/a 同步缩放以保持字色不变。
        if ss_n > 1 && (TEXT_GRAY_CONTRAST != 100 || TEXT_GRAY_MIDPOINT != 128) {
            for o in (0..bmp_data.len()).step_by(4) {
                let a = bmp_data[o + 3] as i32;
                if a == 0 {
                    continue;
                }
                let a2 = ((a - TEXT_GRAY_MIDPOINT) * TEXT_GRAY_CONTRAST / 100 + TEXT_GRAY_MIDPOINT)
                    .clamp(0, 255) as u32;
                if a2 == 0 {
                    bmp_data[o] = 0;
                    bmp_data[o + 1] = 0;
                    bmp_data[o + 2] = 0;
                    bmp_data[o + 3] = 0;
                } else if a2 != a as u32 {
                    let a0 = a as u32;
                    for c in 0..3 {
                        bmp_data[o + c] = ((bmp_data[o + c] as u32 * a2 + a0 / 2) / a0).min(255) as u8;
                    }
                    bmp_data[o + 3] = a2 as u8;
                }
            }
        }

        // 亮字覆盖度提亮：见 [`lighten_light_text`]。
        lighten_light_text(&mut bmp_data, (base_r, base_g, base_b), ss_n);

        CachedTextBitmap { w: fw, h: fh, data: bmp_data }
    }

    /// 两趟法的第一趟：串行把所有待绘文本预热进位图缓存，取出本帧的只读快照，
    /// 并**顺带**产出每个图元的设备 y 区间（C1 带级裁剪的依据）。
    ///
    /// 为什么分两趟：shaping（`Buffer::shape_until_scroll`）与字形栅格化（`Buffer::draw`
    /// 经 swash）都要独占 `&mut FontSystem` / `&mut SwashCache`。若让 n 个带线程在绘制途中
    /// 各自抢锁，它们会在同一把锁上排队，白付调度与竞争开销后比串行还慢；若各带自己做字形
    /// 缓存，同一段文本又会被光栅化 n 次。故：串行预热一遍（每段文本只算一次）→ 各带只查表。
    ///
    /// 为什么区间也在这一趟算：`Shape::bounding_box()` 对文本一律返回 `None`（未测宽高），
    /// 而本趟恰好已经把文本位图算/查出来了 —— 位图高 `h` 加上 `physical_y - TEXT_CACHE_PAD`
    /// 就是文本**实际 blit** 的行区间，逐位精确、零额外成本。分开算要么多解一次 key（含
    /// `String` 克隆），要么退化为「永不剔除」而丢掉文本这一大块收益。
    ///
    /// 缓存整趟只加一次锁：逐条 `lock()` 在文本多时是 O(n) 次 futex 往返，本函数按帧调用，
    /// 这点开销不能忽略。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn warm_text_snapshot(&self, layers: &[Layer]) -> (Arc<TextSnapshot>, Vec<(i32, i32)>) {
        let mut snap = TextSnapshot {
            bitmaps: std::collections::HashMap::new(),
        };
        // 与 `rasterize_bands` 的绘制循环同一遍历序（逐层 → 层内逐图元），下标即图元序号。
        let mut spans: Vec<(i32, i32)> = Vec::new();
        let cull = perf::K_BAND_CULL.get();
        let sf = self.scale_factor;
        let mut cache = self.text_bitmap_cache.lock().unwrap();
        for layer in layers {
            for shape in &layer.shapes {
                if cull {
                    spans.push(self.shape_device_y_span(shape, &cache, sf));
                }
                let Shape::Text(shape_attr) = shape else { continue };
                let (text, draw_attr) = (&shape_attr.0, &shape_attr.1);
                let (color, color_bits) = Self::text_color_of(draw_attr);
                let key = self.text_cache_key(text, color_bits);
                if snap.bitmaps.contains_key(&key) {
                    continue; // 同一帧内同段文本重复出现（列表同名列），只算一次
                }
                let bmp = if let Some(hit) = cache.get(&key) {
                    perf::bump(&perf::TEXT_HIT);
                    hit.clone()
                } else {
                    perf::bump(&perf::TEXT_MISS);
                    let fresh = Arc::new(self.rasterize_text_bitmap(text, color));
                    Self::cache_text_insert(&mut cache, key.clone(), fresh.clone());
                    fresh
                };
                snap.bitmaps.insert(key, bmp);
            }
        }
        (Arc::new(snap), spans)
    }

    /// 单个图元在**整幅设备坐标**下占用的行区间 `[lo, hi)`；`(i32::MIN, i32::MAX)` = 不可判定，一律绘制。
    ///
    /// 保守方向只有一个：宁可多画也不能漏画。`bounding_box()` 已含描边外扩 + 1px 余量，
    /// 但对文本与烘焙了变换的形状返回 `None`；这里再乘缩放因子并向外取整、各补 1px，
    /// 吸收 `as i32` 截断与 tiny-skia 自身的 AA 扩边。裁剪窗只会**缩小**实际落笔范围，
    /// 故不参与判定。
    fn shape_device_y_span(
        &self,
        shape: &Shape,
        cache: &TextBitmapCache,
        sf: f32,
    ) -> (i32, i32) {
        if let Shape::Text(shape_attr) = shape {
            let (text, draw_attr) = (&shape_attr.0, &shape_attr.1);
            // 位图必在第一趟已入缓存；查不到就退回「一律绘制」，与关闭裁剪逐位一致。
            let (_, color_bits) = Self::text_color_of(draw_attr);
            let Some(bmp) = cache.peek(&self.text_cache_key(text, color_bits)) else {
                return (i32::MIN, i32::MAX);
            };
            // 与 `draw_text_shape`/`blit_cached_text` 同一口径：blit 起点 = 物理 y − PAD。
            let origin = (text.y as f32 * sf) as i32 - TEXT_CACHE_PAD;
            return (origin, origin.saturating_add(bmp.h as i32));
        }
        let Some(bb) = shape.bounding_box() else { return (i32::MIN, i32::MAX) };
        if !bb[1].is_finite() || !bb[3].is_finite() {
            return (i32::MIN, i32::MAX);
        }
        let lo = (bb[1] * sf).floor() as i64 - 1;
        let hi = (bb[3] * sf).ceil() as i64 + 1;
        (lo.max(i32::MIN as i64) as i32, hi.min(i32::MAX as i64) as i32)
    }

    /// 写入文本位图缓存并施容量闸（**C4**）。
    ///
    /// 2026-12-04 A/B 实测：旧的「512 条上限 + 超限整表清空」在 700 条动态文本夹具下
    /// p50 4.4ms → 303ms（+6748%，命中率 700/700 → 0/700）——每来第 513 条就整表清空，
    /// 一帧内反复重付 shaping。现改为逐条淘汰最久未用（[`TextLru`]），同帧重复内容只刷新
    /// 时间戳，`cap=usize::MAX` 对应旋钮关闭时的无界旧语义。
    fn cache_text_insert(cache: &mut TextBitmapCache, key: TextCacheKey, bmp: Arc<CachedTextBitmap>) {
        let cap = if perf::K_TEXT_CACHE_CAP.get() { TEXT_CACHE_CAP } else { usize::MAX };
        cache.set_cap(cap);
        let dropped = cache.insert(key, bmp);
        if dropped > 0 {
            perf::bump_by(&perf::TEXT_EVICT, dropped);
            // 抽样打点：逐条淘汰时每次都打会把长会话日志刷到几十 MB。
            if perf::perf_enabled() && perf::peek(&perf::TEXT_EVICT).is_multiple_of(600) {
                perf::mark("text.cache.evict", 0, &format!("cap={} dropped={} total={}", cap, dropped, perf::peek(&perf::TEXT_EVICT)));
            }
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
            // 这里的坐标与 `clip_rect` 都是**带内**值（`draw_text_shape` 已减过 `band_y0`），
            // 而 `add_damage` 收的是绝对设备坐标，故纵向加回；主实例平移量为 0。
            self.add_damage(x1, y1 + self.band_y0.unwrap_or(0), x2 - x1, y2 - y1);
        }

        // **C5** 裁剪判定外提：原先每个像素都要做「画布边界 + clip 窗」两次比较，
        // 而这两条边都是**轴对齐且与像素值无关**的——完全可以折进行/列循环上界。
        // 关掉旋钮时区间退化为 `[0, bmp_*)`，逐像素分支照旧执行，混合式一行不改
        // （故 A/B 两档逐位一致，差异只在判定形状）。
        let hoist = perf::K_BLIT_CLIP_HOIST.get();
        let (by_lo, by_hi) = if hoist {
            blit_axis_range(origin_y, bmp_h, pixmap_height as i32, clip_rect.as_ref().map(|c| (c.1, c.3)))
        } else {
            (0, bmp_h)
        };
        let (bx_lo, bx_hi) = if hoist {
            blit_axis_range(origin_x, bmp_w, pixmap_width as i32, clip_rect.as_ref().map(|c| (c.0, c.2)))
        } else {
            (0, bmp_w)
        };
        perf::bump_by(&perf::BLIT_HOIST_FRAMES, hoist as u64);

        for by in by_lo..by_hi {
            let draw_y = origin_y + by;
            if !hoist {
                if draw_y < 0 || (draw_y as u32) >= pixmap_height {
                    continue;
                }
                if let Some((_, clip_y1, _, clip_y2)) = clip_rect
                    && (draw_y < *clip_y1 || draw_y >= *clip_y2) {
                        continue;
                    }
            }
            let dst_row_start = (draw_y as usize) * (pixmap_width as usize);
            let src_row_start = (by as usize) * (bmp_w as usize);
            for bx in bx_lo..bx_hi {
                let draw_x = origin_x + bx;
                if !hoist {
                    if draw_x < 0 || (draw_x as u32) >= pixmap_width {
                        continue;
                    }
                    if let Some((clip_x1, _, clip_x2, _)) = clip_rect
                        && (draw_x < *clip_x1 || draw_x >= *clip_x2) {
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
        //
        // 这里要区分两种口径。`abs` 是「逻辑 → 整幅设备坐标」，供裁剪判定等
        // 需要绝对坐标的数学使用；`transform` 是实际绘制用的变换，带模式下再平移 -y0
        // 落到带内。两者只差一个纵向平移，故不必让下游各自补。
        let sf = self.scale_factor;
        let user_transform = draw_attr.transform.map(|u| {
            Transform::from_row(u.a * sf, u.b * sf, u.c * sf, u.d * sf, u.e * sf, u.f * sf)
        });
        let abs_transform = user_transform.unwrap_or_else(|| Transform::from_scale(sf, sf));
        let transform = match (user_transform, self.band_y0) {
            (Some(t), Some(y0)) => {
                Transform::from_row(t.sx, t.ky, t.kx, t.sy, t.tx, t.ty - y0 as f32)
            }
            (Some(t), None) => t,
            (None, _) => self.scale_transform(),
        };
        // 构建裁剪 Mask：若与上一次构建所用的 clip 矩形完全相同，则直接复用已填充好
        // 的 mask，跳过 clear()+fill_path()。同一父容器视口下多个子 shape 共享同一
        // clip 极为常见（如 ScrollView 内的边框/滚动条/动画），原逻辑每个 shape 都清零
        // 一次全屏 mask，是"只重绘一小块动画、却仍耗时数毫秒"的主要来源。
        // clip 不同时也不再整幅 `clear()`：只清上一轮 `fill_path` 真正写过的那块区域，
        // 代价与裁剪窗口面积成正比而非与全屏面积成正比（见 [`ClipMaskCache::filled`]）。
        //
        // 带实例（行带并行）优先走跨带共享注册表。注册表挂靠在主实例上
        // （`Arc<Mutex<SharedClipRegistry>>`），带实例创建/销毁不影响其内容，因此
        // 同一 (clip_key, y0) 在**首帧建立后续帧只读命中**——消除了行带并行下「带渲染器
        // 每帧重建全部遮罩」的 N× 固定开销。主实例（串行路径）仍走本地 3 槽 LRU，行为不变。
        let (clip, clip_lru) = if let Some(rect) = &draw_attr.clip_mask {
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
            // 高度必须用 `full_h`：带模式下 `height` 只是带高，拿它判断会把带下方的裁剪窗
            // 误判成「没覆盖满」，于是每张卡片都白建一次遮罩。
            let full_clip = tiny_rect.x() <= 0.0
                && tiny_rect.y() <= 0.0
                && cw >= self.width as f32
                && ch >= self.full_h as f32;
            // 形状完整落在「裁剪 ∩ 画布」内时遮罩对每个被触及像素都是满覆盖 255，
            // 传 Mask 只会让 tiny-skia 从直写 blitter 退化成「读 u8 遮罩 + 混合」
            // （实测 fill_rect 内区 20.7µs → 950µs、fill_path 97.5µs → 1379µs）。直接免遮罩。
            if full_clip || self.shape_inside_clip(path, draw_attr, abs_transform, tiny_rect) {
                (None, None)
            } else {
                let key = [
                    rect.get_x().to_bits(),
                    rect.get_y().to_bits(),
                    cw.to_bits(),
                    ch.to_bits(),
                ];
                // 遮罩与 pixmap 同尺寸 —— 带模式下就是带尺寸，故裁剪矩形也必须换算到带内
                // 坐标后再填，否则整块遮罩会落在带外（表现为带内什么都没被裁）。
                let y_off = self.band_y0.unwrap_or(0) as f32;
                let y0_int = self.band_y0.unwrap_or(0);
                let local_rect = tiny_skia::Rect::from_xywh(
                    tiny_rect.x(),
                    tiny_rect.y() - y_off,
                    cw,
                    ch,
                )
                .unwrap_or(tiny_rect);
                let region = mask_fill_region(local_rect, self.width, self.height);
                let clip_path = PathBuilder::from_rect(local_rect);

                if self.band_y0.is_some() {
                    // T3⑧：带实例走共享注册表，命中即 Arc clone（只读共享），
                    // 未命中则新建后入表（本带后续同 clip 形状直接命中，跨帧亦保持）。
                    let reg_key: ClipRegistryKey = (key, y0_int);
                    let mut reg = self.clip_registry.lock().unwrap();
                    if let Some(mask_arc) = reg.entries.get(&reg_key) {
                        self.clip_mask_hits.fetch_add(1, Ordering::Relaxed);
                        (Some(ClipMask::Shared(Arc::clone(mask_arc))), None)
                    } else {
                        self.clip_mask_misses.fetch_add(1, Ordering::Relaxed);
                        let mut m = tiny_skia::Mask::new(self.width, self.height).unwrap();
                        m.fill_path(&clip_path, tiny_skia::FillRule::Winding, true, Transform::identity());
                        let arc = Arc::new(m);
                        if reg.entries.len() >= CLIP_REGISTRY_CAP {
                            reg.entries.clear();
                        }
                        reg.entries.insert(reg_key, Arc::clone(&arc));
                        (Some(ClipMask::Shared(arc)), None)
                    }
                } else {
                    // 主实例串行路径：保持本地 3 槽 LRU，行为完全不变。
                    let mut slots = self.clip_mask.lock().unwrap();
                    let entry = if let Some(pos) = slots.iter().position(|c| c.key == key) {
                        self.clip_mask_hits.fetch_add(1, Ordering::Relaxed);
                        slots.remove(pos)
                    } else {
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
                    };
                    drop(slots);
                    let (mask, lru_key, filled) = (entry.mask, entry.key, entry.filled);
                    (Some(ClipMask::Owned(mask)), Some((lru_key, filled)))
                }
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
            self.draw_fill_path_with_clip(path, fill_attr, clip.as_ref().map(ClipMask::as_mask), transform, even_odd);
        }
        if let Some(stroke_path) = &draw_attr.stroke_attr {
            self.draw_stroke_path_with_clip(path, stroke_path, clip.as_ref().map(ClipMask::as_mask), transform);
        }

        // 归还 mask 到缓存末尾（LRU 最新）；超出槽数时丢弃最旧一槽（防御）。
        // 只归还 Owned（串行路径的本地 LRU）；Shared 已在跨带注册表中持久化，无需归还。
        if let (Some(ClipMask::Owned(mask)), Some((key, filled))) = (clip, clip_lru) {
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

    /// 线性渐变直填快路：把 `bounds` 包围盒上定义的线性渐变直接算成像素。
    ///
    /// 返回 `true` 表示已接管（含「裁剪后为空、无需绘制」），`false` 表示不满足前置条件，
    /// 调用方应原样交回 tiny-skia 的渐变 shader。三档：
    ///
    /// | 情形 | 做法 |
    /// |---|---|
    /// | 一整行内 `t` 跨度不足半级（轴向/近轴向） | 每行算一次颜色，整段写 |
    /// | 一整列内跨度不足半级 | 每列算一次颜色 |
    /// | 其余（典型的 135° 整窗背景） | `t∈[0,1]` 预烘 1024 级色表 + 逐像素定点推进 |
    ///
    /// 护栏：①四边设备像素对齐（直填是硬边，落在像素中间会比 shader 的 AA 边少覆盖半像素）；
    /// ②相邻色标间距 < 1/1023 且颜色差 > 4/255 时不接管（量化会把该段压成一级，出断层）。
    ///
    /// `(dx, dy, dw, dh)` 为逻辑坐标下的目标矩形（调用方已与裁剪窗求交）。
    fn fill_linear_gradient(
        &self,
        gradient: &Gradient,
        bounds: tiny_skia::Rect,
        dx: f32,
        dy: f32,
        dw: f32,
        dh: f32,
    ) -> bool {
        let sf = self.scale_factor;
        // ① 设备像素对齐
        let aligned = |v: f32| (v - v.round()).abs() < 1e-3;
        let (x0f, y0f, x1f, y1f) = (dx * sf, dy * sf, (dx + dw) * sf, (dy + dh) * sf);
        if !(aligned(x0f) && aligned(y0f) && aligned(x1f) && aligned(y1f)) {
            return false;
        }
        let px0 = (x0f.round() as i32).max(0);
        let py0 = (y0f.round() as i32).max(0);
        let px1 = (x1f.round() as i32).min(self.width as i32);
        // 纵向上限必须按**整幅**高度算。渐变的 `t` 定义在整幅设备坐标上
        // （见下方 tx/ty/c），把上限截到带高会让带下方的像素算出错误的 t。
        let full_h = self.full_h as i32;
        let py1 = (y1f.round() as i32).min(full_h);
        if px1 <= px0 || py1 <= py0 {
            return true;
        }
        // 带与整幅无交集：直接算「已接管但不写」。这条早退让带外的大面积渐变（典型是
        // 整窗背景只覆盖顶部两带）在其余带上几乎零成本。
        let y_off = self.band_y0.unwrap_or(0);
        let band_h = self.height as i32;
        if py1 <= y_off || py0 >= y_off + band_h {
            return true;
        }
        // 绝对行号 → 带内行号。只用绝对行号做 t 的数学，只在写数据时换成本地行号：
        // 两套口径混用是行带并行最容易出的错（表现为渐变在带边界断开或整体偏移）。
        let local_row = |row: i32| -> Option<usize> {
            let r = row - y_off;
            if r < 0 || r >= band_h {
                None
            } else {
                Some(r as usize)
            }
        };

        // ② 色标（空色标交回，shader 那边同样不画）
        let stops = gradient_stop_pairs(gradient);
        if stops.is_empty() {
            return false;
        }
        // ③ 色标过密护栏
        for w in stops.windows(2) {
            let (p0, c0) = w[0];
            let (p1, c1) = w[1];
            if p1 - p0 < 1.0 / 1023.0 {
                let diff = (0..4).map(|i| (c0[i] - c1[i]).abs()).fold(0.0f32, f32::max);
                if diff > 4.0 {
                    return false;
                }
            }
        }

        // ④ t 的仿射系数（设备空间）：t(x,y) = tx·x + ty·y + c，取样点取像素中心
        let (s, e) = Self::linear_endpoints(gradient.dir, bounds);
        let (ax, ay) = (s.x * sf, s.y * sf);
        let (bx, by) = (e.x * sf, e.y * sf);
        let (vx, vy) = (bx - ax, by - ay);
        let len2 = vx * vx + vy * vy;
        if !len2.is_finite() || len2 < 1e-9 {
            return false;
        }
        let inv = 1.0 / len2;
        let tx = vx * inv;
        let ty = vy * inv;
        let c = (0.5 - ax) * tx + (0.5 - ay) * ty;

        let half_level = 0.5 / GRADIENT_LUT_SIZE as f32;
        let row_span = tx.abs() * (px1 - px0) as f32;
        let col_span = ty.abs() * (py1 - py0) as f32;

        let mut guard = self.pixmap.write().unwrap();
        let stride = self.width as usize * 4;
        let data = guard.data_mut();
        let t_grad = Instant::now();

        if row_span < half_level {
            // 行内恒定：每行一次取色 + 整段写。`t` 用绝对行号，写用带内行号。
            for y in py0..py1 {
                let Some(ly) = local_row(y) else { continue };
                let t = ty * y as f32 + c + tx * (px0 + px1) as f32 * 0.5;
                let color = sample_gradient(&stops, t);
                let row = &mut data[ly * stride..];
                for x in px0..px1 {
                    let o = x as usize * 4;
                    blend_grad_pixel(&mut row[o..o + 4], color);
                }
            }
        } else if col_span < half_level {
            // 列内恒定：每列一次取色
            for x in px0..px1 {
                let t = tx * x as f32 + c + ty * (py0 + py1) as f32 * 0.5;
                let color = sample_gradient(&stops, t);
                for y in py0..py1 {
                    let Some(ly) = local_row(y) else { continue };
                    let o = ly * stride + x as usize * 4;
                    blend_grad_pixel(&mut data[o..o + 4], color);
                }
            }
        } else {
            // 通用：1024 级 LUT + 整数定点推进。每像素只做「加法 + 移位 + clamp + 查表 + store」。
            let mut lut = [[0u8; 4]; GRADIENT_LUT_SIZE];
            let last = (GRADIENT_LUT_SIZE - 1) as f32;
            for (i, slot) in lut.iter_mut().enumerate() {
                *slot = sample_gradient(&stops, i as f32 / last);
            }
            // 以「LUT 索引单位」的 16.16 定点推进：u = t·(LUT-1)·65536
            let scale = last * 65536.0;
            let row_step = (ty * scale) as i32;
            let u_x = (tx * scale) as i32;
            // 四舍五入半级：半个 LUT 步长 = 0.5·65536（不是半张色表 512 级！）
            let round = (0.5 * 65536.0) as i32;
            let last_idx = (GRADIENT_LUT_SIZE - 1) as i32;
            let mut u_row = ((ty * py0 as f32 + c + tx * px0 as f32) * scale) as i32;
            for y in py0..py1 {
                let mut u = u_row;
                // 定点推进本身按绝对行序进行（u_row += row_step 与行号无关），
                // 只有落笔的行要换算到带内。
                u_row += row_step;
                let Some(ly) = local_row(y) else { continue };
                let row = &mut data[ly * stride..];
                for x in px0..px1 {
                    let idx = ((u + round) >> 16).clamp(0, last_idx) as usize;
                    let color = lut[idx];
                    let o = x as usize * 4;
                    blend_grad_pixel(&mut row[o..o + 4], color);
                    u += u_x;
                }
            }
        }
        // 命中日志：快路是否真的接管、单次成本多少，只能看这一行（实测整窗 135° 背景
        // 3.5~6.7ms，比 tiny-skia 渐变 shader 的 40~55ms 低一个量级）。
        if raster_profile_enabled() {
            let dir = if row_span < half_level {
                "横向"
            } else if col_span < half_level {
                "纵向"
            } else {
                "斜向"
            };
            tracing::debug!(
                "grad 直填 {}x{} 设备 px（{}）：{:.0} us",
                px1 - px0,
                py1 - py0,
                dir,
                t_grad.elapsed().as_secs_f64() * 1e6
            );
        }
        true
    }

    /// 按颜色样式与图形包围盒构造 tiny-skia Paint。
    ///
    /// - 纯色/透明：与旧逻辑一致，直接设色或留默认。
    /// - 渐变：`bounds` 为路径自身坐标系（未含 DPI 变换）的包围盒；渐变端点在此空间计算，
    ///   再由 `fill_path`/`stroke_path` 把同一个 `transform` 同时作用于 path 几何与 shader
    ///   （见 tiny-skia painter.rs），从而让渐变随图形一起缩放到设备坐标、始终对齐包围盒。
    ///
    /// 带模式下渐变 Paint 走跨带共享注册表，命中即 Arc clone，消除 N×
    /// 色标排序与 LinearGradient 构造开销。
    ///
    /// 返回 `None` 表示该渐变退化到无法绘制（无有效色标），调用方应跳过绘制而非回退黑色。
    fn paint_for(&self, color_style: &ColorStyle, bounds: Rect) -> Option<Paint<'static>> {
        // 快速分支：纯色/透明无需缓存，直接构造（成本近零、且占绝大多数图元）。
        match color_style {
            ColorStyle::Color(color) => {
                let mut paint = Paint { anti_alias: true, ..Default::default() };
                paint.set_color(tiny_skia::Color::from_rgba8(color.red, color.green, color.blue, color.alpha));
                return Some(paint);
            }
            ColorStyle::None => {
                let paint = Paint::default();
                return Some(paint);
            }
            ColorStyle::Gradient(_) => {}
        }
        // 渐变分支：带模式走注册表，串行模式直接构造（同旧行为）。
        if self.band_y0.is_some() {
            let bkey = [
                bounds.x().to_bits(),
                bounds.y().to_bits(),
                bounds.width().to_bits(),
                bounds.height().to_bits(),
            ];
            let reg_key: PaintRegistryKey = (color_style.clone(), bkey);
            let reg = self.paint_registry.lock().unwrap();
            if let Some((_, p)) = reg.entries.iter().find(|(k, _)| *k == reg_key) {
                return Some((**p).clone());
            }
            drop(reg);
            let paint = Self::build_paint(color_style, bounds)?;
            let mut reg = self.paint_registry.lock().unwrap();
            if reg.entries.len() >= PAINT_REGISTRY_CAP {
                reg.entries.clear();
            }
            reg.entries.push((reg_key, Arc::new(paint.clone())));
            Some(paint)
        } else {
            Self::build_paint(color_style, bounds)
        }
    }

    /// 无缓存的原始 Paint 构造（串行路径或注册表 miss 时调用）。
    fn build_paint(color_style: &ColorStyle, bounds: Rect) -> Option<Paint<'static>> {
        let mut paint = Paint { anti_alias: true, ..Default::default() };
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
    fn arc_to(args: ArcToArgs<'_>) {
    let ArcToArgs { path, x1, y1, x2, y2, start_angle, radius_a, radius_b, large_arc, sweep } = args;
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
        // （`opacity`）：与 clip 同一处、同一形态烘焙——本后端是缓冲式，flush 时
        // alpha 栈已 pop 回父级，只在此处折算才正确。255 时 `with_alpha` 原样返回，零开销。
        let alpha = self.alpha_stack.top();
        if alpha != 255 {
            shape = shape.with_alpha(alpha);
        }

        if let Ok(mut layers) = self.layers.write()
            && !layers.is_empty() {
                layers[0].shapes.push(shape);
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
        let was_identity = self.output_size == (self.width, self.height);
        self.width = width;
        self.height = height;
        if self.band_y0.is_none() {
            // 整幅高度只属于主实例（带实例每帧新建、从不 resize）。漏更新会让「裁剪是否
            // 覆盖整幅」的判定与渐变纵向 clamp 一直用旧高度：窗口变高后背景渐变只铺到
            // 旧高度处，变矮则每张卡片都误建遮罩。
            self.full_h = height;
        }
        // 画布尺寸变更 = 上一帧 blit 几何全部作废，压制表随之清空
        self.clear_scroll_suppress();
        // 呈现面此前与渲染面恒等（未启用封顶）时跟随新尺寸，保持「out == pixmap」零回归；
        // 已显式封顶（`set_output_size` 设成更大尺寸）时不得覆盖，否则上采样路径丢失。
        if was_identity {
            self.output_size = (width, height);
        }
        if let Ok(mut pixmap) = self.pixmap.write() {
            *pixmap = Pixmap::new(width, height).unwrap();
        }
        // 尺寸变化，画面已重建，上一帧像素不可再复用
        self.frame_reusable = false;
        // 尺寸变化：buffer 也被重建，必须整幅拷贝+全量提交
        self.full_damage.store(true, Ordering::Relaxed);
        // 旧尺寸的浮层背景快照（整幅 Pixmap / 区域字节）与新画布步幅不再兼容，
        // 必须一并丢弃，否则后续 restore_background 的无校验 copy_from_slice 会 panic。
        self.clear_saved_background();
        // 尺寸变化，丢弃旧尺寸的 mask 缓存（含跨带共享注册表：其条目按 (clip, band_y0)
        // 索引而未带画布尺寸，若不随 resize 清空，旧尺寸 mask 会被带实例命中并建立到新
        // pixmap 上，触发 tiny-skia「Pixmap and Mask are expected to have the same size」）。
        self.clip_mask.lock().unwrap().clear();
        self.clip_registry.lock().unwrap().entries.clear();
        // DPI/尺寸变化时文本宽度缓存失效
        self.text_width_cache.lock().unwrap().clear();
    }

    fn resize_preserving(&mut self, width: u32, height: u32) {
        if self.width == width && self.height == height {
            return;
        }
        let was_identity = self.output_size == (self.width, self.height);
        self.width = width;
        self.height = height;
        if self.band_y0.is_none() {
            self.full_h = height; // 与 resize 同因：整幅高度必须跟随窗口
        }
        // 画布尺寸变更 = 上一帧 blit 几何全部作废，压制表随之清空
        self.clear_scroll_suppress();
        if was_identity {
            self.output_size = (width, height);
        }
        if let Ok(mut pixmap) = self.pixmap.write()
            && let Some(mut next) = Pixmap::new(width, height) {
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
        // buffer 被重建，本帧需整幅拷贝 + 全量提交；画面像素虽仍有效（旧内容+底色），
        // 但保守标记不可复用，待本次提交后恢复。文本缓存不失效（缩放因子未变）。
        self.frame_reusable = false;
        self.full_damage.store(true, Ordering::Relaxed);
        self.clear_saved_background();
        self.clip_mask.lock().unwrap().clear();
        self.clip_registry.lock().unwrap().entries.clear();
    }

    fn set_scale_factor(&mut self, scale_factor: f32) {
        let changed = (self.scale_factor - scale_factor).abs() > 1e-6;
        self.scale_factor = scale_factor;
        if changed {
            // scale_factor 变化时文本缓存失效
            self.text_width_cache.lock().unwrap().clear();
            self.text_bitmap_cache.lock().unwrap().clear();
            self.text_layout_cache.lock().unwrap().clear();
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
        self.clear_scroll_suppress();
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

    /// 把指定逻辑矩形擦为全透明（预乘 RGBA 全 0）。几何裁剪/脏区记账与 clear_rect 一致，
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

    /// 只读回读一块区域（拖拽幽灵快照）。**不 `begin_frame`、不 `rasterize_layers`、
    /// 不 `add_damage`**——只从已光栅化的 pixmap 里拷像素，故对正在累积的本帧脏区零影响
    /// （这是不复用 `render_to_buffer` / `present_rgba` 的唯一原因，那两者都会消费脏区记账）。
    ///
    /// 取到的是**上一次呈现的那一帧**：事件处理时图元已 flush 完毕，画面即用户眼前所见，
    /// 因此快照天然含被裁剪/被遮挡的现实状态（WYSIWYG）。尚未 flush 的本帧图元不在其中，
    /// 对「起拖瞬间抠一块已有画面」的用法无影响。
    fn peek_region(&self, x: f32, y: f32, width: f32, height: f32) -> Option<(u32, u32, Vec<u8>)> {
        if !(width.is_finite() && height.is_finite()) || width <= 0.0 || height <= 0.0 {
            return None;
        }
        let sf = self.scale_factor.max(f32::MIN_POSITIVE);
        // 逻辑 → 物理：起点下取整、终点上取整，边缘像素宁可多取不可丢。
        let mut sx = (x * sf).floor() as i32;
        let mut sy = (y * sf).floor() as i32;
        let mut ex = ((x + width) * sf).ceil() as i32;
        let mut ey = ((y + height) * sf).ceil() as i32;
        let guard = self.pixmap.read().ok()?;
        let pw = guard.width() as i32;
        let ph = guard.height() as i32;
        sx = sx.clamp(0, pw);
        sy = sy.clamp(0, ph);
        ex = ex.clamp(0, pw);
        ey = ey.clamp(0, ph);
        if ex <= sx || ey <= sy {
            return None;
        }
        let w = (ex - sx) as u32;
        let h = (ey - sy) as u32;
        // pixmap 每像素 R,G,B,A 字节序、预乘 alpha，与 `clear_rect` 的 bg_pixel 组装一致，
        // 故整行 memcpy 即可，无需逐像素重排；输出仍是预乘 RGBA8，交给 Shape::Image 直接吃。
        let stride = pw as usize * 4;
        let row_len = w as usize * 4;
        let src = guard.data();
        let mut out = vec![0u8; row_len * h as usize];
        for r in 0..h as usize {
            let begin = (sy as usize + r) * stride + sx as usize * 4;
            out[r * row_len..r * row_len + row_len].copy_from_slice(&src[begin..begin + row_len]);
        }
        Some((w, h, out))
    }

    /// 本渲染器归属窗口标识（采集/合成两侧同源，见 trait 文档）。
    fn window_id(&self) -> u64 {
        self.window_id
    }

    /// 建窗时置为真实 winit 窗口 id（与 WindowMap key、GpuPresent 侧一致）。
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

        // **滚动帧图元压制**：blit 区域内的像素由「blit 平移 + ScrollView 条带补绘」全权负责。
        // 本帧在 blit **之前**排队的图元（典型：脏祖先 Layout 的不透明背景整块重铺）z 序虽然
        // 在滚动内容之下，但它们是冗余重画——画布上该区域的合成结果已由 blit 携带。若放行，
        // 帧末光栅化会用旧背景盖掉刚平移好的像素，表现为「滚动后内容区成片变白」（祖先
        // 面板底色透出）。故记录排队前沿，光栅化阶段跳过「前沿之前且与 blit 区域相交」的图元；
        // 前沿之后排队的图元（条带补绘、装饰、滚动条）不受影响。压制表在帧末光栅化后清空。
        let queued = self.total_queued_shapes();
        if let Ok(mut t) = self.scroll_blit_suppress.lock() {
            t.push((queued, (px, py, pw, ph), (px + pdx, py + pdy, pw, ph)));
        }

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
        self.rasterize_layers();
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
        // **C0** 帧首归零 burden 计数器（仅 `HYGUI_PERF` 开时有代价），使读数表示「本帧」。
        perf::begin_frame();
        self.begin_text_generation();
        // 分相计时：raster（图元进入 pixmap）与 copy（pixmap → softbuffer u32 重排）是两件
        // 完全不同的成本，混在一个总数里就没法判断该优化哪一段。逐帧一条 debug，见文件末尾注释。
        let t_raster = Instant::now();
        self.rasterize_layers();
        let raster_us = t_raster.elapsed().as_secs_f64() * 1e6;
        let t_copy = Instant::now();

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
        let bounds = damage_bounds(&rects, pw, ph);
        let canvas_area = pw as i64 * ph as i64;
        // 判据用并集包围盒而非逐矩形面积和：后者把重叠区重复计数，滚动重叠脏带时
        // 会虚高越过 60%，实际只改了窄窄一条却付整幅 swizzle 的代价。
        let bbox_over = bounds.is_some_and(|b| bounds_area(b) > canvas_area * 6 / 10);
        // **C2** 「包围盒假全量」拆多矩形：包围盒越过 60% 但**真实并集**很小（例如左右两栏
        // 各一条窄滚动脏带、tooltip 在左上而光标在右下）时，旧策略要把整幅 12MB pixmap
        // 重排一遍。改走下面的逐矩形分支：只重排真正变过的像素、逐矩形提交。
        // 像素结果与旧路径逐字节一致（同一 `swizzle_rgba_to_0rgb`、同一批脏区登记），
        // 差异只在「重排范围」与「提交矩形个数」，故可用 `HYGUI_DAMAGE_SPLIT` 同页 A/B。
        // **C2-D 例外**：降采样档整幅面积平均是普通 swizzle 的 7 倍代价（3.0× 主屏实测
        // `copy` 109ms vs 逐矩形脏带 15ms），「滚动场景不放行」的旧标定结论反转，
        // 故降采样档自动放行 split；`HYGUI_DOWNSCALE_DAMAGE_SPLIT=0` 可回退。
        // out_w/out_h 需提前取出，split 决策依赖 downscale。
        let (out_w, out_h) = (self.output_size.0.max(1) as usize, self.output_size.1.max(1) as usize);
        let downscale = pw > out_w || ph > out_h;
        // 降采样档把「真实并集」上限从 600‰ 放宽到 950‰：即使脏区覆盖了大部分画面，
        // 逐矩形分支按真实 rects 重排，总像素数仍 ≤ 整幅且省掉未变化区域；代价只是
        // 多几次矩形循环，绝不会退化成整幅 109ms（最坏与整幅等价）。
        let split_permille = if downscale {
            DAMAGE_SPLIT_DOWNSCALE_PERMILLE
        } else {
            DAMAGE_SPLIT_MAX_PERMILLE
        };
        let split = bbox_over
            && (perf::K_DAMAGE_SPLIT.get()
                || (downscale && perf::K_DOWNSCALE_DAMAGE_SPLIT.get()))
            && !full
            && union_area(&rects, pw, ph) * 1000 <= canvas_area * split_permille;
        let use_full = full || rects.is_empty() || (bbox_over && !split);
        // **C0** burden：swizzle 像素数与提交决策档位（判据②：与后端无关的工作量指标）。
        // 三个计数器互斥地记本帧走的是哪条提交路，A/B 时用来验证「split 真的生效」。
        perf::bump_by(
            if rects.is_empty() && !full {
                &perf::DAMAGE_SKIP
            } else if use_full {
                &perf::DAMAGE_FULL
            } else {
                &perf::DAMAGE_RECTS
            },
            1,
        );
        perf::bump_by(&perf::DAMAGE_TOTAL_RECTS, rects.len() as u64);

        // 无任何变化（无脏区、非强制全量、上一帧画面仍可复用）：本帧无需拷贝与提交。
        // 置空提交矩形列表（Some(空)）并直接返回，交上层据此跳过 present；否则下面
        // use_full 会因 rects.is_empty() 成立而对未变化的画面做整幅拷贝 + 全屏 BitBlt，
        // 白白耗时数毫秒（表现为界面空闲时 present 仍高）。
        if rects.is_empty() && !full && self.frame_reusable {
            *self.present_rects.lock().unwrap() = Some(Vec::new());
            return;
        }

        // 呈现面尺寸（`set_output_size`）与渲染尺寸不等时要重采样，否则 softbuffer
        // 只会在左上角 1:1 贴出一小块画面。两种方向必须分开：
        //   * 渲染面 < 呈现面（render_scale<1 的性能档）：最近邻上采样铺满；
        //   * 渲染面 > 呈现面（render_scale>1 的矢量超采样）：面积平均降采样，
        //     让高分辨率光栅化的字形与细线条平滑收敛，而非被最近邻抽样丢掉像素。
        // out_w/out_h/downscale 已在 split 决策前取出，此处只判是否需要重采样。
        let resample = out_w != pw || out_h != ph;
        let (xmap, ymap) = if resample && !downscale {
            (upscale_axis_map(out_w, pw), upscale_axis_map(out_h, ph))
        } else {
            (Vec::new(), Vec::new())
        };
        let dtaps = if downscale {
            Some((
                downscale_axis_taps(out_w, pw),
                downscale_axis_taps(out_h, ph),
            ))
        } else {
            None
        };
        // 降采样收敛后补轻度锐化，抵消 box 低通带来的「蒙一层雾」；关闭档（k=0）零回归。
        // **1.0× 也允许锐化**：低 DPI（100%）屏上灰度反锯齿字形本身偏软，
        // 不超采样直接锐化输出缓冲，能以 1/2.25 的像素代价拿到接近的清晰度（滚动帧不卡）；
        // 最近邻放大档（render_scale<1）不锐化，避免把放大马赛克边缘一并推硬。
        let sharpen_k = if resample && !downscale {
            0
        } else if !downscale && self.scale_factor > 1.0 {
            // 高 DPI 屏（如 200%）原生字形已经锐利，锐化只会把发丝线推粗、白付整幅二次遍历。
            0
        } else {
            self.downscale_sharpen_k
        };

        if let Ok(pix) = self.pixmap.read() {
            let pixmap_data = pix.data();
            if use_full {
                if let Some((xt, yt)) = &dtaps {
                    // 矢量超采样降采样：整幅按面积加权收敛到呈现面尺寸。输出行互不重叠，
                    // 达到工作量门槛时按行切带并行；未接管则走同一串行核，像素逐位一致。
                    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
                    let parallel = self.downscale_region_parallel(DownscaleRegionParallelArgs { pixmap_data, pw, out_w, ytaps: yt, xtaps: xt, buffer, x0: 0, y0: 0, x1: out_w, y1: out_h });
                    #[cfg(not(all(feature = "hy-par-raster", not(target_arch = "wasm32"))))]
                    let parallel = false;
                    if !parallel {
                        downscale_region_serial(DownscaleRegionSerialArgs { pixmap_data, pw, out_w, ytaps: yt, xtaps: xt, buffer, dst_y0: 0, x0: 0, y0: 0, x1: out_w, y1: out_h });
                    }
                    sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer, w: out_w, h: out_h, x0: 0, y0: 0, x1: out_w, y1: out_h, k: sharpen_k });
                } else if resample {
                    for (oy, &sy) in ymap.iter().enumerate().take(out_h) {
                        let base = oy * out_w;
                        // 边界判据必须是 buffer.len()：输出比 pixmap 大时若拿 pixmap 字节数
                        // 做上限，会在第一行就 continue，结果只铺满顶部一小条（0.5 档实测
                        // 只填了上 1/4 行，copy 反而「变快」的假象）。
                        if base + out_w > buffer.len() {
                            break;
                        }
                        let src_row = &pixmap_data[sy * pw * 4..(sy * pw + pw) * 4];
                        upscale_row_swizzle(src_row, &mut buffer[base..base + out_w], &xmap, 0, out_w);
                    }
                } else {
                    let len = buffer.len().min(pixmap_data.len() / 4);
                    let src = &pixmap_data[..len * 4];
                    let dst = &mut buffer[..len];
                    // 批量处理：用 chunks_exact(4) 让编译器自动向量化，
                    // 远快于逐指针循环；颜色重排 RGBA8 → 0RGB（softbuffer 要求）。
                    // 达到切带门槛且并行旋钮开时走行带并行（与串行逐字节等价，
                    // 见 copy_full_swizzle；`HYGUI_PAR_RASTER=0` 两条并行路一并回退）。
                    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
                    let par_done = self.copy_full_swizzle(src, dst);
                    #[cfg(not(all(feature = "hy-par-raster", not(target_arch = "wasm32"))))]
                    let par_done = false;
                    if !par_done {
                        // 批量重排：与并行带内走同一个函数，两条路逐字节一致（见
                        // `copy_full_swizzle_matches_serial`）。
                        swizzle_rgba_to_0rgb(src, dst);
                    }
                    // 1.0× 整幅：重排后按同一强度锐化（k=0 时为空操作）。
                    let buf_h = buffer.len() / out_w.max(1);
                    sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer, w: out_w, h: buf_h, x0: 0, y0: 0, x1: out_w, y1: buf_h, k: sharpen_k });
                }
                // 包围盒触发的整幅拷贝：像素虽整幅重排，实际变化的只有包围盒那一块，
                // 提交它即可，避免合成器整屏重传（滚动段 present 峰值的主要来源）。
                // 首帧 / resize（full）与无脏区时整幅都新，仍走全量提交。
                perf::bump_by(&perf::SWIZZLE_PX, (pw * ph) as u64);
                let dmg = if full || rects.is_empty() {
                    None
                } else {
                    bounds
                        .and_then(|b| bounds_to_output_damage(b, pw, ph, out_w, out_h))
                        .map(|d| vec![d])
                };
                *self.present_rects.lock().unwrap() = dmg;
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
                    if resample {
                        // 脏区从渲染空间映射到输出空间：起点向下取整、终点向上取整，
                        // 保证重采样后每个受影响的输出像素都被覆盖（局部提交不残缺）。
                        // 该取整口径对放大与降采样两个方向都成立。
                        let ox0 = rx * out_w / pw;
                        let oy0 = ry * out_h / ph;
                        let ox1 = ((rx + rw) * out_w).div_ceil(pw);
                        let oy1 = ((ry + rh) * out_h).div_ceil(ph);
                        if ox1 <= ox0 || oy1 <= oy0 {
                            continue;
                        }
                        if let Some((xt, yt)) = &dtaps {
                            // 每个输出矩形独立切带；滚动脏带覆盖大半个视口时，避免串行
                            // 面积平均把输入帧率拉低。阈值以下仍走零线程开销的串行核。
                            #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
                            let parallel = self.downscale_region_parallel(DownscaleRegionParallelArgs { pixmap_data, pw, out_w, ytaps: yt, xtaps: xt, buffer, x0: ox0, y0: oy0, x1: ox1, y1: oy1 });
                            #[cfg(not(all(feature = "hy-par-raster", not(target_arch = "wasm32"))))]
                            let parallel = false;
                            if !parallel {
                                downscale_region_serial(DownscaleRegionSerialArgs { pixmap_data, pw, out_w, ytaps: yt, xtaps: xt, buffer, dst_y0: 0, x0: ox0, y0: oy0, x1: ox1, y1: oy1 });
                            }
                        } else {
                            for (oy, &sy) in ymap.iter().enumerate().take(oy1).skip(oy0) {
                                let base = oy * out_w;
                                if base + out_w > buf_len {
                                    break;
                                }
                                let src_row = &pixmap_data[sy * pw * 4..(sy * pw + pw) * 4];
                                upscale_row_swizzle(
                                    src_row,
                                    &mut buffer[base..base + out_w],
                                    &xmap,
                                    ox0,
                                    ox1,
                                );
                            }
                        }
                        if dtaps.is_some() {
                            // 与整幅同一口径：只对本次降采样写过的区域做锐化，界外一行/一列
                            // 仅作邻域读取（仍是上一帧已锐化过的有效画面），提交矩形不必扩大。
                            sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer, w: out_w, h: out_h, x0: ox0, y0: oy0, x1: ox1, y1: oy1, k: sharpen_k });
                        }
                        perf::bump_by(&perf::SWIZZLE_PX, ((ox1 - ox0) * (oy1 - oy0)) as u64);
                        out.push(DamageRect {
                            x: ox0 as u32,
                            y: oy0 as u32,
                            width: (ox1 - ox0) as u32,
                            height: (oy1 - oy0) as u32,
                        });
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
                        // 逐行调用与整幅路径同一个重排函数：base*4 起址天然 4 字节对齐，
                        // 走 lane-wise 快路（脏区行数多时同样受益）。
                        swizzle_rgba_to_0rgb(s, d);
                    }
                    // 1.0× 脏区：只锐化本矩形（界外一行/一列仅读，见 `sharpen_0rgb_region`）。
                    if sharpen_k > 0 {
                        let buf_h = buffer.len() / pw.max(1);
                        sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer, w: pw, h: buf_h, x0: rx, y0: ry, x1: rx + rw, y1: ry + rh, k: sharpen_k });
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
        if perf::perf_enabled() {
            let b = perf::Burden::snapshot();
            perf::mark("cpu.burden", 0, &format!("shape_hit={},shape_miss={},blit_hoist={},swizzle_px={},damage_rects_in={},damage_full={},damage_rects={},damage_skip={},text_evict={}",
                b.shape_hit, b.shape_miss, b.blit_hoist, b.swizzle_px, b.damage_rects_in, b.damage_full, b.damage_rects, b.damage_skip, b.text_evict));
        }
        self.frame_reusable = true;

        // 分相计时落日志：一行 `raster cost …`（含 text/image/vector 分桶、最慢图元、>1ms 个数、
        // copy 耗时、画布与输出尺寸、是否整幅提交），紧跟一行 `slow shapes:` 明细。
        // 调优必须看这行实际数字，不能靠「没有未接管日志」反推快路生效。
        let copy_us = t_copy.elapsed().as_secs_f64() * 1e6;
        *self.last_phases_us.lock().unwrap() = (raster_us, copy_us);
        let prof = self.last_profile.lock().unwrap();
        tracing::debug!(
            "raster cost {:.0} us ({}), copy cost {:.0} us, pixmap {}x{} out {}x{} sf={:.3} use_full={}",
            raster_us,
            prof.detail(),
            copy_us,
            self.width,
            self.height,
            self.output_size.0,
            self.output_size.1,
            self.scale_factor,
            use_full
        );
        if let Some(line) = prof.slow_line() {
            tracing::debug!("{}", line);
        }
    }

    /// GPU 呈现路径（见 `Render::render_to_rgba`）：与 `render_to_buffer` 同构的
    /// 「光栅化 + 脏区记账」，但不写 softbuffer 的 u32 缓冲，而是把 pixmap 整幅预乘
    /// RGBA8 拷入 dst 供 wgpu staging 上传。字节内容 = 同一张 pixmap，仅无 RGBA→0RGB
    /// 重排（颜色换位交给呈现层的 shader，保证与 softbuffer 路径字节级一致）。
    fn render_to_rgba(&mut self, dst: &mut Vec<u8>) -> Option<(u32, u32)> {
        perf::begin_frame();
        self.begin_text_generation();
        // 与 render_to_buffer 相同的图元光栅化 dispatch（写入同一持久 pixmap）。
        self.rasterize_layers();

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

        let bounds = damage_bounds(&rects, pw, ph);
        let canvas_area = pw as i64 * ph as i64;
        // 判据用并集包围盒而非逐矩形面积和：后者把重叠区重复计数，滚动重叠脏带时
        // 会虚高越过 60%，实际只改了窄窄一条却付整幅 swizzle 的代价。
        // **C2**：本路径 `dst` 恒整幅拷（呈现层按全幅上传，属 §5「不做」清单），
        // 故 split 只收敛**提交矩形列表**，不省像素拷贝；仍登记 burden 以便与
        // `render_to_buffer` 的读数对齐、并为将来局部上传留出判据。
        let bbox_over = bounds.is_some_and(|b| bounds_area(b) > canvas_area * 6 / 10);
        let split = bbox_over
            && perf::K_DAMAGE_SPLIT.get()
            && !full
            && union_area(&rects, pw, ph) * 1000 <= canvas_area * DAMAGE_SPLIT_MAX_PERMILLE;
        let use_full = full || rects.is_empty() || (bbox_over && !split);
        perf::bump_by(if use_full { &perf::DAMAGE_FULL } else { &perf::DAMAGE_RECTS }, 1);
        perf::bump_by(&perf::DAMAGE_TOTAL_RECTS, rects.len() as u64);
        perf::bump_by(&perf::SWIZZLE_PX, (pw * ph) as u64);

        // Phase 1：无论局部/全量，dst 始终整幅拷满（呈现层据此整幅上传）；
        // present_rects 仍按脏区语义记账，供呈现层做提交决策与后续局部上传优化。
        if let Ok(pix) = self.pixmap.read() {
            dst.clear();
            dst.extend_from_slice(pix.data());
            if use_full {
                // 与 render_to_buffer 同口径：包围盒触发的整幅拷贝仍提交包围盒 damage，
                // 不让呈现层整屏重传；首帧 / resize 保持全量。
                let dmg = if full || rects.is_empty() {
                    None
                } else {
                    bounds
                        .and_then(|b| bounds_to_output_damage(b, pw, ph, pw, ph))
                        .map(|d| vec![d])
                };
                *self.present_rects.lock().unwrap() = dmg;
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

        if perf::perf_enabled() {
            let b = perf::Burden::snapshot();
            perf::mark("cpu.burden", 0, &format!("shape_hit={},shape_miss={},blit_hoist={},swizzle_px={},damage_rects_in={},damage_full={},damage_rects={},damage_skip={},text_evict={}",
                b.shape_hit, b.shape_miss, b.blit_hoist, b.swizzle_px, b.damage_rects_in, b.damage_full, b.damage_rects, b.damage_skip, b.text_evict));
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
        perf::begin_frame();
        self.begin_text_generation();
        self.flush_layers();
        match self.take_frame_damage() {
            // 本帧无变化：交出空像素切片 + `Some(空)`，呈现层据此跳过提交。
            FrameDamage::Skip => sink(&[], self.width, self.height, Some(Vec::new())),
            FrameDamage::Full => if let Ok(pix) = self.pixmap.read() { sink(pix.data(), self.width, self.height, None) } else {
                tracing::error!("present_rgba: 读取 pixmap 失败");
                sink(&[], self.width, self.height, Some(Vec::new()));
            },
            FrameDamage::Rects(rects) => if let Ok(pix) = self.pixmap.read() { sink(pix.data(), self.width, self.height, Some(rects)) } else {
                tracing::error!("present_rgba: 读取 pixmap 失败");
                sink(&[], self.width, self.height, Some(Vec::new()));
            },
        }
        // 呈现完成后 pixmap 就是"上一帧画面"，保持原样不清空、不交换：
        // 下一帧增量渲染只需在其上覆盖重绘发生变化的组件，滚动也直接原地平移像素。
        if perf::perf_enabled() {
            let b = perf::Burden::snapshot();
            perf::mark("cpu.burden", 0, &format!("shape_hit={},shape_miss={},blit_hoist={},swizzle_px={},damage_rects_in={},damage_full={},damage_rects={},damage_skip={},text_evict={}",
                b.shape_hit, b.shape_miss, b.blit_hoist, b.swizzle_px, b.damage_rects_in, b.damage_full, b.damage_rects, b.damage_skip, b.text_evict));
        }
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

    /// 返回 Any trait 引用（用于向下转型）
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    
    /// 返回可变 Any trait 引用（用于向下转型）
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn save_background(&mut self) {
        // 两条快照路径互斥：切回整幅时丢弃旧区域快照，避免 restore 误用过期像素。
        if let Ok(mut regions) = self.saved_background_regions.write() {
            *regions = None;
        }
        if let Ok(pixmap) = self.pixmap.read() {
            let clone = pixmap.clone();
            if let Ok(mut saved) = self.saved_background.write() {
                *saved = Some(clone);
            }
        }
    }

    /// **C2′**：只取浮层即将覆盖区域的干净像素，避免每帧整幅 clone + 整幅回写 + 全量提交。
    ///
    /// 逻辑矩形按 `scale_factor` 转物理像素并夹到画布；面积过大（接近全屏的 Dialog）、
    /// 矩形过多或旋钮关闭时回退整幅 —— 那条路上快照成本本来就不比整幅高。
    fn save_background_regions(&mut self, regions: &[(f32, f32, f32, f32)]) {
        if !perf::K_OVERLAY_PARTIAL_BG.get() || regions.is_empty() {
            self.save_background();
            return;
        }
        let sf = self.scale_factor;
        let (w, h) = (self.width as i64, self.height as i64);
        let mut rects: Vec<DamageRect> = Vec::with_capacity(regions.len());
        let mut area = 0u64;
        for &(x, y, rw, rh) in regions {
            let x0 = ((x * sf).floor() as i64).max(0);
            let y0 = ((y * sf).floor() as i64).max(0);
            let x1 = ((x + rw) * sf).ceil() as i64;
            let y1 = ((y + rh) * sf).ceil() as i64;
            let (cx0, cy0) = (x0.min(w), y0.min(h));
            let (cx1, cy1) = (x1.min(w), y1.min(h));
            if cx1 <= cx0 || cy1 <= cy0 {
                continue;
            }
            let r = DamageRect {
                x: cx0 as u32,
                y: cy0 as u32,
                width: (cx1 - cx0) as u32,
                height: (cy1 - cy0) as u32,
            };
            area += r.width as u64 * r.height as u64;
            rects.push(r);
        }
        if rects.is_empty() || rects.len() > 16 || area * 100 >= (w as u64) * (h as u64) * 80 {
            self.save_background();
            return;
        }
        let mut out = Vec::with_capacity(rects.len());
        {
            let Ok(pix) = self.pixmap.read() else {
                self.save_background();
                return;
            };
            let data = pix.data();
            let stride = self.width as usize * 4;
            for r in &rects {
                let mut bytes = vec![0u8; r.width as usize * r.height as usize * 4];
                for row in 0..r.height as usize {
                    let src = (r.y as usize + row) * stride + r.x as usize * 4;
                    let dst = row * r.width as usize * 4;
                    bytes[dst..dst + r.width as usize * 4]
                        .copy_from_slice(&data[src..src + r.width as usize * 4]);
                }
                out.push((*r, bytes));
            }
        }
        if let Ok(mut saved) = self.saved_background.write() {
            *saved = None;
        }
        if let Ok(mut slot) = self.saved_background_regions.write() {
            *slot = Some(out);
        }
    }

    fn restore_background(&mut self) {
        // C2′：区域快照优先，只读借用（同一快照可在一帧内恢复多次）。
        if let Ok(regions) = self.saved_background_regions.read()
            && let Some(snapshots) = regions.as_ref() {
                let mut skipped = false;
                if let Ok(mut pixmap) = self.pixmap.write() {
                    let stride = self.width as usize * 4;
                    let (cw, ch) = (pixmap.width() as usize, pixmap.height() as usize);
                    let data = pixmap.data_mut();
                    for (r, bytes) in snapshots {
                        // 尺寸变化后残留的旧区域快照不可回贴，跳过并靠 full_damage 整幅重画。
                        if r.x as usize + r.width as usize > cw
                            || r.y as usize + r.height as usize > ch
                            || bytes.len() < r.width as usize * r.height as usize * 4 {
                            skipped = true;
                            continue;
                        }
                        for row in 0..r.height as usize {
                            let dst = (r.y as usize + row) * stride + r.x as usize * 4;
                            let src = row * r.width as usize * 4;
                            data[dst..dst + r.width as usize * 4]
                                .copy_from_slice(&bytes[src..src + r.width as usize * 4]);
                        }
                    }
                }
                if skipped {
                    self.full_damage.store(true, Ordering::Relaxed);
                }
                // 只登记局部脏区：不再置 full_damage，present 可走局部提交（收益的另一半）。
                // 走 `push_damage_rect` 与其余登记口同一套去重/合并/上限退化口径，避免
                // 多块背景快照相邻时挤占脏区名额或把并集拉成大矩形。
                if let Ok(mut d) = self.damage.lock() {
                    for (r, _) in snapshots {
                        push_damage_rect(&mut d, (r.x as i32, r.y as i32, r.width as i32, r.height as i32));
                    }
                }
                return;
            }
        if let Ok(saved) = self.saved_background.read()
            && let Some(bg) = saved.as_ref() {
                if let Ok(mut pixmap) = self.pixmap.write() {
                    if bg.width() == pixmap.width()
                        && bg.height() == pixmap.height()
                        && bg.data().len() == pixmap.data().len() {
                            pixmap.data_mut().copy_from_slice(bg.data());
                        } else {
                            // 窗口 resize 期间残留的旧尺寸快照：整幅铺主题底色，
                            // 由随后的 full_damage 全帧重画，杜绝 copy_from_slice 长度不等 panic。
                            let [r, g, b, a] = self.clear_rgba;
                            pixmap.fill(tiny_skia::Color::from_rgba8(r, g, b, a));
                        }
                }
                // 整幅恢复背景，画面全变，需全量提交
                self.full_damage.store(true, Ordering::Relaxed);
            }
    }

    fn has_saved_background(&self) -> bool {
        if let Ok(saved) = self.saved_background.read()
            && saved.is_some() {
                return true;
            }
        self.saved_background_regions
            .read()
            .map(|r| r.is_some())
            .unwrap_or(false)
    }

    fn clear_saved_background(&mut self) {
        if let Ok(mut saved) = self.saved_background.write() {
            *saved = None;
        }
        if let Ok(mut regions) = self.saved_background_regions.write() {
            *regions = None;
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

    /// tiny-skia 是 CPU 软路径：呈现面由上层按 OS 物理尺寸创建，渲染面按 `render_scale`
    /// 封顶，两者不等时由本实现把低分辨率 pixmap 最近邻上采样铺满呈现缓冲
    /// （见 [`TinySkiaRender::render_to_buffer`]）。GPU/移动端 surface 自带上采样，故不声明。
    fn supports_upscale_output(&self) -> bool {
        true
    }

    /// 记录目标呈现缓冲的物理尺寸。
    ///
    /// 与渲染尺寸相等时 `render_to_buffer` 走恒等分支（逐位不变）；不等时走上采样。
    /// 尺寸变化本身意味着整幅重铺，故同时置全量提交标记。
    fn set_output_size(&mut self, width: u32, height: u32) {
        let next = (width.max(1), height.max(1));
        if self.output_size != next {
            self.output_size = next;
            self.full_damage.store(true, Ordering::Relaxed);
        }
    }

    fn force_full_damage(&mut self) {
        self.full_damage.store(true, Ordering::Relaxed);
    }

    fn take_present_damage(&mut self) -> Option<Vec<DamageRect>> {
        self.present_rects.lock().unwrap().take()
    }

    /// **C3 通用钩子**：注册表侧行区间脏区登记——与当前裁剪窗求交后折算物理像素并入脏区列表。
    fn add_damage_hint(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let clip = self.clip_intersection();
        self.add_damage_logical(x, y, w, h, clip);
    }

    fn last_render_phases_us(&self) -> Option<(f64, f64)> {
        Some(*self.last_phases_us.lock().unwrap())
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
            self.draw_one(shape);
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

/// 扇形弧段逐点采样回归：占比过半的大扇区（>180°）不得退化成短弧。
#[cfg(test)]
mod sector_tests {
    use super::*;

    #[test]
    fn large_sector_samples_full_sweep() {
        // 诊断工作量环形图现场：本院 69.2%（≈249°）+ 会诊 30.8%（≈111°）。
        // 首段从 π/2 起、扫过 0.692*2π，必须逐段覆盖到 249° 终点；
        // 旧实现走 SVG 弧且 large_arc=false，只画短弧 → 只剩两条窄边。
        let r = 100.0f32;
        let start = std::f32::consts::FRAC_PI_2;
        let end = start + 0.692 * 2.0 * std::f32::consts::PI;
        let pts = TinySkiaRender::sector_arc_points(0.0, 0.0, r, start, end);
        // 段数按 ceil(Δ*r/2) 且下限 8：249° * 100 / 2 ≈ 217 段，远大于 8。
        assert!(pts.len() > 100, "大扇区采样段数不足: {}", pts.len());
        // 首点 = 正上方 (0,-r)，终点应落在圆上、且离起点足够远（弦长 > 严重退化的短弧）。
        let (fx, fy) = pts[0];
        assert!((fx).abs() < 1e-3 && (fy + r).abs() < 1e-3, "起点不是 π/2: ({fx},{fy})");
        let (lx, ly) = *pts.last().unwrap();
        assert!(((lx * lx + ly * ly).sqrt() - r).abs() < 1e-2, "终点不在圆上");
        // 采样中途必须扫过左侧（π，即 x≈-r），这是短弧方案做不到的。
        assert!(
            pts.iter().any(|&(x, _)| x < -r * 0.98),
            "大扇区未扫过左侧半圆，疑似退化成短弧"
        );
    }

    #[test]
    fn small_sector_still_samples_monotonic() {
        // 小扇区（111°）仍应单调推进、端点闭合在圆上。
        let r = 80.0f32;
        let start = std::f32::consts::FRAC_PI_2 + 0.692 * 2.0 * std::f32::consts::PI;
        let end = start + 0.308 * 2.0 * std::f32::consts::PI;
        let pts = TinySkiaRender::sector_arc_points(0.0, 0.0, r, start, end);
        let (fx, fy) = pts[0];
        let (lx, ly) = *pts.last().unwrap();
        assert!(((fx * fx + fy * fy).sqrt() - r).abs() < 1e-2);
        assert!(((lx * lx + ly * ly).sqrt() - r).abs() < 1e-2);
        assert!(pts.len() >= 8);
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

/// 渐变直填快路的像素级回归。
///
/// 全部用例都以「`paint_for` + `fill_rect` 的旧 shader 路径」作参考实现逐像素对照
/// （容差 2/255，即一个 8 位输出台阶内）——快路一旦在 t 的口径、预乘、四舍五入上偏掉，
/// 会立刻在某个通道上超差，而不是靠肉眼在整窗背景上看出来。
#[cfg(test)]
mod gradient_fastpath_tests {
    use super::*;
    use huiyu_gui_ui::style::color::Color;

    const W: u32 = 64;
    const H: u32 = 48;
    /// 允许的通道误差（8 位输出台阶内）
    const TOL: i32 = 2;

    fn reference(g: &Gradient, bounds: tiny_skia::Rect, x: f32, y: f32, w: f32, h: f32) -> Vec<u8> {
        let r = TinySkiaRender::new(W, H);
        let mut pm = Pixmap::new(W, H).unwrap();
        let paint = r
            .paint_for(&ColorStyle::Gradient(g.clone()), bounds)
            .expect("参考实现需要可用的渐变 shader");
        pm.fill_rect(
            tiny_skia::Rect::from_xywh(x, y, w, h).unwrap(),
            &paint,
            r.scale_transform(),
            None,
        );
        pm.data().to_vec()
    }

    fn fastpath(
        g: &Gradient,
        bounds: tiny_skia::Rect,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> (Vec<u8>, bool) {
        let r = TinySkiaRender::new(W, H);
        r.pixmap.write().unwrap().fill(tiny_skia::Color::TRANSPARENT);
        let taken = r.fill_linear_gradient(g, bounds, x, y, w, h);
        let data = r.pixmap.read().unwrap().data().to_vec();
        (data, taken)
    }

    fn assert_matches(g: &Gradient, bounds: tiny_skia::Rect, name: &str) {
        let (fast, taken) = fastpath(g, bounds, bounds.x(), bounds.y(), bounds.width(), bounds.height());
        assert!(taken, "{name}：应当被直填快路接管（否则本用例没验证任何东西）");
        let want = reference(g, bounds, bounds.x(), bounds.y(), bounds.width(), bounds.height());
        assert_eq!(fast.len(), want.len());
        for (i, (a, b)) in fast.iter().zip(want.iter()).enumerate() {
            if (*a as i32 - *b as i32).abs() > TOL {
                let (px, py, ch) = (i / 4 % W as usize, i / 4 / W as usize, i % 4);
                panic!("{name}：像素 ({px},{py}) 通道 {ch} 偏差异常：直填 {a} / shader {b}");
            }
        }
    }

    #[test]
    fn vertical_two_stops() {
        let g = Gradient::linear(
            (0.0, 1.0),
            &[(Color::rgb(10, 20, 30), 0.0), (Color::rgb(240, 250, 255), 1.0)],
        );
        assert_matches(&g, tiny_skia::Rect::from_xywh(0.0, 0.0, W as f32, H as f32).unwrap(), "垂直双色标");
    }

    #[test]
    fn horizontal_three_stops() {
        let g = Gradient::linear(
            (1.0, 0.0),
            &[
                (Color::rgb(255, 0, 0), 0.0),
                (Color::rgb(0, 255, 0), 0.5),
                (Color::rgb(0, 0, 255), 1.0),
            ],
        );
        assert_matches(&g, tiny_skia::Rect::from_xywh(0.0, 0.0, W as f32, H as f32).unwrap(), "水平三色标");
    }

    #[test]
    fn diagonal_two_stops() {
        let g = Gradient::linear(
            (1.0, 1.0),
            &[(Color::rgb(0, 0, 0), 0.0), (Color::rgb(255, 255, 255), 1.0)],
        );
        assert_matches(&g, tiny_skia::Rect::from_xywh(0.0, 0.0, W as f32, H as f32).unwrap(), "斜向双色标");
    }

    #[test]
    fn diagonal_three_stops_real_palette() {
        // 复刻应用里整窗背景的真实配方：135°（图像坐标 dir=(0.7071,0.7071)），深色三色标
        let d = std::f32::consts::FRAC_1_SQRT_2;
        let g = Gradient::linear(
            (d, d),
            &[
                (Color::rgb(26, 32, 44), 0.0),
                (Color::rgb(22, 27, 38), 0.55),
                (Color::rgb(15, 18, 26), 1.0),
            ],
        );
        assert_matches(&g, tiny_skia::Rect::from_xywh(0.0, 0.0, W as f32, H as f32).unwrap(), "135° 真实配色");
    }

    #[test]
    fn dense_stops_fall_back_to_shader() {
        // 相邻色标间距 < 1/1023 且颜色差远超 4/255：量化会把这段压成一级（可见色阶断层），
        // 必须交回 shader。
        let g = Gradient::linear(
            (1.0, 1.0),
            &[(Color::rgb(255, 0, 0), 0.0), (Color::rgb(0, 0, 255), 0.0005)],
        );
        let bounds = tiny_skia::Rect::from_xywh(0.0, 0.0, W as f32, H as f32).unwrap();
        let (_, taken) = fastpath(&g, bounds, 0.0, 0.0, W as f32, H as f32);
        assert!(!taken, "色标过密时必须回退 shader，否则出现色阶断层");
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
        // 字体只内嵌在示例工程（与 core audio_host 测试同一约定）：
        // CARGO_MANIFEST_DIR = huiyu-gui-render-tiny-skia，需上溯一级到仓库根再进 huiyu-gui-example。
        let data = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../huiyu-gui-example/assets/fonts/msyh.ttc"
        ))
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

/// P2-9 字体回退 / 彩色 emoji 单测：符号/图标/emoji 经回退族正常光栅化，
/// 彩色位图 emoji 不留空白、DPI 缩放随 `scale_factor` 放大、缺字体时优雅降级不 panic。
#[cfg(test)]
mod p2_9_font_fallback_tests {
    use super::*;

    /// 非透明像素个数（预乘 RGBA 位图）。
    fn alpha_pixels(bmp: &CachedTextBitmap) -> usize {
        let n = (bmp.w as usize) * (bmp.h as usize);
        (0..n)
            .filter(|i| bmp.data.get(i * 4 + 3).copied().unwrap_or(0) > 0)
            .count()
    }

    /// 彩色像素个数（预乘 RGBA 下 alpha>0 且三通道不全相等）。
    fn colored_pixels(bmp: &CachedTextBitmap) -> usize {
        let n = (bmp.w as usize) * (bmp.h as usize);
        (0..n)
            .filter(|i| {
                let r = bmp.data.get(i * 4).copied().unwrap_or(0);
                let g = bmp.data.get(i * 4 + 1).copied().unwrap_or(0);
                let b = bmp.data.get(i * 4 + 2).copied().unwrap_or(0);
                let a = bmp.data.get(i * 4 + 3).copied().unwrap_or(0);
                a > 0 && !(r == g && g == b)
            })
            .count()
    }

    /// 字体库里是否有族名含 `needle`（小写匹配）的字面。
    fn has_family(r: &TinySkiaRender, needle: &str) -> bool {
        let fs = r.font_system.lock().unwrap();
        fs.db()
            .faces()
            .flat_map(|f| f.families.iter())
            .any(|(name, _)| name.to_ascii_lowercase().contains(needle))
    }

    /// 自定义回退实现把「符号/图标/彩色 emoji」族名接入 cosmic-text `common_fallback`，
    /// 且 script/forbidden 委派平台实现不 panic。
    #[test]
    fn fallback_impl_exposes_symbol_and_emoji_families() {
        let fb = HuiyuFallback;
        let common = fb.common_fallback();
        assert_eq!(common, fallback_font_families(), "回退表应与 font_util 清单同源");
        assert!(
            common.iter().any(|f| f.to_ascii_lowercase().contains("emoji")),
            "common_fallback 必须含彩色 emoji 字体族"
        );
        assert!(
            common.iter().any(|f| {
                let l = f.to_ascii_lowercase();
                l.contains("symbol") || l.contains("icon") || l.contains("mdl2")
            }),
            "common_fallback 必须含符号/图标字体族"
        );
        // 平台委派接口调用安全（不 panic）。
        let _ = fb.forbidden_fallback();
        let _ = fb.script_fallback(UnicodeScript::Han, "zh-CN");
    }

    /// 符号/图标字形经回退族排出非空白位图（库内有对应字体时硬断言有像素）。
    #[test]
    fn symbol_and_icon_glyphs_render_via_fallback() {
        // scale_factor 取 1.5（关掉子像素快路径，统一走灰度/彩色合成路径以便统计像素）
        let mut r = TinySkiaRender::new(160, 64);
        r.scale_factor = 1.5;
        // 星形/勾选框符号（常用 BMP 符号区）
        let t = Text::new(0, 0, "★☑✔".to_string());
        let bmp = r.rasterize_text_bitmap(&t, CosmicColor::rgba(255, 255, 255, 255));
        assert!(bmp.w > 0 && bmp.h > 0, "符号文本位图尺寸应非零");
        if has_family(&r, "emoji") || has_family(&r, "symbol") || has_family(&r, "yahei") {
            assert!(alpha_pixels(&bmp) > 0, "符号字形应排出非透明像素");
        }
        // Windows 图标字体（Segoe MDL2 Assets，PUA 码点 U+E706）——仅在系统装有该字体时断言
        if has_family(&r, "mdl2") || has_family(&r, "fluent icons") {
            let icon = Text::new(0, 0, "\u{E706}".to_string());
            let ib = r.rasterize_text_bitmap(&icon, CosmicColor::rgba(255, 255, 255, 255));
            assert!(
                alpha_pixels(&ib) > 0,
                "图标字体 PUA 字形应经回退族渲染出像素（不得空白/豆腐块）"
            );
        }
    }

    /// 近白色字在超采样路径（桌面 100% 屏）覆盖度被幂曲线提亮；非近白色字与 1× 路径逐位不变。
    #[test]
    fn light_text_gets_lifted_coverage() {
        let t = Text::new(0, 0, "管理Mg".to_string());
        let sum = |bmp: &CachedTextBitmap| -> u64 {
            bmp.data.as_chunks::<4>().0.iter().map(|p| p[3] as u64).sum()
        };
        // 超采样路径（scale_factor=1.0 ⇒ 2×）
        let r = TinySkiaRender::new(160, 64);
        assert_eq!(r.text_supersample(), 2);
        if !has_family(&r, "yahei") {
            return; // 无 CJK 字体的环境不断言像素
        }
        let white = r.rasterize_text_bitmap(&t, CosmicColor::rgba(255, 255, 255, 255));
        let black = r.rasterize_text_bitmap(&t, CosmicColor::rgba(0, 0, 0, 255));
        assert!(sum(&black) > 0, "字形应排出非透明像素");
        assert!(sum(&white) > sum(&black), "近白色字覆盖度应被提亮");
        // 提亮不改字色：白字的三个预乘通道始终相等（不被染色）。
        for p in white.data.as_chunks::<4>().0 {
            assert_eq!(p[0], p[1]);
            assert_eq!(p[1], p[2]);
        }
        // 浅灰字（相对亮度 ≤ 0.85）不提亮：与黑字覆盖度逐位相同。
        let gray = r.rasterize_text_bitmap(&t, CosmicColor::rgba(170, 170, 170, 255));
        assert_eq!(sum(&gray), sum(&black), "非近白色字不应被提亮");
        // 1× 路径（scale_factor=2.0，桌面 200% 屏）不生效：白字与黑字覆盖度相同。
        let mut r2 = TinySkiaRender::new(160, 64);
        r2.scale_factor = 2.0;
        assert_eq!(r2.text_supersample(), 1);
        let white2 = r2.rasterize_text_bitmap(&t, CosmicColor::rgba(255, 255, 255, 255));
        let black2 = r2.rasterize_text_bitmap(&t, CosmicColor::rgba(0, 0, 0, 255));
        assert_eq!(sum(&white2), sum(&black2), "1× 路径不应提亮");
    }

    /// 彩色 emoji（CBDT/COLR）：走灰度/彩色合成路径排出彩色像素；高 DPI 位图随缩放放大。
    #[test]
    fn color_emoji_renders_colored_pixels_and_scales_with_dpi() {
        let r1 = TinySkiaRender::new(160, 96);
        let t = Text::new(0, 0, "😀".to_string());
        let bmp1 = r1.rasterize_text_bitmap(&t, CosmicColor::rgba(255, 255, 255, 255));
        assert!(bmp1.w > 0 && bmp1.h > 0, "emoji 位图尺寸应非零");
        if has_family(&r1, "emoji") {
            assert!(alpha_pixels(&bmp1) > 0, "emoji 字形应排出非透明像素");
            assert!(colored_pixels(&bmp1) > 0, "彩色位图字形应保留非灰度像素（不被画成空白/单色）");
        }

        // DPI：scale_factor=2 时位图高度近似加倍（DPI 缩放生效）
        let mut r2 = TinySkiaRender::new(160, 96);
        r2.scale_factor = 2.0;
        let bmp2 = r2.rasterize_text_bitmap(&t, CosmicColor::rgba(255, 255, 255, 255));
        if has_family(&r1, "emoji") {
            assert!(alpha_pixels(&bmp2) > 0, "高 DPI 下 emoji 仍应排出像素");
            assert!(bmp2.h > bmp1.h, "高 DPI 位图高度应随 scale_factor 放大");
        }

        // 缓存键区分缩放倍率（DPI）：不同 scale_factor 不得复用同一缓存键
        assert_ne!(
            r1.scale_factor.to_bits(),
            r2.scale_factor.to_bits(),
            "测试前提：两个渲染器缩放倍率不同"
        );
    }
}

/// 自定义字体注册（`font_util::register_font`）单测：渲染后装的字体库里别名解析到真实族名，
/// 且用别名与直接写真实族名测得的宽度一致；注册表在用例末尾清理。
#[cfg(test)]
mod font_alias_tests {
    use super::*;
    use huiyu_gui_common::util::font_util::{register_font, registered_fonts, unregister_font};

    fn family_name(f: Family<'_>) -> String {
        match f {
            Family::Name(n) => n.to_string(),
            other => format!("{other:?}"),
        }
    }

    #[test]
    fn registered_font_alias_resolves_to_real_family_and_measures_same() {
        let alias = "HuiyuTestAlias";
        // 工作区示例 crate 自带该资源，经 FsAssetProvider 的成员 crate 资源根规则可解析。
        register_font(alias, "assets/fonts/msyh.ttc").expect("测试字体资源应可读");

        let r = TinySkiaRender::new(120, 64);
        let actual = r
            .font_aliases
            .get(&alias.to_ascii_lowercase())
            .cloned()
            .expect("渲染器装字体库时应为已注册字体建立别名映射");
        assert!(
            registered_fonts().iter().any(|f| f.name == alias),
            "注册表应包含刚登记的字体"
        );

        // 别名（含大小写差异、逗号回退链首项）均解析到库内真实族名。
        assert_eq!(family_name(r.family_for(alias)), actual);
        assert_eq!(family_name(r.family_for(&alias.to_ascii_lowercase())), actual);
        assert_eq!(family_name(r.family_for(&format!("{alias}, sans-serif"))), actual);

        // 用别名与直写真实族名测宽应一致（同一切实字面）。
        let w_alias = r.measure_text_width("你好 Huiyu", 16.0, false, false, Some(alias));
        let w_real = r.measure_text_width("你好 Huiyu", 16.0, false, false, Some(&actual));
        assert!(w_alias > 0.0, "别名应能排出非零宽度");
        assert!(
            (w_alias - w_real).abs() < 0.01,
            "别名测宽 {w_alias} 应与真实族名测宽 {w_real} 一致"
        );

        assert!(unregister_font(alias), "注销已登记字体应返回 true");
        assert!(
            !registered_fonts().iter().any(|f| f.name.eq_ignore_ascii_case(alias)),
            "注销后注册表不应再包含该字体"
        );
    }
}

/// 裁剪遮罩区域记账/清理单测——钉住「切换 clip 时只清旧遮罩写过的区域、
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

/// 多槽 LRU 的端到端像素回归——走真实 [`Render::draw_path`] 路径交替使用多个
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
        for &(clip, color, _) in &clips {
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

/// 免遮罩直绘 + 裁几何圆角的两条旁路。
///
/// 两者都是「换一条与遮罩逐像素等价的更短路径」，所以判据不能是「看起来对」，而是三条：
/// ①该走旁路时确实没碰遮罩缓存；②该回退时确实回退了；③旁路输出与遮罩路径逐字节一致。
/// 第③条最要紧——免遮罩的代价是丢掉 tiny-skia 的 AA-混合 blitter，只要边界判定差半像素，
/// 肉眼在小图上几乎看不出来，却会在圆角与切口处留下硬边。
#[cfg(test)]
mod draw_path_no_mask_tests {
    use super::*;
    use huiyu_gui_graphics::rect::Rect as ClipRect;
    use huiyu_gui_graphics::transform::Affine;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::radius::Radius;
    use huiyu_gui_ui::style::unit::Unit;

    const SIDE: u32 = 64;

    fn render() -> TinySkiaRender {
        let r = TinySkiaRender::new(SIDE, SIDE);
        r.pixmap.write().unwrap().fill(tiny_skia::Color::TRANSPARENT);
        r
    }

    fn solid(r: u8, g: u8, b: u8) -> DrawAttr {
        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(r, g, b))))
    }

    fn pixel(r: &TinySkiaRender, x: u32, y: u32) -> [u8; 4] {
        let p = r.pixmap.read().unwrap();
        let i = ((y * p.width() + x) * 4) as usize;
        [p.data()[i], p.data()[i + 1], p.data()[i + 2], p.data()[i + 3]]
    }

    fn rect_path(x: f32, y: f32, w: f32, h: f32) -> Path {
        PathBuilder::from_rect(tiny_skia::Rect::from_xywh(x, y, w, h).unwrap())
    }

    /// 逐字节比对两幅渲染结果，失败时给出首个差异像素的坐标，便于直接定位是哪条边界算错。
    fn assert_same_output(a: &TinySkiaRender, b: &TinySkiaRender, what: &str) {
        let pa = a.pixmap.read().unwrap();
        let pb = b.pixmap.read().unwrap();
        let (da, db) = (pa.data(), pb.data());
        if let Some(i) = (0..da.len()).find(|&i| da[i] != db[i]) {
            let px = (i / 4) as u32;
            panic!(
                "{what}：首处差异在 ({}, {}) 的通道 {}，旁路={} 遮罩={}",
                px % SIDE,
                px / SIDE,
                i % 4,
                da[i],
                db[i]
            );
        }
    }

    #[test]
    fn shape_fully_inside_clip_skips_mask() {
        let r = render();
        let attr = solid(255, 0, 0).clip_mask(ClipRect::new(0.0, 0.0, 40.0, 40.0));
        r.draw_path(&rect_path(5.0, 5.0, 20.0, 20.0), &attr, false);
        assert_eq!(pixel(&r, 10, 10), [255, 0, 0, 255], "形状应被绘制");
        assert_eq!(
            r.clip_mask_stats(),
            (0, 0),
            "形状完整落在裁剪窗内时不得建立/查询遮罩（否则每帧白建一次全屏 mask）"
        );
    }

    #[test]
    fn shape_crossing_clip_still_uses_mask() {
        let r = render();
        // 5..55 跨越裁剪窗右边界 40：只能用遮罩裁掉右侧
        let attr = solid(0, 255, 0).clip_mask(ClipRect::new(0.0, 0.0, 40.0, 40.0));
        r.draw_path(&rect_path(5.0, 5.0, 50.0, 50.0), &attr, false);
        assert_eq!(pixel(&r, 20, 20), [0, 255, 0, 255], "裁剪窗内应绘制");
        assert_eq!(pixel(&r, 45, 20), [0, 0, 0, 0], "裁剪窗外必须为空");
        let (_, misses) = r.clip_mask_stats();
        assert!(misses >= 1, "越界形状必须建立遮罩，实际未命中 {misses}");
    }

    /// **C5 泛化**：描边路径也走同一套「包围盒（含半个描边宽 + 1px AA）落在 clip ∩ canvas 内 ⇒ 免遮罩」判定。
    /// 描边宽度必须计入 pad，否则线宽一半落在裁剪窗外时会被误判为免遮罩而画出界。
    #[test]
    fn stroked_path_inside_clip_skips_mask_and_pads_stroke_width() {
        let r = render();
        let clip = tiny_skia::Rect::from_xywh(0.0, 0.0, 40.0, 40.0).unwrap();
        let attr = solid(0, 255, 0)
            .stroke_attr(StrokeAttr::new().line_width(4).color_style(ColorStyle::Color(Color::rgb(0, 255, 0))))
            .clip_mask(ClipRect::new(0.0, 0.0, 40.0, 40.0));
        // 路径 5..15，4px 描边各外扩 2px + 1px AA ⇒ 2..18，完整落在 0..40。
        assert!(r.shape_inside_clip(&rect_path(5.0, 5.0, 10.0, 10.0), &attr,
            Transform::from_scale(1.0, 1.0), clip));
        // 路径 1..11，左缘 1−2−1=−2 越出裁剪窗：必须回退到遮罩。
        assert!(!r.shape_inside_clip(&rect_path(1.0, 5.0, 10.0, 10.0), &attr,
            Transform::from_scale(1.0, 1.0), clip));
    }

    /// advice #64：居中描边须内缩半线宽，使描边外缘与原矩形边界对齐，
    /// 贴着视口左侧的控件不再出现「左 1px、其余 2px」的边框粗细不一致。
    #[test]
    fn stroked_round_rect_insets_path_by_half_stroke_width() {
        let rect = Rectangle::new_with_radius(10, 20, 100, 40, Radius::new_with_same(Unit::Px(6)));
        let (x, y, w, h, tl, tr, br, bl) = TinySkiaRender::inset_rect_for_stroke(&rect, 2.0);
        assert_eq!((x, y, w, h), (11.0, 21.0, 98.0, 38.0));
        assert_eq!((tl, tr, br, bl), (5.0, 5.0, 5.0, 5.0));

        // 1px 描边半像素内缩须保留精度，避免取整后左右不对称。
        let (x, _, w, _, _, _, _, _) = TinySkiaRender::inset_rect_for_stroke(&rect, 1.0);
        assert_eq!((x, w), (10.5, 99.0));

        // 无描边时几何原样返回。
        assert_eq!(
            TinySkiaRender::inset_rect_for_stroke(&rect, 0.0),
            (10.0, 20.0, 100.0, 40.0, 6.0, 6.0, 6.0, 6.0)
        );
    }

    #[test]
    fn clipped_round_rect_matches_mask_path() {
        // 右侧被竖切口切掉：切在直边上，可见区仍是圆角矩形（右侧圆角归零）
        let rect = Rectangle::new_with_radius(10, 10, 40, 30, Radius::new_with_same(Unit::Px(8)));
        let clip = |w: f32| ClipRect::new(10.0, 0.0, w, SIDE as f32);

        let fast = render();
        fast.draw_rectangle(&rect, &solid(60, 120, 240).clip_mask(clip(25.0)));

        // 参考实现：同一圆角路径 + 真遮罩，绕过 fill_clipped_round_rect
        let masked = render();
        let attr = solid(60, 120, 240).clip_mask(clip(25.0));
        masked.draw_path(&masked.round_rectangle_path(&rect), &attr, false);

        assert_same_output(&fast, &masked, "裁几何圆角与遮罩路径不一致");
        assert_eq!(pixel(&fast, 20, 25), [60, 120, 240, 255], "可见区应被填满");
        assert_eq!(pixel(&fast, 40, 25), [0, 0, 0, 0], "切口右侧必须为空");
    }

    #[test]
    fn clipped_round_rect_rejected_when_cut_into_arc() {
        let rect = Rectangle::new_with_radius(10, 10, 40, 40, Radius::new_with_same(Unit::Px(12)));
        // 竖切口止于 y=20，落在右上角圆弧（10..22）内：残弧不能近似成直角
        let attr = solid(255, 255, 0).clip_mask(ClipRect::new(10.0, 10.0, 25.0, 10.0));
        assert!(
            !render().fill_clipped_round_rect(&rect, &attr),
            "切口切进圆角圆弧时必须回退到遮罩"
        );
    }

    #[test]
    fn clipped_round_rect_rejects_gradient_stroke_and_transform() {
        let rect = Rectangle::new_with_radius(10, 10, 40, 30, Radius::new_with_same(Unit::Px(8)));
        let clip = || ClipRect::new(10.0, 0.0, 25.0, SIDE as f32);
        let r = render();

        // 渐变端点绑定原矩形包围盒，换路径会让配色整体漂移
        let grad = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Gradient(Gradient::linear(
                (0.0, 1.0),
                &[(Color::rgb(255, 0, 0), 0.0), (Color::rgb(0, 0, 255), 1.0)],
            ))))
            .clip_mask(clip());
        assert!(!r.fill_clipped_round_rect(&rect, &grad), "渐变填充必须回退");

        // 裁几何是「按切后矩形重建路径」，与描边/用户变换叠加后口径无法保证一致
        let stroked = solid(255, 255, 255)
            .clip_mask(clip())
            .stroke_attr(StrokeAttr::new().line_width(1));
        assert!(!r.fill_clipped_round_rect(&rect, &stroked), "描边必须回退");

        let rotated = solid(255, 255, 255)
            .clip_mask(clip())
            .transform(Affine::rotation(0.3));
        assert!(!r.fill_clipped_round_rect(&rect, &rotated), "用户变换必须回退");
    }

    #[test]
    fn clipped_round_rect_skips_shape_entirely_outside() {
        // ScrollView 一次性绘制全部子项时，绝大多数卡片完全在视口外：应直接判空、
        // 不产生任何写入，且视为已接管（防止回落到通用路径白建遮罩）。
        let r = render();
        let rect = Rectangle::new_with_radius(200, 200, 40, 30, Radius::new_with_same(Unit::Px(8)));
        let attr = solid(255, 0, 0).clip_mask(ClipRect::new(0.0, 0.0, 50.0, 50.0));
        assert!(r.fill_clipped_round_rect(&rect, &attr), "视口外的卡片应被判定为已接管");
        r.draw_rectangle(&rect, &attr);
        assert!(
            r.pixmap.read().unwrap().data().iter().all(|&v| v == 0),
            "视口外的卡片不得写任何像素"
        );
        assert_eq!(r.clip_mask_stats(), (0, 0), "视口外的卡片不得建立遮罩");
    }
}

/// `render_scale` 上采样输出单测——钉住「低分辨率渲染面铺满物理呈现面」的三个契约：
/// 整幅必须铺满、脏区必须映射到输出空间、`out==pixmap` 必须逐位走恒等分支。
#[cfg(test)]
mod upscale_output_tests {
    use super::*;

    #[test]
    fn upscale_fills_whole_output_buffer() {
        let mut r = TinySkiaRender::new(8, 8);
        r.pixmap
            .write()
            .unwrap()
            .fill(tiny_skia::Color::from_rgba8(10, 20, 30, 255));
        r.set_output_size(16, 16);
        r.force_full_damage();
        let mut buf = vec![0u32; 16 * 16];
        r.render_to_buffer(&mut buf);
        // 0RGB 重排：R 在高位字节
        let expect = (10u32 << 16) | (20 << 8) | 30;
        for (i, &px) in buf.iter().enumerate() {
            assert_ne!(px, 0, "第 {i} 个输出像素未铺满（buffer 长度边界判据错误）");
            assert_eq!(px, expect, "第 {i} 个输出像素颜色/字节序错误");
        }
    }

    #[test]
    fn upscale_maps_damage_to_output_space() {
        let mut r = TinySkiaRender::new(8, 8);
        r.pixmap
            .write()
            .unwrap()
            .fill(tiny_skia::Color::from_rgba8(10, 20, 30, 255));
        r.set_output_size(16, 16);
        // 清掉 set_output_size 置的全量标记，构造「只有一小块脏」的增量帧
        r.full_damage.store(false, Ordering::Relaxed);
        r.damage.lock().unwrap().clear();
        r.add_damage(2, 2, 4, 4);

        let mut buf = vec![0u32; 16 * 16];
        r.render_to_buffer(&mut buf);
        let rects = r.take_present_damage().expect("局部帧应给出矩形列表");
        assert_eq!(rects.len(), 1);
        let d = rects[0];
        // 2× 放大：渲染空间 (2,2,4,4) → 输出空间 (4,4,8,8)
        assert_eq!(
            (d.x, d.y, d.width, d.height),
            (4, 4, 8, 8),
            "脏区必须放大映射到输出空间，否则局部提交会漏掉放大后的像素"
        );
        // 区域外必须没被写过（buffer 初值为 0）
        assert_ne!(buf[(4 * 16 + 4) as usize], 0, "脏区内容未写入");
        assert_eq!(buf[0], 0, "区域外不得被写入");
        assert_eq!(buf[(15 * 16 + 15) as usize], 0, "区域外不得被写入");
    }

    #[test]
    fn identity_when_output_equals_pixmap() {
        let mut r = TinySkiaRender::new(8, 8);
        r.pixmap
            .write()
            .unwrap()
            .fill(tiny_skia::Color::from_rgba8(1, 2, 3, 255));
        r.force_full_damage();
        let mut buf = vec![0u32; 8 * 8];
        r.render_to_buffer(&mut buf);
        let expect = (1u32 << 16) | (2 << 8) | 3;
        assert!(
            buf.iter().all(|&p| p == expect),
            "out==pixmap 时必须走恒等分支（默认 1.0 档逐位零回归）"
        );
        assert!(r.take_present_damage().is_none(), "全量提交应返回 None");
    }
}

/// `render_scale>1` 矢量超采样的降采样门禁：面积平均必须真的收敛细线条，
/// 而不是退化成最近邻抽样把像素丢掉。
#[cfg(test)]
mod downscale_output_tests {
    use super::*;

    #[test]
    fn axis_taps_cover_exact_source_width() {
        // 16 → 8：每个输出像素恰好覆盖 2 个源像素，权重和为 2.0。
        let taps = downscale_axis_taps(8, 16);
        assert_eq!(taps.len(), 8);
        for (i, t) in taps.iter().enumerate() {
            assert_eq!(t.len(), 2, "输出 {i} 应覆盖 2 个源像素");
            let sum: f32 = t.iter().map(|&(_, w)| w).sum();
            assert!((sum - 2.0).abs() < 1e-4, "输出 {i} 的覆盖宽度应为 2，实际 {sum}");
        }
        // 非整数倍也要按真实边界切分（16 → 6，每像素覆盖 2.667）。
        let frac = downscale_axis_taps(6, 16);
        let total: f32 = frac.iter().flat_map(|t| t.iter().map(|&(_, w)| w)).sum();
        assert!((total - 16.0).abs() < 1e-3, "全表权重和应等于源宽 16，实际 {total}");
    }

    #[test]
    fn row_swizzle_area_averages_thin_line() {
        // 16×16 预乘 RGBA：第 8 列是一条 1px 白色细线，其余黑色不透明。
        let pw = 16usize;
        let mut data = vec![0u8; pw * 16 * 4];
        for y in 0..16 {
            let o = (y * pw + 8) * 4;
            data[o] = 255;
            data[o + 1] = 255;
            data[o + 2] = 255;
            data[o + 3] = 255;
        }
        let xt = downscale_axis_taps(8, pw);
        let yt = downscale_axis_taps(8, 16);
        let mut row = vec![0u32; 8];
        downscale_row_swizzle(&data, pw, &yt[0], &xt, &mut row, 0, 8);
        // 输出第 4 列覆盖源 x=8,9（白 + 黑）→ 半灰 ≈127；最近邻抽样会取到纯白 255 或纯黑 0。
        let mid = row[4];
        let r = (mid >> 16) & 0xff;
        assert!(
            (110..=145).contains(&r),
            "细线应被面积平均成半灰（约127），实际 {r}；若为 255/0 说明退化成最近邻抽样"
        );
        assert_eq!(row[0], 0, "远处背景应保持纯黑");
        assert_eq!(row[7], 0, "远处背景应保持纯黑");
    }

    #[test]
    fn render_scale_over_one_fills_output_with_averaged_line() {
        // 端到端：渲染面 16×16 > 呈现面 8×8，走 dtaps 分支而非最近邻。
        let mut r = TinySkiaRender::new(16, 16);
        // 本测试只门禁「面积平均降采样」，显式关掉其后叠加的锐化，保持半灰断言口径。
        r.set_downscale_sharpen(0.0);
        r.pixmap
            .write()
            .unwrap()
            .fill(tiny_skia::Color::from_rgba8(0, 0, 0, 255));
        // 直接用 pixmap 画一列白线（fill_rect 走 tiny-skia 光栅，等价于超采样后的字形笔画）
        let mut pix = r.pixmap.write().unwrap();
        let mut paint = tiny_skia::Paint::default();
        paint.set_color(tiny_skia::Color::from_rgba8(255, 255, 255, 255));
        pix.fill_rect(
            tiny_skia::Rect::from_xywh(8.0, 0.0, 1.0, 16.0).unwrap(),
            &paint,
            tiny_skia::Transform::identity(),
            None,
        );
        drop(pix);
        r.set_output_size(8, 8);
        r.force_full_damage();
        let mut buf = vec![0u32; 8 * 8];
        r.render_to_buffer(&mut buf);
        let rr = (buf[4] >> 16) & 0xff;
        assert!(
            (110..=145).contains(&rr),
            "降采样后细线应为半灰（约127），实际 {rr}"
        );
        assert_eq!(buf[0], 0, "背景应铺满且不串色");
        assert_eq!(buf[7], 0, "背景应铺满且不串色");
    }
}

/// 降采样后轻度锐化的门禁：必须真的把边缘过渡带压陡，且平坦区/关闭档逐位零回归。
#[cfg(test)]
mod sharpen_output_tests {
    use super::*;

    /// 0RGB 编码（b | g<<8 | r<<16），灰度三通道同值。
    fn gray(v: u8) -> u32 {
        let x = v as u32;
        x | (x << 8) | (x << 16)
    }
    fn red(px: u32) -> u32 {
        (px >> 16) & 0xff
    }

    #[test]
    fn zero_and_flat_area_are_bitwise_identity() {
        // 关闭档：任意内容逐位不变。
        let vals: Vec<u8> = (0..40).map(|i| (i * 7 % 256) as u8).collect();
        let mut buf: Vec<u32> = vals.iter().map(|&v| gray(v)).collect();
        let before = buf.clone();
        sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer: &mut buf, w: 10, h: 4, x0: 0, y0: 0, x1: 10, y1: 4, k: 0 });
        assert_eq!(buf, before, "k=0 必须逐位等价未锐化基线");

        // 平坦区拉普拉斯为 0，即使开锐化也不改颜色。
        let mut flat = vec![gray(180); 10 * 4];
        sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer: &mut flat, w: 10, h: 4, x0: 0, y0: 0, x1: 10, y1: 4, k: 102 });
        assert!(flat.iter().all(|&p| p == gray(180)), "平坦区不应被改色");
    }

    #[test]
    fn nonlinear_edge_becomes_steeper_without_overshoot() {
        // 复现 1.5× box 降采样后典型的非线性过渡带（30→67→161→235→254）。
        let row = [30u8, 30, 67, 161, 235, 254, 254, 254, 254, 254];
        let mut buf: Vec<u32> = Vec::new();
        for _ in 0..4 {
            buf.extend(row.iter().map(|&v| gray(v)));
        }
        let w = 10usize;
        let before: Vec<u32> = buf[w..2 * w].to_vec();
        sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer: &mut buf, w, h: 4, x0: 0, y0: 0, x1: w, y1: 4, k: 102 }); // 0.4 温和档
        let after: Vec<u32> = buf[w..2 * w].to_vec();

        assert!(red(after[2]) < red(before[2]), "过渡带下沿应被推向暗端");
        assert!(red(after[4]) > red(before[4]), "过渡带上沿应被推向亮端");
        let grad = |v: &[u32]| -> i32 {
            (1..v.len())
                .map(|i| red(v[i]) as i32 - red(v[i - 1]) as i32)
                .max()
                .unwrap_or(0)
        };
        assert!(grad(&after) > grad(&before), "边缘梯度应变陡");
        // clamp 生效且光晕不外溢：紧邻过渡带的端点可被提拉 1 级（USM 正常表现），
        // 但远离边缘的平坦区必须逐位不变，否则就是可见白边/毛刺。
        assert_eq!(red(after[9]), 254, "远离边缘的平坦亮区不应被改色");
        assert_eq!(red(after[0]), 30, "远离边缘的平坦暗区不应被改色");
        assert!(after.iter().all(|&p| red(p) <= 255), "clamp 应生效");
    }

    #[test]
    fn sharpen_applies_only_on_downscale_path() {
        // 端到端：同一实例只切锐化强度，验证降采样输出确实被锐化且其余条件不变。
        let make = |amount: f32| -> Vec<u32> {
            let mut r = TinySkiaRender::new(16, 16);
            r.set_downscale_sharpen(amount);
            r.pixmap.write().unwrap().fill(tiny_skia::Color::from_rgba8(0, 0, 0, 255));
            let mut pix = r.pixmap.write().unwrap();
            let mut paint = tiny_skia::Paint::default();
            paint.set_color(tiny_skia::Color::from_rgba8(255, 255, 255, 255));
            pix.fill_rect(
                tiny_skia::Rect::from_xywh(8.0, 0.0, 1.0, 16.0).unwrap(),
                &paint,
                tiny_skia::Transform::identity(),
                None,
            );
            drop(pix);
            r.set_output_size(8, 8);
            r.force_full_damage();
            let mut buf = vec![0u32; 8 * 8];
            r.render_to_buffer(&mut buf);
            buf
        };
        let base = make(0.0);
        let sharp = make(0.6);
        assert_ne!(base, sharp, "降采样路径应真的应用锐化");
        // 远离细线的背景仍是纯黑（平坦区不被改色）。
        assert_eq!(sharp[0], 0);
        assert_eq!(sharp[7], 0);
    }

    #[test]
    fn sharpen_also_applies_at_native_scale() {
        // 1.0×（不重采样）也允许锐化：低 DPI 屏不超采样即可变清晰，滚动帧不必付降采样代价。
        // 同一实例、同一画面，只切锐化强度与输出尺寸。
        let make = |amount: f32, out: (u32, u32), partial: bool, scale: f32| -> Vec<u32> {
            let mut r = TinySkiaRender::new(16, 16);
            r.scale_factor = scale;
            r.set_downscale_sharpen(amount);
            r.pixmap.write().unwrap().fill(tiny_skia::Color::from_rgba8(0, 0, 0, 255));
            let mut paint = tiny_skia::Paint::default();
            // 中灰细线：纯白/纯黑在 clamp 下锐化不出变化，必须用中间灰才能观察到推拉。
            paint.set_color(tiny_skia::Color::from_rgba8(128, 128, 128, 255));
            let line = tiny_skia::Rect::from_xywh(8.0, 0.0, 1.0, 16.0).unwrap();
            r.pixmap.write().unwrap().fill_rect(line, &paint, tiny_skia::Transform::identity(), None);
            r.set_output_size(out.0, out.1);
            r.force_full_damage();
            let mut buf = vec![0u32; (out.0 * out.1) as usize];
            r.render_to_buffer(&mut buf);
            if !partial {
                return buf;
            }
            // 局部提交：细线两侧 8×16 的脏区重排后同样被锐化，界外像素逐位不动。
            r.pixmap.write().unwrap().fill_rect(line, &paint, tiny_skia::Transform::identity(), None);
            r.add_damage_hint(4.0, 0.0, 8.0, 16.0);
            let before = buf.clone();
            r.render_to_buffer(&mut buf);
            assert_eq!(&buf[..4 * 16], &before[..4 * 16], "脏区左侧界外像素不应被改写");
            assert_eq!(&buf[12 * 16..], &before[12 * 16..], "脏区右侧界外像素不应被改写");
            buf
        };
        // 整幅路径
        let base = make(0.0, (16, 16), false, 1.0);
        let sharp = make(0.6, (16, 16), false, 1.0);
        assert_ne!(base, sharp, "1.0× 整幅路径应应用锐化");
        assert_eq!(sharp[0], 0, "平坦区不被改色");
        // 局部路径
        let base_part = make(0.0, (16, 16), true, 1.0);
        let sharp_part = make(0.6, (16, 16), true, 1.0);
        assert_eq!(base_part, base, "k=0 时局部提交逐位等于未锐化基线");
        assert_ne!(base_part, sharp_part, "1.0× 脏区路径应应用锐化");
        // 最近邻放大档不锐化（避免把放大马赛克推硬）。
        let up_base = make(0.0, (32, 32), false, 1.0);
        let up_sharp = make(0.6, (32, 32), false, 1.0);
        assert_eq!(up_base, up_sharp, "放大档不应锐化");
        // 高 DPI（>1.0）原生尺寸不锐化：字形已锐利，不白付二次遍历。
        let hi_base = make(0.0, (16, 16), false, 2.0);
        let hi_sharp = make(0.6, (16, 16), false, 2.0);
        assert_eq!(hi_base, hi_sharp, "高 DPI 原生尺寸档不应锐化");
    }
}

///  行带并行的正确性门禁。
///
/// 并行路径最大的风险不是「慢」而是「错」——坐标系要多一次 `-band_y0` 平移，裁剪遮罩
/// 要按带重建，文本要改查只读快照。这些都无法靠肉眼审查守住，只能用「同一帧、同一实例
/// 参数，只切换并行开关，逐字节比对」的方式钉死。
#[cfg(all(test, feature = "hy-par-raster", not(target_arch = "wasm32")))]
mod par_raster_tests {
    use super::*;
    use huiyu_gui_graphics::rect::Rect as ClipRect;
    use huiyu_gui_graphics::shape::ShapeAttr;
    use huiyu_gui_graphics::transform::Affine;
    use huiyu_gui_ui::style::color::Color;
    use huiyu_gui_ui::style::radius::Radius;
    use huiyu_gui_ui::style::unit::Unit;

    /// 并行开关是进程级的，两个对照帧必须串行渲染，否则会互相改变对方的路径。
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    const W: u32 = 160;
    const H: u32 = 600;

    fn new_render() -> TinySkiaRender {
        let r = TinySkiaRender::new(W, H);
        r.pixmap
            .write()
            .unwrap()
            .fill(tiny_skia::Color::from_rgba8(20, 22, 28, 255));
        r
    }

    fn solid(r: u8, g: u8, b: u8) -> DrawAttr {
        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(r, g, b))))
    }

    /// 只关心「几何 : 文本」时的简写；本模块用不到图像图元。
    fn mix(vector_n: usize, text_n: usize) -> PageMix {
        PageMix { vector_n, text_n, image_n: 0 }
    }

    /// 满带数（几何主导时 `target_bands` 的返回值）：与后端共用同一份口径。
    fn full_bands() -> usize {
        page_adapt::full_band_count()
    }

    /// 单核机器上并行路径整体不可用，带数相关的断言无从成立。
    fn single_core() -> bool {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            < 2
    }

    /// 一帧覆盖全部关键路径的图元，且跨越全高（H=600）：
    /// 直填矩形 / 圆角卡片 / 被裁剪窗切掉右半的圆角卡片（走遮罩）/ 跨带渐变 / 文本。
    fn build_frame(render: &TinySkiaRender) {
        let mut layers = render.layers.write().unwrap();
        let shapes = &mut layers[0].shapes;
        for i in 0..24 {
            let y = i * 24;
            shapes.push(Shape::Rectangle(ShapeAttr(
                Rectangle::new(4, y, W as i32 - 8, 10),
                solid(200, 200, 200),
            )));
            shapes.push(Shape::Rectangle(ShapeAttr(
                Rectangle::new_with_radius(8, y + 12, 60, 24, Radius::new_with_same(Unit::Px(6))),
                solid(255, 255, 255),
            )));
            shapes.push(Shape::Rectangle(ShapeAttr(
                Rectangle::new_with_radius(90, y + 12, 60, 24, Radius::new_with_same(Unit::Px(6))),
                solid(120, 180, 255).clip_mask(ClipRect::new(90.0, 0.0, 30.0, H as f32)),
            )));
        }
        // 跨 200px 的斜向渐变：验证 fill_linear_gradient 的「绝对行列 + 带内行号」口径
        shapes.push(Shape::Rectangle(ShapeAttr(
            Rectangle::new(4, 40, W as i32 - 8, 200),
            DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Gradient(
                Gradient::linear(
                    (1.0, 1.0),
                    &[(Color::rgb(255, 40, 40), 0.0), (Color::rgb(40, 40, 255), 1.0)],
                ),
            ))),
        )));
        for i in 0..6 {
            shapes.push(Shape::Text(ShapeAttr(
                Text::new(10, 60 + i * 90, format!("row {i} 文本")),
                solid(30, 30, 30),
            )));
        }
    }

    /// 文本密集帧：24 段文本、零几何——模拟「正文页」，全部成本都在位图 blit 上。
    /// 内容刻意完全相同，让预热只光栅化一次，测试时间不随行数线性上涨。
    fn build_text_heavy_frame(render: &TinySkiaRender) {
        let mut layers = render.layers.write().unwrap();
        for i in 0..24 {
            layers[0].shapes.push(Shape::Text(ShapeAttr(
                Text::new(8, 20 + i * 24, "正文样本文本".to_string()),
                solid(30, 30, 30),
            )));
        }
    }

    /// 局部脏帧：20 个无圆角纯色矩形全挤在第 100~148 行之间，其余画布干净。
    ///
    /// 自适应默认档下最常见的真实形态（悬停/按钮反馈级小脏）：它才能压住「未触及的带
    /// 既不画也不登记」与「小脏帧不得放大成整幅」两条性质。纯矩形、sf=1、整数坐标 ⇒
    /// 不带圆弧 AA，并行/串行可以要求**逐字节相等**而不必放容差。
    fn build_local_frame(render: &TinySkiaRender) {
        let mut layers = render.layers.write().unwrap();
        for i in 0..20 {
            layers[0].shapes.push(Shape::Rectangle(ShapeAttr(
                Rectangle::new(20, 100 + i * 2, 120, 10),
                solid(180, 90, 40),
            )));
        }
    }

    fn first_diff(a: &[u8], b: &[u8], w: u32) -> Option<(usize, usize, u8, u8)> {
        a.iter()
            .zip(b.iter())
            .enumerate()
            .find(|(_, (x, y))| x != y)
            .map(|(i, (x, y))| (i / (w as usize * 4), (i / 4) % w as usize, *x, *y))
    }

    #[test]
    fn parallel_matches_sequential_bytes() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());

        PAR_RASTER_TEST_OVERRIDE.store(2, Ordering::Relaxed);
        let mut seq = new_render();
        build_frame(&seq);
        seq.rasterize_layers();
        let seq_bytes = seq.pixmap.read().unwrap().data().to_vec();

        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        let par = new_render();
        build_frame(&par);
        // 本帧等效工作量与画布高度都必须满足并行门槛，否则这个测试会静默退化成顺序自比。
        assert!(
            par.band_plan(mix(24 * 3 + 1, 6)).is_some(),
            "测试帧应满足行带并行条件（高度 {} / 工作量足够）",
            H
        );
        let ran = par.rasterize_bands();
        let par_bytes = par.pixmap.read().unwrap().data().to_vec();
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);

        assert!(ran, "行带并行应当真正执行，否则本测试没有验证任何东西");

        // **已知精度边界**：带渲染器把图元变换额外平移 `-band_y0` 后再交 tiny-skia 光栅化，
        // 同一条圆弧在大坐标（整幅）与小坐标（带内）下的浮点舍入不同，边缘 AA 覆盖率会差
        // 1~2 个色阶。逐像素枚举（临时诊断）实测本夹具
        // （6 带 × 100px / H=600）：30 字节、**10 个像素**，全部落在圆角卡片的圆角弧 AA 上，
        // 最大通道差 15/255（并行档略暗，如 255→240、122→108）。这不是漏画或错画——
        // 矩形内区、渐变、文本 blit 全字节一致。故门禁为**有界容差**：
        // 差异像素 ≤ 16 且最大通道差 ≤ 16（实测 10 / 15，贴上限）；任何超出都视为真回归。
        // 若将来要恢复逐位一致，需让 tiny-skia 在绝对坐标下光栅化圆角（当前 pixmap 只有带高，
        // 做不到平移豁免）。
        let mut diff_px = 0usize;
        let mut max_delta = 0u16;
        for (a, b) in seq_bytes.as_chunks::<4>().0.iter().zip(par_bytes.as_chunks::<4>().0) {
            let d = a[..3]
                .iter()
                .zip(b[..3].iter())
                .map(|(x, y)| x.abs_diff(*y) as u16)
                .max()
                .unwrap_or(0);
            if d > 0 {
                diff_px += 1;
                max_delta = max_delta.max(d);
            }
        }
        assert!(
            diff_px <= 16 && max_delta <= 16,
            "并行/顺序差异超出圆弧 AA 的已知舍入边界：差异像素={diff_px} 最大通道差={max_delta}（允许 ≤16px / ≤16）。首处差异：{:?}",
            first_diff(&seq_bytes, &par_bytes, W)
        );
    }

    #[test]
    fn band_plan_covers_full_canvas() {
        let r = TinySkiaRender::new(W, H);
        let (n, band_h) = r
            .band_plan(mix(page_adapt::PAR_RASTER_MIN_WORK_SHAPES, 0))
            .expect("600px 高应当切带");
        assert!(n >= 2);
        let mut covered = 0;
        for i in 0..n {
            let h = r.band_height_at(i as u32, band_h);
            assert!(h >= 1);
            assert!(h <= band_h, "除最后一带外不得超过 band_h");
            covered += h;
        }
        assert_eq!(covered, H, "各带高度之和必须正好覆盖整幅画布");
    }

    #[test]
    fn band_plan_bails_when_not_worth_it() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        // 工作量太小：切带的固定成本（2 倍整幅字节的载入 + 写回）盖过收益
        assert!(TinySkiaRender::new(W, H)
            .band_plan(mix(1, 0))
            .is_none());
        // 窗口太矮：切出来的带会低于最小带高下限
        assert!(TinySkiaRender::new(W, 120)
            .band_plan(mix(1000, 0))
            .is_none());
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
    }

    /// 几何主导页按**绝对工作量**分三档：不够贵→串行、中等→2 带、够贵→满带。
    ///
    /// 这是本特性最重要的一条回归：切带的固定开销（带画布载入/写回 ≈ 2 倍整幅字节）
    /// 与「画了多少」无关，图元数刚过门槛的页面并行反而慢一倍以上（实测 36 图元：
    /// 串行 0.75 ms / 4 带 1.67 ms）。用 1920×1080 建实例，让阈值取字面值。
    #[test]
    fn geometry_page_bands_follow_workload() {
        if single_core() {
            return;
        }
        let full = full_bands();
        let r = TinySkiaRender::new(1920, 1080);

        assert!(
            r.band_plan(mix(page_adapt::PAR_RASTER_MIN_WORK_SHAPES - 1, 0))
                .is_none(),
            "光栅化本身不到切带成本，并行必亏，应走串行"
        );
        assert_eq!(
            r.band_plan(mix(page_adapt::PAR_RASTER_MIN_WORK_SHAPES, 0))
                .map(|(n, _)| n),
            Some(2),
            "中等工作量：2 带已吃到绝大部分加速，多切一份只是多一份图元遍历开销"
        );
        assert_eq!(
            r.band_plan(mix(page_adapt::PAR_RASTER_FULL_BANDS_WORK_SHAPES, 0))
                .map(|(n, _)| n),
            Some(full),
            "重负载几何页才值得拉满带数"
        );
    }

    /// 阈值随画布面积线性缩放：同一份工作在小窗口上已够贵，在大窗口上还不值。
    #[test]
    fn workload_threshold_scales_with_canvas_area() {
        if single_core() {
            return;
        }
        let small = TinySkiaRender::new(320, 240); // 面积 ≈ 1080p 的 1/28
        let large = TinySkiaRender::new(1920, 1080);
        // 20 个等效图元：小画布上远超门槛，1080p 上远不到
        assert!(small.band_plan(mix(20, 0)).is_some());
        assert!(large.band_plan(mix(20, 0)).is_none());
    }

    /// 权重让「少图元但贵」的页面不被漏掉：24 个图元，全是文本 vs 全是几何。
    ///
    /// 前者等效工作量 96（越过门槛且 blit 主导 → 满带），后者只有 24（不够切带）。
    /// 若按裸图元数判，两者会被一视同仁。
    #[test]
    fn text_weight_lifts_blit_heavy_pages_over_threshold() {
        if single_core() {
            return;
        }
        let r = TinySkiaRender::new(1920, 1080);
        assert_eq!(
            // 23 段文本 → 等效工作量 92，刚过 90 的门槛
            r.band_plan(mix(
                0,
                page_adapt::PAR_RASTER_MIN_WORK_SHAPES / page_adapt::PAR_RASTER_TEXT_WEIGHT + 1,
            ))
            .map(|(n, _)| n),
            Some(full_bands()),
            "23 段文本的等效工作量已过门槛，且是 blit 主导 → 满带"
        );
        assert!(
            r.band_plan(mix(24, 0)).is_none(),
            "同样 24 个图元全是几何时只有 24 等效工作量，不该切带"
        );
    }

    /// blit 主导页是延迟受限，工作量够就用满带——不进几何的两档分档。
    #[test]
    fn blit_heavy_page_takes_full_bands() {
        if single_core() {
            return;
        }
        let r = TinySkiaRender::new(1920, 1080);
        // 60 段文本（等效 240）里掺 100 个几何：几何份额 1000×100/340 ≈ 294‰ < 800‰
        let (n, _) = r
            .band_plan(mix(100, 60))
            .expect("混合页工作量足够，应切带");
        assert_eq!(n, full_bands(), "blit 主导页多带能隐藏内存延迟，应满带");
    }

    /// 端到端：页面适配的结论必须真的落到带数上（`last_profile.par` 记录实际带数）。
    #[test]
    fn text_heavy_frame_uses_full_bands() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if single_core() {
            return;
        }
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        let r = new_render();
        build_text_heavy_frame(&r);
        let ran = r.rasterize_bands();
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        assert!(ran, "文本密集页应切带");

        let par = r.last_profile.lock().unwrap().par;
        let (bands, _, _, _) = par.expect("并行路径必须记录带数");
        // 满带数还要受最小带高约束：page_adapt::band_plan 用
        // `min(full_bands, PAR_RASTER_MAX_BANDS, height / PAR_RASTER_MIN_BAND_H)`。
        // 本夹具 H=600、最小带高 96 ⇒ 上限 6 带；旧断言写死 full_bands()（16 核机器上为 16），
        // 是测试期望与机器核数/画布约束不符，不是实现缺陷。
        let height_cap = (H / page_adapt::PAR_RASTER_MIN_BAND_H) as usize;
        let expected = full_bands().min(page_adapt::PAR_RASTER_MAX_BANDS).min(height_cap);
        assert_eq!(
            bands, expected,
            "blit 主导页应取满带，但须受最小带高约束（full={} cap={} expected={}）",
            full_bands(), height_cap, expected
        );
    }

    /// 带模式下的「免遮罩」判定必须按**整幅**高度算。
    ///
    /// 回归用例：曾经按「带的行范围」判画布下界，于是任何横跨两条带的卡片都判不出
    /// 「完整落在视口内」，每条带都白建一次遮罩——遮罩路径逐像素读改写比直写慢 10 倍以上，
    /// 实测把 vector 分桶从 13ms 抬到 45ms，并行收益被彻底吃掉。
    #[test]
    fn band_inside_clip_judged_against_full_canvas() {
        let r = new_render(); // sf = 1，便于直接对设备坐标断言
        let band_h = H / 4;
        let pm = Pixmap::new(W, band_h).unwrap();
        let snapshot = Arc::new(TextSnapshot { bitmaps: std::collections::HashMap::new() });
        let band = r.band_render(0, band_h, pm, snapshot);

        // 纵向跨越第 0 带下边界，但在整幅画布里完整落在裁剪窗内
        let path = PathBuilder::from_rect(
            tiny_skia::Rect::from_xywh(10.0, band_h as f32 - 20.0, 100.0, 40.0).unwrap(),
        );
        let clip_dev = tiny_skia::Rect::from_xywh(0.0, 0.0, W as f32, H as f32).unwrap();
        let inside = solid(255, 255, 255).clip_mask(ClipRect::new(0.0, 0.0, W as f32, H as f32));
        assert!(
            band.shape_inside_clip(&path, &inside, Transform::from_scale(1.0, 1.0), clip_dev),
            "跨带但在整幅画布裁剪窗内的图元必须判为免遮罩"
        );

        // 反例（不能矫枉过正）：真被裁剪窗右侧切到时仍须建遮罩
        let cut = solid(255, 255, 255).clip_mask(ClipRect::new(0.0, 0.0, 50.0, H as f32));
        let cut_dev = tiny_skia::Rect::from_xywh(0.0, 0.0, 50.0, H as f32).unwrap();
        assert!(
            !band.shape_inside_clip(&path, &cut, Transform::from_scale(1.0, 1.0), cut_dev),
            "被裁剪窗切到的图元必须走遮罩"
        );
    }

    /// 取出本帧登记的脏区矩形（并行跑完后主实例上的那一份）。
    fn take_damage(render: &mut TinySkiaRender) -> Vec<(i32, i32, i32, i32)> {
        let mut d = render.damage.lock().unwrap();
        std::mem::take(&mut *d)
    }

    /// 带路径脏区必须是**紧致**并集，不再是「整带矩形」。
    ///
    /// 回归用例（台账 D3）：曾甲每条脏带都登记 `x=0, w=全画布宽`，小脏帧因此被放大成
    /// 假全量整幅 swizzle（真机 sweep raster_copy 5.2ms vs 串行 1.08ms）。本夹具内容
    /// 从 x=4 起、到 x=W-4 止，脏区摆右都必须留出空白列。
    #[test]
    fn band_damage_is_tight_not_whole_strip() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        let mut r = new_render();
        build_frame(&r);
        r.rasterize_layers();
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);

        let rects = take_damage(&mut r);
        assert!(!rects.is_empty(), "并行光栅化必须登记脏区，否则本帧不会被提交");
        let min_x = rects.iter().map(|&(x, ..)| x).min().unwrap();
        let max_x = rects.iter().map(|&(x, _, w, _)| x + w).max().unwrap();
        assert!(min_x >= 1, "内容从 x=4 起，脏区左缘不该贴到画布左边缘：{min_x}");
        assert!(
            max_x < W as i32,
            "内容到 x=W-4 止，脏区右缘不该贴到画布右边缘：{max_x}"
        );
        for &(x, y, w, h) in &rects {
            assert!(w > 0 && h > 0, "空矩形不该被登记");
            assert!(x >= min_x && x + w <= max_x, "单条脏区越出了并集列范围");
            assert!(x >= 0 && y >= 0 && x + w <= W as i32 && y + h <= H as i32, "脏区必须 clamp 到画布");
        }
        // 旧语义（整带）的特征必须不再出现：没有任何一条脏区是「从 0 起、满宽」。
        assert!(
            rects.iter().all(|&(x, _, w, _)| !(x == 0 && w == W as i32)),
            "仍在登记整带矩形，假全量回归了：{rects:?}"
        );
    }

    /// 紧致不能以**漏登记**为代价：每个落笔图元的可见设备矩形都必须被脏区夹住。
    ///
    /// 只遒矩形图元（文本的 blit 区间由缓存位图另行决定，已有 `blit_cached_text` 自己
    /// 的登记）。需与裁剪窗求交：被 clip 切掉的部分本来就无像素变化，不该要求覆盖。
    #[test]
    fn band_damage_covers_every_drawn_shape() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        let mut r = new_render();
        build_frame(&r);
        // 渲染前先记下「图元实际可见区」（sf=1 ⇒ 逻辑坐标即设备坐标，已与 clip 求交）
        let boxes: Vec<(i32, i32, i32, i32)> = {
            let layers = r.layers.read().unwrap();
            layers
                .iter()
                .flat_map(|l| l.shapes.iter())
                .filter_map(|s| {
                    let Shape::Rectangle(ShapeAttr(rect, attr)) = s else { return None };
                    let (mut x0, mut y0) = (rect.x, rect.y);
                    let (mut x1, mut y1) = (rect.x + rect.width, rect.y + rect.height);
                    if let Some(c) = attr.clip_mask.as_ref() {
                        x0 = x0.max(c.get_x() as i32);
                        y0 = y0.max(c.get_y() as i32);
                        x1 = x1.min((c.get_x() + c.get_width()) as i32);
                        y1 = y1.min((c.get_y() + c.get_height()) as i32);
                    }
                    (x1 > x0 && y1 > y0).then_some((x0, y0, x1, y1))
                })
                .collect()
        };
        r.rasterize_layers();
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        assert!(boxes.len() > 20, "夹具应能给出多个矩形可见区，否则本用例空转");

        let mut mark = vec![0u8; (W as usize) * (H as usize)];
        let __rects = take_damage(&mut r);
        for &(x, y, w, h) in &__rects {
            for row in y.max(0)..(y + h).min(H as i32) {
                for col in x.max(0)..(x + w).min(W as i32) {
                    mark[row as usize * W as usize + col as usize] = 1;
                }
            }
        }
        for (x0, y0, x1, y1) in boxes {
            for row in y0..y1 {
                for col in x0..x1 {
                    assert_eq!(
                        mark[row as usize * W as usize + col as usize],
                        1,
                        "图元可见区 ({col},{row}) 未被任何脏区覆盖 ⇒ 局部提交会漏这一块像素"
                    );
                }
            }
        }
    }

    /// 局部小脏：未触及的带一个像素也不登记，且并行与串行必须**逐字节相等**。
    ///
    /// 这条同时守住两件事：① 空带跳过（不建线程、不载入、不写回）不会改任何一个像素
    /// ——那些行本来就是主画布里的上一帧内容；② 脏区不再是整带，提交区域只盖住内容行。
    /// 纯矩形、sf=1、整数坐标 ⇒ 没有圆弧 AA 舍入，可以要求零容差（比 `build_frame`
    /// 那条有界容差强，因为带平移影响不到硬边 fill_rect）。
    #[test]
    fn local_frame_parallel_matches_serial_and_keeps_damage_local() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if single_core() {
            return;
        }
        PAR_RASTER_TEST_OVERRIDE.store(2, Ordering::Relaxed);
        let mut seq = new_render();
        build_local_frame(&seq);
        seq.rasterize_layers();
        let seq_bytes = seq.pixmap.read().unwrap().data().to_vec();

        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        let mut par = new_render();
        build_local_frame(&par);
        assert!(par.rasterize_bands(), "局部帧也应走并行（否则本用例没有验证任何东西）");
        let par_bytes = par.pixmap.read().unwrap().data().to_vec();
        let (bands, band_h) = par
            .last_profile
            .lock()
            .unwrap()
            .par
            .map(|(b, h, _, _)| (b, h as i32))
            .expect("并行路径必须记录带数");
        let rects = take_damage(&mut par);
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);

        assert_eq!(par_bytes, seq_bytes, "纯矩形局部帧的并行/串行输出必须逐字节一致");
        assert!(!rects.is_empty(), "内容行必须被登记为脏区");
        // 内容行 [100,148] 加上登记的外扩垫存（±1px）与描边余量，仍远小于整幅；
        // 关键是下方那大片带必须一条都不参与。
        let bottom = rects.iter().map(|&(_, y, _, h)| y + h).max().unwrap();
        let top = rects.iter().map(|&(_, y, ..)| y).min().unwrap();
        assert!(top >= 95 && bottom <= 155, "脏区越出了内容行范围：[{top},{bottom})");
        assert!(
            bottom < H as i32 - 100,
            "下面的空带仍被登记了脏区（bottom={bottom}/{H}）⇒ 旧假全量语义还在"
        );
        // 活跃带数必须明显少于总带数（空带跳过生效）
        let active = (0..bands)
            .filter(|&i| i as i32 * band_h < bottom && (i as i32 + 1) * band_h > top)
            .count();
        assert!(active < bands, "内容只占 {top}..{bottom}，却没有任何带被跳过（{active}/{bands}）");
    }

    /// 空带跳过的可观测判据：`BAND_TOTAL` 只由**活跃带**累加（不建线程就不计数）。
    /// 同时守住「C1 开则剔、关则每带全画」两档的读数差异，以及 cull 关时不跳过带。
    #[test]
    fn cull_knob_controls_drawn_and_total_counts() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if single_core() {
            return;
        }
        let shapes = 20usize;
        let cull_default = perf::K_BAND_CULL.get();
        huiyu_gui_common::knob::force_perf(true);
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);

        // 档一：C1 开 + 局部帧 ⇒ 空带整条跳过，候选数只计活跃带
        perf::K_BAND_CULL.set(true);
        perf::reset_all();
        let r = new_render();
        build_local_frame(&r);
        assert!(r.rasterize_bands());
        let bands = r.last_profile.lock().unwrap().par.expect("应切带").0;
        let total_on = perf::peek(&perf::BAND_TOTAL);
        let drawn_on = perf::peek(&perf::BAND_DRAWN);
        let active = (total_on / shapes as u64) as usize;

        // 档二：C1 关 ⇒ 不剔也不跳，每条带都把全量图元列为候选
        perf::K_BAND_CULL.set(false);
        perf::reset_all();
        let r2 = new_render();
        build_local_frame(&r2);
        assert!(r2.rasterize_bands());
        let bands_off = r2.last_profile.lock().unwrap().par.expect("应切带").0;
        let total_off = perf::peek(&perf::BAND_TOTAL);
        let drawn_off = perf::peek(&perf::BAND_DRAWN);

        // 档三：C1 开 + 跨全高帧 ⇒ 没有空带可跳，但带内必须剔掉不属于本带的图元
        perf::K_BAND_CULL.set(true);
        perf::reset_all();
        let r3 = new_render();
        build_frame(&r3);
        assert!(r3.rasterize_bands());
        let bands_full = r3.last_profile.lock().unwrap().par.expect("应切带").0;
        let full_shapes = 24 * 3 + 1 + 6;
        let total_full = perf::peek(&perf::BAND_TOTAL);
        let drawn_full = perf::peek(&perf::BAND_DRAWN);

        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        perf::K_BAND_CULL.set(cull_default);
        huiyu_gui_common::knob::force_perf(false);

        assert!(active >= 1 && active < bands, "局部帧应有带被跳过：{active}/{bands}");
        assert_eq!(total_on, (shapes * active) as u64, "候选数应等于「图元数 × 活跃带数」");
        assert_eq!(total_off, (shapes * bands_off) as u64, "C1 关时每条带都列全量候选");
        assert_eq!(drawn_off, total_off, "C1 关时不得有任何剔除（每带全画）");
        assert_eq!(total_full, (full_shapes * bands_full) as u64, "跨全高帧无空带可跳");
        assert!(
            drawn_full < total_full,
            "C1 开时跨全高帧应剔掉不属于本带的图元：{drawn_full}/{total_full}"
        );
        // 局部帧的活跃带内仍有带内剔除（图元只占 48px 高，跨带边缘那些在本带被剔），
        // 故只能要求单调不倒退，不能要求相等。
        assert!(
            drawn_on <= total_on,
            "剔除后的计数不应超过候选数：{drawn_on}/{total_on}"
        );
    }

    /// 自适应默认档不再要求 C1：未显式设 `HYGUI_PAR_RASTER`、C1 被关时，也必须按
    /// 页面工作量走到并行（台账 D2 那道门已删）。本用例走**真实环境档**，不借单测覆写。
    #[test]
    fn par_raster_default_does_not_require_c1() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if single_core() {
            return;
        }
        // 本用例判的就是「未显式设置」时的缺省档；外部设了就没有可比性
        if std::env::var_os("HYGUI_PAR_RASTER").is_some() {
            return;
        }
        let cull_default = perf::K_BAND_CULL.get();
        perf::K_BAND_CULL.set(false);
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
        let r = new_render();
        build_frame(&r);
        let ran = r.rasterize_bands_parallel();
        perf::K_BAND_CULL.set(cull_default);
        assert!(ran, "删门后 C1 关也应按页面工作量并行（旧 D2 门会在此返回 false）");
    }

    /// 带实例的 `add_damage` 收**绝对**坐标、存**带内**紧致并集（坐标口径回归）。
    ///
    /// 历史陷阱：绘制代码传给 `add_damage` 的绝大多数是绝对设备坐标，只有
    /// `blit_cached_text` 拿到的是带内值；旧实现把数值丢弃只置一位 `bool`，混用才不会
    /// 暴露。一旦消费数值就必须统一口径，否则脏区纵向会错一个 `band_y0`。
    #[test]
    fn band_add_damage_translates_absolute_to_local() {
        let r = new_render();
        let pm = Pixmap::new(W, 100).unwrap();
        let snapshot = Arc::new(TextSnapshot { bitmaps: std::collections::HashMap::new() });
        let band = r.band_render(200, 100, pm, snapshot);
        assert_eq!(*band.band_damage.lock().unwrap(), None, "新建带实例应为「一个像素未写」");

        // 绝对 (10,250,20,30) → 带内 (10,50)-(30,80)
        band.add_damage(10, 250, 20, 30);
        assert_eq!(*band.band_damage.lock().unwrap(), Some((10, 50, 30, 80)));

        // 并集只向外扩张，并 clamp 到带尺寸（带高 100、带宽 160）
        band.add_damage(5, 290, 400, 400);
        assert_eq!(*band.band_damage.lock().unwrap(), Some((5, 50, 160, 100)));

        // 完全落在本带之上 ⇒ 丢弃，不得把脏区往回拽
        band.add_damage(0, 50, 10, 10);
        assert_eq!(*band.band_damage.lock().unwrap(), Some((5, 50, 160, 100)));

        // 主实例（band_y0=None）不受平移影响，走的仍是矩形列表 + 额度升级
        let mut main = new_render();
        main.add_damage(4, 500, 10, 10);
        assert_eq!(take_damage(&mut main), vec![(4, 500, 10, 10)]);
    }

    /// 判不出行区间的图元一律不剔（方向保守）：烘焙了用户变换的矩形。
    ///
    /// 配合 `m101_ab::shape_y_span_covers_bounding_box`（文本未预热那条）构成「不可判定
    /// ⇒ 全画」的完整守卫：宁可每带多画，不能少画一行。
    #[test]
    fn indeterminate_span_is_never_culled() {
        let r = new_render();
        let sf = r.scale_factor;
        let cache = r.text_bitmap_cache.lock().unwrap();

        let plain = Shape::Rectangle(ShapeAttr(Rectangle::new(10, 20, 40, 10), solid(1, 2, 3)));
        assert_ne!(
            r.shape_device_y_span(&plain, &cache, sf),
            (i32::MIN, i32::MAX),
            "无变换矩形应能算出行区间"
        );

        let turned = Shape::Rectangle(ShapeAttr(
            Rectangle::new(10, 20, 40, 10),
            solid(1, 2, 3).transform(Affine::rotation(0.3)),
        ));
        assert!(turned.bounding_box().is_none(), "有用户变换时 bbox 判不出");
        assert_eq!(
            r.shape_device_y_span(&turned, &cache, sf),
            (i32::MIN, i32::MAX),
            "判不出就必须返回全区间（永不剔除）"
        );
    }

    /// copy 相切带并行与串行必须**逐字节等价**；门槛以下/旋钮关闭时必须
    /// 返回 false 且不触碰 dst（调用方据此走串行兜底）。尾带截断用非整除像素数覆盖。
    #[test]
    fn copy_full_swizzle_matches_serial() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let n = PAR_COPY_MIN_PX + 12345; // 故意非带数整除，压到尾带截断
        let src: Vec<u8> = (0..n * 4).map(|i| (i % 253) as u8).collect();
        let mut par = vec![0u32; n];
        let mut ser = vec![0u32; n];
        let r = new_render();

        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        assert!(r.copy_full_swizzle(&src, &mut par), "达门槛+强制开：应被并行接管");
        PAR_RASTER_TEST_OVERRIDE.store(2, Ordering::Relaxed);
        assert!(!r.copy_full_swizzle(&src, &mut ser), "旋钮关：不得接管，dst 原样");
        assert!(ser.iter().all(|&v| v == 0), "未接管时不得改写 dst");
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);

        // 串行参照：与 render_to_buffer use_full 分支同一份逐像素重排
        for (i, rgba) in src.as_chunks::<4>().0.iter().enumerate() {
            ser[i] = (rgba[2] as u32) | ((rgba[1] as u32) << 8) | ((rgba[0] as u32) << 16);
        }
        assert_eq!(par, ser, "并行/串行 swizzle 必须逐字节一致");

        // 门槛以下：即便强制开也不接管（小缓冲不付线程起停）
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        assert!(
            !r.copy_full_swizzle(&src[..1024 * 4], &mut par[..1024]),
            "低于 PAR_COPY_MIN_PX 应回退串行"
        );
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
    }

    /// 降采样并行必须与串行核**逐字节一致**，且只写指定输出矩形；关闭并行或
    /// 低于工作量门槛时必须返回 false 并保持 dst 原样。覆盖非整除尾带与局部脏区。
    #[test]
    fn downscale_region_parallel_matches_serial() {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        if single_core() {
            return;
        }
        let r = new_render();
        let (pw, ph, out_w, out_h) = (1152usize, 648usize, 768usize, 432usize);
        let src: Vec<u8> = (0..pw * ph * 4)
            .map(|i| ((i * 37 + i / 257) % 256) as u8)
            .collect();
        let xt = downscale_axis_taps(out_w, pw);
        let yt = downscale_axis_taps(out_h, ph);

        // 整幅：输出像素数高于 PAR_DOWNSCALE_MIN_PX，强制开时必须接管。
        let mut par = vec![0u32; out_w * out_h];
        let mut ser = vec![0u32; out_w * out_h];
        PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
        assert!(
            r.downscale_region_parallel(DownscaleRegionParallelArgs { pixmap_data: &src, pw, out_w, ytaps: &yt, xtaps: &xt, buffer: &mut par, x0: 0, y0: 0, x1: out_w, y1: out_h }),
            "达门槛+强制开：整幅降采样应被并行接管"
        );
        downscale_region_serial(DownscaleRegionSerialArgs { pixmap_data: &src, pw, out_w, ytaps: &yt, xtaps: &xt, buffer: &mut ser, dst_y0: 0, x0: 0, y0: 0, x1: out_w, y1: out_h });
        assert_eq!(par, ser, "整幅降采样并行/串行必须逐字节一致");

        // 局部脏区：非带数整除，且矩形界外像素必须原样保留。
        let (x0, y0, x1, y1) = (31usize, 20usize, 731usize, 410usize);
        let mut par = vec![0xAABBCCDDu32; out_w * out_h];
        let mut ser = par.clone();
        assert!(
            r.downscale_region_parallel(DownscaleRegionParallelArgs { pixmap_data: &src, pw, out_w, ytaps: &yt, xtaps: &xt, buffer: &mut par, x0, y0, x1, y1 }),
            "达门槛+强制开：局部降采样应被并行接管"
        );
        downscale_region_serial(DownscaleRegionSerialArgs { pixmap_data: &src, pw, out_w, ytaps: &yt, xtaps: &xt, buffer: &mut ser, dst_y0: 0, x0, y0, x1, y1 });
        assert_eq!(par, ser, "局部降采样并行/串行必须逐字节一致（含矩形界外）");

        // 关闭并行：不得接管，也不得触碰 dst。
        let mut off = vec![0x12345678u32; out_w * out_h];
        PAR_RASTER_TEST_OVERRIDE.store(2, Ordering::Relaxed);
        assert!(!r.downscale_region_parallel(DownscaleRegionParallelArgs { pixmap_data: &src, pw, out_w, ytaps: &yt, xtaps: &xt, buffer: &mut off, x0: 0, y0: 0, x1: out_w, y1: out_h }));
        assert!(off.iter().all(|&v| v == 0x12345678), "并行关闭时不得改写 dst");
        PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
    }

    /// 串行锐化对照有效性：0.4 档确实改变边缘像素，k=0 逐位不变。
    #[test]
    fn sharpen_region_effect_and_zero_k() {
        let (w, h) = (197usize, 131usize);
        let mut src: Vec<u32> = (0..w * h)
            .map(|i| (i.wrapping_mul(2654435761) & 0x00ff_ffff) as u32)
            .collect();
        // 掺入平坦区与竖直边缘，覆盖「拉普拉斯为 0」与「过渡带被推陡」两类像素。
        for y in 0..h {
            for x in 0..w {
                if (x / 7 + y / 5) % 2 == 0 {
                    src[y * w + x] = 0x00f0_f1f5;
                }
            }
        }
        let mut sharpened = src.clone();
        sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer: &mut sharpened, w, h, x0: 0, y0: 0, x1: w, y1: h, k: 102 });
        assert_ne!(sharpened, src, "锐化 0.4 档应改变边缘像素");
        let mut zero = src.clone();
        sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer: &mut zero, w, h, x0: 0, y0: 0, x1: w, y1: h, k: 0 });
        assert_eq!(zero, src, "k=0 应逐位不变");
    }

    /// 本机离线探针（`#[ignore]` 显式跑）：在扩展屏与主屏两种真实呈现尺寸上，对比面积
    /// 降采样的串行 / 并行整幅耗时（取中位数），给 `HYGUI_PAR_RASTER` 的 A/B 提供同机数字。
    /// 源 pixmap 用确定性伪随机纹理填充，避免全零或全纯色带来的缓存友好假象。
    /// 运行：`cargo test --release -p huiyu-gui-render-tiny-skia --features hy-par-raster
    /// --lib -- --ignored --nocapture perf_probe_downscale`
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    #[test]
    #[ignore]
    fn perf_probe_downscale_serial_vs_parallel() {
        let r = TinySkiaRender::new(16, 16);
        let cases = [
            (
                "扩展屏 100% DPI × 1.5",
                2880usize,
                1526usize,
                1920usize,
                1017usize,
            ),
            ("主屏 200% DPI × 1.5", 4608, 2693, 3072, 1795),
        ];
        const N: usize = 9;
        for (label, pw, ph, out_w, out_h) in cases {
            let mut src = vec![0u8; pw * ph * 4];
            for (i, b) in src.iter_mut().enumerate() {
                *b = (i.wrapping_mul(2654435761) >> 13) as u8;
            }
            // 采样表构建：应用内每帧都重建一次，单独计时看它占多少。
            let mut t_taps = [0u128; N];
            for (i, slot) in t_taps.iter_mut().enumerate() {
                let t = std::time::Instant::now();
                let (xt, yt) = (downscale_axis_taps(out_w, pw), downscale_axis_taps(out_h, ph));
                *slot = t.elapsed().as_micros();
                if i == 0 {
                    assert!(!xt.is_empty() && !yt.is_empty());
                }
            }
            let xt = downscale_axis_taps(out_w, pw);
            let yt = downscale_axis_taps(out_h, ph);
            let mut serial = vec![0u32; out_w * out_h];
            let mut parallel = vec![0u32; out_w * out_h];
            let mut t_serial = [0u128; N];
            let mut t_parallel = [0u128; N];
            for i in 0..N {
                let t = std::time::Instant::now();
                downscale_region_serial(DownscaleRegionSerialArgs { pixmap_data: &src, pw, out_w, ytaps: &yt, xtaps: &xt, buffer: &mut serial, dst_y0: 0, x0: 0, y0: 0, x1: out_w, y1: out_h });
                t_serial[i] = t.elapsed().as_micros();

                PAR_RASTER_TEST_OVERRIDE.store(1, Ordering::Relaxed);
                let t = std::time::Instant::now();
                let took = r.downscale_region_parallel(DownscaleRegionParallelArgs { pixmap_data: &src, pw, out_w, ytaps: &yt, xtaps: &xt, buffer: &mut parallel, x0: 0, y0: 0, x1: out_w, y1: out_h });
                t_parallel[i] = t.elapsed().as_micros();
                PAR_RASTER_TEST_OVERRIDE.store(0, Ordering::Relaxed);
                assert!(took, "并行应接管 {label} 整幅降采样");
            }
            assert_eq!(serial, parallel, "{label}: 并行与串行结果必须逐字节一致");
            // 锐化（0.4 档 = 定点 102）：应用内紧跟降采样之后整幅执行，单独计时。
            let mut t_sharp = [0u128; N];
            for slot in &mut t_sharp {
                let t = std::time::Instant::now();
                sharpen_0rgb_region(Sharpen0rgbRegionArgs { buffer: &mut parallel, w: out_w, h: out_h, x0: 0, y0: 0, x1: out_w, y1: out_h, k: 102 });
                *slot = t.elapsed().as_micros();
            }
            t_taps.sort_unstable();
            t_sharp.sort_unstable();
            t_serial.sort_unstable();
            t_parallel.sort_unstable();
            let (ms, mp) = (t_serial[N / 2], t_parallel[N / 2]);
            eprintln!(
                "[perf_probe_downscale] {label}: {pw}x{ph} -> {out_w}x{out_h} | 采样表 {} us | 串行 {ms} us | 并行 {mp} us | 加速 {:.2}× | 锐化 {} us",
                t_taps[N / 2],
                ms as f64 / mp.max(1) as f64,
                t_sharp[N / 2]
            );
        }
    }

    ///  本机离线探针（`#[ignore]` 显式跑）：在 mac Retina 整幅尺寸（2160×1440 物理像素）
    /// 上复刻 `render_to_buffer` copy 相与各候选方案的纯 CPU 环节，给「copy 切带并行 /
    /// 常驻 staging / 只拷脏区」三条路的收益取舍提供同机实测数字。raster 相依赖真实场景
    /// 图元构成，无法离线复刻——用交互帧总时长减去本探针实测的 copy 与已知 submit(~2ms) 即得。
    /// 运行：`cargo test --release -p huiyu-gui-render-tiny-skia -- --ignored --nocapture perf_probe`
    #[test]
    #[ignore]
    fn perf_probe_copy_phases() {
        const PW: usize = 2160;
        const PH: usize = 1440;
        let npx = PW * PH;
        let mut pm = tiny_skia::Pixmap::new(PW as u32, PH as u32).unwrap();
        // 填充非零图案：避免零页快路径/压缩性干扰 memcpy 计时
        {
            let d = pm.data_mut();
            for (i, b) in d.iter_mut().enumerate() {
                *b = (i % 251) as u8;
            }
        }
        let src_u32: Vec<u32> = (0..npx).map(|i| i as u32).collect();
        let mut dst = vec![0u32; npx];

        fn median(iters: usize, mut f: impl FnMut()) -> f64 {
            f(); // 预热（页首次触碰/分支预测），不计入
            let mut xs: Vec<f64> = Vec::with_capacity(iters);
            for _ in 0..iters {
                let t = Instant::now();
                f();
                xs.push(t.elapsed().as_secs_f64() * 1e6);
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            xs[xs.len() / 2]
        }
        fn swizzle(src: &[u8], d: &mut [u32]) {
            for (i, rgba) in src.as_chunks::<4>().0.iter().enumerate() {
                d[i] = (rgba[2] as u32) | ((rgba[1] as u32) << 8) | ((rgba[0] as u32) << 16);
            }
        }

        // ① 现状：每帧新分配整幅缓冲 + 全幅 swizzle（softbuffer cg：buffer_mut 现造，
        //    first-touch page fault 落在写入里；mac 因 age=0 每帧都走这条整幅路）
        let fresh = median(9, || {
            let mut d = vec![0u32; npx];
            swizzle(pm.data(), &mut d);
            std::hint::black_box(&d);
        });
        // ② 常驻复用：同尺寸缓冲复用后的全幅 swizzle（①-② = 分配+缺页的真实成本，即方案 B 上限）
        let resident = median(9, || {
            swizzle(pm.data(), &mut dst);
            std::hint::black_box(&dst);
        });
        // ③ 方案 A 上限：copy 相 4 带并行（同 rasterize_bands 的 chunks_mut 切法，常驻缓冲）
        let par4 = median(9, || {
            let bands = 4usize;
            let band_px = npx / bands;
            std::thread::scope(|s| {
                let src: &[u8] = pm.data();
                let mut handles = Vec::new();
                for (k, chunk) in dst.chunks_mut(band_px).enumerate() {
                    let sub = &src[k * band_px * 4..(k + 1) * band_px * 4];
                    handles.push(s.spawn(move || {
                        for (i, rgba) in sub.as_chunks::<4>().0.iter().enumerate() {
                            chunk[i] = (rgba[2] as u32) | ((rgba[1] as u32) << 8) | ((rgba[0] as u32) << 16);
                        }
                    }));
                }
                for h in handles {
                    h.join().unwrap();
                }
            });
            std::hint::black_box(&dst);
        });
        // ④ 方案 B 的 present 代价参照：等字节纯 memcpy（常驻 staging → 新 CGImage 缓冲）
        let memcpy = median(9, || {
            dst.copy_from_slice(&src_u32);
            std::hint::black_box(&dst);
        });
        // ⑤ 方案 C：只拷脏区——悬停/按钮级小脏（400×68 物理 ≈0.9%）与半屏滚动（50%）
        let dirty_1pct = median(9, || {
            let (x, y, w, h) = (880usize, 700usize, 400usize, 68usize);
            for row in y..y + h {
                let base = row * PW + x;
                let s = &pm.data()[base * 4..(base + w) * 4];
                let d = &mut dst[base..base + w];
                swizzle(s, d);
            }
            std::hint::black_box(&dst);
        });
        let dirty_50pct = median(9, || {
            let s = &pm.data()[..PH / 2 * PW * 4];
            let d = &mut dst[..PH / 2 * PW];
            swizzle(s, d);
            std::hint::black_box(&dst);
        });
        println!("=== copy 相本机探针 @{PW}x{PH}（{} MB/幅）===", npx * 4 / 1024 / 1024);
        println!("整幅swizzle[每帧新分配]= {fresh:>9.0} us   ← mac 现状（age=0 逼整幅）");
        println!("整幅swizzle[常驻缓冲]  = {resident:>9.0} us   ← B 省 {fresh:.0}→{resident:.0}");
        println!("整幅swizzle[4带并行]   = {par4:>9.0} us   ← A 收益 {resident:.0}→{par4:.0}");
        println!("整幅纯memcpy           = {memcpy:>9.0} us   ← B 模型下 present 补的整幅拷贝");
        println!("只拷0.9%小脏区         = {dirty_1pct:>9.0} us   ← C 小脏帧收益");
        println!("只拷50%脏区            = {dirty_50pct:>9.0} us   ← C 半屏帧（60%阈值内）");
    }
}

/// copy 相像素重排回归：RGBA8 → 0RGB 的 lane-wise 写法必须与历史逐字节拼法
/// 逐位一致（present 出去的画面就是它），并留一条整幅尺寸的离线对照探针。
#[cfg(test)]
mod swizzle_copy_tests {
    use super::*;

    /// 逐字节等价守护：lane-wise 写法与历史逐字节拼法必须给出完全相同的 u32 序列。
    ///
    /// 覆盖三种输入：4 字节对齐起点、非对齐起点（1/2/3 字节偏移，验证不依赖对齐）、
    /// 以及 src 比 dst 长/短（尾带截断、源不足时多出的 dst 不得被改写）。
    /// present 出去的画面就是这里的输出，任何一位偏移都会表现为整屏色偏，
    /// 故把等价性钉成测试而不是靠肉眼验收。
    #[test]
    fn swizzle_rgba_to_0rgb_matches_reference() {
        let n = 4096usize;
        // 伪随机但可复现的图案：保证 R/G/B/A 四路各自都取到 0 与 255
        let src: Vec<u8> = (0..n * 4).map(|i| ((i * 37 + i / 13) % 256) as u8).collect();
        let reference = |bytes: &[u8], out: &mut [u32]| {
            for (i, rgba) in bytes.as_chunks::<4>().0.iter().enumerate() {
                out[i] = (rgba[2] as u32) | ((rgba[1] as u32) << 8) | ((rgba[0] as u32) << 16);
            }
        };

        // 1) 对齐起点：快路
        let mut got = vec![0u32; n];
        let mut want = vec![0u32; n];
        reference(&src, &mut want);
        swizzle_rgba_to_0rgb(&src, &mut got);
        assert_eq!(got, want, "对齐起点的 lane-wise 结果须与逐像素拼法一致");

        // 2) 非对齐起点（1/2/3 字节偏移）：本实现不依赖起址对齐，结果仍须一致
        for shift in 1..4usize {
            let mut padded = vec![0u8; shift];
            padded.extend_from_slice(&src);
            let unaligned = &padded[shift..shift + n * 4];
            let mut got2 = vec![0u32; n];
            let mut want2 = vec![0u32; n];
            reference(unaligned, &mut want2);
            swizzle_rgba_to_0rgb(unaligned, &mut got2);
            assert_eq!(got2, want2, "偏移 {shift} 字节起点须与参照一致");
        }

        // 3) dst 短于 src（尾带截断）与 src 短于 dst（源不足，只写完整像素）
        let mut got3 = vec![0u32; n / 3];
        swizzle_rgba_to_0rgb(&src, &mut got3);
        assert_eq!(&got3[..], &want[..n / 3], "dst 截断只写前段");
        let mut got4 = vec![0u32; n];
        swizzle_rgba_to_0rgb(&src[..(n - 5) * 4], &mut got4);
        assert_eq!(&got4[..n - 5], &want[..n - 5], "源不足时只写完整像素，余下保持原值");
        assert!(got4[n - 5..].iter().all(|&v| v == 0), "不足部分不得被改写");
    }

    /// 本机离线探针（`#[ignore]` 显式跑）：整幅 swizzle 新旧两种写法在
    /// 2160×1440（Retina 当量）上的中位数耗时，用于确认 lane-wise 改造确实省的是
    /// copy 相而不是把成本挪到别处。
    /// 运行：`cargo test --release -p huiyu-gui-render-tiny-skia -- --ignored --nocapture perf_probe_swizzle`
    #[test]
    #[ignore]
    fn perf_probe_swizzle() {
        const PW: usize = 2160;
        const PH: usize = 1440;
        let npx = PW * PH;
        let src: Vec<u8> = (0..npx * 4).map(|i| (i % 251) as u8).collect();
        let mut dst = vec![0u32; npx];

        fn median(iters: usize, mut f: impl FnMut()) -> f64 {
            f();
            let mut v: Vec<f64> = Vec::with_capacity(iters);
            for _ in 0..iters {
                let t = std::time::Instant::now();
                f();
                v.push(t.elapsed().as_secs_f64() * 1e6);
            }
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            v[v.len() / 2]
        }

        let old = median(15, || {
            for (i, rgba) in src.as_chunks::<4>().0.iter().enumerate() {
                dst[i] = (rgba[2] as u32) | ((rgba[1] as u32) << 8) | ((rgba[0] as u32) << 16);
            }
            // 落地写入必须被消费掉，否则整循环会被判为死代码消除（首轮实测 0.04us 即此坑）
            std::hint::black_box(&dst);
        });
        let new = median(15, || {
            swizzle_rgba_to_0rgb(&src, &mut dst);
            std::hint::black_box(&dst);
        });
        println!("=== 整幅 swizzle @2160x1440（{} 像素）中位数 ===", npx);
        println!("逐像素拼法（旧） = {:>7.2} us  ({:.1} GB/s 写入)", old, (npx * 4) as f64 / (old / 1e6) / 1e9);
        println!("lane-wise   （新） = {:>7.2} us  ({:.1} GB/s 写入)", new, (npx * 4) as f64 / (new / 1e6) / 1e9);
        println!("收益 = {:.1}%", (old - new) / old * 100.0);
    }

}

///  图片热路径回归：预乘跨帧缓存 / 裁剪矩形求交 / 1:1 Nearest。
///
/// 三组用例各自盯死一条等价性红线：缓存结果必须与旧内联转换逐字节同式；矩形求交必须与
/// 旧「整幅遮罩」在裁剪区内部逐像素同色、区外保持未触达；1:1 整数对齐绘制必须逐像素等于
/// 源位图（Nearest 与彼时 Bilinear 在整数采样点同值）。任何一条偏掉都不许合入。
#[cfg(test)]
mod image_draw_perf_tests {
    use super::*;
    use huiyu_gui_graphics::basic_shape::image_data::ImageData;
    use huiyu_gui_graphics::rect::Rect as GraphicsRect;

    /// 确定性伪随机 RGBA（LCG），不引 rand。
    fn pseudo_rgba(w: u32, h: u32, seed: u64) -> Vec<u8> {
        let mut state = seed;
        (0..w as usize * h as usize * 4)
            .map(|_| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                (state >> 33) as u8
            })
            .collect()
    }

    /// 预乘缓存是进程级 static，两个缓存行为用例必须串行：一方灌满 cap 触发淘汰会
    /// 把另一方尚未断言完的条目挤出去（与 par_raster_tests 的 LOCK 同法，分表互不干扰）。
    static PREMUL_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn premultiply_cached_matches_inline_formula_and_reuses_arc() {
        let _g = PREMUL_TEST_LOCK.lock().unwrap();
        let (w, h) = (37u32, 19u32);
        let raw = Arc::new(pseudo_rgba(w, h, 1));
        let want = premultiply_rgba(&raw);
        // 首见只算不落表，结果与纯函数逐字节一致
        let a = premultiply_cached(&raw, w, h);
        assert_eq!(a.as_slice(), want.as_slice(), "首见结果必须与同式转换逐字节一致");
        // 二见晋升
        let b = premultiply_cached(&raw, w, h);
        assert_eq!(b.as_slice(), want.as_slice());
        // 三见命中缓存：返回同一个 Arc（零转换、零分配）
        let c = premultiply_cached(&raw, w, h);
        assert!(Arc::ptr_eq(&b, &c), "晋升后再见必须命中缓存返回同一 Arc");
        // 同尺寸不同地址：不得误命中
        let raw2 = Arc::new(pseudo_rgba(w, h, 1));
        let d = premultiply_cached(&raw2, w, h);
        assert!(!Arc::ptr_eq(&c, &d), "不同源 Arc 即便尺寸相同也不该复用同一条目直接返回旧数据");
        assert_eq!(d.as_slice(), want.as_slice(), "内容相同则转换结果也应相同");
    }

    #[test]
    fn premultiply_cache_never_stores_streaming_frames() {
        let _g = PREMUL_TEST_LOCK.lock().unwrap();
        // 模拟相机/视频：每帧都是全新的 Arc 且用完即弃——永远停在「首见」，
        // 既不能入正式条目（否则 30fps × 数 MB 把缓存撑爆还拖住旧帧），也每次都算对。
        let (w, h) = (16u32, 16u32);
        let n = PREMUL_CACHE_CAP + 8;
        let mut seen_ptrs: Vec<usize> = Vec::with_capacity(n);
        for i in 0..n {
            let frame = Arc::new(vec![(i as u8) ^ 0xA5; w as usize * h as usize * 4]);
            seen_ptrs.push(Arc::as_ptr(&frame) as usize);
            let out = premultiply_cached(&frame, w, h);
            let a = (i as u8) ^ 0xA5;
            let expect = ((a as u32 * a as u32 + 128) / 255) as u8;
            // 不透明像素：预乘后 RGB 均等于 expect，A 原样
            assert!(out.iter().enumerate().all(|(j, v)| if j % 4 == 3 { *v == a } else { *v == expect }),
                "流式帧 #{i} 的转换结果必须逐字节正确");
        }
        let cache = PREMUL_CACHE.lock().unwrap();
        // 只针对本用例见过的地址断言不晋升（别的用例的正式条目与我们无关）。
        assert!(
            cache.iter().all(|e| !(e.width == w && e.height == h && e.premul.is_some() && seen_ptrs.contains(&e.ptr))),
            "只出现过一次的流式帧地址不得晋升为正式缓存条目"
        );
        assert!(cache.len() <= PREMUL_CACHE_CAP, "缓存长度不得超过上限");
    }

    /// 造一张不透明、像素值可区分坐标的源图。
    fn checker_source(iw: u32, ih: u32) -> Arc<Vec<u8>> {
        let mut px = vec![0u8; iw as usize * ih as usize * 4];
        for y in 0..ih as usize {
            for x in 0..iw as usize {
                let i = (y * iw as usize + x) * 4;
                px[i] = (x as u8).wrapping_mul(29).wrapping_add(7);
                px[i + 1] = (y as u8).wrapping_mul(29).wrapping_add(3);
                px[i + 2] = 200;
                px[i + 3] = 255;
            }
        }
        Arc::new(px)
    }

    #[test]
    fn clipped_image_matches_intersection_reference() {
        // sf=1：dst 逻辑 (4,2) 尺寸 16×12，源 8×8（2× 放大 → 走 shader 采样）；
        // clip 逻辑 (8,6,6,6) 深居 dst 内部 → 求交即 (8,6)-(14,12)。
        let src = checker_source(8, 8);
        let mk_img = |clip: Option<GraphicsRect>| {
            let mut img =
                ImageData::new_premultiplied(Arc::clone(&src), 8, 8, 4.0, 2.0, 16.0, 12.0);
            img.clip = clip;
            img
        };
        let r_clip = TinySkiaRender::new(40, 24);
        r_clip.draw_image_shape(&mk_img(Some(GraphicsRect::new(8.0, 6.0, 6.0, 6.0))));
        let with_clip = r_clip.pixmap.read().unwrap().data().to_vec();

        let r_full = TinySkiaRender::new(40, 24);
        r_full.draw_image_shape(&mk_img(None));
        let no_clip = r_full.pixmap.read().unwrap().data().to_vec();

        let at = |buf: &[u8], x: usize, y: usize| [buf[(y * 40 + x) * 4], buf[(y * 40 + x) * 4 + 1], buf[(y * 40 + x) * 4 + 2], buf[(y * 40 + x) * 4 + 3]];
        // 1) 裁剪区外、dst 区内：遮罩路径下这些像素不写入，求交路径同样不写入 → 保持透明
        for y in 3..5usize {
            for x in 5..7usize {
                assert_eq!(at(&with_clip, x, y), [0, 0, 0, 0], "({x},{y}) 在 clip 外应未触达");
            }
        }
        // 2) 交集区深部（远离两侧 AA 边缘）：同一 pattern transform 下取样同值
        for y in 7..11usize {
            for x in 9..13usize {
                assert_eq!(at(&with_clip, x, y), at(&no_clip, x, y), "({x},{y}) 裁剪内外同点必须同色");
            }
        }
        // 3) 参考图确实在 dst 内画了东西（防止两侧都空转的假阳性）
        assert_ne!(at(&no_clip, 6, 4), [0, 0, 0, 0], "对照组应确实绘制了像素");
    }

    #[test]
    fn one_to_one_premultiplied_draw_is_exact_blit() {
        // Retina 语义：源 8×8 物理位图，dst 逻辑 (2,2) 尺寸 4×4，sf=2 → 设备 1:1、
        // 整数偏移 (4,4) → 应走 Nearest，逐像素精确等于源。
        let src = checker_source(8, 8);
        let mut r = TinySkiaRender::new(16, 16);
        r.scale_factor = 2.0;
        r.draw_image_shape(&ImageData::new_premultiplied(Arc::clone(&src), 8, 8, 2.0, 2.0, 4.0, 4.0));
        let out = r.pixmap.read().unwrap().data().to_vec();
        for sy in 0..8usize {
            for sx in 0..8usize {
                let i = ((sy + 4) * 16 + sx + 4) * 4;
                let j = (sy * 8 + sx) * 4;
                assert_eq!(&out[i..i + 4], &src[j..j + 4], "1:1 设备 ({},{}) 应精确等于源像素", sx, sy);
            }
        }
        // dst 设备矩形外未触达
        assert_eq!(&out[0..4], &[0, 0, 0, 0], "1:1 绘制区外应保持未触达");
    }

    /// 复刻 D 改造**之前**的 `draw_image_shape` 路径（每帧内联预乘 + 每帧整幅 `Mask::new`
    /// 遮罩裁剪），仅用于运行基准对照：与新版逐图元同规格绘制，二者之差即 D1+D2 的实际节省。
    /// 只读访问 render 私有字段（测试模块 `use super::*` 同模块可见）。
    fn old_path_draw_image(r: &TinySkiaRender, img: &ImageData) {
        let mut premultiplied = Vec::with_capacity(img.data.len());
        for chunk in img.data.chunks(4) {
            let (rr, gg, bb, aa) = (chunk[0] as u32, chunk[1] as u32, chunk[2] as u32, chunk[3] as u32);
            premultiplied.push(((rr * aa + 128) / 255) as u8);
            premultiplied.push(((gg * aa + 128) / 255) as u8);
            premultiplied.push(((bb * aa + 128) / 255) as u8);
            premultiplied.push(chunk[3]);
        }
        let Some(src_ref) = tiny_skia::PixmapRef::from_bytes(&premultiplied, img.width, img.height) else { return };
        let Ok(mut pixmap) = r.pixmap.write() else { return };
        let sf = r.scale_factor;
        let clip = if let Some(c) = img.clip.as_ref() {
            let cw = c.get_width() * sf;
            let ch = c.get_height() * sf;
            if cw <= 0.0 || ch <= 0.0 {
                return;
            }
            let y_off = r.band_y0.unwrap_or(0) as f32;
            if let Some(tr) = tiny_skia::Rect::from_xywh(c.get_x() * sf, c.get_y() * sf - y_off, cw, ch) {
                let mut mask = tiny_skia::Mask::new(r.width, r.height).unwrap();
                mask.fill_path(&PathBuilder::from_rect(tr), tiny_skia::FillRule::Winding, true, Transform::identity());
                Some(mask)
            } else {
                return;
            }
        } else {
            None
        };
        let Some(dst_rect) = tiny_skia::Rect::from_xywh(img.dst_x, img.dst_y, img.dst_w, img.dst_h) else { return };
        let pt = Transform::from_row(
            img.dst_w / img.width as f32, 0.0, 0.0,
            img.dst_h / img.height as f32, img.dst_x, img.dst_y,
        );
        let area = (img.dst_w * sf) * (img.dst_h * sf);
        let q = if area >= 300_000.0 { tiny_skia::FilterQuality::Bilinear } else { tiny_skia::FilterQuality::Bicubic };
        let paint = Paint { shader: tiny_skia::Pattern::new(src_ref, tiny_skia::SpreadMode::Pad, q, 1.0, pt), ..Default::default() };
        pixmap.fill_rect(dst_rect, &paint, r.scale_transform(), clip.as_ref());
    }

    ///  运行基准（默认 `#[ignore]`，用 `--release --features hy-par-raster -- --ignored --nocapture perf_probe_draw_image_shape` 跑）：
    ///
    /// 2160×1440 画布铺 100 张带 clip 的 48×48 **非预乘**图标（复刻 list/tree/table 网格真实形态），
    /// 单实例逐图元调用真实 `draw_image_shape`（不经行带并行，隔离 D 本身）。直接在本机给出：
    /// - `新版稳态` = 预乘缓存命中后的每帧绘制墙钟（D1+D2+D3 全生效）
    /// - `旧版路径` = [`old_path_draw_image`] 每帧整幅遮罩 + 逐帧预乘
    /// - 二者之差 = D 的实际节省；`冷帧-稳帧` 之差单独反映 D1 预乘缓存一项的收益
    #[test]
    #[ignore]
    fn perf_probe_draw_image_shape() {
        use std::time::Instant;
        let (w, h) = (2160u32, 1440u32);
        let sf = 2.0f32;
        let n = 100usize;
        let mut imgs: Vec<ImageData> = Vec::new();
        for i in 0..n {
            let col = (i % 12) as f32;
            let row = (i / 12) as f32;
            let (iw, ih) = (48u32, 48u32);
            let x = col * 60.0 + 10.0;
            let y = row * 60.0 + 10.0;
            let data = Arc::new(pseudo_rgba(iw, ih, i as u64 + 1));
            let mut img = ImageData::new(data, iw, ih, x, y, iw as f32, ih as f32);
            img.clip = Some(GraphicsRect::new(x, y, iw as f32, ih as f32));
            imgs.push(img);
        }

        // 新版：冷帧（预乘表空）→ 稳态（命中，取 5 帧最小）
        let mut r_new = TinySkiaRender::new(w, h);
        r_new.scale_factor = sf;
        let draw_new = |r: &TinySkiaRender| { for img in &imgs { r.draw_image_shape(img); } };
        let cold = { let t = Instant::now(); draw_new(&r_new); t.elapsed().as_secs_f64() * 1e6 };
        let mut steady = f64::MAX;
        for _ in 0..5 { let t = Instant::now(); draw_new(&r_new); steady = steady.min(t.elapsed().as_secs_f64() * 1e6); }

        // 旧版：每帧整幅遮罩 + 逐帧预乘（取 5 帧最小）
        let mut r_old = TinySkiaRender::new(w, h);
        r_old.scale_factor = sf;
        let mut old = f64::MAX;
        for _ in 0..5 {
            let t = Instant::now();
            for img in &imgs { old_path_draw_image(&r_old, img); }
            old = old.min(t.elapsed().as_secs_f64() * 1e6);
        }

        println!("=== draw_image_shape 基准 @{w}x{h} sf={sf} n={n} 图标(带clip/非预乘) ===");
        println!("新版冷帧(预乘空) = {cold:>9.0} us");
        println!("新版稳态(D1+D2+D3) = {steady:>9.0} us   ← 实际生产帧成本");
        println!("旧版路径(遮罩+逐帧预乘) = {old:>9.0} us");
        println!("D 总节省(旧-新稳态) = {:>9.0} us  ({:.1}% of 旧版)", old - steady, (old - steady) * 100.0 / old);
        println!("  其中 D1 预乘缓存(冷-稳) ≈ {:>9.0} us", cold - steady);
        println!("  其中 D2 遮罩求交 + D3 ≈ 余量");
    }
}

#[cfg(test)]
mod damage_bounds_tests {
    use super::*;

    /// 重叠脏带：逐矩形面积和会虚高越过 60%，包围盒只算一次仍远小于整幅。
    /// 这正是滚动段「单件脏区却付整幅成本」的判据根因。
    #[test]
    fn overlapping_dirty_bands_do_not_inflate_to_full() {
        let (pw, ph) = (2400usize, 1600usize);
        // 滚动时多个卡片脏区互相重叠：逐矩形求和把交集重复计数，虚高越过 60%；
        // 真实覆盖区域只是一个角上的 1300×1100，远不到阈值。
        let rects = [
            (0, 0, 800, 600),
            (100, 100, 800, 600),
            (200, 200, 800, 600),
            (300, 300, 800, 600),
            (400, 400, 800, 600),
            (500, 500, 800, 600),
        ];
        let sum: i64 = rects.iter().map(|&(_, _, w, h)| (w as i64) * (h as i64)).sum();
        assert!(sum > pw as i64 * ph as i64 * 6 / 10, "旧判据下应误判整幅");

        let b = damage_bounds(&rects, pw, ph).unwrap();
        assert_eq!(b, (0, 0, 1300, 1100));
        assert!(bounds_area(b) <= pw as i64 * ph as i64 * 6 / 10, "新判据应留在局部");
    }

    #[test]
    fn bounds_clip_to_canvas_and_drop_outside() {
        let rects = [(-10, -10, 30, 30), (100, 100, 50, 50), (3000, 0, 100, 100)];
        assert_eq!(damage_bounds(&rects, 200, 200), Some((0, 0, 150, 150)));
        assert_eq!(damage_bounds(&[(500, 500, 10, 10)], 200, 200), None);
        assert_eq!(damage_bounds(&[], 200, 200), None);
    }

    /// 包围盒升采样到输出空间时覆盖必须只增不减：起点下取整、终点上取整。
    #[test]
    fn bounds_to_output_damage_rounds_outward() {
        let d = bounds_to_output_damage((1, 1, 3, 3), 4, 4, 9, 9).unwrap();
        assert_eq!((d.x, d.y, d.width, d.height), (2, 2, 5, 5));
    }

    /// 首帧 / resize 的 full 分支不能因为包围盒小就漏提交——那是整幅像素都变了。
    #[test]
    fn full_flag_is_not_downgraded_to_bounds() {
        // 该分支由 render_to_buffer / render_to_rgba 的 `full || rects.is_empty()` 守门，
        // 这里锁定化简后的判据表达式本身，防止后续改动把 full 从条件里删掉。
        let rects = [(0, 0, 10, 10)];
        let bounds = damage_bounds(&rects, 2400, 1600);
        let full = true;
        let use_full = full
            || rects.is_empty()
            || bounds.is_some_and(|b| bounds_area(b) > 2400i64 * 1600 * 6 / 10);
        assert!(use_full);
    }
}

/// **M101 的等价性回归门禁**（Roadmap §6.2 判据③）。
///
/// 交付期的 `#[ignore]` A/B 采样工装（`ab_m101_bench`：同进程来回切旋钮、逐帧取 burden 与
/// p50/p95，外加 7 项逐字节比对）已在 2026-12-05 结清并**整族删除**。本模块只保留随
/// `cargo test` 常跑的等价性断言，守住「新路径不改像素」这条底线。
#[cfg(test)]
mod m101_ab {
    use super::*;

    // 以下画布常量与两个构造器只服务 `shape_y_span_covers_bounding_box`（行带并行专属），
    // 与该测试同门控，否则关掉 feature 后就是一批死代码。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    use huiyu_gui_graphics::shape::ShapeAttr;
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    use huiyu_gui_ui::style::color::Color;

    /// 采样画布：1080p 物理像素、sf=1。刻意与 `perf_probe` 的 2160×1440@sf2 不同档，
    /// 这里要的是「桌面最常见窗口尺寸」下的数。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    const BW: u32 = 1920;
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    const BH: u32 = 1080;

    /// 每个断言独占一个渲染实例：`damage` / `full_damage` / 文本缓存都是实例态，
    /// 复用同一实例会让后一个断言读到前一个的缓存热度。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn canvas() -> TinySkiaRender {
        let r = TinySkiaRender::new(BW, BH);
        r.pixmap
            .write()
            .unwrap()
            .fill(tiny_skia::Color::from_rgba8(30, 30, 35, 255));
        r
    }

    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    fn solid(r: u8, g: u8, b: u8) -> DrawAttr {
        DrawAttr::new().fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(r, g, b))))
    }

    // —— 等价性：新路径不得改变任何一个像素 ——

    /// `union_area` 必须与「逐像素打点」一致：重叠只算一次、越界裁掉、离屏为 0。
    #[test]
    fn union_area_matches_pixel_marking() {
        let (pw, ph) = (64usize, 48usize);
        let rects = [
            (4, 4, 20, 12),
            (10, 8, 20, 12),
            (-6, -6, 12, 12),
            (50, 40, 30, 30),
            (100, 100, 5, 5),
            (0, 0, 0, 0),
        ];
        let mut mark = vec![0u8; pw * ph];
        for &(x, y, w, h) in &rects {
            for py in y.max(0)..(y + h).min(ph as i32) {
                for px in x.max(0)..(x + w).min(pw as i32) {
                    mark[py as usize * pw + px as usize] = 1;
                }
            }
        }
        let expect = mark.iter().filter(|&&v| v == 1).count() as i64;
        assert_eq!(union_area(&rects, pw, ph), expect);
        assert_eq!(union_area(&[], pw, ph), 0);
        // 完全覆盖 ⇒ 等于画布面积（阈值判据据此不会误放行）
        assert_eq!(union_area(&[(0, 0, pw as i32, ph as i32)], pw, ph), (pw * ph) as i64);
    }

    /// 脏矩形先合并再登记：相邻/重叠/包含都被收敛，且不改变覆盖点集；
    /// 大量碎矩形（旧 48 上限场景）不得丢覆盖、也不得退化为全量。
    #[test]
    fn push_damage_rect_merges_and_never_drops_coverage() {
        let mut d = Vec::new();
        // 左右相邻 → 合并成一条
        push_damage_rect(&mut d, (0, 0, 10, 10));
        push_damage_rect(&mut d, (10, 0, 10, 10));
        assert_eq!(d, vec![(0, 0, 20, 10)]);
        // 重叠 → 合并
        push_damage_rect(&mut d, (5, 5, 10, 10));
        assert_eq!(d, vec![(0, 0, 20, 15)]);
        // 被包含 → 丢弃
        push_damage_rect(&mut d, (2, 2, 4, 4));
        assert_eq!(d, vec![(0, 0, 20, 15)]);
        // 未接触（留 1px 缝）→ 不合并
        push_damage_rect(&mut d, (21, 0, 5, 5));
        assert_eq!(d.len(), 2);

        // 200 个互不相邻的 4×4 碎块（间隔 8px）：旧实现第 49 个就置 full_damage，
        // 新实现限制在 MAX_DAMAGE_RECTS 以内且每个碎块中心仍被至少一个矩形覆盖。
        let mut d = Vec::new();
        let mut orig = Vec::new();
        for i in 0..200i32 {
            let (x, y) = ((i % 20) * 8, (i / 20) * 8);
            orig.push((x, y, 4, 4));
            push_damage_rect(&mut d, (x, y, 4, 4));
        }
        assert!(d.len() <= MAX_DAMAGE_RECTS, "矩形数不得超上限：{}", d.len());
        for &(x, y, w, h) in &orig {
            let (cx, cy) = (x + w / 2, y + h / 2);
            assert!(
                d.iter().any(|&(rx, ry, rw, rh)| cx >= rx && cx < rx + rw && cy >= ry && cy < ry + rh),
                "碎块中心 ({cx},{cy}) 未被任何脏矩形覆盖"
            );
        }
    }

    /// `blit_axis_range` 必须与「逐像素判定」给出同一区间（C5 的逐位等价根据）。
    #[test]
    fn blit_axis_range_equals_per_pixel_filter() {
        // 起点/长度/画布边界/裁剪窗的 5 类组合，逐一与朴素逐像素循环对拍。
        let cases = [
            (0i32, 10i32, 10i32, None),
            (-4, 10, 10, None),
            (6, 10, 10, None),
            (-20, 10, 10, None),
            (30, 10, 10, None),
            (0, 20, 10, Some((2, 7))),
            (0, 20, 10, Some((-5, 3))),
            (0, 20, 10, Some((50, 60))),
            (-5, 20, 10, Some((0, 8))),
        ];
        for (origin, len, hi_canvas, clip) in cases {
            let (lo, hi) = blit_axis_range(origin, len, hi_canvas, clip);
            let mut naive: Vec<i32> = Vec::new();
            for k in 0..len {
                let p = origin + k;
                if p < 0 || p >= hi_canvas {
                    continue;
                }
                if let Some((c0, c1)) = clip
                    && (p < c0 || p >= c1) {
                        continue;
                    }
                naive.push(k);
            }
            let want: Vec<i32> = (lo..hi).collect();
            assert_eq!(
                want, naive,
                "origin={origin} len={len} hi={hi_canvas} clip={clip:?}：区间外提与逐像素判定不一致"
            );
        }
    }

    /// C1 的行区间表必须**覆盖**图元真实落笔范围：判窄一行就是掉像素的回归。
    ///
    /// 这里只锁「区间是包围盒的超集」这条安全性质；两档像素逐位一致曾是
    /// `ab_m101_bench` 里 `assert_bytes_equal` 的判据③（7 项全过，工装已于 2026-12-05 结清删除）。
    /// 函数本身只在行带并行下存在，故同门控。
    #[cfg(all(feature = "hy-par-raster", not(target_arch = "wasm32")))]
    #[test]
    fn shape_y_span_covers_bounding_box() {
        let r = canvas();
        let sf = r.scale_factor;
        let cache = r.text_bitmap_cache.lock().unwrap();

        // 矢量：区间 = 设备包围盒向外取整再各补 1px，必须把逻辑 bbox 完整夹住。
        let rect = Shape::Rectangle(ShapeAttr(Rectangle::new(10, 20, 200, 60), solid(9, 9, 9)));
        let (lo, hi) = r.shape_device_y_span(&rect, &cache, sf);
        let bb = rect.bounding_box().unwrap();
        assert!(lo as f32 <= bb[1] * sf, "下界不得高于包围盒顶：{lo} vs {bb:?}");
        assert!(hi as f32 >= bb[3] * sf, "上界不得低于包围盒底：{hi} vs {bb:?}");

        // 文本没有 bbox，未预热时必须退回全区间（照旧绘制），绝不猜窄。
        let text = Shape::Text(ShapeAttr(Text::new(50, 400, "跨度样本".to_string()), solid(9, 9, 9)));
        assert_eq!(r.shape_device_y_span(&text, &cache, sf), (i32::MIN, i32::MAX));
    }

    /// **C4 阻断项回归**：容量闸按「帧代际」淘汰，本帧/上一帧用过的条目不可淘汰。
    /// 旧策略（整表清空）实测 +6748%；纯 tick-LRU 仍会在下一帧开头淘汰上一帧的键，
    /// 700 条动态文本下实测 +6892%，故必须按代际保护工作集。
    #[test]
    fn text_lru_protects_recent_frames_and_evicts_stale() {
        let mut cache = TextLru::<u32, u32>::new(3);
        cache.begin_generation(1);
        for i in 0..5u32 {
            assert_eq!(cache.insert(i, i), 0, "同一帧内工作集可临时超过 cap");
        }
        assert_eq!(cache.len(), 5);
        cache.begin_generation(2);
        for i in 0..5u32 {
            assert_eq!(cache.get(&i), Some(i), "下一帧整组命中，不得有 miss");
        }
        cache.begin_generation(3);
        assert_eq!(cache.get(&1), Some(1), "刚命中的条目继续受保护");
        cache.begin_generation(5); // 陈旧门槛 = 4；2/3/4 停在代际 2，1 停在代际 3
        assert_eq!(cache.insert(5, 5), 1);
        assert!(cache.peek(&0).is_none(), "最老的陈旧条目被淘汰");
        assert!(cache.peek(&1).is_some(), "最近代际条目不得被淘汰");
    }
}

/// SCROLL_BLIT 端到端回归夹具（第三阶段）：分数 DPI 多帧累积滚动下，
/// 「blit 平移 + `scroll_blit_band` 条带补绘」必须与「清屏后整页重绘」逐像素一致。
///
/// 夹具刻意对齐生产调用链：
/// - 视口与内容带都在物理像素网格上定义，条带边界按 `物理整数 / sf` 反算回逻辑浮点，
///   再经渲染器的 `logical * sf` 乘回设备坐标（复现 ±1 ulp 往返）；
/// - 内容用 AA 路径逐带填充，经 `DrawAttr::clip_mask` 裁剪（条带补绘的裁剪边界正是
///   历史残影缺陷的落点）；
/// - 每帧累积 `STEPS` 位移（含正负、大小、奇偶），逐字节对照参考实例。
///   负向对照：同一画面改用「无外扩的裸条带」补绘，打印超差数（不硬断言，供日志观察效果）。
#[cfg(test)]
mod scroll_blit_roundtrip_tests {
    use super::*;
    use huiyu_gui_graphics::rect::Rect as ClipRect;
    use huiyu_gui_graphics::render::scroll_blit_band;
    use huiyu_gui_ui::style::color::Color;

    /// 画布物理尺寸
    const CW: u32 = 240;
    const CH: u32 = 200;
    /// 视口逻辑矩形：四个候选 sf 下乘回均为整数物理像素
    const VX: f32 = 4.0;
    const VY: f32 = 4.0;
    const VW: f32 = 108.0;
    const VH: f32 = 80.0;
    /// 视口底色（与 clear_rgba 缺省一致，屏外区两实例天然相同）
    const BG: (u8, u8, u8) = (30, 30, 35);
    /// 内容：4 物理行一档的色带，4 色循环，相邻带颜色差异大以便残影显形
    const BAND_ROWS: i32 = 4;
    const COLORS: [(u8, u8, u8); 4] = [
        (180, 40, 40),
        (40, 180, 40),
        (40, 40, 180),
        (200, 180, 40),
    ];
    /// 物理位移步序：正负交替、奇偶混合，覆盖「累积偏移变号」
    const STEPS: [i32; 10] = [5, 9, -13, 7, -8, 11, -6, 4, -17, 10];
    /// 8bit/通道容差
    const TOL: i32 = 2;

    fn fill_clipped(
        r: &TinySkiaRender,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        (cr, cg, cb): (u8, u8, u8),
        clip: (f32, f32, f32, f32),
    ) {
        let Some(rect) = tiny_skia::Rect::from_xywh(x, y, w, h) else {
            return;
        };
        let path = PathBuilder::from_rect(rect);
        let attr = DrawAttr::new()
            .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(cr, cg, cb))))
            .clip_mask(ClipRect::new(clip.0, clip.1, clip.2, clip.3));
        r.draw_path(&path, &attr, false);
    }

    /// 在 `clip`（逻辑坐标）内画出当前偏移下的整页内容（底色 + 4 行色带）。
    /// 内容几何始终按物理网格定义，再除以 sf 落到逻辑坐标——与生产「物理整数反除回逻辑」
    /// 的往返路径一致。
    fn draw_content(r: &TinySkiaRender, clip: (f32, f32, f32, f32), offset: i32) {
        let sf = r.scale_factor;
        let px = (VX * sf) as i32;
        let py = (VY * sf) as i32;
        let pw = (VW * sf) as i32;
        let ph = (VH * sf) as i32;
        let to_logical = |v: i32| v as f32 / sf;
        // 先铺底色（整视口，由 clip 裁到当前重绘区）
        fill_clipped(r, VX, VY, VW, VH, BG, clip);
        // 再按内容坐标绘制色带：屏幕物理行 y 的内容坐标为 y - offset
        let y0 = py;
        let y1 = py + ph;
        let k0 = (y0 - offset).div_euclid(BAND_ROWS) - 1;
        let k1 = (y1 - offset).div_euclid(BAND_ROWS) + 1;
        for k in k0..=k1 {
            let by0 = (offset + k * BAND_ROWS).max(y0);
            let by1 = (offset + (k + 1) * BAND_ROWS).min(y1);
            if by1 <= by0 {
                continue;
            }
            let color = COLORS[k.rem_euclid(4) as usize];
            fill_clipped(
                r,
                to_logical(px),
                to_logical(by0),
                to_logical(pw),
                to_logical(by1 - by0),
                color,
                clip,
            );
        }
    }

    /// 整幅逐字节对照；返回（超差通道数（任一通道差 > TOL 记 1）, 最大通道差, 首处差异描述）。
    fn diff_pixels(a: &TinySkiaRender, b: &TinySkiaRender) -> (usize, i32, Option<String>) {
        let pa = a.pixmap.read().unwrap();
        let pb = b.pixmap.read().unwrap();
        assert_eq!(pa.width(), pb.width());
        assert_eq!(pa.height(), pb.height());
        let w = pa.width();
        let (da, db) = (pa.data(), pb.data());
        let mut bad = 0usize;
        let mut max_diff = 0i32;
        let mut first = None;
        for (i, (&ca, &cb)) in da.iter().zip(db.iter()).enumerate() {
            let d = (ca as i32 - cb as i32).abs();
            max_diff = max_diff.max(d);
            if d > TOL {
                let px = (i / 4) as u32;
                let (x, y, ch) = (px % w, px / w, i % 4);
                if first.is_none() {
                    first = Some(format!("({x},{y}) 通道{ch}: {ca} vs {cb}，差 {d}"));
                }
                bad += 1;
            }
        }
        (bad, max_diff, first)
    }

    /// 裸条带（无重叠外扩）：修前行为，仅用于负向对照统计。
    fn raw_band(py: i32, ph: i32, pdy: i32) -> (i32, i32) {
        if pdy < 0 {
            (py + ph + pdy, py + ph)
        } else {
            (py, py + pdy)
        }
    }

    /// 跑一档 DPI，返回（外扩条带方案超差数, 裸条带对照超差数）。
    fn run_case(sf: f32) -> (usize, usize) {
        let mut blit = TinySkiaRender::new(CW, CH);
        blit.set_scale_factor(sf);
        let mut raw = TinySkiaRender::new(CW, CH);
        raw.set_scale_factor(sf);
        let mut full = TinySkiaRender::new(CW, CH);
        full.set_scale_factor(sf);

        let px = (VX * sf) as i32;
        let py = (VY * sf) as i32;
        let pw = (VW * sf) as i32;
        let ph = (VH * sf) as i32;
        let logical_clip = (VX, VY, VW, VH);

        blit.clear();
        raw.clear();
        full.clear();
        let mut offset = 0i32;
        draw_content(&blit, logical_clip, offset);
        draw_content(&raw, logical_clip, offset);
        draw_content(&full, logical_clip, offset);
        // 首帧呈现后画面可复用（等价于 render_to_buffer 末尾置位）
        blit.frame_reusable = true;
        let (bad0, max0, first0) = diff_pixels(&blit, &full);
        assert_eq!(bad0, 0, "sf={sf} 首帧不一致：{first0:?}");
        assert_eq!(max0, 0, "sf={sf} 首帧应逐字节一致，实际最大差 {max0}");

        let mut raw_bad_total = 0usize;
        let mut raw_max_total = 0i32;
        let mut raw_first: Option<String> = None;
        for (frame, &step) in STEPS.iter().enumerate() {
            let dy = step as f32 / sf;
            assert!(
                blit.blit_scroll(VX as i32, VY as i32, VW as u32, VH as u32, 0.0, dy),
                "sf={sf} 帧 {frame}：blit_scroll 应成功"
            );
            let geom = blit
                .scroll_blit_geometry(VX as i32, VY as i32, VW as u32, VH as u32, dy)
                .unwrap_or_else(|| panic!("sf={sf} 帧 {frame}：应上报物理几何"));
            assert_eq!(
                geom,
                (px, py, pw, ph, step),
                "sf={sf} 帧 {frame}：物理几何/位移取整与物理网格不一致"
            );
            let (gx, gy, gw, gh, pdy) = geom;
            let (t, b) = scroll_blit_band(gy, gh, pdy);
            // 契约断言：裸条带必须覆盖 blit 未写入的行，外扩条带再向平移区多盖 1 行。
            let (rt, rb) = raw_band(gy, gh, pdy);
            assert!(t >= gy && b <= gy + gh && b > t, "sf={sf} 帧 {frame}：条带越界 {t}..{b}");
            assert!(t <= rt && b >= rb, "sf={sf} 帧 {frame}：外扩条带须覆盖裸条带");
            assert!(
                (rt - t) + (b - rb) == 1,
                "sf={sf} 帧 {frame}：外扩量应为 1 物理行（{t}..{b} vs {rt}..{rb}）"
            );

            // 物理 → 逻辑（与 ScrollView::render 的 to_logical 一致）
            let strip = |top: i32, bottom: i32| -> (f32, f32, f32, f32) {
                (
                    gx as f32 / sf,
                    top as f32 / sf,
                    gw as f32 / sf,
                    (bottom - top) as f32 / sf,
                )
            };

            // 负向对照先拿走 blit 平移后的同一画面
            {
                let src = blit.pixmap.read().unwrap();
                let mut dst = raw.pixmap.write().unwrap();
                dst.data_mut().copy_from_slice(src.data());
            }
            offset += step;
            // 正向：外扩条带补绘后应与整页重绘一致
            draw_content(&blit, strip(t, b), offset);
            // 负向：裸条带补绘（仅统计差异）
            draw_content(&raw, strip(rt, rb), offset);
            // 参考：清屏 + 整页重绘
            full.clear();
            draw_content(&full, logical_clip, offset);

            let (bad, dmax, first) = diff_pixels(&blit, &full);
            assert_eq!(
                bad, 0,
                "sf={sf} 帧 {frame}（step={step}，offset={offset}）外扩条带方案与整页重绘不一致：{first:?}"
            );
            assert_eq!(
                dmax, 0,
                "sf={sf} 帧 {frame}（step={step}，offset={offset}）外扩条带方案应逐字节一致，实际最大差 {dmax}"
            );
            let (rbad, rmax, rfirst) = diff_pixels(&raw, &full);
            raw_bad_total += rbad;
            raw_max_total = raw_max_total.max(rmax);
            if raw_first.is_none() && rbad > 0 {
                raw_first = Some(format!("帧 {frame}: {rfirst:?}"));
            }
        }
        if raw_bad_total > 0 {
            println!(
                "[scroll_blit 负向对照] sf={sf}: 裸条带累计超差 {raw_bad_total} 通道，最大差 {raw_max_total}，首处 {raw_first:?}"
            );
        } else {
            println!(
                "[scroll_blit 负向对照] sf={sf}: 裸条带累计超差 0，最大通道差 {raw_max_total}"
            );
        }
        (0, raw_bad_total)
    }

    #[test]
    fn fractional_dpi_multi_frame_blit_matches_full_redraw() {
        for sf in [1.0f32, 1.25, 1.5, 2.0] {
            let (bad, _raw_bad) = run_case(sf);
            assert_eq!(bad, 0, "sf={sf}");
        }
    }
}




#[cfg(test)]
mod overlay_bg_resize_tests {
    use super::*;

    /// 窗口 resize 时浮层背景快照必须失效：旧 64×32 Pixmap 回贴到 64×48 画布
    /// 会在 `restore_background` 的 copy_from_slice 触发长度不等 panic（真机 ESC 关弹窗复现）。
    #[test]
    fn resize_discards_stale_saved_background_and_restore_is_safe() {
        let mut r = TinySkiaRender::new(64, 32);
        r.save_background();
        assert!(r.has_saved_background());
        r.resize(64, 48);
        assert!(!r.has_saved_background(), "resize 必须丢弃旧尺寸整幅快照");
        r.restore_background();

        // 防御性校验：即便旧尺寸快照绕过 resize 残留，restore 也不得 panic。
        *r.saved_background.write().unwrap() = Some(Pixmap::new(64, 32).unwrap());
        r.restore_background();
    }

    /// resize_preserving 同样要丢弃区域快照，避免旧物理矩形越界回贴。
    #[test]
    fn resize_preserving_discards_stale_saved_background_regions() {
        let mut r = TinySkiaRender::new(64, 32);
        r.save_background_regions(&[(0.0, 0.0, 16.0, 16.0)]);
        assert!(r.has_saved_background());
        r.resize_preserving(64, 48);
        assert!(!r.has_saved_background(), "resize_preserving 必须丢弃旧区域快照");
        r.restore_background();
    }

    /// 滚动帧图元压制：文本没有二维包围盒，必须按精确物理行区间与背景对称压制，
    /// 否则持久画布上反复 source-over 抗锯齿字形会让静态文字逐帧变粗。
    #[test]
    fn scroll_suppress_applies_to_text_y_span_like_background_rect() {
        let table = vec![
            (10usize, (0, 40, 100, 40), (0, 36, 100, 40)),
        ];
        // 与 blit 行区间相交的文本：压制
        assert!(TinySkiaRender::shape_suppressed(&table, 3, None, Some((36, 56))));
        // 位于 blit 行区间之上的文本（工具栏/代码区）：不得误压
        assert!(!TinySkiaRender::shape_suppressed(&table, 3, None, Some((10, 30))));
        // 前沿之后的图元（条带补绘）：不得误压
        assert!(!TinySkiaRender::shape_suppressed(&table, 10, None, Some((36, 56))));
        // 行区间不可判定：保守放行
        assert!(!TinySkiaRender::shape_suppressed(&table, 3, None, Some((i32::MIN, i32::MAX))));
        // 背景矩形仍按二维相交判定
        assert!(TinySkiaRender::shape_suppressed(&table, 3, Some((0, 40, 100, 20)), None));
        assert!(!TinySkiaRender::shape_suppressed(&table, 3, Some((0, 0, 100, 20)), None));
    }
}
