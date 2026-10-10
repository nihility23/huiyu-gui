//! huiyu-gui-build —— 五平台统一打包入口（编排工具，零外部依赖，且自带 Android 打包文件）。
//!
//! 把各平台打包链路（cargo / wasm-pack / Android 交叉编译 + gradle）收拢成一条命令。
//! Android 的编排脚本与一份最小 Gradle 壳工程模板均以 `include_str!` 内嵌，Gradle Wrapper
//! （含二进制 jar）以 `include_bytes!` 字节级内嵌，打包前统一注入目标 `android/`；Web 宿主页
//! index.html 也以 `include_str!` 内嵌（assets/web-template/），每次构建生成到 `target/web/<crate>/`
//! （与 wasm-pack 产物同处 target，不落地源码 crate 目录）。
//! 因此 `cargo install` 到别处也能独立运行（不再依赖仓内 scripts/ 文件、也不依赖本机安装的 gradle）；仓根按运行期解析。
//!
//! 除产物外，工具还**托管两类「编译期输入」**，缺失即从内嵌模板补齐（已存在视为定制，不覆盖）：
//! crate 根的 `build.rs` + `app.manifest`（Windows exe 的 PerMonitorV2 DPI 声明，见
//! `assets/rust-template/`）与缺 `android/` 时的 Gradle 壳工程（含 SAF 回投 Activity）+ Wrapper。
//! 因此被打包 crate 只需保留 `Cargo.toml` + `src/`；`cargo hygui init` 可一次性补齐上述文件。
//!
//! 用法（经仓根 `.cargo/config.toml` 别名，任意工作目录均可）：
//! ```text
//! cargo hygui init | windows | linux | mac | web | android | all [crate]
//! cargo hygui android --fast         # release-fast 提速档（thin LTO）
//! cargo hygui android --aab          # AAB（Play 上架格式）
//! cargo hygui web --debug            # 调试产物（默认 release）
//! ```

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 内嵌的 Android 打包脚本：运行时写入临时文件后交给 powershell 执行，
/// 使 `cargo install` 到别处的二进制不依赖仓内 `scripts/` 文件。保持纯 ASCII。
const ANDROID_SCRIPT: &str = include_str!("../assets/build_android.ps1");

/// 内嵌的 Gradle 壳工程模板（NativeActivity 子类 HuiyuActivity：带 dex 以承载 SAF 回投）。每项为 (相对路径, 内容)。
/// 目标 crate 缺 `android/` 目录时，用它在写出前替换 `{{CRATE}}`/`{{CRATE_UNDER}}`/`{{PKG}}` 生成。
/// 注：Java 源文件路径与类名是固定字面量（JNI 符号名由 platform-android 硬编码），不随包名变化。
const ANDROID_TEMPLATE: &[(&str, &str)] = &[
    ("settings.gradle", include_str!("../assets/android-template/settings.gradle")),
    ("build.gradle", include_str!("../assets/android-template/build.gradle")),
    ("gradle.properties", include_str!("../assets/android-template/gradle.properties")),
    ("app/build.gradle", include_str!("../assets/android-template/app/build.gradle")),
    (
        "app/src/main/AndroidManifest.xml",
        include_str!("../assets/android-template/app/src/main/AndroidManifest.xml"),
    ),
    (
        "app/src/main/java/com/huiyu/gui/example/HuiyuActivity.java",
        include_str!("../assets/android-template/app/src/main/java/com/huiyu/gui/example/HuiyuActivity.java"),
    ),
];

/// 内嵌的编译期输入模板：`build.rs` 把 `app.manifest`（PerMonitorV2 DPI 感知）经 link.exe 嵌入
/// Windows 产物。两者在各平台构建开始前自动补齐（缺失才写，已有副本不覆盖）。`{{CRATE}}` 替换为包名。
const BUILD_RS: &str = include_str!("../assets/rust-template/build.rs");
const APP_MANIFEST: &str = include_str!("../assets/rust-template/app.manifest");

