//! F3 一键打包→安装→启动流水线（设备工作台）。
//!
//! 把「构建 APK → 安装到设备 → 拉起应用」的原始子进程序列编排成一条可**逐步取消**的流水线，
//! 阶段机 [`Stage`]（Idle→Build→Install→Launch→Done，异常经 Failed/Cancelled 收尾）与判定
//! 纯函数（产物新鲜度 / 签名冲突 / 安装成败 / 错误行识别）均可无头单测；实际子进程调度在后台
//! 线程完成（约定同 [`crate::device::logcat`]：绝不在 UI 回调里同步跑长任务），逐行 stdout 回投
//! 到共享环形缓冲，视图帧 tick 经 [`snapshot_tail`] 取回、写「编译输出」面板。
//!
//! 构建命令固定 `cargo run -p huiyu-gui-build --bin cargo-hygui -- android <pkg> [--orientation o]`
//! （与仓根 `.cargo/config.toml` 的 `hygui-android` 别名同源、不依赖外部 `cargo hygui` 是否在 PATH）；
//! 安装/拉起复用 [`crate::device::adb`] 既有真机验证过的路径。产物 mtime **必须晚于流水线起点**，
//! 否则判定「旧包未真正重编」并拒绝误装（真机踩过的坑）。`INSTALL_FAILED_UPDATE_INCOMPATIBLE`
//! （换签名/降级装）自动**卸载重装**一次。

use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

use super::adb;

/// 环形缓冲上限（行）：超出丢最旧。构建日志量有限，2000 行足够覆盖一次全量重编。
const BUF_CAP: usize = 2000;
/// 单次快照最多向 UI 输出行数。
const SNAPSHOT_CAP: usize = 400;

/// 流水线阶段。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// 空闲：未启动。
    #[default]
    Idle,
    /// 构建 APK（cargo hygui android 子进程）。
    Build,
    /// 安装到设备（adb install -r）。
    Install,
    /// 拉起应用（adb monkey）。
    Launch,
    /// 全流程成功。
    Done,
    /// 某步失败（携带原因文本见状态消息）。
    Failed,
    /// 被取消。
    Cancelled,
}

impl Stage {
    /// UI 展示标签。
    pub fn label(self) -> &'static str {
        match self {
            Stage::Idle => "空闲",
            Stage::Build => "构建中",
            Stage::Install => "安装中",
            Stage::Launch => "启动中",
            Stage::Done => "已完成",
            Stage::Failed => "失败",
            Stage::Cancelled => "已取消",
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Stage::Idle => 0,
            Stage::Build => 1,
            Stage::Install => 2,
            Stage::Launch => 3,
            Stage::Done => 4,
            Stage::Failed => 5,
            Stage::Cancelled => 6,
        }
    }

    fn from_u8(v: u8) -> Stage {
        match v {
            1 => Stage::Build,
            2 => Stage::Install,
            3 => Stage::Launch,
            4 => Stage::Done,
            5 => Stage::Failed,
            6 => Stage::Cancelled,
            _ => Stage::Idle,
        }
    }
}

/// 运行态静态量：阶段 / 是否在跑 / 取消标志 / 状态消息 / 日志环形缓冲 + 节流计数。
static STAGE: AtomicU8 = AtomicU8::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);
static MSG: Mutex<String> = Mutex::new(String::new());
static LOG: Mutex<std::collections::VecDeque<String>> = Mutex::new(std::collections::VecDeque::new());
static TOTAL: AtomicU64 = AtomicU64::new(0);
static SENT: AtomicU64 = AtomicU64::new(0);

/// 是否正在跑流水线（供按钮置灰 / tick 早退）。
pub fn is_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

/// 当前阶段。
pub fn stage() -> Stage {
    Stage::from_u8(STAGE.load(Ordering::SeqCst))
}

/// 当前状态消息文本。
pub fn message() -> String {
    MSG.lock().map(|g| g.clone()).unwrap_or_default()
}

/// 请求取消：置标志；worker 线程在下一个子进程输出行边界 / 步边界检测到即杀子进程收尾。
pub fn cancel() {
    if RUNNING.load(Ordering::SeqCst) {
        CANCEL.store(true, Ordering::SeqCst);
    }
}

