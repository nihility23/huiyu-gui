//! 运行配置镜像 + 多目标运行分流（0.1.8 · 阶段 3）。
//!
//! 运行前经过 [`crate::diagnostics::can_run`] 校验门禁：错误未清零禁止启动。
//! - Desktop：`cargo run --manifest-path <Cargo.toml>`（不再强依赖 adb 与在线设备）；
//! - Web：复用框架 `huiyu_gui_build::serve::serve` 回环静态服务；
//! - Android：沿用工作台既有 `device::pipeline`（adb 构建/安装/启动/Logcat/截屏）；
//! - Preview：画布同进程试运行，无需外部进程。

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Mutex, OnceLock};

use crate::diagnostics::Diagnostics;

/// 运行期捕获的 stdout/stderr 行（供工作台帧 tick 回投到「编译输出」面板）。
static RUN_OUTPUT: Mutex<String> = Mutex::new(String::new());

fn append_run_output(line: &str) {
    if let Ok(mut g) = RUN_OUTPUT.lock() {
        if g.is_empty() {
            *g = line.to_string();
        } else {
            g.push('\n');
            g.push_str(line);
        }
        let count = g.lines().count();
        if count > 200 {
            let start = g.lines().skip(count - 200).map(str::len).sum::<usize>() + 199;
            *g = g[start.min(g.len())..].to_string();
        }
    }
}

/// 取走并清空本轮新输出（帧 tick 消费，单次回投）。
pub fn take_output_tail() -> Option<String> {
    let Ok(mut g) = RUN_OUTPUT.lock() else { return None };
    if g.is_empty() {
        None
    } else {
        Some(std::mem::take(&mut *g))
    }
}

/// 启动子进程并把 stdout / stderr 逐行捕获到 `RUN_OUTPUT`。
fn spawn_captured(program: &str, args: &[&str]) -> Result<Child, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("启动 {} 失败：{}", program, e))?;
    if let Some(out) = child.stdout.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                append_run_output(&line);
            }
        });
    }
    if let Some(err) = child.stderr.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                append_run_output(&line);
            }
        });
    }
    Ok(child)
}

/// 运行配置默认 crate 名（与工作台 `DEFAULT_CRATE` 同值——工作台首帧 `on_create` 会镜像覆写）。
pub const DEFAULT_CRATE: &str = "huiyu-gui-example";
/// 运行配置默认应用包名（Android 安装/拉起用）。
pub const DEFAULT_PKG: &str = "com.huiyu.gui.example";
/// Web 本地服务默认端口（回环地址，不对外暴露）。
pub const DEFAULT_WEB_PORT: u16 = 8123;

static CRATE_NAME: Mutex<String> = Mutex::new(String::new());
static APP_ID: Mutex<String> = Mutex::new(String::new());
static ORIENTATION: Mutex<String> = Mutex::new(String::new());

fn conf_set(slot: &Mutex<String>, value: &str) {
    // 手填清空 = 回落默认：直接存空串，由读取方兜底。
    if let Ok(mut g) = slot.lock() {
        *g = value.trim().to_string();
    }
}

/// 写入 crate 名（工作台回调镜像用）。
pub fn set_crate_name(value: &str) {
    conf_set(&CRATE_NAME, value);
}

/// 写入应用包名。
pub fn set_app_id(value: &str) {
    conf_set(&APP_ID, value);
}

/// 写入屏幕方向。
pub fn set_orientation(value: &str) {
    conf_set(&ORIENTATION, value);
}

pub fn crate_name() -> String {
    CRATE_NAME.lock().ok().and_then(|g| (!g.is_empty()).then(|| g.clone())).unwrap_or_else(|| DEFAULT_CRATE.into())
}

pub fn app_id() -> String {
    APP_ID.lock().ok().and_then(|g| (!g.is_empty()).then(|| g.clone())).unwrap_or_else(|| DEFAULT_PKG.into())
}

