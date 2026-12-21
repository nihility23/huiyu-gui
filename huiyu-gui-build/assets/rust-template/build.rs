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
//!    **压缩字体（.br / .gz）与字体同等对待**：`msyh.ttc.br` / `msyh.ttc.gz` 归为字体类
//!    （Web 外置分发、Android 内嵌），由运行期字体库（`font_util`）加载时按需解压。
//!    **自检（生成后立刻打印）**：扫到几个文件、总大小、逐文件清单（文件名 + 体积）——构建脚本的
//!    stdout 默认不进构建日志，所以走 `cargo::warning=`；超过 40 个只列前 40 个（`cargo build -vv` 看全量）。
//!    同时列出被跳过的文件与原因（`.ui` 由 `#[view]` 烤入 / 白名单外如视频 / Web 字体分发），
//!    `assets/` 缺失或一个都没收录也会报警，把运行期的 `asset not found` 提前到构建期暴露。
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

/// 压缩字体外层扩展名（小写）：字体资产可压缩存放（如 `msyh.ttc.br` / `msyh.ttc.gz`），
/// 运行期字体库（`font_util`）加载时按需解压。
const FONT_COMPRESSION_EXTS: &[&str] = &["br", "gz"];

/// 是否为压缩字体（外层扩展名 `.br` / `.gz`，且去掉外层后的内层扩展名属字体）。
/// 压缩字体随字体一同分类：Web 外置分发、Android 内嵌，由 `font_util` 加载时解压。
fn is_compressed_font_file(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !FONT_COMPRESSION_EXTS.contains(&ext.as_str()) {
        return false;
    }
    path.file_stem()
        .map(Path::new)
        .and_then(|s| s.extension())
        .and_then(|s| s.to_str())
        .map(|s| is_font_ext(&s.to_ascii_lowercase()))
        .unwrap_or(false)
}

/// 逐文件清单与跳过清单在 warning 里的展示上限（超出部分只给数量，`cargo build -vv` 看全量）。
const LIST_LIMIT: usize = 40;
const SKIP_LIMIT: usize = 8;

/// 构建脚本的 stdout 默认不进构建日志，`cargo::warning=` 是用户一定能看到的那条通道。
fn warn(msg: &str) {
    println!("cargo::warning={msg}");
}

/// 可读体积（B / KB / MB）。
fn human_size(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    } else if n >= 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

/// `path` 相对 `assets_root` 的归一化路径（`/` 分隔，与内嵌键同形）。
fn rel_to(assets_root: &Path, path: &Path) -> Option<String> {
    path.strip_prefix(assets_root)
        .ok()
        .map(|r| r.to_string_lossy().replace('\\', "/"))
}

/// 递归收集 `dir` 下命中白名单的文件，产出 (内嵌键 "assets/<相对路径>", 绝对路径)。
/// 未收录的文件连同原因记进 `skipped`——自检报告靠它解释「assets/ 里明明有视频却读不到」这类困惑。
/// `embed_fonts` = false 时跳过字体（仅 Web：字体随产物分发，由宿主页预取）。
fn collect(
    assets_root: &Path,
    dir: &Path,
    embed_fonts: bool,
    out: &mut Vec<(String, String)>,
    skipped: &mut Vec<(String, &'static str)>,
) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(assets_root, &path, embed_fonts, out, skipped);
            continue;
        }
        let Some(rel) = rel_to(assets_root, &path) else { continue };
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        // 压缩字体（如 msyh.ttc.gz）外层扩展名不在 is_embeddable 白名单里，先归入字体类再分流。
        let font = is_font_ext(&ext) || is_compressed_font_file(&path);
        if !font && !is_embeddable(&ext) {
            // 两两类「有意不内嵌」：`.ui` 已由 `#[view]` 宏烤入；视频等大体积媒体避免产物失控。
            let why = if ext == "ui" {
                ".ui: baked in by #[view]"
            } else {
                "not in the embed whitelist"
            };
            skipped.push((rel, why));
        } else if font && !embed_fonts {
            skipped.push((rel, "font: shipped by the bundler, fetched by the host page"));
        } else {
            out.push((format!("assets/{rel}"), path.to_string_lossy().replace('\\', "/")));
        }
    }
}

