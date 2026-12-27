//! 图像控件模块
//! 提供图像显示组件，支持多种适配模式和文件加载

use huiyu_gui_graphics::shape::{Shape, ShapeAttr};
use huiyu_gui_graphics::basic_shape::image_data::ImageData;
use huiyu_gui_graphics::basic_shape::rectangle::Rectangle;
use huiyu_gui_graphics::basic_shape::text::Text;
use huiyu_gui_graphics::attr::{DrawAttr, FillAttr, StrokeAttr};
use huiyu_gui_graphics::render::Render;
use huiyu_gui_ui::style::color::Color;
use huiyu_gui_ui::style::color_style::ColorStyle;
use huiyu_gui_ui::style::font::Font;
use crate::component::widget::layout::BoxShadow;
use crate::component::widget::widget_trait::{Widget, parse_box_shadow_str};
use crate::ui::builder::parse_color;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use once_cell::sync::Lazy;

/// 图像适配模式枚举
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum ImageFit {
    /// 保持比例完整显示图像，可能有留白（取宽高比中较小的缩放比）
    Contain,
    /// 保持比例填满显示区域，可能裁剪（取宽高比中较大的缩放比）
    Cover,
    /// 拉伸图像以完全填充显示区域（不保持比例）——DSL 缺省/未知值的历史兜底。
    #[default]
    Fill,
    /// 按高等比例缩放，高度填满显示区域，宽度按比例计算
    FitHeight,
    /// 按宽等比例缩放，宽度填满显示区域，高度按比例计算
    FitWidth,
    /// 使用图像原始尺寸（不缩放），居中显示；超出显示区域的部分裁剪掉
    None,
    /// 按原始比例缩放，取较短边填满，等比缩放（与Contain相同）
    ScaleDown,
}

impl huiyu_gui_ui::tree::attr_enum::KeywordEnum for ImageFit {
    fn keywords() -> &'static [&'static str] {
        huiyu_gui_ui::tree::attr_enum::FIT_KEYWORDS
    }

    /// 输入已经 [`normalize_keyword`](huiyu_gui_ui::tree::attr_enum::normalize_keyword) 归一：
    /// 兼容历史驼峰写法（`FitWidth`→`fitwidth`、`ScaleDown`→`scaledown`），与 kebab 并存。
    fn from_keyword(kw: &str) -> Option<Self> {
        match kw {
            "contain" => Some(ImageFit::Contain),
            "cover" => Some(ImageFit::Cover),
            "fill" => Some(ImageFit::Fill),
            "fit-width" | "fitwidth" => Some(ImageFit::FitWidth),
            "fit-height" | "fitheight" => Some(ImageFit::FitHeight),
            "scale-down" | "scaledown" => Some(ImageFit::ScaleDown),
            "none" => Some(ImageFit::None),
            _ => None,
        }
    }
}

/// 解码后的图像数据
///
/// 像素数据以 `Arc<Vec<u8>>` 持有：加载/解码只发生一次，后续每次 render
/// 仅做引用计数克隆（零拷贝），避免滚动重绘时反复深拷贝整张位图。
struct DecodedImage {
    /// RGBA 像素数据（共享，渲染时零拷贝复用）
    data: Arc<Vec<u8>>,
    /// 图像宽度
    width: u32,
    /// 图像高度
    height: u32,
}

/// 着色缓存条目：`(源宽, 源高, tint 颜色 bits, 预乘标记, 像素)`。
type TintCacheEntry = (usize, usize, u32, bool, Arc<Vec<u8>>);

/// 图像控件结构体
#[derive(huiyu_gui_macros::BindableWidget)]
pub struct Image {
    /// 控件的x坐标位置
    pub x: f32,
    /// 控件的y坐标位置
    pub y: f32,
    /// 显示区域的宽度
    pub width: f32,
    /// 显示区域的高度
    pub height: f32,
    /// 图像适配模式
    pub fit: ImageFit,
    /// 边框圆角半径
    pub border_radius: f32,
    /// 图像源路径（走方法型 setter `set_src`，需加载/解码位图，不参与字段宏）
    #[bind(skip)]
    pub src: Option<String>,
    /// 解码后的图像数据。
    ///
    /// 用 `RefCell` 提供内部可变：后台解码线程完成并唤醒重绘后，只读的 `render(&self)`
    /// 可经 `ensure_decoded_loaded` 从全局缓存回填本字段，无需 `&mut`。
    decoded: RefCell<Option<DecodedImage>>,
    /// 图像加载是否出错
    #[bind(skip)]
    load_error: bool,
    /// 背景颜色（支持纯色与 linear-gradient 渐变）
    pub background_color: Option<ColorStyle>,
    /// 边框颜色
    pub border_color: Option<String>,
    /// 换色（tint）：保留源图 alpha，把 RGB 整体替换为该颜色。
    ///
    /// 解决「同一个形状每种颜色各存一张 PNG」的绕行：单色图标（原型内联 SVG 的
    /// `stroke="currentColor"`）只需一张源图，按容器/状态换色在 DSL 里写 `tint` 即可。
    /// 颜色自身 alpha 与像素 alpha 相乘，故半透明 tint 也成立。
    #[bind(skip)]
    pub tint: Option<Color>,
    /// 盒阴影（与容器族 `box-shadow` 同口径：`x y blur [spread] color`）。
    ///
    /// 补上 §12 O4：`Image` 未登记 `box-shadow` 时，图标阴影只能写在外套容器上，
    /// 圆形/异形图标的阴影形状与图标不一致。这里让 Image 自带同款阴影。
    #[bind(skip)]
    pub box_shadow: Option<BoxShadow>,
    /// 静态旋转角度（度，advice §9）：非零时渲染前把位图按中心旋成新包围盒，
    /// 以原绘制矩形中心对齐。**只影响视觉，不改布局盒子与命中区**；`0.0` = 不旋转（零回归）。
    /// 缩放直接用 `width`/`height` 表达（等价且不额外引入语义）。
    #[bind(skip)]
    pub rotate: f32,
    /// tint 着色结果缓存（键 = 源数据指针 + 字节数 + tint RGBA + 是否预乘）。
    /// 只与「源像素 + tint + 尺寸」有关，与绘制位置无关；逐帧重绘时零重算。
    /// 私有字段不进 `BindableWidget` 宏的字段表。
    tint_cache: RefCell<Option<TintCacheEntry>>,
    /// 按当前显示尺寸缩放并预乘后的位图缓存。
    ///
    /// 图片缩放重采样与 RGBA→预乘转换都只取决于「源像素 + 目标尺寸」，
    /// 与绘制位置无关。缓存后每帧只需一次 1:1 blit，避免滚动/重绘时
    /// 反复对整张图做重采样与逐像素乘除（这是此前滚动卡顿的主要来源）。
    scaled_cache: RefCell<Option<ScaledCache>>,
}

/// 缩放 + 预乘后的图片位图缓存
struct ScaledCache {
    /// 缓存对应的目标宽度（逻辑像素取整）
    dst_w: u32,
    /// 缓存对应的目标高度（逻辑像素取整）
    dst_h: u32,
    /// 预乘 alpha 后的像素数据
    data: Arc<Vec<u8>>,
}

/// 全局"缩放 + 预乘"位图缓存（仿 Qt 的 QPixmapCache）。
///
/// 控件树在导航 / resize 时经 update_region 整树重建，各 Image 的 per-widget
/// `scaled_cache`（RefCell）随之丢失，导致每次进入含大图的页面都要对整幅源图
/// 重新做一遍重采样（这是反复进出页面仍然卡顿的根源）。本缓存以
/// `(源路径, 目标物理宽高)` 为键跨重建复用同一预乘位图，二次进入直接命中 →
/// 近乎零开销。按像素总字节数预算做 FIFO 淘汰，避免长时间运行下无界增长。
/// 与 DECODE_CACHE 同权衡：按源路径缓存，图片热替换不会自动失效 ⇒ 同名覆盖后
/// 必须走 [`invalidate_scaled`]（对外的统一口径是 `asset_image::invalidate`，它连带清本表）。
static SCALED_CACHE: Lazy<Mutex<ScaledCacheStore>> =
    Lazy::new(|| Mutex::new(ScaledCacheStore::default()));

/// 缓存字节预算：缩略图 / 图标按显示尺寸缓存，单张几十~几百 KB；48MB 足以
/// 容纳大量不同 (路径,尺寸) 的位图，同时约束内存占用。
const SCALED_CACHE_BUDGET: usize = 48 * 1024 * 1024;