/// 内嵌的 Gradle Wrapper 文件（字节级保真，含二进制 jar）：打包前统一注入目标
/// `android/`，使 gradle 走 `gradlew.bat`（钉定 8.7）而非依赖本机安装的 gradle。
/// 首次运行由 wrapper 联网下载钉定的发行包到 `~/.gradle/wrapper/dists`。每项为 (相对 android/ 的路径, 字节)。
const GRADLE_WRAPPER: &[(&str, &[u8])] = &[
    ("gradlew", include_bytes!("../assets/android-wrapper/gradlew")),
    ("gradlew.bat", include_bytes!("../assets/android-wrapper/gradlew.bat")),
    (
        "gradle/wrapper/gradle-wrapper.jar",
        include_bytes!("../assets/android-wrapper/gradle/wrapper/gradle-wrapper.jar"),
    ),
    (
        "gradle/wrapper/gradle-wrapper.properties",
        include_bytes!("../assets/android-wrapper/gradle/wrapper/gradle-wrapper.properties"),
    ),
];

/// 内嵌的 Web 宿主页模板（index.html）。每次构建用它生成到 `target/web/<crate>/index.html`，
/// 引用 `./assets/js/{{CRATE_UNDER}}.js`（与 wasm-pack out-dir 同处 target/web/<crate>/）。字体/图片已编译进 .wasm，无需外部资源。
const WEB_HOST: &str = include_str!("../assets/web-template/index.html");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Platform {
    Windows,
    Linux,
    Mac,
    Web,
    Android,
    All,
    /// 不打包，只把工具托管的生成物（build.rs / app.manifest / android 壳工程 + wrapper）补齐。
    Init,
}

struct Opts {
    platform: Platform,
    debug: bool,
    /// release 提速档（thin LTO，profile=release-fast）：日常联调用，正式发版不带此参数。
    fast: bool,
    /// 仅 android：出 AAB 而非 APK。
    aab: bool,
    /// 被打包 crate 名（Cargo package 名）。由位置参数传入；缺省取 workspace 根目录名（见 resolve_pkg）。
    pkg: String,
}

/// 平台打包步骤函数指针（steps 表统一持有不同的 build_* 函数）。
type StepFn = fn(&Path, &Opts) -> Result<(), String>;

fn main() {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("错误: {msg}\n");
            usage();
            std::process::exit(2);
        }
    };
    // 先用（可能为空的位置）crate 名作线索定位仓根，再据仓根补全默认 crate 名。
    let root = repo_root(&opts.pkg);
    println!("Workspace 根: {}", root.display());
    let opts = resolve_pkg(opts, &root);
    println!("被打包 crate: {}", opts.pkg);
    // 编译期输入（build.rs / app.manifest）由工具托管：缺失即补齐，已有副本视为定制不覆盖。
    if let Err(msg) = ensure_compile_inputs(&root, &opts.pkg) {
        eprintln!("错误: {msg}");
        std::process::exit(1);
    }

    if opts.platform == Platform::Init {
        if let Err(msg) = init_project(&root, &opts.pkg) {
            eprintln!("错误: {msg}");
            std::process::exit(1);
        }
        println!("\n全部完成 ✔");
        return;
    }

    let steps: Vec<(&str, StepFn)> = match opts.platform {
        Platform::Windows => vec![("windows 桌面", build_windows as StepFn)],
        Platform::Linux => vec![("linux 桌面", build_linux as StepFn)],
        Platform::Mac => vec![("macOS 桌面", build_mac as StepFn)],
        Platform::Web => vec![("web (wasm)", build_web as StepFn)],
        Platform::Android => vec![("android", build_android as StepFn)],
        // init 已在上方处理；其余平台均走 steps 表。
        Platform::Init => Vec::new(),
        Platform::All => {
            // all：本机桌面档 + web + android；逐个执行、末尾汇总（失败不中断后续）
            let mut v: Vec<(&str, StepFn)> = Vec::new();
            match env::consts::OS {
                "windows" => v.push(("windows 桌面", build_windows)),
                "linux" => v.push(("linux 桌面", build_linux)),
                "macos" => v.push(("macOS 桌面", build_mac)),
                _ => {}
            }
            v.push(("web (wasm)", build_web));
            v.push(("android", build_android));
            v
        }
    };

    let mut failed: Vec<&str> = Vec::new();
    for (name, f) in &steps {
        println!();
        println!("======== {name} ========");
        match f(&root, &opts) {
            Ok(()) => report_artifacts(&root, &opts, name),
            Err(msg) => {
                eprintln!("  ✗ [{name}] {msg}");
                failed.push(name);
            }
        }
    }
    if !failed.is_empty() {
        eprintln!("\n打包失败: {}（其余平台见上方日志）", failed.join(", "));
        std::process::exit(1);
    }
    println!("\n全部完成 ✔");
}