/// 运行目标（与原型屏⑭运行配置下拉一致）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunTarget {
    Desktop,
    Android,
    Web,
    Preview,
}

impl RunTarget {
    pub fn label(self) -> &'static str {
        match self {
            Self::Desktop => "Desktop · cargo run",
            Self::Android => "Android · cargo apk + adb install",
            Self::Web => "Web · 本地服务预览",
            Self::Preview => "试运行预览（不落盘）",
        }
    }
}

static TARGET: Mutex<RunTarget> = Mutex::new(RunTarget::Desktop);

pub fn set_target(target: RunTarget) {
    if let Ok(mut g) = TARGET.lock() {
        *g = target;
    }
}

pub fn target() -> RunTarget {
    TARGET.lock().ok().map(|g| *g).unwrap_or(RunTarget::Desktop)
}

/// 一次运行会话（仅持有可停止的本地子进程；Web 服务为回环后台线程）。
#[derive(Debug)]
pub struct RunSession {
    pub target: RunTarget,
    child: Option<Child>,
    pub command: String,
}

impl RunSession {
    pub fn is_running(&mut self) -> bool {
        match &mut self.child {
            Some(c) => match c.try_wait() {
                Ok(Some(status)) => {
                    self.child = None;
                    append_run_output(&format!("[进程已结束，退出码 {}]", status.code().unwrap_or(-1)));
                    false
                }
                Ok(None) => true,
                Err(_) => false,
            },
            None => false,
        }
    }

    pub fn stop(&mut self) -> bool {
        let Some(mut c) = self.child.take() else { return false };
        c.kill().is_ok()
    }
}

/// 进程级最近运行会话（视图模型需 Clone，故不把它放进 `WorkbenchView` 字段）。
static SESSION: Mutex<Option<RunSession>> = Mutex::new(None);

/// 登记一次启动的本地运行会话，替换旧会话。
pub fn store_session(session: RunSession) {
    if let Ok(mut g) = SESSION.lock() {
        *g = Some(session);
    }
}

/// 当前本地运行会话的目标（供状态栏回显）。
pub fn session_target() -> Option<RunTarget> {
    SESSION.lock().ok().and_then(|g| g.as_ref().map(|s| s.target))
}

/// 是否存在真正在跑的本地子进程（输出面板提示自动跟随用）。
pub fn has_active_session() -> bool {
    SESSION.lock().ok()
        .and_then(|mut g| g.as_mut().map(|s| s.is_running()))
        .unwrap_or(false)
}

/// 停止当前本地运行会话；无子进程可停返回 false。
pub fn stop_session() -> bool {
    let Ok(mut g) = SESSION.lock() else { return false };
    let Some(s) = g.as_mut() else { return false };
    let stopped = s.stop();
    if !s.is_running() {
        *g = None;
    }
    stopped
}

