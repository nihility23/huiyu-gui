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
//! 装配顺序（`app_main!` 的 wasm 入口）：先 `__hygui_install_embedded_assets()` 装入
//! 内嵌表（图片等小资源），再 [`install_prefetched_assets`] 把它包一层——查找顺序变为
//! 动态资源表 → 宿主页预取表 → 内嵌表，任一层缺失都只降级不报错，兼容
//! 「宿主页未预取」（如直接用 wasm-pack 产物自写页面）的部署形态。

use huiyu_gui_common::asset::AssetProvider;
use js_sys::{Reflect, Uint8Array};
use std::sync::Arc;
use wasm_bindgen::{JsCast, JsValue};

/// 宿主页预取表的取数函数名（与 web 宿主页模板约定同名）。
const GETTER: &str = "hyguiGetAsset";

/// 调宿主页 `window.hyguiGetAsset(path)`，返回其 JS 值；未定义该函数/未预取该路径时为 `None`。
///
/// 走 `Reflect` 而非硬绑定：若部署侧没有该函数（自写宿主页），这里只会拿到 `undefined`
/// 后优雅退化，而不会在 wasm 链接期留下缺失导入（那会让整个模块实例化失败）。
fn get_asset(path: &str) -> Option<JsValue> {
    let getter = Reflect::get(&js_sys::global(), &JsValue::from_str(GETTER)).ok()?;
    if !getter.is_function() {
        return None;
    }
    let value = getter
        .unchecked_ref::<js_sys::Function>()
        .call1(&js_sys::global(), &JsValue::from_str(path))
        .ok()?;
    if value.is_undefined() || value.is_null() {
        return None;
    }
    Some(value)
}

/// 包装一层「宿主页预取表」的资源提供者。
///
/// `inner` 为装配前的全局提供者（Web 上即 `EmbeddedAssetProvider`）；预取表未命中时委托它，
/// 使图片等内嵌资源路径保持原样。
pub struct PrefetchAssetProvider {
    inner: Arc<dyn AssetProvider>,
}

impl PrefetchAssetProvider {
    pub fn new(inner: Arc<dyn AssetProvider>) -> Self {
        Self { inner }
    }
}

impl AssetProvider for PrefetchAssetProvider {
    fn load(&self, path: &str) -> Result<Vec<u8>, String> {
        // 先问内嵌表：命中即返回，避免为已在 wasm 里的小资源做一次无谓的 JS 查找。
        if let Ok(bytes) = self.inner.load(path) {
            return Ok(bytes);
        }
        if let Some(value) = get_asset(path) {
            if let Some(bytes) = value.dyn_ref::<Uint8Array>() {
                return Ok(bytes.to_vec());
            }
            return Err(format!("prefetched asset has unexpected type: {path}"));
        }
        Err(format!("asset not found (embedded/prefetch): {path}"))
    }

    fn exists(&self, path: &str) -> bool {
        self.inner.exists(path) || get_asset(path).is_some()
    }
}

/// 把全局资源提供者包上一层宿主页预取表（仅 Web 入口调用；须在安装内嵌表之后）。
pub fn install_prefetched_assets() {
    let inner = huiyu_gui_common::asset::global_provider();
    huiyu_gui_common::asset::set_provider(Arc::new(PrefetchAssetProvider::new(inner)));
}
