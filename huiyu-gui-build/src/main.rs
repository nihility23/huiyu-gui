//! huiyu-gui-build —— 五平台统一打包入口（编排工具，零外部依赖，且自带 Android 打包文件）。
//!
//! 把各平台打包链路（cargo / wasm-pack / Android 交叉编译 + gradle / iOS 校验+出包脚本）收拢成一条命令。
//! Android 的编排脚本与一份最小 Gradle 壳工程模板均以 `include_str!` 内嵌，Gradle Wrapper
//! （含二进制 jar）以 `include_bytes!` 字节级内嵌，打包前统一注入 `target/android/<crate>/`（与
//! Web/iOS 同处 target，不落地源码 crate 目录；遗留的 `<crate>/android/` 若存在则原样优先沿用、
//! 不迁移不覆盖）；Web 宿主页
//! index.html 也以 `include_str!` 内嵌（assets/web-template/），每次构建生成到 `target/web/<crate>/`
//! （与 wasm-pack 产物同处 target，不落地源码 crate 目录）；HLS/FLV 播放器库与适配层同样内嵌
//! （`assets/web-template/vendor/` → 产物 `assets/js/vendor/`，仅 Web 使用、不进 Cargo 依赖树）。
//! 因此 `cargo install` 到别处也能独立运行（不再依赖仓内 scripts/ 文件、也不依赖本机安装的 gradle）；项目根按运行期解析。
//!
//! **workspace 与独立 crate（非 workspace）两种工程布局都支持**：项目根可以是 workspace 根、
//! 一个自成工作区的独立 crate 目录（清单就在根上），或只装着 crate 子目录的容器目录；
//! 源码目录统一由 [`crate_dir`] 判定（`<根>/<crate>/` 或根本身），产物一律落 `<根>/target/`。
//!
//! 除产物外，工具还**托管三类「生成物」**，缺失即补齐（已存在视为定制，不覆盖）：
//! crate 根的 `build.rs` + `app.manifest`（Windows exe 的 PerMonitorV2 DPI 声明，见
//! `assets/rust-template/`）、缺壳时的 Gradle 壳工程（含 SAF 回投 Activity）+ Wrapper（两者都落在
//! `target/android/<crate>/`，会被 `cargo clean` 连带删掉，故机器本地的 `local.properties` 改由工具按
//! `ANDROID_HOME`/`ANDROID_SDK_ROOT` 自动生成），以及 release **签名身份**——密钥与口令持久化在仓库外的
//! 用户目录（默认 `~/.huiyu-android/`），壳内的 `keystore.properties` 只是构建前重写的**指针文件**，
//! 被 `git clean -xdf`/`cargo clean` 删掉也不换签名。
//! 因此被打包 crate 只需保留 `Cargo.toml` + `src/`；`cargo hygui init` 可一次性补齐上述文件。
//!
//! 用法（经仓根 `.cargo/config.toml` 别名，任意工作目录均可）：
//! ```text
//! cargo hygui init | windows | linux | mac | web | android | all [crate]
//! cargo hygui android --fast         # release-fast 提速档（thin LTO）
//! cargo hygui android --aab          # AAB（Play 上架格式）
//! cargo hygui android --orientation landscape   # 壳 Activity 锁横屏（清单占位符注入）
//! cargo hygui android --permissions camera,microphone   # 壳工程清单只声明这些权限
//! cargo hygui web --debug            # 调试产物（默认 release）
//! ```

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 内嵌的 Android 打包脚本：运行时写入临时文件后交给 powershell 执行，
/// 使 `cargo install` 到别处的二进制不依赖仓内 `scripts/` 文件。保持纯 ASCII。
const ANDROID_SCRIPT: &str = include_str!("../assets/build_android.ps1");

/// 内嵌的 Gradle 壳工程模板（NativeActivity 子类 HuiyuActivity：带 dex 以承载 SAF 回投；
/// HuiyuWebview：Html 组件的 WebView JNI 桥；HuiyuIme：软键盘代理与文本回传桥）。
/// 每项为 (相对路径, 内容)。
/// 目标 crate 缺壳工程目录时，用它在写出前替换 `{{CRATE}}`/`{{CRATE_UNDER}}`/`{{PKG}}` 生成
/// （落点见 [`android_shell_dir`]）。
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
    (
        "app/src/main/java/com/huiyu/gui/example/HuiyuWebview.java",
        include_str!("../assets/android-template/app/src/main/java/com/huiyu/gui/example/HuiyuWebview.java"),
    ),
    (
        "app/src/main/java/com/huiyu/gui/example/HuiyuIme.java",
        include_str!("../assets/android-template/app/src/main/java/com/huiyu/gui/example/HuiyuIme.java"),
    ),
];

/// 内嵌的编译期输入模板：`build.rs` 把 `app.manifest`（PerMonitorV2 DPI 感知）经 link.exe 嵌入
/// Windows 产物。两者在各平台构建开始前自动补齐（缺失才写，已有副本不覆盖）。`{{CRATE}}` 替换为包名。
const BUILD_RS: &str = include_str!("../assets/rust-template/build.rs");
const APP_MANIFEST: &str = include_str!("../assets/rust-template/app.manifest");

/// 工具自动生成的**开发/测试用** release 签名身份参数（正式发布请换自有 keystore）。
const KEY_ALIAS: &str = "huiyu-release";
const KEY_DNAME: &str = "CN=huiyu-gui,OU=dev,O=huiyu,L=SH,ST=SH,C=CN";

/// 内嵌的 Gradle Wrapper 文件（字节级保真，含二进制 jar）：打包前统一注入壳工程目录
/// （见 [`android_shell_dir`]），使 gradle 走 `gradlew.bat`（钉定 8.7）而非依赖本机安装的 gradle。
/// 首次运行由 wrapper 联网下载钉定的发行包到 `~/.gradle/wrapper/dists`。每项为 (相对壳目录的路径, 字节)。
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
/// 引用 `./assets/js/{{CRATE_UNDER}}.js`（与 wasm-pack out-dir 同处 target/web/<crate>/）。
/// 图片等小资源已在 .wasm 内；**字体随产物分发**（见 `stage_web_fonts`），由本页 init() 前预取。
const WEB_HOST: &str = include_str!("../assets/web-template/index.html");

/// 内嵌的 Web 部署预压缩脚本（Node CommonJS，用自带 zlib 出 brotli+gzip 旁挂）。
/// release 构建 web 后落临时文件交 `node` 执行；缺 node 只提示、不影响打包成功。
const WEB_PRECOMPRESS: &str = include_str!("../assets/web-template/precompress.cjs");

/// Web 端播放器库与适配层（`assets/web-template/vendor/` → 产物 `assets/js/vendor/`）。
/// 仅 Web 平台使用：原生端（桌面/Android/iOS）走纯 Rust 解码器，不引用这些文件，
/// 也不进 Cargo 依赖树。宿主页用普通 script 同步加载它们，Rust 侧只经
/// `window.__hyguiVideo` 按 URL 后缀分派（.m3u8 → hls.js，.flv → mpegts.js）。
/// 许可/NOTICE 一并写出：Apache-2.0 分发要求随产物带许可原文。
const WEB_VENDOR_FILES: &[(&str, &[u8])] = &[
    ("hls.light.min.js", include_bytes!("../assets/web-template/vendor/hls.light.min.js")),
    ("mpegts.js", include_bytes!("../assets/web-template/vendor/mpegts.js")),
    ("hyvideo.js", include_bytes!("../assets/web-template/vendor/hyvideo.js")),
    ("LICENSE-hls.txt", include_bytes!("../assets/web-template/vendor/LICENSE-hls.txt")),
    ("LICENSE-mpegts.txt", include_bytes!("../assets/web-template/vendor/LICENSE-mpegts.txt")),
    ("NOTICE.txt", include_bytes!("../assets/web-template/vendor/NOTICE.txt")),
];

/// Web 需外置（不内嵌进 wasm）的字体扩展名（小写）。
/// ⚠ 与 `rust-template/build.rs` 的 `is_font_ext` 同源判据：那边 Web 不内嵌的，这边就必须
/// 随产物分发，否则宿主页预取不到字体，wasm 内 shaping 会直接 panic。
const WEB_ASSET_EXTS: &[&str] = &["ttf", "otf", "ttc", "otc", "woff", "woff2"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Platform {
    Windows,
    Linux,
    Mac,
    Web,
    Android,
    Ios,
    All,
    /// 不打包，只把工具托管的生成物（build.rs / app.manifest / target/android 壳工程 + wrapper + 签名配置）补齐。
    Init,
}

struct Opts {
    platform: Platform,
    debug: bool,
    /// release 提速档（thin LTO，profile=release-fast）：日常联调用，正式发版不带此参数。
    fast: bool,
    /// 仅 android：出 AAB 而非 APK。
    aab: bool,
    /// 仅 android(release)：不自动生成签名配置（自带 keystore.properties、或故意出未签名包时用）。
    no_sign: bool,
    /// 仅 android：壳工程 Activity 的屏幕方向（`android:screenOrientation`，经 `-PscreenOrientation`
    /// 注入清单占位符 `${screenOrientation}`）。空串 = 不传该属性，沿用壳工程既有值
    /// （模板缺省 `unspecified`，即随系统旋转设置）。
    orientation: String,
    /// 仅 android：壳工程清单要声明的权限组（`network` / `camera` / `microphone`）。
    /// 打包前重写清单中 `hygui:permissions` 标记之间的 `<uses-permission>` 块；
    /// `None` = 不动壳工程清单（沿用其既有声明，模板默认三组全开）。
    permissions: Option<Vec<String>>,
    /// 编译期 feature（`--features a,b`，可重复书写；逗号或空白分隔、去重保序）。
    /// 三端同时生效：桌面走 `cargo build --features`、web 作为 wasm-pack 的 `[EXTRA_OPTIONS]`
    /// 转给 cargo、android 经 `build_android.ps1 -Features` 拼进 cargo 命令行。
    features: Vec<String>,
    /// `--no-default-features`：关掉 crate 的默认 feature，只留 `--features` 显式列出的。
    /// 与 cargo / wasm-pack 同名旗标，三端一致。
    no_default_features: bool,
    /// 被打包 crate 名（Cargo package 名）。由位置参数传入；缺省取项目根清单的 `[package] name`，
    /// 虚拟 workspace 根（无 `[package]`）则取目录名（见 [`resolve_pkg`]）。
    pkg: String,
}

/// `--orientation` 的合法取值：`AndroidManifest` 的 `android:screenOrientation` 枚举。
/// 在此白名单校验，避免拼错后拖到 gradle 清单合并阶段才报晦涩错误。
const ORIENTATIONS: &[&str] = &[
    "unspecified",
    "portrait",
    "landscape",
    "sensor",
    "fullSensor",
    "nosensor",
    "sensorPortrait",
    "sensorLandscape",
    "reversePortrait",
    "reverseLandscape",
    "user",
    "userPortrait",
    "userLandscape",
    "fullUser",
    "locked",
];

/// `--permissions` 的合法权限组：每组对应壳工程清单里的 `<uses-permission>`（及配套 `uses-feature`）。
/// 顺序即重写清单时的输出顺序（固定的，使同一取值集合产出逐字节相同的清单）。
const PERMISSION_GROUPS: &[&str] = &["network", "camera", "microphone"];

/// 清单里被 `--permissions` 托管的权限块的起止标记（起始标记只需前缀匹配，可带注释尾巴）。
const PERMISSION_BLOCK_BEGIN: &str = "<!-- hygui:permissions:begin";
const PERMISSION_BLOCK_END: &str = "<!-- hygui:permissions:end -->";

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
    // 先用（可能为空的位置）crate 名作线索定位项目根，再据根补全默认 crate 名。
    let root = repo_root(&opts.pkg);
    let opts = resolve_pkg(opts, &root);
    // 项目根收敛到 cargo 的实际构建根（workspace 根 / 独立 crate 目录 / 容器目录下沉）。
    let root = normalize_root(root, &opts.pkg);
    println!("项目根: {}", root.display());
    println!(
        "被打包 crate: {}（源码目录: {}）",
        opts.pkg,
        crate_dir(&root, &opts.pkg).display()
    );
    // 编译特性显式回显：三端同用一组 feature，日志里留证便于排查「以为开了其实没开」。
    if !opts.features.is_empty() || opts.no_default_features {
        let list = if opts.features.is_empty() {
            "（无显式 feature）".to_string()
        } else {
            opts.features.join(",")
        };
        let ndf = if opts.no_default_features {
            "，默认 feature 已关"
        } else {
            ""
        };
        println!("编译特性: {list}{ndf}");
    }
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
        // ios：仅 Windows/Linux 侧做类型检查 + 生成 Mac 一键包（真出包在 Mac）。
        // 故意不并入 all：iOS 需 `rustup target add aarch64-apple-ios`，未装会使 all 失败。
        Platform::Ios => vec![("ios", build_ios as StepFn)],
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
    build_desktop(root, o, "macos", "macOS")?;
    // 编译成功后组装 .app bundle：现代 macOS 对「非 .app 的裸二进制、从 IDE/终端直接 exec」的
    // GUI 程序，WindowServer 常不合成其窗口（进程健康、is_visible=true 却看不到）；而 `cargo build`
    // 不产出 bundle。故在此补齐，让 `cargo hygui mac` 直接得到可 `open`/双击运行的成品（M19·N5）。
    bundle_mac_app(root, o)
}