/// 全局缩放位图缓存的具体存储：map + FIFO 淘汰队列 + 当前占用字节数。
#[derive(Default)]
struct ScaledCacheStore {
    map: HashMap<(String, u32, u32), Arc<Vec<u8>>>,
    /// 插入顺序队列，用于超预算时从队首 FIFO 淘汰
    order: VecDeque<(String, u32, u32)>,
    /// 当前占用字节数（各缓存位图 len 之和）
    total_bytes: usize,
}

impl ScaledCacheStore {
    fn get(&self, key: &(String, u32, u32)) -> Option<Arc<Vec<u8>>> {
        self.map.get(key).map(Arc::clone)
    }

    fn insert(&mut self, key: (String, u32, u32), data: Arc<Vec<u8>>) {
        let bytes = data.len();
        if let Some(old) = self.map.insert(key.clone(), Arc::clone(&data)) {
            // 覆盖旧值：先扣回旧字节；order 中该键仍在（不重复入队）。
            self.total_bytes = self.total_bytes.saturating_sub(old.len());
        } else {
            self.order.push_back(key);
        }
        self.total_bytes += bytes;
        // 超预算则从队首淘汰，直至回到预算内或队列清空。
        while self.total_bytes > SCALED_CACHE_BUDGET {
            match self.order.pop_front() {
                Some(k) => {
                    if let Some(v) = self.map.remove(&k) {
                        self.total_bytes = self.total_bytes.saturating_sub(v.len());
                    }
                }
                None => break,
            }
        }
    }

    /// 摘掉源路径满足 `matched` 的全部尺寸条目，返回摘掉的条数（同时回退字节计数与队列）。
    fn drop_matching(&mut self, matched: impl Fn(&str) -> bool) -> usize {
        let dead: Vec<(String, u32, u32)> = self.map.keys().filter(|(p, _, _)| matched(p)).cloned().collect();
        let mut n = 0;
        for k in &dead {
            if let Some(v) = self.map.remove(k) {
                self.total_bytes = self.total_bytes.saturating_sub(v.len());
                n += 1;
            }
        }
        if n > 0 {
            self.order.retain(|(p, _, _)| !matched(p));
        }
        n
    }
}

/// 正在后台解码的资源路径集合（去重用）：同一路径在解码完成前只起一个线程，
/// 避免同一大图被页面上多个 `Image` 控件各自 spawn 一份重复解码。
#[cfg(not(target_arch = "wasm32"))]
static DECODE_INFLIGHT: Lazy<Mutex<std::collections::HashSet<String>>> =
    Lazy::new(|| Mutex::new(std::collections::HashSet::new()));

