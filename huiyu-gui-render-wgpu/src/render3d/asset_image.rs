//! 资源图片加载 helper（render3d 贴图/环境纹理专用）
//!
//! 与 core 的 `common::asset_image` 同源：字节获取交给
//! [`huiyu_gui_common::asset::AssetProvider`]（平台无关），本模块只负责用 `image`
//! 解码为 RGBA8 并做全局解码缓存。3D 贴图路径仅被 render3d 消费，与 core 的
//! 2D 图片缓存互不共享（路径通常不重叠；重叠时各自多解一次，代价可忽）。

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use huiyu_gui_common::asset;
use once_cell::sync::Lazy;

/// 全局解码缓存：路径 -> (RGBA 像素 Arc, 宽, 高)。
///
/// 同一贴图被多个实体引用、或反复进出页面触发整树重建时，只真正解码一次；
/// 后续命中仅克隆 `Arc`（零拷贝），避免在 UI 线程重复做整幅 PNG/JPEG 解码。
static DECODE_CACHE: Lazy<Mutex<HashMap<String, (Arc<Vec<u8>>, u32, u32)>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// 解码后的 RGBA 位图（像素数据 + 尺寸）。
///
/// `data` 以 `Arc<Vec<u8>>` 持有，便于渲染侧零拷贝复用。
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
