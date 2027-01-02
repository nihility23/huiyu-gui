//! 资源图片加载 helper
//!
//! 把框架内各处散落的「`image::open(path)` + 可执行文件目录回退」统一收口：
//! 字节获取交给 [`huiyu_gui_common::asset::AssetProvider`]（平台无关），本模块只负责
//! 用 `image` 解码为 RGBA8。桌面默认 `FsAssetProvider` 行为与改造前一致；
//! Web/Android 注入内嵌 provider 后，图片组件无需任何改动即可读内嵌资源。
//!
//! 缓存**以源路径为键、不做新鲜度校验** ⇒ 同名覆盖不会自动显新图。
//! 配套的出口是本模块的 `invalidate` / `invalidate_prefix` / `clear_all`
//! （门面见 `global_api::invalidate_image_cache*`）。

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use huiyu_gui_common::asset;
use once_cell::sync::Lazy;

/// 全局解码缓存：路径 -> (RGBA 像素 Arc, 宽, 高)。
///
/// 同一资源被多个控件引用（如示例页 7 个 `Image` 同用一张 `a.jpg`）、或反复进出
/// 页面触发整树重建时，只真正解码一次；后续命中仅克隆 `Arc`（零拷贝），避免在
/// UI 线程重复做整幅 JPEG/PNG 解码（大图串行解码是进入页面卡顿的主因）。
///
/// 两条与「按路径缓存」同源的约束：
/// 1. 键是**路径串**，不校验 mtime/字节数 ⇒ 同名覆盖永远命中旧图，需显式 [`invalidate`]；
/// 2. 按 RGBA 字节数预算 [`DECODE_CACHE_BUDGET`] 做 FIFO 淘汰 ⇒ 「每次换个临时文件名」
///    这种 cache-buster 用法不会像过去那样把整幅解码位图无界驻留到进程退出。
static DECODE_CACHE: Lazy<Mutex<DecodeCacheStore>> = Lazy::new(|| Mutex::new(DecodeCacheStore::default()));

/// 解码缓存字节预算：一张 2346×1911 的 PNG 解码成 RGBA8 是 17.9 MB（相对文件的 210 KB
/// 放大 85×），64 MB 约容 3~4 张这样的大图；超预算从**最早插入**的一条开始淘汰。
/// 与 `Image` 缩放缓存的 `SCALED_CACHE_BUDGET`（48 MB，按显示尺寸计）同一思路。
/// 单测下压到 3 MB，好让淘汰分支可被小规模断言覆盖。
#[cfg(not(test))]
const DECODE_CACHE_BUDGET: usize = 64 * 1024 * 1024;

/// SVG 光栅化的最小边长（advice §1）。
///
/// 原型图标统一是 `viewBox="0 0 24 24"`，若按原尺寸 24×24 出图，再被 `.ui` 里
/// `width/height: 46px` 放大就会糊（框架的 box 重采样不会补细节）。故按 SVG 自身
/// 宽高等比放大到最长边至少 96px，与 `image.md` 的「96×96 源图」口径对齐；
/// 已有更大尺寸的插画保持自身尺寸不缩。
const SVG_MIN_EDGE: f32 = 96.0;

/// 缓存世代号：任何一次失效都会 +1。
///
/// 用于挡掉「读字节 → 解码 → 回写」期间的竞态：若解码途中发生过失效，说明手里这份字节
/// 可能是文件被覆盖**之前**读到的，于是只把结果回给调用方、**不写进缓存**（下一次加载重读磁盘）。
/// 后台解码线程据此还会再补一次加载，免得界面停在 `Loading...`（见 `image.rs::spawn_background_decode`）。
static CACHE_EPOCH: AtomicU64 = AtomicU64::new(0);

/// [`DECODE_CACHE`] 的存储：map + 插入顺序队列（FIFO 淘汰用）+ 当前占用字节数。
#[derive(Default)]
struct DecodeCacheStore {
    map: HashMap<String, (Arc<Vec<u8>>, u32, u32)>,
    /// 插入顺序队列，超预算时从队首淘汰
    order: VecDeque<String>,
    /// 当前占用字节数（各缓存位图像节数之和）
    total_bytes: usize,
}

impl DecodeCacheStore {
    /// 命中则克隆 `Arc` 返回（零拷贝）。
    fn get(&self, path: &str) -> Option<DecodedRgba> {
        let (data, width, height) = self.map.get(path)?;
        Some(DecodedRgba { data: Arc::clone(data), width: *width, height: *height })
    }