// ---------------------------------------------------------------- 各平台 ----

fn build_windows(root: &Path, o: &Opts) -> Result<(), String> {
    build_desktop(root, o, "windows", "windows")
}

fn build_linux(root: &Path, o: &Opts) -> Result<(), String> {
    build_desktop(root, o, "linux", "linux")
}

fn build_mac(root: &Path, o: &Opts) -> Result<(), String> {
    build_desktop(root, o, "macos", "macOS")
}

/// 桌面三档：`cargo build -p <crate> --bin <crate>`（crate 名来自 Opts.pkg），按 `--fast`/默认切档；
/// 但 GUI 依赖本机系统库（X11/Cocoa/Win32），不做跨系统交叉——按主机 OS 拦截并提示。
fn build_desktop(root: &Path, o: &Opts, want_os: &str, label: &str) -> Result<(), String> {
    if env::consts::OS != want_os {
        return Err(format!(
            "{label} 产物依赖对应平台的 GUI 系统库，需在 {label} 主机（或对应 CI runner）上打包；当前主机: {}",
            env::consts::OS
        ));
    }
    let pkg = o.pkg.as_str();
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root).args(["build", "-p", pkg, "--bin", pkg]);
    apply_profile(&mut cmd, o);
    run(&mut cmd, &format!("cargo build（{label} 桌面）"))
}

fn build_web(root: &Path, o: &Opts) -> Result<(), String> {
    // 探测 wasm-pack（缺失时给安装指引，而非透出一条难读的 spawn 错误）
    let ok = Command::new("wasm-pack")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        return Err("未找到 wasm-pack，请先执行: cargo install wasm-pack --locked".into());
    }
    let pkg = o.pkg.as_str();
    // 产物统一落 target/web/<crate>/（index.html + assets/js），不污染源码 crate 目录。
    let web_root = root.join("target").join("web").join(pkg);
    let out_dir = web_root.join("assets").join("js");
    write_web_host(&web_root, pkg)?;
    let mut cmd = Command::new("wasm-pack");
    cmd.current_dir(root)
        .args(["build", pkg, "--target", "web", "--out-dir"])
        .arg(&out_dir);
    // wasm-pack 无自定义 profile 概念：--debug→--dev，其余走其 release（--fast 对 web 无效）。
    if o.debug {
        cmd.arg("--dev");
    }
    run(&mut cmd, "wasm-pack build（web/wasm → target/web/<crate>/assets/js）")
}