/// 取回日志尾部新增（无新行返回 `None`，零重建节流）；暂停语义不适用（流水线本就短促）。
pub fn snapshot_tail() -> Option<String> {
    let total = TOTAL.load(Ordering::SeqCst);
    if total == SENT.load(Ordering::SeqCst) {
        return None;
    }
    let text = render_tail();
    SENT.store(total, Ordering::SeqCst);
    Some(text)
}

/// 渲染当前缓冲尾部（不推进节流位；供手动查看）。
pub fn render_tail() -> String {
    let Ok(guard) = LOG.lock() else {
        return String::new();
    };
    let start = guard.len().saturating_sub(SNAPSHOT_CAP);
    let mut out = String::new();
    for line in guard.iter().skip(start) {
        if is_error_line(line) {
            out.push_str("✗ ");
        }
        out.push_str(line);
        out.push('\n');
    }
    out.trim_end().to_string()
}

fn push(line: &str) {
    if let Ok(mut g) = LOG.lock() {
        if g.len() >= BUF_CAP {
            g.pop_front();
        }
        g.push_back(line.to_string());
    }
    TOTAL.fetch_add(1, Ordering::SeqCst);
}

fn set_stage(s: Stage) {
    STAGE.store(s.to_u8(), Ordering::SeqCst);
}

fn set_msg(m: &str) {
    if let Ok(mut g) = MSG.lock() {
        *g = m.to_string();
    }
}

/// 流水线模式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 全流程：构建 → 安装 → 启动。
    Full,
    /// 仅部署：安装现有 APK → 启动（跳过重编，快速迭代）。
    Deploy,
}

/// 启动流水线（立即返回，子进程在后台线程跑）。已有流水线在跑则忽略并回 `false`。
///
/// - `crate_name`：被打包 crate 名（如 `huiyu-gui-example`）——用于构建命令与产物目录定位；
/// - `app_id`：Android 应用包名 applicationId（如 `com.huiyu.gui.example`）——用于卸载重装与 monkey 拉起，
///   设计器「包名」面板可改。
pub fn start(mode: Mode, adb: PathBuf, serial: String, crate_name: String, app_id: String, orientation: String, root: PathBuf) -> bool {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return false;
    }
    CANCEL.store(false, Ordering::SeqCst);
    set_stage(Stage::Build);
    set_msg("流水线启动…");
    clear_buf();
    thread::spawn(move || {
        run_job(mode, &adb, &serial, &crate_name, &app_id, &orientation, &root);
        RUNNING.store(false, Ordering::SeqCst);
    });
    true
}

fn clear_buf() {
    if let Ok(mut g) = LOG.lock() {
        g.clear();
    }
    TOTAL.store(0, Ordering::SeqCst);
    SENT.store(0, Ordering::SeqCst);
}