    /// 写入一条解码结果，并按 [`DECODE_CACHE_BUDGET`] 从队首 FIFO 淘汰。
    fn insert(&mut self, path: String, data: Arc<Vec<u8>>, width: u32, height: u32) {
        let bytes = data.len();
        if let Some(old) = self.map.insert(path.clone(), (Arc::clone(&data), width, height)) {
            // 覆盖同键旧值：先扣回旧字节；该键已在 order 里，不重复入队。
            self.total_bytes = self.total_bytes.saturating_sub(old.0.len());
        } else {
            self.order.push_back(path);
        }
        self.total_bytes += bytes;
        while self.total_bytes > DECODE_CACHE_BUDGET {
            match self.order.pop_front() {
                Some(k) => {
                    if let Some(v) = self.map.remove(&k) {
                        self.total_bytes = self.total_bytes.saturating_sub(v.0.len());
                    }
                }
                None => break,
            }
        }
    }

    /// 摘掉满足 `matched` 的全部条目，返回摘掉的条数（同时回退字节计数与队列）。
    fn drop_matching(&mut self, matched: impl Fn(&str) -> bool) -> usize {
        let dead: Vec<String> = self
            .map
            .keys()
            .filter(|k| matched(k))
            .cloned()
            .collect();
        let mut n = 0;
        for k in &dead {
            if let Some(v) = self.map.remove(k) {
                self.total_bytes = self.total_bytes.saturating_sub(v.0.len());
                n += 1;
            }
        }
        if n > 0 {
            self.order.retain(|k| !matched(k));
        }
        n
    }

    /// 已缓存路径清单（排序，供诊断与单测）。
    fn paths(&self) -> Vec<String> {
        let mut v: Vec<String> = self.map.keys().cloned().collect();
        v.sort();
        v
    }
}

/// 已记过一次「失败」告警的资源路径。
///
/// 资源缺失是持续态（绑不到图、路径写错），而渲染与整树重建会反复重试加载，逐次 `warn`
/// 会把日志刷满屏。故同一路径只 `warn` 一次，之后降为 `debug`；**不因此停止重试**，
/// 资源热补后下一次加载依旧成功并进入 [`DECODE_CACHE`]。集合规模受限于不同失败路径数。
/// 失效缓存时一并清掉登记：文件后来又被改坏时，运维应当重新看到一条 `warn`。
static WARNED_PATHS: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));

/// 首次失败记 `warn`、重复失败降为 `debug`（按路径去重）。
fn note_failure(path: &str, kind: &str, error: &str) {
    let first_time = WARNED_PATHS.lock().unwrap().insert(path.to_string());
    if first_time {
        tracing::warn!("资源图片{kind}失败 '{path}': {error}");
    } else {
        tracing::debug!("资源图片{kind}失败 '{path}': {error}");
    }
}

/// 解码后的 RGBA 位图（像素数据 + 尺寸）。
///
/// `data` 以 `Arc<Vec<u8>>` 持有，便于组件在渲染时零拷贝复用。
pub struct DecodedRgba {
    /// RGBA8 像素数据
    pub data: Arc<Vec<u8>>,
    /// 图像宽度（像素）
    pub width: u32,
    /// 图像高度（像素）
    pub height: u32,
}

/// 判断一份资源是否为 SVG：路径后缀 `.svg`，或字节内容去掉 BOM/空白后以 `<svg` / `<?xml` 开头。
///
/// 后者覆盖「内联 `<svg>` 写进 `src`」「资源路径没有后缀」两种用法；只看开头，
/// 避免对整幅位图做全文扫描，也不会把恰好含 `<svg` 字节串的 PNG 误判（PNG 有固定魔数）。
fn is_svg_source(path: &str, bytes: &[u8]) -> bool {
    if path.rsplit('.').next().is_some_and(|ext| ext.eq_ignore_ascii_case("svg")) {
        return true;
    }
    let head = &bytes[..bytes.len().min(256)];
    let s = String::from_utf8_lossy(head);
    let s = s.trim_start_matches('\u{feff}').trim_start();
    s.starts_with("<svg") || s.starts_with("<?xml")
}