/// 把 `cargo build` 产出的 macOS 裸二进制组装成 `<profile>/<app_name>.app`。
///
/// 仅由 [`build_mac`] 调用（上游 [`build_desktop`] 已按主机 OS 拦截，非 mac 主机不会跑到这里），
/// 但函数体跨平台可编译：可执行位用 `#[cfg(unix)]` 守护，`codesign` 尽力而为、失败不阻断。
fn bundle_mac_app(root: &Path, o: &Opts) -> Result<(), String> {
    let pkg = o.pkg.as_str();
    let src_bin = root.join("target").join(prof(o)).join(pkg);
    if !src_bin.is_file() {
        return Err(format!("未找到裸二进制 {}（cargo build 未产出？）", src_bin.display()));
    }
    let (app_name, bundle_id) = mac_bundle_meta(root, pkg);
    let app_dir = root.join("target").join(prof(o)).join(format!("{app_name}.app"));
    let macos_dir = app_dir.join("Contents").join("MacOS");
    let resources_dir = app_dir.join("Contents").join("Resources");

    // 每次重建，避免残留旧 bundle 结构（同 crate 改名/换二进制后旧骨架会误导 LaunchServices）。
    let _ = fs::remove_dir_all(&app_dir);
    fs::create_dir_all(&macos_dir).map_err(|e| format!("创建 {} 失败: {e}", macos_dir.display()))?;
    fs::create_dir_all(&resources_dir).map_err(|e| format!("创建 {} 失败: {e}", resources_dir.display()))?;

    // 资源已随 build.rs 内嵌进二进制（与 Web 字体不同的分发策略），故 bundle 无需另拷 assets/。
    let dst_bin = macos_dir.join(pkg);
    fs::copy(&src_bin, &dst_bin).map_err(|e| format!("拷贝二进制到 bundle 失败: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dst_bin, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("设置可执行位失败: {e}"))?;
    }

    let plist = format!(
r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>{pkg}</string>
    <key>CFBundleIdentifier</key><string>{bundle_id}</string>
    <key>CFBundleName</key><string>{app_name}</string>
    <key>CFBundleDisplayName</key><string>{app_name}</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>0.1.0</string>
    <key>CFBundleVersion</key><string>1</string>
    <key>LSMinimumSystemVersion</key><string>10.13</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
"#
    );
    fs::write(app_dir.join("Contents").join("Info.plist"), plist.as_bytes())
        .map_err(|e| format!("写 Info.plist 失败: {e}"))?;
    fs::write(app_dir.join("Contents").join("PkgInfo"), b"APPL????")
        .map_err(|e| format!("写 PkgInfo 失败: {e}"))?;

    // ad-hoc 签名：给 LaunchServices 一个稳定代码身份，进一步稳化窗口/激活。失败只提示、不阻断
    // （本机自研无 quarantine，不签也能跑）。
    let signed = Command::new("codesign")
        .args(["--force", "--sign", "-"])
        .arg(&app_dir)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if signed {
        println!("   ad-hoc 签名完成");
    } else {
        println!("   跳过 ad-hoc 签名（codesign 不可用/失败，不影响本机运行）");
    }

    let rel = app_dir.strip_prefix(root).unwrap_or(&app_dir);
    println!("   已生成 .app bundle: {}  [{app_name} / {bundle_id}]", rel.display());
    Ok(())
}

/// 读取被打包 crate `Cargo.toml` 里 `[package.metadata.hygui]` 下的字符串键（零依赖行扫描，
/// 与 [`android_package`] 同款判据：只认 `key = "value"`，避免误匹同名前缀键）。
fn cargo_hygui_meta(root: &Path, pkg: &str, key: &str) -> Option<String> {
    let text = fs::read_to_string(crate_dir(root, pkg).join("Cargo.toml")).ok()?;
    for line in text.lines() {
        let l = line.trim();
        let Some(rest) = l.strip_prefix(key) else { continue };
        if !(rest.starts_with(' ') || rest.starts_with('=')) {
            continue;
        }
        if let Some(v) = rest.split('"').nth(1).filter(|s| !s.is_empty()) {
            return Some(v.to_string());
        }
    }
    None
}

/// mac bundle 的显示名与应用标识：优先 `mac-app-name` / `mac-bundle-id`；缺省 app 名取 crate 名，
/// bundle id 沿用 [`android_package`]（其再缺省为 `com.huiyu.<crate 下划线名>`），保持应用身份一致。
fn mac_bundle_meta(root: &Path, pkg: &str) -> (String, String) {
    let app_name = cargo_hygui_meta(root, pkg, "mac-app-name").unwrap_or_else(|| pkg.to_string());
    let bundle_id = cargo_hygui_meta(root, pkg, "mac-bundle-id").unwrap_or_else(|| android_package(root, pkg));
    (app_name, bundle_id)
}

/// 桌面三档：`cargo build -p <pkg> --bin <pkg>`（crate 名来自 Opts.pkg，cwd 取 crate 源码目录），
/// 按 `--fast`/默认切档；但 GUI 依赖本机系统库（X11/Cocoa/Win32），不做跨系统交叉——按主机 OS 拦截并提示。
fn build_desktop(root: &Path, o: &Opts, want_os: &str, label: &str) -> Result<(), String> {
    if env::consts::OS != want_os {
        return Err(format!(
            "{label} 产物依赖对应平台的 GUI 系统库，需在 {label} 主机（或对应 CI runner）上打包；当前主机: {}",
            env::consts::OS
        ));
    }
    let pkg = o.pkg.as_str();
    let mut cmd = Command::new("cargo");
    // cwd 取 crate 源码目录而非项目根：非 workspace 下二分相同；容器目录（根只是装着 crate 的那层）
    // 也能直接构建；workspace 成员仍会自然上溯到同一工作区，产物照旧落 `<工作区根>/target`。
    cmd.current_dir(crate_dir(root, pkg))
        .args(["build", "-p", pkg, "--bin", pkg]);
    apply_profile(&mut cmd, o);
    apply_features(&mut cmd, o);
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
    // wasm-pack 认的是「crate 目录」而非包名：workspace 下为 `<根>/<crate>/`，非 workspace 下就是根本身。
    let crate_path = crate_dir(root, pkg);
    // 产物统一落 target/web/<crate>/（index.html + assets/js），不污染源码 crate 目录。
    let web_root = root.join("target").join("web").join(pkg);
    let out_dir = web_root.join("assets").join("js");
    write_web_host(&web_root, pkg)?;
    // 字体不进 wasm（体积大头），拷到产物目录并写清单供宿主页 init() 前预取。
    let staged = stage_web_fonts(root, pkg, &web_root)?;
    println!("   外置资源: {staged} 项随产物分发（assets/hygui-assets.json）");
    let mut cmd = Command::new("wasm-pack");
    cmd.current_dir(root)
        .arg("build")
        .arg(&crate_path)
        .args(["--target", "web", "--out-dir"])
        .arg(&out_dir);
    // wasm-pack 无自定义 profile 概念：--debug→--dev，其余走其 release（--fast 对 web 无效）。
    if o.debug {
        cmd.arg("--dev");
    }
    // wasm-pack 0.13 没有 --features 旗标：它把位置参数 `[EXTRA_OPTIONS]` 原样转给 `cargo build`，
    // 故 feature 选择按 `--features a,b` / `--no-default-features` 追加在末尾（实测两种写法都不报解析错，
    // 但显式放在最后才不会与 wasm-pack 自身选项混淆）。
    apply_features(&mut cmd, o);
    run(&mut cmd, "wasm-pack build（web/wasm → target/web/<crate>/assets/js）")?;
    // 播放器库/适配层紧跟 wasm-pack 写出：保证 debug/release 产物都自带，且不被其输出目录处理影响。
    write_web_vendor(&web_root)?;
    println!("   播放器库: hls.js + mpegts.js + 适配层 → assets/js/vendor/");
    // release 产物：生成 brotli+gzip 旁挂供静态服务器直传（首屏下载量大幅降低）。debug 跳过（求快）。
    if !o.debug {
        precompress_web(&web_root);
    }
    Ok(())
}

/// 用内嵌的 Node 脚本给 web 产物目录生成 `.br`/`.gz` 旁挂文件（部署预压缩）。
/// 尽力而为：缺 node、或脚本非零退出，都只打印提示、不改打包成功与否——旁挂只是部署优化，
/// 产物本体（未压的 .wasm/.js/字体）始终可用，服务器开 on-the-fly gzip 也能跑。
fn precompress_web(web_root: &Path) {
    if env::var_os("HYGUI_NO_PRECOMPRESS").is_some_and(|v| !v.is_empty()) {
        println!("   已按 HYGUI_NO_PRECOMPRESS 跳过部署预压缩");
        return;
    }
    // 探测 node（与 wasm-pack 同理，缺失给指引而非透出一条难读的 spawn 错误）。
    let ok = Command::new("node")
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        println!("   跳过部署预压缩（未找到 node）；安装 Node.js 后重跑即可产出 .br/.gz 旁挂");
        return;
    }
    let mut p = env::temp_dir();
    p.push("hygui_precompress.cjs");
    if fs::write(&p, WEB_PRECOMPRESS).is_err() {
        println!("   跳过部署预压缩（内嵌脚本落临时文件失败）");
        return;
    }
    println!("==> node 预压缩（brotli -q11 + gzip → .br/.gz 旁挂）");
    match Command::new("node").arg(&p).arg(web_root).status() {
        Ok(s) if s.success() => println!(
            "   部署提示：请用支持静态预压缩的服务器直传旁挂（nginx gzip_static/brotli_static、\n\
             \x20    Caddy `encode`、Netlify/Vercel 自动）；本地 http-server 需现压则加 --gzip。"
        ),
        Ok(s) => println!("   预压缩未完成（node 退出码 {:?}），不影响产物本体", s.code()),
        Err(e) => println!("   预压缩启动失败: {e}（不影响产物本体）"),
    }
}

