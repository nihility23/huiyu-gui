//! huiyu-gui-build 库层：跨 crate 共享的**工具链定位**helper。
//!
//! 本 crate 主体是五平台打包 CLI（`cargo hygui`，见 `main.rs`），刻意零外部依赖、仅 std。
//! 但「定位 Android SDK / `adb` 可执行文件」这套候选路径链，既是打包链路的职责，也被
//! 设计器（`huiyu-gui-designer`）的设备工作台在运行期复用。为消除应用侧自造的定位逻辑，
//! 把这一决策集中到框架的构建 crate，双方同源（与 `assets/build_android.ps1` 的 SDK 发现
//! 优先级对齐；后者是跨语言 PowerShell 实现，不在本 Rust helper 收敛范围内）。

use std::path::PathBuf;

/// 开发用回环静态服务器（0.1.8 起经库层导出，供设计器 Web 运行目标复用）。
pub mod serve;

/// 探测 `adb` 可执行文件路径；找不到返回 `None`，由调用方给指引文案。
///
/// 候选 SDK 根（顺序即优先级）：
/// 1. 环境变量 `ANDROID_HOME` / `ANDROID_SDK_ROOT` / `HUIYU_ANDROID_SDK`；
/// 2. Windows：`%LOCALAPPDATA%\Android\Sdk`（Android Studio 默认），以及各盘符根 `X:\Android\Sdk`
///    （用户常把 SDK 放数据盘；不存在的盘符 `is_file()` 快速为 false）；
/// 3. 类 Unix：`$HOME/Android/Sdk`、`/opt/android-sdk`。
///
/// 每个候选根取其下 `platform-tools/adb(.exe)`，返回第一个真实存在的文件。
pub fn resolve_adb() -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT", "HUIYU_ANDROID_SDK"] {
        if let Some(p) = std::env::var_os(var).map(PathBuf::from) {
            roots.push(p);
        }
    }
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            roots.push(PathBuf::from(local).join("Android").join("Sdk"));
        }
        for drive in b'A'..=b'Z' {
            roots.push(PathBuf::from(format!(
                "{}:\\Android\\Sdk",
                (drive as char).to_ascii_uppercase()
            )));
        }
    }
    #[cfg(unix)]
    {
        if let Some(home) = std::env::var_os("HOME") {
            roots.push(PathBuf::from(home).join("Android").join("Sdk"));
        }
        roots.push(PathBuf::from("/opt/android-sdk"));
    }

    let exe = if cfg!(windows) { "adb.exe" } else { "adb" };
    roots
        .into_iter()
        .map(|r| r.join("platform-tools").join(exe))
        .find(|p| p.is_file())
}

/// build.rs 助手：在 Windows/MSVC 下把 crate 目录的 `app.manifest`（Per-Monitor V2 DPI 感知清单）
/// 经 `link.exe` 的清单参数嵌入可执行文件；其他平台 / 非 MSVC 为 no-op。
///
/// 高分屏（尤其多屏不同缩放）下，exe 未声明 PerMonitorV2 时系统只按主屏 DPI 位图缩放、不派发
/// `WM_DPICHANGED`，跨屏界面会整体错乱——故每个桌面 bin 都需烘焙此清单。该判据与
/// `assets/rust-template/build.rs`（工具托管给下游 crate 的模板）逐字同源，避免应用各自手抄漂移。
///
/// 用法（消费方 `build.rs`）：
/// ```ignore
/// fn main() { huiyu_gui_build::embed_windows_dpi_manifest(); }
/// ```
///
/// 注：仅适用于**能声明 build-dependency 的仓内 crate**（如 designer）。脚手架生成的下游独立
/// crate（`cargo install` 场景）拿不到本 lib，仍用自包含的 `rust-template/build.rs` 内联同款逻辑。
pub fn embed_windows_dpi_manifest() {
    println!("cargo:rerun-if-changed=app.manifest");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_os == "windows" && target_env == "msvc" {
        // 运行期 env 指向被构建 crate（非本 lib）的目录，据此定位其 app.manifest。
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let manifest = PathBuf::from(manifest_dir).join("app.manifest");
        // /MANIFESTINPUT 需绝对路径（链接器工作目录为 target/）。
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }
}

/// build.rs 助手：为**本 crate**登记 `app_main!` 用到的自定义 cfg `hygui_embedded_assets`。
///
/// 背景：`app_main!` 是 `#[macro_export]` 宏，宏体展开后的代码属于**应用 crate**，其中的
/// `#[cfg(hygui_embedded_assets)]` 只能匹配应用 crate 自己登记的 cfg（`check-cfg` 不跨 crate 继承）。
/// 未登记时每次构建都吃一条 `unexpected_cfgs` 警告，业务侧无法把 `#![deny(warnings)]` 当门禁。
///
/// 该登记只声明「这个 cfg 名字是预期的」，**不**置位 cfg；置位仍由资源扫描那步完成
/// （见 `assets/rust-template/build.rs`）。因此桌面 crate 即使不做编译期内嵌，也可以无条件调用本函数消警。
///
/// 用法（消费方 `build.rs`，与 [`embed_windows_dpi_manifest`] 并列各调一次）：
/// ```ignore
/// fn main() {
///     huiyu_gui_build::embed_windows_dpi_manifest();
///     huiyu_gui_build::register_embedded_asset_cfg();
/// }
/// ```
///
/// 注：同 [`embed_windows_dpi_manifest`]，只对能声明 build-dependency 的仓内 crate 可用；
/// 脚手架生成的独立 crate 走自包含模板，模板已内联同款 `cargo::rustc-check-cfg` 输出。
pub fn register_embedded_asset_cfg() {
    println!("cargo::rustc-check-cfg=cfg(hygui_embedded_assets)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_adb_returns_none_or_existing_file() {
        // 无 SDK 环境返回 None；若有则必须是真实存在的 adb 文件（不 panic、不返回悬空路径）。
        if let Some(p) = resolve_adb() {
            assert!(p.is_file(), "resolve_adb 返回的路径必须是存在的文件：{}", p.display());
            assert!(p.ends_with("adb.exe") || p.ends_with("adb"));
        }
    }
}