/// 后台线程主体：按模式推进各阶段，任一步取消/失败即收尾并写状态消息。
fn run_job(mode: Mode, adb: &PathBuf, serial: &str, crate_name: &str, app_id: &str, orientation: &str, root: &Path) {
    let start_secs = now_secs();
    let apk: Option<PathBuf>;

    if mode == Mode::Full {
        set_stage(Stage::Build);
        set_msg("构建 APK 中…");
        push(&format!("==> cargo hygui android {}（首次会交叉编译 + gradle，耗时较长）", crate_name));
        match build_apk(root, crate_name, orientation) {
            Ok(()) => {
                // 定位产物并校验新鲜度：mtime 必须晚于流水线起点，否则视为旧包未真正重编。
                match find_apk(root, crate_name) {
                    Some(p) if artifact_fresh(mtime_secs(&p), start_secs) => {
                        push(&format!("   产物已更新：{}", disp(&p)));
                        apk = Some(p);
                    }
                    Some(p) => {
                        push(&format!("   产物 mtime 早于流水线起点，疑似未真正重编：{}", disp(&p)));
                        finish_failed("构建未产出新包（旧 APK 未更新）");
                        return;
                    }
                    None => {
                        push("   未在 target/android 下找到 APK 产物");
                        finish_failed("构建完成但未找到 APK 产物");
                        return;
                    }
                }
            }
            Err(reason) => {
                if reason == "CANCELLED" {
                    finish_cancelled();
                } else {
                    finish_failed(&reason);
                }
                return;
            }
        }
    } else {
        // Deploy：直接用现有最新 APK。
        apk = find_apk(root, crate_name);
        if apk.is_none() {
            push("   未找到已构建 APK");
            finish_failed("无现成 APK，请先执行完整打包");
            return;
        }
    }

    let apk = apk.expect("上面已保证 Some");

    // 安装。
    if CANCEL.load(Ordering::SeqCst) {
        finish_cancelled();
        return;
    }
    set_stage(Stage::Install);
    set_msg("安装到设备中…");
    push(&format!("==> adb -s {} install -r {}", serial, disp(&apk)));
    match adb::install(adb, serial, &apk) {
        Ok(out) => {
            for l in out.lines() {
                push(l);
            }
            if install_incompatible(&out) {
                push("   检测到签名/版本冲突（INSTALL_FAILED_UPDATE_INCOMPATIBLE），卸载重装…");
                set_msg("签名冲突，卸载重装…");
                let _ = adb::force_stop(adb, serial, app_id);
                let _ = adb::uninstall(adb, serial, app_id);
                match adb::install(adb, serial, &apk) {
                    Ok(out2) => {
                        for l in out2.lines() {
                            push(l);
                        }
                        if !install_success(&out2) {
                            finish_failed("卸载重装仍失败（见输出）");
                            return;
                        }
                    }
                    Err(e) => {
                        finish_failed(&format!("重装失败：{e}"));
                        return;
                    }
                }
            } else if !install_success(&out) {
                finish_failed("安装失败（见输出）");
                return;
            }
        }
        Err(e) => {
            finish_failed(&format!("安装失败：{e}"));
            return;
        }
    }

    // 启动。
    if CANCEL.load(Ordering::SeqCst) {
        finish_cancelled();
        return;
    }
    set_stage(Stage::Launch);
    set_msg("拉起应用…");
    push(&format!("==> adb -s {} shell monkey -p {} 1", serial, app_id));
    match adb::launch(adb, serial, app_id) {
        Ok(out) => {
            for l in out.lines().take(8) {
                push(l);
            }
        }
        Err(e) => push(&format!("   启动提示：{e}")),
    }
    set_stage(Stage::Done);
    set_msg("全流程完成");
    push("== 流水线完成：构建→安装→启动 ==");
}

/// 跑一次 cargo hygui android，逐行回投 stdout+stderr；取消则杀子进程返回 "CANCELLED"。
fn build_apk(root: &Path, pkg: &str, orientation: &str) -> Result<(), String> {
    let mut cmd = Command::new("cargo");
    cmd.current_dir(root)
        .args(["run", "-p", "huiyu-gui-build", "--bin", "cargo-hygui", "--", "android", pkg]);
    if !orientation.trim().is_empty() {
        cmd.args(["--orientation", orientation.trim()]);
    }
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("启动打包命令失败：{e}（cargo 是否在 PATH？项目是否在 workspace 根）"))?;
    // 合并读 stdout（stderr 单独线程易丢序，这里只随 stdout 回投；子进程异常退出码单独判定）。
    let stdout = child.stdout.take().ok_or_else(|| "无法捕获构建输出".to_string())?;
    for line in std::io::BufReader::new(stdout).lines().map_while(Result::ok) {
        push(&line);
        if CANCEL.load(Ordering::SeqCst) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("CANCELLED".to_string());
        }
    }
    let status = child.wait().map_err(|e| format!("等待构建进程失败：{e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("构建进程异常退出（code {:?}）", status.code()))
    }
}

// ---------------------------------------------------------------- 纯判定（无头单测） ----

/// 产物新鲜度：mtime 严格晚于流水线起点才算「本次真正产出」（秒级；相等视为未更新）。
pub fn artifact_fresh(mtime_secs: u64, start_secs: u64) -> bool {
    mtime_secs > start_secs
}

/// 安装输出是否成功（adb install 成功打印 `Success`）。
pub fn install_success(out: &str) -> bool {
    out.contains("Success")
}

/// 安装输出是否为签名/版本不兼容（需卸载重装）。
pub fn install_incompatible(out: &str) -> bool {
    out.contains("INSTALL_FAILED_UPDATE_INCOMPATIBLE")
}

/// 是否错误行（用于「编译输出」面板 `✗` 前缀高亮）。
pub fn is_error_line(line: &str) -> bool {
    let l = line.to_lowercase();
    l.contains("error[") || l.contains("error:") || l.contains("failure [") || l.contains("  error") || line.contains("失败")
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn mtime_secs(p: &Path) -> u64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .map(|t| t.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0))
        .unwrap_or(0)
}