/// Android 壳工程目录（**单一事实源**）：新路径 `target/android/<pkg>`，与 Web 的
/// `target/web/<pkg>`、iOS 的 `target/ios-bundle` 同构，不再污染源码 crate 目录。
///
/// 兼容策略：旧路径 `<pkg>/android/` **只要存在就原样优先沿用**（不迁移、不覆盖）——它可能是用户
/// 已定制的壳，自动搬动等于破坏「已存在视为定制」这条既有不变式；两处并存时以旧路径为准，
/// 由 [`notice_legacy_android_dir`] 打一行提示。判据只看存在性，故同一进程内多次调用结果一致
/// （脚手架/注入 wrapper 与下游函数拿到的是同一个目录）。
fn android_shell_dir(root: &Path, pkg: &str) -> PathBuf {
    let legacy = crate_dir(root, pkg).join("android");
    if legacy.exists() {
        return legacy;
    }
    root.join("target").join("android").join(pkg)
}

/// 遗留壳目录存在时提示一次：本次沿用它，迁入 target 由用户自行删除旧目录决定（工具不搬动）。
fn notice_legacy_android_dir(root: &Path, pkg: &str) {
    if crate_dir(root, pkg).join("android").is_dir() {
        println!(
            "   提示: 检测到遗留壳目录 {p}/android/，本次原样沿用它；新壳默认生成到 target/android/{p}/。\n\
             \x20    如需迁入 target，自行删除 {p}/android/ 后重新打包即可（工具不会自动搬动定制壳）。",
            p = pkg
        );
    }
}

fn build_android(root: &Path, o: &Opts) -> Result<(), String> {
    // 缺壳工程时，用内嵌模板脚手架生成（已存在则原样使用，视为定制壳不覆盖）。
    notice_legacy_android_dir(root, &o.pkg);
    let android_dir = android_shell_dir(root, &o.pkg);
    if !android_dir.exists() {
        println!(
            "   未检测到 {}，从内嵌模板生成壳工程（NativeActivity 子类 + SAF 回投 Activity）…",
            android_dir.display()
        );
        scaffold_android(root, &o.pkg)?;
    } else {
        // 已有壳（含遗留位置）不脚手架，但 `local.properties` 仍按「只补缺不覆盖」补上：
        // 它是以往唯一工具不生成、丢了就要手补的文件（历史上 `git clean -xdf` 删掉它直接
        // 导致 NDK not found），现已可按环境变量重建。
        write_local_properties(&android_dir);
    }
    // 权限声明按打包参数重写清单（必须在 gradle 之前）：只改标记块，其余清单内容原样保留。
    if let Some(groups) = &o.permissions {
        match apply_manifest_permissions(&android_dir, groups)? {
            true => println!(
                "   清单权限 <- {}",
                if groups.is_empty() { "none".to_string() } else { groups.join(",") }
            ),
            false => {
                println!(
                    "   警告: {}/app/src/main/AndroidManifest.xml 缺少 hygui:permissions 标记，",
                    android_dir.display()
                );
                println!("         --permissions 未生效（老壳工程需自补标记行，见 ReadMe §10.3）");
            }
        }
    }
    // 统一注入内嵌 Gradle Wrapper（钉定版本），使打包不依赖本机安装的 gradle。
    ensure_gradle_wrapper(root, &o.pkg)?;
    // release 签名身份同为工具托管生成物（debug 走 SDK 的 debug keystore，无需生成）。
    // 返回 true 表示本次由工具补齐了配置（人工配置已存在则原样尊重）。
    let generated_signing = if o.debug || o.no_sign {
        false
    } else {
        ensure_signing(&android_dir)?
    };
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
    // crate 源码目录：非 workspace（独立 crate）下它就是根，脚本据此修正遗留壳目录与新鲜度检查。
    cmd.arg("-CrateDir").arg(crate_dir(root, &o.pkg));
    // 编译特性：脚本把它们拼进 `cargo build` 命令行（逗号列表走 -Features，与 CLI 的 --features a,b 同形）。
    if o.no_default_features {
        cmd.arg("-NoDefaultFeatures");
    }
    if !o.features.is_empty() {
        cmd.arg("-Features").arg(o.features.join(","));
    }
    if o.fast && !o.debug {
        cmd.arg("-Fast");
    }
    if !o.debug {
        cmd.arg("-Release");
    }
    if o.aab {
        cmd.arg("-Aab");
    }
    if !o.orientation.is_empty() {
        // 方向经 gradle 属性 -> 清单占位符落地；老壳工程可能还没有占位符（模板加入前生成的）。
        if !manifest_has_orientation_placeholder(&android_dir) {
            println!(
                "   警告: {}/app/src/main/AndroidManifest.xml 缺少 ${{screenOrientation}} 占位符，",
                android_dir.display()
            );
            println!("         --orientation 不会生效（老壳工程需自补，见 ReadMe §10.3）");
        }
        cmd.arg("-Orientation").arg(&o.orientation);
    }
    run(&mut cmd, "build_android.ps1（NDK 交叉编译 → jniLibs → gradle）")?;
    if !o.debug {
        // 提示需与实际签名状态一致（AGP 只看壳目录里 keystore.properties 是否存在）。
        if generated_signing {
            println!(
                "   release 已签名（工具生成的开发用身份，密钥持久化于 {}）",
                signing_home().display()
            );
            println!(
                "   正式发布请换自有密钥：删掉该目录与 {}/keystore.properties 后自写该文件。",
                android_dir.display()
            );
        } else if android_dir.join("keystore.properties").is_file() {
            println!(
                "   release 已按 {}/keystore.properties 签名（升级安装需沿用同一 keystore，换密钥就得先卸载）",
                android_dir.display()
            );
        } else {
            println!(
                "   提示: release 未签名（--no-sign 或未能自动生成）；自备 {}/keystore.properties",
                android_dir.display()
            );
            println!("         需含 storeFile/storePassword/keyAlias/keyPassword（PKCS12 的 key 口令需与 store 口令同值）。");
        }
    }
    Ok(())
}

/// 壳工程清单是否已接入方向占位符。模板新版本才有；老壳未补时 `--orientation` 会被静默忽略，
/// 故打包前先探一次并明确告警（清单合并阶段不会因“属性没被引用”报错）。
fn manifest_has_orientation_placeholder(android_dir: &Path) -> bool {
    let manifest = android_dir
        .join("app")
        .join("src")
        .join("main")
        .join("AndroidManifest.xml");
    fs::read_to_string(&manifest)
        .map(|t| t.contains("${screenOrientation}"))
        .unwrap_or(false)
}

/// 解析 `--permissions` 的逗号分隔取值，归一化为权限组列表（按 [`PERMISSION_GROUPS`] 固定排序、去重）。
///
/// `all` 展开为三组全开；`none`（或空串）得空表 = 清单不声明任何权限；其余同义词
/// （`internet` / `cam` / `mic` ...）落到对应组上。未知取值直接报错，避免拼错后静默少声明权限。
fn parse_permission_list(raw: &str) -> Result<Vec<String>, String> {
    let mut want: Vec<&str> = Vec::new();
    for token in raw.split(',') {
        let t = token.trim().to_ascii_lowercase();
        let group = match t.as_str() {
            "" => continue,
            "all" => {
                want.extend(PERMISSION_GROUPS.iter().copied());
                continue;
            }
            "none" | "no" | "off" => continue,
            "network" | "internet" => "network",
            "camera" | "cam" => "camera",
            "microphone" | "mic" | "record-audio" | "record_audio" => "microphone",
            other => {
                return Err(format!(
                    "未知的 --permissions 取值 `{other}`；可选: all | none | {}",
                    PERMISSION_GROUPS.join(" | ")
                ))
            }
        };
        if !want.contains(&group) {
            want.push(group);
        }
    }
    Ok(PERMISSION_GROUPS
        .iter()
        .filter(|g| want.contains(g))
        .map(|g| g.to_string())
        .collect())
}

/// 解析 `--features` 的取值：逗号或空白分隔，累积进 `out`（重复项按首次出现保序去重）。
///
/// 允许 `--features a,b` 与重复书写 `--features a --features b` 两种形式。纯空白取值报参数错误——
/// 静默忽略会让人误以为 feature 已生效，实际却按默认档在编。与权限列表不同，feature 名不做
/// 白名单校验（由 crate 自己定义，形如 `dep:serde` / `dep/feat` 的语法也合法）。
fn push_features(out: &mut Vec<String>, raw: &str) -> Result<(), String> {
    let mut seen_any = false;
    for token in raw.split(|c: char| c == ',' || c.is_whitespace()) {
        let name = token.trim();
        if name.is_empty() {
            continue;
        }
        seen_any = true;
        if !out.iter().any(|f| f == name) {
            out.push(name.to_string());
        }
    }
    if !seen_any {
        return Err("`--features` 的取值为空；示例: --features wgpu,3d".into());
    }
    Ok(())
}

/// 某权限组在清单里的声明行（含配套 `uses-feature required=false`：缺了会让无摄像头/麦克风的
/// 设备装不上，与模板原意一致）。
fn permission_manifest_lines(group: &str) -> &'static [&'static str] {
    match group {
        "network" => &["<uses-permission android:name=\"android.permission.INTERNET\" />"],
        "camera" => &[
            "<uses-permission android:name=\"android.permission.CAMERA\" />",
            "<uses-feature android:name=\"android.hardware.camera\" android:required=\"false\" />",
        ],
        "microphone" => &[
            "<uses-permission android:name=\"android.permission.RECORD_AUDIO\" />",
            "<uses-feature android:name=\"android.hardware.microphone\" android:required=\"false\" />",
        ],
        _ => &[],
    }
}

/// 按 `--permissions` 重写壳工程清单里被标记包裹的 `<uses-permission>` 块。
///
/// 返回 `Ok(false)` 表示清单里没有标记行（模板加入前生成的老壳工程 / 人为定制）：此时**不改清单**，
/// 由调用方提示用户自补（与 `--orientation` 的占位符探测同策略）。内容未变则不重写，保留文件 mtime。
fn apply_manifest_permissions(android_dir: &Path, groups: &[String]) -> Result<bool, String> {
    let manifest = android_dir
        .join("app")
        .join("src")
        .join("main")
        .join("AndroidManifest.xml");
    let text = fs::read_to_string(&manifest)
        .map_err(|e| format!("读取清单 {} 失败: {e}", manifest.display()))?;
    let Some(begin) = text.find(PERMISSION_BLOCK_BEGIN) else { return Ok(false) };
    let Some(begin_nl) = text[begin..].find('\n') else { return Ok(false) };
    let body_start = begin + begin_nl + 1;
    let Some(end_rel) = text[body_start..].find(PERMISSION_BLOCK_END) else { return Ok(false) };
    let end_hit = body_start + end_rel;
    // end 标记行的前导缩进属「标记行」而非块内容：回退到该行行首，否则重写会把缩进吃掉。
    let body_end = text[body_start..end_hit]
        .rfind('\n')
        .map(|i| body_start + i + 1)
        .unwrap_or(end_hit);
    // 保持壳工程原有换行风格（Windows 上脚手架出来的是 CRLF）。
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    // 块内容 = 各组的声明行（4 空格缩进），不额外插注释：模板默认块与 `--permissions all` 的
    // 生成结果必须逐字相同，否则每个新工程第一次打包都会无谓改写清单（见同名单测）。
    let mut block = String::new();
    for group in groups {
        for line in permission_manifest_lines(group) {
            block.push_str("    ");
            block.push_str(line);
            block.push_str(nl);
        }
    }
    if text[body_start..body_end] == block {
        return Ok(true);
    }
    let mut out = String::with_capacity(text.len() + block.len());
    out.push_str(&text[..body_start]);
    out.push_str(&block);
    out.push_str(&text[body_end..]);
    fs::write(&manifest, out).map_err(|e| format!("写回清单 {} 失败: {e}", manifest.display()))?;
    Ok(true)
}

