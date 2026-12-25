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
//! `render.full` / `render.incr`（脏渲染两分支）、`render.skip`（本帧让路，extra 带原因）、
//! `render.ovl_removed` / `render.ovl_add` / `render.ovl_only` / `render.ovl_base`
//!（脏渲染的四条 overlay 腿，M101·C8 同批补齐；extra 均带 `ovl=` 浮层条目数，
//! 后两支另带 `base_redraw=` 区分「只重画浮层」与「浮层 + 基础层」），
//! `window.draw`（全量重建帧）、`callback`（DSL 事件回调链，extra 按  分四栏
//! `cb=/attr=/layout=/sync=`，并带 `replay_calls=/replay_skipped=` 两个下发计数）、
//! `callback.slow`（慢回调护栏，
//! `warn` 级、不受本门控，判据见 [`callback_slow`]）、`pump.lag`（UI 泵单轮：本轮处理耗时 + 上一轮
//! 结束后的空等时长，见 [`pump_round`]）、`pump.stall`（单轮处理耗时超阈，即泵被拖住的那一轮）、
//! `callback.stall`（某视图的回调任务停在同一个阶段超阈 ⇒ **回调停摆自检**，快照带
//! `phase=/held=/queued=/rounds=` 四维，见 [`crate::app::callback_pump`]）、
//! `callback.lockwait`（拿 `view_ref` 锁实际等了超阈那么久，事后可见的「在等」读数）、
//! `callback.reentrant`（回调里 await 了框架自己的服务，已降级为转投消息）、
//! `task.chunk.slow`（`task::chunked` 的单片太粗，让出间隔已吃掉一帧）、
//! `callback.blocking`（同一 handler 在违规窗口内**反复**阻塞渲染，分级见 [`callback_slow`]）、
//! `callback.throttled`（高频慢回调被门禁限流丢弃，判据见 [`check_admission`]）、
//! `callback.unhandled`（路由命中了 handler 名、视图侧却没有对应分支，门控级）、
//! `task.inflight`（后台任务已受理并发起，见 [`crate::app::background_task`]）、
//! `task.result_ready`（从 `start()` 到结果进侧表的墙钟，**含后台工作量**）、
//! `task.done_latency`（结果入表 → 泵派发，即**回投唤醒延迟**，判据 ≤ 1 帧）、
//! `task.take_wait`（结果入表 → done 段真正 `take` 到，含同视图 FIFO 排队）、
//! `task.stale`（被 `TaskPolicy::Latest` 取代的旧任务，warn 级、默认可见）、
//! `task.panic` / `task.take_mismatch`（后台段 panic 折成的错误 / done 端取的类型与发起端不符，
//! 两者 warn 级——失败绝不只回一个 `None`），
//! `designer.scan_dir`（项目树磁盘扫描）、`designer.navigate`（原地导航整视图重建）等。
//!
//! ## 为什么 `callback` 必须同时报墙钟与 CPU 时间
//!
//! 「回调慢」有两种完全不同的病因，治法相反，只看墙钟无法区分：
//!
//! - **在等**（墙钟高、CPU 低）：等 `view_ref` 锁、等 IO、等某个永不完成的 future。
//!   治法是让渲染绕开它（try_lock 跳帧）或把等待点改成转投消息，画面本不该跟着停；
//! - **在烧**（墙钟高、CPU 同高）：纯计算同步忙等，不可抢占。
//!   治法只能是移出 UI 线程（native）或分片让出（web），除此之外画面必然掉帧。
//!
//! 故 extra 里追加 `cpu=<us>,cpu%=<占比>,scope=<thread|proc|none>`。
//! `scope=proc` 表示该平台（Apple 系）只能取**进程级** CPU 时间，多线程背景下只是近似值；
//! `scope=none` 表示该 target 拿不到 CPU 时间（wasm32），此时只能按墙钟判断并注明不可测。
//!
//! ## 慢回调从「读数」补成「处置」（-A）
//!
//! 只报一次 `callback.slow` 是不够的：它说了「慢」，没说「反复慢」，也没给出出路。故
//! [`callback_slow`] 在既有判据之上分三档，判据一律沿用**让出次数**而非 `cpu%`——mac 的
//! `scope=proc` 会把并行光栅线程的 CPU 算进分子，占比在该平台不可作主判据（上一节的口径）：
//!
//! - **L1** 单次命中：`warn` 一条 `callback.slow`，extra 追加 `advice=`（按高频/低频档给出
//!   可执行的出路）与 `count=/window=`（该 handler 在本窗口内的累计违规）。
//! - **L2** 窗口内累计 [`CB_BLOCKING_MIN`] 次：升级一条 `callback.blocking`，把「偶发一次」
//!   与「反复违规」在日志里分开（两者治法不同：前者多半是某条数据变大了，后者是形态错了）。
//! - **L3** 窗口内累计 [`CB_THROTTLE_MIN`] 次**且**该事件属高频档：按 [`callback_gate`]
//!   （`HYGUI_CALLBACK_GATE`）执行处置。丢弃动作落在回调**入口**的 [`check_admission`]——
//!   跑完再判断，成本已经付掉了。
//!
//! ## 把 L1 变成 CI 硬门槛
//!
//! `HYGUI_CALLBACK_GATE=fail` 是**第一个单次即判死**的档：任意一条 [`callback_slow`]
//! 命中（含豁免以外的全部路径）即落 `callback.gate.violation` 并以 [`GATE_FAIL_EXIT_CODE`]
//! 退出进程，使 CI「日志里少看一眼」不再可能漏过。它必须用 `std::process::exit` 而不是
//! `panic!`：回调体的 panic 会被 `InflightGuard::drop` 兜底回收、task 也只会变成
//! `JoinError`，泵照常继续跑——panic 在真端**杀不了进程**。
//!
//! 三道豁免（都必留痕，禁止静音）：
//! 1. 启动预热窗 `HYGUI_CB_GATE_WARMUP_MS`（默认 [`GATE_WARMUP_MS`]，`0` = 关闭）；
//! 2. 名单 `HYGUI_CB_GATE_EXEMPT="cb_first_frame,view:3"`（大小写不敏感，支持 `view:N`）；
//! 3. 一次性 [`exempt_once`]（只跳过一次，用于「运行期才知道的那一次」）。
//! 命中豁免时落 `perf|callback.slow.exempt`，CI 汇总能数出「豁免了几条、谁」。
//!
//! 本档只用于验证设施（与 `cb-hang` feature 同类），**绝不得进发布产物**。
//!
//! 一条不可协商的边界：**低频离散事件（点击/确认/改动/关闭）永不进 L3**。用户点一下就该有
//! 反馈，丢弃它属于「静默丢交互」，比卡一下更糟；限流只针对每帧都来一条的高频事件。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// 门控判定收敛到 [`huiyu_gui_common::knob::perf_enabled`]（框架唯一 `HYGUI_PERF` 总门，
/// 含进程内 `force_perf` 旁路；统一布尔口径：`0`/`false`/`off`/`no`/空 ⇒ 关，wasm 恒关）。
#[inline]
pub fn enabled() -> bool {
    huiyu_gui_common::knob::perf_enabled()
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

/// 输出一条**不受 `HYGUI_PERF` 门控**的 warn 级护栏记录（格式与 [`mark`] 完全一致）。
///
/// 分工：[`mark`] 是「开了仪表才有的流水账」，本函数是「默认日志里就该看见的违规」。
/// 存在理由：性能问题最坏的形态是**静默**——用户只觉得卡，日志里什么都没有。故违反
/// 「回调不阻塞渲染」契约的事件（慢回调、泵被拖住）必须默认可见。
/// 热路径成本 = 一次阈值比较 + 仅在真的慢时一次 `format!`；格式统一也保证既有 grep
/// 脚本能同时聚合 `info` 与 `warn` 两类输出。
pub fn warn_mark(node: &str, elapsed_us: u128, extra: &str) {
    tracing::warn!("perf|{}|{}|{}", node, elapsed_us, extra);
}

// ==================== 输入→渲染延迟记录器（M104·S7） ====================

/// 输入事件从「入队」到「渲染返回」的端到端延迟记录器（微秒）。
///
/// 测的是 S7 的核心量：`CursorMoved` 进入事件泵的时刻 → 对应 `render_dirty_window`
/// 返回之间的墙钟差。用固定长度环形缓冲只留最近若干样本（视频墙持续压力下不会无界增长），
/// 读取时给 P50/P95/P99/max 与样本数——延迟上界看 P99，不用估算充实测。
///
/// 门控：未开 [`enabled`] 时 [`LatencyRecorder::record`] 直接返回，零开销；
/// 读取口不受门控（夹具页打开后随时能读）。线程安全：内部短锁，写入在事件泵/渲染线程。
const LATENCY_SAMPLES: usize = 512;

#[derive(Default)]
struct LatencyBuffer {
    samples: Vec<u128>,
    next: usize,
}

impl LatencyBuffer {
    fn push(&mut self, us: u128) {
        if self.samples.len() < LATENCY_SAMPLES {
            self.samples.push(us);
        } else {
            self.samples[self.next] = us;
            self.next = (self.next + 1) % LATENCY_SAMPLES;
        }
    }

    /// 关键分位数（样本按值排序后取）。样本为空时全 0。
    fn summary(&self) -> (usize, u128, u128, u128, u128) {
        if self.samples.is_empty() {
            return (0, 0, 0, 0, 0);
        }
        let mut sorted = self.samples.clone();
        sorted.sort_unstable();
        let pick = |pct: usize| -> u128 {
            let idx = (sorted.len() * pct / 100).min(sorted.len() - 1);
            sorted[idx]
        };
        (
            sorted.len(),
            pick(50),
            pick(95),
            pick(99),
            sorted[sorted.len() - 1],
        )
    }
}

static LATENCY_INPUT: OnceLock<std::sync::Mutex<LatencyBuffer>> = OnceLock::new();
static LATENCY_RENDER: OnceLock<std::sync::Mutex<LatencyBuffer>> = OnceLock::new();

fn latency_buf(which: &str) -> &'static std::sync::Mutex<LatencyBuffer> {
    if which == "render" {
        LATENCY_RENDER.get_or_init(Default::default)
    } else {
        LATENCY_INPUT.get_or_init(Default::default)
    }
}

/// 标记「一次输入事件已入队」的时刻（S7：`CursorMoved` 进入泵时调用）。
/// 存的是单调时钟，供 `render_dirty_window` 取出算排队延迟；未开门控时零开销。
static INPUT_ENQUEUED_AT: std::sync::Mutex<Option<crate::common::time_compat::Instant>> =
    std::sync::Mutex::new(None);

#[inline]
pub fn mark_input_enqueued() {
    if !enabled() { return; }
    *INPUT_ENQUEUED_AT.lock().unwrap_or_else(|e| e.into_inner()) =
        Some(crate::common::time_compat::Instant::now());
}

