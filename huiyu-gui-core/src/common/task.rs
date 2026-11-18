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
//! - [`take_all_results`] 一次性排空全部待交付结果（多行拼接，供需要「一次追平」的场景）；
//! - [`spawn_any`] / [`take_result_any`] 同上，但负载是 `Box<dyn Any + Send>`——用于回投
//!   图片、设备清单、字节流等**非文本**结果，免掉「先序列化成字符串再在 UI 侧反解」的绕路。
//!   两条 API 各用**独立队列**，混用不会因 downcast 失配而丢结果（见下）。
//! - [`run_blocking`] 回调内「算完再回来」形态的同步重活出路：native 挪去阻塞线程池，
//!   web 原地跑并告警；[`chunked`] 把长循环切成片、片间让出，[`chunked_adaptive`] 更进一步
//!   ——调用方只给时间预算，每片装几件由实测单片墙钟反推，不必猜「一件活儿多贵」。
//!   三者构成「回调不能阻塞渲染」这条契约里**唯一剩下的**「在烧 CPU」那半类的解法
//!   （详见下方「同步重活的出路」一节）。
//!
//! 队列是**进程级**的：同一可执行体内所有 [`spawn`] 共享一条队列（designer 与 example 分属
//! 不同 bin，互不干扰）。适用于「一次性操作结果回投」；高频持续流（如 logcat、设备轮询、
//! USB 热插拔计数）属域内协议，保留在应用侧自管，不走本原语。
//!
//! ## wasm（Web）：无线程，且**绝不静默**
//!
//! 本模块的 `spawn` 系在 wasm32 下**不会执行闭包**。改造前它是空函数体——调用点写了、编译过了、
//! 结果永远不来，Web 端表现为「点了没反应」，且没有任何线索，是最难查的一类跨平台缺陷。
//! 现改为：debug 构建直接 `panic!`（带闭包类型名，指向本段），release 构建记 `error!` 日志。
//! 需要跨端跑的应用用 [`supports_background_thread`] 显式分支（桌面/Android/iOS 为 `true`，
//! Web 为 `false`），Web 侧改走 `global_api` 的异步能力或分片工具；
//! 已有的调用点（designer、example/usb.rs）本就带 `cfg(not(target_arch = "wasm32"))` 门，
//! 因此本次改动不影响任何现存行为。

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

/// wasm 占位实现：无原生线程可用，**闭包不会被执行**，且绝不静默——debug 构建直接 panic，
/// release 构建记 `error!`。调用点应置于 `cfg(not(target_arch = "wasm32"))` 分支内，
/// 或先用 [`supports_background_thread`] 判定并给出 Web 端的替代路径。
#[cfg(target_arch = "wasm32")]
pub fn spawn<F>(_f: F)
where
    F: FnOnce() -> String + Send + 'static,
{
    wasm_no_thread("spawn", std::any::type_name::<F>());
}

/// 本 target 是否真的有可起的后台线程（`spawn` / `spawn_any` 是否会把活儿干掉）。
///
/// 存在理由：跨端应用需要一个**可判定**的开关，而不是「调了好像没反应」。Web 返回 `false`，
/// 调用方据此改走异步能力（`global_api` / fetch / `spawn` 的分片等价物）或明确提示不支持。
#[cfg(not(target_arch = "wasm32"))]
pub const fn supports_background_thread() -> bool {
    true
}

/// wasm（含 `wasm32-unknown-unknown` 与 `wasm32-wasip1` 之类无线程 target）恒 `false`。
#[cfg(target_arch = "wasm32")]
pub const fn supports_background_thread() -> bool {
    false
}