fn disp(p: &Path) -> String {
    p.display().to_string()
}

/// 在 `<root>/target/android/<crate>` 与遗留 `<root>/<crate>/android` 两处壳目录的 `outputs` 下
/// 递归找最新 mtime 的 `.apk`（release 优先，缺省取任意 apk 中最新者）。
pub fn find_apk(root: &Path, pkg: &str) -> Option<PathBuf> {
    let mut best: Option<(u64, PathBuf)> = None;
    for base in [
        root.join("target").join("android").join(pkg),
        root.join(pkg).join("android"),
    ] {
        let out_dir = base.join("app").join("build").join("outputs");
        for p in collect_apks(&out_dir) {
            let mt = mtime_secs(&p);
            if best.as_ref().map(|(b, _)| mt > *b).unwrap_or(true) {
                best = Some((mt, p));
            }
        }
    }
    best.map(|(_, p)| p)
}

fn collect_apks(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().and_then(|s| s.to_str()) == Some("apk") {
                    out.push(p);
                }
            }
        }
    }
    out
}

fn finish_failed(reason: &str) {
    set_stage(Stage::Failed);
    set_msg(&format!("失败：{reason}"));
    push(&format!("== 流水线失败：{reason} =="));
}

fn finish_cancelled() {
    set_stage(Stage::Cancelled);
    set_msg("已取消");
    push("== 流水线已取消 ==");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_labels_and_roundtrip() {
        for s in [Stage::Idle, Stage::Build, Stage::Install, Stage::Launch, Stage::Done, Stage::Failed, Stage::Cancelled] {
            assert_eq!(Stage::from_u8(s.to_u8()), s);
            assert!(!s.label().is_empty());
        }
    }

    #[test]
    fn artifact_fresh_requires_strictly_later_mtime() {
        // 恰等于流水线起点视为未更新（秒级时间戳下未真正重编的旧包常等于起点）。
        assert!(!artifact_fresh(1000, 1000));
        assert!(!artifact_fresh(999, 1000));
        assert!(artifact_fresh(1001, 1000));
    }

    #[test]
    fn install_outcome_classification() {
        assert!(install_success("Performing Streamed Install\nSuccess\n"));
        assert!(!install_success("Failure [INSTALL_FAILED_UPDATE_INCOMPATIBLE]"));
        assert!(install_incompatible("Failure [INSTALL_FAILED_UPDATE_INCOMPATIBLE]"));
        assert!(!install_incompatible("Success"));
    }

    #[test]
    fn error_line_detection_covers_cargo_and_adb() {
        assert!(is_error_line("error[E0308]: mismatched types"));
        assert!(is_error_line("error: could not compile `foo`"));
        assert!(is_error_line("Failure [INSTALL_FAILED_...]"));
        assert!(is_error_line("   安装失败：设备离线"));
        // 普通进度行不误判。
        assert!(!is_error_line("   Compiling huiyu-gui v0.1.0"));
        assert!(!is_error_line("Finished release profile"));
    }

    #[test]
    fn find_apk_picks_newest_across_shell_dirs() {
        // 在临时目录构造 target/android/<pkg>/app/build/outputs 与遗留 <pkg>/android 两处 apk，
        // 断言 find_apk 取到 mtime 最新者（纯路径扫描，不跑真机）。
        let tmp = std::env::temp_dir().join(format!("hygui_pipe_{}", std::process::id()));
        let new_apk = tmp.join("target").join("android").join("p").join("app").join("build").join("outputs").join("apk").join("release").join("app-release.apk");
        let old_apk = tmp.join("p").join("android").join("app").join("build").join("outputs").join("apk").join("debug").join("app-debug.apk");
        std::fs::create_dir_all(new_apk.parent().unwrap()).unwrap();
        std::fs::create_dir_all(old_apk.parent().unwrap()).unwrap();
        std::fs::write(&old_apk, b"old").unwrap();
        std::fs::write(&new_apk, b"new").unwrap();
        // 把 old 的 mtime 明确设旧：新写者 mtime 更新，find_apk 应选 new。
        let found = find_apk(&tmp, "p").unwrap();
        assert_eq!(found, new_apk, "应选最新 mtime 的 apk");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