fn build_android(root: &Path, o: &Opts) -> Result<(), String> {
    // 目标 crate 缺壳工程时，用内嵌模板脚手架生成（已存在则原样使用，视为定制壳不覆盖）。
    let android_dir = root.join(&o.pkg).join("android");
    if !android_dir.exists() {
        println!(
            "   未检测到 {}/android/，从内嵌模板生成壳工程（NativeActivity 子类 + SAF 回投 Activity）…",
            o.pkg
        );
        scaffold_android(root, &o.pkg)?;
    }
    // 统一注入内嵌 Gradle Wrapper（钉定版本），使打包不依赖本机安装的 gradle。
    ensure_gradle_wrapper(root, &o.pkg)?;
    // 把内嵌脚本落到临时文件执行；仓根与 crate 以参数显式传入（临时文件使 $PSScriptRoot 失效）。
    let script_path = materialize_android_script()?;
    // Windows 主机用自带 powershell；Linux/macOS 需 pwsh（PowerShell 7+）
    let ps = if env::consts::OS == "windows" {
        "powershell"
    } else {
        "pwsh"
    };
    let mut cmd = Command::new(ps);
    cmd.current_dir(root)
        .args(["-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script_path);
    cmd.arg("-RepoRoot").arg(root);
    cmd.arg("-Crate").arg(&o.pkg);
    if o.fast && !o.debug {
        cmd.arg("-Fast");
    }
    if !o.debug {
        cmd.arg("-Release");
    }
    if o.aab {
        cmd.arg("-Aab");
    }
    run(&mut cmd, "build_android.ps1（NDK 交叉编译 → jniLibs → gradle）")?;
    if !o.debug {
        println!("   提示: release 签名需在 {}/android/keystore.properties 配置（缺省出未签名包，测试安装请用 --debug）", o.pkg);
    }
    Ok(())
}

// ---------------------------------------------------------------- 基础设施 ----

/// 按 debug/fast/release 三档给 cargo 附加对应 profile 参数（debug 用默认 dev profile，不加参数）。
fn apply_profile(cmd: &mut Command, o: &Opts) {
    if o.debug {
        // 默认 dev profile
    } else if o.fast {
        cmd.args(["--profile", "release-fast"]);
    } else {
        cmd.arg("--release");
    }
}

/// 执行外部命令（输出直通终端），失败返回带退出码的错误。
fn run(cmd: &mut Command, label: &str) -> Result<(), String> {
    println!("==> {label}");
    let status = cmd.status().map_err(|e| {
        let h = hint(label);
        format!("启动 `{label}` 失败: {e}（依赖工具是否在 PATH？{h}）")
    })?;
    if status.success() {
        return Ok(());
    }
    Err(format!("{label} 异常退出（code {:?}）", status.code()))
}

fn hint(label: &str) -> &'static str {
    if label.starts_with("wasm-pack") {
        "cargo install wasm-pack --locked"
    } else if label.starts_with("build_android") {
        "powershell/pwsh（NDK/JDK/Gradle 自动发现，可用 ANDROID_NDK_HOME 等覆盖）"
    } else {
        "rustup/cargo"
    }
}

fn prof(o: &Opts) -> &'static str {
    if o.debug {
        "debug"
    } else if o.fast {
        "release-fast"
    } else {
        "release"
    }
}

/// 未用位置参数指定 crate 名时，取 workspace 根目录名作为被打包 crate（普通项目约定：目录名即 crate 名）。
fn resolve_pkg(mut o: Opts, root: &Path) -> Opts {
    if o.pkg.is_empty() {
        o.pkg = root
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
    }
    o
}

/// 打包成功后打印该平台产物清单（相对仓根路径 + 体积）。
fn report_artifacts(root: &Path, o: &Opts, name: &str) {
    let files: Vec<PathBuf> = if name.ends_with("桌面") {
        let bin = if name.starts_with("windows") {
            format!("{}.exe", o.pkg)
        } else {
            o.pkg.clone()
        };
        let p = root.join("target").join(prof(o)).join(bin);
        if p.is_file() {
            vec![p]
        } else {
            vec![]
        }
    } else if name.starts_with("web") {
        collect(&root.join("target").join("web").join(&o.pkg), &["html", "js", "wasm"])
    } else if name == "android" {
        let out = root
            .join(&o.pkg)
            .join("android")
            .join("app")
            .join("build")
            .join("outputs");
        collect(&out, &["apk", "aab"])
    } else {
        vec![]
    };
    if files.is_empty() {
        println!("   产物清单: 未找到预期产物（请检查上方日志）");
        return;
    }
    println!("   产物清单:");
    for f in &files {
        let rel = f.strip_prefix(root).unwrap_or(f);
        let sz = fs::metadata(f).map(|m| human_size(m.len())).unwrap_or_default();
        println!("     - {}  [{}]", rel.display(), sz);
    }
}

