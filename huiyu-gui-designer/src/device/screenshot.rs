//! F4 设备截屏预览（M9·F 设备工作台）。
//!
//! `adb exec-out screencap -p` 取 PNG 字节 → 落**唯一命名**临时文件 → 视图帧 tick 取回路径写
//! `Image.src` 绑定字段等比缩显。唯一命名是硬要求：框架 `Image` 的全局解码缓存 [`DECODE_CACHE`]
//! 以「路径」为键，若复用同名文件，第二次截屏会命中旧位图缓存显示上一帧——每次换名即天然穿透。
//!
//! 采集在后台线程跑（约定同 [`crate::device::logcat`]：绝不在 UI 回调里同步阻塞），UI 只读回投结果。
//! 轮询开关由视图侧按帧 tick 节流（≥1s 一跳），本模块只提供「请求一次 + 取回待显示路径」原语。

use std::path::PathBuf;
use std::sync::Mutex;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use super::adb;

/// 待回投的截屏文件路径（采集线程写、tick 取走后清空）。
static PENDING: Mutex<Option<String>> = Mutex::new(None);

/// 请求一次截屏：后台线程跑 `exec-out screencap -p`，成功写唯一命名临时 PNG 并置待回投位。
/// 立即返回；结果经 [`take_pending`] 在帧边界取回。`tag` 仅用于失败留痕文案（可空）。
pub fn request_capture(adb: PathBuf, serial: String) {
    thread::spawn(move || match adb::screencap(&adb, &serial) {
        Ok(bytes) if bytes.len() > 8 && &bytes[1..4] == b"PNG" => {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!("hygui_shot_{nanos}.png"));
            if std::fs::write(&path, &bytes).is_ok() {
                if let Ok(mut g) = PENDING.lock() {
                    *g = Some(path.to_string_lossy().to_string());
                }
            }
        }
        _ => {}
    });
}

/// 取回待显示截屏路径（无新图返回 `None`，取后清空）。
pub fn take_pending() -> Option<String> {
    PENDING.lock().ok().and_then(|mut g| g.take())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_pending_roundtrip_is_consumable() {
        // 无图时 None；写入一次后取回即清空（消费式），再取为 None。
        if let Ok(mut g) = PENDING.lock() {
            *g = None;
        }
        assert!(take_pending().is_none());
        if let Ok(mut g) = PENDING.lock() {
            *g = Some("C:/tmp/hygui_shot_1.png".to_string());
        }
        assert_eq!(take_pending().as_deref(), Some("C:/tmp/hygui_shot_1.png"));
        assert!(take_pending().is_none());
    }
}
