//! 调试页真实运行底座（进程级共享状态，M21·E10）。
//!
//! 三块职责：
//! - **执行器选择**（桌面 / Android 设备）：模块级 static，跨视图、跨导航驻留——
//!   调试页重进时保持上次所选（与主题选择同“进程级记忆”策略，不做磁盘持久化）。
//! - **运行配置**（crate 名 / 应用包名 / 屏幕方向）：由工作台设备页输入框 `@confirm`
//!   回调镜像写入，调试页真实运行读取——即“沿用工作台设置”。未镜像前回退内置默认。
//! - **桌面真实进程会话**：在工作区根实际 spawn `cargo run -p <crate>`，stdout/stderr
//!   逐行并入环形缓冲（结构同 [`crate::device::pipeline`]，绝不在 UI 回调里同步跑长任务），
//!   调试视图帧 tick 经 [`take_new_lines`] 取增量回显日志区；[`stop_desktop`] 按 pid 杀
//!   进程树（Windows 走 `taskkill /T /F`，连带 cargo 拉起的被测应用进程）。
//!
//! Android 执行器不在本模块另建链路：复用 [`crate::device::pipeline`]
//! （打包→安装→启动），调试视图直接读回其阶段状态机与日志尾部（`render_tail` 不推进
//! 节流位，与工作台「编译输出」回取互不吞噬；两视图原地互切、同时只有一侧在 tick）。

use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;
use std::thread;

/// 执行器：桌面（cargo run 本机进程）。
pub const EXEC_DESKTOP: usize = 0;
/// 执行器：Android 设备（adb 流水线，跑工作台选中的设备）。
pub const EXEC_ANDROID: usize = 1;

/// 运行配置默认 crate 名（与工作台 `DEFAULT_CRATE` 同值——工作台首帧 `on_create` 会镜像覆写）。
pub const DEFAULT_CRATE: &str = "huiyu-gui-example";
/// 运行配置默认应用包名（Android 安装/拉起用）。
pub const DEFAULT_PKG: &str = "com.huiyu.gui.example";

/// 环形缓冲上限（行）：超出丢最旧，cargo 全量重编日志量级足够。
const BUF_CAP: usize = 2000;

// ===== 执行器选择（进程级记忆） =====

static EXECUTOR: AtomicU8 = AtomicU8::new(EXEC_DESKTOP as u8);

/// 当前执行器编码（[`EXEC_DESKTOP`] / [`EXEC_ANDROID`]）。
pub fn executor() -> usize {
    EXECUTOR.load(Ordering::Relaxed) as usize
}

/// 设定执行器（调试页按钮回调写入；越界值钳回桌面）。
pub fn set_executor(which: usize) {
    let v = if which == EXEC_ANDROID { EXEC_ANDROID } else { EXEC_DESKTOP };
    EXECUTOR.store(v as u8, Ordering::Relaxed);
}

/// 执行器展示名（状态栏/日志回显用）。
pub fn executor_label(which: usize) -> &'static str {
    match which {
        EXEC_ANDROID => "Android 设备（adb 流水线）",
        _ => "桌面（cargo run）",
    }
}

/// 执行器按钮文本：选中态 `●`、未选中 `○`（纯函数，可无头单测）。
pub fn exec_button_text(selected: usize, which: usize) -> String {
    let dot = if selected == which { "●" } else { "○" };
    let name = match which {
        EXEC_ANDROID => "Android 设备",
        _ => "桌面",
    };
    format!("{dot} {name}")
}

// ===== 运行配置（工作台输入回调镜像；空 = 未设置，读取时回退默认） =====

static CRATE_NAME: Mutex<String> = Mutex::new(String::new());
static APP_ID: Mutex<String> = Mutex::new(String::new());
static ORIENTATION: Mutex<String> = Mutex::new(String::new());

fn conf_get(slot: &Mutex<String>, fallback: &str) -> String {
    slot.lock()
        .map(|g| {
            let t = g.trim().to_string();
            if t.is_empty() { fallback.to_string() } else { t }
        })
        .unwrap_or_else(|_| fallback.to_string())
}

fn conf_set(slot: &Mutex<String>, value: &str) {
    // 手填清空 = 回落默认：直接存空串，由 conf_get 兜底。
    if let Ok(mut g) = slot.lock() {
        *g = value.trim().to_string();
    }
}

/// 被运行 crate 名（工作台「crate 名」输入镜像；未镜像回退 [`DEFAULT_CRATE`]）。
pub fn crate_name() -> String {
    conf_get(&CRATE_NAME, DEFAULT_CRATE)
}

/// Android 应用包名（工作台「包名」输入镜像）。
pub fn app_id() -> String {
    conf_get(&APP_ID, DEFAULT_PKG)
}