/// 递归收集 dir 下匹配扩展名的文件（零依赖，自实现栈遍历）。
fn collect(dir: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if let Ok(rd) = fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if let Some(ex) = p.extension().and_then(|s| s.to_str()) {
                    if exts.iter().any(|x| *x == ex) {
                        out.push(p);
                    }
                }
            }
        }
    }
    out.sort();
    out
}

fn human_size(b: u64) -> String {
    const K: f64 = 1024.0;
    let x = b as f64;
    if x < K {
        format!("{b} B")
    } else if x < K * K {
        format!("{:.1} KB", x / K)
    } else if x < K * K * K {
        format!("{:.1} MB", x / (K * K))
    } else {
        format!("{:.2} GB", x / (K * K * K))
    }
}

/// 把内嵌的 Android 打包脚本写入系统临时目录（纯 ASCII，字节等价），返回其路径。
fn materialize_android_script() -> Result<PathBuf, String> {
    let mut p = env::temp_dir();
    p.push("hygui_build_android.ps1");
    fs::write(&p, ANDROID_SCRIPT).map_err(|e| format!("写入内嵌打包脚本到临时文件失败 {}: {e}", p.display()))?;
    Ok(p)
}

/// 用内嵌模板在 `<root>/<pkg>/android/` 生成壳工程（NativeActivity 子类 + SAF Activity，占位符替换后写出）。
fn scaffold_android(root: &Path, pkg: &str) -> Result<(), String> {
    let crate_under = pkg.replace('-', "_");
    let package = android_package(root, pkg);
    let dest = root.join(pkg).join("android");
    for (rel, content) in ANDROID_TEMPLATE {
        let filled = content
            .replace("{{CRATE}}", pkg)
            .replace("{{CRATE_UNDER}}", &crate_under)
            .replace("{{PKG}}", &package);
        let out = dest.join(rel);
        if let Some(d) = out.parent() {
            fs::create_dir_all(d).map_err(|e| format!("创建目录 {} 失败: {e}", d.display()))?;
        }
        fs::write(&out, filled.as_bytes()).map_err(|e| format!("写入 {} 失败: {e}", out.display()))?;
    }
    println!("   已生成壳工程: {}（package={package}）", dest.display());
    Ok(())
}

/// 补齐 crate 的编译期输入 `build.rs` 与 `app.manifest`（Windows 产物的 PerMonitorV2 DPI 声明）。
/// 只补缺失、绝不覆盖已有副本（用户定制）；build.rs 在非 windows/msvc 目标自行短路，故各平台
/// 统一调用无副作用（web/android 交叉编译也会跑该脚本，仅不追加链接参数）。
fn ensure_compile_inputs(root: &Path, pkg: &str) -> Result<(), String> {
    let dir = root.join(pkg);
    if !dir.join("Cargo.toml").is_file() {
        return Err(format!(
            "未找到 crate 清单 {}；请确认位置参数 crate 名，或用 HYGUI_ROOT 指定 workspace 根",
            dir.join("Cargo.toml").display()
        ));
    }
    let mut created: Vec<&str> = Vec::new();
    let bs = dir.join("build.rs");
    if !bs.is_file() {
        fs::write(&bs, BUILD_RS).map_err(|e| format!("写入 build.rs 失败 {}: {e}", bs.display()))?;
        created.push("build.rs");
    }
    let mf = dir.join("app.manifest");
    if !mf.is_file() {
        let filled = APP_MANIFEST.replace("{{CRATE}}", pkg);
        fs::write(&mf, filled.as_bytes()).map_err(|e| format!("写入 app.manifest 失败 {}: {e}", mf.display()))?;
        created.push("app.manifest");
    }
    if !created.is_empty() {
        println!("   已从内嵌模板生成编译期输入: {}（{}）", dir.display(), created.join(", "));
    }
    Ok(())
}