impl Image {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x, y, width, height,
            fit: ImageFit::Fill,
            border_radius: 0.0,
            src: None,
            decoded: RefCell::new(None),
            load_error: false,
            background_color: None,
            border_color: None,
            tint: None,
            box_shadow: None,
            rotate: 0.0,
            tint_cache: RefCell::new(None),
            scaled_cache: RefCell::new(None),
        }
    }

    /// 设置换色（`None` / `none` / 空串撤换色）。
    pub fn set_tint(&mut self, raw: &str) {
        let t = raw.trim();
        self.tint = if t.is_empty() || t.eq_ignore_ascii_case("none") {
            None
        } else {
            parse_color(t)
        };
        *self.tint_cache.borrow_mut() = None;
    }

    /// 设置盒阴影（与容器族共用 `parse_box_shadow_str` 口径）。
    pub fn set_box_shadow(&mut self, raw: &str) {
        self.box_shadow = parse_box_shadow_str(raw);
    }

    /// 设置静态旋转角度（度，advice §9）。
    pub fn set_rotate(&mut self, deg: f32) {
        self.rotate = deg;
    }

    /// 静态旋转：按中心把源位图旋成新包围盒（nearest 采样），以原绘制矩形中心对齐。
    ///
    /// 角度为 0 时原样返回（零开销）。只改这一笔 Image 的 `dst_*`，不回写
    /// `self.x/y/width/height` ⇒ 布局盒子与命中区保持不动，避免「画在这里、点在那里」。
    fn apply_rotate(&self, img: ImageData) -> ImageData {
        let deg = self.rotate;
        if deg.abs() < 0.01 {
            return img;
        }
        let (sw, sh) = (img.width as f32, img.height as f32);
        if sw <= 0.0 || sh <= 0.0 {
            return img;
        }
        let rad = deg.to_radians();
        let (sin, cos) = rad.sin_cos();
        let nw = (sw * cos.abs() + sh * sin.abs()).ceil().max(1.0) as u32;
        let nh = (sw * sin.abs() + sh * cos.abs()).ceil().max(1.0) as u32;
        let mut out = vec![0u8; (nw as usize) * (nh as usize) * 4];
        let (sw2, sh2) = (sw / 2.0, sh / 2.0);
        let (nw2, nh2) = (nw as f32 / 2.0, nh as f32 / 2.0);
        for y in 0..nh {
            for x in 0..nw {
                let dx = x as f32 + 0.5 - nw2;
                let dy = y as f32 + 0.5 - nh2;
                let sx = cos * dx + sin * dy + sw2;
                let sy = -sin * dx + cos * dy + sh2;
                if sx >= 0.0 && sy >= 0.0 && sx < sw && sy < sh {
                    let si = ((sy as u32 * img.width + sx as u32) as usize) * 4;
                    let di = ((y as usize) * (nw as usize) + x as usize) * 4;
                    out[di..di + 4].copy_from_slice(&img.data[si..si + 4]);
                }
            }
        }
        let cx = img.dst_x + img.dst_w / 2.0;
        let cy = img.dst_y + img.dst_h / 2.0;
        let kx = if sw > 0.0 { img.dst_w / sw } else { 1.0 };
        let ky = if sh > 0.0 { img.dst_h / sh } else { 1.0 };
        let dw = nw as f32 * kx;
        let dh = nh as f32 * ky;
        ImageData {
            data: Arc::new(out),
            width: nw,
            height: nh,
            dst_x: cx - dw / 2.0,
            dst_y: cy - dh / 2.0,
            dst_w: dw,
            dst_h: dh,
            clip: img.clip,
            premultiplied: img.premultiplied,
            alpha: img.alpha,
        }
    }

    /// 把源像素按 tint 重新着色：保留每像素 alpha，RGB 换成 tint 颜色。
    ///
    /// `premultiplied` 决定输出格式——缓存与源 homo：预乘数据里 RGB 需再乘一次 alpha，
    /// 非预乘数据直接写 tint RGB（后端随后自行预乘）。结果按 (源指针, 长度, tint, 预乘标志)
    /// 缓存，避免滚动重绘时逐帧全图变换。
    fn tinted_pixels(&self, src: &Arc<Vec<u8>>, premultiplied: bool) -> Arc<Vec<u8>> {
        let Some(t) = self.tint else {
            return Arc::clone(src);
        };
        let key = (
            Arc::as_ptr(src) as usize,
            src.len(),
            ((t.red as u32) << 24) | ((t.green as u32) << 16) | ((t.blue as u32) << 8) | t.alpha as u32,
            premultiplied,
        );
        if let Some(c) = self.tint_cache.borrow().as_ref()
            && c.0 == key.0 && c.1 == key.1 && c.2 == key.2 && c.3 == key.3 {
                return Arc::clone(&c.4);
            }
        let mut out = vec![0u8; src.len()];
        for (i, px) in src.as_chunks::<4>().0.iter().enumerate() {
            let a = (px[3] as u32 * t.alpha as u32 + 127) / 255;
            let o = i * 4;
            if premultiplied {
                out[o] = ((t.red as u32 * a + 127) / 255) as u8;
                out[o + 1] = ((t.green as u32 * a + 127) / 255) as u8;
                out[o + 2] = ((t.blue as u32 * a + 127) / 255) as u8;
            } else {
                out[o] = t.red;
                out[o + 1] = t.green;
                out[o + 2] = t.blue;
            }
            out[o + 3] = a as u8;
        }
        let data = Arc::new(out);
        *self.tint_cache.borrow_mut() = Some((key.0, key.1, key.2, key.3, Arc::clone(&data)));
        data
    }

    /// 给一条 Image shape 套 tint（无 tint 时原样返回）。
    fn apply_tint(&self, mut img: ImageData) -> ImageData {
        if self.tint.is_some() {
            img.data = self.tinted_pixels(&img.data, img.premultiplied);
        }
        img
    }

    /// 绘制盒阴影：与 `Layout::render_box_shadow` 同口径（多层同心矩形逼近高斯），
    /// 但以 Image 自身矩形为本体，圆角按 `border_radius` 取。
    fn render_box_shadow(&self, render: &mut dyn Render, sh: BoxShadow) {
        let blur = sh.blur.max(0.0);
        let layers = if blur <= 0.5 { 1usize } else { ((blur / 2.0).round() as usize).clamp(2, 6) };
        let target_a = sh.color.alpha as f32 / 255.0;
        let per_a = if layers == 1 {
            target_a
        } else {
            1.0 - (1.0 - target_a).powf(1.0 / layers as f32)
        };
        let per_alpha = (per_a * 255.0).round().clamp(1.0, 255.0) as u8;
        for i in 0..layers {
            let frac = (i + 1) as f32 / layers as f32;
            let grow = sh.spread + blur * (1.0 - frac);
            let x = self.x + sh.offset_x - grow;
            let y = self.y + sh.offset_y - grow;
            let w = self.width + grow * 2.0;
            let h = self.height + grow * 2.0;
            if w <= 0.0 || h <= 0.0 {
                continue;
            }
            let style = ColorStyle::Color(Color::rgba(sh.color.red, sh.color.green, sh.color.blue, per_alpha));
            let draw_attr = DrawAttr::new().fill_attr(FillAttr::new().color_style(style));
            // 阴影层用直角矩形：软渲管线的同心叠加本身已把边缘柔化，
            // 与 Layout 的圆角层近似，且不额外引入 radius 构造依赖。
            let rect = Rectangle::new(x as i32, y as i32, w as i32, h as i32);
            render.draw_shape(Shape::Rectangle(ShapeAttr(rect, draw_attr)));
        }
    }

    pub fn set_fit(&mut self, fit: ImageFit) {
        self.fit = fit;
    }

    pub fn set_border_radius(&mut self, radius: f32) {
        self.border_radius = radius;
    }

    /// 设置图片源路径并加载。
    ///
    /// 加载走「缓存 + 后台解码」：先查全局解码缓存，命中即同步可用；未命中则（非 Web）
    /// 起后台线程解码、本帧先显示占位，解码完成后唤醒 UI 重绘由 `render` 拾取，避免在
    /// UI 线程同步解码大图造成进入页面时卡一下。Web 无 `std::thread`，回退同步解码。
    ///
    /// 空串（含纯空白）= **未指定图片**（如未截屏时 `src: {{screenshot_path}}` 绑到空值），
    /// 按无源处理：不起解码线程（否则每次绑定回推/整树重建都会刷一条
    /// `资源图片加载失败 ''`），也不画 `Loading...` 占位，只保留背景/边框。
    pub fn set_src(&mut self, path: &str) {
        if path.trim().is_empty() {
            self.src = None;
            self.load_error = false;
            *self.decoded.borrow_mut() = None;
            *self.scaled_cache.borrow_mut() = None;
            return;
        }
        self.src = Some(path.to_string());
        self.load_error = false;
        *self.decoded.borrow_mut() = None;
        // 源图已换：必须一并清空「按显示尺寸缓存的缩放位图」。scaled_cache 的命中键只有
        // (dst_w, dst_h)，若 src 在两张图之间切换而显示尺寸不变（如 16×16 箭头），旧缓存会
        // 直接命中导致新图不显示。源一变即失效，下次 render 重新缩放。
        *self.scaled_cache.borrow_mut() = None;

        #[cfg(not(target_arch = "wasm32"))]
        {
            // 命中全局解码缓存：即时可用，无需后台线程。
            if let Some(d) = crate::common::asset_image::peek_rgba(path) {
                *self.decoded.borrow_mut() =
                    Some(DecodedImage { data: d.data, width: d.width, height: d.height });
                return;
            }
            // 未命中：后台解码（同一路径全局去重，只起一个线程），本帧先占位。
            Self::spawn_background_decode(path.to_string());
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.load_image();
        }
    }

    /// 从资源加载图片（统一经 AssetProvider 取字节 + image 解码为 RGBA）。
    ///
    /// 同步路径：Web（无后台线程）场景使用；命中全局解码缓存则仅克隆 Arc。
    #[cfg(target_arch = "wasm32")]
    fn load_image(&mut self) {
        if let Some(ref path) = self.src {
            match crate::common::asset_image::load_rgba(path) {
                Some(d) => {
                    tracing::debug!("Loaded image '{}': {}x{} pixels", path, d.width, d.height);
                    *self.decoded.borrow_mut() = Some(DecodedImage {
                        data: d.data,
                        width: d.width,
                        height: d.height,
                    });
                    self.load_error = false;
                }
                None => {
                    self.load_error = true;
                    *self.decoded.borrow_mut() = None;
                }
            }
        }
    }

    /// 渲染前从全局解码缓存非阻塞拾取后台解码结果（若本控件尚无解码数据且设了 src）。
    ///
    /// 后台线程解码完成 → 填充 DECODE_CACHE → 投递重绘；重绘走到这里即命中并回填 decoded，
    /// 于是下一帧就能画出图片。借 `RefCell` 内部可变的 `&self` 完成回填。
    fn ensure_decoded_loaded(&self) {
        if self.decoded.borrow().is_some() {
            return;
        }
        if let Some(path) = self.src.as_ref()
            && let Some(d) = crate::common::asset_image::peek_rgba(path) {
                *self.decoded.borrow_mut() =
                    Some(DecodedImage { data: d.data, width: d.width, height: d.height });
            }
    }

    /// 起后台线程解码指定路径（同一进程内同一路径只起一个线程）。
    ///
    /// 线程内 `load_rgba` 完成文件读取 + 解码并写入全局 `DECODE_CACHE`（幂等），随后
    /// 从去重集合移除并投递一次 `RenderRequest` 唤醒 UI 重绘。全程只碰本模块自己的互斥量
    /// 与既有 UI 通道，不触碰控件树锁，无锁序风险。
    #[cfg(not(target_arch = "wasm32"))]
    fn spawn_background_decode(path: String) {
        // 去重：insert 返回 true 表示此前不在进行中 → 由本调用负责起线程；否则已有线程在解。
        let spawned = DECODE_INFLIGHT.lock().unwrap().insert(path.clone());
        if !spawned {
            return;
        }
        std::thread::spawn(move || {
            // 最多两轮：首轮若恰在此刻有人失效了缓存（世代号变化），`load_rgba` 的结果只回给
            // 调用方、不回写（见 asset_image::CACHE_EPOCH），此时 `ensure_decoded_loaded` 会永远
            // 拾不到位图、界面停在 "Loading..." ⇒ 补一次。加载本身失败则不重试（去重告警已由
            // asset_image::WARNED_PATHS 负责，重试也只是多读一次盘）。
            for _ in 0..2 {
                if crate::common::asset_image::load_rgba(&path).is_none() {
                    break;
                }
                if crate::common::asset_image::peek_rgba(&path).is_some() {
                    break;
                }
            }
            DECODE_INFLIGHT.lock().unwrap().remove(&path);
            // 唤醒 UI：投递一次重绘，令 Image::render 经 ensure_decoded_loaded 拾取解码结果。
            if let Some(sender) = crate::app::app::Application::get_ui_sender()
                && let Some(window_id) = crate::app::app::Application::get_current_window_id() {
                    let _ = sender.send(crate::event::UiMessage::RenderRequest(window_id));
                }
        });
    }

    /// 从字节数据加载图片
    pub fn load_from_bytes(&mut self, data: Vec<u8>) {
        // 同 set_src：源像素即将被替换，先失效缩放缓存，避免 (dst_w, dst_h) 命中旧位图。
        *self.scaled_cache.borrow_mut() = None;
        match image::load_from_memory(&data) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (w, h) = (rgba.width(), rgba.height());
                *self.decoded.borrow_mut() = Some(DecodedImage {
                    data: Arc::new(rgba.into_raw()),
                    width: w,
                    height: h,
                });
                self.load_error = false;
            }
            Err(e) => {
                tracing::warn!("Failed to decode image from bytes: {}", e);
                self.load_error = true;
                *self.decoded.borrow_mut() = None;
            }
        }
    }

    /// 根据 fit 模式计算实际绘制区域
    fn calc_draw_rect(&self, img_w: f32, img_h: f32) -> (f32, f32, f32, f32) {
        let area_w = self.width;
        let area_h = self.height;

        match self.fit {
            ImageFit::Fill => (self.x, self.y, area_w, area_h),
            ImageFit::Contain | ImageFit::ScaleDown => {
                let scale = (area_w / img_w).min(area_h / img_h);
                let draw_w = img_w * scale;
                let draw_h = img_h * scale;
                let dx = self.x + (area_w - draw_w) / 2.0;
                let dy = self.y + (area_h - draw_h) / 2.0;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::Cover => {
                let scale = (area_w / img_w).max(area_h / img_h);
                let draw_w = img_w * scale;
                let draw_h = img_h * scale;
                let dx = self.x + (area_w - draw_w) / 2.0;
                let dy = self.y + (area_h - draw_h) / 2.0;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::FitWidth => {
                let scale = area_w / img_w;
                let draw_w = area_w;
                let draw_h = img_h * scale;
                let dx = self.x;
                let dy = self.y + (area_h - draw_h) / 2.0;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::FitHeight => {
                let scale = area_h / img_h;
                let draw_w = img_w * scale;
                let draw_h = area_h;
                let dx = self.x + (area_w - draw_w) / 2.0;
                let dy = self.y;
                (dx, dy, draw_w, draw_h)
            }
            ImageFit::None => {
                let dx = self.x + (area_w - img_w) / 2.0;
                let dy = self.y + (area_h - img_h) / 2.0;
                (dx, dy, img_w, img_h)
            }
        }
    }

    /// 取得"按目标物理尺寸缩放 + 已预乘"的位图（命中缓存则直接复用）。
    ///
    /// `tw`/`th` 为**物理像素**目标尺寸（已乘 DPI 缩放因子）。位图按物理分辨率
    /// 生成，后端 Pattern 缩放比 dst_w/img_w≈1/sf 再叠加 scale_transform(×sf) 即 1:1
    /// 落到物理像素，避免"逻辑分辨率位图被上采样"造成的模糊。
    fn get_scaled_premultiplied(
        &self,
        decoded: &DecodedImage,
        tw: u32,
        th: u32,
    ) -> Option<Arc<Vec<u8>>> {
        if let Some(cached) = self.scaled_cache.borrow().as_ref()
            && cached.dst_w == tw && cached.dst_h == th {
                return Some(Arc::clone(&cached.data));
            }

        // 全局缓存命中：跨整树重建复用同一 (源路径, 目标尺寸) 的预乘位图，
        // 回填 per-widget 缓存后直接返回，避免每次进入页面重复重采样（仿 Qt QPixmapCache）。
        if let Some(path) = self.src.as_ref() {
            let key = (path.clone(), tw, th);
            if let Some(data) = SCALED_CACHE.lock().unwrap().get(&key) {
                *self.scaled_cache.borrow_mut() =
                    Some(ScaledCache { dst_w: tw, dst_h: th, data: Arc::clone(&data) });
                return Some(data);
            }
        }

        // 未命中：零拷贝重采样 + 预乘（仅在尺寸变化时发生，非常驻开销）。
        // 直接借用 decoded.data（Arc<Vec<u8>>）像素切片做面积平均(box)重采样，并在
        // 同一趟输出预乘 alpha —— 既省去旧实现 `decoded.data.as_ref().clone()` 对整幅
        // 源图（大图可达数 MB）的堆拷贝，也省去单独的 premultiply 二次遍历；降采样时
        // box 滤波按目标像素覆盖的源区面积加权平均，抗锯齿效果良好，进入页面多张缩略
        // 图串行重采样不再卡顿。
        let sw = decoded.width as usize;
        let sh = decoded.height as usize;
        let twu = tw as usize;
        let thu = th as usize;
        if sw == 0 || sh == 0 || twu == 0 || thu == 0 {
            return None;
        }
        let spix: &[u8] = decoded.data.as_ref();
        if spix.len() < sw * sh * 4 {
            return None;
        }
        // 细线保底仅对「小目标图标 + 带 alpha 的源图」生效：
        // - 目标尺寸超阈值（照片/大图）→ 逐位不变，零回归；
        // - 源图 alpha 恒 255（不透明照片）→ 无透明区，保底无意义，跳过以免白付 solid_cov 统计。
        let preserve_thin_lines = tw <= THIN_LINE_MAX_TARGET
            && th <= THIN_LINE_MAX_TARGET
            && spix[3..(sw * sh * 4)].as_chunks::<4>().0.iter().any(|p| p[3] < 255);
        let slim = if preserve_thin_lines { slim_radius(spix, sw, sh, tw, th) } else { 0 };
        let premultiplied = resample_icon(spix, sw, sh, twu, thu, slim, preserve_thin_lines);
        let data = Arc::new(premultiplied);
        *self.scaled_cache.borrow_mut() = Some(ScaledCache { dst_w: tw, dst_h: th, data: Arc::clone(&data) });
        // 写入全局缓存：供整树重建后的新 Image 实例跨访问复用（仅对有源路径的加载生效）。
        if let Some(path) = self.src.as_ref() {
            SCALED_CACHE.lock().unwrap().insert((path.clone(), tw, th), Arc::clone(&data));
        }
        Some(data)
    }

    /// 为 `fit: none` 构造"仅控件可视子矩形"的预乘位图（1:1 逻辑像素，居中）。
    ///
    /// 原图按原尺寸居中于控件，超出部分裁剪。直接绘制整张原图会让后端每帧拷贝/重建
    /// 数兆像素的 Pixmap（滚动卡顿主因）。这里只提取与控件矩形相交的那一小块源像素，
    /// 目标尺寸即该子矩形的逻辑尺寸，缓冲区极小。返回 None 表示二者不相交（无需绘制）。
    fn build_none_crop(&self, decoded: &DecodedImage) -> Option<ImageData> {
        let iw = decoded.width;
        let ih = decoded.height;
        // 原尺寸居中后的绘制矩形（逻辑像素，fit:none 下 1 源像素 = 1 逻辑像素）
        let dx = self.x + (self.width - iw as f32) / 2.0;
        let dy = self.y + (self.height - ih as f32) / 2.0;
        // 控件可视矩形与图像绘制矩形求交
        let ix0 = dx.max(self.x);
        let iy0 = dy.max(self.y);
        let ix1 = (dx + iw as f32).min(self.x + self.width);
        let iy1 = (dy + ih as f32).min(self.y + self.height);
        if ix0 >= ix1 || iy0 >= iy1 {
            return None;
        }
        // 交集映射回源像素坐标（1:1）
        let sx0 = ((ix0 - dx).floor().max(0.0) as u32).min(iw);
        let sy0 = ((iy0 - dy).floor().max(0.0) as u32).min(ih);
        let sx1 = ((ix1 - dx).ceil().max(0.0) as u32).min(iw);
        let sy1 = ((iy1 - dy).ceil().max(0.0) as u32).min(ih);
        let cw = sx1.saturating_sub(sx0);
        let ch = sy1.saturating_sub(sy0);
        if cw == 0 || ch == 0 {
            return None;
        }
        let src = &decoded.data;
        let stride = iw as usize;
        let mut buf = vec![0u8; (cw as usize * ch as usize) * 4];
        for row in 0..ch as usize {
            let s = ((sy0 as usize + row) * stride + sx0 as usize) * 4;
            let d = row * cw as usize * 4;
            let end = (s + cw as usize * 4).min(src.len());
            if s >= end {
                break;
            }
            buf[d..d + (end - s)].copy_from_slice(&src[s..end]);
        }
        // 预乘 alpha（后端对已预乘数据跳过自身转换）
        for chunk in buf.chunks_mut(4) {
            let a = chunk[3] as u32;
            chunk[0] = ((chunk[0] as u32 * a + 127) / 255) as u8;
            chunk[1] = ((chunk[1] as u32 * a + 127) / 255) as u8;
            chunk[2] = ((chunk[2] as u32 * a + 127) / 255) as u8;
        }
        // 目标位置取整到源像素边界，避免亚像素抖动
        let tx = dx + sx0 as f32;
        let ty = dy + sy0 as f32;
        Some(ImageData::new_premultiplied(
            Arc::new(buf),
            cw,
            ch,
            tx,
            ty,
            cw as f32,
            ch as f32,
        ))
    }
}

impl Widget for Image {
    fn render(&self, render: &mut dyn Render) {
        // 阴影先绘于最底层（与容器族同序，本体背景/位图随后覆盖）。
        if let Some(sh) = self.box_shadow {
            self.render_box_shadow(render, sh);
        }
        // 渲染前尝试从全局解码缓存非阻塞拾取后台线程解码好的位图（异步解码路径）。
        //
        // 这一步在 后**上移到背景之前**：要不要铺「缺省占位底色」取决于位图是否已就绪，
        // 旧顺序先画背景再看位图，缺省底色便无从判断该不该画。
        self.ensure_decoded_loaded();
        let decoded_ref = self.decoded.borrow();

        // 绘制背景（纯色或渐变；渐变端点由后端按包围盒计算）
        //
        // 未声明 `background-color` 时旧实现无条件在位图之下铺一层 `rgb(45,45,50)` 深灰，
        // 而位图一旦就绪就只覆盖中心矩形：圆角切图的四个直角、PNG 的透明像素都会把这层灰底
        // 渗出来（表现为「圆角图标变方角」「透明图带灰块」），业务不写背景色时又关不掉。
        //
        // 现在缺省底色只在**位图尚未就绪**时才画——加载中 / 加载失败仍是原占位语义（逐位不变）；
        // 显式声明的 `background-color` 与位图是否就绪无关，一律照画。
        if self.background_color.is_some() || decoded_ref.is_none() {
            let bg_style = self.background_color.clone().unwrap_or(ColorStyle::Color(Color::rgb(45, 45, 50)));
            let bg_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let bg_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(bg_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(bg_rect, bg_draw_attr)));
        }

        if let Some(decoded) = decoded_ref.as_ref() {
            // fit: none 特殊路径——原尺寸居中、超出裁剪。若把整张原图（可能数兆像素）
            // 交给渲染后端，draw_image_shape 每帧都会 `pixels.to_vec()` 整块拷贝并重建
            // Pixmap，滚动时逐帧放大为严重卡顿（且 DPI>1 时还会被 Lanczos 放大）。
            // 这里只裁剪出与控件矩形相交的那一小块源像素，按 1:1 逻辑尺寸预乘后绘制，
            // 缓冲区仅可视区大小，开销与其余缩略图同量级。
            if self.fit == ImageFit::None {
                if let Some(img) = self.build_none_crop(decoded) {
                    render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
                    render.draw_shape(Shape::Image(self.apply_rotate(self.apply_tint(img))));
                    render.pop_clip();
                }
            } else {
            // 计算绘制区域
            let (dx, dy, dw, dh) = self.calc_draw_rect(decoded.width as f32, decoded.height as f32);

            // Cover/FitWidth/FitHeight 等比放大后可能超出显示区域；None 按原尺寸居中，
            // 原图大于显示区域时同样会溢出——均需裁剪到控件矩形，超出部分不绘制。
            let need_clip = matches!(self.fit, ImageFit::Cover | ImageFit::FitWidth | ImageFit::FitHeight | ImageFit::None);
            if need_clip {
                render.push_clip(self.x as i32, self.y as i32, self.width as u32, self.height as u32);
            }

            // 使用 Shape::Image 纳入 Shape 渲染管线，避免被后续 flush 覆盖。
            // 优先使用"按物理尺寸缩放 + 已预乘"的缓存位图：后端 1:1 落到物理像素，
            // 既避免每帧重采样/预乘开销，又避免逻辑分辨率位图被上采样导致的模糊。
            let sf = render.get_scale_factor().max(1.0);
            let tw = (dw * sf).round().max(1.0) as u32;
            let th = (dh * sf).round().max(1.0) as u32;
            let cached = self.get_scaled_premultiplied(decoded, tw, th);
            let img_data = match cached {
                Some(data) => ImageData::new_premultiplied(
                    data,
                    tw, th,
                    dx, dy, dw, dh,
                ),
                None => ImageData::new(
                    Arc::clone(&decoded.data),
                    decoded.width, decoded.height,
                    dx, dy, dw, dh,
                ),
            };
            render.draw_shape(Shape::Image(self.apply_rotate(self.apply_tint(img_data))));

            if need_clip {
                render.pop_clip();
            }
            }
        } else if self.load_error {
            // 加载失败：显示错误提示
            let text_shape = Text::new(
                (self.x + 4.0) as i32,
                (self.y + (self.height - 12.0) / 2.0) as i32,
                "Load failed".to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(200, 100, 100))));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        } else if self.src.is_some() {
            // 有路径但未加载
            let text_shape = Text::new(
                (self.x + 4.0) as i32,
                (self.y + (self.height - 12.0) / 2.0) as i32,
                "Loading...".to_string(),
            ).with_font(Font::new("Microsoft YaHei".to_string(), 12.0));
            let text_draw_attr = DrawAttr::new()
                .fill_attr(FillAttr::new().color_style(ColorStyle::Color(Color::rgb(150, 150, 160))));
            render.draw_shape(Shape::Text(ShapeAttr(text_shape, text_draw_attr)));
        }

        // 绘制边框（纯色或 linear-gradient 均支持；渐变端点由后端按包围盒计算）
        if self.border_color.is_some() {
            let border_style = crate::ui::gradient_util::resolve_paint(
                self.border_color.as_ref(),
                Color::rgb(80, 80, 90));
            let border_rect = Rectangle::new(self.x as i32, self.y as i32, self.width as i32, self.height as i32);
            let draw_attr = DrawAttr::new()
                .stroke_attr(StrokeAttr::new()
                    .line_width(1)
                    .color_style(border_style));
            render.draw_shape(Shape::Rectangle(ShapeAttr(border_rect, draw_attr)));
        }
    }

    fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    fn set_size(&mut self, width: f32, height: f32) {
        self.width = width;
        self.height = height;
    }

    fn get_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn get_size(&self) -> (f32, f32) {
        (self.width, self.height)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn set_attr(&mut self, attr_name: &str, value: &str) {
        // src 走方法型 setter（需加载/解码），fit 为枚举需字符串映射，二者不走字段宏。
        match attr_name {
            "src" => {
                self.set_src(value);
                return;
            }
            "fit" => {
                // 收敛到统一枚举解析：归一化 + 别名兼容 + 未知值去重告警 + 回落 Fill（历史兜底）。
                self.fit = huiyu_gui_ui::tree::attr_enum::parse_enum::<ImageFit>(value, "Image.fit");
                return;
            }
            "tint" => {
                self.set_tint(value);
                return;
            }
            "box-shadow" => {
                self.set_box_shadow(value);
                return;
            }
            "rotate" => {
                // 接受 `30` / `30deg` 两种写法；非法值静默保留旧角度（与 tint 的容错口径一致）。
                if let Ok(v) = value.trim().trim_end_matches("deg").trim().parse::<f32>() {
                    self.set_rotate(v);
                }
                return;
            }
            _ => {}
        }
        // 其余可解析字段（background-color/border-color/border-radius）交由派生宏。
        if self.set_bound_attr(attr_name, value) {
            return;
        }
        // 未识别的属性回落到公共 width/height 兜底。
        crate::component::widget::widget_trait::widget_common_attr(self, attr_name, value);
    }
}