/// 把 SVG 字节光栅化为 **非预乘 RGBA8**（advice §1）。
///
/// resvg/tiny-skia 的 `Pixmap` 是预乘 alpha，而本模块对外的 `DecodedRgba` 与
/// `image::load_from_memory(...).to_rgba8()` 一样是**非预乘**；若直接交出去，
/// 半透明描边/抗锯齿边缘会在 `Image::apply_tint` 与缩放重采样处二次乘 alpha 变暗。
/// 故渲染后逐像素做一次 demultiply，保证下游零改动。
fn decode_svg_rgba(bytes: &[u8]) -> Option<(Arc<Vec<u8>>, u32, u32)> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(bytes, &opt).ok()?;
    let size = tree.size();
    let (sw, sh) = (size.width(), size.height());
    if sw <= 0.0 || sh <= 0.0 {
        return None;
    }
    let long = sw.max(sh);
    let k = if long < SVG_MIN_EDGE { SVG_MIN_EDGE / long } else { 1.0 };
    let w = (sw * k).round().max(1.0) as u32;
    let h = (sh * k).round().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(w as f32 / sw, h as f32 / sh),
        &mut pixmap.as_mut(),
    );
    let mut data = pixmap.data().to_vec();
    // 预乘 → 非预乘：alpha==0 保持 RGB 为 0，alpha==255 无需处理，其余按 255/a 还原。
    for px in data.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a == 0 || a == 255 {
            continue;
        }
        let inv = 255.0f32 / a as f32;
        px[0] = (px[0] as f32 * inv).round().min(255.0) as u8;
        px[1] = (px[1] as f32 * inv).round().min(255.0) as u8;
        px[2] = (px[2] as f32 * inv).round().min(255.0) as u8;
    }
    Some((Arc::new(data), w, h))
}

/// 从资源路径加载并解码为 RGBA8；失败返回 `None` 并记日志（同一路径只 `warn` 一次）。
///
/// 命中 `DECODE_CACHE` 时直接复用已解码像素（仅克隆 Arc），跳过文件读取与解码。
///
/// `path` 为 `http(s)://` 时走框架内置 [`http_fetch`](super::http_fetch) 取远端字节（仅原生 target，
/// 明文 `http://`），同样按 URL 为键进 `DECODE_CACHE`；wasm 下远程取图降级为加载失败。
///
/// **空路径（含纯空白）按「未指定图片」静默处理**：绑定字段尚未有值时（如未截屏的
/// `src: {{screenshot_path}}`、无 icon 的按钮）为空是合法状态而非错误，不得向 AssetProvider
/// 发问也不得记日志，否则每帧渲染都会刷一条 `资源图片加载失败 ''`。
pub fn load_rgba(path: &str) -> Option<DecodedRgba> {
    // 先记住世代号：解码途中若有人失效缓存，本次结果就不回写（见 CACHE_EPOCH）。
    let epoch = CACHE_EPOCH.load(Ordering::SeqCst);
    if let Some(hit) = DECODE_CACHE.lock().unwrap().get(path) {
        return Some(hit);
    }
    if path.trim().is_empty() {
        return None;
    }
    // 远程 http(s) 图源：走框架内置的纯 Rust HTTP GET 取字节（原生 target 真取流；wasm 下
    // http_get 恒 Err 降级，远程图请交宿主页面）。刻意绕开 AssetProvider——它只识本地/内嵌
    // 资源，对 `http://…` 必然 miss。取回的原始字节与本地文件同路走下方 SVG/位图解码。
    let bytes = if crate::common::http_fetch::is_remote_url(path) {
        match crate::common::http_fetch::http_get(path) {
            Ok(b) => b,
            Err(e) => {
                note_failure(path, "远程取图", &e);
                return None;
            }
        }
    } else {
        match asset::global_provider().load(path) {
            Ok(b) => b,
            Err(e) => {
                note_failure(path, "加载", &e);
                return None;
            }
        }
    };
    let decoded: Option<(Arc<Vec<u8>>, u32, u32)> = if is_svg_source(path, &bytes) {
        // advice §1：SVG 走 resvg 光栅化，产物与位图同为「非预乘 RGBA8」，
        // 之后 Image / Icon 的缩放、tint、box-shadow 管线完全复用，无需分支。
        if let Some(v) = decode_svg_rgba(&bytes) { Some(v) } else {
            note_failure(path, "SVG 光栅化", "resvg 解析 / 渲染失败");
            return None;
        }
    } else {
        match image::load_from_memory(&bytes) {
            Ok(img) => {
                let rgba = img.to_rgba8();
                let (width, height) = (rgba.width(), rgba.height());
                Some((Arc::new(rgba.into_raw()), width, height))
            }
            Err(e) => {
                note_failure(path, "解码", &e.to_string());
                return None;
            }
        }
    };
    let (data, width, height) = decoded?;
    if CACHE_EPOCH.load(Ordering::SeqCst) == epoch {
        DECODE_CACHE.lock().unwrap().insert(path.to_string(), Arc::clone(&data), width, height);
    } else {
        tracing::debug!("资源图片 '{path}' 解码期间缓存被失效，本次结果不回写缓存");
    }
    Some(DecodedRgba { data, width, height })
}

/// 非阻塞查询全局解码缓存：命中返回像素克隆，未命中直接返回 `None`（绝不触发解码）。
///
/// 供 `Image` 控件的后台异步解码使用——控件渲染时用它拾取后台线程已解码好的位图，
/// 本身不产生任何文件读取 / 解码开销（仅一次锁 + HashMap 查询 + Arc 克隆）。
pub fn peek_rgba(path: &str) -> Option<DecodedRgba> {
    DECODE_CACHE.lock().ok()?.get(path)
}