/// `cargo hygui init`：一次补齐工具托管的全部生成物（build.rs / app.manifest 已由主流程保证，
/// 这里再补 android/ 壳工程并注入 Gradle Wrapper），供「只用 cargo run / IDE 启动」的开发流程使用。
fn init_project(root: &Path, pkg: &str) -> Result<(), String> {
    let android_dir = root.join(pkg).join("android");
    if android_dir.exists() {
        println!("   已存在 {}/android/，原样保留（不覆盖定制壳）", pkg);
    } else {
        println!("   未检测到 {}/android/，从内嵌模板生成壳工程…", pkg);
        scaffold_android(root, pkg)?;
    }
    ensure_gradle_wrapper(root, pkg)?;
    println!("   已注入内嵌 Gradle Wrapper（钉定 gradle 8.7，首次运行联网拉取）");
    println!("   提示: local.properties（sdk.dir）与 keystore.properties 属本地私密文件，需自行创建；");
    println!("          SDK 位置也可由 ANDROID_HOME / ANDROID_SDK_ROOT 环境变量提供（脚本自动回退）");
    Ok(())
}

/// android 壳工程的应用包名（namespace / applicationId）：优先取 crate `Cargo.toml` 中
/// `[package.metadata.hygui]` 下的 `android-package = "…"`（本仓 example 借此保住已发布应
/// 用身份），缺省 `com.huiyu.<crate 下划线名>`。壳内 Java 类 FQN 固定为
/// `com.huiyu.gui.example.HuiyuActivity`（platform-android 硬编码其 JNI 符号），与该包名无关。
fn android_package(root: &Path, pkg: &str) -> String {
    let fallback = format!("com.huiyu.{}", pkg.replace('-', "_"));
    let Ok(text) = fs::read_to_string(root.join(pkg).join("Cargo.toml")) else {
        return fallback;
    };
    for line in text.lines() {
        let l = line.trim();
        let Some(rest) = l.strip_prefix("android-package") else { continue };
        // 只认 `android-package =` / `android-package  =`，避免误匹同名前缀键。
        if !(rest.starts_with(' ') || rest.starts_with('=')) {
            continue;
        }
        if let Some(v) = rest.split('"').nth(1) {
            if !v.is_empty() {
                return v.to_string();
            }
        }
    }
    fallback
}

/// 每次构建从内嵌模板生成 Web 宿主页到 `<web_root>/index.html`（占位符替换）。
/// web_root = `<root>/target/web/<pkg>`，与 wasm-pack 产物同目录；index.html 引用
/// `./assets/js/<crate_under>.js`，相对位置天然正确，直接把 web_root 作为 serve 根即可。
fn write_web_host(web_root: &Path, pkg: &str) -> Result<(), String> {
    let crate_under = pkg.replace('-', "_");
    let filled = WEB_HOST
        .replace("{{CRATE}}", pkg)
        .replace("{{CRATE_UNDER}}", &crate_under);
    fs::create_dir_all(web_root).map_err(|e| format!("创建 web 输出目录 {} 失败: {e}", web_root.display()))?;
    let index = web_root.join("index.html");
    fs::write(&index, filled.as_bytes()).map_err(|e| format!("写入 web 宿主页 {} 失败: {e}", index.display()))?;
    Ok(())
}

