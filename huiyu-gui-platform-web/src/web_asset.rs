//! Web 宿主页预取资源的接驳层（[`PrefetchAssetProvider`]）。
//!
//! 字体是本项目 wasm 体积的绝对大头（一份 msyh.ttc 近 19MB，内嵌后 `*_bg.wasm` 达 26.7MB），
//! 首屏「下载 wasm」成了最大瓶颈。改造分两半：
//! - **打包侧**：`build.rs`（Web 目标）不再将字体 `include_bytes!` 进 wasm；构建工具
//!   （huiyu-gui-build 的 `stage_web_fonts`）把字体按 `assets/…` 原相对路径拷到产物目录，
//!   并生成清单 `assets/hygui-assets.json`；
//! - **宿主侧**：`index.html` 在 `await init()` **之前**按清单 fetch 全部资源字节，存进
//!   `window.__hyguiAssets` 并暴露取数函数 `window.hyguiGetAsset(path)`。
//!
//! 本层负责 Rust 这头的最后一公里：wasm 里字体必须在首个 `TinySkiaRender` 构造时
//! **同步**可得（`font_util::load_msyh_font` 无异步上下文），故取数函数必须是同步的——
//! 字节已在 JS 内存里，Rust 只做一次 `to_vec` 拷贝。
//!
//! **取完即释**：宿主页表项里那份约 19MB 的 `Uint8Array` 若一直留着，会与
//! fontdb 自持的 owned 字节形成「JS 1 份 + fontdb N 份（N=窗口数）」的稳态驻留。本层在
//! 首次取回后即调宿主 `window.hyguiReleaseAsset(path)` 删除表项，并在进程内留一份 memo
//! 供后续窗口/渲染器复用——既避免二次取数落空，也使稳态降为「memo 1 份 + fontdb N 份」。
//!
//! **字体缺失预检**：宿主页清单为空或候选字体全 miss 时，本层在装配后立即向
//! 浏览器 console 打出含清单内容与候选路径的诊断，先于 cosmic-text 的
//! `no default font found` panic。预检发生在 `start()` 之前，那时 console 桥可能还没装上，
//! 故这里不走 tracing，直接写 `web_sys::console`；桥装好之后的 tracing 输出见 `web_log.rs`。
//!
//! 装配顺序（`app_main!` 的 wasm 入口）：先 `__hygui_install_embedded_assets()` 装入
//! 内嵌表（图片等小资源），再 [`install_prefetched_assets`] 把它包一层——查找顺序变为
//! 动态资源表 → 宿主页预取表 → 内嵌表，任一层缺失都只降级不报错，兼容
//! 「宿主页未预取」（如直接用 wasm-pack 产物自写页面）的部署形态。

use huiyu_gui_common::asset::AssetProvider;
use huiyu_gui_common::util::font_util::{FONT_CANDIDATE_PATHS, font_storage_matches};
use js_sys::{Reflect, Uint8Array};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use wasm_bindgen::{JsCast, JsValue};

/// 宿主页预取表的取数函数名（与 web 宿主页模板约定同名）。
const GETTER: &str = "hyguiGetAsset";

/// 宿主页释放函数名：删除预取表项，让那份字节可被 GC 回收（模板未实现时忽略）。
const RELEASER: &str = "hyguiReleaseAsset";

/// 宿主页预取表本身（用于预检时列出清单内容）。
const MANIFEST_GLOBAL: &str = "__hyguiAssets";

/// 从宿主页取数的累计次数（验收探针：多窗口场景应恒为 1）。
static JS_FETCHES: AtomicUsize = AtomicUsize::new(0);

/// 迄今从宿主页实际取回资源的份数。
///
/// 正常多窗口场景应是 1（首窗取字体后宿主表项已被释放，后续窗口走 memo）；
/// 大于 1 说明宿主页没有实现 `hyguiReleaseAsset`（旧模板），JS 侧那份并未回收。
pub fn js_fetch_count() -> usize {
    JS_FETCHES.load(Ordering::Relaxed)
}

/// 取宿主页全局函数（`window.<name>`）；未定义该函数时返回 `None`。
///
/// 走 `Reflect` 而非硬绑定：若部署侧没有该函数（自写宿主页），这里只会拿到 `undefined`
/// 后优雅退化，而不会在 wasm 链接期留下缺失导入（那会让整个模块实例化失败）。
fn global_fn(name: &str) -> Option<js_sys::Function> {
    let f = Reflect::get(&js_sys::global(), &JsValue::from_str(name)).ok()?;
    if !f.is_function() {
        return None;
    }
    Some(f.unchecked_ref::<js_sys::Function>().clone())
}

/// 调宿主页 `window.<name>(path)`，返回其 JS 值；函数缺失或返回 null/undefined 时为 `None`。
fn call_asset_fn(name: &str, path: &str) -> Option<JsValue> {
    let f = global_fn(name)?;
    let value = f
        .call1(&js_sys::global(), &JsValue::from_str(path))
        .ok()?;
    if value.is_undefined() || value.is_null() {
        return None;
    }
    Some(value)
}

/// 调宿主页 `window.hyguiGetAsset(path)`。
fn get_asset(path: &str) -> Option<JsValue> {
    call_asset_fn(GETTER, path)
}

/// 通知宿主页释放已取走的表项（失败/未实现均静默：正确性不依赖它，只影响 JS 堆回收）。
fn release_asset(path: &str) {
    let _ = call_asset_fn(RELEASER, path);
}

