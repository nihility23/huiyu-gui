//! 性能诊断插桩（`HYGUI_PERF` 环境变量门控）。
//!
//! 存在理由：卡顿/响应慢类问题需要先量化再优化，而常驻 `tracing::debug` 级日志
//! 依赖订阅器级别（设计器默认 INFO 级看不到），逐段手写 `Instant::now()` 又散落在
//! 热路径上、关不掉。本模块给出**单一开关 + 统一单行格式**的插桩约定：
//!
//! - 开关：环境变量 `HYGUI_PERF` 设为非 `0` 非空的值即启用（进程内 `OnceLock` 缓存，
//!   判定成本一次分支）；Web(wasm32) 目标无 env 能力，恒为关闭。
//! - 用法：热路径必须写成 `if perf::enabled() { let t0 = Instant::now(); … ; perf::mark(…) }`
//!   把计时与 `format!` 附加指标全部圈在门内——关闭时只余一次分支，符合「默认零开销」。
//! - 格式：`perf|<节点>|<耗时us>|<附加指标>`，单行可被脚本 grep 聚合 p50/p95。
//!
//! 约定节点命名（第一段动作、第二段细分场景，小写点分）：
//! `render.full` / `render.incr`（脏渲染两分支）、`window.draw`（全量重建帧）、
//! `callback`（DSL 事件回调链）、`designer.scan_dir`（项目树磁盘扫描）、
//! `designer.navigate`（原地导航整视图重建）等。

use std::sync::OnceLock;

/// 门控判定（进程级缓存）：`HYGUI_PERF` 存在且不为 `"0"`/空串时启用。
#[cfg(not(target_arch = "wasm32"))]
fn env_enabled() -> bool {
    std::env::var("HYGUI_PERF")
        .map(|v| !v.is_empty() && v != "0")
        .unwrap_or(false)
}

/// wasm 无环境变量能力：恒关闭（调用方按约定把计时也圈进门内，不会触碰 std::time）。
#[cfg(target_arch = "wasm32")]
fn env_enabled() -> bool {
    false
}

/// 插桩是否启用。热路径用法见模块头「用法」约定。
#[inline]
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(env_enabled)
}

/// 输出一条门控性能记录：`perf|<节点>|<耗时us>|<附加指标>`（extra 可为空串）。
///
/// 仅在 [`enabled`] 为真时打印（INFO 级，与设计器 tracing_subscriber 默认级别直接可见）；
/// 为防误用，门关时调用无害（不 panic、不格式化）。
pub fn mark(node: &str, elapsed_us: u128, extra: &str) {
    if enabled() {
        tracing::info!("perf|{}|{}|{}", node, elapsed_us, extra);
    }
}