// ==================== 全局缩放缓存的失效出口 ====================

/// 失效某个**源路径**在全局缩放缓存里的全部尺寸条目，返回摘掉的条数。
///
/// 业务侧通常不必直接调本函数：`asset_image::invalidate`（门面
/// `global_api::invalidate_image_cache`）会连带清本表。单独 open 出来是给
/// 「只想强制重新重采样（显示尺寸集合变了）」的调用方与单测用。
pub fn invalidate_scaled(path: &str) -> usize {
    SCALED_CACHE.lock().unwrap().drop_matching(|k| k == path)
}

/// 失效某个目录下全部源路径的缩放位图缓存（`\` 与 `/` 归一后比前缀）。
///
/// 空前缀不做任何事并返回 0（要清全部请用 [`clear_scaled_cache`]）。
pub fn invalidate_scaled_prefix(dir: &str) -> usize {
    if dir.trim().is_empty() {
        tracing::warn!("invalidate_scaled_prefix 收到空前缀，已忽略：要清全部请用 clear_scaled_cache");
        return 0;
    }
    let prefix = crate::common::asset_image::normalize_seps(dir);
    SCALED_CACHE.lock().unwrap().drop_matching(|k| crate::common::asset_image::normalize_seps(k).starts_with(&prefix))
}