/// 列出宿主页预取表当前键（`window.__hyguiAssets` 的属性名）；表不存在时返回空。
fn prefetched_keys() -> Vec<String> {
    let Some(obj) = Reflect::get(&js_sys::global(), &JsValue::from_str(MANIFEST_GLOBAL)).ok() else {
        return Vec::new();
    };
    if !obj.is_object() {
        return Vec::new();
    }
    let Ok(keys) = Reflect::own_keys(&obj) else {
        return Vec::new();
    };
    keys.iter().filter_map(|v| v.as_string()).collect()
}

/// 字体资源预检——在首个渲染器构造（cosmic-text shaping）之前，把「宿主页
/// 没给字体」这一真实原因说清楚。
///
/// 触发条件：取数函数缺失（自写宿主页未接契约），或清单为空，或清单里没有任何候选字体
/// （含其压缩存储形式 `.br` / `.gz`）。
fn preflight_fonts() {
    let keys = prefetched_keys();
    let host_ready = global_fn(GETTER).is_some();
    // 压缩字体（候选路径 + `.br` / `.gz`）与原始文件同等有效：判据与字体加载同源
    // （`font_util::font_storage_variants`），不能只认原始路径否则误报缺失。
    let hit = FONT_CANDIDATE_PATHS
        .iter()
        .any(|p| keys.iter().any(|k| font_storage_matches(p, k)));
    if host_ready && hit {
        return;
    }
    let msg = if keys.is_empty() {
        format!(
            "[huiyu-gui] Web 字体资源缺失：宿主页预取表为空（或取数函数 window.{GETTER} 未定义）。\
             候选路径 {FONT_CANDIDATE_PATHS:?}（或其 .br/.gz 压缩形式）；请用 `cargo hygui web` 打包，并把 \
             target/web/<crate>/ 整个目录（index.html + assets/fonts/ + assets/hygui-assets.json）\
             作为静态服务根。字体未内嵌进 .wasm，缺失时文本 shaping 会 panic（no default font found）。"
        )
    } else {
        format!(
            "[huiyu-gui] Web 字体资源缺失：预取清单 {} 项 {keys:?} 中没有候选字体 \
             {FONT_CANDIDATE_PATHS:?}（或其 .br/.gz 压缩形式）；请确认 assets/fonts/ 随产物分发且 \
             assets/hygui-assets.json 列出了它。",
            keys.len()
        )
    };
    web_sys::console::error_1(&JsValue::from_str(&msg));
}

/// 包装一层「宿主页预取表」的资源提供者。
///
/// `inner` 为装配前的全局提供者（Web 上即 `EmbeddedAssetProvider`）；预取表未命中时委托它，
/// 使图片等内嵌资源路径保持原样。
pub struct PrefetchAssetProvider {
    inner: Arc<dyn AssetProvider>,
    /// 已从宿主页取回的资源字节（目前即字体）。宿主页那份在取回后即被释放，
    /// 后续窗口构造渲染器时从这里克隆，避免二次向 JS 取数落空。
    memo: Mutex<HashMap<String, Vec<u8>>>,
}

impl PrefetchAssetProvider {
    pub fn new(inner: Arc<dyn AssetProvider>) -> Self {
        Self {
            inner,
            memo: Mutex::new(HashMap::new()),
        }
    }
}

impl AssetProvider for PrefetchAssetProvider {
    fn load(&self, path: &str) -> Result<Vec<u8>, String> {
        // 先问内嵌表：命中即返回，避免为已在 wasm 里的小资源做一次无谓的 JS 查找。
        if let Ok(bytes) = self.inner.load(path) {
            return Ok(bytes);
        }
        // 取过的资源：宿主表项已释放，从进程内 memo 复用（多窗口字体属此路径）。
        if let Some(bytes) = self
            .memo
            .lock()
            .expect("prefetch memo poisoned")
            .get(path)
        {
            return Ok(bytes.clone());
        }
        if let Some(value) = get_asset(path) {
            let Some(js) = value.dyn_ref::<Uint8Array>() else {
                return Err(format!("prefetched asset has unexpected type: {path}"));
            };
            let bytes = js.to_vec();
            let nth = JS_FETCHES.fetch_add(1, Ordering::Relaxed) + 1;
            if nth > 1 {
                // 正常路径下第二轮起应命中 memo；仍能取到说明宿主页没执行 release
                // （旧模板/自写页面），那份 JS 字节会继续驻留， 的内存收益不成立。
                web_sys::console::warn_1(&JsValue::from_str(&format!(
                    "[huiyu-gui] 第 {nth} 次从宿主页预取表取数（{path}）：memo 未命中。\
                     宿主页可能未实现 window.{RELEASER} 或表项被重复写入。"
                )));
            }
            self.memo
                .lock()
                .expect("prefetch memo poisoned")
                .insert(path.to_string(), bytes.clone());
            // 取完即释：删掉宿主页那份（约 19MB 的字体不再永久驻留 JS 堆）。
            release_asset(path);
            return Ok(bytes);
        }
        Err(format!("asset not found (embedded/prefetch): {path}"))
    }

    fn exists(&self, path: &str) -> bool {
        self.inner.exists(path)
            || self
                .memo
                .lock()
                .map(|m| m.contains_key(path))
                .unwrap_or(false)
            || get_asset(path).is_some()
    }
}

/// 把全局资源提供者包上一层宿主页预取表（仅 Web 入口调用；须在安装内嵌表之后）。
pub fn install_prefetched_assets() {
    let inner = huiyu_gui_common::asset::global_provider();
    huiyu_gui_common::asset::set_provider(Arc::new(PrefetchAssetProvider::new(inner)));
    // W3：装配完立即预检字体（不阻塞启动，只为把 panic 的真实原因提前打出来）。
    preflight_fonts();
}