/// 校验门禁 + 目标分流启动。
///
/// `project_root` 为工程根；Desktop 找 `<root>/Cargo.toml`，Web 服务 `<root>/assets`。
pub fn start(target: RunTarget, project_root: &Path, diags: &Diagnostics) -> Result<RunSession, String> {
    let errors = diags.errors().count();
    if errors > 0 {
        return Err(format!("运行前校验门禁：{} 个阻断错误未清零，已禁止运行", errors));
    }
    let root = project_root.to_string_lossy().to_string();
    match target {
        RunTarget::Preview => Ok(RunSession {
            target,
            child: None,
            command: "试运行预览：画布同进程生效，不落盘".to_string(),
        }),
        RunTarget::Desktop => {
            let manifest = find_manifest(project_root)
                .ok_or_else(|| format!("未找到 Cargo.toml：{}", root))?;
            let manifest_s = manifest.to_string_lossy().to_string();
            let mut args = vec!["run".to_string()];
            if let Some(flag) = selected_kit().mode_flag() {
                args.push(flag.to_string());
            }
            args.push("--manifest-path".to_string());
            args.push(manifest_s);
            let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
            let cmd = format!("cargo {}", args.join(" "));
            let child = spawn_captured("cargo", &arg_refs)?;
            Ok(RunSession { target, child: Some(child), command: cmd })
        }
        RunTarget::Web => {
            let web_root = [project_root.join("assets"), project_root.join("web"), project_root.to_path_buf()]
                .into_iter()
                .find(|p| p.is_dir())
                .unwrap_or_else(|| project_root.to_path_buf());
            let cmd = format!("huiyu_gui_build::serve({}, {}, false)", web_root.display(), DEFAULT_WEB_PORT);
            std::thread::spawn(move || {
                if let Err(e) = huiyu_gui_build::serve::serve(&web_root, DEFAULT_WEB_PORT, false) {
                    tracing::warn!("[Runner] Web 本地服务退出：{}", e);
                }
            });
            Ok(RunSession { target, child: None, command: cmd })
        }
        RunTarget::Android => {
            // Android 设备流水线（cargo apk → adb install → 启动 → Logcat/截屏）由工作台
            // `start_pipeline` 统一驱动，避免两条并行 adb 会话互相抢设备。
            Err("Android 运行请点击「设备调试」流水线（需 adb 与在线设备）".to_string())
        }
    }
}

// ===== 构建套件（真实工具链探测 + 构建配置，非原型静态占位）=====

/// 构建套件：桌面 dev / 桌面 release / Android 打包。与运行目标保持联动。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildKit {
    DesktopDev,
    DesktopRelease,
    Android,
}

impl BuildKit {
    pub fn id(self) -> &'static str {
        match self {
            Self::DesktopDev => "desktop-dev",
            Self::DesktopRelease => "desktop-release",
            Self::Android => "android-apk",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "desktop-release" => Self::DesktopRelease,
            "android-apk" => Self::Android,
            _ => Self::DesktopDev,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DesktopDev => "Desktop · dev (Debug)",
            Self::DesktopRelease => "Desktop · release",
            Self::Android => "Android · cargo apk + adb",
        }
    }

    pub fn mode_flag(self) -> Option<&'static str> {
        match self {
            Self::DesktopRelease => Some("--release"),
            _ => None,
        }
    }
}

/// 本机真实工具链探测结果（只探测一次，进程内共享）。
#[derive(Debug, Clone)]
pub struct ToolchainProbe {
    pub rustc_version: String,
    pub cargo_version: String,
    pub host: String,
    pub adb: bool,
    pub cargo_apk: bool,
    pub wasm: bool,
}

fn probe_cmd(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn detect_toolchain() -> ToolchainProbe {
    let rustc_vv = probe_cmd("rustc", &["-Vv"]).unwrap_or_default();
    let mut rustc_version = String::new();
    let mut host = String::new();
    for line in rustc_vv.lines() {
        if let Some(v) = line.strip_prefix("release: ") {
            rustc_version = v.trim().to_string();
        } else if let Some(h) = line.strip_prefix("host: ") {
            host = h.trim().to_string();
        }
    }
    if rustc_version.is_empty() {
        rustc_version = probe_cmd("rustc", &["--version"])
            .unwrap_or_default()
            .split_whitespace()
            .nth(1)
            .unwrap_or("未检测到")
            .to_string();
    }
    let cargo_version = probe_cmd("cargo", &["--version"])
        .unwrap_or_default()
        .split_whitespace()
        .nth(1)
        .unwrap_or("未检测到")
        .to_string();
    let adb = probe_cmd("adb", &["version"]).is_some();
    let cargo_apk = probe_cmd("cargo", &["apk", "--version"]).is_some();
    let wasm = probe_cmd("rustup", &["target", "list", "--installed"])
        .map(|s| s.lines().any(|l| l.trim() == "wasm32-unknown-unknown"))
        .unwrap_or(false);
    ToolchainProbe { rustc_version, cargo_version, host, adb, cargo_apk, wasm }
}

/// 进程级工具链探测缓存。
pub fn toolchain() -> &'static ToolchainProbe {
    static PROBE: OnceLock<ToolchainProbe> = OnceLock::new();
    PROBE.get_or_init(detect_toolchain)
}

