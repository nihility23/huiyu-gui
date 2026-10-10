//! Android 日志桥：把 `tracing` 事件写入 logcat。
//!
//! 桌面经 `tracing_subscriber::fmt` 输出到控制台；Android 没有控制台，且此前从未安装订阅者，
//! 所有 `tracing` 调用被直接丢弃——`[PERF]` 帧耗时、`[SV_SCROLL]` 滚动几何这类诊断日志只能靠
//! 猜，真机卡顿无从定位。本模块在 `run()` 入口安装一个写入 NDK `__android_log_write` 的
//! fmt 订阅者，`adb logcat -s HuiyuGui` 即可看到全部诊断输出。
//!
//! 依赖：`tracing-subscriber`（仅 android 目标引入，见 Cargo.toml）+ liblog（rustc 的 android
//! target 默认在后置链接参数里带 `-llog`，无需 build.rs 或额外链接配置）。

use std::ffi::CString;
use std::io::{self, Write};
use std::os::raw::c_char;
use std::sync::Once;

/// logcat 优先级（NDK `android/log.h` 中 `ANDROID_LOG_*` 的枚举值）。
const PRIO_DEBUG: i32 = 3;
const PRIO_INFO: i32 = 4;
const PRIO_WARN: i32 = 5;
const PRIO_ERROR: i32 = 6;

/// logcat tag，便于 `adb logcat -s HuiyuGui` 过滤。
const TAG: &str = "HuiyuGui";

unsafe extern "C" {
    fn __android_log_write(prio: i32, tag: *const c_char, buf: *const c_char) -> i32;
}

/// 输出一行到 logcat。
///
/// fmt 订阅者每次 `write` 都给出以 `\n` 结尾的完整事件行，故按行切分即可，无需跨调用缓冲。
fn emit(line: &str) {
    let line = line.trim_end_matches(['\r', '\n']);
    if line.is_empty() {
        return;
    }
    // 优先级按 fmt 写出的级别关键字判定（级别列定宽 5 字符：ERROR/WARN/INFO/DEBUG）。
    let prio = if line.contains("ERROR") {
        PRIO_ERROR
    } else if line.contains("WARN") {
        PRIO_WARN
    } else if line.contains("INFO") {
        PRIO_INFO
    } else {
        PRIO_DEBUG
    };
    // CString 无法容纳内部 \0，含 NUL 的行直接丢弃（正常日志不会出现）
    let Ok(c_line) = CString::new(line) else { return };
    let Ok(c_tag) = CString::new(TAG) else { return };
    unsafe {
        __android_log_write(prio, c_tag.as_ptr(), c_line.as_ptr());
    }
}

/// logcat 写入端（实现 `io::Write`，供 fmt 订阅者当 writer 用）。
struct LogcatWriter;

impl Write for LogcatWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        for line in String::from_utf8_lossy(buf).lines() {
            emit(line);
        }
        Ok(buf.len())
    }

    /// logcat 无缓冲（每行已同步写出），flush 恒成功。
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// fmt 每处理一个事件都会向订阅者要一个新的 writer；logcat 无状态，直接复用同一单元结构。
#[derive(Clone, Copy)]
struct LogcatMakeWriter;

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogcatMakeWriter {
    type Writer = LogcatWriter;

    fn make_writer(&'a self) -> LogcatWriter {
        LogcatWriter
    }
}

/// 安装 logcat 日志订阅者（幂等，重复调用只生效一次）。
///
/// 级别放到 DEBUG：项目约定诊断日志（`[PERF]`/`[SV_SCROLL]`）用 `debug!`。关闭 ANSI 颜色码
/// ——logcat 不解析转义序列，否则每行开头多出乱码。已有全局订阅者时 `try_init` 失败，静默忽略。
pub fn init() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_ansi(false)
            .with_writer(LogcatMakeWriter)
            .try_init();
        emit(&format!("[LOG] huiyu-gui android logcat bridge ready (tag={TAG})"));
    });
}