/// wasm 下 `spawn` 系的统一失败出口：debug 直接炸在调用点，release 留一条可 grep 的 error。
///
/// 为什么这么分：debug 里 panic 最省查找成本（栈顶就是那行错误调用）；release 不能因日志类
/// 缺陷打死用户应用，但**必须**留下痕迹——静默丢任务是本原语改造前唯一的、也是最坏的行为。
#[cfg(target_arch = "wasm32")]
fn wasm_no_thread(api: &str, closure_type: &str) {
    if cfg!(debug_assertions) {
        panic!(
            "task::{api} 在 wasm32 无后台线程可起，闭包 `{closure_type}` 未被执行；\
             请用 supports_background_thread() 分支或改走异步能力（见 common/task.rs 模块头「wasm：无线程，且绝不静默」）"
        );
    }
    tracing::error!("task::{api} 在 wasm32 不支持后台线程，闭包 `{closure_type}` 已丢弃");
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

// ==================== 类型化负载（非文本结果回投） ====================

/// [`spawn_any`] / [`take_result_any`] 的负载：任意 `Send + 'static` 值装箱。
///
/// 为什么需要它：把设备清单、图片字节、解析结果先 `format!` 成文本、再在 UI 侧反解，既是
/// 多余的序列化成本，也是错误来源（`unwrap` 失配即 panic）。文本队列保留给「状态栏一句话」
/// 这类真文本场景。
pub type Payload = Box<dyn std::any::Any + Send>;

/// 后台任务 panic 时投进类型化队列的占位负载。
///
/// 与文本队列的「占位文案入队」同理：交付**绝不静默丢失**，消费方 `downcast` 到自己预期的
/// 类型失败时应能识别本类型并把错误显示出来，而不是一直等一个永远不会来的结果。
/// `Debug` 是为了调用方能直接 `expect`/`unwrap`（`Result<_, TaskPanic>` 的 E 需 `Debug`）。
#[derive(Debug)]
pub struct TaskPanic {
    /// panic 载荷里能取到的消息（取不到时为占位说明）。
    pub message: String,
}

/// 类型化结果队列（与 [`RESULTS`] 分开的理由见模块头：混用不因 downcast 失配丢结果）。
static ANY_RESULTS: Mutex<VecDeque<Payload>> = Mutex::new(VecDeque::new());

#[cfg(not(target_arch = "wasm32"))]
fn push_payload(p: Payload) {
    if let Ok(mut q) = ANY_RESULTS.lock() {
        q.push_back(p);
    }
}

/// 从 panic 载荷里尽量取一条人类可读消息（native `spawn*`/`run_blocking` 与 wasm 版共用）。
///
/// ⚠ 参数**必须**是 `&Box<dyn Any + Send>`，不能写成 `&(dyn Any + Send)`：实测同一份载荷下
/// `panic_message(&e)`（靠 deref 协变到 `&dyn`）与 `panic_message(&*e)` 结果不同——前者
/// `downcast_ref::<&'static str>()` 恒返回 `None`，于是所有 panic 消息都退化成占位文案，
/// 界面上只显示「panic 载荷非文本」这种没用的话（本仓 `spawn_any` 的单测正是这样抓出来的）。
/// 载荷类型判定错不了的时候宁可保守：留着 Box 的这层引用，两个 downcast 分支才如实命中。
fn panic_message(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&'static str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "后台任务 panic（panic 载荷非文本，无更多信息）".to_string()
    }
}

/// 起后台线程执行 `f`，完成后把其返回的**类型化**结果投入 [`take_result_any`] 队列。
///
/// 语义与 [`spawn`] 一致（FIFO、按完成先后、panic 不致命），差别只在负载类型：
/// `f` 返回 [`Payload`]（`Box::new(你的类型)`），UI 侧 [`take_result_any`] 取出后
/// `downcast` 回原类型。wasm 下同样**不执行闭包**且明确报错（见模块头）。
#[cfg(not(target_arch = "wasm32"))]
pub fn spawn_any<F>(f: F)
where
    F: FnOnce() -> Payload + Send + 'static,
{
    std::thread::spawn(move || {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
            Ok(payload) => push_payload(payload),
            Err(e) => {
                let message = panic_message(&e);
                tracing::error!("task::spawn_any 后台任务 panic: {message}");
                push_payload(Box::new(TaskPanic { message }));
            }
        }
    });
}