/// 取出并清除「最近一次输入入队时刻」，返回入队至今的微秒（无标记时返回 None）。
#[inline]
pub fn take_input_queue_us() -> Option<u128> {
    let t = INPUT_ENQUEUED_AT.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    Some(t.elapsed().as_micros())
}

/// 记录一次「输入排队延迟」（`CursorMoved` 入队 → 泵开始处理，微秒）。
#[inline]
pub fn record_input_queue_latency(us: u128) {
    if !enabled() { return; }
    latency_buf("input").lock().unwrap_or_else(|e| e.into_inner()).push(us);
}

/// 记录一次「渲染处理延迟」（泵处理 → `render_dirty_window` 返回，微秒）。
#[inline]
pub fn record_render_latency(us: u128) {
    if !enabled() { return; }
    latency_buf("render").lock().unwrap_or_else(|e| e.into_inner()).push(us);
}

/// 读取延迟分位数 `(样本数, P50us, P95us, P99us, maxus)`。
/// `which` = `"input"`（排队）/ `"render"`（渲染）；不受 `HYGUI_PERF` 门控。
/// S7 夹具/应用侧据此报告延迟上界，标清后端、scale、样本数；估算不充作实测。
pub fn latency_summary(which: &str) -> (usize, u128, u128, u128, u128) {
    latency_buf(which).lock().unwrap_or_else(|e| e.into_inner()).summary()
}

/// 清空延迟样本（夹具每轮压力测试开始前调用，避免跨轮污染）。
pub fn reset_latency() {
    for which in ["input", "render"] {
        let mut b = latency_buf(which).lock().unwrap_or_else(|e| e.into_inner());
        b.samples.clear();
        b.next = 0;
    }
}

// ==================== 慢回调阈值 ====================

/// 慢回调墙钟阈值默认值（微秒）：60fps 下一帧 ≈ 16.6ms，单个回调超过它，
/// 就说明这一段时间里**至少有一帧没被正常处理**（改造前是「整条泵都停」，改造后是
/// 「该视图让路 + 同视图后续回调排队」——都需要被暴露，只是危害面不同）。
pub const SLOW_CALLBACK_US: u128 = 16_000;

/// 慢回调阈值（us），可用 `HYGUI_PERF_SLOW_CB` 覆盖（默认 [`SLOW_CALLBACK_US`]）。
///
/// 与 [`enabled`] 无关（护栏默认可见），但 `cpu_ratio_extra` 这类流水账仍受门控。
/// wasm 无 env 能力：恒返回默认值。
pub fn slow_callback_us() -> u128 {
    static US: OnceLock<u128> = OnceLock::new();
    *US.get_or_init(|| {
        huiyu_gui_common::knob::env_parsed::<u128>("HYGUI_PERF_SLOW_CB")
            .filter(|v| *v > 0)
            .unwrap_or(SLOW_CALLBACK_US)
    })
}

// ==================== 回调停摆阈值 ====================

/// 回调停摆阈值的默认值（毫秒）：某视图的回调任务在**同一个阶段**停留超过它，且期间还在
/// 往队列里提交事件，就是「点了没反应」那种死法（ 现场）。
///
/// 为什么不取 1s：合法回调确实可以跑得久（首次拉大表、等一个后台任务），但那些在
/// `callback.slow` / `task.*` 里已有各自读数；本阈值只负责「**完全不动**」这一族，
/// 3s 足够区分「慢」与「停」，又不至于把一次正常的重查询报成停摆。
pub const STALL_CALLBACK_MS: u128 = 3_000;

/// 回调停摆阈值（ms），可用 `HYGUI_PERF_STALL_CB` 覆盖（默认 [`STALL_CALLBACK_MS`]）。
///
/// 与 [`enabled`] 无关（护栏默认可见，与 [`slow_callback_us`] 同一类）；
/// 它同时是 [`crate::app::callback_pump`] 的停摆自检判据与等锁耗时告警的门槛，
/// 两个读数用同一个旋钮才能对得上账（否则「锁等了 2s」与「停摆 3s」会互相矛盾）。
/// wasm 无 env 能力：恒返回默认值。
pub fn stall_callback_ms() -> u128 {
    static MS: OnceLock<u128> = OnceLock::new();
    *MS.get_or_init(|| {
        huiyu_gui_common::knob::env_parsed::<u128>("HYGUI_PERF_STALL_CB")
            .filter(|v| *v > 0)
            .unwrap_or(STALL_CALLBACK_MS)
    })
}

/// [`stall_callback_ms`] 的微秒形式（喂 [`warn_mark`] 的耗时栏，保持全文件 `us` 口径）。
pub fn stall_callback_us() -> u128 {
    stall_callback_ms().saturating_mul(1_000)
}

// ==================== 回调入口抓栈开关 ====================

/// `HYGUI_CB_TRACE=1`：回调任务**每轮进入**时抓一次 `Backtrace`，停摆 dump 里附上
/// 「卡住那一轮的入口栈」。
///
/// 为什么需要：P0 的探针只能指名 `handler`，用户 `while` 死循环卡在哪条调用链上仍看不出。
/// 为什么**不是**「卡住时的当前栈」：外部线程抓一个静止线程的栈要平台 API（挂起/遍历），
/// 跨平台且危险；入口栈是「本线程在进入这一轮时自抓」，代价可控。故它定位到
/// `handler → invoke_callback → …` 这一层，而非卡住的最内帧。
/// 成本：每轮一次 `force_capture`（毫秒级），故默认关闭、仅取证期打开。
/// 与 [`enabled`] 无关（这是取证开关，不是 `HYGUI_PERF` 流水账门）；wasm 无 env 能力 ⇒ 恒 false。
pub fn cb_trace() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        // 细粒度 `HYGUI_CB_TRACE` 显式设置优先；未设置时由复合预设 `HYGUI_DIAG` 的 trace 组兜底。
        huiyu_gui_common::knob::env_flag("HYGUI_CB_TRACE")
            .unwrap_or_else(|| huiyu_gui_common::knob::diag_group("trace"))
    })
}

// ==================== 回灌节流回退开关 ====================

/// `HYGUI_SYNC_STRICT=1`：低频事件的收尾**一律全量回灌**，忽略视图侧脏字段集。
///
/// 存在理由与 `HYGUI_CALLBACK_GATE` 同一类：B4 把「低频 + 脏集」接进了用户可见的数据链，
/// 一旦某个页面的回灌行为出现难以定位的偏差，维护者需要一个**一行环境变量**就能回到改造前
/// 剖面的开关（也是判据 6 的对照面：喂参数直测「strict ⇒ 全量」）。
/// 与 [`enabled`] 无关（本开关是**行为**开关，不是仪表开关），wasm 无 env 能力 ⇒ 恒 false。
pub fn sync_strict() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        huiyu_gui_common::knob::env_flag("HYGUI_SYNC_STRICT").unwrap_or(false)
    })
}

/// `HYGUI_REPLAY_STRICT=1`：回调收尾的 ①② 两段**一律退回改造前的全量语义**
/// （① 全量绑定重放、② 布局前置门恒开），忽略 B1 的字段快照与倒排索引。
///
/// 为什么与 [`sync_strict`] 分成两个旋钮而不是合并：两者管的段不同（本管 ①②、那管 ③），
/// 合并后 V1 就无法单独回答「降幅究竟来自标量最小重放还是来自脏集回灌」——而这两笔成本
/// 的回退代价完全不对称（① 是全表求值 + 下发，③ 是整表 clone + 重建缓存）。
/// 判据落在 [`WidgetFactory::apply_callback_replay`] 的 `strict` 入参上，环境变量只在此读一次
/// （与 `plan_view_sync` 同范式：判据可喂参数直测，无须进程级 env 竞争）。
///
/// 主要用途是 **V1 的 before/after 对照**：同一个 exe、同一次会话里交叉跑两档，消除「两个
/// 构建、两个进程、机器热度不同」带来的绝对值噪声；同时也是 B2/B3 的运行期回退路径
/// （Roadmap A0 留因 ①「不达标即回退」不必改码）。
pub fn replay_strict() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        huiyu_gui_common::knob::env_flag("HYGUI_REPLAY_STRICT").unwrap_or(false)
    })
}

/// Repeater 行集变化的展开收尾是否**一律整树重建**（强制跳过 M106·D 的增量分流闸门）。
///
/// 原 `HYGUI_REPEATER_STRICT` 环境变量通道**已于 2026-12-20 删除、恒为 false**（固化）：
/// M106 判据 3 真机复采两档逐帧像素全等，但增量做成率 0/7（宿主内层行集被判据⑧显式拒），
/// 即 strict 档保护的「回退到全量」针对的是一个从未生效的优化——两档行为恒等，环境变量
/// 失去意义。保留函数签名（恒 `false`）是为让两处闸门调用点零改动，并与 [`repeater_local`]
/// 的固化范式一致；同进程 A/B 若要对照，改走闸门纯函数直喂参数，不再经进程级 env。
pub fn repeater_strict() -> bool {
    false
}

/// `HYGUI_REPEATER_LOCAL` 已删除（**固化恒开**）：Repeater 增量落地腿**单层 `ScrollView`
/// 宿主轮次**的局部刷新收尾恒生效——只标脏宿主件 `mark_dirty(host)`——宿主 `render()`
/// 里 `sync_content_children_incremental` 已把 `needs_full_redraw` 置起，它会在自己那份视口矩形内
/// clear + 重铺内容，视频/成员列表等非脏兄弟不进脏集、不重绘（局部刷新），像素与整帧等价。
///
/// 与 [`repeater_strict`] 同族（只短路行为不改算法）。本路径**改变提交区域**（从整帧缩到宿主
/// 矩形）；原 `HYGUI_REPEATER_STRICT=1` 的一行回退通道已随该旋钮固化删除（两档像素全等，
/// 回退无实际意义）。
///
/// ⚠ 仅在 `delta.host = Some` 且 [`repeater_strict`] 未开时生效：非宿主轮次无「宿主视口」可局部重绘，
/// 保持原全量语义；strict 档要对照「增量 vs 全量」像素差，不能被本优化遮蔽。
pub fn repeater_local() -> bool {
    true
}

// ==================== 本线程 CPU 时间探针 ====================
//
// 判据（见模块头）：墙钟高而 CPU 低 = 在等；两者同高 = 在烧。缺这一维，后续所有
// 「回调是否阻塞渲染」的验收都无法分类，只能笼统说「慢」。