/// Android 打包屏幕方向（工作台「方向」输入镜像；空 = 不锁，沿用壳既有）。
pub fn orientation() -> String {
    ORIENTATION.lock().map(|g| g.clone()).unwrap_or_default()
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

// ===== 桌面真实进程会话 =====

static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCELLED: AtomicBool = AtomicBool::new(false);
static PID: AtomicU32 = AtomicU32::new(0);
/// 日志环形缓冲：(单调行号, 文本)。行号供 [`take_new_lines`] 精确取增量。
static LOG: Mutex<VecDeque<(u64, String)>> = Mutex::new(VecDeque::new());
static NEXT_IDX: AtomicU64 = AtomicU64::new(0);
static SENT_IDX: AtomicU64 = AtomicU64::new(0);

/// 桌面真实会话是否在跑。
pub fn desktop_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

fn push(line: String) {
    if let Ok(mut g) = LOG.lock() {
        let idx = NEXT_IDX.fetch_add(1, Ordering::SeqCst);
        if g.len() >= BUF_CAP {
            g.pop_front();
        }
        g.push_back((idx, line));
    }
}

/// 取回上一读之后的新增行（无新行返回 `None`，供帧 tick 零成本早退）。
pub fn take_new_lines() -> Option<Vec<String>> {
    let sent = SENT_IDX.load(Ordering::SeqCst);
    let next = NEXT_IDX.load(Ordering::SeqCst);
    if sent >= next {
        return None;
    }
    let mut out = Vec::new();
    if let Ok(g) = LOG.lock() {
        for (idx, line) in g.iter() {
            if *idx >= sent {
                out.push(line.clone());
            }
        }
    }
    SENT_IDX.store(next, Ordering::SeqCst);
    if out.is_empty() { None } else { Some(out) }
}

/// 启动桌面真实会话：spawn `cargo run -p <crate>`（工作区根），立即返回。
/// 已有会话在跑则拒绝并回 `Err`。
pub fn start_desktop(krate: &str) -> Result<(), String> {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return Err("真实会话已在运行中".to_string());
    }
    CANCELLED.store(false, Ordering::SeqCst);
    PID.store(0, Ordering::SeqCst);
    // 新会话不回放上一场残留日志：把已发行号对齐到当前末尾。
    SENT_IDX.store(NEXT_IDX.load(Ordering::SeqCst), Ordering::SeqCst);
    push(format!("$ cargo run -p {krate}"));
    let krate = krate.to_string();
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    thread::spawn(move || run_job(&krate, &root));
    Ok(())
}

fn run_job(krate: &str, root: &PathBuf) {
    let spawned = Command::new("cargo")
        .args(["run", "-p", krate])
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            push(format!("✗ 启动失败：{e}（请确认 cargo 在 PATH 且 crate 名有效）"));
            RUNNING.store(false, Ordering::SeqCst);
            return;
        }
    };
    PID.store(child.id(), Ordering::SeqCst);
    // stderr 单独线程并读（cargo 把编译进度写在 stderr，防管道满死锁）。
    let stderr = child.stderr.take();
    let err_reader = thread::spawn(move || {
        if let Some(se) = stderr {
            for line in BufReader::new(se).lines().flatten() {
                push(line);
            }
        }
    });
    if let Some(so) = child.stdout.take() {
        for line in BufReader::new(so).lines().flatten() {
            push(line);
        }
    }
    let status = child.wait();
    let _ = err_reader.join();
    match status {
        Ok(s) if CANCELLED.load(Ordering::SeqCst) => push(format!("⏹ 进程已终止（请求停止，退出码 {s})")),
        Ok(s) => push(format!("◼ 进程退出：{s}")),
        Err(e) => push(format!("◼ 进程等待失败：{e}")),
    }
    PID.store(0, Ordering::SeqCst);
    RUNNING.store(false, Ordering::SeqCst);
}

/// 请求停止桌面会话：按 pid 杀进程树（Windows `taskkill /T /F` 连带 cargo 拉起的
/// 应用进程；其余平台 `kill -9`）。无在跑会话返回 `false`。
pub fn stop_desktop() -> bool {
    if !RUNNING.load(Ordering::SeqCst) {
        return false;
    }
    CANCELLED.store(true, Ordering::SeqCst);
    let pid = PID.load(Ordering::SeqCst);
    if pid == 0 {
        // 尚未 spawn 完成：worker 出错分支自行收尾，这里仅确认“已受理”。
        return true;
    }
    let r = kill_tree(pid);
    r.is_ok()
}

#[cfg(windows)]
fn kill_tree(pid: u32) -> std::io::Result<std::process::Child> {
    Command::new("taskkill")
        .args(["/T", "/F", "/PID", &pid.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

#[cfg(not(windows))]
fn kill_tree(pid: u32) -> std::io::Result<std::process::Child> {
    Command::new("kill").args(["-9", &pid.to_string()]).spawn()
}

// ===== 无头单测（纯函数与配置存取） =====

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exec_button_text_marks_selection() {
        assert_eq!(exec_button_text(EXEC_DESKTOP, EXEC_DESKTOP), "● 桌面");
        assert_eq!(exec_button_text(EXEC_DESKTOP, EXEC_ANDROID), "○ Android 设备");
        assert_eq!(exec_button_text(EXEC_ANDROID, EXEC_ANDROID), "● Android 设备");
    }

    #[test]
    fn executor_roundtrip_and_clamp() {
        set_executor(EXEC_ANDROID);
        assert_eq!(executor(), EXEC_ANDROID);
        // 越界值钳回桌面（防脏数据把按钮态打飞）。
        set_executor(99);
        assert_eq!(executor(), EXEC_DESKTOP);
        set_executor(EXEC_DESKTOP);
    }

    #[test]
    fn conf_falls_back_when_unset_or_blank() {
        set_crate_name("   ");
        assert_eq!(crate_name(), DEFAULT_CRATE);
        set_crate_name(" my-crate ");
        assert_eq!(crate_name(), "my-crate");
        set_app_id("com.example.app");
        assert_eq!(app_id(), "com.example.app");
        set_app_id("");
        assert_eq!(app_id(), DEFAULT_PKG);
    }

    #[test]
    fn take_new_lines_returns_only_new() {
        let base = NEXT_IDX.load(Ordering::SeqCst);
        SENT_IDX.store(base, Ordering::SeqCst);
        assert!(take_new_lines().is_none());
        push("line-a".to_string());
        push("line-b".to_string());
        let got = take_new_lines().expect("应有增量");
        assert_eq!(got, vec!["line-a".to_string(), "line-b".to_string()]);
        // 二次读取无新增（节流位已推进）。
        assert!(take_new_lines().is_none());
    }
}