/// 清空全部缩放位图缓存，返回摘掉的条数。
pub fn clear_scaled_cache() -> usize {
    SCALED_CACHE.lock().unwrap().drop_matching(|_| true)
}

/// 该路径此刻是否**正在**后台解码（`Image::spawn_background_decode` 的去重集合）。
///
/// 供 `asset_image::is_decoding` 转发：调用方失效缓存后若看到本值为 true，说明已有线程
/// 在解（它结束前会因世代号变化自己补一次），无需再手动重触发加载。
#[cfg(not(target_arch = "wasm32"))]
pub fn is_decoding_inflight(path: &str) -> bool {
    DECODE_INFLIGHT.lock().map(|set| set.contains(path)).unwrap_or(false)
}

/// 细线图标降采样的「最小 1px 保底」强度（百分比）。
///
/// 线框图标（圆圈/打印机/人形）源图 256px、线条仅数像素宽，缩到 14px 时 box 平均把
/// 线条 alpha 摊到 1/18 以下、几乎透明 —— 画面表现为图标发虚甚至消失。保底逻辑：
/// 若目标像素覆盖区内确有实心线条（存在 alpha≥200 的源像素），则把该目标像素的
/// alpha 至少抬到 `max_a * THIN_LINE_ALPHA_FLOOR / 100`，并按 a'/a 同步缩放预乘 RGB
/// 保持字色不变。细线在 14px 下通常只占目标像素覆盖面积 5%~20%，抬到 35% 可保证
/// 至少留下一个可见像素，又不会把圆圈内部透明区填实。
///
/// 取 35 而非 50 / 75：颜色改按预乘累加后（见 [`box_resample_premultiplied`]）半透明像素
/// 不再发黑，线条以真色呈现，保底太高会把压到线条的 1px 像素顶成 2px 实心——
/// 表格状态列的 14px ⓘ 图标实测 50% 时圆环与「i」竖线都涨成 2px 实心蓝，35% 时
/// 回到 1px 带抗锯齿过渡，打印机等更细的线框仍完整可见。
const THIN_LINE_ALPHA_FLOOR: i32 = 35;
/// 触发保底的「实心源像素加权占比」上限：超过说明这是大面积实心区（照片/色块），
/// 不该保底（否则整幅被抬亮）。细线图标该值远小于此。
const THIN_LINE_SOLID_COV_MAX: f32 = 0.5;
/// 源像素被视为「实心线条」的 alpha 阈值。
const THIN_LINE_SOLID_ALPHA: u8 = 200;
/// 启用细线保底的目标尺寸上限（物理像素）：只对小图标生效，照片/大图逐位不变。
const THIN_LINE_MAX_TARGET: u32 = 64;

