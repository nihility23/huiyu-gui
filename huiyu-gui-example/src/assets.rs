//! 编译期内嵌资源装配（Web / Android 共用）。
//!
//! 浏览器与 Android native-activity 环境都没有可依赖的工作目录文件系统，文本渲染所需的
//! 字体与示例图片须在编译期以 `include_bytes!` 内嵌（`.ui` 内容已由 `#[view]` 宏内嵌，
//! 故运行期完全不依赖磁盘）。桌面走 `FsAssetProvider`，不需要本模块。
//!
//! ⚠ 体积提示：为让中文文本可见，这里内嵌了完整 `msyh.ttc`（约 19MB）。生产环境应替换为
//!   按实际用到的字符裁剪的子集字体（如 `fonttools subset`）。

use std::collections::HashMap;
use std::sync::Arc;

use huiyu_gui_common::asset::{set_provider, EmbeddedAssetProvider};

// 编译期内嵌资源（路径相对本文件：src/../../assets 即仓库根 assets/）。
static FONT_MSYH: &[u8] = include_bytes!("../../assets/fonts/msyh.ttc");
static IMG_A: &[u8] = include_bytes!("../../assets/image/a.jpg");
static IMG_B: &[u8] = include_bytes!("../../assets/image/b.png");
static IMG_EDIT_BOLD: &[u8] = include_bytes!("../../assets/image/edit-bold2-fill.png");
static IMG_FOLDER: &[u8] = include_bytes!("../../assets/image/folder-fill.png");
static IMG_TOOL: &[u8] = include_bytes!("../../assets/image/tool-fill.png");
static IMG_YINGWU: &[u8] = include_bytes!("../../assets/image/yingwu.png");

/// 注册内嵌资源提供者：键为框架内使用的资源路径（与桌面 FsAssetProvider 一致）。
pub fn install_embedded_assets() {
    let mut entries: HashMap<String, &'static [u8]> = HashMap::new();
    entries.insert("assets/fonts/msyh.ttc".to_string(), FONT_MSYH);
    entries.insert("assets/image/a.jpg".to_string(), IMG_A);
    entries.insert("assets/image/b.png".to_string(), IMG_B);
    entries.insert("assets/image/edit-bold2-fill.png".to_string(), IMG_EDIT_BOLD);
    entries.insert("assets/image/folder-fill.png".to_string(), IMG_FOLDER);
    entries.insert("assets/image/tool-fill.png".to_string(), IMG_TOOL);
    entries.insert("assets/image/yingwu.png".to_string(), IMG_YINGWU);
    set_provider(Arc::new(EmbeddedAssetProvider::new(entries)));
}