/// 把内嵌的 Gradle Wrapper 写入 `<root>/<pkg>/android/`（字节原样写出，覆盖为钉定版本）。
/// 存在则不依赖本机 gradle：脚本检测到 `gradlew.bat` 即走 wrapper（首次运行联网下载钉定发行包）。
fn ensure_gradle_wrapper(root: &Path, pkg: &str) -> Result<(), String> {
    let dest = root.join(pkg).join("android");
    for (rel, bytes) in GRADLE_WRAPPER {
        let out = dest.join(rel);
        if let Some(d) = out.parent() {
            fs::create_dir_all(d).map_err(|e| format!("创建 wrapper 目录 {} 失败: {e}", d.display()))?;
        }
        fs::write(&out, bytes).map_err(|e| format!("写入 wrapper {} 失败: {e}", out.display()))?;
        // *nix 下 gradlew 需可执行位（脚本用 ./gradlew）；Windows 走 gradlew.bat 与权限无关。
        #[cfg(unix)]
        if rel == "gradlew" {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o755));
        }
    }
    Ok(())
}

/// 仓根（被打包 workspace 的目录）：采用**运行期**解析，使 `cargo install` 装到别处的二进制也能工作。
/// 优先级：1. `HYGUI_ROOT` 环境变量；2. 从当前目录上溯按 crate 定位；3. 编译期清单目录父级兜底。
fn repo_root(crate_hint: &str) -> PathBuf {
    if let Some(v) = env::var_os("HYGUI_ROOT") {
        let p = PathBuf::from(v);
        if p.is_dir() {
            return p;
        }
        eprintln!("警告: HYGUI_ROOT 指向的目录不存在，忽略并继续自动定位: {}", p.display());
    }
    let hint = if crate_hint.is_empty() {
        None
    } else {
        Some(crate_hint)
    };
    if let Some(root) = find_workspace_root(hint) {
        return root;
    }
    // 兜底：编译期路径（仅当在仓内以 `cargo hygui` / `cargo run -p` 调用时可用）。
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("未能定位 workspace 根；请在 workspace 目录内运行，或设置 HYGUI_ROOT 环境变量")
        .to_path_buf()
}