/// wasm 版：不执行闭包，debug panic / release `error!`。
#[cfg(target_arch = "wasm32")]
pub fn spawn_any<F>(_f: F)
where
    F: FnOnce() -> Payload + Send + 'static,
{
    wasm_no_thread("spawn_any", std::any::type_name::<F>());
}

/// 弹出一条最早待交付的类型化结果（队空返回 `None`）。
///
/// 取出后需 `downcast`：类型不符（例如某处 panic 投了 [`TaskPanic`]）时应把消息显示出来，
/// 不要直接丢弃——丢弃等于把「后台已失败」这一事实又变回静默。
pub fn take_result_any() -> Option<Payload> {
    ANY_RESULTS.lock().ok().and_then(|mut q| q.pop_front())
}

/// 跨端「等 `ms` 毫秒」的 await 让出点（四端同形：native 走 tokio 时间驱动，
/// Web 走 `tokio_with_wasm` 的定时器，二者都由 JS/runtime 事件循环唤醒）。
///
/// 为什么在本模块里给一个 sleep：性能诊断只有两类基本动作——**等** 与 **烧**（判据见
/// [`crate::common::perf`] 模块头）。回调里 `task::sleep_ms(n).await` 是纯粹的「等」，
/// 用来验证「回调在等东西时画面仍应继续刷新」这条硬指标；写 `thread::sleep` 或自旋则是「烧」，
/// 属另一类。本函数不阻塞 UI 线程：await 点让出后，同一线程上的其它任务照常推进。
///
/// 前提：调用点必须运行在有时间驱动的运行期内（本框架的 UI 泵/回调任务都满足）。
#[cfg(not(target_arch = "wasm32"))]
pub async fn sleep_ms(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

/// wasm 版：`tokio_with_wasm` 的 `time::sleep`（基于 `setTimeout`，由 JS 事件循环唤醒）。
#[cfg(target_arch = "wasm32")]
pub async fn sleep_ms(ms: u64) {
    use tokio_with_wasm as tokio;
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

// ==================== 同步重活的出路（Phase 3） ====================
//
// 为什么必须有这一节：回调改成同线程并发任务后，「等」类慢回调已经不再冻结画面（渲染侧
// `try_lock` 让路 + 节拍继续）。但**同步烧 CPU 的活儿**（纯计算、大表解析、压缩、加解密）
// 没有任何 await 点，线程只有一条——让它算就没有人画图。这是物理边界，只有两种解法：
//
// - native（桌面/Android/iOS）：把活儿交给别的线程 → [`run_blocking`]；
// - web：JS 单线程无路可去，只能把活儿**切片**、片间让出浏览器事件循环 → [`chunked`]
//   （真并行要 Web Worker + COOP/COEP，收益与部署成本都未定，不在本期，另立 spike）。
//
// 两条 API 都用 `.await` 取回结果，所以**四端源码同形**，调用点不需要 `#[cfg]` 分支——
// 这是刻意的：把「哪个平台能挪出去」的差异收进本模块，应用层只面对同一个写法。
//
// ⚠ 共同的残留代价（务必知道再决定用哪个）：回调任务在 await 期间**仍持有本视图的
// `view_ref` 锁**（借用检查要求，见 `ui::widget_factory::lock_for_render` 的分类铁律），
// 所以慢回调所在**视图自己**的模型驱动内容在整个回调期间不会更新（同视图 FIFO 全序，
// 决策 D4）。被解放的是别的视图/窗口、UI 泵与输入处理。要连本视图一起解放，得把结果
// 改成「投回视图的消息」（[`spawn`] + 帧 tick 取回），而不是在回调里 await。

/// 让出一次「本任务的执行权」，把线程交回所在 runtime / 浏览器事件循环。
///
/// 平台语义差别（写在这里而不是藏在实现里）：
/// - native：同 runtime 内重新排队，成本近乎为零，其它任务（泵、别的视图回调）立即有机会被 poll；
/// - web：`tokio_with_wasm::task::yield_now` 走 `setTimeout(0)` → 交回浏览器事件循环，
///   rAF/输入/定时器都能插进来；代价是浏览器把嵌套 timeout 钳到 ≥4ms，故 web 上「每片一次
///   让出」的节奏下限就是 4ms/片（分片越细，总时长被这个钳位放大得越多）。
#[cfg(not(target_arch = "wasm32"))]
async fn yield_to_loop() {
    tokio::task::yield_now().await;
}

/// wasm 版让出点（见 [`yield_to_loop`] 的钳位说明）。
#[cfg(target_arch = "wasm32")]
async fn yield_to_loop() {
    use tokio_with_wasm as tokio;
    tokio::task::yield_now().await;
}

/// 把**同步重活**移出 UI 线程执行，在当前回调任务里 `await` 取回结果。
///
/// 用途判据：手里那段代码是「一口气算到底、中间没有 await」的纯计算/阻塞式调用（同步
/// `std::fs`、第三方同步 SDK、大循环）时用它；本来就异步的 IO 直接 `.await` 即可，不必绕这一圈。
///
/// 平台行为：
/// - native：`tokio::task::spawn_blocking` —— 走 runtime 的**阻塞线程池**（真 OS 线程，按需
///   起），因此 UI Runtime 换成 `current_thread`（决策 D2）之后依然可用，不需要多线程 Runtime；
///   等待期间 UI 线程完全空闲，画面照常按节拍更新；
/// - web：**无处可去**，只能原地执行 —— 画面在该视图上必然掉帧，等价于不写这层包装。
///   本函数因此在 wasm 侧打一条 `warn`（每调用一次一条）：把「在 Web 上挪不动」这件事
///   变成日志里看得见的信号，而不是让人以为加了 API 就不卡了。Web 侧请改走 [`chunked`]。
///
/// 结果语义：闭包 panic 不外抛（那会打死 UI 线程上的泵），折成
/// `Err([`TaskPanic`])` 返回；被取消（runtime 关闭）同样返回 `Err`。调用方**必须**处理
/// `Err`（显示错误文案 / 走兜底），忽略即等于把失败又变回静默。
///
/// 示例（回调内）：
/// ```ignore
/// let parsed = task::run_blocking(|| parse_huge_file(bytes)).await
///     .unwrap_or_else(|e| { self.status_label = format!("解析失败：{}", e.message); Default::default() });
/// ```
#[cfg(not(target_arch = "wasm32"))]
pub async fn run_blocking<F, T>(f: F) -> Result<T, TaskPanic>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    // 先在闭包内 catch_unwind：JoinError 只说「panic 了」却不带消息，而消息才是要显示给用户的东西。
    let joined = tokio::task::spawn_blocking(move || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
            .map_err(|e| TaskPanic { message: panic_message(&e) })
    })
    .await;
    match joined {
        Ok(result) => {
            if result.is_err() {
                tracing::warn!("task::run_blocking 后台闭包 panic（已折成 Err 返回，UI 线程未受影响）");
            }
            result
        }
        // 取消只发生在 runtime 关闭期（退出中），此时无人会看结果，但依旧不静默。
        Err(e) => {
            tracing::error!("task::run_blocking 任务未完成: {e}");
            Err(TaskPanic { message: format!("blocking 任务未完成（{e}）") })
        }
    }
}

