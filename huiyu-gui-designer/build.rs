//! 设计器构建脚本：**仅**在 Windows/MSVC 下把同目录 `app.manifest`（Per-Monitor V2 DPI 感知）
//! 嵌入可执行文件。
//!
//! 设计器是纯桌面 bin，资源走运行期 `FsAssetProvider`，不需要 example 那套编译期资源内嵌，
//! 但**仍然需要 DPI 清单**：Windows 上若 exe 未声明 PerMonitorV2，系统只按主屏 DPI 位图缩放，
//! 多屏不同缩放（主屏 200% + 扩展屏 100%）下把窗口拖到另一块屏时 OS 不派发 WM_DPICHANGED，
//! winit 拿到的 scale_factor 恒为主屏值，据此渲染的界面在 100% 屏上被放大约 2 倍且永不重排
//! （即「拖到扩展屏后按钮变得很大」）。故此处单独烘焙 DPI 清单，与 example 同源。
//! 其他平台 / 非 MSVC 不处理。

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=app.manifest");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_os == "windows" && target_env == "msvc" {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("app.manifest");
        // 通过 link.exe 的清单参数嵌入。/MANIFESTINPUT 需绝对路径（链接器工作目录为 target/）。
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }
}
