//! 构建脚本（由 huiyu-gui-build 托管生成：`cargo hygui init` 或任一平台打包时，缺失才补齐）。
//!
//! 作用：在 Windows/MSVC 下把同目录的 `app.manifest` 嵌入可执行文件。manifest 声明
//! Per-Monitor V2 DPI 感知，由 OS 加载器在进程启动前生效，是高分屏（尤其多屏不同缩放）
//! 下避免系统位图拉伸导致文字发虚的最可靠手段。其他平台 / 非 MSVC 环境不做任何处理。
//!
//! 本文件与 `app.manifest` 属「工具托管生成物」：如需定制（追加 DLL 依赖、改用
//! requireAdministrator 等），直接改 crate 目录里的副本即可——工具只补不覆盖，
//! 代价是该副本不再跟随模板升级。事实源见 `huiyu-gui-build/assets/rust-template/`。

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    println!("cargo:rerun-if-changed=app.manifest");

    if target_os == "windows" && target_env == "msvc" {
        let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("app.manifest");
        // 通过 link.exe 的清单参数嵌入。/MANIFESTINPUT 需绝对路径（链接器工作目录为 target/）。
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }
}
