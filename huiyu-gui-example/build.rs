//! 构建脚本（由 huiyu-gui-build 托管生成：`cargo hygui init` 或任一平台打包时，缺失才补齐）。
//!
//! 承担两件事：
//! 1. **Windows DPI 清单**：在 Windows/MSVC 下把同目录的 `app.manifest` 嵌入可执行文件。
//!    manifest 声明 Per-Monitor V2 DPI 感知，由 OS 加载器在进程启动前生效，是高分屏（尤其
//!    多屏不同缩放）下避免系统位图拉伸导致文字发虚的最可靠手段。其他平台 / 非 MSVC 不处理。
//! 2. **编译期资源内嵌（仅 Web/Android）**：浏览器与 Android native-activity 无可靠工作目录
//!    文件系统，图片须在编译期以 `include_bytes!` 内嵌。本脚本扫描 `<crate>/assets`
//!    （资源随 crate 归档，与 `#[view]` 宏的 crate 内 assets 回退同一约定），把命中的二进制资源生成到 `$OUT_DIR/hygui_assets.rs`
//!    （定义 `__hygui_install_embedded_assets`），并置 `cfg(hygui_embedded_assets)` 供
//!    `app_main!` 自动 include 接线。桌面走运行期 `FsAssetProvider`，不生成、不置 cfg。
//!    `.ui` 已由 `#[view]` 宏单独烤入，此处按扩展名白名单排除（同时排除视频等大文件）。
//!    **字体除外（仅 Web）**：一份 msyh.ttc 近 19MB，内嵌后 wasm 达 26.7MB，首屏下载成了
//!    最大瓶颈；改由打包工具随产物分发、宿主页启动前 fetch（见 huiyu-gui-build 的
//!    `stage_web_fonts` 与 web 宿主页模板）。Android 无同源静态服务器可用，仍内嵌。
//!
//! 本文件与 `app.manifest` 属「工具托管生成物」：如需定制，直接改 crate 目录里的副本即可——
//! 工具只补不覆盖，代价是该副本不再跟随模板升级。事实源见 `huiyu-gui-build/assets/rust-template/`。

use std::fs;
use std::path::{Path, PathBuf};

/// 允许内嵌的资源扩展名白名单（字体 + 图片，小写）。
/// 排除 `.ui`（已由 `#[view]` 宏内嵌）与视频等大体积媒体，避免 wasm/so 体积失控。
fn is_embeddable(ext: &str) -> bool {
    matches!(
        ext,
        "ttf" | "otf" | "ttc" | "otc" | "woff" | "woff2"
            | "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico"
    )
}

/// 字体类扩展名（小写）。Web 不内嵌（改运行期 fetch，理由见文件头注）；
/// 该判据与 huiyu-gui-build 的 `stage_web_fonts` 同源——这边不内嵌的，那边就必须分发。
fn is_font_ext(ext: &str) -> bool {
    matches!(ext, "ttf" | "otf" | "ttc" | "otc" | "woff" | "woff2")
}

/// 递归收集 `dir` 下命中白名单的文件，产出 (内嵌键 "assets/<相对路径>", 绝对路径)。
/// `embed_fonts` = false 时跳过字体（仅 Web：字体随产物分发，由宿主页预取）。
fn collect(assets_root: &Path, dir: &Path, embed_fonts: bool, out: &mut Vec<(String, String)>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(assets_root, &path, embed_fonts, out);
        } else if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            let ext = ext.to_ascii_lowercase();
            if is_embeddable(&ext) && !(is_font_ext(&ext) && !embed_fonts) {
                if let Ok(rel) = path.strip_prefix(assets_root) {
                    let rel = rel.to_string_lossy().replace('\\', "/");
                    let key = format!("assets/{rel}");
                    let abs = path.to_string_lossy().replace('\\', "/");
                    out.push((key, abs));
                }
            }
        }
    }
}

/// Web/Android：扫描 assets/ 生成 `$OUT_DIR/hygui_assets.rs` 资源表并置 cfg。
fn emit_embedded_assets(embed_fonts: bool) {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // 资源随 crate 归档：<crate>/assets（image/fonts/video 与 ui 同在；.ui 由 #[view] 宏另行烤入，此处白名单排除）。
    let assets_root = manifest_dir.join("assets");
    // 资源目录整体作为变更依赖：增删改任一资源都触发重跑（顺带解决改资源不重编的老坑）。
    println!("cargo:rerun-if-changed={}", assets_root.display());
    if !assets_root.is_dir() {
        return;
    }

    let mut files = Vec::new();
    collect(&assets_root, &assets_root, embed_fonts, &mut files);
    files.sort(); // 稳定输出，避免无谓的抖动重编

    let mut src = String::new();
    src.push_str("// 由 build.rs 自动生成，请勿手改：编译期内嵌 assets/ 资源表。\n");
    src.push_str("#[doc(hidden)]\n");
    src.push_str("pub fn __hygui_install_embedded_assets() {\n");
    src.push_str("    let mut entries: ::std::collections::HashMap<String, &'static [u8]> =\n");
    src.push_str("        ::std::collections::HashMap::new();\n");
    for (key, abs) in &files {
        src.push_str(&format!(
            "    entries.insert({key:?}.to_string(), include_bytes!({abs:?}));\n",
            key = key,
            abs = abs
        ));
    }
    // 经门面 huiyu-gui 的 common 重导出路径，应用侧无需直接依赖子 crate（与 #[view] 宏同一约定）。
    src.push_str("    ::huiyu_gui::common::asset::set_provider(::std::sync::Arc::new(\n");
    src.push_str("        ::huiyu_gui::common::asset::EmbeddedAssetProvider::new(entries),\n");
    src.push_str("    ));\n");
    src.push_str("}\n");

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR 应由 cargo 提供");
    if fs::write(PathBuf::from(out_dir).join("hygui_assets.rs"), src).is_ok() {
        // 通知 app_main! 自动 include 本模块并在 Web/Android 入口调用安装函数。
        println!("cargo::rustc-cfg=hygui_embedded_assets");
    }
}

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    println!("cargo:rerun-if-changed=app.manifest");
    // 无条件声明该自定义 cfg，避免桌面目标下 app_main! 引用它触发 unexpected_cfgs 警告。
    println!("cargo::rustc-check-cfg=cfg(hygui_embedded_assets)");

    // 1) Windows/MSVC：嵌入 DPI 清单。
    if target_os == "windows" && target_env == "msvc" {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("app.manifest");
        // 通过 link.exe 的清单参数嵌入。/MANIFESTINPUT 需绝对路径（链接器工作目录为 target/）。
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }

    // 2) Web/Android：编译期内嵌 assets/ 二进制资源（字体仅 Android 内嵌，Web 走分发）。
    if target_arch == "wasm32" {
        emit_embedded_assets(false);
    } else if target_os == "android" {
        emit_embedded_assets(true);
    }
}