fn kit_pref_file() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
        .join("build_kit.txt")
}

static KIT: OnceLock<Mutex<BuildKit>> = OnceLock::new();

fn kit_slot() -> &'static Mutex<BuildKit> {
    KIT.get_or_init(|| {
        let id = std::fs::read_to_string(kit_pref_file()).unwrap_or_default();
        Mutex::new(BuildKit::from_id(id.trim()))
    })
}

pub fn selected_kit() -> BuildKit {
    kit_slot().lock().ok().map(|g| *g).unwrap_or(BuildKit::DesktopDev)
}

/// 选择构建套件、持久化偏好并同步运行目标（Desktop ↔ Android）。
pub fn select_kit(kit: BuildKit) {
    if let Ok(mut g) = kit_slot().lock() {
        *g = kit;
    }
    let file = kit_pref_file();
    if let Some(parent) = file.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        tracing::warn!("[Runner] 创建套件偏好目录失败（{}）：{}", parent.display(), e);
    }
    let _ = std::fs::write(&file, kit.id());
    set_target(match kit {
        BuildKit::Android => RunTarget::Android,
        BuildKit::DesktopDev | BuildKit::DesktopRelease => RunTarget::Desktop,
    });
}

/// 单行构建套件摘要（向导 / 状态栏回显，全部来自真实探测）。
pub fn kit_summary() -> String {
    let tc = toolchain();
    format!(
        "{} · rustc {} · cargo {} · {}{}",
        selected_kit().label(),
        tc.rustc_version,
        tc.cargo_version,
        if tc.host.is_empty() { "未知目标" } else { &tc.host },
        if selected_kit() == BuildKit::Android && !(tc.adb && tc.cargo_apk) {
            "（缺少 adb / cargo-apk）"
        } else {
            ""
        }
    )
}

/// 构建套件清单文本（供设置对话框展示真实可用性）。
pub fn kit_list_text() -> String {
    let tc = toolchain();
    format!(
        "✓ Desktop · dev (Debug) — rustc {} / cargo {} / {}\n\
         ✓ Desktop · release — cargo build --release\n\
         {} Android · cargo apk + adb — {}\n\
         {} Web · wasm32-unknown-unknown — {}",
        tc.rustc_version,
        tc.cargo_version,
        if tc.host.is_empty() { "未知目标" } else { &tc.host },
        if tc.adb && tc.cargo_apk { "✓" } else { "✗" },
        if tc.adb && tc.cargo_apk { "已就绪" } else { "需安装 adb 与 cargo-apk" },
        if tc.wasm { "✓" } else { "✗" },
        if tc.wasm { "已就绪" } else { "未安装 wasm32 target" },
    )
}

/// 真实 `cargo build`（stdout/stderr 同样回投到「编译输出」面板）。
pub fn start_build(project_root: &Path, diags: &Diagnostics) -> Result<RunSession, String> {
    let errors = diags.errors().count();
    if errors > 0 {
        return Err(format!("构建前校验门禁：{} 个阻断错误未清零，已禁止构建", errors));
    }
    let kit = selected_kit();
    if kit == BuildKit::Android {
        return Err("Android 套件请使用「运行」启动设备打包流水线（需 adb 与在线设备）".to_string());
    }
    let manifest = find_manifest(project_root)
        .ok_or_else(|| format!("未找到 Cargo.toml：{}", project_root.display()))?;
    let mut args = vec!["build".to_string()];
    if let Some(flag) = kit.mode_flag() {
        args.push(flag.to_string());
    }
    args.push("--manifest-path".to_string());
    args.push(manifest.to_string_lossy().to_string());
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let cmd = format!("cargo {}", args.join(" "));
    let child = spawn_captured("cargo", &arg_refs)?;
    Ok(RunSession { target: RunTarget::Desktop, child: Some(child), command: cmd })
}