/// 取**本线程**累计 CPU 时间（us，用户态 + 内核态）；取不到返回 `None`。
#[cfg(all(unix, not(target_arch = "wasm32")))]
pub fn cpu_us() -> Option<u128> {
    // RUSAGE_THREAD 只有 Linux 系（含 Android）有；Apple 系无 per-thread rusage，
    // 退化到 RUSAGE_SELF（进程级），口径由 cpu_scope() 如实标注，不冒充线程值。
    #[cfg(target_os = "linux")]
    let who = libc::RUSAGE_THREAD;
    // Android（bionic）：内核 UAPI `RUSAGE_THREAD` = 1，getrusage 的 `who` 由 bionic 直传
    // syscall（不经用户态解释），故取值 1 即线程口径，与 linux 语义一致、cpu_scope()="thread"
    // 名副其实。但 libc crate 只在 `target_os="linux"` 下导出该常量（未在 android 暴露），
    // 故此处以字面量补齐——否则 `cargo check --target *-linux-android` 直接编译失败。
    #[cfg(target_os = "android")]
    let who: i32 = 1;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    let who = libc::RUSAGE_SELF;

    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: `usage` 为合法 C 结构体（零初始化），`getrusage` 只写入其本身；
    //         `who` 取自 libc 常量，取值必合法。
    if unsafe { libc::getrusage(who, &mut usage) } != 0 {
        return None;
    }
    Some(timeval_us(&usage.ru_utime) + timeval_us(&usage.ru_stime))
}

/// `timeval` → 微秒（tv_usec 可为负的历史脏值按 0 处理，避免 u128 转换回绕）。
#[cfg(all(unix, not(target_arch = "wasm32")))]
fn timeval_us(tv: &libc::timeval) -> u128 {
    let sec = tv.tv_sec.max(0) as u128;
    let usec = tv.tv_usec.max(0) as u128;
    sec.saturating_mul(1_000_000) + usec
}

/// Windows：`GetThreadTimes` 的 `FILETIME`（100ns 计数，两个 DWORD）。
#[cfg(target_os = "windows")]
#[repr(C)]
struct FileTime {
    low: u32,
    high: u32,
}

#[cfg(target_os = "windows")]
impl FileTime {
    fn as_u128(&self) -> u128 {
        ((self.high as u128) << 32) | self.low as u128
    }
    /// 100ns 单位 → 微秒。
    fn us(&self) -> u128 {
        self.as_u128() / 10
    }
}

/// 取本线程累计 CPU 时间（us）：`GetThreadTimes` 的 kernel + user 两段。
#[cfg(target_os = "windows")]
pub fn cpu_us() -> Option<u128> {
    // 两个 API 自 Win2000 即在 kernel32，可直接静态链接（同 common::win_client 的做法，
    // 不为这一个调用点给 `windows` crate 追加 Win32_System_Threading feature）。
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> *mut core::ffi::c_void;
        fn GetThreadTimes(
            thread: *mut core::ffi::c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }
    let (mut creation, mut exit, mut kernel, mut user) =
        (FileTime { low: 0, high: 0 }, FileTime { low: 0, high: 0 }, FileTime { low: 0, high: 0 }, FileTime { low: 0, high: 0 });
    // SAFETY: GetCurrentThread 返回当前线程的伪句柄（无需 CloseHandle）；四个 FileTime 均为
    //         #[repr(C)] 栈结构体，取址即合法的 LPFILETIME 出参。
    let ok = unsafe {
        GetThreadTimes(
            GetCurrentThread(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    };
    if ok == 0 {
        return None;
    }
    Some(kernel.us() + user.us())
}

/// 其余 target（wasm32 等）无 CPU 时间概念：恒 `None`，调用方按墙钟降级判断。
#[cfg(not(any(all(unix, not(target_arch = "wasm32")), target_os = "windows")))]
pub fn cpu_us() -> Option<u128> {
    None
}

/// CPU 取样的**口径**，写进 extra 供读数的人换算可信度：
/// - `thread`：本线程 CPU（Linux/Android），可放心与墙钟相除；
/// - `proc`：本进程 CPU（Apple 系），UI 线程之外还有并行光栅线程在烧时会被抬高，只能作近似；
/// - `none`：该 target 取不到（wasm32），只有墙钟一维可用。
#[cfg(all(unix, not(target_arch = "wasm32"), any(target_os = "linux", target_os = "android")))]
pub const fn cpu_scope() -> &'static str {
    "thread"
}

#[cfg(all(unix, not(target_arch = "wasm32"), not(any(target_os = "linux", target_os = "android"))))]
pub const fn cpu_scope() -> &'static str {
    "proc"
}

#[cfg(target_os = "windows")]
pub const fn cpu_scope() -> &'static str {
    "thread"
}

#[cfg(not(any(all(unix, not(target_arch = "wasm32")), target_os = "windows")))]
pub const fn cpu_scope() -> &'static str {
    "none"
}

// ==================== 门关零开销的门控秒表 ====================

/// 门控秒表起点：门关返回 `None`，**连时钟读数都不触碰**。
///
///  的「门关零开销」要求「不进门的分支不取样」：收尾三段（属性绑定 / 布局绑定 /
/// 数据回灌）每轮回调都要跑，默认构建里绝不允许为了「以后可能要量」而常驻时钟读。
/// 与 [`cpu_start`] 同构（那是对 CPU 采样做同样的门控）。
#[inline]
pub fn now_opt() -> Option<crate::common::time_compat::Instant> {
    if enabled() {
        Some(crate::common::time_compat::Instant::now())
    } else {
        None
    }
}

/// [`now_opt`] 的配套读数（微秒）：起点为 `None`（门关）时恒 0，调用方因此无需再判一次门控。
#[inline]
pub fn elapsed_us(start: &Option<crate::common::time_compat::Instant>) -> u128 {
    start.map(|t| t.elapsed().as_micros()).unwrap_or(0)
}

/// 门内取一次 CPU 起点采样（门关返回 `None`，热路径不触碰 syscall）。
///
/// 用法：`let c0 = perf::cpu_start(); … ; extra.push_str(&perf::cpu_ratio_extra(c0, wall_us))`。
#[inline]
pub fn cpu_start() -> Option<u128> {
    if enabled() {
        cpu_us()
    } else {
        None
    }
}

/// 占比可读下限（us）：窗口短于 1ms 时 CPU 计量的粒度（rusage 为 1us 步进、GetThreadTimes 为
/// 100ns，但**进程口径**下别的线程随时可能在跑）让比值失去意义——实测空闲泵单轮 9us 却报
/// `cpu%=300%`，那是并行光栅线程的 CPU，不是这一轮的。与其给一个会误导聚合的假数字，
/// 不如显式打成 `-`（grep `cpu%=[0-9]*` 天然跳过它）。
const CPU_RATIO_MIN_WALL_US: u128 = 1_000;

/// 把「起点 CPU 采样 + 本次墙钟」折成 extra 片段：`,cpu=<us>,cpu%=<占比>,scope=<..>`。
///
/// 门关时返回**空串**（与调用方已有的门控双保险，绝不产生格式化开销）。取不到 CPU 时
/// 仍输出 `scope=none` 一段，让「这平台量不了」在读数里显形，而不是静默少一列。
/// 墙钟不足 [`CPU_RATIO_MIN_WALL_US`] 时占比打 `-`（理由见该常量）。
pub fn cpu_ratio_extra(start_cpu: Option<u128>, wall_us: u128) -> String {
    if !enabled() {
        return String::new();
    }
    let Some(start) = start_cpu else {
        return format!(",cpu=?,cpu%=?,scope={}", cpu_scope());
    };
    let cpu = cpu_us().unwrap_or(start).saturating_sub(start);
    if wall_us < CPU_RATIO_MIN_WALL_US {
        return format!(",cpu={}us,cpu%=-,scope={}", cpu, cpu_scope());
    }
    let pct = (cpu as f64 * 100.0 / wall_us as f64).round() as u64;
    format!(",cpu={}us,cpu%={}%,scope={}", cpu, pct, cpu_scope())
}

// ==================== UI 泵单轮打点 ====================

/// 上一轮泵处理的结束时刻（供下一轮折算「空等时长」）。锁内无 await，不构成锁序风险。
static PUMP_LAST_END: std::sync::Mutex<Option<crate::common::time_compat::Instant>> =
    std::sync::Mutex::new(None);

/// UI 泵单轮的 RAII 打点句柄：[`pump_round`] 创建、`Drop` 时输出 `perf|pump.lag`，
/// 并在单轮耗时超阈时额外输出 `perf|pump.stall`（warn 级、不受门控）。
///
/// 为什么量「空等时长」而不是量「recv 阻塞时长」：四端泵循环形态一致
/// （`recv().await → handle_ui_message().await`），但把插桩伸进四个平台各自的 `loop` 里
/// 改动面大且易漏。本句柄用**进程内静态时间戳**折算：上一轮结束到本轮开始之间的墙钟，
/// 就是「泵空等着没消息」的时长。于是单点插桩同时拿到两维，判读方向相反：
/// - 处理耗时高 → 消息在排队，画面必然掉帧（本改造要治的病）；
/// - 空等时长高、处理耗时低 → 泵很闲，卡顿不在这里（该去查渲染节拍或 OS 事件源）。
pub struct PumpRound {
    /// 消息变体名（`UiMessage::kind_name()`），写进 extra 供 grep 定位是哪类消息拖住泵。
    msg: &'static str,
    /// 本轮开始时刻；`None` = 本平台不取样（wasm 仪表恒关，连时间源都不必触碰）。
    start: Option<crate::common::time_compat::Instant>,
    /// 本轮开始时的 CPU 采样（门关为 `None`）。
    start_cpu: Option<u128>,
}

impl PumpRound {
    /// 本轮截至当前的处理耗时（us）；未取样时为 0（调用方据此不会误判为「秒回」以外的含义）。
    pub fn elapsed_us(&self) -> u128 {
        self.start.map(|s| s.elapsed().as_micros()).unwrap_or(0)
    }
}

impl Drop for PumpRound {
    fn drop(&mut self) {
        let Some(start) = self.start else {
            return;
        };
        let handle_us = start.elapsed().as_micros();
        // 护栏先于门控判定：泵被单条消息拖住一帧以上，默认日志里就该看见，
        // 不该只有开 HYGUI_PERF 的人才能发现。
        if handle_us >= slow_callback_us() {
            warn_mark(
                "pump.stall",
                handle_us,
                &format!("msg={},cpu{}", self.msg, cpu_ratio_extra(self.start_cpu, handle_us)),
            );
        }
        if !enabled() {
            return;
        }
        // 距上一轮结束的间隔即本轮开跑前的空等时长；首轮无参照记 0，不参与判读。
        let wait_us = PUMP_LAST_END
            .lock()
            .ok()
            .and_then(|mut g| g.replace(start))
            .map(|prev| start.saturating_duration_since(prev).as_micros())
            .unwrap_or(0);
        mark(
            "pump.lag",
            handle_us,
            &format!(
                "msg={},wait={}us{}",
                self.msg,
                wait_us,
                cpu_ratio_extra(self.start_cpu, handle_us)
            ),
        );
        if let Ok(mut g) = PUMP_LAST_END.lock() {
            *g = Some(crate::common::time_compat::Instant::now());
        }
    }
}

