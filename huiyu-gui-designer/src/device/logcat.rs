//! logcat 流采集：后台线程持 `adb logcat` 子进程逐行入环形缓冲，UI 经帧 tick 拉快照。
//!
//! 线程模型与 example/usb.rs 的「后台线程 + 原子标记回投」同法：
//! - 采集线程只做「读行 → push 缓冲 → 计数」，绝不触碰视图；
//! - UI tick 调 [`snapshot`]，无新行直接返回 `None`（零重建节流）；
//! - 「暂停」是纯 UI 语义：采集继续入缓冲，恢复后一次追平最新；
//! - 进程意外退出（无线瞬断实证过）自动重连，最多 3 次后停流并在缓冲里留痕。

use std::collections::VecDeque;
use std::io::BufRead;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

/// 环形缓冲上限（行）：超出丢最旧。5000 行约 1MB 文本，成本可忽略。
const BUF_CAP: usize = 5000;
/// 单次快照最多向 UI 输出行数（再多 Label 排版会拖帧）。
const SNAPSHOT_CAP: usize = 150;
/// 进程意外退出后的自动重连上限。
const RECONNECT_MAX: u32 = 3;

/// 采集代际：start/stop 都递增，采集线程发现自己代际落后即退出（天然杀旧流）。
static GEN: AtomicU64 = AtomicU64::new(0);
/// 当前是否有采集流在跑（tick 文案用）。
static RUNNING: AtomicBool = AtomicBool::new(false);
/// UI 是否暂停跟随（采集不受影响）。
static PAUSED: AtomicBool = AtomicBool::new(false);
/// 缓冲累计写入总行数（单调递增，UI 据此判断有无新行）。
static TOTAL: AtomicU64 = AtomicU64::new(0);
/// 上一次快照交付时的 TOTAL 值。
static SENT: AtomicU64 = AtomicU64::new(0);
/// 当前采集目标序列号（重连与文案用）。
static SERIAL: Mutex<String> = Mutex::new(String::new());
/// 当前 tag 过滤（空 = 全量）。
static TAG: Mutex<String> = Mutex::new(String::new());
/// 环形缓冲。
static BUF: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// 启动（或换目标重启）logcat 采集流。立即返回，子进程在读线程里跑。
pub fn start(adb: PathBuf, serial: String, tag: String) {
    stop();
    let stream_gen = GEN.fetch_add(1, Ordering::SeqCst) + 1;
    if let Ok(mut g) = SERIAL.lock() {
        *g = serial.clone();
    }
    if let Ok(mut g) = TAG.lock() {
        *g = tag.clone();
    }
    clear_buf();
    RUNNING.store(true, Ordering::SeqCst);

    thread::spawn(move || {
        let mut attempts = 0u32;
        loop {
            if GEN.load(Ordering::SeqCst) != stream_gen {
                break; // 被新的 start/stop 取代
            }
            let alive = run_pass(&adb, &serial, &tag, stream_gen);
            if GEN.load(Ordering::SeqCst) != stream_gen {
                break;
            }
            if alive {
                // 正常：进程自己退出也算掉线（无线瞬断实证），走重连。
                attempts += 1;
            }
            if attempts > RECONNECT_MAX {
                push_line("—— logcat 进程连续多次退出，已停止采集（点「开始采集」重来）——");
                break;
            }
            push_line(&format!("—— logcat 进程退出，1s 后自动重连（第 {attempts} 次）——"));
            thread::sleep(Duration::from_secs(1));
        }
        RUNNING.store(false, Ordering::SeqCst);
    });
}