/// 为「开始调试」执行真实的 dev profile 构建，并返回待调试可执行文件。
/// 刻意忽略当前构建套件的 `--release`：调试需要未裁剪的符号与行号信息。
pub fn start_debug_build(project_root: &Path, diags: &Diagnostics) -> Result<(RunSession, PathBuf), String> {
    let errors = diags.errors().count();
    if errors > 0 {
        return Err(format!("调试前校验门禁：{} 个阻断错误未清零", errors));
    }
    let manifest = find_manifest(project_root)
        .ok_or_else(|| format!("未找到 Cargo.toml：{}", project_root.display()))?;
    let exe = find_debug_exe(&manifest)
        .ok_or_else(|| "未能从 Cargo.toml 解析可执行文件名".to_string())?;
    let manifest_s = manifest.to_string_lossy().to_string();
    let args = ["build", "--manifest-path", &manifest_s];
    let cmd = format!("cargo {}", args.join(" "));
    let child = spawn_captured("cargo", &args)?;
    Ok((RunSession { target: RunTarget::Desktop, child: Some(child), command: cmd }, exe))
}

/// 从 `Cargo.toml` 的 `[package] name` 推导 `target/debug/<name>[.exe]`。
pub fn find_debug_exe(manifest: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let mut in_package = false;
    let mut name = None;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
            continue;
        }
        if in_package && let Some(rest) = t.strip_prefix("name") && let Some(rest) = rest.trim_start().strip_prefix('=') {
            let v = rest.trim().trim_matches('"').trim_matches('\'');
            if !v.is_empty() {
                name = Some(v.to_string());
                break;
            }
        }
    }
    let target_dir = manifest.parent()?.join("target").join("debug");
    let name = name?;
    let exe = if cfg!(windows) { format!("{}.exe", name) } else { name };
    Some(target_dir.join(exe))
}

fn find_manifest(root: &Path) -> Option<PathBuf> {
    let direct = root.join("Cargo.toml");
    if direct.is_file() {
        return Some(direct);
    }
    // 工程根为 assets/ui 所在目录时，向上找最近的 Cargo.toml。
    let mut cur = root.to_path_buf();
    for _ in 0..6 {
        if cur.pop() && cur.join("Cargo.toml").is_file() {
            return Some(cur.join("Cargo.toml"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::{Diagnostic, DiagnosticSeverity};

    #[test]
    fn kit_selection_syncs_target_and_summary() {
        assert_eq!(BuildKit::from_id(BuildKit::DesktopRelease.id()), BuildKit::DesktopRelease);
        select_kit(BuildKit::DesktopDev);
        assert_eq!(target(), RunTarget::Desktop);
        assert!(kit_summary().contains("Desktop · dev"));
        assert!(kit_list_text().contains("Desktop · release"));
        select_kit(BuildKit::Android);
        assert_eq!(target(), RunTarget::Android);
        select_kit(BuildKit::DesktopRelease);
        assert_eq!(target(), RunTarget::Desktop);
        assert_eq!(selected_kit().mode_flag(), Some("--release"));
        select_kit(BuildKit::DesktopDev);
    }

    #[test]
    fn build_gate_blocks_when_errors_present() {
        let mut d = Diagnostics::new();
        d.push(Diagnostic::new(1, 1, DiagnosticSeverity::Error, "HYUI001", "broken"));
        assert!(start_build(Path::new("."), &d).unwrap_err().contains("构建前校验门禁"));
    }

    #[test]
    fn gate_blocks_when_errors_present() {
        let mut d = Diagnostics::new();
        assert!(start(RunTarget::Preview, Path::new("."), &d).is_ok());
        d.push(Diagnostic::new(1, 1, DiagnosticSeverity::Error, "HYUI001", "broken"));
        let err = start(RunTarget::Desktop, Path::new("."), &d).unwrap_err();
        assert!(err.contains("1 个阻断错误"));
    }
}