/// 慢回调护栏（[`warn_mark`] 级、**不受 `HYGUI_PERF` 门控**）：`perf|callback.slow`。
///
/// 判据 = 墙钟超阈 **且** 回调体期间一次都没让出（`yields == 0`）。
///
/// 为什么把计划里写的「CPU 占比 > 50%」换成「让出次数 = 0」：占比是**线程级**指标，而回调
/// 任务与泵、与其它视图的回调跑在同一条线程上（决策 D1/D2）——回调 await 让出期间别人的 CPU
/// 会被算进这一行的分子里，分片让出（`task::chunked`）的回调更是必然「占比高却根本没卡」。
/// 反过来，「从未让出」是「全程占着本线程算」的**充分**证明：一个不返回 Pending 的 future
/// 不可能在等任何东西。于是这条 warn 没有假阳性（该沉默的分片/等待类回调都沉默），也没有
/// 假阴性（真正吃掉一帧的同步忙等必被点名），且不需要在默认路径上加 syscall 取 CPU。
/// 开了 `HYGUI_PERF` 时 CPU 占比仍照原样附在同一行 extra 里，供人工分类与聚合。
///
/// `cpu_extra` 由调用方用 [`cpu_ratio_extra`] 折好传入（门关时为空串，本函数不重复判断门控）。
/// `high_freq` 由调用方按事件类型给出（判据与收尾回灌表同源，见
/// [`crate::app::callback_pump::is_high_frequency`]），它同时决定 [`slow_advice`] 的措辞
/// 和「能不能进 L3」。
pub fn callback_slow(handler: &str, view_id: u64, wall_us: u128, yields: usize, cpu_extra: &str, high_freq: bool) {
    if !is_blocking_slow(wall_us, yields) {
        return;
    }
    let advice = slow_advice(high_freq);
    let (count, window_us) = record_violation(handler, view_id);
    warn_mark(
        "callback.slow",
        wall_us,
        &format!(
            "handler={},view={},yields=0{},advice={},count={},window={}us",
            handler, view_id, cpu_extra, advice, count, window_us
        ),
    );
    // CI 硬门槛。排在 warn 之后，使「被点名的回调」与「门禁判死」两行同源可见；
    // 豁免时也必须留一行，否则「门禁开着」与「门禁被静音」在日志里长得完全一样。
    if let Some(reason) = enforce_fail_gate(handler, view_id, wall_us) {
        warn_mark(
            "callback.slow.exempt",
            wall_us,
            &format!("handler={handler},view={view_id},reason={reason}"),
        );
    }
    // L2 / L3 升级：只在**跨过阈值那一次**打，避免每条超阈回调都补一行同质记录污染聚合。
    if is_escalation(count) {
        callback_blocking(handler, view_id, count, window_us, advice);
    }
    if should_throttle(count, high_freq) {
        enforce_gate(handler, view_id, count);
    }
    // 单次就到停摆量级：不再等累计计数，也不依赖看门狗是否开启（见函数注释）。
    if is_stall_scale(wall_us) {
        tracing::error!(
            "callback.stall_scale: handler={handler} view={view_id} wall={}ms（≥停摆阈值 {}ms），\
             期间 yielded==0 ⇒ 整条 UI 线程被这一段占死：native 上表现为该视图让路 + 后续积压，\
             Web 上等于整页冻结且无看门狗可兜。出路：长循环改 task::chunked_adaptive 分片，\
             整段同步重活改 run_blocking / 两段式后台（advice={advice}）",
            wall_us / 1_000,
            stall_callback_ms()
        );
    }
}

/// [`callback_slow`] 的判据部分（纯函数，便于单测：不碰全局、不格式化）。
pub fn is_blocking_slow(wall_us: u128, yields: usize) -> bool {
    wall_us >= slow_callback_us() && yields == 0
}

/// 单次回调是否已达「停摆量级」（纯函数，便于单测）。
///
/// 为什么在 `callback.slow` 之外单独一档：`callback.slow` 是对一帧（16ms）的护栏，一个
/// 3s 同步忙等与一次 20ms 重算在日志里长得一模一样（都 `warn`、都 `count=1`），而前者已足以
/// 让用户认定「程序死了」。2026-11-18 四端实测正是这个形状：桌面/Android 只能靠外部看门狗
/// 补一条 `callback.deadlock`，Web 端直接整页冻结 3031ms 且**没有任何**告警。
/// 阈值复用停摆旋钮 [`stall_callback_ms`]（`HYGUI_PERF_STALL_CB`），与看门狗、等锁告警同源。
pub fn is_stall_scale(wall_us: u128) -> bool {
    wall_us >= stall_callback_us()
}

// ==================== CI 硬门槛 ====================

/// `fail` 档命中时的进程退出码。
///
/// 单独一个值而不复用 `1`：CI 要能区分「门禁抓到回调用错了」（2）、
/// 「构建/启动失败」（非 0 其它）与「测试脚本自己抄错了」。
pub const GATE_FAIL_EXIT_CODE: i32 = 2;

/// 预热窗默认值（ms）：进程起点后的这段时间内命中只留痕、不判死。
///
/// 3s 是为了盖住首帧字体 shaping、首个大表整段构建这类**一次性**重活；
/// 回放门禁会显式设 `HYGUI_CB_GATE_WARMUP_MS=0`，让读数不被预热窗吃掉。
pub const GATE_WARMUP_MS: u128 = 3_000;

/// 门禁预热窗（ms），`HYGUI_CB_GATE_WARMUP_MS` 覆盖；`0` = 关闭预热。
pub fn gate_warmup_ms() -> u128 {
    static MS: OnceLock<u128> = OnceLock::new();
    *MS.get_or_init(|| {
        huiyu_gui_common::knob::env_parsed::<u128>("HYGUI_CB_GATE_WARMUP_MS")
            .unwrap_or(GATE_WARMUP_MS)
    })
}

/// 门禁时钟的起点：**首个 UI 泵轮次**（见 [`pump_round`]），不是「首次出现慢回调」。
///
/// 两者差别是实打实的 bug 级：惰性到第一条慢回调才建原点，等于把预热窗搬到任意晚到的
/// 那一刻重新开窗——真正该判死的那一条反而被当成「预热」放过去了。
fn gate_epoch() -> &'static crate::common::time_compat::Instant {
    static EPOCH: OnceLock<crate::common::time_compat::Instant> = OnceLock::new();
    EPOCH.get_or_init(crate::common::time_compat::Instant::now)
}

/// 距泵起点的毫秒数（预热窗判据）。
fn gate_elapsed_ms() -> u128 {
    gate_epoch().elapsed().as_millis()
}

/// 一次性豁免开关（见 [`exempt_once`]）。
static EXEMPT_ONCE: AtomicBool = AtomicBool::new(false);
/// 最近一次 [`exempt_once`] 的理由（仅为把原因带进豁免日志）。
static EXEMPT_ONCE_REASON: OnceLock<std::sync::Mutex<String>> = OnceLock::new();

/// 申请**一次**豁免：下一次阻塞型慢回调不触发 `fail` 档，并在日志里带上 `reason`。
///
/// 给「运行期才知道的那一次」用（例如从磁盘首次载入大工程）。只能跳过一次；
/// 用过即失效，不存在“长开关”形态——那等于把门禁关掉了。
pub fn exempt_once(reason: &str) {
    let slot = EXEMPT_ONCE_REASON.get_or_init(|| std::sync::Mutex::new(String::new()));
    if let Ok(mut g) = slot.lock() {
        g.clear();
        g.push_str(reason);
    }
    EXEMPT_ONCE.store(true, Ordering::Relaxed);
    // 提前留痕：能看到“曾经拉起过一次性豁免”，避免它变成看不见的后门。
    tracing::warn!("callback.gate.exempt_armed: reason={reason}（下一次阻塞型慢回调将被豁免一次）");
}

fn take_exempt_reason() -> String {
    let reason = EXEMPT_ONCE_REASON
        .get()
        .and_then(|m| m.lock().ok().map(|g| g.clone()))
        .unwrap_or_default();
    if reason.is_empty() {
        "once".to_string()
    } else {
        format!("once:{reason}")
    }
}

/// 解析名单豁免：`HYGUI_CB_GATE_EXEMPT="cb_first_frame, view:3"`。
///
/// 纯函数（便于单测）：逗号分隔、去空白、转小写；空项与 `none` 剔除
/// （`none` 是为了让 CI 配置能写成“显式无豁免”而不留空串陷阱）。
fn parse_exempt_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty() && s != "none")
        .collect()
}

fn gate_exempt_entries() -> &'static [String] {
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    LIST.get_or_init(|| {
        #[cfg(not(target_arch = "wasm32"))]
        let raw = std::env::var("HYGUI_CB_GATE_EXEMPT").unwrap_or_default();
        #[cfg(target_arch = "wasm32")]
        let raw = String::new();
        parse_exempt_list(&raw)
    })
}

/// 名单命中：按 handler 名（大小写不敏感）或 `view:<id>` 匹配。
fn exempt_matches(entries: &[String], handler: &str, view_id: u64) -> bool {
    let handler = handler.to_ascii_lowercase();
    let view = format!("view:{view_id}");
    entries.iter().any(|e| *e == handler || *e == view)
}

/// 本次命中该被豁免吗（纯函数：时间窗 → 名单 → 一次性，顺序固定）。
///
/// 顺序有语义：预热窗最便宜且不依赖配置；名单是显式白名单；一次性是最后的安全阀。
/// 返回 `None` 即「无人豁免」——`fail` 档据此判死。
fn decide_exemption(
    elapsed_ms: u128,
    warmup_ms: u128,
    listed: bool,
    once_armed: bool,
) -> Option<&'static str> {
    if warmup_ms > 0 && elapsed_ms < warmup_ms {
        return Some("warmup");
    }
    if listed {
        return Some("list");
    }
    if once_armed {
        return Some("once");
    }
    None
}

