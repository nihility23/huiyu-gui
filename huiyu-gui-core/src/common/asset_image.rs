//! 资源图片加载 helper
//!
//! 把框架内各处散落的「`image::open(path)` + 可执行文件目录回退」统一收口：
//! 字节获取交给 [`huiyu_gui_common::asset::AssetProvider`]（平台无关），本模块只负责
//! 用 `image` 解码为 RGBA8。桌面默认 `FsAssetProvider` 行为与改造前一致；
//! Web/Android 注入内嵌 provider 后，图片组件无需任何改动即可读内嵌资源。

use std::collections::{HashMap, HashSet};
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

/// 已记过一次「失败」告警的资源路径。
///
/// 资源缺失是持续态（绑不到图、路径写错），而渲染与整树重建会反复重试加载，逐次 `warn`
/// 会把日志刷满屏。故同一路径只 `warn` 一次，之后降为 `debug`；**不因此停止重试**，
/// 资源热补后下一次加载依旧成功并进入 [`DECODE_CACHE`]。集合规模受限于不同失败路径数。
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

/// 从资源路径加载并解码为 RGBA8；失败返回 `None` 并记日志（同一路径只 `warn` 一次）。
///
/// 命中 [`DECODE_CACHE`] 时直接复用已解码像素（仅克隆 Arc），跳过文件读取与解码。
///
/// **空路径（含纯空白）按「未指定图片」静默处理**：绑定字段尚未有值时（如未截屏的
/// `src: {{screenshot_path}}`、无 icon 的按钮）为空是合法状态而非错误，不得向 AssetProvider
/// 发问也不得记日志，否则每帧渲染都会刷一条 `资源图片加载失败 ''`。
pub fn load_rgba(path: &str) -> Option<DecodedRgba> {
    if let Some((data, width, height)) = DECODE_CACHE.lock().unwrap().get(path) {
        return Some(DecodedRgba { data: Arc::clone(data), width: *width, height: *height });
    }
    if path.trim().is_empty() {
        return None;
    }
    let bytes = match asset::global_provider().load(path) {
        Ok(b) => b,
        Err(e) => {
            note_failure(path, "加载", &e);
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
            note_failure(path, "解码", &e.to_string());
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

#[cfg(test)]
mod tests {
    use super::*;

    /// 空路径是「未指定图片」的合法状态：静默返回 None，不碰 AssetProvider。
    /// 回归场景：未截屏时 `src: {{screenshot_path}}` 绑到空串，旧实现每帧刷一条
    /// `资源图片加载失败 ''` 告警。
    #[test]
    fn empty_path_returns_none_without_touching_provider() {
        for p in ["", "   ", "\t\n"] {
            assert!(load_rgba(p).is_none(), "空路径 {p:?} 应返回 None");
            assert!(peek_rgba(p).is_none());
        }
        // 未因空路径记过失败告警（去重集合里不应出现空串）
        assert!(!WARNED_PATHS.lock().unwrap().contains(""));
    }

    /// 同一路径的重复失败只告警一次：第二次应落进 debug 分支（即集合已含该路径）。
    #[test]
    fn repeated_failure_is_deduplicated() {
        let missing = "__huiyu_test_missing_asset__.png";
        assert!(load_rgba(missing).is_none());
        let set = WARNED_PATHS.lock().unwrap();
        assert!(set.contains(missing), "首次失败应登记路径以供后续去重");
    }
}
