//! 文件系统通用文本读取工具。
//!
//! 收敛应用层反复手写的「读文本文件 + 体积守卫 + 二进制兜底」样板（如 designer
//! `project.rs::read_text_file`）。纯 `std::fs` 实现，跨平台安全。

use std::path::Path;

/// 文本读取体积上限（2MB）：超过则返回占位说明而非全文，避免把超大文件灌进编辑器/UI 卡顿。
const MAX_TEXT_BYTES: u64 = 2 * 1024 * 1024;

/// 读取文本文件内容；超大文件（[`MAX_TEXT_BYTES`] 以上）/读取失败/非法 UTF-8
/// 均返回可读的占位说明而非 panic 或乱码，便于直接投给 UI 展示。
pub fn read_text_file(path: &str) -> String {
    let p = Path::new(path);
    match std::fs::metadata(p) {
        Ok(md) if md.len() > MAX_TEXT_BYTES => {
            return format!("（文件过大：{} 字节，未在编辑器中加载）", md.len());
        }
        Err(e) => return format!("（读取失败：{}）", e),
        _ => {}
    }
    match std::fs::read_to_string(p) {
        Ok(s) => s,
        Err(_) => "（二进制或非法 UTF-8，无法作为文本打开）".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_returns_readable_note() {
        let text = read_text_file("__definitely_not_exist_hygui__.rs");
        assert!(text.contains("读取失败"), "缺文件应返回可读说明而非 panic");
    }

    #[test]
    fn reads_existing_text() {
        // 读取本 crate 内一定存在的 Cargo.toml（经 CARGO_MANIFEST_DIR 定位，与运行 cwd 无关）。
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let text = read_text_file(&path.to_string_lossy());
        assert!(text.contains("huiyu-gui-common"), "应能读回 crate 清单文件");
    }
}