/// `fail` 档的执行点：非该档直接返回 `None`（零行为、零日志）。
///
/// 返回 `Some(reason)` = 被豁免（调用方只管留痕），`None` = 不适用或已判死退出。
fn enforce_fail_gate(handler: &str, view_id: u64, wall_us: u128) -> Option<&'static str> {
    if callback_gate() != CallbackGate::Fail {
        return None;
    }
    let listed = exempt_matches(gate_exempt_entries(), handler, view_id);
    let elapsed = gate_elapsed_ms();
    let warmup = gate_warmup_ms();
    // 先按 `once_armed = false` 判一遍：预热窗与名单都**不消耗**一次性豁免。
    // 否则一次首帧预热命中就会把「留给某个运行期时刻」的唯一豁免白白吃掉——
    // 那是一次性豁免最容易退化成无声后门的地方。
    if let Some(reason) = decide_exemption(elapsed, warmup, listed, false) {
        return Some(reason);
    }
    if EXEMPT_ONCE.swap(false, Ordering::Relaxed) {
        // 一次性豁免的理由是动态串，单独补一行把它带出来。
        tracing::warn!(
            "callback.gate.exempt: handler={handler} view={view_id} wall={}ms reason={}",
            wall_us / 1_000,
            take_exempt_reason()
        );
        return Some("once");
    }
    tracing::error!(
        "callback.gate.violation: handler={handler} view={view_id} wall={}ms gate=fail \
         （CI 硬门槛：任意 callback.slow 即失败；豁免见 HYGUI_CB_GATE_WARMUP_MS / \
         HYGUI_CB_GATE_EXEMPT / perf::exempt_once）",
        wall_us / 1_000
    );
    fail_gate_exit()
}

/// `fail` 档判死：native 直接落退出码（回调体 `panic!` 杀不了进程，见模块头）。
#[cfg(not(target_arch = "wasm32"))]
fn fail_gate_exit() -> Option<&'static str> {
    std::process::exit(GATE_FAIL_EXIT_CODE)
}

/// wasm 无进程可杀：只留 `callback.gate.violation` 一条 error 收据，
/// 判死交给浏览器侧门禁（CDP 断言），绝不伪装成「通过」。
#[cfg(target_arch = "wasm32")]
fn fail_gate_exit() -> Option<&'static str> {
    None
}

// ==================== 慢回调处置分级（-A）====================

/// 违规计数窗口（us）：同一 `(handler, view)` 的阻塞型慢回调在这个窗口内**累计**计数。
///
/// 为什么是窗口而不是总计数：总计数会让「跑了半小时偶发三次」的正常程序一旦越过阈值就
/// **永久**挂着限流态，而限流要回答的是「此刻是否还在反复卡」。窗口内没有新违规即自然
/// 回落，不需要额外的清理线程或定时器。
const CB_WINDOW_US: u128 = 5_000_000;

/// L2 阈值：窗口内累计多少次 → 升级一条 [`callback_blocking`]。
pub const CB_BLOCKING_MIN: u32 = 3;

/// L3 阈值：窗口内累计多少次 → 进入 [`callback_gate`] 处置。
///
/// ⚠ 只有**高频档**事件能走到这一档（见 [`should_throttle`]）：用户点一下就该有反馈，
/// 丢弃点击是「静默丢交互」，比卡一下更糟。
pub const CB_THROTTLE_MIN: u32 = 10;

/// [`CB_STATS`] 的自愈上限：表长越限即在下次记账时剪掉过期窗口。
///
/// key 里含 handler 名，理论上「动态拼出来的 handler 名」能让表无限增长，故留这一道。
const CB_STATS_MAX: usize = 128;

/// 处置策略（环境变量 `HYGUI_CALLBACK_GATE`，取值同名、大小写不敏感）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallbackGate {
    /// 只升级日志、不改行为（**release 默认**）：保底不影响现网。
    Warn,
    /// 丢弃**新到达**的同 handler 事件（在途任务不取消——取消不了），计 [`check_admission`]。
    /// 首次触发必投一条通知，否则就是静默丢交互（**debug 默认**：开发期把违规顶到眼前）。
    Throttle,
    /// `debug_assert!` 形态直接指名道姓，仅 dev 构建手工开启；release 下等价于 [`Self::Warn`]。
    Panic,
    /// **CI 硬门槛**：单次阻塞型慢回调即落 `callback.gate.violation` 并退出进程
    /// （[`GATE_FAIL_EXIT_CODE`]），不等 L2/L3 计数。只在 CI env 下开，绝不入发布产物。
    Fail,
}

/// 解析 `HYGUI_CALLBACK_GATE` 的取值（纯函数，便于单测；非法值按「未设置」处理）。
///
/// wasm 分支的 `callback_gate()` 不读 env（该 target 无环境变量能力），故仅原生侧被调用；
/// 放行方式与同文件的 [`thread_matches`] 一致，且**单测仍需要它**（默认档由构建模式决定，
/// 测一次就得改动一次全局，只有纯函数能任意断言）。
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn parse_gate(value: &str) -> Option<CallbackGate> {
    match value.trim().to_ascii_lowercase().as_str() {
        "warn" => Some(CallbackGate::Warn),
        "throttle" => Some(CallbackGate::Throttle),
        "panic" => Some(CallbackGate::Panic),
        "fail" => Some(CallbackGate::Fail),
        _ => None,
    }
}

impl CallbackGate {
    /// 处置档名，写进 extra 供 grep 分辨同一批日志跑在哪一档。
    pub const fn name(self) -> &'static str {
        match self {
            CallbackGate::Warn => "warn",
            CallbackGate::Throttle => "throttle",
            CallbackGate::Panic => "panic",
            CallbackGate::Fail => "fail",
        }
    }
}

/// 当前处置档（进程内 `OnceLock` 缓存）。
///
/// 默认按构建模式分档：debug `Throttle`、release `Warn`。之所以不让 release 也限流——
/// 现网里一段偶发的重计算（首次加载大表、GC 抖动）会被用户感知为「点了没反应」，
/// 而日志已经足够定位它；限流的价值在开发期复现高频卡顿，正好由 debug 档承担。
/// wasm 无 env 能力：恒按构建模式默认。
pub fn callback_gate() -> CallbackGate {
    static GATE: OnceLock<CallbackGate> = OnceLock::new();
    *GATE.get_or_init(|| {
        #[cfg(not(target_arch = "wasm32"))]
        let parsed = std::env::var("HYGUI_CALLBACK_GATE").ok().and_then(|v| parse_gate(&v));
        #[cfg(target_arch = "wasm32")]
        let parsed: Option<CallbackGate> = None;
        parsed.unwrap_or(if cfg!(debug_assertions) {
            CallbackGate::Throttle
        } else {
            CallbackGate::Warn
        })
    })
}

/// 单个 `(handler, view)` 的违规窗口状态。
struct CbWindow {
    /// 窗口内累计的阻塞型慢回调次数（L2/L3 的判据）。
    count: u32,
    /// 窗口起点。
    start: crate::common::time_compat::Instant,
    /// 本窗口是否已为限流投过通知——只在**首次**丢弃时投一次，之后静默计数。
    notified: bool,
    /// 本窗口已累计丢弃的事件数（写进 `callback.throttled`）。
    dropped: u32,
}

/// 违规计数表的键：handler 名 + 视图。
///
/// 键里带 `view_id` 是刻意的——同一个 handler 在两个视图里刷，是两处形态都错了，
/// 合并计数会让其中一处永远够不到 L3 阈值。
type CbKey = (String, u64);

/// 违规计数表的值类型（别名仅为让 [`prune_cb_stats`] 能被单测直接构造）。
type CbTable = HashMap<CbKey, CbWindow>;

/// 违规计数表：`(handler, view)` → 窗口。
///
/// 只在**已判定为阻塞型慢回调**之后才碰这张表（[`callback_slow`] 首行即短路），故关着的
/// 热路径依然是一次阈值比较；进入本表才付一次 Mutex + 一次 handler 名克隆。
static CB_STATS: OnceLock<std::sync::Mutex<CbTable>> = OnceLock::new();

fn cb_stats() -> &'static std::sync::Mutex<CbTable> {
    CB_STATS.get_or_init(Default::default)
}

/// 记账前的**自愈**：先剪掉过期窗口；剪完仍超 [`CB_STATS_MAX`] 则整表重置。
///
/// 为什么要有第二道整表重置：键里含 handler 名，「动态拼出来的 handler 名」理论上能让表
/// 无界增长，而过期剪枝只在窗口真的流走后才起作用。两权相较，宁可丢掉限流状态（最坏退化为
/// L1 单条护栏）也不让一个诊断表变成内存泄漏点。
///
/// 返回整表重置时丢掉的条数（`None` = 未触发重置）。拆成独立函数是为了能**局部**测——
/// 直接往全局表里灌 128+ 条会把同期跑的限流单测的窗口一起清掉（并发、必炸）。
fn prune_cb_stats(table: &mut CbTable, now: crate::common::time_compat::Instant) -> Option<usize> {
    if table.len() <= CB_STATS_MAX {
        return None;
    }
    table.retain(|_, w| now.saturating_duration_since(w.start).as_micros() < CB_WINDOW_US);
    if table.len() <= CB_STATS_MAX {
        return None;
    }
    let dropped = table.len();
    table.clear();
    Some(dropped)
}

/// 记一次违规，返回 `(窗口内累计次数, 窗口已流逝 us)`。
fn record_violation(handler: &str, view_id: u64) -> (u32, u128) {
    let now = crate::common::time_compat::Instant::now();
    let Ok(mut g) = cb_stats().lock() else {
        // 计数表拿不到锁（理论上只在别处 panic 泄出时发生）：按「首次违规」继续报，
        // 分级退化为 L1，但护栏本身绝不因内部状态问题而静默。
        return (1, 0);
    };
    if let Some(dropped) = prune_cb_stats(&mut g, now) {
        // 走 `tracing::warn!` 而**不是** `perf|` 节点：本行是诊断表自己的内部事件，
        // 混进 `callback.blocking` 会让按节点名聚合的脚本把「丢了几条状态」当成违规读数。
        tracing::warn!(
            "perf: 慢回调违规计数表超过 {CB_STATS_MAX} 条且无一过期，整表重置 {dropped} 条（限流状态丢弃，护栏退化为逐条 callback.slow）"
        );
    }
    let window = g.entry((handler.to_string(), view_id)).or_insert_with(|| CbWindow {
        count: 0,
        start: now,
        notified: false,
        dropped: 0,
    });
    // 窗口过期 → 整体重置（含 `notified`，让新一轮限流重新投一次通知，不让用户只被提示一次）。
    if now.saturating_duration_since(window.start).as_micros() >= CB_WINDOW_US {
        *window = CbWindow { count: 0, start: now, notified: false, dropped: 0 };
    }
    window.count += 1;
    (window.count, now.saturating_duration_since(window.start).as_micros())
}

/// 两段式后台形态（`app::background_task::Task`）是否已被用起来——由 G8-B 在首次发起时置位。
///
/// 为什么要它：高频档的出路有两种，取决于框架侧有没有两段式通道；没有时只能建议
/// `run_blocking`（整段挪走、结果靠应用自己取回），有时应优先建议 `task_start`
/// （UI 段只取快照 + 起活儿，结果投回 done handler）。
static TASK_FORM_USED: AtomicBool = AtomicBool::new(false);