/// 跑一轮 `adb logcat` 子进程直到其退出；返回是否曾真正读过行（用于重连计数）。
/// `stream_gen` 为本次流的代际快照：被新 start/stop 取代时行检查点即刻收尾退出。
fn run_pass(adb: &PathBuf, serial: &str, tag: &str, stream_gen: u64) -> bool {
    let mut cmd = Command::new(adb);
    cmd.args(["-s", serial, "logcat", "-v", "time"]);
    if !tag.is_empty() {
        // tag 精确过滤：其余全部静音（*:S 放最后覆盖前面规则之外的默认）。
        cmd.args([format!("{tag}:V").as_str(), "*:S"]);
    }
    let read = match cmd.stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped()).spawn()
    {
        Ok(child) => match child.stdout {
            Some(stdout) => {
                let mut read_any = false;
                let lines = std::io::BufReader::new(stdout).lines();
                for line in lines.flatten() {
                    push_line(&line);
                    read_any = true;
                    if GEN.load(Ordering::SeqCst) != stream_gen {
                        return read_any; // 被取代：本轮立即收尾（child 随作用域回收）
                    }
                }
                read_any
            }
            None => false,
        },
        Err(e) => {
            push_line(&format!("—— 启动 adb logcat 失败：{e} ——"));
            false
        }
    };
    read
}

/// 停止采集（代际递增令读线程在下一次行边界/检查点退出）。
pub fn stop() {
    GEN.fetch_add(1, Ordering::SeqCst);
    RUNNING.store(false, Ordering::SeqCst);
}

/// 设置 UI 暂停状态（true = 冻结跟随，采集继续）。
pub fn set_paused(paused: bool) {
    PAUSED.store(paused, Ordering::SeqCst);
    if !paused {
        // 恢复即追平：下次 snapshot 强制产新（SENT 落后 TOTAL 自然触发）。
    }
}

pub fn is_paused() -> bool {
    PAUSED.load(Ordering::SeqCst)
}

pub fn is_running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

/// 当前采集目标序列号（文案用）。
pub fn current_serial() -> String {
    SERIAL.lock().map(|g| g.clone()).unwrap_or_default()
}

/// 清空缓冲与计数（UI「清空」按钮）。
pub fn clear_buf() {
    if let Ok(mut g) = BUF.lock() {
        g.clear();
    }
    TOTAL.store(0, Ordering::SeqCst);
    SENT.store(0, Ordering::SeqCst);
}

fn push_line(line: &str) {
    if let Ok(mut g) = BUF.lock() {
        if g.len() >= BUF_CAP {
            g.pop_front();
        }
        g.push_back(line.to_string());
    }
    TOTAL.fetch_add(1, Ordering::SeqCst);
}

/// 解析 `logcat -v time` 行首级别字符（V/D/I/W/E/F/S）；格式不符返回 None。
/// 形如 `10-25 21:03:44.123 I/HuiyuGui( 1234): msg`：`MM-DD` 短横@2、日期空格@5、
/// 秒冒号@11、毫秒点@14，级别字符固定在索引 19、后随 `/` @20。
pub fn level_of(line: &str) -> Option<char> {
    let b = line.as_bytes();
    if b.len() > 21 && b[2] == b'-' && b[5] == b' ' && b[11] == b':' && b[20] == b'/' {
        let c = b[19] as char;
        if matches!(c, 'V' | 'D' | 'I' | 'W' | 'E' | 'F' | 'S') {
            return Some(c);
        }
    }
    None
}

/// UI 快照：有新行（且未暂停）时返回 `Some(拼接文本)`，否则 `None`（零重建节流）。
/// `level`/`keyword` 过滤作用于输出段（缓冲永远存原文，改过滤即时生效）。
pub fn snapshot(level: Option<char>, keyword: &str) -> Option<String> {
    if PAUSED.load(Ordering::SeqCst) {
        return None;
    }
    let total = TOTAL.load(Ordering::SeqCst);
    if total == SENT.load(Ordering::SeqCst) {
        return None;
    }
    let text = render_tail(level, keyword);
    SENT.store(total, Ordering::SeqCst);
    Some(text)
}