/// 面积平均(box)重采样 + 预乘 alpha，可选「细线保底」。
///
/// 抽成纯函数便于单测：给定直通 RGBA 源像素与源/目标尺寸，输出预乘 RGBA。
/// `preserve_thin_lines=true` 时，对压到实心细线的目标像素做 alpha 保底（见常量注释）。
/// 小图标预缩放入口（表格单元格图标等「自绘」路径共用）：按目标**物理像素**尺寸做面积平均
/// 并预乘，小目标 + 带透明通道的源图自动启用细线保底，口径与 `Image` 控件完全一致。
pub(crate) fn prefilter_icon(spix: &[u8], sw: usize, sh: usize, tw: u32, th: u32) -> Vec<u8> {
    let preserve_thin_lines = tw <= THIN_LINE_MAX_TARGET
        && th <= THIN_LINE_MAX_TARGET
        && spix[3..(sw * sh * 4)].as_chunks::<4>().0.iter().any(|p| p[3] < 255);
    let slim = if preserve_thin_lines { slim_radius(spix, sw, sh, tw, th) } else { 0 };
    resample_icon(spix, sw, sh, tw as usize, th as usize, slim, preserve_thin_lines)
}

/// 带透明小图标的统一降采样：可选先减细（`slim>0`，见 [`slim_radius`]），再做面积平均 +
/// 预乘 + 细线保底。`Image` 控件与表格自绘图标共用这一条路。
fn resample_icon(
    spix: &[u8],
    sw: usize,
    sh: usize,
    tw: usize,
    th: usize,
    slim: usize,
    preserve_thin_lines: bool,
) -> Vec<u8> {
    let eroded;
    let src = if slim > 0 {
        eroded = erode_alpha(spix, sw, sh, slim);
        eroded.as_slice()
    } else {
        spix
    };
    box_resample_premultiplied(src, sw, sh, tw, th, preserve_thin_lines)
}

/// 线条减细半径（源像素）；0 = 不减细。
///
/// 图标源图多为 256px、笔画 12~18px 宽，缩到 14~16px 时笔画恰好占满 1 个像素、成了一条
/// 实心线，与旁边 13px 的正文相比显得「太粗」。缩放前先对 alpha 做一次形态学腐蚀，笔画
/// 每侧收掉若干源像素，缩到目标尺寸后笔画落在 0.75px 左右，边缘带出正常的抗锯齿过渡，
/// 观感即「稍微细一点」。
///
/// 半径按源图**实际笔画宽度**取（见 [`estimate_stroke_px`]），而不是按缩放比一刀切：
/// 粗笔画（>10px）才收，每超 1px 收 0.3px；本就纤细的图标（打印机 9px 线框）不减细，
/// 否则会被收得发虚。只在缩小 ≥ 8 倍的小图标上生效，其余路径逐位不变。
fn slim_radius(spix: &[u8], sw: usize, sh: usize, tw: u32, th: u32) -> usize {
    if tw == 0 || th == 0 {
        return 0;
    }
    let k = (sw / tw as usize).max(sh / th as usize);
    if k < 8 {
        return 0;
    }
    let stroke = estimate_stroke_px(spix, sw, sh);
    (((stroke - 10.0) * 0.3).round() as i32).clamp(0, 3) as usize
}

/// 估算线框图标的笔画宽度（源像素）：`2 × 实心面积 / 轮廓周长`。
/// 一条宽 w、长 L 的线，面积 = w·L、周长 = 2L，代入即得 w，与形状的弯直无关。
fn estimate_stroke_px(spix: &[u8], sw: usize, sh: usize) -> f32 {
    let solid = |x: usize, y: usize| spix[(y * sw + x) * 4 + 3] >= 128;
    let (mut area, mut edge) = (0u32, 0u32);
    for y in 0..sh {
        for x in 0..sw {
            if !solid(x, y) {
                continue;
            }
            area += 1;
            if x == 0 || !solid(x - 1, y) {
                edge += 1;
            }
            if x + 1 == sw || !solid(x + 1, y) {
                edge += 1;
            }
            if y == 0 || !solid(x, y - 1) {
                edge += 1;
            }
            if y + 1 == sh || !solid(x, y + 1) {
                edge += 1;
            }
        }
    }
    if edge == 0 {
        return 0.0;
    }
    2.0 * area as f32 / edge as f32
}

/// 对直通 RGBA 的 alpha 做可分离的方形腐蚀（半径 `r`），RGB 原样保留，返回新缓冲。
fn erode_alpha(spix: &[u8], sw: usize, sh: usize, r: usize) -> Vec<u8> {
    let n = sw * sh;
    let alpha = |i: usize| spix[i * 4 + 3];
    let mut tmp = vec![0u8; n];
    for y in 0..sh {
        let row = y * sw;
        for x in 0..sw {
            let lo = x.saturating_sub(r);
            let hi = (x + r + 1).min(sw);
            tmp[row + x] = (lo..hi).map(|i| alpha(row + i)).min().unwrap_or(0);
        }
    }
    let mut out = spix.to_vec();
    for y in 0..sh {
        let lo = y.saturating_sub(r);
        let hi = (y + r + 1).min(sh);
        for x in 0..sw {
            out[(y * sw + x) * 4 + 3] = (lo..hi).map(|i| tmp[i * sw + x]).min().unwrap_or(0);
        }
    }
    out
}

