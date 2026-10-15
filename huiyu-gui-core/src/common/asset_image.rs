//! 资源图片加载 helper
//!
//! 把框架内各处散落的「`image::open(path)` + 可执行文件目录回退」统一收口：
//! 字节获取交给 [`huiyu_gui_common::asset::AssetProvider`]（平台无关），本模块只负责
//! 用 `image` 解码为 RGBA8。桌面默认 `FsAssetProvider` 行为与改造前一致；
//! Web/Android 注入内嵌 provider 后，图片组件无需任何改动即可读内嵌资源。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use huiyu_gui_common::asset;
use once_cell::sync::Lazy;

/// 全局解码缓存：路径 -> (RGBA 像素 Arc, 宽, 高)。
///
/// 同一资源被多个控件引用（如示例页 7 个 `Image` 同用一张 `a.jpg`）、或反复进出
/// 页面触发整树重建时，只真正解码一次；后续命中仅克隆 `Arc`（零拷贝），避免在
/// UI 线程重复做整幅 JPEG/PNG 解码（大图串行解码是进入页面卡顿的主因）。
static DECODE_CACHE: Lazy<Mutex<HashMap<String, (Arc<Vec<u8>>, u32, u32)>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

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

/// 从资源路径加载并解码为 RGBA8；失败返回 `None` 并记 `warn` 日志。
///
/// 命中 [`DECODE_CACHE`] 时直接复用已解码像素（仅克隆 Arc），跳过文件读取与解码。
pub fn load_rgba(path: &str) -> Option<DecodedRgba> {
    if let Some((data, width, height)) = DECODE_CACHE.lock().unwrap().get(path) {
        return Some(DecodedRgba { data: Arc::clone(data), width: *width, height: *height });
    }
    let bytes = match asset::global_provider().load(path) {
        Ok(b) => b,
        Err(e) => {
            tracing::warn!("资源图片加载失败 '{}': {}", path, e);
            return None;
        }
    };
    match image::load_from_memory(&bytes) {
        Ok(img) => {
            let rgba = img.to_rgba8();
            let (width, height) = (rgba.width(), rgba.height());
            let data = Arc::new(rgba.into_raw());
            DECODE_CACHE
                .lock()
                .unwrap()
                .insert(path.to_string(), (Arc::clone(&data), width, height));
            Some(DecodedRgba { data, width, height })
        }
        Err(e) => {
            tracing::warn!("资源图片解码失败 '{}': {}", path, e);
            None
        }
    }
}

/// 非阻塞查询全局解码缓存：命中返回像素克隆，未命中直接返回 `None`（绝不触发解码）。
///
/// 供 `Image` 控件的后台异步解码使用——控件渲染时用它拾取后台线程已解码好的位图，
/// 本身不产生任何文件读取 / 解码开销（仅一次锁 + HashMap 查询 + Arc 克隆）。
pub fn peek_rgba(path: &str) -> Option<DecodedRgba> {
    let cache = DECODE_CACHE.lock().ok()?;
    cache.get(path).map(|(data, width, height)| DecodedRgba {
        data: Arc::clone(data),
        width: *width,
        height: *height,
    })
}
