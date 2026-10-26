//! 后台任务 → 帧 tick 回投原语（跨平台并发投递基座）。
//!
//! 收敛「起后台线程跑阻塞活儿 + 把结果回投给 UI」这一在应用层反复手写的样板
//! （designer 的 `run_in_bg`/`PENDING_MSG`、example/usb.rs 的 `IO_RESULT`/`IO_DONE`+
//! `thread::spawn`+帧 tick 取回，皆同一模式）。框架只保证「线程产出 → 结果入队 → UI 逐帧
//! 取回」的最小契约，**不代管重绘**：取回仍由调用方在既有帧 tick（`on_frame_tick`/
//! `FrameAnimation`）里排空，与框架「tick 驱动」模型一致。
//!
//! 语义：
//! - [`spawn`] 起线程执行闭包，闭包返回的文本按**完成先后**入 FIFO 队列；闭包 panic 不致命，
//!   以占位文案入队（保证交付不丢失）；
//! - [`take_result`] 弹出一条最早待交付结果（帧 tick 每帧取一条，写回视图字段）；
//! - [`take_all_results`] 一次性排空全部待交付结果（多行拼接，供需要「一次追平」的场景）。
//!
//! 队列是**进程级**的：同一可执行体内所有 [`spawn`] 共享一条队列（designer 与 example 分属
//! 不同 bin，互不干扰）。适用于「一次性操作结果回投」；高频持续流（如 logcat、设备轮询、
//! USB 热插拔计数）属域内协议，保留在应用侧自管，不走本原语。

use std::collections::VecDeque;
use std::sync::Mutex;

/// 结果队列（[`spawn`] 闭包产出的文本，按完成先后 FIFO）。
static RESULTS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// 把产出文本投入结果队列（供非 wasm `spawn` 实现与单测复用）。
#[cfg(not(target_arch = "wasm32"))]
fn push_result(text: String) {
    if let Ok(mut q) = RESULTS.lock() {
        q.push_back(text);
    }
}

/// 起后台线程执行 `f`，完成后把其返回文本投入结果队列。
///
/// `f` 需 `Send + 'static`（跨线程所有权转移）；返回 `String` 作为交付负载（状态栏/文本区文案）。
/// 闭包内 panic 被捕获并以占位文案入队，绝不因单个后台任务崩溃而静默丢结果。
///
/// wasm 无原生线程：本原语在 wasm 下为 no-op（应用侧沿用 `cfg(not(target_arch = "wasm32"))`
/// 分支调用，桌面/Android/iOS 正常起线程）。
#[cfg(not(target_arch = "wasm32"))]
pub fn spawn<F>(f: F)
where
    F: FnOnce() -> String + Send + 'static,
{
    std::thread::spawn(move || {
        let text = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
            .unwrap_or_else(|_| "后台任务 panic（详见控制台日志）".to_string());
        push_result(text);
    });
}

/// wasm 占位实现：无线程可用，直接丢弃（调用点应在非 wasm 分支，见桌面版文档）。
#[cfg(target_arch = "wasm32")]
pub fn spawn<F>(_f: F)
where
    F: FnOnce() -> String + Send + 'static,
{
}

/// 弹出一条最早待交付结果（队空返回 `None`）。在帧 tick 里逐帧取回写视图字段。
pub fn take_result() -> Option<String> {
    RESULTS.lock().ok().and_then(|mut q| q.pop_front())
}

/// 一次性排空全部待交付结果，以换行拼接返回；队空返回 `None`（供「一次追平」语义）。
pub fn take_all_results() -> Option<String> {
    let mut q = RESULTS.lock().ok()?;
    if q.is_empty() {
        return None;
    }
    Some(q.drain(..).collect::<Vec<_>>().join("\n"))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// 轮询等待队列出现指定文本（后台线程完成有不确定的延迟）。
    fn wait_for(expect: impl Fn(&str) -> bool) -> Option<String> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(2) {
            if let Some(r) = take_result() {
                if expect(&r) {
                    return Some(r);
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }

    /// 队列是进程级共享的：所有断言集中在**单个测试**里串行执行，避免 libtest 并行线程
    /// 交叉消费彼此的结果（这本身也印证了「一次性投递、逐帧取回」的 FIFO 语义）。
    #[test]
    fn spawn_delivers_results_fifo_and_panic_safe() {
        // 1. 正常文本按序入队、可取回。
        spawn(|| "alpha".to_string());
        assert_eq!(wait_for(|t| t == "alpha").as_deref(), Some("alpha"));

        spawn(|| "beta".to_string());
        assert_eq!(wait_for(|t| t == "beta").as_deref(), Some("beta"));

        // 2. 闭包 panic 不致命：以占位文案入队，交付不丢失。
        spawn(|| panic!("boom"));
        let r = wait_for(|t| t.contains("panic"));
        assert!(r.is_some(), "panic 应以占位文案入队");

        // 3. take_all_results 排空多条并换行拼接。
        spawn(|| "one".to_string());
        spawn(|| "two".to_string());
        // 等两条都落队后再排空（先轮询队列长度，避免半空排空丢结果）。
        let start = Instant::now();
        loop {
            let ready = RESULTS.lock().map(|q| q.len() >= 2).unwrap_or(false);
            if ready || start.elapsed() > Duration::from_secs(2) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let joined = take_all_results().unwrap_or_default();
        assert!(joined.contains("one") && joined.contains("two"), "排空应含两条: {joined}");
    }
}

