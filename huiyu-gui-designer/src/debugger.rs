//! IDEA 风格「调试」工具窗的真实底座：本机调试器探测 + 断点持久化 + 调试启动。
//!
//! 设计口径（与 0.1.8 的构建套件一致，绝不做静态假状态）：
//! - 只认本机真实可执行的 `rust-lldb` / `lldb` / `rust-gdb` / `gdb`；
//! - 断点按 `绝对路径:行号` 持久化在 `<exe>/data/breakpoints.txt`，重启保留；
//! - 「开始调试」先执行真实 `cargo build`（保证调试符号与源码一致），再按断点生成
//!   LLDB/GDB 启动参数并在独立终端启动交互调试会话，捕获不到 DAP 就不假装单步/变量监视。

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// 本机可用的原生调试器（按 Windows/MSVC 适配度排序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebuggerKind {
    Lldb,
    Gdb,
}

impl DebuggerKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Lldb => "LLDB",
            Self::Gdb => "GDB",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DebuggerProbe {
    pub kind: Option<DebuggerKind>,
    pub program: String,
    pub lldb: bool,
    pub rust_lldb: bool,
    pub gdb: bool,
    pub rust_gdb: bool,
}

fn probe_cmd(program: &str) -> bool {
    Command::new(program)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Windows 上 MSVC 工具链的 `rust-lldb.exe` 垫片不可用（提示 not applicable），
/// 而 LLVM 官方安装的 `lldb.exe` 支持 MSVC PDB，故同时探测标准安装目录。
fn candidate_paths(name: &str) -> Vec<String> {
    let mut out = vec![name.to_string()];
    if cfg!(windows) {
        for root in ["C:/Program Files/LLVM/bin", "C:/Program Files (x86)/LLVM/bin", "D:/LLVM/bin"] {
            out.push(format!("{}/{}.exe", root, name));
        }
        if let Ok(dir) = std::env::var("LLVM_INSTALL_DIR") {
            out.push(format!("{}/bin/{}.exe", dir.replace('\\', "/"), name));
        }
        // 免管理员权限的便携 LLDB（conda-forge 解压到 LOCALAPPDATA），或显式指定路径。
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let base = local.replace('\\', "/");
            out.push(format!("{}/HuiyuStudio/LLDB/Library/bin/{}.exe", base, name));
            out.push(format!("{}/HuiyuStudio/LLDB/bin/{}.exe", base, name));
        }
        if let Ok(exe) = std::env::var("HYGUI_LLDB") {
            out.insert(0, exe.replace('\\', "/"));
        }
    }
    out
}

fn first_working(names: &[&str]) -> Option<(String, bool)> {
    for &name in names {
        for path in candidate_paths(name) {
            if probe_cmd(&path) {
                return Some((path, name.starts_with("lldb")));
            }
        }
    }
    None
}

/// LLDB 解析 MSVC PDB 行号/符号需要 VS 的 DIA SDK（`msdia140.dll`）。
/// 便携版 LLDB 不带该 DLL，首次探测时从本机 VS2022 自动补齐到 LLDB 同目录。
fn ensure_dia_sdk(lldb_program: &str) {
    let bin_dir = Path::new(lldb_program).parent();
    let Some(bin_dir) = bin_dir else { return };
    let target = bin_dir.join("msdia140.dll");
    if target.is_file() {
        return;
    }
    for edition in ["Community", "Professional", "Enterprise", "BuildTools"] {
        for year in ["2022", "2019"] {
            for rel in ["DIA SDK/bin/amd64/msdia140.dll", "Common7/IDE/msdia140.dll"] {
                for root in ["C:/Program Files/Microsoft Visual Studio", "C:/Program Files (x86)/Microsoft Visual Studio"] {
                    let src = Path::new(root).join(year).join(edition).join(rel);
                    if src.is_file() && std::fs::copy(&src, &target).is_ok() {
                        return;
                    }
                }
            }
        }
    }
}