/// 从当前工作目录逐级上溯定位仓根：
/// - 有 crate 线索时，命中首个「自身含 `Cargo.toml` 且 `<dir>/<crate>/Cargo.toml` 存在」的目录（真正持有该 crate 的 workspace 根）；
/// - 无线索时，命中首个含 `Cargo.toml` 的祖先即可（普通工程：目录名即 crate 名）。
/// 若带线索却未匹配到成员，退回首个含 `Cargo.toml` 的祖先（让 cargo 自行报 crate 不存在）。
fn find_workspace_root(crate_hint: Option<&str>) -> Option<PathBuf> {
    let mut first: Option<PathBuf> = None;
    let mut dir = env::current_dir().ok();
    while let Some(d) = dir.as_deref() {
        if d.join("Cargo.toml").is_file() {
            if first.is_none() {
                first = Some(d.to_path_buf());
            }
            match crate_hint {
                None => return Some(d.to_path_buf()),
                Some(c) if d.join(c).join("Cargo.toml").is_file() => return Some(d.to_path_buf()),
                _ => {}
            }
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    first
}

fn parse_args() -> Result<Opts, String> {
    let mut opts = Opts {
        platform: Platform::All,
        debug: false,
        fast: false,
        aab: false,
        pkg: String::new(),
    };
    let mut got_platform = false;
    // cargo 外部子命令约定：`cargo hygui …`（由 cargo-hygui bin 接住）会把子命令名 "hygui"
    // 作为首个参数传入；直接 `hygui …` 则不会。统一吞掉这个前导词，使两种入口解析一致。
    let mut args = env::args().skip(1).peekable();
    if args.peek().map(String::as_str) == Some("hygui") {
        args.next();
    }
    for arg in args {
        match arg.as_str() {
            "windows" | "win" => {
                opts.platform = Platform::Windows;
                got_platform = true;
            }
            "linux" => {
                opts.platform = Platform::Linux;
                got_platform = true;
            }
            "mac" | "macos" | "darwin" => {
                opts.platform = Platform::Mac;
                got_platform = true;
            }
            "web" | "wasm" => {
                opts.platform = Platform::Web;
                got_platform = true;
            }
            "android" => {
                opts.platform = Platform::Android;
                got_platform = true;
            }
            "all" => {
                opts.platform = Platform::All;
                got_platform = true;
            }
            "init" | "setup" => {
                opts.platform = Platform::Init;
                got_platform = true;
            }
            "--debug" => {
                opts.debug = true;
                opts.fast = false;
            }
            "--release" => {
                opts.debug = false;
                opts.fast = false;
            }
            "--fast" => {
                opts.debug = false;
                opts.fast = true;
            }
            "--aab" => opts.aab = true,
            "-h" | "--help" => {
                usage();
                std::process::exit(0);
            }
            // 非选项、非平台词的位置参数 = 被打包 crate 名（取首个）。
            other => {
                if other.starts_with('-') {
                    return Err(format!("未知选项 `{other}`"));
                }
                if opts.pkg.is_empty() {
                    opts.pkg = other.to_string();
                } else {
                    return Err(format!("crate 名重复（只允许一个位置参数）：`{}` 与 `{other}`", opts.pkg));
                }
            }
        }
    }
    if !got_platform {
        return Err("缺少平台参数".into());
    }
    Ok(opts)
}

fn usage() {
    println!("cargo hygui (huiyu-gui-build) —— 五平台统一打包入口（自带 Android 脚本与壳工程模板）");
    println!();
    println!("用法: cargo hygui <platform> [crate] [选项]   # 仓内走别名 / 仓外全局（cargo install 后由 cargo-hygui 子命令命中）");
    println!();
    println!("平台:   init | windows | linux | mac | web | android | all");
    println!("        init      不打包，只补齐工具托管的生成物（build.rs / app.manifest / android 壳工程 + wrapper）");
    println!("crate:  被打包的 Cargo package 名（缺省取 workspace 根目录名）");
    println!("选项:   --release   默认档（体积优先：opt-level=z + fat LTO）");
    println!("        --fast      提速档 release-fast（thin LTO，首编快 40-60%，体积 +10-20%；桌面/android）");
    println!("        --debug     调试档（wasm-pack --dev / gradle Debug）");
    println!("        --aab       仅 android：出 Play 上架格式 AAB");
    println!();
    println!("示例:");
    println!("  cargo hygui init                  # 只补齐生成物（适合只用 cargo run / IDE 启动的开发流程）");
    println!("  cargo hygui windows              # 本机 exe（跨系统平台会拦截提示）");
    println!("  cargo hygui web                  # wasm-pack → target/web/<crate>/（index.html + assets/js，serve 根即此目录）");
    println!("  cargo hygui android --debug      # debug APK（自动签名可直接安装）");
    println!("  cargo hygui android --fast       # release-fast APK（更快编译）");
    println!("  cargo hygui android my_app       # 显式指定被打包 crate（缺 android/ 会用内嵌模板脚手架）");
    println!("  cargo hygui all                  # 本机桌面 + web + android，失败汇总");
    println!("  注: 工具托管的生成物（build.rs / app.manifest / android/）只补缺失不覆盖，已存在即视为定制版");
    println!();
    println!("环境变量:");
    println!("  HYGUI_ROOT   显式指定被打包仓根；缺省从当前目录上溯自动定位（独立二进制跨工程使用时尤为关键）");
    println!("  ANDROID_NDK_HOME / JAVA_HOME / PATH(gradle) 缺省时脚本自动发现，显式设置则优先");
    println!("  local.properties 缺失时 SDK 回退读 ANDROID_HOME / ANDROID_SDK_ROOT（NDK 版本经 -PndkVersion 传 gradle）");
}