/// iOS：调用仓内 `scripts/ios/build_ios_windows.ps1`（非 Mac 侧类型检查 + 生成 Mac 一键包）。
/// 该脚本按自身位置推导仓根、并拷贝同目录的 `ios-shell/` 与 `package_ios_mac.sh`，故必须
/// 就地执行仓内脚本（不能像 Android 那样把脚本落临时文件——临时位置会丢失同目录依赖）。
/// 真出 `.app/.ipa` 仍需 Mac + Xcode（见脚本输出的下一步指引）。
fn build_ios(root: &Path, o: &Opts) -> Result<(), String> {
    let script = root.join("scripts").join("ios").join("build_ios_windows.ps1");
    if !script.is_file() {
        return Err(format!(
            "未找到 iOS 打包脚本 {}（iOS 流水线依赖仓内 scripts/ios/，请在仓内运行）",
            script.display()
        ));
    }
    // Windows 用自带 powershell，其余需 pwsh（PowerShell 7+），与 Android 分支一致。
    let ps = if env::consts::OS == "windows" { "powershell" } else { "pwsh" };
    let mut cmd = Command::new(ps);
    cmd.current_dir(root)
        .args(["-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script);
    cmd.arg("-Crate").arg(&o.pkg);
    // 库名 = crate 名下划线形（脚本默认按 example；非默认 crate 需显式传）。
    cmd.arg("-LibName").arg(o.pkg.replace('-', "_"));
    if o.debug {
        cmd.arg("-Dev");
    }
    run(&mut cmd, "build_ios_windows.ps1（iOS 类型检查 → 生成 target/ios-bundle）")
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

/// 把 feature 选择附加到 cargo / wasm-pack 命令行。
///
/// 两者旗标同名（`--features` / `--no-default-features`）：wasm-pack 把它当 `[EXTRA_OPTIONS]` 转给
/// `cargo build`，所以 web 端不需要额外适配；android 端由 `build_android.ps1` 按同名参数拼接。
fn apply_features(cmd: &mut Command, o: &Opts) {
    if o.no_default_features {
        cmd.arg("--no-default-features");
    }
    if !o.features.is_empty() {
        cmd.arg("--features").arg(o.features.join(","));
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

/// 未用位置参数指定 crate 名时的自动推导，以及「位置参数与清单包名」的对齐：
/// - 缺省：项目根清单的 `[package] name`（**独立 crate** 自成一根，读清单最准）；虚拟 workspace 根
///   没有 `[package]` → 退回根目录名（普通约定：目录名即成员名）；
/// - 显式传入的名字若与清单包名只差 `-`/`_`（如目录名 `my-app`、包名 `my_app`），按清单修正：
///   `cargo build -p` 不认形变名，不修正会报「包不存在」。
fn resolve_pkg(mut o: Opts, root: &Path) -> Opts {
    if o.pkg.is_empty() {
        // 独立 crate：根清单的 `[package] name` 才是真包名（目录名常与它不同形）；
        // 虚拟 workspace 根没有 `[package]`，退回目录名（成员约定）。
        o.pkg = if is_standalone_crate(root) {
            cargo_package_name(&root.join("Cargo.toml"))
        } else {
            None
        }
        .unwrap_or_else(|| {
            root.file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default()
        });
    }
    if let Some(name) = cargo_package_name(&crate_dir(root, &o.pkg).join("Cargo.toml")) {
        if name != o.pkg && same_crate_name(&name, &o.pkg) {
            o.pkg = name;
        }
    }
    o
}

/// 把项目根收敛到 cargo 的实际构建根：
/// - 自身有 `Cargo.toml`（workspace 根 / **独立 crate**）→ 就是它，`target/` 也在它下面；
/// - 自身只是容器目录（如 `~/code/` 下只放着 `my_app/`）→ 下沉到 crate 目录，否则 `target/` 与
///   `cargo build -p` 的工作区都会错位。
fn normalize_root(root: PathBuf, pkg: &str) -> PathBuf {
    if root.join("Cargo.toml").is_file() {
        return root;
    }
    let nested = root.join(pkg);
    if nested.join("Cargo.toml").is_file() {
        return nested;
    }
    root
}

/// 被打包 crate 的源码目录（托管生成物、资源、清单元数据都落在这里）：
/// workspace 布局为 `<root>/<pkg>/`，**非 workspace**（独立 crate）为 `<root>/` 本身。
/// 判据是清单实际位置 + 包名匹配，两者并存时不会误判。
fn crate_dir(root: &Path, pkg: &str) -> PathBuf {
    let nested = root.join(pkg);
    if nested.join("Cargo.toml").is_file() {
        return nested;
    }
    if is_standalone_crate(root) && package_name_matches(root, pkg) {
        return root.to_path_buf();
    }
    // 两者都不匹配：保留 `<root>/<pkg>`，让下游报错信息指向用户预期位置。
    nested
}

/// `dir` 的清单包名是否等于（或 `-`/`_` 形变等于）`pkg`。
fn package_name_matches(dir: &Path, pkg: &str) -> bool {
    cargo_package_name(&dir.join("Cargo.toml")).is_some_and(|n| same_crate_name(&n, pkg))
}

/// `dir` 是否是**独立 crate**（清单就在该目录、且不属于上层 workspace）——
/// 判据与 cargo 一致：清单里有 `[package]`，且要么自身声明了 `[workspace]`（cargo 的 opt-out），
/// 要么上层根本没有清单。workspace 成员不满足（上层有清单但未声明 opt-out），
/// 因此不会把成员目录误当成「根即 crate」，避免往成员目录写托管生成物。
fn is_standalone_crate(dir: &Path) -> bool {
    let manifest = dir.join("Cargo.toml");
    if cargo_package_name(&manifest).is_none() {
        return false;
    }
    if declares_workspace(&manifest) {
        return true;
    }
    !has_enclosing_manifest(dir)
}

/// 清单是否声明了 `[workspace]` 段（自成工作区 / 脱离上层工作区）。
fn declares_workspace(manifest: &Path) -> bool {
    fs::read_to_string(manifest)
        .map(|t| t.lines().any(|l| l.trim().replace(' ', "") == "[workspace]"))
        .unwrap_or(false)
}

fn has_enclosing_manifest(dir: &Path) -> bool {
    let mut p = dir.parent();
    while let Some(d) = p {
        if d.join("Cargo.toml").is_file() {
            return true;
        }
        p = d.parent();
    }
    false
}

/// 读取清单 `[package] name`（虚拟 workspace 根没有该段 → `None`）；零依赖行扫描，
/// 只认 `[package]` 段内的顶层 `name`，不会误取 `[package.metadata]` 或依赖名。
fn cargo_package_name(manifest: &Path) -> Option<String> {
    let text = fs::read_to_string(manifest).ok()?;
    let mut in_package = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            in_package = l.replace(' ', "") == "[package]";
            continue;
        }
        if !in_package {
            continue;
        }
        let Some(rest) = l.strip_prefix("name") else { continue };
        if !(rest.starts_with(' ') || rest.starts_with('=')) {
            continue;
        }
        // TOML 字符串两种写法：`name = "x"` / `name = 'x'`
        let quoted = rest.split('"').nth(1).or_else(|| rest.split('\'').nth(1));
        if let Some(v) = quoted.filter(|s| !s.is_empty()) {
            return Some(v.to_string());
        }
    }
    None
}

/// crate 名等价判定：目录名与包名常不同形（`my-app` vs `my_app`），cargo 包名也不区分 `-`/`_`。
fn same_crate_name(a: &str, b: &str) -> bool {
    a == b || a.replace('-', "_") == b.replace('-', "_")
}

/// 打包成功后打印该平台产物清单（相对仓根路径 + 体积）。
fn report_artifacts(root: &Path, o: &Opts, name: &str) {
    // macOS 优先且仅把 .app bundle 列为产物：现代 macOS 只正常合成「bundle 身份」的窗口，
    // 裸二进制被 IDE/终端直接 exec 时常遭 WindowServer 拒绝合成（进程活着却看不到窗），
    // 故不把 `target/<profile>/<pkg>` 列为可执行入口，防误跑（M19·N5）。
    if name.starts_with("macOS") {
        let (app_name, _) = mac_bundle_meta(root, &o.pkg);
        let app = root.join("target").join(prof(o)).join(format!("{app_name}.app"));
        if app.is_dir() {
            let rel = app.strip_prefix(root).unwrap_or(&app);
            let bin_rel = format!("target/{}/{}", prof(o), o.pkg);
            println!("   产物清单 (macOS):");
            println!("     ✅ .app bundle: {}  ← 以此为准", rel.display());
            println!("       运行: open \"{}\"  （或访达双击；IDE 请配 Shell Script 运行配置执行该 open）", app.display());
            println!("       注意: 裸二进制 {} 仅供 bundle 内部使用，请勿直接运行（非 bundle 身份窗口常被系统拒绝）", bin_rel);
        } else {
            println!("   产物清单: 未找到 .app bundle（请检查上方组包日志）");
        }
        return;
    }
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
        // 产物清单含外置资源（字体 + 清单），便于核对「整目录分发」到底缺了什么。
        let mut exts = vec!["html", "js", "wasm", "json"];
        exts.extend_from_slice(WEB_ASSET_EXTS);
        collect(&root.join("target").join("web").join(&o.pkg), &exts)
    } else if name == "android" {
        let out = android_shell_dir(root, &o.pkg)
            .join("app")
            .join("build")
            .join("outputs");
        collect(&out, &["apk", "aab"])
    } else if name == "ios" {
        // 非 Mac 侧产物是「Mac 一键包」目录（ios-shell + package_ios_mac.sh + 可选 .a）；
        // Mac 侧（含 repo 模式）的全部临时/最终产物也统一落在 target/ios-bundle/ 下
        // （package_ios_mac.sh 先物化再构建），Mac 端产出的 .ipa 一并列入清单。
        collect(
            &root.join("target").join("ios-bundle"),
            &["yml", "sh", "plist", "m", "h", "a", "entitlements", "ipa"],
        )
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
                } else if p.extension().and_then(|s| s.to_str()).is_some_and(|e| exts.contains(&e)) {
                    out.push(p);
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

/// 用内嵌模板在 [`android_shell_dir`] 指定的目录生成壳工程（NativeActivity 子类 + SAF Activity，
/// 占位符替换后写出）；仅在目标目录不存在时被调用，故不会覆盖定制壳。
fn scaffold_android(root: &Path, pkg: &str) -> Result<(), String> {
    let crate_under = pkg.replace('-', "_");
    let package = android_package(root, pkg);
    let dest = android_shell_dir(root, pkg);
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
    write_local_properties(&dest);
    println!("   已生成壳工程: {}（package={package}）", dest.display());
    Ok(())
}

/// 按 `ANDROID_HOME` / `ANDROID_SDK_ROOT` 生成壳工程的 `local.properties`（已存在则不覆盖，所以下游
/// 可当幂等的「只补缺」调用，包括已有的定制壳）。
///
/// 该文件原本是唯一「机器本地、工具不生成」的一项；壳工程搬进 `target/` 后会被 `cargo clean`
/// 连带删掉，继要求手补 `sdk.dir` 就等于每次 clean 后重新配一次 SDK（历史上它被误删会直接报
/// `NDK not found`），故改为自动生成。
/// 两个环境变量都没时不写空文件：[`android_sdk_dir`] 与 `build_android.ps1` 本身都有 env 回退
/// 与自动发现，缺该文件照常能跑。
///
/// 值按 Java properties 规则转义（`\` → `\\`、`:` → `\:`），与读取侧的反向还原互为逆操作；
/// 内容保持纯 ASCII（`java.util.Properties` 按 ISO-8859-1 解码字节流）。
fn write_local_properties(android_dir: &Path) {
    let lp = android_dir.join("local.properties");
    if lp.is_file() {
        return;
    }
    let Some(sdk) = ["ANDROID_HOME", "ANDROID_SDK_ROOT"]
        .into_iter()
        .find_map(|k| env::var_os(k).filter(|v| !v.is_empty()))
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
    else {
        println!("   提示: 无 local.properties 且未设 ANDROID_HOME / ANDROID_SDK_ROOT（脚本会自动发现 SDK）");
        return;
    };
    let sdk = sdk.display().to_string();
    // 先转义反斜杠、再转义冒号：颠倒会把 `\:` 的补符二次双转义。
    let escaped = sdk.replace('\\', "\\\\").replace(':', "\\:");
    let body = format!(
        "# Generated by huiyu-gui-build (sdk.dir from ANDROID_HOME / ANDROID_SDK_ROOT).\nsdk.dir={escaped}\n"
    );
    match fs::write(&lp, body.as_bytes()) {
        Ok(()) => println!("   local.properties <- sdk.dir={sdk}"),
        Err(e) => println!("   提示: 写入 local.properties 失败 {}: {e}", lp.display()),
    }
}

/// 补齐 crate 的编译期输入 `build.rs` 与 `app.manifest`（Windows 产物的 PerMonitorV2 DPI 声明）。
/// 只补缺失、绝不覆盖已有副本（用户定制）；build.rs 在非 windows/msvc 目标自行短路，故各平台
/// 统一调用无副作用（web/android 交叉编译也会跑该脚本，仅不追加链接参数）。
///
/// crate 目录由 [`crate_dir`] 判定：workspace 成员在 `<根>/<crate>/`，**非 workspace 独立 crate**
/// 就是项目根本身（清单直接在根上），两种布局的生成物均落在源码目录旁。
fn ensure_compile_inputs(root: &Path, pkg: &str) -> Result<(), String> {
    let dir = crate_dir(root, pkg);
    if !dir.join("Cargo.toml").is_file() {
        return Err(format!(
            "未找到 crate 清单 {}；请确认位置参数 crate 名，或用 HYGUI_ROOT 指定项目根（workspace 根或独立 crate 目录）",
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
/// 这里再补 `target/android/<pkg>/` 壳工程并注入 Gradle Wrapper），供「只用 cargo run / IDE 启动」的开发流程使用。
fn init_project(root: &Path, pkg: &str) -> Result<(), String> {
    notice_legacy_android_dir(root, pkg);
    let android_dir = android_shell_dir(root, pkg);
    let on_legacy = android_dir == crate_dir(root, pkg).join("android");
    if android_dir.exists() {
        println!("   已存在 {}，原样保留（不覆盖定制壳）", android_dir.display());
        write_local_properties(&android_dir);
    } else {
        println!("   未检测到 {}，从内嵌模板生成壳工程…", android_dir.display());
        scaffold_android(root, pkg)?;
    }
    ensure_gradle_wrapper(root, pkg)?;
    println!("   已注入内嵌 Gradle Wrapper（钉定 gradle 8.7，首次运行联网拉取）");
    // 签名配置顺手补齐；失败（如找不到 keytool）只作提示、不阻断 init（真正打包时会重试并显式报错）。
    match ensure_signing(&android_dir) {
        Ok(true) => {}
        Ok(false) => println!("   已存在 keystore.properties，原样保留（不覆盖人工签名配置）"),
        Err(msg) => println!("   提示: 未自动生成 release 签名配置——{msg}"),
    }
    if on_legacy {
        println!("   提示: 本次沿用遗留壳目录（不受 `cargo clean` 影响，定制壳长期保留）；");
        println!("          新壳位置为 target/android/{}/，删除遗留目录即自动迁回", pkg);
    } else {
        println!("   提示: 壳工程位于 target/ 下，`cargo clean` 会连带删除（签名身份在仓库外，不受影响）；");
        println!("          local.properties 由脚手架按 ANDROID_HOME / ANDROID_SDK_ROOT 自动补齐，未设时脚本自行发现 SDK");
    }
    Ok(())
}

/// android 壳工程的应用包名（namespace / applicationId）：优先取 crate `Cargo.toml` 中
/// `[package.metadata.hygui]` 下的 `android-package = "…"`（本仓 example 借此保住已发布应
/// 用身份），缺省 `com.huiyu.<crate 下划线名>`。壳内 Java 类 FQN 固定为
/// `com.huiyu.gui.example.HuiyuActivity`（platform-android 硬编码其 JNI 符号），与该包名无关。
fn android_package(root: &Path, pkg: &str) -> String {
    let fallback = format!("com.huiyu.{}", pkg.replace('-', "_"));
    let Ok(text) = fs::read_to_string(crate_dir(root, pkg).join("Cargo.toml")) else {
        return fallback;
    };
    for line in text.lines() {
        let l = line.trim();
        let Some(rest) = l.strip_prefix("android-package") else { continue };
        // 只认 `android-package =` / `android-package  =`，避免误匹同名前缀键。
        if !(rest.starts_with(' ') || rest.starts_with('=')) {
            continue;
        }
        if let Some(v) = rest.split('"').nth(1).filter(|s| !s.is_empty()) {
            return v.to_string();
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

/// 把 Web 端播放器库（hls.js / mpegts.js）与适配层写出到 `<web_root>/assets/js/vendor/`。
/// 宿主页 index.html 以普通 script 同步加载这三个文件，保证 wasm 初始化时
/// `window.__hyguiVideo` 已就绪；Rust 侧仅通过该对象分派，不感知库 API。
///
/// 脚本末尾的 `sourceMappingURL` 注释在写盘时剥离（见 [`strip_source_map`]）：上游 dist 与
/// `.map` 配套发布，但本项目把 vendor 用 include_bytes 内嵌进本工具，MB 级的 map 只服务
/// 「开着 DevTools 调试这两个库」，不值得内嵌；不剥离则浏览器会去拉缺失的 map，在开发
/// 服务器日志里刷 404。
fn write_web_vendor(web_root: &Path) -> Result<(), String> {
    let dir = web_root.join("assets").join("js").join("vendor");
    fs::create_dir_all(&dir).map_err(|e| format!("创建播放器库目录 {} 失败: {e}", dir.display()))?;
    for (name, bytes) in WEB_VENDOR_FILES {
        // 只处理脚本；许可/说明文本原样落盘。
        let body = if name.ends_with(".js") { strip_source_map(bytes) } else { *bytes };
        let path = dir.join(name);
        // 内容由 include_bytes 钉定：大小一致视为已就位，跳过重写（大文件产物每次构建不必重拷）。
        if fs::metadata(&path).is_ok_and(|m| m.len() == body.len() as u64) {
            continue;
        }
        fs::write(&path, body)
            .map_err(|e| format!("写入播放器库 {} 失败: {e}", path.display()))?;
    }
    Ok(())
}

/// 去掉脚本末尾的 `//# sourceMappingURL=…` 注释行（取舍见 [`write_web_vendor`]）。
///
/// 只处理「独立成行且之后到文件末尾只剩空白」的情况——压缩代码的单行体里也可能出现
/// 同样文本（字符串常量/正则），不满足条件即原样返回，避免把有效代码截掉。
fn strip_source_map(bytes: &[u8]) -> &[u8] {
    const MARK: &[u8] = b"//# sourceMappingURL=";
    let Some(pos) = bytes.windows(MARK.len()).rposition(|w| w == MARK) else {
        return bytes;
    };
    // 注释必须位于行首（文件开头 / LF / CRLF 之后），并连同其行首的换行一起截掉。
    let line_start = if pos == 0 {
        0
    } else if pos >= 2 && &bytes[pos - 2..pos] == b"\r\n" {
        pos - 2
    } else if matches!(bytes[pos - 1], b'\n' | b'\r') {
        pos - 1
    } else {
        return bytes;
    };
    // 注释行之后必须只剩空白：否则说明匹配到的是代码里的同名字符串，不能截断。
    let line_end = bytes[pos..].iter().position(|&b| b == b'\n').map_or(bytes.len(), |i| pos + i);
    if !bytes[line_end..].iter().all(|b| b.is_ascii_whitespace()) {
        return bytes;
    }
    &bytes[..line_start]
}

/// 把 Web 不内嵌的字体按原相对路径拷进产物目录，并写资源清单 `assets/hygui-assets.json`。
///
/// 清单是相对 URL 的 JSON 数组（键与 build.rs 的内嵌键一致，均为 `assets/<相对路径>`），
/// 宿主页据此逐个 fetch 进 `window.__hyguiAssets`，wasm 内 `PrefetchAssetProvider` 同步取字节。
/// 没有字体时仍写空清单——宿主页要的是「清单必然存在」这一不变式（缺失即部署不完整，硬报错）。
fn stage_web_fonts(root: &Path, pkg: &str, web_root: &Path) -> Result<usize, String> {
    // 资源随 crate 归档：<crate>/assets（与 build.rs 内嵌、#[view] 宏同一目录约定）。
    let assets_root = crate_dir(root, pkg).join("assets");
    let mut keys: Vec<String> = Vec::new();
    if assets_root.is_dir() {
        for path in collect(&assets_root, WEB_ASSET_EXTS) {
            let Ok(rel) = path.strip_prefix(&assets_root) else { continue };
            // 与 build.rs 同一归一化规则：键用 `/` 分隔，跨平台一致。
            let key = format!("assets/{}", rel.to_string_lossy().replace('\\', "/"));
            let dest = web_root.join(&key);
            if let Some(d) = dest.parent() {
                fs::create_dir_all(d)
                    .map_err(|e| format!("创建资源目录 {} 失败: {e}", d.display()))?;
            }
            // 字体大而稳定：目标已存在且大小相同、且不旧于源，则视为已就位，跳过重复拷贝
            // （整份 CJK 字体近 19MB，每次构建无谓重拷既耗时又徒增磁盘写压）。键仍照常登记进清单。
            let up_to_date = match (fs::metadata(&path), fs::metadata(&dest)) {
                (Ok(s), Ok(d)) => d.len() == s.len()
                    && match (d.modified(), s.modified()) {
                        (Ok(dm), Ok(sm)) => dm >= sm,
                        _ => false,
                    },
                _ => false,
            };
            if !up_to_date {
                fs::copy(&path, &dest)
                    .map_err(|e| format!("拷贝资源 {} 失败: {e}", path.display()))?;
            }
            keys.push(key);
        }
    }
    let manifest = web_root.join("assets").join("hygui-assets.json");
    if let Some(d) = manifest.parent() {
        fs::create_dir_all(d)
            .map_err(|e| format!("创建资源目录 {} 失败: {e}", d.display()))?;
    }
    let body = keys
        .iter()
        .map(|k| format!("  {k:?}"))
        .collect::<Vec<_>>()
        .join(",\n");
    let json = if body.is_empty() {
        "[]\n".to_string()
    } else {
        format!("[\n{body}\n]\n")
    };
    fs::write(&manifest, json.as_bytes())
        .map_err(|e| format!("写入资源清单 {} 失败: {e}", manifest.display()))?;
    Ok(keys.len())
}

/// 把内嵌的 Gradle Wrapper 写入 [`android_shell_dir`] 指定的壳目录（字节原样写出，覆盖为钉定版本）。
/// 存在则不依赖本机 gradle：脚本检测到 `gradlew.bat` 即走 wrapper（首次运行联网下载钉定发行包）。
fn ensure_gradle_wrapper(root: &Path, pkg: &str) -> Result<(), String> {
    let dest = android_shell_dir(root, pkg);
    for (rel, bytes) in GRADLE_WRAPPER {
        let out = dest.join(rel);
        if let Some(d) = out.parent() {
            fs::create_dir_all(d).map_err(|e| format!("创建 wrapper 目录 {} 失败: {e}", d.display()))?;
        }
        fs::write(&out, bytes).map_err(|e| format!("写入 wrapper {} 失败: {e}", out.display()))?;
        // *nix 下 gradlew 需可执行位（脚本用 ./gradlew）；Windows 走 gradlew.bat 与权限无关。
        // 注意 `rel` 是 `&&str`（`GRADLE_WRAPPER` 是 `&[(&str, &[u8])]`，迭代借出元组引用）。
        #[cfg(unix)]
        if *rel == "gradlew" {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&out, fs::Permissions::from_mode(0o755));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- 签名身份 ----

/// 工具生成的 release 签名身份存放目录（**仓库外**，跨 clean/clone 持久）：`HYGUI_KEYSTORE_DIR` 优先，
/// 否则 `<用户目录>/.huiyu-android`（与系统 `~/.android/debug.keystore` 同思路）。
fn signing_home() -> PathBuf {
    if let Some(d) = env::var_os("HYGUI_KEYSTORE_DIR").filter(|v| !v.as_os_str().is_empty()) {
        return PathBuf::from(d);
    }
    let base = env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_default();
    if base.as_os_str().is_empty() {
        PathBuf::from(".huiyu-android")
    } else {
        base.join(".huiyu-android")
    }
}

/// 解析 Android SDK 目录，供 keytool 发现复用（与 build_android.ps1 链路一致）：
/// 壳目录 `local.properties` 的 `sdk.dir` → `ANDROID_HOME` → `ANDROID_SDK_ROOT`。
/// Java properties 里反斜杠是转义符（Android Studio 会写成 `E\\:\\\\path`），取值后需还原。
fn android_sdk_dir(android_dir: &Path) -> Option<PathBuf> {
    if let Ok(txt) = fs::read_to_string(android_dir.join("local.properties")) {
        for line in txt.lines() {
            let l = line.trim();
            let Some(rest) = l.strip_prefix("sdk.dir").map(str::trim_start) else { continue };
            let Some(v) = rest.strip_prefix('=') else { continue };
            let v = v.trim().replace("\\:", ":").replace("\\\\", "\\");
            if !v.is_empty() {
                return Some(PathBuf::from(v));
            }
        }
    }
    for key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Some(v) = env::var_os(key) {
            let p = PathBuf::from(&v);
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    None
}

/// 找一个可用的 keytool：`JAVA_HOME/bin` → SDK 同级 `jdk/<最新>/bin`（本仓习惯将 SDK 与 jdk 同父目录）→ `PATH`。
fn find_keytool(android_dir: &Path) -> Option<PathBuf> {
    let exe = if env::consts::OS == "windows" { "keytool.exe" } else { "keytool" };
    if let Some(j) = env::var_os("JAVA_HOME") {
        let p = PathBuf::from(&j).join("bin").join(exe);
        if p.is_file() {
            return Some(p);
        }
    }
    // SDK 同级 `jdk/<最新>/bin`（本仓习惯将 SDK 与 jdk 同父目录）；名称升序取末尾 = 最新版本，
    // 与脚本的 Sort-Object Name -Descending 保持一致。
    let from_sdk = android_sdk_dir(android_dir)
        .and_then(|sdk| sdk.parent().map(Path::to_path_buf))
        .and_then(|tools| fs::read_dir(tools.join("jdk")).ok())
        .and_then(|rd| {
            let mut hits: Vec<PathBuf> = rd
                .flatten()
                .map(|e| e.path().join("bin").join(exe))
                .filter(|p| p.is_file())
                .collect();
            hits.sort();
            hits.pop()
        });
    if from_sdk.is_some() {
        return from_sdk;
    }
    env::var_os("PATH")
        .and_then(|path| env::split_paths(&path).map(|d| d.join(exe)).find(|p| p.is_file()))
}

/// 生成随机口令（字母数字，避开 shell / properties 特殊字符）。熵源为当前时间（微妙级）+ 进程号 + 线程号
/// 经 SipHash 扩散，**只用于本地开发/测试身份**；正式发布请用 keytool 自建并整体换掉该身份。
fn random_secret() -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    const ALPHA: &[u8] = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    let pid = std::process::id() as u64;
    let mut out = String::with_capacity(24);
    let mut counter = 0u64;
    while out.len() < 24 {
        let mut h = DefaultHasher::new();
        nanos.wrapping_add(counter.wrapping_mul(0x9E37_79B9_7F4A_7C15)).hash(&mut h);
        pid.hash(&mut h);
        format!("{:?}", std::thread::current().id()).hash(&mut h);
        counter += 1;
        let mut v = h.finish();
        for _ in 0..8 {
            if out.len() >= 24 {
                break;
            }
            out.push(ALPHA[((v & 0xff) as usize) % ALPHA.len()] as char);
            v >>= 8;
        }
    }
    out
}

/// 读回持久身份目录里存的口令。
fn read_stored_secret(file: &Path) -> Option<String> {
    let txt = fs::read_to_string(file).ok()?;
    txt.lines()
        .filter_map(|l| l.trim().strip_prefix("storePassword="))
        .map(str::trim)
        .find(|v| !v.is_empty())
        .map(str::to_string)
}

/// 确保 release 签名可用（工具托管的生成物之一）。返回 `true` 表示本次补齐了配置。
///
/// - 壳目录里 `keystore.properties` 已存在 → 视为人工配置，原样尊重；
/// - 缺失 → 复用（首次则 `keytool` 新建）用户目录下的持久身份，据此重写该文件。
///
/// 密钥与口令只存在仓库外：`keystore.properties` 被删只是丢指针，重建后签名身份不变（换口令/换密钥
/// 会导致已有安装无法升级，必须先卸载）。PKCS12 不支持独立的 key 口令，故 `keyPassword` 与 `storePassword` 同值。
/// 文件内容保持纯 ASCII（`java.util.Properties` 按 ISO-8859-1 解码字节流）。
fn ensure_signing(android_dir: &Path) -> Result<bool, String> {
    let props = android_dir.join("keystore.properties");
    if props.is_file() {
        return Ok(false);
    }
    let home = signing_home();
    fs::create_dir_all(&home).map_err(|e| format!("创建签名身份目录 {} 失败: {e}", home.display()))?;
    let jks = home.join("huiyu-release.jks");
    let secret_file = home.join("huiyu-release.properties");
    let pass = if jks.is_file() {
        read_stored_secret(&secret_file).ok_or_else(|| format!(
            "已有 keystore {} 但读不到口令文件 {}；要么把原口令写成该目录的 huiyu-release.properties（键 storePassword=），要么删除两者让工具重建（换密钥需先卸载旧应用）",
            jks.display(), secret_file.display()
        ))?
    } else {
        let p = random_secret();
        let kt = find_keytool(android_dir).ok_or_else(|| format!(
            "未找到 keytool（已查 JAVA_HOME/bin、SDK 同级 jdk、PATH）；可手动生成 {} 后自写 keystore.properties，或用 --no-sign 跳过",
            jks.display()
        ))?;
        let mut cmd = Command::new(&kt);
        cmd.args(["-genkeypair", "-v", "-keystore"])
            .arg(&jks)
            .args(["-storetype", "PKCS12", "-alias", KEY_ALIAS])
            .args(["-keyalg", "RSA", "-keysize", "2048", "-validity", "10000"])
            .arg("-storepass")
            .arg(&p)
            .arg("-keypass")
            .arg(&p)
            .arg("-dname")
            .arg(KEY_DNAME);
        run(&mut cmd, &format!("keytool 生成开发用 release 签名身份 {}", jks.display()))?;
        fs::write(&secret_file, format!("storePassword={p}\nkeyAlias={KEY_ALIAS}\n"))
            .map_err(|e| format!("写入口令文件 {} 失败: {e}", secret_file.display()))?;
        // unix 下收紧到 600；Windows 依赖用户目录 ACL（共享机器上不应让工具代生）。
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&secret_file, fs::Permissions::from_mode(0o600));
        }
        p
    };
    // gradle 侧 `file()` 对相对路径是按 app/ 工程目录解析的，因此写绝对路径并统一用正斜杠。
    let store_file = jks.display().to_string().replace('\\', "/");
    let body = format!(
        "# Generated by huiyu-gui-build: local DEV/TEST release signing identity.\n\
         # The key and its password live OUTSIDE the repo under {home}; this file is only a pointer,\n\
         # so deleting it (e.g. `git clean -xdf`) regenerates it WITHOUT changing the signing identity.\n\
         # Replace with your own keystore for real releases.\n\
         storeFile={file}
storePassword={pass}
keyAlias={alias}
keyPassword={pass}
",
        home = home.display(),
        file = store_file,
        pass = pass,
        alias = KEY_ALIAS,
    );
    fs::write(&props, body.as_bytes()).map_err(|e| format!("写入 {} 失败: {e}", props.display()))?;
    println!(
        "   已生成 release 签名配置: {}（身份持久化于 {}，删本文件不换签名）",
        props.display(),
        home.display()
    );
    Ok(true)
}

/// 项目根：采用**运行期**解析，使 `cargo install` 装到别处的二进制也能工作。
/// 优先级：1. `HYGUI_ROOT` 环境变量；2. 从当前目录上溯按 crate 定位；3. 编译期清单目录父级兜底。
///
/// 结果可能是 workspace 根、**独立 crate**（非 workspace）目录，或仅含 `<crate>/` 的容器目录——
/// 三者都由 [`normalize_root`] 收敛、由 [`crate_dir`] 区分源码位置，故非 workspace 工程同样可用。
fn repo_root(crate_hint: &str) -> PathBuf {
    if let Some(v) = env::var_os("HYGUI_ROOT") {
        let p = PathBuf::from(v);
        if p.is_dir() {
            // 规范化成绝对路径：下游把根当基准拼产物路径、并作为子进程 cwd，相对路径会双重相对。
            return p.canonicalize().unwrap_or(p);
        }
        eprintln!("警告: HYGUI_ROOT 指向的目录不存在，忽略并继续自动定位: {}", p.display());
    }
    let hint = if crate_hint.is_empty() {
        None
    } else {
        Some(crate_hint)
    };
    if let Some(root) = find_project_root(hint) {
        return root;
    }
    // 兜底：编译期路径（仅当在仓内以 `cargo hygui` / `cargo run -p` 调用时可用）。
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("未能定位项目根；请在项目目录内运行，或设置 HYGUI_ROOT 环境变量")
        .to_path_buf()
}

/// 从当前工作目录逐级上溯定位项目根，三种布局都支持：
/// - **workspace**：命中「`<dir>/<crate>/Cargo.toml` 存在」的目录（在成员子目录里跑也照样上溯到工作面）；
/// - **独立 crate**（非 workspace）：命中「自身是独立 crate 且包名等于 crate」的目录——清单就在根上；
/// - **容器目录**（如 `~/code/` 下只放着 `my_app/`）：按上一条的 `<dir>/<crate>/Cargo.toml` 命中。
///
/// 无线索（或线索未命中）时取**最近的**声明了 `[workspace]` 的祖先（成员上溯到工作区根；
/// 自己写了 `[workspace]` 的独立 crate 停在自身），没有 workspace 则取最近的含清单祖先，仍无则 `None`
/// （由编译期路径兜底）。
fn find_project_root(crate_hint: Option<&str>) -> Option<PathBuf> {
    let cwd = env::current_dir().ok()?;
    if let Some(c) = crate_hint {
        let mut dir = Some(cwd.as_path());
        while let Some(d) = dir {
            if d.join(c).join("Cargo.toml").is_file() {
                return Some(d.to_path_buf());
            }
            if is_standalone_crate(d) && package_name_matches(d, c) {
                return Some(d.to_path_buf());
            }
            dir = d.parent();
        }
    }
    // 第二遍（无线索 / 线索未命中）：取**最近的**声明了 `[workspace]` 的祖先（cargo 的归属口径：
    // workspace 成员上溯到工作区根；独立 crate 若自己写了 `[workspace]` 就停在自己），
    // 都没有则取最近的含清单祖先（无 workspace 的独立 crate）。
    let mut nearest: Option<PathBuf> = None;
    let mut dir = Some(cwd.as_path());
    while let Some(d) = dir {
        let manifest = d.join("Cargo.toml");
        if manifest.is_file() {
            if declares_workspace(&manifest) {
                return Some(d.to_path_buf());
            }
            if nearest.is_none() {
                nearest = Some(d.to_path_buf());
            }
        }
        dir = d.parent();
    }
    nearest
}

fn parse_args() -> Result<Opts, String> {
    parse_from(env::args().skip(1))
}

/// 参数解析实现（单测直接喂参数序列，不碰进程环境）。
fn parse_from<I>(raw: I) -> Result<Opts, String>
where
    I: Iterator<Item = String>,
{
    let mut opts = Opts {
        platform: Platform::All,
        debug: false,
        fast: false,
        aab: false,
        no_sign: false,
        orientation: String::new(),
        permissions: None,
        features: Vec::new(),
        no_default_features: false,
        pkg: String::new(),
    };
    let mut got_platform = false;
    // cargo 外部子命令约定：`cargo hygui …`（由 cargo-hygui bin 接住）会把子命令名 "hygui"
    // 作为首个参数传入；直接 `hygui …` 则不会。统一吞掉这个前导词，使两种入口解析一致。
    let mut args = raw.peekable();
    if args.peek().map(String::as_str) == Some("hygui") {
        args.next();
    }
    // while-let 而非 for：`--orientation` 的取值是紧随其后的独立参数，需在同一迭代里再取一次。
    while let Some(arg) = args.next() {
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
            "ios" => {
                opts.platform = Platform::Ios;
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
            "--no-sign" => opts.no_sign = true,
            "--orientation" | "--screen-orientation" => {
                opts.orientation = args
                    .next()
                    .ok_or_else(|| format!("`{arg}` 需跟随一个取值；可选: {}", ORIENTATIONS.join(" | ")))?;
            }
            // 等号写法（--orientation=landscape）；取值同样进白名单校验。
            _ if arg.starts_with("--orientation=") => {
                opts.orientation = arg["--orientation=".len()..].to_string();
            }
            "--permissions" => {
                let raw = args.next().ok_or_else(|| {
                    format!(
                        "`{arg}` 需跟随一个取值（逗号分隔）；可选: all | none | {}",
                        PERMISSION_GROUPS.join(" | ")
                    )
                })?;
                opts.permissions = Some(parse_permission_list(&raw)?);
            }
            // 等号写法（--permissions=camera,mic）。
            _ if arg.starts_with("--permissions=") => {
                opts.permissions = Some(parse_permission_list(&arg["--permissions=".len()..])?);
            }
            // 编译期 feature（三端透传）：逗号分隔，也可重复书写累积。
            "--features" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "`--features` 需跟随一个取值；示例: --features wgpu,3d".to_string())?;
                push_features(&mut opts.features, &raw)?;
            }
            // 等号写法（--features=wgpu,3d）。
            _ if arg.starts_with("--features=") => {
                push_features(&mut opts.features, &arg["--features=".len()..])?;
            }
            "--no-default-features" => opts.no_default_features = true,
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
    if !opts.orientation.is_empty() {
        if !matches!(opts.platform, Platform::Android | Platform::All) {
            return Err("--orientation 只适用于 android（或 all 的 android 段）".into());
        }
        if !ORIENTATIONS.contains(&opts.orientation.as_str()) {
            return Err(format!(
                "未知的 --orientation 取值 `{}`；可选: {}",
                opts.orientation,
                ORIENTATIONS.join(" | ")
            ));
        }
    }
    if opts.permissions.is_some() && !matches!(opts.platform, Platform::Android | Platform::All) {
        return Err("--permissions 只适用于 android（或 all 的 android 段）".into());
    }
    Ok(opts)
}

fn usage() {
    println!("cargo hygui (huiyu-gui-build) —— 五平台统一打包入口（自带 Android 脚本与壳工程模板）");
    println!();
    println!("用法: cargo hygui <platform> [crate] [选项]   # 仓内走别名 / 仓外全局（cargo install 后由 cargo-hygui 子命令命中）");
    println!("       项目根可为 workspace 根、独立 crate 目录（非 workspace）或只装着 crate 的容器目录");
    println!();
    println!("平台:   init | windows | linux | mac | web | android | ios | all");
    println!("        init      不打包，只补齐工具托管的生成物（build.rs / app.manifest / target/android 壳工程 + wrapper + 签名配置）");
    println!("        ios       非 Mac 侧：cargo check 校验 + 生成 Mac 一键包（target/ios-bundle）；真出 .app/.ipa 需 Mac+Xcode");
    println!("crate:  被打包的 Cargo package 名（缺省取项目根清单的 [package] name，虚拟 workspace 根则取目录名）");
    println!("选项:   --release   默认档（速度优先：opt-level=3 + fat LTO + codegen-units=1；wasm 再经 wasm-opt -O3）");
    println!("        --fast      提速档 release-fast（thin LTO，首编快 40-60%，体积 +10-20%；桌面/android）");
    println!("        --debug     调试档（wasm-pack --dev / gradle Debug）");
    println!("        --aab       仅 android：出 Play 上架格式 AAB");
    println!("        --no-sign   仅 android(release)：不自动生成签名配置（改用自备 keystore.properties 或未签名）");
    println!("        --orientation <v>  仅 android：锁定屏幕方向（清单枚举值，缺省 unspecified 随系统自动旋转）");
    println!("                    可选: unspecified | portrait | landscape | sensor | fullSensor | nosensor |");
    println!("                          sensorPortrait | sensorLandscape | reversePortrait | reverseLandscape |");
    println!("                          user | userPortrait | userLandscape | fullUser | locked");
    println!("        --permissions <p>  仅 android：壳工程清单只声明这些权限（逗号分隔；缺省沿用壳工程既有声明）");
    println!("                    可选: all | none | network | camera | microphone（别名 internet/cam/mic）");
    println!("        --features <list>      编译期 feature（桌面/web/android 三端透传）：逗号分隔，可重复书写");
    println!("                    例: --features wgpu,3d（web 端作为 wasm-pack 的 extra options 转给 cargo）");
    println!("        --no-default-features  关掉 crate 默认 feature，只留 --features 显式列出的（三端同名旗标）");
    println!();
    println!("示例:");
    println!("  cargo hygui init                  # 只补齐生成物（适合只用 cargo run / IDE 启动的开发流程）");
    println!("  cargo hygui windows              # 本机 exe（跨系统平台会拦截提示）");
    println!("  cargo hygui web                  # wasm-pack → target/web/<crate>/（index.html + assets/js + assets/js/vendor，serve 根即此目录）");
    println!("  cargo hygui android --debug      # debug APK（自动签名可直接安装）");
    println!("  cargo hygui android --fast       # release-fast APK（更快编译）");
    println!("  cargo hygui android --orientation landscape   # 壳 Activity 锁横屏（同一壳工程随参数切换方向）");
    println!("  cargo hygui android --permissions camera,microphone  # 只声明摄像头+麦克风（不声明网络）");
    println!("  cargo hygui windows --features wgpu              # 以 wgpu 后端编桌面档（三端同一写法）");
    println!("  cargo hygui android my_app       # 显式指定被打包 crate（缺壳工程会用内嵌模板脚手架到 target/android/my_app/）");
    println!("  cargo hygui ios                  # 非 Mac 侧校验 + 生成 target/ios-bundle（按提示拷到 Mac 出包）");
    println!("  cargo hygui all                  # 本机桌面 + web + android，失败汇总");
    println!("  注: 工具托管的生成物（build.rs / app.manifest / target/android/<crate>/ 壳 + keystore.properties）只补缺失不覆盖");
    println!("      遗留的 <crate>/android/ 壳目录若仍存在，会被原样优先沿用（不迁移、不覆盖）");
    println!("      release 缺 keystore.properties 时自动生成开发用签名身份（密钥持久化在 ~/.huiyu-android/，不被 clean 影响）");
    println!();
    println!("环境变量:");
    println!("  HYGUI_ROOT   显式指定项目根（workspace 根或独立 crate 目录）；缺省从当前目录上溯自动定位（独立二进制跨工程使用时尤为关键）");
    println!("  HYGUI_NO_PRECOMPRESS=1  跳过 web release 产物的 brotli/gzip 预压缩旁挂（缺 node 时也会自动跳过）");
    println!("  ANDROID_NDK_HOME / JAVA_HOME / PATH(gradle) 缺省时脚本自动发现，显式设置则优先");
    println!("  HYGUI_KEYSTORE_DIR  覆盖工具生成的 release 签名身份存放目录（默认 <用户目录>/.huiyu-android）");
    println!("  local.properties 由脚手架按 ANDROID_HOME / ANDROID_SDK_ROOT 自动生成；缺失时 SDK 仍回退读该两个变量");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_list_is_normalized_and_ordered() {
        assert_eq!(
            parse_permission_list("mic,cam").unwrap(),
            vec!["camera", "microphone"]
        );
        assert_eq!(
            parse_permission_list("all").unwrap(),
            vec!["network", "camera", "microphone"]
        );
        assert!(parse_permission_list("none").unwrap().is_empty());
        assert!(parse_permission_list("microphone,microphone").unwrap().len() == 1);
        assert!(parse_permission_list("wifi").is_err());
    }

    #[test]
    fn manifest_permission_block_is_rewritten_between_markers() {
        let dir = env::temp_dir().join(format!("hygui-perm-test-{}", std::process::id()));
        let main_dir = dir.join("app").join("src").join("main");
        fs::create_dir_all(&main_dir).unwrap();
        let manifest = main_dir.join("AndroidManifest.xml");
        fs::write(
            &manifest,
            "<?xml version=\"1.0\"?>\r\n<manifest>\r\n    <!-- hygui:permissions:begin -->\r\n    <uses-permission android:name=\"android.permission.INTERNET\" />\r\n    <!-- hygui:permissions:end -->\r\n    <application />\r\n</manifest>\r\n",
        )
        .unwrap();

        let camera = vec!["camera".to_string()];
        assert!(apply_manifest_permissions(&dir, &camera).unwrap());
        let text = fs::read_to_string(&manifest).unwrap();
        assert!(text.contains("android.permission.CAMERA"));
        assert!(!text.contains("android.permission.INTERNET"));
        // 标记之外的清单内容原样保留，且 CRLF 不被换成 LF
        assert!(text.contains("    <application />\r\n"));
        assert_eq!(text.matches("\r\n").count(), text.matches('\n').count());

        // 同一集合二次应用：内容不变（幂等）
        assert!(apply_manifest_permissions(&dir, &camera).unwrap());
        assert_eq!(fs::read_to_string(&manifest).unwrap(), text);

        // 空集 = 声明区清空，但仍保留标记与其余内容
        assert!(apply_manifest_permissions(&dir, &[]).unwrap());
        let stripped = fs::read_to_string(&manifest).unwrap();
        assert!(!stripped.contains("uses-permission"));
        assert!(stripped.contains("hygui:permissions:begin"));

        // 无标记的老壳工程：不动文件，返回 false
        let bare = dir.join("bare");
        let bare_main = bare.join("app").join("src").join("main");
        fs::create_dir_all(&bare_main).unwrap();
        let bare_manifest = bare_main.join("AndroidManifest.xml");
        fs::write(&bare_manifest, "<manifest/>").unwrap();
        assert!(!apply_manifest_permissions(&bare, &camera).unwrap());
        assert_eq!(fs::read_to_string(&bare_manifest).unwrap(), "<manifest/>");

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn source_map_comment_is_stripped_from_vendor_scripts() {
        // 独立的末行注释：连同行首换行一起截掉（LF / CRLF 均适用）
        assert_eq!(strip_source_map(b"var a=1;\n//# sourceMappingURL=a.js.map\n"), &b"var a=1;"[..]);
        assert_eq!(
            strip_source_map(b"var a=1;\r\n//# sourceMappingURL=a.js.map\r\n"),
            &b"var a=1;"[..]
        );
        // 文件只有注释行
        assert_eq!(strip_source_map(b"//# sourceMappingURL=a.js.map"), &b""[..]);
        // 同文本出现在代码行内 / 注释后还有代码：不能截断
        let inline = b"var s='//# sourceMappingURL=x.map';console.log(s);";
        assert_eq!(strip_source_map(inline), inline);
        let followed = b"//# sourceMappingURL=a.map\nconsole.log(1);";
        assert_eq!(strip_source_map(followed), followed);
        // 没有该注释：原样返回
        let plain = b"var a=1;";
        assert_eq!(strip_source_map(plain), plain);
    }

    #[test]
    fn bundled_vendor_scripts_have_source_map_comment_stripped() {
        // 内嵌的第三方播放器库必须真的命中剥离逻辑（否则 DevTools 仍会拉缺失的 .map）；
        // 自研适配层 hyvideo.js 不含该注释，应原样保留。
        for (name, bytes) in WEB_VENDOR_FILES {
            if !name.ends_with(".js") {
                continue;
            }
            let body = strip_source_map(bytes);
            if matches!(*name, "hls.light.min.js" | "mpegts.js") {
                assert!(body.len() < bytes.len(), "{name} 应含可剥离的 sourceMappingURL 注释");
                assert!(
                    !body.windows(13).any(|w| w == b"sourceMapping"),
                    "{name} 剥离后不应再含 sourceMappingURL"
                );
            } else {
                assert_eq!(body, *bytes, "{name} 不含该注释时应原样保留");
            }
        }
    }

    #[test]
    fn template_manifest_matches_generated_all_block() {
        // 内嵌模板的标记块必须与 `--permissions all` 的生成结果逐字一致：否则每个新工程
        // 第一次打包都会被无谓改写（内容虽等价，却在 git 里留噪音，也说明模板与生成函数漂移）。
        let template = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("android-template")
            .join("app")
            .join("src")
            .join("main")
            .join("AndroidManifest.xml");
        let dir = env::temp_dir().join(format!("hygui-perm-tpl-{}", std::process::id()));
        let main_dir = dir.join("app").join("src").join("main");
        fs::create_dir_all(&main_dir).unwrap();
        let manifest = main_dir.join("AndroidManifest.xml");
        fs::copy(&template, &manifest).unwrap();
        let before = fs::read_to_string(&manifest).unwrap();

        assert!(apply_manifest_permissions(&dir, &parse_permission_list("all").unwrap()).unwrap());
        assert_eq!(fs::read_to_string(&manifest).unwrap(), before);

        fs::remove_dir_all(&dir).ok();
    }

    fn opts_with_pkg(pkg: &str) -> Opts {
        Opts {
            platform: Platform::Init,
            debug: false,
            fast: false,
            aab: false,
            no_sign: false,
            orientation: String::new(),
            permissions: None,
            features: Vec::new(),
            no_default_features: false,
            pkg: pkg.to_string(),
        }
    }

    #[test]
    fn package_name_scanner_reads_package_section_only() {
        let dir = env::temp_dir().join(format!("hygui-pkg-name-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();

        // 虚拟 workspace 根：没有 [package] 段，不能误报成目录名或成员名
        let virtual_root = dir.join("Cargo.toml");
        fs::write(&virtual_root, "[workspace]\nresolver = \"2\"\nmembers = [\"a\"]\n").unwrap();
        assert_eq!(cargo_package_name(&virtual_root), None);

        // 有 [package] 时取 name；其后的 [package.metadata.*] 与依赖段里的 name 都不应抢走匹配
        let pkg_manifest = dir.join("app.toml");
        fs::write(
            &pkg_manifest,
            "[package]\nname = \"my_app\"\nversion = \"0.1.0\"\n\n[package.metadata.hygui]\nandroid-package = \"com.huiyu.my_app\"\n\n[dependencies]\nname = \"dep\"\n",
        )
        .unwrap();
        assert_eq!(cargo_package_name(&pkg_manifest).as_deref(), Some("my_app"));

        // 单引号写法与缺失文件
        let literal = dir.join("lit.toml");
        fs::write(&literal, "[package]\nname = 'lit'\n").unwrap();
        assert_eq!(cargo_package_name(&literal).as_deref(), Some("lit"));
        assert_eq!(cargo_package_name(&dir.join("missing.toml")), None);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn crate_dir_handles_workspace_and_standalone_layouts() {
        let base = env::temp_dir().join(format!("hygui-crate-dir-{}", std::process::id()));
        // workspace：根是虚拟清单，成员在 <根>/<crate>/
        let ws = base.join("ws");
        let member = ws.join("my_app");
        fs::create_dir_all(&member).unwrap();
        fs::write(ws.join("Cargo.toml"), "[workspace]\nmembers = [\"my_app\"]\n").unwrap();
        fs::write(member.join("Cargo.toml"), "[package]\nname = \"my_app\"\n").unwrap();
        assert_eq!(crate_dir(&ws, "my_app"), member);

        // 非 workspace：清单就在根上，crate 目录 = 根本身（目录名与包名不同形也认）
        let solo = base.join("solo-dir");
        fs::create_dir_all(&solo).unwrap();
        fs::write(solo.join("Cargo.toml"), "[package]\nname = \"my_app\"\n").unwrap();
        assert_eq!(crate_dir(&solo, "my_app"), solo);
        assert_eq!(crate_dir(&solo, "my-app"), solo);

        // 完全对不上：保留 <根>/<crate> 形状，让报错信息指向用户预期位置
        assert_eq!(crate_dir(&ws, "other"), ws.join("other"));

        fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn root_is_normalized_to_the_cargo_build_root() {
        let base = env::temp_dir().join(format!("hygui-root-norm-{}", std::process::id()));
        // 自身有清单（workspace 根 / 独立 crate）：原样保留
        let ws = base.join("ws");
        fs::create_dir_all(ws.join("my_app")).unwrap();
        fs::write(ws.join("Cargo.toml"), "[workspace]\nmembers = [\"my_app\"]\n").unwrap();
        fs::write(ws.join("my_app").join("Cargo.toml"), "[package]\nname = \"my_app\"\n").unwrap();
        assert_eq!(normalize_root(ws.clone(), "my_app"), ws);

        // 只是容器目录（自身无清单）：下沉到 crate 目录，否则 target/ 会与 cargo 落点错位
        let container = base.join("code");
        let nested = container.join("my_app");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("Cargo.toml"), "[package]\nname = \"my_app\"\n").unwrap();
        assert_eq!(normalize_root(container, "my_app"), nested);

        fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn workspace_member_dir_is_not_a_standalone_crate() {
        // 本 crate 就是 workspace 成员：上层有清单且未声明 `[workspace]` → 不能算独立 crate，
        // 否则 crate_dir 会把它当「根即 crate」，把 build.rs / app.manifest 写进成员目录。
        let member = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(!is_standalone_crate(member));
        assert_eq!(
            crate_dir(member, "huiyu-gui-build"),
            member.join("huiyu-gui-build")
        );
        // 仓根是虚拟 workspace 根：成员在子目录，crate 目录 = <根>/<成员>/
        let repo = member.parent().unwrap();
        assert!(!is_standalone_crate(repo));
        assert_eq!(crate_dir(repo, "huiyu-gui"), repo.join("huiyu-gui"));
    }

    #[test]
    fn pkg_defaults_to_manifest_name_for_standalone_crate() {
        let base = env::temp_dir().join(format!("hygui-pkg-resolve-{}", std::process::id()));
        let solo = base.join("some-dir-name");
        fs::create_dir_all(&solo).unwrap();
        fs::write(solo.join("Cargo.toml"), "[package]\nname = \"real_app\"\n").unwrap();
        // 缺省：读清单包名，而不是目录名（目录名常与包名不同形）
        assert_eq!(resolve_pkg(opts_with_pkg(""), &solo).pkg, "real_app");
        // 显式传形变名：按清单修正成真包名（否则 cargo build -p 找不到包）
        assert_eq!(resolve_pkg(opts_with_pkg("real-app"), &solo).pkg, "real_app");
        // 无关名字不动（交给后续「未找到 crate 清单 / 包不存在」报错）
        assert_eq!(resolve_pkg(opts_with_pkg("other"), &solo).pkg, "other");

        // 虚拟 workspace 根没有 [package]：退回目录名（成员约定）
        let ws = base.join("myws");
        fs::create_dir_all(ws.join("member")).unwrap();
        fs::write(ws.join("Cargo.toml"), "[workspace]\nmembers = [\"member\"]\n").unwrap();
        fs::write(ws.join("member").join("Cargo.toml"), "[package]\nname = \"member\"\n").unwrap();
        assert_eq!(resolve_pkg(opts_with_pkg(""), &ws).pkg, "myws");

        fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn features_are_split_deduped_and_repeatable() {
        let mut f: Vec<String> = Vec::new();
        push_features(&mut f, "wgpu, 3d").unwrap();
        push_features(&mut f, "camera mic").unwrap();
        push_features(&mut f, "wgpu").unwrap();
        // 逗号与空白都算分隔；重复项按首次出现保序只留一个
        assert_eq!(f, vec!["wgpu", "3d", "camera", "mic"]);
        // 纯空白取值属参数错误（静默忽略会让人误以为 feature 已生效）
        assert!(push_features(&mut f, " , ").is_err());
        assert!(push_features(&mut f, "").is_err());
        // cargo 原生写法（dep: / feat 组合）原样透传，不做白名单
        let mut g: Vec<String> = Vec::new();
        push_features(&mut g, "dep:serde").unwrap();
        assert_eq!(g, vec!["dep:serde"]);
    }

    #[test]
    fn cli_parses_features_for_every_platform() {
        let o = parse_from(
            vec!["android", "my_app", "--features", "wgpu,3d", "--no-default-features", "--debug"]
                .into_iter()
                .map(String::from),
        )
        .unwrap();
        assert_eq!(o.platform, Platform::Android);
        assert_eq!(o.pkg, "my_app");
        assert_eq!(o.features, vec!["wgpu", "3d"]);
        assert!(o.no_default_features && o.debug);

        // 等号写法 + 重复书写：累积去重，且不吞位置参数以外的任何东西
        let o = parse_from(
            vec!["--features=wgpu", "web", "--features", "3d, wgpu"]
                .into_iter()
                .map(String::from),
        )
        .unwrap();
        assert_eq!(o.platform, Platform::Web);
        assert_eq!(o.features, vec!["wgpu", "3d"]);
        assert!(o.pkg.is_empty());
        assert!(!o.no_default_features);

        // 缺值 / 拼错旗标照旧报参数错误
        assert!(parse_from(vec!["web", "--features"].into_iter().map(String::from)).is_err());
        assert!(parse_from(vec!["web", "--feature", "wgpu"].into_iter().map(String::from)).is_err());
    }
}