fn detect() -> DebuggerProbe {
    let rust_lldb = probe_cmd("rust-lldb");
    let lldb = candidate_paths("lldb").iter().any(|p| probe_cmd(p));
    let rust_gdb = probe_cmd("rust-gdb");
    let gdb = candidate_paths("gdb").iter().any(|p| probe_cmd(p));
    let (kind, program) = if let Some((path, _)) = first_working(&["lldb", "rust-lldb"]) {
        ensure_dia_sdk(&path);
        (Some(DebuggerKind::Lldb), path)
    } else if let Some((path, _)) = first_working(&["gdb", "rust-gdb"]) {
        (Some(DebuggerKind::Gdb), path)
    } else {
        (None, String::new())
    };
    DebuggerProbe { kind, program, lldb, rust_lldb, gdb, rust_gdb }
}

pub fn probe() -> &'static DebuggerProbe {
    static PROBE: OnceLock<DebuggerProbe> = OnceLock::new();
    PROBE.get_or_init(detect)
}

/// 调试器探测摘要（供「调试」工具窗与工具链探测对话框展示）。
pub fn probe_text() -> String {
    let p = probe();
    let mut out = String::new();
    out.push_str(&format!("{} rust-lldb  {}\n", if p.rust_lldb { "✓" } else { "✗" }, "（LLVM 工具链）"));
    out.push_str(&format!("{} lldb       {}\n", if p.lldb { "✓" } else { "✗" }, "（系统 LLDB）"));
    out.push_str(&format!("{} rust-gdb   {}\n", if p.rust_gdb { "✓" } else { "✗" }, "（GNU 工具链）"));
    out.push_str(&format!("{} gdb        {}\n", if p.gdb { "✓" } else { "✗" }, "（系统 GDB）"));
    match p.kind {
        Some(k) => out.push_str(&format!("已选调试器：{} ({})", k.label(), p.program)),
        None => out.push_str("未检测到本机调试器：Windows/MSVC 请安装 LLVM 19（含 lldb.exe）及 VS DIA SDK，或使用 GDB。"),
    }
    out
}

/// 一条断点（编辑器文件绝对路径 + 1 基行号）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breakpoint {
    pub file: String,
    pub line: usize,
}

impl Breakpoint {
    fn encode(&self) -> String {
        format!("{}:{}", self.file.replace('\\', "/"), self.line)
    }

    fn decode(line: &str) -> Option<Self> {
        let line = line.trim();
        let (file, num) = line.rsplit_once(':')?;
        let num = num.parse::<usize>().ok()?;
        if file.is_empty() || num == 0 {
            return None;
        }
        Some(Breakpoint { file: file.to_string(), line: num })
    }

    pub fn display(&self) -> String {
        let name = Path::new(&self.file)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| self.file.clone());
        format!("{} : {}", name, self.line)
    }
}

fn store_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
        .join("breakpoints.txt")
}

static BREAKPOINTS: OnceLock<Mutex<Vec<Breakpoint>>> = OnceLock::new();

fn slot() -> &'static Mutex<Vec<Breakpoint>> {
    BREAKPOINTS.get_or_init(|| {
        let mut bps = Vec::new();
        if let Ok(text) = std::fs::read_to_string(store_path()) {
            for line in text.lines() {
                if let Some(bp) = Breakpoint::decode(line)
                    && !bps.contains(&bp)
                {
                    bps.push(bp);
                }
            }
        }
        Mutex::new(bps)
    })
}

fn save(bps: &[Breakpoint]) {
    let path = store_path();
    if let Some(parent) = path.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        tracing::warn!("[Debugger] 创建断点目录失败：{}", e);
    }
    let text = bps.iter().map(Breakpoint::encode).collect::<Vec<_>>().join("\n");
    if let Err(e) = std::fs::write(&path, text) {
        tracing::warn!("[Debugger] 保存断点失败：{}", e);
    }
}