/// wasm 版：无后台线程可挪，**原地执行**并留一条明确告警（原因见原生版文档）。
#[cfg(target_arch = "wasm32")]
pub async fn run_blocking<F, T>(f: F) -> Result<T, TaskPanic>
where
    F: FnOnce() -> T,
{
    tracing::warn!(
        "task::run_blocking 在 wasm32 无处可挪，闭包已在本线程原地执行（该视图在此期间会掉帧）；\
         Web 侧请改用 task::chunked 分片让出"
    );
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .map_err(|e| TaskPanic { message: panic_message(&e) })
}

/// 每片时长护栏的判据：单片墙钟达到这个量级，说明切片太粗，让出点之间已足够吃掉一帧。
const CHUNK_GRAIN_US: u128 = crate::common::perf::SLOW_CALLBACK_US;

/// 合作式分片：把 `total` 件活儿按每片 `per_chunk` 件推进，**片与片之间让出一次**。
///
/// 存在理由（这是 Web 侧唯一的出路）：JS 单线程，同步循环会冻结整个标签页，且没有任何
/// 框架层面的办法抢占它。能做的只有把循环改成「算一片、让出、再算一片」，让 rAF 与输入
/// 事件在片间挤进来——画面因此继续按节拍走，总时长则因为让出开销而变长（见 [`yield_to_loop`]
/// 的 4ms 钳位）。native 同样适用（让出近乎零成本），故四端一个写法。
///
/// 参数：`total` 总件数；`per_chunk` 每片件数（`0` 视作 `1`，由调用方按「一片最多愿意花
/// 多少时间」倒推）；`work(start..end)` 在**当前片区间**内做同步处理。
///
/// 为什么按**件数**切而不是按计划原文的「每片预算微秒数」：同步代码不可中途抢占，
/// 框架无法在「跑到一半」时把它停下来——预算只能在片结束后检查，于是要么切得比预算细
/// （那预算就是多余的复杂度），要么发现超预算时已经卡完这一帧。按件数切让**调用方**决定
/// 粒度（它才知道单件多贵），框架负责把粒度是否合适**量出来**：单片墙钟 ≥
/// [`CHUNK_GRAIN_US`] 时打一条 `perf|task.chunk.slow`（warn 级、默认可见），照它调小
/// `per_chunk` 即可。
///
/// 让出点的另一层意义：分片期间视图锁仍被本回调持有（见本节开头 ⚠），故 `chunked` 保证的是
/// 「泵活着、别的视图/窗口活着、本视图的组件级动画活着」，不是「本视图的模型字段在动」。
pub async fn chunked<F>(total: usize, per_chunk: usize, mut work: F)
where
    F: FnMut(std::ops::Range<usize>),
{
    let per = per_chunk.max(1);
    let mut start = 0usize;
    while start < total {
        let end = (start + per).min(total);
        // 让出发生在**上一片之后**，故首次循环不先让（否则空等一轮）。
        if start > 0 {
            yield_to_loop().await;
        }
        let chunk_start = crate::common::time_compat::Instant::now();
        work(start..end);
        let chunk_us = chunk_start.elapsed().as_micros();
        if chunk_us >= CHUNK_GRAIN_US {
            crate::common::perf::warn_mark(
                "task.chunk.slow",
                chunk_us,
                &format!("range={start}..{end},total={total},per_chunk={per}"),
            );
        }
        start = end;
    }
}