/// Web/Android：扫描 assets/ 生成 `$OUT_DIR/hygui_assets.rs` 资源表并置 cfg。
/// 生成后立刻自检（收录了哪些文件 / 总大小 / 跳过了什么，走 `cargo::warning=`），让
/// 「资源没被收录 → 运行期 asset not found」在构建期就暴露。
fn emit_embedded_assets(embed_fonts: bool) {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // 资源随 crate 归档：<crate>/assets（image/fonts/video 与 ui 同在；.ui 由 #[view] 宏另行烤入，此处白名单排除）。
    let assets_root = manifest_dir.join("assets");
    // 资源目录整体作为变更依赖：增删改任一资源都触发重跑（顺带解决改资源不重编的老坑）。
    println!("cargo:rerun-if-changed={}", assets_root.display());
    let target_name = if embed_fonts { "android" } else { "wasm32" };
    if !assets_root.is_dir() {
        warn(&format!(
            "[hygui] {target_name}: no assets/ dir under {} - nothing embedded; this target has no \
             usable runtime filesystem fallback, so any asset load will fail at runtime",
            manifest_dir.display()
        ));
        return;
    }

    let mut files = Vec::new();
    let mut skipped = Vec::new();
    collect(&assets_root, &assets_root, embed_fonts, &mut files, &mut skipped);
    files.sort(); // 稳定输出，避免无谓的抖动重编

    let sizes: Vec<u64> = files
        .iter()
        .map(|(_, abs)| fs::metadata(abs).map(|m| m.len()).unwrap_or(0))
        .collect();
    let total: u64 = sizes.iter().sum();

    // --- 自检报告：构建期就能看出资源到底被收录了没有 ------------------------------
    if files.is_empty() {
        warn(&format!(
            "[hygui] {target_name}: assets/ under {} holds NO embeddable file \
             (whitelist: ttf/otf/ttc/otc/woff/woff2 (+ .br/.gz) + png/jpg/jpeg/gif/bmp/webp/ico)",
            assets_root.display()
        ));
    } else {
        warn(&format!(
            "[hygui] {target_name}: embedded {} asset(s), {} total{}",
            files.len(),
            human_size(total),
            if embed_fonts {
                " (fonts included)"
            } else {
                " (fonts excluded: shipped + fetched)"
            }
        ));
        for ((key, _), size) in files.iter().zip(sizes.iter()).take(LIST_LIMIT) {
            warn(&format!("[hygui]   {key}  {}", human_size(*size)));
        }
        if files.len() > LIST_LIMIT {
            warn(&format!(
                "[hygui]   ... and {} more (full list: cargo build -vv)",
                files.len() - LIST_LIMIT
            ));
        }
    }
    if !skipped.is_empty() {
        let shown = skipped.len().min(SKIP_LIMIT);
        let mut list = skipped
            .iter()
            .take(shown)
            .map(|(rel, why)| format!("assets/{rel} ({why})"))
            .collect::<Vec<_>>()
            .join("; ");
        if skipped.len() > shown {
            list.push_str(&format!("; ... and {} more", skipped.len() - shown));
        }
        warn(&format!(
            "[hygui] {target_name}: skipped {} file(s): {list}",
            skipped.len()
        ));
    }
    // 完整清单同时走 stdout：`cargo build -vv` 可见（带绝对路径，便于核对实际读的是哪份文件）。
    for (key, abs) in &files {
        println!("[hygui] {key} -> {abs}");
    }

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

/// `.ui` 变更检测：`#[view]` 宏在**宏展开期**用 `fs::read_to_string` 读 `.ui` 并内嵌字符串，
/// rustc 的 dep-info 只记录 `include_str!`/`include_bytes!`，**不含宏的这把隐式文件读取**——
/// 于是改 `.ui` 后 cargo 可能认为 crate 是最新的（界面仍是旧内容）。
///
/// 这里逐个声明 `assets/ui` 下 `.ui` 为 `rerun-if-changed` 输入，让任一 `.ui` 变化触发重建。
/// （不再向 crate 注入 `HYGUI_UI_ASSETS_STAMP` 环境变量——全仓没有 `env!` 消费方，属孤儿值。）
fn emit_ui_assets_stamp() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/ui");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files = Vec::new();
    collect_ui(&dir, &mut files);
    files.sort(); // 稳定顺序，避免遍历次序抖动导致无谓重编
    for f in &files {
        println!("cargo:rerun-if-changed={}", f.display());
    }
}

/// 递归收集 `dir` 下的 `.ui` 文件（`emit_ui_assets_stamp` 专用）。
fn collect_ui(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_ui(&path, out);
        } else if path.extension().and_then(|s| s.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("ui")) {
            out.push(path);
        }
    }
}

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    println!("cargo:rerun-if-changed=app.manifest");
    // 无条件声明该自定义 cfg，避免桌面目标下 app_main! 引用它触发 unexpected_cfgs 警告。
    println!("cargo::rustc-check-cfg=cfg(hygui_embedded_assets)");

    // 1) Windows/MSVC：嵌入 DPI 清单 + 设 GUI 子系统（不弹控制台黑窗）。
    //
    // `/SUBSYSTEM:WINDOWS` + `/ENTRY:mainCRTStartup` 等价于 main.rs 写
    // `#![cfg_attr(windows, windows_subsystem = "windows")]`，但后者是 crate 级 inner
    // attribute，宏无法生成（Rust 语法硬限制：inner attribute 不在 item 产生式内）。
    // 下沉到 build.rs 后桌面 bin 的 main.rs 可完全收敛到一行 `app_main_bin!`。
    // 必须用 `rustc-link-arg-bin=<bin>` 定向到 bin：裸 `rustc-link-arg` 会同时作用于
    // lib(cdylib)，而 cdylib 无 main 符号 → `/ENTRY:mainCRTStartup` 引发 LNK2019。
    // bin 名取 package name（框架模板默认两者一致）；自定义 [[bin]] name 时用
    // 环境变量 HYGUI_BIN_NAME 覆盖。wasm/android 不命中本分支。
    if target_os == "windows" && target_env == "msvc" {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("app.manifest");
        // 通过 link.exe 的清单参数嵌入。/MANIFESTINPUT 需绝对路径（链接器工作目录为 target/）。
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
        let bin = std::env::var("HYGUI_BIN_NAME")
            .unwrap_or_else(|_| std::env::var("CARGO_PKG_NAME").unwrap_or_default());
        println!("cargo:rustc-link-arg-bin={}=/SUBSYSTEM:WINDOWS", bin);
        println!("cargo:rustc-link-arg-bin={}=/ENTRY:mainCRTStartup", bin);
    }

    // 2) Web/Android：编译期内嵌 assets/ 二进制资源（字体仅 Android 内嵌，Web 走分发）。
    if target_arch == "wasm32" {
        emit_embedded_assets(false);
    } else if target_os == "android" {
        emit_embedded_assets(true);
    }

    // 3) 所有目标：让 `.ui` 的改动真正触发重编（宏在展开期私下读文件，cargo 看不见）。
    emit_ui_assets_stamp();
}