/// 切断点：存在则移除，不存在则新增；返回切后是否处于「已设断点」态。
pub fn toggle(file: &str, line: usize) -> bool {
    let normalized = file.replace('\\', "/");
    if normalized.is_empty() || line == 0 {
        return false;
    }
    let bp = Breakpoint { file: normalized, line };
    let mut g = slot().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(pos) = g.iter().position(|x| x == &bp) {
        g.remove(pos);
        save(&g);
        false
    } else {
        g.push(bp);
        save(&g);
        true
    }
}

pub fn list() -> Vec<Breakpoint> {
    slot().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// 仅列当前工程下的断点（供调试工具窗显示，避免跨工程串味）。
pub fn list_for_project(root: &Path) -> Vec<Breakpoint> {
    let prefix = root.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase();
    list().into_iter()
        .filter(|bp| bp.file.to_lowercase().starts_with(&prefix))
        .collect()
}

pub fn clear_project(root: &Path) {
    let prefix = root.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_lowercase();
    let mut g = slot().lock().unwrap_or_else(|e| e.into_inner());
    let before = g.len();
    g.retain(|bp| !bp.file.to_lowercase().starts_with(&prefix));
    if g.len() != before {
        save(&g);
    }
}

/// 生成原生调试器的断点参数（LLDB `-o` / GDB `-ex`）。
pub fn debugger_args(kind: DebuggerKind, bps: &[Breakpoint]) -> Vec<String> {
    let mut args = Vec::new();
    for bp in bps {
        // MSVC PDB（经 DIA SDK）在 LLDB 中以编译期记录的源文件名索引，
        // 传绝对路径会匹配失败（pending 无 locations），故用文件名。
        let name = Path::new(&bp.file)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| bp.file.clone());
        match kind {
            DebuggerKind::Lldb => {
                args.push("-o".to_string());
                args.push(format!("breakpoint set --file {} --line {}", name, bp.line));
            }
            DebuggerKind::Gdb => {
                args.push("-ex".to_string());
                args.push(format!("break {} :{}", name, bp.line));
            }
        }
    }
    args.push(match kind {
        DebuggerKind::Lldb => "-o".to_string(),
        DebuggerKind::Gdb => "-ex".to_string(),
    });
    args.push("run".to_string());
    args
}

/// 生成真实可复制的调试启动命令行（供工具窗回显）。
pub fn debug_command(program: &str, kind: DebuggerKind, bps: &[Breakpoint], exe: &Path) -> String {
    let mut parts = vec![shell_quote(program)];
    parts.extend(debugger_args(kind, bps).iter().map(|arg| shell_quote(arg)));
    match kind {
        DebuggerKind::Lldb => {
            parts.push("--".to_string());
            parts.push(shell_quote(&exe.to_string_lossy().to_string()));
        }
        DebuggerKind::Gdb => {
            parts.push("--args".to_string());
            parts.push(shell_quote(&exe.to_string_lossy().to_string()));
        }
    }
    parts.join(" ")
}

fn shell_quote(s: &str) -> String {
    if s.chars().all(|c| c.is_ascii_alphanumeric() || "-_./:=+".contains(c)) && !s.is_empty() {
        s.to_string()
    } else {
        format!("\"{}\"", s.replace('"', "\\\""))
    }
}