/// 某路径此刻是否**正在**后台解码（转发 `Image` 控件的去重集合，供失效后补一次加载判定）。
#[cfg(not(target_arch = "wasm32"))]
pub fn is_decoding(path: &str) -> bool {
    crate::component::widget::image::is_decoding_inflight(path)
}

// ==================== 缓存失效出口 ====================

/// 失效**某一路径**的图片缓存：全局解码缓存 + 该路径的缩放位图缓存 + 失败告警去重登记。
///
/// 返回摘掉的条目数（解码缓存 0/1 + 该路径各尺寸的缩放缓存条数）。0 表示两处都没命中过，
/// 属正常情况（该路径从未成功加载过）。
///
/// 用途：文件被**同名覆盖**后必须调一次，否则 `Image { src }` 仍显示旧图——缓存只认路径，
/// 不看 mtime/字节数。业务侧门面是 `global_api::invalidate_image_cache`。
///
/// ⚠ 只清全局两张表，**不动已在屏上的 `Image` 控件**：它们的 `decoded` / `scaled_cache`
/// 是 per-widget 的，需要随后重新 `set_src`（或让 `src: "{{…}}"` 绑定再回推一次）才会取新图。
pub fn invalidate(path: &str) -> usize {
    bump_epoch();
    let decode = DECODE_CACHE.lock().unwrap().drop_matching(|k| k == path);
    drop_warned_matching(|k| k == path);
    decode + crate::component::widget::image::invalidate_scaled(path)
}

/// 失效**某个目录下**的全部图片缓存（前缀按 `/` 归一后比较，`\` 与 `/` 等价）。
///
/// `dir` 尾部分隔符可写可不写；空串/纯空白**不做任何事并返回 0**（要清全部请用 [`clear_all`]，
/// 免得把一次「清整个目录」的意图误写成一次全局清空）。返回摘掉的条目数。
pub fn invalidate_prefix(dir: &str) -> usize {
    if dir.trim().is_empty() {
        tracing::warn!("invalidate_prefix 收到空前缀，已忽略：要清全部请用 clear_all");
        return 0;
    }
    let prefix = normalize_seps(dir);
    bump_epoch();
    let decode = DECODE_CACHE.lock().unwrap().drop_matching(|k| normalize_seps(k).starts_with(&prefix));
    drop_warned_matching(|k| normalize_seps(k).starts_with(&prefix));
    decode + crate::component::widget::image::invalidate_scaled_prefix(dir)
}

/// 清空**全部**图片缓存（解码 + 缩放 + 失败告警登记），返回摘掉的条目数。
///
/// 适合「换皮肤 / 切资源包 / 大批量重写文件」这类一次性动作；单张图请优先 [`invalidate`]。
pub fn clear_all() -> usize {
    bump_epoch();
    let decode = DECODE_CACHE.lock().unwrap().drop_matching(|_| true);
    let warned = WARNED_PATHS.lock().unwrap().len();
    WARNED_PATHS.lock().unwrap().clear();
    decode + crate::component::widget::image::clear_scaled_cache() + warned
}

/// 已缓存的图片路径清单（排序）：诊断 / 单测用，不含失败的告警登记。
pub fn cached_paths() -> Vec<String> {
    DECODE_CACHE.lock().map(|s| s.paths()).unwrap_or_default()
}

/// 解码缓存当前占用字节数：诊断 / 单测用。
pub fn cache_bytes() -> usize {
    DECODE_CACHE.lock().map(|s| s.total_bytes).unwrap_or_default()
}

/// 递增世代号（失效动作的第一步）。
fn bump_epoch() {
    CACHE_EPOCH.fetch_add(1, Ordering::SeqCst);
}

/// 清掉相应的失败告警登记，让「路径后来又被改坏」能重新 `warn` 一次。
fn drop_warned_matching(matched: impl Fn(&str) -> bool) {
    if let Ok(mut set) = WARNED_PATHS.lock() {
        let dead: Vec<String> = set.iter().filter(|k| matched(k)).cloned().collect();
        for k in dead {
            set.remove(&k);
        }
    }
}

/// 分隔符归一（Windows 绝对路径与 DSL 里的 `/` 写法视为同一前缀）。
/// `pub(crate)`：`image.rs` 的缩放缓存前缀失效共用同一口径。
pub(crate) fn normalize_seps(p: &str) -> String {
    p.replace('\\', "/")
}

#[cfg(test)]
include!("../../core_tests/common/asset_image.rs");