/// 强制渲染当前尾部（暂停中改过滤 / 手动刷新时也走它，不推进 SENT 语义之外的节流）。
pub fn render_tail(level: Option<char>, keyword: &str) -> String {
    let Ok(guard) = BUF.lock() else {
        return String::new();
    };
    let kw = keyword.trim();
    let start = guard.len().saturating_sub(SNAPSHOT_CAP);
    let mut out = String::new();
    let mut shown = 0usize;
    let dropped = start;
    for line in guard.iter().skip(start) {
        if let Some(want) = level {
            if let Some(got) = level_of(line) {
                if got != want {
                    continue;
                }
            }
        }
        if !kw.is_empty() && !line.contains(kw) {
            continue;
        }
        out.push_str(line);
        out.push('\n');
        shown += 1;
    }
    let filtered_out = guard.len() - start - shown;
    let mut header = String::new();
    if dropped > 0 {
        header.push_str(&format!("（更早 {dropped} 行已滚出本屏）\n"));
    }
    if filtered_out > 0 {
        header.push_str(&format!("（本屏另有 {filtered_out} 行被过滤）\n"));
    }
    header.push_str(&out);
    if header.is_empty() {
        "（暂无日志）".to_string()
    } else {
        header.trim_end().to_string()
    }
}

/// 把当前缓冲全文落盘（「保存」按钮；返回写入行数）。
pub fn dump_to_file(path: &str) -> Result<usize, String> {
    let Ok(guard) = BUF.lock() else {
        return Err("缓冲被占用".to_string());
    };
    let text = guard.iter().cloned().collect::<Vec<_>>().join("\n");
    std::fs::write(path, text).map_err(|e| format!("写文件失败：{e}"))?;
    Ok(guard.len())
}

/// 当前 tag 过滤（供 UI 回填）。
pub fn current_tag() -> String {
    TAG.lock().map(|g| g.clone()).unwrap_or_default()
}

/// 缓冲现有行数（状态文案用）。
#[allow(dead_code)]
pub fn buf_len() -> usize {
    BUF.try_lock().map(|g| g.len()).unwrap_or(0)
}

/// 采集目标在线探测辅助：序列号是否为空（UI 校验用）。
pub fn has_serial() -> bool {
    !current_serial().is_empty() && !SERIAL.lock().map_or(true, |g| g.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_of_parses_v_time_lines() {
        assert_eq!(level_of("10-25 21:03:44.123 I/HuiyuGui(  1234): msg"), Some('I'));
        assert_eq!(level_of("10-25 21:03:44.123 W/ActivityManager( 5678): x"), Some('W'));
        // 分隔线/短行/格式外文本一律 None（不参与级别过滤，常显）。
        assert_eq!(level_of("—— logcat 进程退出 ——"), None);
        assert_eq!(level_of("short"), None);
    }

    #[test]
    fn push_render_and_filter() {
        // 同一测试内串行操作全局缓冲（其余测试不碰 BUF，无并行交叉）。
        clear_buf();
        push_line("10-25 21:00:00.001 I/HuiyuGui( 1): keep me");
        push_line("10-25 21:00:00.002 E/AndroidRuntime( 2): crash line");
        push_line("10-25 21:00:00.003 D/Other( 3): debug noise");
        let all = render_tail(None, "");
        assert!(all.contains("keep me") && all.contains("crash line") && all.contains("debug noise"));
        let warn_err = render_tail(Some('E'), "");
        assert!(warn_err.contains("crash line") && !warn_err.contains("keep me"));
        // 分隔线无级别字符：不受级别过滤影响（常显）。
        push_line("—— 分隔 ——");
        assert!(render_tail(Some('E'), "").contains("—— 分隔 ——"));
        let kw = render_tail(None, "keep");
        assert!(kw.contains("keep me") && !kw.contains("crash line"));
        // snapshot 节流：无新行时 None。
        SENT.store(0, Ordering::SeqCst);
        assert!(snapshot(None, "keep").is_some());
        assert!(snapshot(None, "keep").is_none());
        PAUSED.store(true, Ordering::SeqCst);
        push_line("10-25 21:00:09.000 I/X( 9): while paused");
        assert!(snapshot(None, "").is_none()); // 暂停中不产新
        PAUSED.store(false, Ordering::SeqCst);
        assert!(snapshot(None, "").is_some()); // 恢复追平
        clear_buf();
    }
}
