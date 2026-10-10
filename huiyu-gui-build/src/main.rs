//! huiyu-gui-build —— 五平台统一打包入口（编排工具，零外部依赖）。
//!
//! 把仓内已验证的各平台打包链路（cargo / wasm-pack / `scripts/build_android.ps1`）
//! 原样收拢成一条命令；不重复实现任何细节，各平台流程事实源见 ReadMe §10。
//!
//! 用法（经仓根 `.cargo/config.toml` 别名，任意工作目录均可）：
//! ```text
//! cargo hygui windows | linux | mac | web | android | all
//! cargo hygui android --aab          # AAB（Play 上架格式）
//! cargo hygui web --debug            # 调试产物（默认 release）
//! ```

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 被打包的示例工程（各平台产物均由它的入口生成）。
const EXAMPLE: &str = "huiyu-gui-example";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Platform {
    Windows,
    Linux,
    Mac,
    Web,
    Android,
    All,
}

struct Opts {
    platform: Platform,
    debug: bool,
    /// 仅 android：出 AAB 而非 APK。
    aab: bool,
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
    let root = repo_root();
    println!("Workspace 根: {}", root.display());

    let steps: Vec<(&str, StepFn)> = match opts.platform {
        Platform::Windows => vec![("windows 桌面", build_windows as StepFn)],
        Platform::Linux => vec![("linux 桌面", build_linux as StepFn)],
        Platform::Mac => vec![("macOS 桌面", build_mac as StepFn)],
        Platform::Web => vec![("web (wasm)", build_web as StepFn)],
        Platform::Android => vec![("android", build_android as StepFn)],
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
    for (name, f) in steps {
        println!();
        println!("======== {name} ========");
        if let Err(msg) = f(&root, &opts) {
            eprintln!("  ✗ [{name}] {msg}");
            failed.push(name);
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

/// 桌面三档：同一命令 `cargo build --release -p huiyu-gui-example --bin ...`，
/// 但 GUI 依赖本机系统库（X11/Cocoa/Win32），不做跨系统交叉——按主机 OS 拦截并提示。
fn build_desktop(root: &Path, o: &Opts, want_os: &str, label: &str) -> Result<(), String> {
    if env::consts::OS != want_os {
        return Err(format!(
            "{label} 产物依赖对应平台的 GUI 系统库，需在 {label} 主机（或对应 CI runner）上打包；当前主机: {}",
            env::consts::OS
        ));
    }
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["build", "-p", EXAMPLE, "--bin", EXAMPLE]);
    if !o.debug {
        cmd.arg("--release");
    }
    run(&mut cmd, &format!("cargo build（{label} 桌面）"))?;
    let profile = prof(o);
    let exe = if want_os == "windows" {
        format!("{EXAMPLE}.exe")
    } else {
        EXAMPLE.to_string()
    };
    println!("   产物: target/{profile}/{exe}");
    Ok(())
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
    let mut cmd = Command::new("wasm-pack");
    cmd.current_dir(root)
        .args(["build", EXAMPLE, "--target", "web", "--out-dir", "pkg"]);
    if o.debug {
        cmd.arg("--dev");
    }
    run(&mut cmd, "wasm-pack build（web/wasm）")?;
    println!("   产物: {EXAMPLE}/pkg/（.wasm + JS 绑定），宿主页 {EXAMPLE}/web/index.html");
    println!("   预览: npx --yes http-server . -p 8080 -c-1 → http://localhost:8080/{EXAMPLE}/web/index.html");
    Ok(())
}

fn build_android(root: &Path, o: &Opts) -> Result<(), String> {
    let script = root.join("scripts").join("build_android.ps1");
    if !script.exists() {
        return Err(format!("未找到打包脚本 {}", script.display()));
    }
    // Windows 主机用自带 powershell；Linux/macOS 需 pwsh（PowerShell 7+）
    let ps = if env::consts::OS == "windows" {
        "powershell"
    } else {
        "pwsh"
    };
    let mut cmd = Command::new(ps);
    cmd.current_dir(root)
        .args(["-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script);
    if !o.debug {
        cmd.arg("-Release");
    }
    if o.aab {
        cmd.arg("-Aab");
    }
    run(&mut cmd, "build_android.ps1（NDK 交叉编译 → jniLibs → gradle）")?;
    println!("   产物: {EXAMPLE}/android/app/build/outputs/（apk 或 bundle 子目录）");
    if !o.debug {
        println!("   提示: release 签名需在 {EXAMPLE}/android/keystore.properties 配置（缺省出未签名包，测试安装请用 --debug）");
    }
    Ok(())
}

// ---------------------------------------------------------------- 基础设施 ----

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
        "powershell/pwsh + ANDROID_NDK_HOME"
    } else {
        "rustup/cargo"
    }
}

fn prof(o: &Opts) -> &'static str {
    if o.debug { "debug" } else { "release" }
}

/// 仓根（被打包 workspace 的目录）：采用**运行期**解析，使 `cargo install` 装到别处的
/// 二进制也能工作（不再烙死编译时的绝对路径）。优先级：
/// 1. `HYGUI_ROOT` 环境变量（显式覆盖，供 CI / 特殊目录布局）；
/// 2. 从当前工作目录逐级上溯，定位 huiyu workspace 根（标志：`scripts/build_android.ps1`
///    与 `Cargo.toml` 并存——huiyu 系仓库独有特征，不会误匹配宿主普通 Rust 仓库）；
/// 3. 兜底：编译期清单目录的父级（仓内 `cargo hygui` 直跑与旧实现等价）。
fn repo_root() -> PathBuf {
    if let Some(v) = env::var_os("HYGUI_ROOT") {
        let p = PathBuf::from(v);
        if p.is_dir() {
            return p;
        }
        eprintln!("警告: HYGUI_ROOT 指向的目录不存在，忽略并继续自动定位: {}", p.display());
    }
    if let Some(root) = find_workspace_root() {
        return root;
    }
    // 兜底：编译期路径（仅当在仓内以 `cargo hygui` / `cargo run -p` 调用时可用）。
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("未能定位 huiyu workspace 根；请在 workspace 目录内运行，或设置 HYGUI_ROOT 环境变量")
        .to_path_buf()
}

/// 从当前工作目录逐级上溯，寻找首个同时含 `scripts/build_android.ps1` 与 `Cargo.toml` 的目录。
fn find_workspace_root() -> Option<PathBuf> {
    let mut dir = env::current_dir().ok();
    while let Some(d) = dir.as_deref() {
        if d.join("scripts").join("build_android.ps1").is_file() && d.join("Cargo.toml").is_file() {
            return Some(d.to_path_buf());
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    None
}

fn parse_args() -> Result<Opts, String> {
    let mut opts = Opts {
        platform: Platform::All,
        debug: false,
        aab: false,
    };
    let mut got_platform = false;
    for arg in env::args().skip(1) {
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
            "--debug" => opts.debug = true,
            "--release" => opts.debug = false,
            "--aab" => opts.aab = true,
            "-h" | "--help" => {
                usage();
                std::process::exit(0);
            }
            other => return Err(format!("未知参数 `{other}`")),
        }
    }
    if !got_platform {
        return Err("缺少平台参数".into());
    }
    Ok(opts)
}

fn usage() {
    println!("huiyu-gui-build —— 五平台统一打包入口");
    println!();
    println!("用法: cargo hygui <platform> [选项]");
    println!();
    println!("平台:   windows | linux | mac | web | android | all");
    println!("选项:   --release   默认档（桌面/wasm/APK 全部 release 优化）");
    println!("        --debug     调试档（wasm-pack --dev / gradle Debug）");
    println!("        --aab       仅 android：出 Play 上架格式 AAB");
    println!();
    println!("示例:");
    println!("  cargo hygui windows              # 本机 exe（跨系统平台会拦截提示）");
    println!("  cargo hygui web                  # wasm-pack → huiyu-gui-example/pkg/");
    println!("  cargo hygui android --debug      # debug APK（自动签名可直接安装）");
    println!("  cargo hygui android --aab        # release AAB（需 keystore.properties）");
    println!("  cargo hygui all                  # 本机桌面 + web + android，失败汇总");
    println!();
    println!("环境变量:");
    println!("  HYGUI_ROOT  显式指定被打包仓根；缺省从当前目录上溯自动定位（供外部安装后使用）");
}