/// 由后台任务通道在首次真正发起两段式任务时调用（置位后 advice 改指 `task_start`）。
///
/// 调用点是 [`crate::app::background_task::TaskSpec::start`] —— 只在这里置位，因为只有
/// 「真的起过一次活儿」才说明这条通道可用；`Task::of(..)` 建好 builder 却不 `start` 不算。
pub(crate) fn note_task_form() {
    TASK_FORM_USED.store(true, Ordering::Relaxed);
}

/// 慢回调的出路建议（写进 extra，让读数自带下一步动作，而不是只说「慢」）。
///
/// 高频/低频两档的治法相反：高频（滚动/指针/逐字符输入）每帧都来一条，同步忙等等于
/// 逐帧吃掉帧节拍，只能**整段挪出 UI 线程**；低频离散事件一次交互只来一条，
/// 分片让出（[`task::chunked`](crate::common::task::chunked)）就足以让画面继续按节拍走。
fn slow_advice(high_freq: bool) -> &'static str {
    match (high_freq, TASK_FORM_USED.load(Ordering::Relaxed)) {
        // 已具备两段式通道时，高频档的正确形态是拆 UI 段 / 后台段
        // （`app::background_task::Task::of(..).done(..).start(..)`），而不是在回调里 await。
        (true, true) => "task_start",
        (true, false) => "run_blocking",
        (false, _) => "chunked",
    }
}

/// 是否该把本次违规升级成 [`callback_blocking`]（纯函数，便于单测）。
///
/// 取「恰好跨过两个阈值」而非「≥」：L2 之后每条慢回调都补一行同质记录会让
/// `callback.slow` 自己的计数失去意义。
fn is_escalation(count: u32) -> bool {
    count == CB_BLOCKING_MIN || count == CB_THROTTLE_MIN
}

/// 是否该进入处置档（纯函数，便于单测；低频事件无论累计多少次都不限流）。
fn should_throttle(count: u32, high_freq: bool) -> bool {
    high_freq && count >= CB_THROTTLE_MIN
}

/// L2/L3 升级记录（`warn`、不受门控）：`perf|callback.blocking`。
///
/// 耗时位放**窗口已流逝 us**而非单次耗时：本节点量的是「一段时间内的累计违规」，
/// 与 `callback.slow` 的单次墙钟含义不同，靠节点名区分才不会被同一套 p50/p95 脚本混起来。
fn callback_blocking(handler: &str, view_id: u64, count: u32, window_us: u128, advice: &str) {
    warn_mark(
        "callback.blocking",
        window_us,
        &format!(
            "handler={},view={},count={},gate={},advice={}",
            handler,
            view_id,
            count,
            callback_gate().name(),
            advice
        ),
    );
}

/// L3 的**记账侧**处置。真正的丢弃发生在回调入口（见 [`check_admission`]）。
fn enforce_gate(handler: &str, view_id: u64, count: u32) {
    match callback_gate() {
        // warn 档：`callback.blocking` 已在 L2 / L3 各出一条，行为逐字不变。
        CallbackGate::Warn => {}
        // throttle 档：累计计数达到阈值本身**就是** [`check_admission`] 的判据，
        // 此处无需另设状态位（多一份状态就多一份不同步的风险）。
        CallbackGate::Throttle => {}
        // panic 档：把「反复在 UI 线程整段执行高频重活」在 dev 构建里钉成硬失败。
        CallbackGate::Panic => debug_assert!(
            false,
            "门禁（HYGUI_CALLBACK_GATE=panic）：handler={handler} view={view_id:?} 在 5s 窗口内阻塞型慢回调 {count} 次；高频事件在 UI 线程整段执行会逐帧吃掉节拍，改用两段式后台形态（见 perf::callback_slow 的 advice）"
        ),
        // fail 档：不等累计计数，首条 callback.slow 就已在 [`enforce_fail_gate`] 里退出进程；
        // 能走到这里只可能是 wasm（无进程可杀），此时错误收据已由 L1/L2/L3 各自出过。
        CallbackGate::Fail => {}
    }
}

/// 回调入口的准入判定结果（[`check_admission`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallbackAdmission {
    /// 照常执行。
    Run,
    /// 已被限流，调用方须**直接返回、不执行回调体**。
    ///
    /// `first` = 本窗口首次丢弃，调用方必须投一条通知（见模块头「绝不静默丢交互」）。
    Throttled {
        /// 是否本窗口首次丢弃。
        first: bool,
    },
}

/// L3 处置的**执行点**：回调执行前问一句「这个 handler 还在限流窗口里吗」。
///
/// 为什么必须落在入口而不是 `callback_slow` 里：限流丢的是「新到达」的事件，
/// 等回调跑完再判断，那一帧的成本已经付掉了，等于没限流。
///
/// 判据与 L3 完全同源（同一张 [`CB_STATS`] 表 + 同一窗口 + 同一个 [`should_throttle`]），
/// 因此没有第二份状态需要同步；丢弃期间不再产生新违规，窗口自然过期 → 自动恢复，无需定时器。
///
/// ⚠ `high_freq` 必须由调用方按**本次事件**的类型给出，且判据要用它而不是用窗口里记的档位：
/// 「低频事件永不丢弃」这条边界若只落在记账侧（[`should_throttle`] 被 `callback_slow` 调用处），
/// 执行侧就会漏看档位——一个恰好违规够多的 `Click` handler 会被静默丢掉点击。
/// （单测 `low_frequency_violation_is_never_dropped` 正是这么被抓出来的。）
pub fn check_admission(handler: &str, view_id: u64, high_freq: bool) -> CallbackAdmission {
    if callback_gate() != CallbackGate::Throttle {
        return CallbackAdmission::Run;
    }
    // 没产生过任何违规时这张表**根本不存在**（`OnceLock` 未初始化）：于是每个回调入口的
    // 常态成本 = 两次分支，既不分配 handler 名的克隆，也不碰 Mutex。
    let Some(stats) = CB_STATS.get() else {
        return CallbackAdmission::Run;
    };
    let now = crate::common::time_compat::Instant::now();
    let Ok(mut g) = stats.lock() else {
        return CallbackAdmission::Run;
    };
    let Some(window) = g.get_mut(&(handler.to_string(), view_id)) else {
        return CallbackAdmission::Run;
    };
    if !should_throttle(window.count, high_freq)
        || now.saturating_duration_since(window.start).as_micros() >= CB_WINDOW_US
    {
        return CallbackAdmission::Run;
    }
    window.dropped += 1;
    let first = !window.notified;
    window.notified = true;
    // 限流日志本身也要限流：60Hz 下逐条 warn 会让日志变成新的卡顿源。只在首次丢弃、
    // 以及每丢弃 100 条时出一条（耗时位放累计丢弃数）。
    if first || window.dropped % 100 == 0 {
        warn_mark(
            "callback.throttled",
            window.dropped as u128,
            &format!(
                "handler={},view={},count={},dropped={},window={}us",
                handler,
                view_id,
                window.count,
                window.dropped,
                now.saturating_duration_since(window.start).as_micros()
            ),
        );
    }
    CallbackAdmission::Throttled { first }
}

/// 路由命中了 handler 名、但视图侧 `match` 没有这条分支（名字打错 / 方法漏标 `#[callback]`）。
///
/// 今天这条只有 `tracing::debug!`，默认 INFO 级看不见——表现为「点了没反应且日志一片空白」，
/// 正是本项目最忌讳的静默形态。G8-A 先按**门控**补一条可 grep 计数（不改默认行为），
/// G8-C 由宏生成 handler 名常量把配对提前到编译期后，本节点退化为编译期漏配的兜底哨。
/// 耗时位固定 0（本节点量的是「发生」而非「耗时」，与 [`render_skip`] 同一约定）。
pub fn unhandled_callback(handler: &str) {
    mark("callback.unhandled", 0, &format!("handler={handler}"));
}

/// 本帧为某视图让路（`perf|render.skip`）：渲染侧 `try_lock` 拿不到该视图的 `view_ref`
/// （= 有回调正在跑）时调用，本帧沿用上一帧画面。
///
/// 判读：正常情况下本节点应当**只在视图真有慢回调时**出现。若它持续非零、或同一 view 连续
/// 刷屏，说明有回调长期占着视图锁（对照 `perf|callback` 的 `cpu%` 分辨是等还是烧）——
/// 这正是「并发化后仍然卡」的唯一残留形态，故必须留一条可 grep 的计数。
/// 耗时位固定 0：本节点量的是「跳过」而非「耗时」，保持格式统一才能进同一套聚合脚本。
pub fn render_skip(reason: &str, view_id: u64) {
    mark("render.skip", 0, &format!("reason={},view={}", reason, view_id));
}

/// 开始一轮 UI 泵打点；`msg` 取 `UiMessage::kind_name()`。
///
/// 只在 `handle_ui_message` 入口调用一次即可，返回的句柄需活到本轮处理结束——
/// 写成 `let _round = perf::pump_round(name);`（**不能**省略绑定名直接 `_`，那会立刻 Drop）。
///
/// 顺带在这里登记「UI 线程」（见 [`register_ui_thread`]）：本函数是四端泵循环唯一的公共入口，
/// 插在这一处即等价于「泵首帧登记」，无需再改四个 backend 各自的 `loop`。
pub fn pump_round(msg: &'static str) -> PumpRound {
    register_ui_thread();
    // 预热窗的原点钉在**泵起点**（见 [`gate_epoch`]）；否则第一条慢回调出现得
    // 越晚，预热窗就开得越晚。
    let _ = gate_epoch();
    // wasm 上 `enabled()` 恒假、且时间源要跨 JS 边界：整体不取样，Drop 首行即返回。
    #[cfg(target_arch = "wasm32")]
    let start = None;
    #[cfg(not(target_arch = "wasm32"))]
    let start = Some(crate::common::time_compat::Instant::now());
    PumpRound { msg, start, start_cpu: cpu_start() }
}

/// 「回调只在 UI 线程执行」这条契约的**可执行化**载体。
///
/// 为什么需要它：整套 DSL 的地基里有若干线程局部上下文（`global_api` 的当前 view 栈、
/// `scrollview::IN_SCROLLVIEW` 之类的同栈 RAII 标志、输入焦点态），而改造前 IME Commit /
/// Html 事件 / 关窗三条路径直接在 winit 主线程 `block_on` 跑用户回调——契约**当场不成立**、
/// 又毫无征兆，坏起来表现为「偶发的状态错乱」，只能靠猜。Phase 1 把这些站点改成投递消息后，
/// 用 [`WidgetFactory::invoke_callback`] 里的 `debug_assert!(on_ui_thread())` 把契约钉死：
/// 一旦有回调不在泵线程上跑，debug 构建立刻指名道姓地 panic。
///
/// 登记点见 [`pump_round`]（四端泵循环的公共入口，等价于「泵首帧」）。
static UI_THREAD: OnceLock<std::thread::ThreadId> = OnceLock::new();