pub(crate) fn box_resample_premultiplied(
    spix: &[u8],
    sw: usize,
    sh: usize,
    tw: usize,
    th: usize,
    preserve_thin_lines: bool,
) -> Vec<u8> {
    let mut out = vec![0u8; tw * th * 4];
    let fx_scale = sw as f32 / tw as f32;
    let fy_scale = sh as f32 / th as f32;
    for dy in 0..th {
        let fy0 = dy as f32 * fy_scale;
        let fy1 = fy0 + fy_scale;
        let ys = fy0.floor().max(0.0) as usize;
        let ye = (fy1.ceil() as usize).min(sh);
        for dx in 0..tw {
            let fx0 = dx as f32 * fx_scale;
            let fx1 = fx0 + fx_scale;
            let xs = fx0.floor().max(0.0) as usize;
            let xe = (fx1.ceil() as usize).min(sw);
            let (mut rs, mut gs, mut bs, mut asum, mut wsum) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            let (mut solid_cov, mut max_a) = (0.0f32, 0u8);
            for sy in ys..ye {
                let wy = ((sy + 1) as f32).min(fy1) - (sy as f32).max(fy0);
                if wy <= 0.0 {
                    continue;
                }
                for sx in xs..xe {
                    let wx = ((sx + 1) as f32).min(fx1) - (sx as f32).max(fx0);
                    if wx <= 0.0 {
                        continue;
                    }
                    let w = wx * wy;
                    let idx = (sy * sw + sx) * 4;
                    let sa = spix[idx + 3];
                    // RGB 按**预乘**值累加（R·A/255）：透明像素（RGBA 常见为 0,0,0,0）不再以其
                    // 黑色 RGB 参与平均。旧实现累加直通 RGB，白线只占目标像素 20% 时平均出
                    // 51/255 的「深灰」再乘 alpha ⇒ 细线图标边缘全是黑灰轮廓（顶栏白图标尤甚）。
                    let premul = sa as f32 / 255.0;
                    rs += spix[idx] as f32 * premul * w;
                    gs += spix[idx + 1] as f32 * premul * w;
                    bs += spix[idx + 2] as f32 * premul * w;
                    asum += sa as f32 * w;
                    wsum += w;
                    if sa >= THIN_LINE_SOLID_ALPHA {
                        solid_cov += w;
                    }
                    if sa > max_a {
                        max_a = sa;
                    }
                }
            }
            let inv = 1.0 / wsum.max(f32::EPSILON);
            let a_orig = asum * inv;
            let mut a = a_orig as u8;
            // 细线保底：压到实心细线（0<solid_cov≤上限）但平均 alpha 被摊薄时抬升。
            if preserve_thin_lines && solid_cov > 0.0 && solid_cov / wsum <= THIN_LINE_SOLID_COV_MAX {
                let floor = (max_a as i32 * THIN_LINE_ALPHA_FLOOR / 100) as u8;
                if a < floor {
                    a = floor;
                }
            }
            let o = (dy * tw + dx) * 4;
            // rs/gs/bs 已是预乘值的面积平均；保底抬升 a 后按 a/a_orig 同比放大，字色不变。
            let scale = inv * (if a_orig > 0.0 { a as f32 / a_orig } else { 0.0 });
            out[o] = (rs * scale) as u8;
            out[o + 1] = (gs * scale) as u8;
            out[o + 2] = (bs * scale) as u8;
            out[o + 3] = a;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Image, SCALED_CACHE, box_resample_premultiplied, clear_scaled_cache, invalidate_scaled, invalidate_scaled_prefix};
    use std::sync::Arc;

    /// 构造一张 256×256 的线框圆图标（蓝色 #409EFF，环宽 8px，内部透明），模拟 info_blue。
    fn thin_ring_src() -> Vec<u8> {
        const S: usize = 256;
        let mut p = vec![0u8; S * S * 4];
        let (cx, cy, r_out, r_in) = (128.0f32, 128.0f32, 120.0f32, 112.0f32);
        for y in 0..S {
            for x in 0..S {
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
                if d <= r_out && d >= r_in {
                    let o = (y * S + x) * 4;
                    p[o] = 0x40; p[o + 1] = 0x9E; p[o + 2] = 0xFF; p[o + 3] = 255;
                }
            }
        }
        p
    }

    /// 细线保底：256px 线框圆缩到 14px，关闭保底时线条被摊成半透明（几乎看不见），
    /// 开启后至少留下一圈可见的实心像素，且圆内部透明区不被填实。
    #[test]
    fn thin_line_downsample_keeps_visible_pixels() {
        let src = thin_ring_src();
        let (sw, sh, t) = (256usize, 256usize, 14usize);
        let plain = box_resample_premultiplied(&src, sw, sh, t, t, false);
        let kept = box_resample_premultiplied(&src, sw, sh, t, t, true);
        // 统计可见像素（alpha Channel）；保底为实心线 alpha 的 35%，阈值取保底值以下。
        let visible = |buf: &[u8]| buf.as_chunks::<4>().0.iter().filter(|p| p[3] >= 80).count();
        let v_plain = visible(&plain);
        let v_kept = visible(&kept);
        assert!(v_plain < v_kept, "保底前可见像素 {v_plain} 应少于保底后 {v_kept}");
        assert!(v_kept >= t * 2, "14px 圆环保底后至少一圈可见像素（{v_kept}）");
        // 圆心位于 (7,7)，必须在环内部、保持透明（保底不得把大面积实心区填实）
        let center_alpha = kept[(7 * t + 7) * 4 + 3];
        assert!(center_alpha < 60, "圆心应透明，实际 alpha={center_alpha}");
    }

    /// 带透明的细线图标降采样后，半透明像素的颜色必须仍是线条原色（预乘 R=G=B=A），
    /// 不得被透明像素的黑色 RGB 拉成深灰——旧实现累加直通 RGB 再平均，白色线框缩到 14px
    /// 时边缘像素变成「alpha 不低但 RGB 很暗」的黑灰轮廓（顶栏白色铃铛/人形图标即此表现）。
    #[test]
    fn transparent_thin_line_keeps_its_color_on_downsample() {
        let mut src = thin_ring_src();
        for px in src.as_chunks_mut::<4>().0 {
            if px[3] == 255 {
                px[0] = 255;
                px[1] = 255;
                px[2] = 255;
            }
        }
        let out = box_resample_premultiplied(&src, 256, 256, 14, 14, true);
        let mut checked = 0;
        for p in out.as_chunks::<4>().0 {
            let a = p[3] as i32;
            if a == 0 || a == 255 {
                continue;
            }
            for c in 0..3 {
                assert!(
                    (p[c] as i32 - a).abs() <= 1,
                    "半透明像素应保持线条原色（预乘 RGB=A），实际 rgba={p:?}"
                );
            }
            checked += 1;
        }
        assert!(checked > 0, "14px 线框圆应存在半透明边缘像素");
    }

    /// 不透明照片（alpha 恒 255）在保底开关下输出必须与关闭逐位一致，确保零回归。
    #[test]
    fn thin_line_floor_noop_for_opaque_photo() {
        let (sw, sh, t) = (64usize, 64usize, 16usize);
        let mut photo = vec![0u8; sw * sh * 4];
        for i in 0..(sw * sh) {
            photo[i * 4] = (i % 256) as u8;
            photo[i * 4 + 1] = 128;
            photo[i * 4 + 2] = 64;
            photo[i * 4 + 3] = 255;
        }
        let plain = box_resample_premultiplied(&photo, sw, sh, t, t, false);
        let kept = box_resample_premultiplied(&photo, sw, sh, t, t, true);
        assert_eq!(plain, kept, "不透明图保底开关不得改变任何像素");
    }

    /// 自绘图标入口 [`prefilter_icon`]：源图里落在两个目标像素交界处的 4px 竖线，点采样会
    /// 整条丢掉，面积平均预缩放后相邻两列各分到一半覆盖、仍清晰可见（表格打印机图标
    /// 「出纸口两侧缺失」即点采样丢线的表现）。
    #[test]
    fn prefilter_icon_keeps_lines_that_point_sampling_misses() {
        const S: usize = 256;
        let mut p = vec![0u8; S * S * 4];
        // 竖线位于 x=120..136（256→14 时每目标像素宽 18.3px，它正好骑在第 7 列边界上）
        for y in 0..S {
            for x in 120..136 {
                let o = (y * S + x) * 4;
                p[o] = 255;
                p[o + 1] = 255;
                p[o + 2] = 255;
                p[o + 3] = 255;
            }
        }
        let out = super::prefilter_icon(&p, S, S, 14, 14);
        let col_alpha = |c: usize| (0..14).map(|r| out[(r * 14 + c) * 4 + 3] as u32).sum::<u32>();
        let strongest = (0..14).map(col_alpha).max().unwrap();
        assert!(strongest >= 14 * 60, "竖线所在列应保持可见，实际 alpha 合计 {strongest}");
        // 其余列全透明：线没有糊成一片
        assert_eq!((0..14).map(col_alpha).filter(|v| *v > 0).count(), 2, "只应有相邻两列承载这条线");
    }

    /// 减细：256px、笔画 16px 宽的竖线正好对齐一个目标像素列（x=112..128），缩到 16px 不减细
    /// 时笔画占满 1 像素（alpha=255），减细后每侧收掉 2 个源像素，笔画落到 0.75px（191）。
    #[test]
    fn slimming_makes_bold_strokes_thinner() {
        const S: usize = 256;
        let mut p = vec![0u8; S * S * 4];
        for y in 0..S {
            for x in 112..128 {
                let o = (y * S + x) * 4;
                p[o] = 255;
                p[o + 1] = 255;
                p[o + 2] = 255;
                p[o + 3] = 255;
            }
        }
        let plain = super::resample_icon(&p, S, S, 16, 16, 0, true);
        let slim = super::resample_icon(&p, S, S, 16, 16, 2, true);
        let col_peak = |buf: &[u8]| (0..16).map(|c| (0..16).map(|r| buf[(r * 16 + c) * 4 + 3] as u32).sum::<u32>()).max().unwrap();
        let (a, b) = (col_peak(&plain), col_peak(&slim));
        assert_eq!(a, 16 * 255, "不减细时笔画应占满 1 像素");
        assert!(b < a * 85 / 100 && b > a * 50 / 100, "减细后笔画应变细但仍可见：{a} → {b}");
        // 不透明图 / 大图不减细：`prefilter_icon` 对不透明源逐位等于纯面积平均
        let mut photo = vec![0u8; S * S * 4];
        for i in 0..S * S {
            photo[i * 4..i * 4 + 3].copy_from_slice(&[200, 100, 50]);
            photo[i * 4 + 3] = 255;
        }
        assert_eq!(super::prefilter_icon(&photo, S, S, 16, 16), super::box_resample_premultiplied(&photo, S, S, 16, 16, false));
        // 半径按实际笔画宽度取：16px 宽 → 估得约 16、半径 2；本就纤细的线（4px）不减细。
        assert!((super::estimate_stroke_px(&p, S, S) - 16.0).abs() < 1.5);
        assert_eq!(super::slim_radius(&p, S, S, 16, 16), 2);
        let mut thin = vec![0u8; S * S * 4];
        for y in 0..S {
            for x in 112..116 {
                thin[(y * S + x) * 4 + 3] = 255;
            }
        }
        assert_eq!(super::slim_radius(&thin, S, S, 16, 16), 0, "细线图标不应被减细");
        assert_eq!(super::slim_radius(&p, S, S, 128, 128), 0, "缩小不足 8 倍不减细");
    }

    /// 空串 src 按「未指定图片」处理：`src` 保持 None（不进渲染的 Loading... 分支）、
    /// 不起后台解码线程（不产生 `资源图片加载失败 ''` 告警）。
    #[test]
    fn empty_src_is_treated_as_no_image() {
        let mut img = Image::new(0.0, 0.0, 120.0, 80.0);
        // 直接写字段而非先 set_src 真路径：避开在单测里起后台解码线程。
        img.src = Some("assets/image/huiyu.png".to_string());
        img.set_src("");
        assert_eq!(img.src, None, "绑定回推为空串时应视为无源");
        assert!(!img.load_error);
        assert!(img.decoded.borrow().is_none());

        // 纯空白同义
        let mut blank = Image::new(0.0, 0.0, 120.0, 80.0);
        blank.set_src("  ");
        assert_eq!(blank.src, None);
    }

    /// 缩放缓存的三个失效出口按路径/目录命中，不误伤别的条目；空前缀是安全空操作。
    #[test]
    fn scaled_cache_invalidation_targets_by_path() {
        let put = |path: &str, w: u32, h: u32| {
            SCALED_CACHE.lock().unwrap().insert((path.to_string(), w, h), Arc::new(vec![0u8; (w * h * 4) as usize]));
        };
        put("assets/test_scaled/a.png", 10, 10);
        put("assets/test_scaled/a.png", 20, 20);
        put("assets/test_scaled/b.png", 8, 8);
        put("assets/test_other/c.png", 8, 8);

        assert_eq!(invalidate_scaled("assets/test_scaled/missing.png"), 0, "未缓存过的路径应返回 0");
        assert_eq!(invalidate_scaled("assets/test_scaled/a.png"), 2, "同一路径的两个尺寸应一并摘掉");
        assert_eq!(invalidate_scaled_prefix("assets/test_scaled"), 1, "前缀失效只处理该目录");
        assert_eq!(invalidate_scaled_prefix("  "), 0, "空白前缀应为安全空操作");
        assert_eq!(clear_scaled_cache(), 1, "残留的 assets/test_other 由全清接手");
        assert_eq!(clear_scaled_cache(), 0, "再清一次应为空");
    }

    // ==================== ：缺省占位底色只在位图未就绪时铺 ====================

    use super::{Color, ColorStyle, DecodedImage, Render, Shape};

    /// 形状分类计数的空渲染器：本组测试只关心「画了几笔什么形状」，不校验像素。
    /// 计数用 `AtomicUsize`——[`Render`] 要求 `Send + Sync`，`Cell` 不满足。
    struct ShapeTally {
        rects: std::sync::atomic::AtomicUsize,
        images: std::sync::atomic::AtomicUsize,
        texts: std::sync::atomic::AtomicUsize,
    }

    impl ShapeTally {
        fn new() -> Self {
            use std::sync::atomic::AtomicUsize;
            Self { rects: AtomicUsize::new(0), images: AtomicUsize::new(0), texts: AtomicUsize::new(0) }
        }

        /// `(矩形笔数, 位图笔数, 文本笔数)`
        fn tally(&self) -> (usize, usize, usize) {
            use std::sync::atomic::Ordering::Relaxed;
            (self.rects.load(Relaxed), self.images.load(Relaxed), self.texts.load(Relaxed))
        }
    }

    impl Render for ShapeTally {
        fn draw_shape(&mut self, shape: Shape) {
            use std::sync::atomic::Ordering::Relaxed;
            match shape {
                Shape::Rectangle(_) => { self.rects.fetch_add(1, Relaxed); }
                Shape::Image(_) => { self.images.fetch_add(1, Relaxed); }
                Shape::Text(_) => { self.texts.fetch_add(1, Relaxed); }
                _ => {}
            }
        }
        fn draw_image(&mut self, _data: &[u8], _iw: u32, _ih: u32, _dx: f32, _dy: f32, _dw: f32, _dh: f32) {}
        fn resize(&mut self, _width: u32, _height: u32) {}
        fn set_scale_factor(&mut self, _scale_factor: f32) {}
        fn clear(&mut self) {}
        fn clear_rect(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn flush_shapes(&mut self) {}
        fn get_text_width(&self, text: &str, _font_size: f32) -> f32 {
            text.chars().count() as f32 * 8.0
        }
        fn render_to_buffer(&mut self, _buffer: &mut [u32]) {}
        fn push_clip(&mut self, _x: i32, _y: i32, _width: u32, _height: u32) {}
        fn pop_clip(&mut self) {}
        fn as_any(&self) -> &dyn std::any::Any { self }
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }
        fn save_background(&mut self) {}
        fn restore_background(&mut self) {}
        fn has_saved_background(&self) -> bool { false }
        fn clear_saved_background(&mut self) {}
        fn get_logical_size(&self) -> (f32, f32) { (0.0, 0.0) }
    }

    /// 直接写入 4x4 已解码位图：`src` 保持 None，既不起后台解码线程，也不碰全局缩放缓存。
    /// `ensure_decoded_loaded` 见到 `decoded` 已有值即早退，不会把这行注入覆盖掉。
    fn with_decoded(img: &mut Image) {
        *img.decoded.borrow_mut() = Some(DecodedImage {
            data: Arc::new(vec![255u8; 4 * 4 * 4]),
            width: 4,
            height: 4,
        });
    }

    /// 回归：位图就绪且未声明 `background-color` 时不得再铺那层 `rgb(45,45,50)` 深灰，
    /// 否则圆角切图的直角与 PNG 透明像素都会把灰底渗出来；显式声明的背景与占位底语义各自不变。
    #[test]
    fn decoded_image_does_not_paint_default_backdrop() {
        use crate::component::widget::widget_trait::Widget;

        // 1) 位图就绪 + 未声明背景 ⇒ 零矩形，只有一笔位图（改造前此处必有一笔灰底矩形）
        let mut ready = Image::new(0.0, 0.0, 120.0, 80.0);
        with_decoded(&mut ready);
        let mut tally = ShapeTally::new();
        ready.render(&mut tally);
        assert_eq!(tally.tally(), (0, 1, 0), "位图已就绪且未声明背景时不应铺任何底色矩形");

        // 2) 位图就绪 + 显式声明背景 ⇒ 背景照画，与位图是否就绪无关（业务显式意图优先）
        let mut declared = Image::new(0.0, 0.0, 120.0, 80.0);
        with_decoded(&mut declared);
        declared.background_color = Some(ColorStyle::Color(Color::rgb(255, 0, 0)));
        let mut tally = ShapeTally::new();
        declared.render(&mut tally);
        assert_eq!(tally.tally(), (1, 1, 0), "显式 background-color 必须照画");

        // 3) 无源 ⇒ 占位底仍画一笔，占位语义逐位不变
        let blank = Image::new(0.0, 0.0, 120.0, 80.0);
        let mut tally = ShapeTally::new();
        blank.render(&mut tally);
        assert_eq!(tally.tally(), (1, 0, 0), "无 src 时仍应铺占位底");

        // 4) 有源但尚未解码（缓存未命中）⇒ 占位底 + `Loading...` 文本都保留
        let mut pending = Image::new(0.0, 0.0, 120.0, 80.0);
        pending.src = Some("assets/image/__never_cached__.png".to_string());
        let mut tally = ShapeTally::new();
        pending.render(&mut tally);
        assert_eq!(tally.tally(), (1, 0, 1), "位图未就绪时占位底与 Loading 文本都应保留");

        // 5) 加载失败 ⇒ 占位底 + `Load failed` 文本
        let mut failed = Image::new(0.0, 0.0, 120.0, 80.0);
        failed.src = Some("assets/image/__missing__.png".to_string());
        failed.load_error = true;
        let mut tally = ShapeTally::new();
        failed.render(&mut tally);
        assert_eq!(tally.tally(), (1, 0, 1), "加载失败仍应铺占位底并提示错误");
    }
}