/// 自适应分片：每片**装多少件由上一片活了多少时间**反推，调用方只给时间预算。
///
/// 存在理由：[`chunked`] 的 `per_chunk` 要调用方自己猜——而「一件活儿多贵」往往正是调用方
/// 事先不知道的东西（首次解析大表、字体重排、图片解码，价差可达百倍）。猜大的后果是片本身
/// 就吃掉一帧（`task.chunk.slow` 报不完，画面已在卡）；猜小的后果是让出点密到开销反噬。
/// 本函数从 `per_chunk = 1` 起步（最少风险），按实测单片墙钟调整：
///
/// - 单片 ≤ 预算的一半 ⇒ 件数翻倍（尽快逼近预算，避免一片一件跑上万次）；
/// - 单片 > 预算 ⇒ 件数减半，已到 1 件时不再切——此时问题不在分片粒度，而在「单件本身就
///   超过预算」，只能改 [`run_blocking`] 或拆算法，故按 `task.chunk.slow` 带
///   `single_item=1` 如实点名。
///
/// 让出语义与 [`chunked`] 逐字相同（片间 `yield_to_loop`，首片不先让），故它**不是**
/// 「更快的 chunked」，而是「不必猜粒度的 chunked」。
pub async fn chunked_adaptive<F>(total: usize, budget_us: u128, mut work: F)
where
    F: FnMut(std::ops::Range<usize>),
{
    let budget = budget_us.max(1);
    // 初始粒度 1：宁可多让几次，也不先赌一个可能吃掉整帧的片。
    let mut per = 1usize;
    let mut start = 0usize;
    while start < total {
        let end = (start + per).min(total);
        if start > 0 {
            yield_to_loop().await;
        }
        let chunk_start = crate::common::time_compat::Instant::now();
        work(start..end);
        let chunk_us = chunk_start.elapsed().as_micros();
        if chunk_us > budget {
            if per == 1 {
                crate::common::perf::warn_mark(
                    "task.chunk.slow",
                    chunk_us,
                    &format!(
                        "range={start}..{end},total={total},per_chunk=1,budget={budget}us,single_item=1"
                    ),
                );
            } else {
                per = (per / 2).max(1);
            }
        } else if chunk_us.saturating_mul(2) <= budget {
            // 额度还富余：翻倍探底（上限 total，免得空转）。
            per = per.saturating_mul(2).min(total.max(1));
        }
        start = end;
    }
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

    /// 类型化负载：原样取回结构体（不经文本往返），且 panic 投的是 [`TaskPanic`] 而非「永远不来」。
    #[test]
    fn spawn_any_delivers_typed_payload_and_panic_marker() {
        #[derive(Eq, PartialEq, Debug)]
        struct Report {
            ok: bool,
            bytes: Vec<u8>,
        }

        spawn_any(|| Box::new(Report { ok: true, bytes: vec![1, 2, 3] }) as Payload);
        let got = wait_for_payload(|p| p.downcast_ref::<Report>() == Some(&Report { ok: true, bytes: vec![1, 2, 3] }));
        assert!(got.is_some(), "类型化结果应能 downcast 回原类型");

        // panic 分支：队列里必须出现 TaskPanic，消费方据此报错，而不是干等。
        spawn_any(|| panic!("typed boom"));
        let got = wait_for_payload(|p| {
            p.downcast_ref::<TaskPanic>()
                .is_some_and(|t| t.message.contains("typed boom"))
        });
        assert!(got.is_some(), "panic 应投 TaskPanic 占位负载");
    }

    /// 轮询类型化队列直到 `pred` 命中（命中时结果已被弹出消费；超时返回 `None`）。
    fn wait_for_payload(pred: impl Fn(&Payload) -> bool) -> Option<Payload> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(2) {
            if let Some(p) = take_result_any() {
                if pred(&p) {
                    return Some(p);
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }

    /// 本 target 有线程：`supports_background_thread` 必须为真（wasm 下本模块不参与测试编译）。
    #[test]
    fn background_thread_is_supported_on_native() {
        assert!(supports_background_thread());
    }

    /// `run_blocking`：结果从阻塞线程池回到 await 点；闭包 panic 折成 `Err`，不外抛、不静默。
    #[tokio::test]
    async fn run_blocking_returns_value_and_captures_panic() {
        let v = run_blocking(|| 40u32 + 2).await.expect("正常结果应回到 await 点");
        assert_eq!(v, 42);

        let err = run_blocking(|| -> u32 { panic!("blocking boom") })
            .await
            .expect_err("panic 必须折成 Err，否则会打死 UI 线程上的泵");
        assert!(err.message.contains("blocking boom"), "panic 消息应可显示: {}", err.message);
    }

    /// `chunked` 的两条硬性质：区间**不重不漏**地覆盖全体；片间**确实让出**（否则分片等于没分）。
    #[tokio::test]
    async fn chunked_covers_all_items_and_yields_between_chunks() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Mutex};

        // 另一个任务：一直在「让出 → 计数」循环。只有 chunked 真的让出过，它才会被 poll 到。
        let other_turns = Arc::new(AtomicUsize::new(0));
        let turns = other_turns.clone();
        tokio::spawn(async move {
            for _ in 0..64 {
                yield_to_loop().await;
                turns.fetch_add(1, Ordering::Relaxed);
            }
        });

        let done = Arc::new(Mutex::new(Vec::<usize>::new()));
        let sink = done.clone();
        chunked(10, 3, |range| sink.lock().unwrap().extend(range)).await;
        assert_eq!(*done.lock().unwrap(), (0..10).collect::<Vec<_>>(), "分片必须不重不漏");

        assert!(
            other_turns.load(Ordering::Relaxed) > 0,
            "片与片之间必须让出执行权（否则画面依然被整段占住）"
        );
    }

    /// 边界：`total = 0` 一次都不进片；`per_chunk = 0` 视作 `1`（不可除零、也不可整段吞下）。
    #[tokio::test]
    async fn chunked_handles_empty_and_zero_grain() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;

        let calls = Arc::new(AtomicUsize::new(0));
        let c = calls.clone();
        chunked(0, 4, move |_| {
            c.fetch_add(1, Ordering::Relaxed);
        })
        .await;
        assert_eq!(calls.load(Ordering::Relaxed), 0, "total=0 不应执行任何一片");

        let c = calls.clone();
        chunked(3, 0, move |_| {
            c.fetch_add(1, Ordering::Relaxed);
        })
        .await;
        assert_eq!(calls.load(Ordering::Relaxed), 3, "per_chunk=0 应退化为每片一件");
    }

    /// 自适应分片的三条硬性质：区间不重不漏、片间确实让出、件数会随实测耗时长上去。
    ///
    /// 第三条是本函数相对 [`chunked`] 的全部价值：预算宽裕时必须把 `per` 涨起来，否则
    /// 「一片一件」也能自称分片，实际上让出点密到开销反噬（且大循环要跑上万轮）。
    #[tokio::test]
    async fn chunked_adaptive_covers_yields_and_grows_grain() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Arc, Mutex};

        let other_turns = Arc::new(AtomicUsize::new(0));
        let turns = other_turns.clone();
        tokio::spawn(async move {
            for _ in 0..64 {
                yield_to_loop().await;
                turns.fetch_add(1, Ordering::Relaxed);
            }
        });

        let slices = Arc::new(AtomicUsize::new(0));
        let done = Arc::new(Mutex::new(Vec::<usize>::new()));
        let (s, d) = (slices.clone(), done.clone());
        // 预算给得极宽（10ms）而活儿近乎零成本 ⇒ 粒度必须一路翻倍，片数远小于件数。
        chunked_adaptive(256, 10_000, move |range| {
            s.fetch_add(1, Ordering::Relaxed);
            d.lock().unwrap().extend(range);
        })
        .await;

        assert_eq!(*done.lock().unwrap(), (0..256).collect::<Vec<_>>(), "分片必须不重不漏");
        assert!(other_turns.load(Ordering::Relaxed) > 0, "片间必须让出执行权");
        assert!(
            slices.load(Ordering::Relaxed) < 32,
            "预算宽裕时必须攒片（实际片数 {}），否则分片只剩让出开销",
            slices.load(Ordering::Relaxed)
        );
    }

    /// 单片就超预算时**不得**再切细：粒度停在 1，且不丢掉任何一件（真问题在单件成本，
    /// 不在分片粒度，只能改 run_blocking / 拆算法——日志已按 single_item=1 点名）。
    #[tokio::test]
    async fn chunked_adaptive_keeps_single_item_when_over_budget() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;

        let calls = Arc::new(AtomicUsize::new(0));
        let c = calls.clone();
        // 每件都烧 1ms，预算只有 1us ⇒ 片不可能再细，只能一片一件跑完。
        chunked_adaptive(4, 1, move |range| {
            c.fetch_add(range.len(), Ordering::Relaxed);
            std::thread::sleep(std::time::Duration::from_millis(1));
        })
        .await;
        assert_eq!(calls.load(Ordering::Relaxed), 4, "超预算不得吞件、也不得死循环");

        // 边界：total = 0 一片都不跑。
        let calls = Arc::new(AtomicUsize::new(0));
        let c = calls.clone();
        chunked_adaptive(0, 1_000, move |_| {
            c.fetch_add(1, Ordering::Relaxed);
        })
        .await;
        assert_eq!(calls.load(Ordering::Relaxed), 0, "total=0 时不应执行任何一片");
    }
}