/// 在独立终端启动交互调试会话（先写一份可复用的 `.bat` 启动脚本，再拉起终端）。
///
/// 返回人类可读的启动说明；无调试器时返回带安装建议的错误。
#[allow(dead_code)]
pub fn launch_in_terminal(root: &Path, exe: &Path) -> Result<String, String> {
    let p = probe();
    let kind = p.kind.ok_or_else(|| format!("本机未检测到调试器。\n{}", probe_text()))?;
    if !exe.is_file() {
        return Err(format!("未找到可调试程序：{}（请先执行一次构建）", exe.display()));
    }
    let bps = list_for_project(root);
    let cmd = debug_command(&p.program, kind, &bps, exe);
    let script = std::env::current_exe()
        .ok()
        .and_then(|x| x.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("data")
        .join("debug_launch.bat");
    if let Some(parent) = script.parent()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        return Err(format!("创建调试脚本目录失败：{}", e));
    }
    let body = format!(
        "@echo off\r\nchcp 65001 >nul\r\ntitle Huiyu Debug - {}\r\ncd /d \"{}\"\r\n{}\r\necho.\r\necho [调试会话已结束]\r\npause\r\n",
        root.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
        root.display(),
        cmd
    );
    std::fs::write(&script, body).map_err(|e| format!("写入调试脚本失败：{}", e))?;
    let mut c = Command::new("cmd");
    c.args(["/C", "start", "Huiyu Debug"])
        .arg(&script);
    c.spawn().map_err(|e| format!("启动调试终端失败：{}", e))?;
    Ok(format!("已在独立终端启动 {}，预置 {} 个断点。\n命令：{}", kind.label(), bps.len(), cmd))
}

// ====================  设计器内嵌交互调试会话  ====================
// 与「独立终端」互补：直接从设计器拉起真实 LLDB/GDB 子进程，stdin 保活，
// stdout/stderr 逐行回投到「调试」面板；继续/单步/停止通过 stdin 下发真实调试器命令。

static DEBUG_OUTPUT: Mutex<String> = Mutex::new(String::new());

struct ActiveSession {
    stdin: Option<ChildStdin>,
    child: Child,
}

static SESSION: Mutex<Option<ActiveSession>> = Mutex::new(None);

pub fn append_debug_output(line: &str) {
    let Ok(mut g) = DEBUG_OUTPUT.lock() else { return };
    if !g.is_empty() {
        g.push('\n');
    }
    g.push_str(line);
    let count = g.lines().count();
    if count > 400 {
        let skip = count - 400;
        let start = g.lines().take(skip).map(str::len).sum::<usize>() + skip;
        *g = g[start.min(g.len())..].to_string();
    }
}

/// 取走并清空本轮新增的调试器输出（帧 tick 回投到「调试」面板）。
pub fn take_debug_output() -> Option<String> {
    let Ok(mut g) = DEBUG_OUTPUT.lock() else { return None };
    if g.is_empty() { None } else { Some(std::mem::take(&mut *g)) }
}

pub fn is_session_active() -> bool {
    SESSION.lock().map(|g| g.is_some()).unwrap_or(false)
}

/// 向运行中的调试会话下发一条真实调试器命令（continue / next / step / frame variable / bt / quit）。
pub fn send_debug_command(command: &str) -> Result<(), String> {
    let mut g = SESSION.lock().map_err(|e| e.to_string())?;
    let session = g.as_mut().ok_or_else(|| "当前无运行中的调试会话".to_string())?;
    append_debug_output(&format!("(lldb) {}", command));
    let stdin = session.stdin.as_mut().ok_or_else(|| "调试会话标准输入已关闭".to_string())?;
    stdin.write_all(format!("{}\n", command).as_bytes())
        .and_then(|_| stdin.flush())
        .map_err(|e| format!("下发调试命令失败：{}", e))
}

/// 结束当前调试会话（发送 quit，必要时强制 kill）。
pub fn stop_session() {
    let had = is_session_active();
    if had {
        let _ = send_debug_command("quit");
    }
    let mut g = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mut s) = g.take() {
        let _ = s.child.kill();
        let _ = s.child.wait();
        append_debug_output("== 调试会话已结束 ==");
    }
}