/// 纯函数形态的判定：**未登记**（泵尚未启动：core 单测、headless、装配早期直接调用）
/// 时一律放行，已登记则要求同线程。
///
/// 为什么单独拆一个纯函数出来：直接把 [`register_ui_thread`] 拿去单测会污染整个测试
/// 二进制的判定基线（libtest 的其它线程从此被判为「非 UI 线程」，而它们恰好在跑回调），
/// 于是「测试自己把断言打炸」。本函数不碰全局，可任意断言。
// wasm 分支的 `on_ui_thread` 恒真、不走本函数（故仅在原生侧被使用），这里放行以免 dead_code 噪声。
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn thread_matches(registered: Option<std::thread::ThreadId>, current: std::thread::ThreadId) -> bool {
    match registered {
        Some(ui) => ui == current,
        None => true,
    }
}

/// 把当前线程登记为 UI 线程（幂等，首次写入生效；后续调用只在换线程重跑 pumps 时告警）。
pub fn register_ui_thread() {
    let current = std::thread::current().id();
    match UI_THREAD.set(current) {
        Ok(()) => {}
        Err(previous) if previous == current => {}
        // 同进程内出现第二个泵线程（多 `exec()`、或平台把泵挪到别的线程）：
        // 旧值仍是第一个泵，判定会继续按它走，此处只留痕，不改行为。
        Err(previous) => {
            tracing::warn!(
                "perf: UI 线程已被登记为 {previous:?}，本次 {current:?} 不覆盖（回调线程断言仍按首登记）"
            );
        }
    }
}

