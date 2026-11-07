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
//! `window.draw`（全量重建帧）、`callback`（DSL 事件回调链）、`callback.slow`（慢回调护栏，
//! `warn` 级、不受本门控，判据见 [`callback_slow`]）、`pump.lag`（UI 泵单轮：本轮处理耗时 + 上一轮
//! 结束后的空等时长，见 [`pump_round`]）、`pump.stall`（单轮处理耗时超阈，即泵被拖住的那一轮）、
//! `callback.reentrant`（回调里 await 了框架自己的服务，已降级为转投消息）、
//! `task.chunk.slow`（`task::chunked` 的单片太粗，让出间隔已吃掉一帧）、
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
        #[cfg(not(target_arch = "wasm32"))]
        let parsed = std::env::var("HYGUI_PERF_SLOW_CB")
            .ok()
            .and_then(|v| v.trim().parse::<u128>().ok());
        #[cfg(target_arch = "wasm32")]
        let parsed: Option<u128> = None;
        parsed.filter(|v| *v > 0).unwrap_or(SLOW_CALLBACK_US)
    })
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
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let who = libc::RUSAGE_THREAD;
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
pub fn callback_slow(handler: &str, view_id: u64, wall_us: u128, yields: usize, cpu_extra: &str) {
    if !is_blocking_slow(wall_us, yields) {
        return;
    }
    warn_mark(
        "callback.slow",
        wall_us,
        &format!("handler={},view={},yields=0{}", handler, view_id, cpu_extra),
    );
}

/// [`callback_slow`] 的判据部分（纯函数，便于单测：不碰全局、不格式化）。
pub fn is_blocking_slow(wall_us: u128, yields: usize) -> bool {
    wall_us >= slow_callback_us() && yields == 0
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
}