/// 启动内嵌交互调试会话：预置当前工程全部断点并自动 `run`，停在断点后可继续/单步。
pub fn start_session(root: &Path, exe: &Path) -> Result<String, String> {
    let p = probe();
    let kind = p.kind.ok_or_else(|| format!("本机未检测到调试器。\n{}", probe_text()))?;
    if !exe.is_file() {
        return Err(format!("未找到可调试程序：{}（请先执行一次构建）", exe.display()));
    }
    stop_session();
    let bps = list_for_project(root);
    let mut args = debugger_args(kind, &bps);
    match kind {
        DebuggerKind::Lldb => {
            args.push("--".to_string());
            args.push(exe.to_string_lossy().to_string());
        }
        DebuggerKind::Gdb => {
            args.push("--args".to_string());
            args.push(exe.to_string_lossy().to_string());
        }
    }
    let cmd_line = debug_command(&p.program, kind, &bps, exe);
    append_debug_output(&format!("== 启动调试会话：{} ==\n{}", kind.label(), cmd_line));
    if bps.is_empty() {
        append_debug_output("提示：当前工程未设断点，点击行号槽或按 Ctrl+F9 设置后再开始调试。");
    }

    let mut c = Command::new(&p.program);
    c.args(&args)
        .current_dir(root)
        // 隔离宿主 Python 环境（如 PYTHONPATH 里的 sitecustomize），避免 LLDB 内嵌 Python 初始化报错。
        .env_remove("PYTHONPATH")
        .env_remove("PYTHONHOME")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // 设计器内嵌启动，不额外弹出控制台黑窗。
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = c.spawn().map_err(|e| format!("启动 {} 失败：{}", p.program, e))?;
    let stdin = child.stdin.take();
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    if let Some(out) = stdout {
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                append_debug_output(&line);
            }
        });
    }
    if let Some(err) = stderr {
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(err).lines().map_while(Result::ok) {
                append_debug_output(&line);
            }
        });
    }
    let mut g = SESSION.lock().unwrap_or_else(|e| e.into_inner());
    *g = Some(ActiveSession { stdin, child });
    Ok(format!("已在设计器内启动 {}，预置 {} 个断点", kind.label(), bps.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_encode_decode_roundtrip_on_windows_and_unix() {
        for s in ["E:/huiyu/helloworld/src/main.rs:3", "/tmp/a/b.rs:42"] {
            let bp = Breakpoint::decode(s).expect("应可解析");
            assert_eq!(bp.encode(), s);
        }
        assert!(Breakpoint::decode("E:/a.rs:0").is_none());
        assert!(Breakpoint::decode("no-line").is_none());
    }

    #[test]
    fn debugger_args_include_every_breakpoint_and_run() {
        let bps = vec![
            Breakpoint { file: "E:/huiyu/helloworld/src/main.rs".into(), line: 3 },
            Breakpoint { file: "E:/huiyu/helloworld/src/lib.rs".into(), line: 9 },
        ];
        let lldb = debugger_args(DebuggerKind::Lldb, &bps);
        assert!(lldb.windows(2).any(|w| w[0] == "-o" && w[1] == "breakpoint set --file main.rs --line 3"));
        assert_eq!(lldb.last().map(String::as_str), Some("run"));
        let gdb = debugger_args(DebuggerKind::Gdb, &bps);
        assert!(gdb.windows(2).any(|w| w[0] == "-ex" && w[1] == "break lib.rs :9"));
    }

    #[test]
    fn debug_command_contains_program_and_exe() {
        let bps = vec![Breakpoint { file: "C:/p/src/main.rs".into(), line: 5 }];
        let cmd = debug_command("rust-lldb", DebuggerKind::Lldb, &bps, Path::new("C:/p/target/debug/p.exe"));
        assert!(cmd.starts_with("rust-lldb "));
        assert!(cmd.contains("breakpoint set --file main.rs --line 5"));
        assert!(cmd.contains("-- C:/p/target/debug/p.exe") || cmd.contains("-- \"C:/p/target/debug/p.exe\""));
    }
}