/// 当前线程是否 UI 线程（= 跑 UI 消息泵的那条线程）。
///
/// - 尚未登记时返回 `true`（见 [`thread_matches`]：不能让断言误伤泵启动前的直接调用与单测）；
/// - **wasm32 恒 `true`**：JS 只有一条线程，无从区分，且不必触碰 std 线程 id 在该 target 的语义。
pub fn on_ui_thread() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    thread_matches(UI_THREAD.get().copied(), std::thread::current().id())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// CPU 探针基本可用性：能取到值，且**单调不减**（本线程 CPU 时间不会倒退）。
    #[test]
    fn cpu_probe_is_monotonic() {
        let a = cpu_us().expect("原生测试平台应能取到本线程 CPU 时间");
        let b = cpu_us().unwrap();
        assert!(b >= a, "CPU 时间不应倒退: {a} -> {b}");
    }

    /// 分类判据的**有效性**验证：同线程先后跑「忙等窗口」与「等待窗口」，
    /// 前者的 CPU 增量必须显著高于后者——这正是 `cpu%` 能把慢回调分成「在烧 / 在等」的根据。
    ///
    /// 为什么写成**两个窗口互相对照**而不是各断言一个绝对比值：Apple 系口径是 `proc`
    /// （`cpu_scope()`），libtest 的其它测试线程会在等待窗口里混进别人的 CPU，绝对阈值必炸。
    /// 在 `thread` 口径（Linux/Android/Windows）上再补一条更强的绝对断言：等待窗口几乎不涨 CPU。
    #[test]
    fn cpu_probe_distinguishes_wait_from_burn() {
        /// 取一段窗口的 (CPU 增量, 墙钟)：`burn` 为真时自旋烧核，否则 park 等待。
        fn window(millis: u128, burn: bool) -> (u128, u128) {
            let start = std::time::Instant::now();
            let c0 = cpu_us().unwrap();
            let stop = std::time::Duration::from_millis(millis as u64);
            if burn {
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
            } else {
                std::thread::sleep(stop);
            }
            (cpu_us().unwrap().saturating_sub(c0), start.elapsed().as_micros())
        }

        let (busy_cpu, busy_wall) = window(150, true);
        let (wait_cpu, _wait_wall) = window(150, false);

        assert!(
            busy_cpu > wait_cpu + busy_wall / 3,
            "忙等窗口应被明显识别为「在烧」：busy_cpu={busy_cpu}us wait_cpu={wait_cpu}us busy_wall={busy_wall}us（scope={}）",
            cpu_scope()
        );
        if cpu_scope() == "thread" {
            // 线程口径下可加绝对判据：park 期间本线程 CPU 应远小于墙钟（留 5 倍余量）。
            let (wait_cpu2, wait_wall2) = window(60, false);
            assert!(
                wait_cpu2 * 5 < wait_wall2,
                "等待窗口应被判为「在等」：cpu={wait_cpu2}us wall={wait_wall2}us"
            );
        }
    }

    /// 门关（默认，测试环境不设 `HYGUI_PERF`）时 `cpu_ratio_extra` 必须零开销返回空串。
    #[test]
    fn cpu_ratio_extra_empty_when_disabled() {
        // `enabled()` 由环境变量决定且进程内缓存；仅在不为真时断言，避免依赖测试执行环境。
        if !enabled() {
            assert_eq!(cpu_ratio_extra(Some(0), 1000), "");
        }
    }

    /// 「单次就卡死」那一档的判据：跨过停摆阈值才算，且阈值与看门狗/等锁告警同源。
    ///
    /// 2026-11-18 四端实测的形状：一个 3s 同步忙等最终只留一条 `callback.slow`（warn、
    /// `count=1`），与「一次 20ms 重算」在日志里无法区分；Web 上更是整页冻结 3031ms 而无任何
    /// 告警。本档存在的意义就是让「单次即停摆」不必依赖累计次数、也不必依赖看门狗开关。
    #[test]
    fn stall_scale_is_single_shot_and_reuses_the_stall_knob() {
        let threshold = stall_callback_us();
        assert_eq!(
            threshold,
            stall_callback_ms() * 1_000,
            "该档必须与看门狗、等锁告警同源，否则「锁等了 2s」与「停摆 3s」会互相矛盾"
        );
        assert!(!is_stall_scale(threshold - 1), "阈值以下只是慢回调，不得冒充停摆");
        assert!(is_stall_scale(threshold), "达到阈值即必须升到 error 级固定收据");
        // 与累计计数无关：第一次就得报（不像 L2/L3 要等 3/10 次）。
        assert!(is_stall_scale(threshold * 2), "越得越多越必须报");
    }

    /// 慢回调阈值可被 `HYGUI_PERF_SLOW_CB` 覆盖；非法值（0/非数字）回落默认，不至于关闭护栏。
    #[test]
    fn slow_callback_threshold_default_when_unset() {
        // 测试进程未设置该 env（若外部设置则本断言语义不适用，故按存在性分支）。
        if std::env::var("HYGUI_PERF_SLOW_CB").is_err() {
            assert_eq!(slow_callback_us(), SLOW_CALLBACK_US);
        }
    }

    /// 护栏判据自身：同步忙等（一次都没让出）必被点名；让出过的必沉默；快回调不打扰日志。
    ///
    /// 为什么测的是 [`is_blocking_slow`] 而不是直接调 [`callback_slow`] 再抓 warn：后者只
    /// 差一次 `tracing` 输出，抓日志需要装 subscriber，而**判据**才是这次改造要钉住的东西
    /// （`yields` 由 `app::callback_pump::scoped` 的计数器提供，那条链路另有夹具手测覆盖）。
    #[test]
    fn slow_guard_needs_long_wall_and_zero_yields() {
        let threshold = slow_callback_us();
        // 真跑一段超过阈值的忙等，确认「实测墙钟 + yields=0」确实越过判据（不是常量巧合）。
        let burn = std::time::Instant::now();
        while burn.elapsed().as_micros() < threshold + 1_000 {
            std::hint::spin_loop();
        }
        let burn_us = burn.elapsed().as_micros();
        assert!(is_blocking_slow(burn_us, 0), "超阈且未让出 = 全程占着 UI 线程，必须报");
        assert!(!is_blocking_slow(burn_us, 1), "有过让出即无法断定它在烧，不得误报");
        assert!(!is_blocking_slow(threshold / 10, 0), "一帧以内的快回调不该进日志");
    }

    /// 「回调只在 UI 线程」断言的三种判定形态。
    ///
    /// 为什么测**纯函数** `thread_matches` 而不调 `register_ui_thread()` 再断言 `on_ui_thread()`：
    /// 后者写的是**进程级** `OnceLock`，测试里一旦登记，同一二进制里其它正在跑回调的测试线程
    /// 就会被判成「跑错线程」，`invoke_callback` 的 `debug_assert` 当场把测试打炸——
    /// 等于用测试自己制造一次假阳性。登记行为本身改由 `pump_round` 的唯一调用点保证。
    #[test]
    fn ui_thread_rule_covers_registered_unregistered_and_foreign() {
        let me = std::thread::current().id();
        let other = std::thread::spawn(std::thread::current).join().unwrap().id();
        assert_ne!(me, other, "跨线程应拿到不同的 ThreadId");
        assert!(
            thread_matches(None, me),
            "泵尚未登记时必须放行（core 单测 / headless / 装配早期的直接调用不是违规）"
        );
        assert!(thread_matches(Some(me), me), "同线程 = 契约满足");
        assert!(!thread_matches(Some(me), other), "换了线程就是违规，必须能被断言抓住");
    }

    /// 处置档只能取那四个值（大小写/空格不敏感），非法值一律按「未设置」回落默认档。
    ///
    /// 测**纯函数** `parse_gate` 而不是 `callback_gate()`：后者写进程级 `OnceLock`，
    /// 一旦某个测试设了 env，同一二进制里其它测试（以及下面依赖默认档的限流测试）就全乱套。
    #[test]
    fn gate_parses_only_the_four_dispositions() {
        assert_eq!(parse_gate("warn"), Some(CallbackGate::Warn));
        assert_eq!(parse_gate(" Throttle "), Some(CallbackGate::Throttle));
        assert_eq!(parse_gate("PANIC"), Some(CallbackGate::Panic));
        assert_eq!(parse_gate(" Fail "), Some(CallbackGate::Fail));
        assert_eq!(CallbackGate::Fail.name(), "fail");
        assert_ne!(GATE_FAIL_EXIT_CODE, 0, "判死退出码必须是失败码，否则 CI 看不见它");
        // 打错、空串、其它任意值：按未设置处理，绝不能悄悄当成某个档。
        assert_eq!(parse_gate("throtle"), None);
        assert_eq!(parse_gate(""), None);
        assert_eq!(parse_gate("off"), None);
    }

    /// 豁免顺序固定为「预热窗 → 名单 → 一次性」，且预热窗关闭（0）时不得把 0ms 当预热。
    ///
    /// 顺序本身是语义的一部分：预热窗最便宜也不看配置；名单是显式白名单；一次性是最后的安全阀。
    /// 若把一次性提到前面，任何一次预热期命中都会悄悄吃掉那唯一一次豁免。
    #[test]
    fn exemption_order_is_warmup_then_list_then_once() {
        assert_eq!(decide_exemption(10, GATE_WARMUP_MS, true, true), Some("warmup"));
        assert_eq!(decide_exemption(GATE_WARMUP_MS, GATE_WARMUP_MS, true, true), Some("list"));
        assert_eq!(decide_exemption(GATE_WARMUP_MS, 0, true, true), Some("list"));
        assert_eq!(decide_exemption(GATE_WARMUP_MS, 0, false, true), Some("once"));
        assert_eq!(decide_exemption(GATE_WARMUP_MS, 0, false, false), None);
        assert_eq!(decide_exemption(0, 0, false, false), None, "预热窗为 0 时 0ms 也不是预热");
    }

    /// 名单解析与命中：逗号分隔、去空白、大小写不敏感；`none`/空项剔除；支持 `view:<id>`。
    #[test]
    fn exempt_list_trims_drops_none_and_matches_view_ids() {
        assert!(parse_exempt_list("").is_empty());
        assert!(parse_exempt_list(" none ,, ").is_empty(), "none 的存在意义就是让 CI 能显式写「无豁免」");
        assert_eq!(
            parse_exempt_list(" Cb_First_Frame , view:3 "),
            vec!["cb_first_frame".to_string(), "view:3".to_string()]
        );
        let entries = parse_exempt_list("cb_a,view:7");
        assert!(exempt_matches(&entries, "CB_A", 9), "handler 名匹配须大小写不敏感");
        assert!(exempt_matches(&entries, "cb_b", 7), "view:<id> 也必须能命中");
        assert!(!exempt_matches(&entries, "cb_b", 8), "未名单化的回调不得被顺带豁免");
    }

    /// 出路建议必须按高频/低频分档——两档治法相反，给错建议比不给更坏。
    #[test]
    fn advice_splits_high_from_low_frequency() {
        // 低频离散事件恒为分片让出（与两段式通道是否就绪无关）。
        assert_eq!(slow_advice(false), "chunked");
        // 高频档取决于两段式通道是否已被用起来（G8-B 置位），两种取值都必须点名可行出路。
        let high = slow_advice(true);
        assert!(
            high == "run_blocking" || high == "task_start",
            "高频档只能建议整段挪出（run_blocking）或两段式（task_start），实际为 {high}"
        );
    }

    /// 升级只在**跨过阈值那一次**发生；限流只对高频事件生效（纯函数判据）。
    #[test]
    fn escalation_and_throttle_are_distinct_rules() {
        assert!(!is_escalation(1), "首次违规只有一条 callback.slow，不该同时刷 blocking");
        assert!(is_escalation(CB_BLOCKING_MIN), "L2 阈值处必须升级");
        assert!(!is_escalation(CB_BLOCKING_MIN + 1), "阈值内逐条重复打只会污染聚合");
        assert!(is_escalation(CB_THROTTLE_MIN), "L3 阈值处再升级一次（带 gate 名）");

        assert!(!should_throttle(u32::MAX, false), "低频离散事件永不进 L3：丢点击 = 静默丢交互");
        assert!(!should_throttle(CB_THROTTLE_MIN - 1, true), "未达阈值不得限流");
        assert!(should_throttle(CB_THROTTLE_MIN, true), "高频 + 达阈值 = 进入处置档");
    }

    /// 反复违规要能把准入判定推到「丢弃」，且**首次**丢弃必须带通知标记。
    ///
    /// 为什么允许直接喂假墙钟而不真跑一段忙等：本测试钉的是「计数 → 窗口 → 准入」这条
    /// **处置链**，墙钟阈值那一段已由 [`slow_guard_needs_long_wall_and_zero_yields`] 覆盖。
    #[test]
    fn repeated_high_freq_violation_reaches_throttle() {
        // 默认档按构建模式分档：只有 Throttle 档才改行为，跑在 warn/panic 档时本测试不适用。
        if callback_gate() != CallbackGate::Throttle {
            return;
        }
        // 用独一无二的 handler 名，避免与其它测试共用 (handler, view) 键位互相污染计数。
        let handler = "g8a_throttle_roundtrip";
        let view_id = u64::MAX - 7;
        let wall = slow_callback_us() + 1;

        // 未违规前必须放行。
        assert_eq!(check_admission(handler, view_id, true), CallbackAdmission::Run);
        for _ in 0..CB_THROTTLE_MIN {
            callback_slow(handler, view_id, wall, 0, "", true);
        }
        assert_eq!(
            check_admission(handler, view_id, true),
            CallbackAdmission::Throttled { first: true },
            "达 L3 阈值后首个新到达事件应被限流，且必须要求调用方投通知（绝不静默丢交互）"
        );
        assert_eq!(
            check_admission(handler, view_id, true),
            CallbackAdmission::Throttled { first: false },
            "同窗口内后续丢弃不再重复投通知（否则通知本身刷屏）"
        );
    }

    /// 低频事件即便累计越过 L3 阈值，也**永远**照常执行。
    ///
    /// 这是整套处置分级里唯一涉及「丢用户交互」的边界，必须由测试钉死：
    /// 限流判据在实现上分两处（[`should_throttle`] 记账侧 / [`check_admission`] 执行侧），
    /// 只测一处就可能留下「入口按计数丢弃、不看高频」的漏网形态。
    #[test]
    fn low_frequency_violation_is_never_dropped() {
        let handler = "g8a_low_freq_never_dropped";
        let view_id = u64::MAX - 8;
        let wall = slow_callback_us() + 1;
        for _ in 0..CB_THROTTLE_MIN * 3 {
            callback_slow(handler, view_id, wall, 0, "", false);
        }
        assert_eq!(
            check_admission(handler, view_id, false),
            CallbackAdmission::Run,
            "点击/确认类事件被丢弃 = 静默丢交互，比卡一下更糟，任何档位都不允许"
        );

        // 同一个窗口、只换**本次事件**的档位：限流必须随档位生效，说明判据看的是「这次要不要丢」
        // 而不是「这个 handler 曾经有多高频」——后者会让共享 handler 名的低频事件被误伤。
        let hot = "g8a_tier_decided_per_event";
        let hot_view = u64::MAX - 10;
        for _ in 0..CB_THROTTLE_MIN {
            callback_slow(hot, hot_view, wall, 0, "", true);
        }
        if callback_gate() == CallbackGate::Throttle {
            assert_eq!(
                check_admission(hot, hot_view, false),
                CallbackAdmission::Run,
                "已达限流窗口的 handler，其低频事件仍必须执行"
            );
            assert_eq!(
                check_admission(hot, hot_view, true),
                CallbackAdmission::Throttled { first: true },
                "同一窗口的后续高频事件才允许被丢弃"
            );
        }
    }

    /// 违规计数表的自愈：未超限不动、过期剪掉、剪完仍超限则整表重置。
    ///
    /// 为什么**不**走全局表来测：灌 128+ 条会触发整表重置，把同期并发运行的
    /// [`repeated_high_freq_violation_reaches_throttle`] 的窗口一起清掉——那是测试自己
    /// 制造的假阴性。`prune_cb_stats` 收 `&mut` 表，就地构造就地断言，确定且无副作用。
    #[test]
    fn violation_table_prunes_expired_then_resets() {
        let now = crate::common::time_compat::Instant::now();
        let aged = now
            .checked_sub(std::time::Duration::from_micros(CB_WINDOW_US as u64 + 1_000))
            .expect("窗口长度远小于 Instant 可回溯范围");
        let window = |start: crate::common::time_compat::Instant| CbWindow {
            count: CB_THROTTLE_MIN,
            start,
            notified: true,
            dropped: 1,
        };

        // ① 未超限：一条都不该被动。
        let mut fresh: CbTable = (0..4)
            .map(|i| ((format!("p_{i}"), 1u64), window(now)))
            .collect();
        assert_eq!(prune_cb_stats(&mut fresh, now), None);
        assert_eq!(fresh.len(), 4, "表长没越上限时不得动任何条目（正常限流状态要保住）");

        // ② 越限但有过期项：只剪过期的，活窗口一条不少。
        let mut mixed: CbTable = (0..CB_STATS_MAX + 10)
            .map(|i| {
                (
                    (format!("m_{i}"), 1u64),
                    window(if i < 10 { aged } else { now }),
                )
            })
            .collect();
        assert_eq!(prune_cb_stats(&mut mixed, now), None, "剪完已回到上限内，不该整表重置");
        assert_eq!(mixed.len(), CB_STATS_MAX, "过期项被剪光、活窗口保留到上限");

        // ③ 越限且一条都没过期：宁可丢状态也不无界增长，并如实回报丢了几个。
        let mut hot: CbTable = (0..CB_STATS_MAX + 10)
            .map(|i| ((format!("h_{i}"), 1u64), window(now)))
            .collect();
        assert_eq!(prune_cb_stats(&mut hot, now), Some(CB_STATS_MAX + 10));
        assert!(hot.is_empty(), "整表重置后必须为空（下一次违规重新起窗）");
    }

    /// **S7 门禁**：延迟记录器的环形缓冲与分位数计算。
    /// 无头环境无法采真机延迟，但记录器本身必须正确——真机夹具读的就是这个出口。
    #[test]
    fn latency_recorder_percentiles_and_reset() {
        // 直接测缓冲区纯逻辑（绕开 HYGUI_PERF 全局门，避免并行测试竞态）。
        let mut buf = LatencyBuffer::default();
        assert_eq!(buf.summary(), (0, 0, 0, 0, 0));
        for us in 1..=100u128 { buf.push(us); } // P50≈50、P95≈95、P99≈99、max=100
        let (n, p50, p95, p99, max) = buf.summary();
        assert_eq!(n, 100);
        assert!((49..=51).contains(&p50), "P50 应≈50，实得 {p50}");
        assert!((94..=96).contains(&p95), "P95 应≈95，实得 {p95}");
        assert!((98..=100).contains(&p99), "P99 应≈99，实得 {p99}");
        assert_eq!(max, 100);
        // 环形缓冲写满（LATENCY_SAMPLES）后覆盖最旧：样本数恒定、最新值进得来。
        for us in 101..=(LATENCY_SAMPLES as u128 + 20) { buf.push(us); }
        let (n2, _, _, _, max2) = buf.summary();
        assert_eq!(n2, LATENCY_SAMPLES, "写满后样本数应恒定为容量");
        assert_eq!(max2, LATENCY_SAMPLES as u128 + 20, "最新样本应覆盖进来");
        // reset 出口（无门控）应清空全局缓冲。
        reset_latency();
        assert_eq!(latency_summary("render").0, 0, "reset 后全局样本数归零");
    }
}
