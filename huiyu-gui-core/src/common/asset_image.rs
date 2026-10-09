//! 资源图片加载 helper
//!
//! 把框架内各处散落的「`image::open(path)` + 可执行文件目录回退」统一收口：
//! 字节获取交给 [`huiyu_gui_common::asset::AssetProvider`]（平台无关），本模块只负责
//! 用 `image` 解码为 RGBA8。桌面默认 `FsAssetProvider` 行为与改造前一致；
//! Web/Android 注入内嵌 provider 后，图片组件无需任何改动即可读内嵌资源。

use std::sync::Arc;
use huiyu_gui_common::asset;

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
pub fn load_rgba(path: &str) -> Option<DecodedRgba> {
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
            Some(DecodedRgba { data: Arc::new(rgba.into_raw()), width, height })
        }
        Err(e) => {
            tracing::warn!("资源图片解码失败 '{}': {}", path, e);
            None
        }
    }
}
