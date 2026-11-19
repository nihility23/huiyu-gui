//! 回调压力夹具（callback stress）——「回调不阻塞 UI 渲染」的四端统一验收页。
//!
//! 存在理由：这条指标横跨四个平台、又分「等」与「烧」两种病因，光看代码改没改完是无法验收的。
//! 本页把两类病因与两条出路做成六个可点的按钮，并当场显示**回调体自己的墙钟与 CPU 占比**
//! （判据出处见 [`core::common::perf`] 模块头）。
//!
//! ## 「画面有没有被冻住」怎么读（Phase 2 之后口径变过，务必按这里判）
//!
//! 主证据是顶栏那个 **Loading 转环**：它由渲染管线逐帧自转
//! （`WidgetRegistry::tick_loading_widgets` 每帧把自己登记进脏集合），既不取视图模型、
//! 也不排回调队列 —— **它转 = 帧还在按节拍提交**。配合 `HYGUI_PERF=1` 下的
//! `perf|render.incr` 连续、`perf|pump.lag` 的处理耗时仍小，即硬指标达成。
//!
//! 而「帧 #N / 帧间隔」这一组读数**不再**是「画面冻没冻」的证据：帧心跳 `on_tick` 本身也是
//! **本视图**的回调，决策 D4 要求同视图回调全序排队、至多一个在途，所以只要有一个慢回调在跑，
//! 心跳就只能等它结束 —— `worst_gap_ms` 现在量的是「本视图回调链的排队延迟」。
//! 这不是回归（改造前它停住的原因是整条泵被 inline await 占死，四端一起瘫；现在停住的只有
//! 这一个视图，泵、别的视图、别的窗口都活着）。区分两者的办法就是看 Loading 与 `render.skip`。
//!
//! 各按钮的期望（改造前后对照）：
//! - `cb_await`（① 等 300ms）：改造前泵 inline await 整个回调 → 全应用停 300ms；
//!   Phase 2 后泵立刻回到 `recv()`，Loading 照常转。
//! - `cb_burn`（② 忙等 200ms）：不可抢占，四端都掉帧，并应自动留下一条 `perf|callback.slow`
//!   （判据 = 墙钟超阈 **且** 回调体一次都没让出）；它存在的意义就是把 ⑤⑥ 的必要性量出来。
//! - `cb_reentrant`（③ 回调内 `await sync_view_data`）：改造前**永久自锁**（回调持着本视图
//!   `view_ref` 异步锁，再 await 同一把锁即永远 park，需重启进程）；Phase 3 降级为
//!   「转投消息、下帧生效」后应立刻返回。
//! - `cb_counter`（④ 计数 + 变长睡）：同视图两次回调必须**全序且不丢不重**——读数应恒为
//!   `1,2,3,…`，出现重复或跳号即说明并发化过头了（见决策 D4）。
//! - `cb_blocking`（⑤ 忙等改 `task::run_blocking`）：native 把同一段忙等挪进 blocking 线程池
//!   → UI 线程空闲、Loading 不顿；**Web 无处可挪**，原地执行并留一条 warn（物理边界，
//!   [`core::common::task`] 模块头已声明不在此承诺）。
//! - `cb_chunked`（⑥ `task::chunked` 分片）：同样的总活儿切成 50 片、片间让出，
//!   总时长不降反升（web 上让出被浏览器钳到 ≥4ms/片），但每一片之间画面都能插进来 ——
//!   这是 Web 侧对付「在烧」的唯一手段。单片若粗到吃掉一帧，会自己报
//!   `perf|task.chunk.slow`，照它调小每片件数即可。
//! - `cb_burn_adaptive`（⑬，M72·G2）：与 ② **同一份活儿**，但改 [`task::chunked_adaptive`]——
//!   调用方只给「单片该多久」（[`ADAPTIVE_BUDGET_US`]），一片装几件由实测单片墙钟反推。
//!   与 ② 成对点：② 必留一条 `callback.stall_scale`（error，单次即报、不等累计、不靠看门狗），
//!   ⑬ 同一份活儿**不应再出现**（每片都让出过）。
//!
//! M23·G8-B 之后追加的五个按钮（**两段式：把长回调移出 UI 线程的框架通道**）：
//! - `cb_task`（⑦ Auto）/ `cb_task_never`（⑧ Never）：同样 200ms 的忙等改走
//!   [`background_task::Task`](huiyu_gui::core::app::background_task::Task) —— UI 段只登记 + 起活儿
//!   并**立即返回**（它的墙钟就在结论里，期望 µs 量级），后台段算，done 段作为普通回调写回。
//!   与 ⑤ 的差别是本期验收点：⑤ 的回调体全程 `await` 在 `run_blocking` 上，本视图被同视图
//!   FIFO 占住；⑦⑧ 期间心跳照跑。`Auto`/`Never` 两档的差 = done 收尾要不要做一次全量回灌。
//! - `cb_task_flood`（⑨ Never）/ `cb_task_flood_auto`（⑩ Auto）：帧心跳每帧发起一条任务、
//!   共 480 帧（本机实测约 15.8s，帧节拍约 30Hz）、`in_flight=1` + `TaskPolicy::Latest`。⑩ 是**故意的证伪组**：
//!   若它明显比 ⑨ 贵，说明 `SyncMode::Auto` 对「每帧一条」仍太贵，默认档得改成 `Never`。
//!   后台段用 `sleep` 而非忙等（480 个 200ms 忙等并发会把机器烧穿，而本期要量的是回投与收尾）。
//! - `cb_task_stale`（⑪）：起 200ms 任务后**立刻**原地返回首页，验视图注销时 `forget` 是否
//!   真把在途归属摘干净。只应看到两条 warn（注销清理 + 结果无人认领），
//!   出现 `Unhandled callback` 或对已注销视图 dispatch 就是挂钩失效。
//!
//! M71·H31（advice §34）之后追加的按钮：
//! - `cb_panic`（⑫）：回调体让出 120ms（让心跳排进本视图队列）后 **故意 panic**，验在途兜底
//!   [`InflightGuard`](huiyu_gui::core::app::callback_pump) 在真端是否既收回 `inflight` 标记、
//!   又补起一个排水任务把队列跑完（无头门禁只走到「无 TaskOps 槽位 ⇒ 反认领」那半边）。
//!   期望：一条 `handler=cb_panic 停在 phase=in-callback` 的 error + 后续 `on_tick` 照常 +
//!   本视图此后仍可点；进程不退出（tokio 逐任务隔离 panic）。取证腿见该脚本 leg D。
//!
//! M79（在途 await 的抢占式取消）追加的按钮：
//! - `cb_never`（⑭）：先同步忙等（`cb-hang` 档 3s）把 UI 线程按住、逼看门狗判死，
//!   随后 park。判读：`callback.deadlock` →
//!   `perf|callback.cancel|…;handler=cb_never;phase=cancelled;was=in-callback` → 再点 ① 1s 内返回。
//!   反向对照：`HYGUI_CB_CANCEL_ON_STALL=0` 时只有 deadlock、没有 cancel，本视图此后再不响应
//!   回调（正是 M79 之前「只能报警、只能重启」的现场）。取证腿见 `scripts/verify_cb_cancel.ps1`。
//!   **默认档（未开 `cb-hang`）不制造死现场**：默认判死阈值 18s 在这档永远到不了，
//!   故 park 改成 20s 有界占用（[`NEVER_PARK_MS`]），到点自行返回——否则人手误点一下就把本页弄死。
//!
//! M84（主线程阶段归因）追加的按钮：
//! - `cb_render_hang`（⑮）：**回调全程不干活**，只请求「下一次主线程增量渲染先同步忙等」
//!   [`RENDER_HANG_MS`]。这是本页唯一一条能制造 D2「渲染卡死」现场的路径：回调侧再慢也只是
//!   「泵/回调停摆」，而这条会让泵心跳照常推进、主线程却停在 `incremental-render`。
//!   判读：`callback.deadlock` 行的 `main=incremental-render;main_held=…` + 措辞为「渲染停摆」，
//!   且工件/dump 头部同一行读数。`HYGUI_CB_SAMPLE_MS=100` 时检测延迟相应下降。
//!   ⚠ 仅 debug 构建有动作（release 编译为空），且一次性的——不会污染后续帧。
//!
//! M81（回调内的协作式取消）追加的按钮：
//! - `cb_cancel_scope`（⑰）：回调体里给自己挂一条**超时预算**（[`SCOPE_BUDGET_MS`]），却去 await
//!   一段明显更长的活儿（[`SCOPE_WORK_MS`]）。到点 ⇒ 令牌置位 ⇒ `run_view_queue` 的 `select!`
//!   取消分支胜出 ⇒ **丢弃本轮 future**：`CancelScope` 的闭包因此被执行（写一条审计进
//!   [`CallbackStress::audit`]），而 park 之后的状态条/结论区写入永远不会发生。再点一次则从
//!   `handle.last_phase()` / `rounds()` 回读到上一轮的现场（G5）。
//!   与 ⑭ 的分工是刻意的：⑭ 靠**看门狗判死**（默认档 18s 阈值够不到，要 `cb-hang`），
//!   本按钮靠**业务预算**，默认档就能点、四端（含 Web）走同一条等待侧代码。
//!
//! ⚠ done 段（`cb_task_done` / `cb_task_flood_done`）**不在 DSL 里挂载**：回投按发起时记下的
//! handler 名直接构造回调，不查事件路由表。M23·G8-C 交付了宏生成 handler 名编译期常量
//! （`Self::HANDLER_CB_TASK_DONE` 等），Rust 侧 `Task::done()` 已改用常量（拼错即编译失败）。

use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use huiyu_gui::core::app::background_task::{SyncMode, Task, TaskOutcome, TaskPolicy};
use huiyu_gui::core::app::cancellation::{current_cancel_handle, CancelScope};
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::common::perf;
use huiyu_gui::core::common::task;
use huiyu_gui::core::common::time_compat::Instant;
use huiyu_gui::core::event::Event;
use huiyu_gui::core::ui::WidgetFactory;
use huiyu_gui::huiyu_gui_macros::view;

/// `cb_await` 的等待时长（ms）：明显大于一帧（33ms），又不必真去做 IO 才具备可重复性。
const AWAIT_MS: u64 = 300;
/// `cb_burn` 的忙等时长（ms）：与「等」那侧同量级，两条读数才可直接对比。
const BURN_MS: u64 = 200;
/// `cb_burn` 实际忙等时长：`cb-hang` 验证 feature 下拉长到 3s，让三端都能稳定跨过
/// 看门狗判死阈值（默认 18s 对移动端不现实，故同时压低阈值）。发布产物恒为 `BURN_MS`。
#[cfg(feature = "cb-hang")]
const BURN_ACTIVE_MS: u64 = 3_000;
#[cfg(not(feature = "cb-hang"))]
const BURN_ACTIVE_MS: u64 = BURN_MS;
/// `order_text` 最多列出的序号个数（再多会撑爆一屏，且判读只需要前几十个）。
const ORDER_MAX: usize = 40;
/// `cb_chunked` 的总件数：**1 件 = 1ms 忙等**，故活儿总量与 ②⑤ 同为 200ms，三者可直接对比。
const CHUNK_TOTAL: usize = 200;
/// `cb_chunked` 每片件数：4 件 ≈ 4ms 一片，明显小于一帧（33ms）——这样「片间让出」才有意义
/// （片本身粗过一帧时，让出点之间已经卡完一帧，读数会退化成 ②）。
const CHUNK_PER: usize = 4;
/// `cb_burn_adaptive` 的时间预算（us）：**只给单片该多久**，一片装几件由实测反推
/// （[`task::chunked_adaptive`]）。8ms ≈ 半帧：既留够让出点，又不至于让让出本身把总时长
/// 拖长一个量级（web 上每次让出被钳到 ≥4ms）。
const ADAPTIVE_BUDGET_US: u128 = 8_000;
/// 洪水持续帧数：**480 帧**，与 G8-A 之前的参照读数（479 次泵轮次）同一量级，
/// 两者才可直接对比（补测项 ③）。
///
/// ⚠ **时长不是 8s**：设计原文按 60Hz 估的是 8s，而本机（Retina 软渲）实测帧节拍约 30Hz，
/// 480 帧实际跑了 **15.8s**（真机 `flood_never`：首末 `task.inflight` 间隔）。所以本页控制的是
/// 「发起条数」而不是「秒数」——按条数判读才跨机器可比，按秒数判读会随帧率漂。
const FLOOD_TICKS: usize = 480;
/// 洪水单条后台任务的时长（ms）：12ms 小于一帧（本机实测帧节拍约 30Hz ⇒ 帧间隔约 33ms），
/// 于是绝大多数任务能在下一个发起点之前算完 → 正常交付为主、偶发被取代（真机读数：
/// `flood_never` 交付 447 / 取代 33，`flood_auto` 交付 422 / 取代 58）。
///
/// ⚠ 这里用 `sleep` 而不是忙等，是**刻意的**：洪水要量的是「480 条 done 回投对泵与收尾的压力」
/// （记账、排队、回灌），CPU 能不能挪出去已由 ⑦ 与 ②⑤⑥ 对照证明；480 个 200ms 忙等并发
/// 会把机器烧穿，读数也就失去意义。
///
/// ⚠ 因此 **Web 上 ⑨⑩ 两个按钮不要点**：wasm 没有后台线程 ⇒ 走「就地执行」退化路径，而
/// `std::thread::sleep` 在 wasm32-unknown-unknown 上直接 panic。Web 侧的让出成本由 ⑥ 覆盖，
/// 洪水这一档只在 native 三端测。
const FLOOD_WORK_MS: u64 = 12;
/// `cb_panic` 在炸之前先让出多久（ms）：**必须大于几帧**，否则本视图队列里还没有第二条回调，
/// `finish_task_in` 返回 `pending=0`，那条「补起一个排水任务」的分支根本走不到（详见 [`cb_panic`]）。
///
/// [`cb_panic`]: CallbackStress::cb_panic
const PANIC_AFTER_MS: u64 = 120;
/// `cb_never` 在 park 之前先把 UI 线程按住多久（ms）。
///
/// 这个值必须**≥ 看门狗判死阈值**，否则取消根本不会发生：看门狗看的是**泵心跳是否静止**，
/// 而本页的 `on_tick` 每帧都会产生泵轮次——不论回调怎么 await，只要线程还能让出，
/// 心跳就在推进。只有真把线程按住，静止计时才会走到阈值。
///
/// `cb-hang` 取证档取 3000ms > 阈值 1500ms（同 [`BURN_ACTIVE_MS`] 的取法）；
/// 默认档留 1200ms：默认判死阈值是 `stall_callback_ms() × 6` = 18s，这点忙等本来就不会触发取消，
/// 它的作用只是让人手点下去时看得出「UI 真被按住了一秒多」。
#[cfg(feature = "cb-hang")]
const NEVER_BLOCK_MS: u64 = 3_000;
#[cfg(not(feature = "cb-hang"))]
const NEVER_BLOCK_MS: u64 = 1_200;

/// `cb_never` park 的时长上限（ms）：**0 = 真·永不返回**，只能靠取消叫醒。
///
/// 只有 `cb-hang` 取证档可以给 0（它的忙等已把心跳按住，看门狗必然判死并取消）。
/// 默认档若也给 0，就是「人手误点一下 ⇒ 该视图永久卡死、只能重启」：判死阈值 18s 在这档
/// 根本到不了，取消永远不会发生。故默认档改为 20s 有界占用——过了就自行返回，视图自己恢复。
#[cfg(feature = "cb-hang")]
const NEVER_PARK_MS: u64 = 0;
#[cfg(not(feature = "cb-hang"))]
const NEVER_PARK_MS: u64 = 20_000;

/// ⑮ 渲染取证：请求下一次**主线程增量渲染**先同步忙等多久（ms）。
///
/// 取值的理由与 [`NEVER_BLOCK_MS`] 同构——必须够到渲染档的判死阈值才有读数：
/// - `cb-hang` 档把 `HYGUI_CB_DEADLOCK_MS` 压到 1500ms，而渲染档阈值
///   `HYGUI_RENDER_DEADLOCK_MS` 缺省沿用同一值 ⇒ 取 3000ms（稳定超阈）；
/// - 默认档阈值 18s，取 600ms：**不判死**（不制造死现场），只让人手点下去时看得出
///   「主线程真的被按在渲染上」；想看告警再自行给 `HYGUI_RENDER_DEADLOCK_MS`。
#[cfg(feature = "cb-hang")]
const RENDER_HANG_MS: u64 = 3_000;
#[cfg(not(feature = "cb-hang"))]
const RENDER_HANG_MS: u64 = 600;

/// ⑯ 取消演示：后台段干活时长（ms）与取消时点（ms）。
///
/// 两者差值要够大（3s vs 300ms），否则后台段早已跑完，“取消”只会拿到 `false`（幂等，
/// 但看不到 `TaskCancelled` 回投）——那反而是“已完成的取消不产生副作用”的正面读数，
/// 两个结果都在协议内，读数差别见 `cb_task_cancel` 的状态条。
const CANCEL_WORK_MS: u64 = 3_000;
const CANCEL_AFTER_MS: u64 = 300;

/// ⑰ 取消预算演示（M81·G4/G6）：本轮的**超时预算**与一段故意超出它的活儿（ms）。
///
/// 两者的差值就是这条演示本身：预算先到点 ⇒ 令牌置位 ⇒ 本轮在 park 处被丢弃。
/// 取「预算 300ms / 活儿 2s」而不是反过来，是为了让人手点下去就能看见 G4 的全部三个后果
/// （闭包执行、park 之后的写入不发生、下一轮回读到现场）；若预算长于活儿，本轮正常跑完并
/// **自动撤预算**，那条路径只能靠常驻门禁
/// `cancel_scope_deadline_is_withdrawn_on_normal_completion_and_only_by_value` 看。
///
/// 300ms 这个量级也是刻意的：它与 ① 的 [`AWAIT_MS`] 同档，人手能在状态条上看出「停在上一句」，
/// 又远短于任何一档看门狗阈值 ⇒ 读数里出现的取消**只可能**来自本按钮挂的预算，不掺别的原因。
const SCOPE_BUDGET_MS: u64 = 300;
const SCOPE_WORK_MS: u64 = 2_000;

/// 回调压力夹具视图模型。
///
/// 绑定字段全是 `String`/`usize`：既要能被 DSL `{{}}` 绑定，又要满足 `#[view]` 宏为每个
/// **参与绑定的**字段生成 `parse()`/`to_string()` 臂的要求。唯一放不进的基准时刻改由
/// `#[state]` 字段承载（Phase 4 / 决策 D5：标了该属性的字段被 8 处臂生成器整体跳过，
/// 于是非 `FromStr + Display` 的类型也能留在视图实例上）。
#[view("ui/ac/callback_stress.ui")]
pub struct CallbackStress {
    /// 心跳计数（每次 `on_tick` 回调 +1；慢回调期间会停住 —— 口径见模块头）
    pub ticks: usize,
    /// 上一次 tick 距基准的毫秒数（用于算回调链间隔）
    pub last_tick_ms: usize,
    /// 本视图两次心跳回调之间的间隔（ms）
    pub gap_ms: usize,
    /// 本次会话内的**峰值**回调链间隔（ms）：量的是「本视图排在慢回调后面的延迟」，
    /// 不是全局掉帧（后者看 Loading 与 `perf|render.incr`）
    pub worst_gap_ms: usize,
    /// 顶栏左侧：心跳计数读数
    pub tick_text: String,
    /// 顶栏右侧：回调链间隔 + 峰值读数
    pub gap_text: String,
    /// 结论区：最近一次回调的「墙钟 + CPU 占比 + 分类」
    pub result_text: String,
    /// 结论区下方：本平台能力口径（后台线程是否可用 / CPU 口径）
    pub env_text: String,
    /// 顺序断言区：已完成次数
    pub clicks: usize,
    /// 顺序断言区：`已完成 N 次` 文本
    pub clicks_text: String,
    /// 顺序断言区：完成的序号串（期望恒为 `1,2,3,…`）
    pub order_text: String,
    /// 两段式/洪水区读数：本轮洪水的「发起 / 已交付 / 异常 / 剩余」汇总
    pub flood_text: String,
    /// 洪水剩余帧数（`cb_task_flood*` 置位，`on_tick` 每帧递减；0 = 未在洪水）
    pub flood_left: usize,
    /// 洪水已发起的后台任务条数
    pub flood_sent: usize,
    /// 洪水 done 段真正 `take` 到结果的条数
    pub flood_taken: usize,
    /// 洪水 done 段的非 `Done` 分类计数（`Stale`/`Failed`/`TypeMismatch`）
    ///
    /// 期望接近 0：`in_flight=1` 下每帧一条，若后台段快于一帧则正常交付，
    /// 偶发被取代的结果**不会**产生 done 回调（`deliver` 走「无人认领」分支），所以这里
    /// 若持续上涨，说明回投口径有问题，而不是策略在起作用。
    pub flood_abnormal: usize,
    /// 底部状态条
    pub status_label: String,

    /// 帧间隔的基准时刻（首次 tick 时惰性建立，故第一帧间隔恒为 0，不把启动耗时算进峰值）。
    ///
    /// `#[state]`：`Instant` 既没有可对偶的 DSL 文本，也不满足宏旧要求的
    /// `FromStr + Display`，改造前只能放进 `static OnceLock`（跨视图实例共用一个基准，
    /// 重新进入本页也不会复位，峰值读数会被上一轮的尾巴污染）。标了 `#[state]` 后
    /// 它回到实例字段上且被全部绑定臂跳过。
    #[state]
    pub tick_base: OnceLock<Instant>,

    /// 两段式 UI 段的发起时刻：done 段用它算「发起 → 结果写回」的总墙钟，与 ②⑤⑥ 的
    /// 回调体墙钟同口径可比（`#[state]`：`Option<Instant>` 同样无 DSL 文本可对偶）。
    #[state]
    pub task_start: Option<Instant>,
    /// 最近一次两段式发起的按钮标签，随 done 段一起打进 `result_text`
    /// （done 段只拿到 `event`，带不出别的上下文，故存在本视图实例上）。
    #[state]
    pub task_origin: String,
    /// 洪水收尾是否走 [`SyncMode::Auto`]（true = ⑩，故意让每条 done 都做一次全量回灌）。
    /// 用布尔而非直接存枚举，是为了让这个 `#[state]` 字段有 `Default`。
    #[state]
    pub flood_sync_auto: bool,
    /// ⑰ 的审计行：由 `CancelScope` 的清理闭包写入（M81·G4/G6）。
    ///
    /// 为什么必须是进程侧的 `Arc<Mutex<…>>` 而不是 `self` 上的一个 `String` 字段：清理闭包跑在
    /// **本轮 future 被 drop 的那一刻**，那里拿不到 `&mut self`（视图锁的正主还在手上，硬拿就是
    /// advice §34 那一类自锁）。`#[state]` 让宏跳过全部绑定臂（`Vec<String>` 既无 `FromStr`
    /// 也无 `Display`），读数则由 ⑰ 自己折进 `result_text` 呈现。
    #[state]
    pub audit: Arc<Mutex<Vec<String>>>,
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CallbackStress {
    /// 「← 返回首页」：根为 VLayout（非 Window），原地替换回启动中心。
    #[callback]
    async fn goto_examples_home(&mut self) {
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// 帧心跳：只读时间、写几个字符串字段，**不做任何系统调用**。
    ///
    /// 这个回调本身就是「回调链有没有被拖住」的探针：改造前 UI 泵被别的回调 inline 占住时
    /// 这里根本不会被调到；改造后它与其它回调同走一条 FIFO，于是它测的是**同视图排队延迟**
    /// （模块头「读数口径」）。画面冻没冻请看向旁边的 Loading 转环。
    ///
    /// 第二个职责：`flood_left > 0` 时它兼任**洪水的发起点**（⑨⑩）——每帧一条后台任务，
    /// 这才是「每帧一条、连续几百帧」的可复现形态（人手连点做不到这个节拍，设计原文按 60Hz
    /// 估的 8s 在本机实测约 15.8s，见 [`FLOOD_TICKS`] 的说明）。多出来的成本是
    /// 每帧一次 `Task::start`（µs 量级的登记 + 投递），不改变本回调「不占 CPU」的口径。
    #[callback]
    async fn on_tick(&mut self, event: &Event) {
        let now_ms = self.elapsed_ms();
        // 首次 tick 时 last_tick_ms 与基准同时建立，间隔自然为 0。
        self.gap_ms = now_ms.saturating_sub(self.last_tick_ms);
        self.last_tick_ms = now_ms;
        self.ticks += 1;
        if self.gap_ms > self.worst_gap_ms {
            self.worst_gap_ms = self.gap_ms;
        }
        self.tick_text = format!("心跳 #{}", self.ticks);
        self.gap_text = format!(
            "回调链间隔 {}ms · 峰值 {}ms（慢回调期间必涨，非掉帧判据）",
            self.gap_ms, self.worst_gap_ms
        );
        if self.env_text.is_empty() {
            self.env_text = format!(
                "本 target：后台线程可用={} · 线程 CPU 口径={} · 慢回调阈值={}ms（HYGUI_PERF_SLOW_CB 可改）",
                task::supports_background_thread(),
                perf::cpu_scope(),
                perf::slow_callback_us() / 1000
            );
        }
        if self.flood_left > 0 {
            self.flood_left -= 1;
            self.flood_sent += 1;
            let seq = self.flood_sent;
            let sync = if self.flood_sync_auto { SyncMode::Auto } else { SyncMode::Never };
            Task::of(event)
                .done(Self::HANDLER_CB_TASK_FLOOD_DONE)
                .policy(TaskPolicy::Latest)
                .in_flight(1)
                .sync(sync)
                .start(move || {
                    std::thread::sleep(Duration::from_millis(FLOOD_WORK_MS));
                    seq
                });
            self.flood_text = if self.flood_left == 0 {
                format!("洪水已发起 {seq} 条，等待 done 收尾…")
            } else {
                format!("洪水中：已发起 {seq} · 剩余 {}", self.flood_left)
            };
        }
    }

    /// ① 「在等」：回调体里 `await` 一段定时（等价于等 IO / 等锁 / 等 Promise）。
    #[callback]
    async fn cb_await(&mut self) {
        self.status_label = "① 已发起：等 300ms（期间画面应照常刷新）".to_string();
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        task::sleep_ms(AWAIT_MS).await;
        self.result_text = Self::verdict(&format!("① await {AWAIT_MS}ms（在等）"), t0, c0);
        self.status_label = "① 回调已返回；对照上方结论与峰值帧间隔".to_string();
    }

    /// ② 「在烧」：回调体里同步忙等，没有任何 await 让出点——不可抢占。
    ///
    /// 这一条是**故意的反面教材**：它应当被框架的护栏自动点名（`perf|callback.slow`，
    /// 判据「墙钟超阈 + 一次都没让出」见 `common::perf::callback_slow`），
    /// 并且是 ⑤⑥ 两条出路的对照组——同样 200ms 的活儿，写法不同，画面命运不同。
    #[callback]
    async fn cb_burn(&mut self) {
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        let stop = Duration::from_millis(BURN_ACTIVE_MS);
        while t0.elapsed() < stop {
            std::hint::spin_loop();
        }
        self.result_text = Self::verdict(&format!("② 忙等 {BURN_ACTIVE_MS}ms（在烧）"), t0, c0);
        self.status_label = "② 忙等无法中途让出：四端都掉帧，出路只有 ⑤ 挪线程 / ⑥ 切片让出"
            .to_string();
    }

    /// ③ 重入：回调内 `await` 一个需要**本视图 view_ref 锁**的框架服务。
    ///
    /// 改造前点它会**永久卡死整个应用**（回调正持着这把锁，再 await 同一把异步锁 = 永远 park，
    /// 唯一的恢复手段是重启进程）。Phase 3 把这类入口降级为「转投消息、下帧生效」之后，
    /// 本按钮才允许被点。
    #[callback]
    async fn cb_reentrant(&mut self) {
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        if let Some(view_id) = global_api::get_current_view_id() {
            WidgetFactory::sync_view_data(view_id).await;
        }
        self.result_text = Self::verdict("③ 回调内 await sync_view_data（重入）", t0, c0);
        self.status_label =
            "③ 已返回 = 重入已被降级（改造前此处永远回不来）".to_string();
    }

    /// ⑫ 回调体 panic：验 M71·H31 的**在途兜底**在真端成立。
    ///
    /// 先让出再炸是本按钮的全部技巧：[`PANIC_AFTER_MS`] 说明理由（否则「未排空即退出」那条
    /// 分支根本不会被命中）。而 panic 本身经 `InflightGuard::drop` 回收在途标记，与「怎么死的」
    /// 无关——本按钮就是那句话的真端验收：无头门禁里的同一颗测试只能验到「无 TaskOps 槽位 ⇒
    /// 反认领」，验不到「真的起着一个排水任务并跑完」。
    ///
    /// 期望读数（`scripts/verify_callback_stall.ps1` 的 leg D 按这三条判）：
    /// 一条 `error!`「回调任务未排空即退出（panic）… handler=cb_panic 停在 phase=in-callback」、
    /// 其后 `on_tick` 继续被 dispatch（排水真跑完而不是只起了个头）、再点 ① 仍能进 `cb_await`
    /// （视图没被打成 advice §34 那种「此后只入队」的僵尸），且进程不退出。
    #[callback]
    async fn cb_panic(&mut self) {
        // 注意这一行写入**不会**当场生效：本轮在收尾（①②③ 三段）之前就被 panic 打断，
        // 要等被补排水接走的那条心跳跑完才会回灌到状态条——那本身就是「排水真的跑到了」的像素证据。
        self.status_label = format!(
            "⑫ {}ms 后 panic；此后只应看到一条兜底 error，本视图仍可点",
            PANIC_AFTER_MS
        );
        task::sleep_ms(PANIC_AFTER_MS).await;
        panic!("M71·H31 夹具故意 panic：验 InflightGuard::drop 的真端兜底（正常收尾不会走到这里）");
    }

    /// ⑭ 永不返回的 await（M79·G6）：验「在途 await 能不能被抢占式取消」。
    ///
    /// 形态分两段，顺序不可颠倒：
    /// 1. **先同步忙等** [`NEVER_BLOCK_MS`]：看门狗判的是**泵心跳静止**，而本页的 `on_tick` 每帧
    ///    都在产生泵轮次——只有真把 UI 线程按住，心跳才会静止到阈值（`cb-hang` 下 1500ms）。
    ///    判死即 `cancel_all_best_effort()` 置位并 `notify_one()` 本视图的取消令牌。
    /// 2. **再 park 住**：`cb-hang` 取证档是真·永不返回的 `pending()`，本轮回落到
    ///    `run_view_queue` 的 `select!`，取消分支胜出（`CancelToken` 的 permit 语义保证
    ///    「置位早于注册等待」也不丢唤醒）⇒ 丢弃本轮 future、清队列与在途标记，并留一条
    ///    `perf|callback.cancel|…;handler=cb_never;phase=cancelled;was=in-callback`。
    ///    默认档（判死阈值 18s，等不到取消）改为 [`NEVER_PARK_MS`] 有界占用，到点自行返回。
    ///
    /// 与 ⑫ 的对照：⑫ 验的是「任务怎么死的都能回收」，本按钮验的是「**活着 park 住的那一轮**
    /// 能被叫醒并丢弃」。缺了 Notify，任务就永远停在 `pending()`，本轮与后续队列一起死——
    /// 这正是 M79 之前的现场（令牌只能置位，没人叫醒它）。
    ///
    /// ⚠ `HYGUI_CB_CANCEL_ON_STALL=0` 的反向对照：只有 `callback.deadlock`、没有
    /// `callback.cancel`，本视图此后再不响应回调（需重启进程）。
    ///
    /// 取证腿见 `scripts/verify_cb_cancel.ps1`。
    #[callback]
    async fn cb_never(&mut self) {
        self.status_label = if NEVER_PARK_MS == 0 {
            format!("⑭ 先同步忙等 {NEVER_BLOCK_MS}ms（逼看门狗判死），随后永久 park 在一个 await 上")
        } else {
            format!(
                "⑭ 先同步忙等 {NEVER_BLOCK_MS}ms，随后占用 {NEVER_PARK_MS}ms（本档不触发取消，到点自恢复）"
            )
        };
        let t0 = Instant::now();
        let stop = Duration::from_millis(NEVER_BLOCK_MS);
        while t0.elapsed() < stop {
            std::hint::spin_loop();
        }
        // 取证行（ASCII、无 HYGUI_PERF 门控）：忙等结束 = 看门狗早已（或不会）置位取消。
        // 脚本靠它区分「没点到」与「点了但取消没生效」。
        tracing::info!(
            "cb-never: spin_done={}ms, park_ms={} (0 = forever)",
            t0.elapsed().as_millis(),
            NEVER_PARK_MS
        );
        // `cb-hang` 取证档：真·永不返回，只有取消令牌能叫醒它（`select!` 取消分支胜出后本轮被 drop）。
        #[cfg(feature = "cb-hang")]
        std::future::pending::<()>().await;
        // 默认档：有界占用，到点自己回来——这档判死阈值 18s，本来就不会有取消，不能把视图弄死。
        #[cfg(not(feature = "cb-hang"))]
        task::sleep_ms(NEVER_PARK_MS).await;
        // 真走到这里说明本轮「跑完了」：cb-hang 档意味着取消链路失效；默认档属正常收尾。
        self.status_label = if NEVER_PARK_MS == 0 {
            "⑭ 不可能到这：本轮本应已被取消（取消链路失效）".to_string()
        } else {
            format!("⑭ 默认档 {NEVER_PARK_MS}ms 占用已结束并自行返回（本档不触发取消，属正常）")
        };
    }

    /// ⑮ 渲染停摆取证（M84·L5）：**回调体不干活**，只请求「下一次主线程增量渲染先忙等」。
    ///
    /// 为什么要这条：本页其余按钮制造的都是回调/泵停摆——主线程卡在渲染（`draw()` / 增量脏件
    /// / present）时，泵心跳照常推进，仅看心跳的看门狗完全盲。本按钮把忙等放在**主线程渲染**
    /// 里（通过 `global_api::request_render_hang` → `render_dirty_window` 入口），于是：
    /// - 泵心跳仍推进（`on_tick` 照跑）⇒ 不会走到「心跳静止」那一臂；
    /// - 主线程停在 `incremental-render` 档，`main_held` 持续上涨 ⇒ 渲染档判死臂命中。
    ///
    /// 期望读数：一条 `callback.deadlock`，`main=incremental-render;main_held=…≥阈值`，
    /// 措辞为「渲染停摆」；随后本页照常可点（忙等是一次性的）。
    ///
    /// ⚠ 只在 debug 构建有动作：release 里 `take_render_hang_ms()` 编译出常量 0，
    /// 点下去只会看到状态条变化、没有告警（这是取证器材，不是生产开关）。
    #[callback]
    async fn cb_render_hang(&mut self) {
        global_api::request_render_hang(RENDER_HANG_MS);
        // 写绑定字段 ⇒ 本帧确有脏件要走增量渲染，忙等才会落在真活儿上（而非空的早退）。
        self.result_text = format!(
            "⑮ 已请求：下一次主线程增量渲染先忙等 {RENDER_HANG_MS}ms（仅 debug 构建生效）"
        );
        self.status_label = format!(
            "⑮ 回调侧完全不干活；主线程将停在 incremental-render 上 {RENDER_HANG_MS}ms"
        );
        // 取证行（ASCII、无 HYGUI_PERF 门控）：区分「没点到」与「点了但钩子没生效」。
        tracing::info!(
            "cb-render-hang: requested={}ms (debug_assertions={})",
            RENDER_HANG_MS,
            cfg!(debug_assertions)
        );
    }

    /// ④ 顺序/不丢不重：读出序号 → 变长 await → 写回。
    ///
    /// 若同视图的两次回调真被并发执行，睡得短的那次会后写覆盖，序号即出现重复或跳号；
    /// 决策 D4（同视图 FIFO 全序 + 单在途）要求读数恒为 `1,2,3,…`。
    #[callback]
    async fn cb_counter(&mut self) {
        let seq = self.clicks + 1;
        // 变长睡眠制造「先后顺序被打乱」的机会：30/90/150/210ms 循环。
        task::sleep_ms(30 + (seq as u64 % 4) * 60).await;
        self.clicks = seq;
        self.clicks_text = format!("已完成 {} 次", seq);
        self.order_text = if seq <= ORDER_MAX {
            format!("{}{},", self.order_text, seq)
        } else if seq == ORDER_MAX + 1 {
            format!("{}…（已截断，前 {ORDER_MAX} 个足够判读）", self.order_text)
        } else {
            self.order_text.clone()
        };
        self.status_label =
            "④ 顺序断言：序号串应为 1,2,3,… 无重复无跳号".to_string();
    }

    /// ⑤ 出路 A（native）：把与 ② 完全相同的忙等交给 `task::run_blocking`。
    ///
    /// 期望读数按平台分叉，且**这一分叉本身就是本次改造要显式承认的物理边界**：
    /// - 桌面/Android/iOS：活儿落到 blocking 线程池，UI 线程整段空闲 → Loading 不顿、
    ///   泵照常收发消息；`result_text` 里 CPU 占比应明显低于 ②（回调体没在本线程算）。
    /// - Web：`supports_background_thread() == false`，`run_blocking` **原地执行**并留下一条
    ///   warn（表现与 ② 一致）。此时应改用 ⑥，而不是以为换了 API 就不卡。
    ///
    /// 闭包只带一个 `usize` 出来（跨线程的载荷必须 `Send + 'static`），计时/写字段仍在
    /// 回调体里做，这样 `verdict` 的墙钟与 ②⑥ 同口径可比。
    #[callback]
    async fn cb_blocking(&mut self) {
        self.status_label = format!(
            "⑤ 已发起：把 {BURN_MS}ms 忙等交给 run_blocking（后台线程可用={}）",
            task::supports_background_thread()
        );
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        let outcome = task::run_blocking(move || {
            let start = Instant::now();
            let stop = Duration::from_millis(BURN_MS);
            while start.elapsed() < stop {
                std::hint::spin_loop();
            }
            start.elapsed().as_millis() as usize
        })
        .await;
        let actual_ms = match outcome {
            Ok(ms) => ms,
            // 失败也必须显示出来：`run_blocking` 把 panic 折成 Err 正是为了不静默丢结果。
            Err(e) => {
                self.result_text = format!("⑤ run_blocking 后台任务失败：{}", e.message);
                self.status_label = "⑤ 已失败（见上方消息），可按 ⑥ 或重试".to_string();
                return;
            }
        };
        self.result_text = Self::verdict(
            &format!("⑤ run_blocking 忙等 {actual_ms}ms（native 已挪出 UI 线程）"),
            t0,
            c0,
        );
        self.status_label = if task::supports_background_thread() {
            "⑤ 已返回：Loading 若没顿，说明这段 CPU 真的没落在 UI 线程上".to_string()
        } else {
            "⑤ Web 无处可挪，已原地跑完（与 ② 同形）；这条出路在 Web 上请用 ⑥".to_string()
        };
    }

    /// ⑥ 出路 B（四端同形，Web 侧唯一可行）：同样 200ms 的活儿按 [`CHUNK_PER`] 件一片
    /// 推进，片与片之间由 `task::chunked` 让出。
    ///
    /// 与 ②⑤ 的差别要用**两个方向**一起读才成立：
    /// - 墙钟不降反升（每片一次让出；web 上 `setTimeout(0)` 被浏览器钳到 ≥4ms，50 片会额外
    ///   拉长总时长）——这是把「一次性卡死 200ms」换成「分 50 次各让出一次」的必然代价；
    /// - 让出点之间画面能插进来：Loading 不顿、别的视图/窗口照常响应。
    ///
    /// 若单片粗到吃掉一帧，`chunked` 会自己打一条 `perf|task.chunk.slow`（不受 `HYGUI_PERF`
    /// 门控），照它把 `CHUNK_PER` 调小即可 —— 粒度是否合适由实测决定，不靠猜。
    #[callback]
    async fn cb_chunked(&mut self) {
        let pieces = CHUNK_TOTAL.div_ceil(CHUNK_PER.max(1));
        self.status_label = format!(
            "⑥ 已发起：{CHUNK_TOTAL} 件 × 每件 1ms，每片 {CHUNK_PER} 件（{pieces} 片 · {} 次让出）",
            pieces.saturating_sub(1)
        );
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        task::chunked(CHUNK_TOTAL, CHUNK_PER, |range| {
            // 1 件 = 忙等 1ms：与 ②⑤ 的总活儿严格相等。
            //
            // ⚠ 必须**逐件**忙等：`chunked` 的闭包收到的是一段区间（`Range<usize>`），
            // 一次调用代表 `per_chunk` 件。此前按「每次调用 1ms」写，实际只做了
            // `total / per_chunk` = 50ms 的活儿，与 ②⑤ 的 200ms 差 4 倍，三条读数并不齐量
            // （真机 `perf|callback` 的 `cb=91565us / yields=49` 正是这件事暴露的）。
            for _ in range {
                let start = Instant::now();
                let stop = Duration::from_millis(1);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
            }
        })
        .await;
        self.result_text = Self::verdict(
            &format!("⑥ chunked：{CHUNK_TOTAL} 件分 {pieces} 片（片间让出）"),
            t0,
            c0,
        );
        self.status_label =
            "⑥ 已返回：总时长可比 ② 更长，但每次让出都给了画面一线机会".to_string();
    }

    /// ⑬ 出路 B′（M72·G2）：与 ② **完全同一份活儿**（`BURN_ACTIVE_MS` 件 × 1ms 忙等），
    /// 但改用 [`task::chunked_adaptive`] 按**时间预算**切片——调用方不再猜「每片几件」。
    ///
    /// 判读：与 ② 成对点。② 应留一条 `callback.stall_scale`（error，单次即报）；
    /// ⑬ 同一份活儿**不应再出现**该行（每片都让出过 ⇒ `yields > 0`）。代价是总墙钟变长
    /// （每次让出都是成本），这正是「不卡」与「更快」不可兼得的直接读数。
    #[callback]
    async fn cb_burn_adaptive(&mut self) {
        let total = BURN_ACTIVE_MS as usize;
        self.status_label = format!(
            "⑬ 已发起：{total} 件 × 1ms 忙等，按 {ADAPTIVE_BUDGET_US}us/片自适应分片"
        );
        let t0 = Instant::now();
        let c0 = perf::cpu_us();
        // 片数自己数：`chunked_adaptive` 不返回统计，而「到底切了几片」正是本条要看的读数。
        // 用原子而不是 `Cell`：闭包会跨 await 被任务 future 持着，`&Cell` 不是 `Sync` ⇒ future 不 `Send`。
        let chunks = std::sync::atomic::AtomicUsize::new(0);
        task::chunked_adaptive(total, ADAPTIVE_BUDGET_US, |range| {
            chunks.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            for _ in range {
                let start = Instant::now();
                let stop = Duration::from_millis(1);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
            }
        })
        .await;
        // 取证行（M72 验收用，ASCII、无 HYGUI_PERF 门控）：脚本靠它证明
        // 「⑬ 真的跑完了同一份活儿」——否则「没出现 stall_scale」可能只是根本没点到。
        tracing::info!(
            "cb-burn-adaptive: wall={}ms chunks={} total={} budget_us={}",
            t0.elapsed().as_millis(),
            chunks.load(std::sync::atomic::Ordering::Relaxed),
            total,
            ADAPTIVE_BUDGET_US
        );
        self.result_text = Self::verdict(
            &format!("⑬ chunked_adaptive：{total} 件忙等（预算 {ADAPTIVE_BUDGET_US}us/片）"),
            t0,
            c0,
        );
        self.status_label =
            "⑬ 已返回：与 ② 同一份活儿，但片间都让出过 ⇒ 不应再有 callback.stall_scale"
                .to_string();
    }

    /// 清零：回调链读数与顺序断言区清干净，`ticks` 继续累计（它是本轮会话的总心跳数）。
    ///
    /// 洪水计数一并清零，且**先把 `flood_left` 归 0**：洪水一旦装载就会自己跑满 480 帧，
    /// 中途没有任何别的入口能停它，`清零` 就是那个急停。
    #[callback]
    async fn cb_reset(&mut self) {
        self.worst_gap_ms = 0;
        self.clicks = 0;
        self.clicks_text = "已完成 0 次".to_string();
        self.order_text = String::new();
        self.flood_left = 0;
        self.flood_sent = 0;
        self.flood_taken = 0;
        self.flood_abnormal = 0;
        self.flood_text = String::new();
        self.result_text = "已清零（帧计数继续累计）".to_string();
        self.status_label = "峰值间隔与顺序断言区已清零，可开始下一轮".to_string();
    }

    // ==================== ⑦⑧⑨⑩⑪：M23·G8-B 两段式（把长回调移出 UI 线程）====================

    /// ⑦ 两段式（`SyncMode::Auto`）：与 ②⑤⑥ 同样 200ms 的活儿，但不在回调体内 `await`。
    ///
    /// 与 ⑤ 的差别才是本期的验收点：⑤ 的回调体**整个期间都在等 `run_blocking`**，那段里本视图
    /// 被同视图 FIFO 占住（心跳停、后续点击排队、写回也发生在同一段代码）；⑦ 的 UI 段登记完
    /// 就返回，心跳照跑，结果由 done 段（一次普通回调）写回。两者的 `render.incr`、`pump.lag`、
    /// `callback.slow` 可直接对比 —— 这正是补测项 ① 在本机的读法。
    ///
    /// `Auto` 档含义：来源是点击（低频）⇒ done 收尾**做**一次全量行数据回灌。
    #[callback]
    async fn cb_task(&mut self, event: &Event) {
        self.start_task(event, SyncMode::Auto, "⑦ cb_task（两段式 · Auto）");
    }

    /// ⑧ 同 ⑦，但强制 `SyncMode::Never`：done 收尾不回灌，结果只写状态字段、由 `{{}}`
    /// 属性绑定呈现。补测项 ⑦「每条结果是否要付两帧」量的就是 ⑦⑧ 两行的 `render.incr` 次数。
    #[callback]
    async fn cb_task_never(&mut self, event: &Event) {
        self.start_task(event, SyncMode::Never, "⑧ cb_task_never（两段式 · Never）");
    }

    /// ⑨ 洪水（`Never`）：连续 [`FLOOD_TICKS`] 帧、每帧一条后台任务，`in_flight=1` + `Latest`。
    ///
    /// 要读的三项：`task.inflight` 峰值（应贴在上限上，而不是随发起数增长）、`task.stale` 条数、
    /// `pump.lag` / `render.incr` 与参照轮次（479）的对比；另查 `TaskDone` 有没有被合并器折叠
    /// ——一条都不能丢（丢了就是 done 永不到场，见 `callback_pump::task_done_is_never_coalesced`）。
    #[callback]
    async fn cb_task_flood(&mut self, _event: &Event) {
        self.arm_flood(false);
    }

    /// ⑩ 洪水对照（`Auto`）：与 ⑨ 逐字同形，只是每条 done 都回灌一次全量行数据。
    ///
    /// 存在理由是**证伪**：若这个档位下帧率明显低于 ⑨，说明 `SyncMode::Auto` 对「每帧一条的
    /// 任务」仍然太贵，默认档必须改成 `Never` —— 设计方案里给的就是这条判据。
    #[callback]
    async fn cb_task_flood_auto(&mut self, _event: &Event) {
        self.arm_flood(true);
    }

    /// ⑪ 死视图回投（补测项 ⑤）：起一条 200ms 任务后**立刻**原地返回首页。
    ///
    /// 期望读数只有两条 warn：`view=… 注销，清理 N 条在途/待取的任务结果`（证明 `forget` 已
    /// 挂钩）与任务算完后的「结果无人认领，已丢弃」。**不得**出现 `Unhandled callback`，
    /// 也不得对已注销视图 dispatch —— 出现即 `forget` 没挂上，必须修。
    ///
    /// done handler 名 `cb_task_stale_done` **故意不实现成方法**：万一归属没摘干净、回调真被
    /// 投给了某个活视图，`handle_callback` 就会打出 `callback.unhandled`，正好把缺陷暴露出来。
    #[callback]
    async fn cb_task_stale(&mut self, event: &Event) {
        self.task_start = Some(Instant::now());
        let token = Task::of(event)
            // M23·G8-C：done handler 名用宏生成的编译期常量，杜绝字符串拼写错误；
            // 本例故意用字面量——`cb_task_stale_done` 没有对应的 `#[callback]` 方法，
            // 若归属没被 `forget` 摘干净、回调真被投给活视图，`handle_callback` 会打出
            // `callback.unhandled`，正好把缺陷暴露出来。
            .done("cb_task_stale_done")
            .policy(TaskPolicy::Latest)
            .sync(SyncMode::Never)
            .start(|| {
                let start = Instant::now();
                let stop = Duration::from_millis(BURN_MS);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
                start.elapsed().as_millis() as usize
            });
        self.status_label = format!("⑪ token={token} 在途，即将原地返回首页（本页视图将被注销）");
        global_api::get_instance().navigate_to_view_in_place("ui/ac/launcher");
    }

    /// done 段（⑦⑧）：一次普通回调，写回 `self` 合法。四类结果四种显示，一律不许静默。
    ///
    /// 这里的 `verdict` 用不上：UI 段的墙钟是 µs 量级，本段则是「结果回来后」的另一段时间，
    /// 两者相加不等于后台工作量，所以直接把三个数分开列出来。
    #[callback]
    async fn cb_task_done(&mut self, event: &Event) {
        let origin = if self.task_origin.is_empty() {
            "两段式 done".to_string()
        } else {
            std::mem::take(&mut self.task_origin)
        };
        // `take()` 顺带把基准清空：一条结果只对应一次发起，留着旧基准会把下一轮的读数串上。
        let roundtrip_ms = self
            .task_start
            .take()
            .map(|at| at.elapsed().as_millis() as usize)
            .unwrap_or(0);
        match Task::take::<usize>(event) {
            TaskOutcome::Done(bg_ms) => {
                self.result_text = format!(
                    "{origin}：后台段 {bg_ms}ms · 发起→done 写回 {roundtrip_ms}ms（差值 = 回投唤醒 + 同视图排队）"
                );
                self.status_label =
                    "⑦⑧ done 已写回：活儿全程本页心跳与 Loading 都不该停".to_string();
            }
            TaskOutcome::Failed(e) => {
                self.result_text = format!("{origin}：后台段 panic → {}", e.message);
                self.status_label = "⑦⑧ 已失败（消息必须显示，不得 `let _ =` 吞掉）".to_string();
            }
            TaskOutcome::Stale => {
                self.result_text = format!("{origin}：本次无有效结果（已被取代 / token 无效）");
                self.status_label = "⑦⑧ Stale：连点时只认最后一次是 TaskPolicy::Latest 的预期".to_string();
            }
            TaskOutcome::TypeMismatch => {
                self.result_text = format!("{origin}：done 端取的类型与发起端不符（框架内部错误）");
                self.status_label = "⑦⑧ TypeMismatch：结果已放回表里，用对类型仍可再取".to_string();
            }
            TaskOutcome::Cancelled => {
                // M85：取消也是走同一个 done handler，只是没有载荷。分开写而不是塌进 Stale：
                // 「我自己叫停的」与「结果不见了」对使用者的含义正相反。
                self.result_text = format!("{origin}：本轮已被取消（无载荷），TaskDone 不该再来");
                self.status_label =
                    "⑯ 取消已生效：本视图照常可点，后台线程跑完也只能丢结果（thread_leaked=1）"
                        .to_string();
            }
        }
    }

    /// done 段（⑨⑩ 洪水）：只更新计数，**不碰 `result_text`**（那会冲掉同轮其它读数）。
    #[callback]
    async fn cb_task_flood_done(&mut self, event: &Event) {
        match Task::take::<usize>(event) {
            TaskOutcome::Done(seq) => {
                self.flood_taken += 1;
                self.flood_text = format!(
                    "洪水：发起 {} · 已交付 {} · 异常 {} · 最后序号 {seq} · 剩余 {}",
                    self.flood_sent, self.flood_taken, self.flood_abnormal, self.flood_left
                );
            }
            other => {
                self.flood_abnormal += 1;
                self.flood_text = format!(
                    "洪水异常：done 不是 Done（{other:?}）· 发起 {} · 已交付 {} · 剩余 {}",
                    self.flood_sent, self.flood_taken, self.flood_left
                );
            }
        }
    }

    /// ⑯ 取消在途后台任务（M85·N1）：起一条 [`CANCEL_WORK_MS`] 的后台活儿，
    /// [`CANCEL_AFTER_MS`] 后取消它。
    ///
    /// 期望读数：
    /// - `Task::cancel` 返回 `true`（→ 状态条），日志里一条 `perf|task.cancel` 与一条带
    ///   `thread_leaked=1` 的 warn；
    /// - done 段（`cb_task_done`）被调**一次**且拿到 `TaskOutcome::Cancelled`，此后**不会**
    ///   再来一条正常 `TaskDone`——这正是「取消后 `TaskDone` 不再派发」的现场证据；
    /// - 后台段跑完时再一条 warn「已被取消，结果丢弃」。
    ///
    /// 对照 ⑦：⑦ 是正常交付（`Done`），本条是同一个 done handler 的取消分支。
    ///
    /// ⚠ 后台段用自旋而不是 `sleep`：wasm 上 `std::thread::sleep` 直接 panic，而自旋在
    /// 退化路径（web 就地执行）上只是把 JS 线程按住 3s（与 ② 同形，无崩溃）。
    #[callback]
    async fn cb_task_cancel(&mut self, event: &Event) {
        let t0 = Instant::now();
        self.task_start = Some(t0);
        self.task_origin = "⑯ 取消两段式".to_string();
        let token = Task::of(event)
            .done(Self::HANDLER_CB_TASK_DONE)
            .policy(TaskPolicy::Latest)
            .sync(SyncMode::Never)
            .start(|| {
                let start = Instant::now();
                let stop = Duration::from_millis(CANCEL_WORK_MS);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
                CANCEL_WORK_MS as usize
            });
        self.status_label = format!(
            "⑯ 已发起 token={token}，{CANCEL_AFTER_MS}ms 后调用 Task::cancel（后台段仍在跑）"
        );
        task::sleep_ms(CANCEL_AFTER_MS).await;
        let cancelled = Task::cancel(token);
        self.result_text = if cancelled {
            format!("⑯ Task::cancel(token={token}) → true；等 Cancelled 回投（不该有 Done）")
        } else {
            format!(
                "⑯ Task::cancel(token={token}) → false（已跑完/已被取代）：幂等，无副作用，等 Done 写回"
            )
        };
    }

    /// ⑰ 回调内的协作式取消（M81·G6）：给自己挂一条**超时预算**，到点被丢弃，并留下取消现场。
    ///
    /// 三个读数按点击顺序看（第一次点拿到 ①②，第二次起额外拿到 ③）：
    /// 1. **park 之前**写好的 `result_text`：上一轮的取消现场（`last_phase()` / `rounds()`，G5）
    ///    与累计审计条数；
    /// 2. 预算到点 ⇒ 本轮 future 被 drop ⇒ 清理闭包往 [`Self::audit`] 推一条审计，而 park
    ///    **之后**的那行 `result_text` 改写永远不会发生 ⇒ 状态条一直停在「预算已挂」那句上。
    ///    这就是「半成品写入被丢弃」的现场形态：框架不回滚，回滚是 `CancelScope` 的职责；
    /// 3. 再点一次：审计条数 +1、现场读到 `phase=in-callback`（断在回调体里）——
    ///    两者都只有 G4/G5 真在起作用才可能看到。
    ///
    /// ⚠ 与 ⑭ 的分工见模块头：这条**不依赖看门狗**，默认档就能点，四端（含 Web）走同一条
    /// 等待侧代码。且它必须有一个 await 让出点——把 `task::sleep_ms` 换成同步忙等就再也掐不断。
    #[callback]
    async fn cb_cancel_scope(&mut self) {
        // ① 上一轮现场（G5）：**只 peek 不取走**，因此与业务侧 `take_cancel_reports` 各读各的。
        let scene = current_cancel_handle().and_then(|handle| handle.last_cancel());
        let (audit_lines, audit_last) = {
            let audit = self.audit.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            (audit.len(), audit.last().cloned())
        };
        let scene_text = match &scene {
            Some(report) => format!(
                "上一轮现场：phase={} rounds={} held={}ms queued={} handler={}",
                report.phase, report.rounds, report.held_ms, report.queued, report.handler
            ),
            None => "无上一轮取消现场（本视图还没被作废过，或线索已被 take_cancel_reports 取走）"
                .to_string(),
        };
        let audit_text = match &audit_last {
            Some(line) => format!("审计 {audit_lines} 条（末条：{line}）"),
            None => "审计 0 条".to_string(),
        };
        self.result_text = format!("⑰ {scene_text} · {audit_text} · 本轮预算 {SCOPE_BUDGET_MS}ms");
        self.status_label =
            "⑰ 预算已挂，正 await；这句之后不该再被改写（改写了=预算没到点）".to_string();
        // ② 登记清理 + 挂预算。闭包拿不到 `&mut self`（它跑在本轮 future 被 drop 的那一刻），
        //    所以审计走进程侧 `Arc`；要求 `Send + 'static` 也是同一原因（见 `CancelScope::new`）。
        let audit = self.audit.clone();
        let Some(mut scope) = CancelScope::new(move || {
            audit
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .push(format!("预算 {SCOPE_BUDGET_MS}ms 到点，本轮作废（活儿 {SCOPE_WORK_MS}ms）"));
        }) else {
            self.status_label =
                "⑰ 取不到取消句柄（不在回调体内，夹具不该出现这种形态）".to_string();
            return;
        };
        scope.arm_deadline(SCOPE_BUDGET_MS);
        // ③ 活儿明显长于预算 ⇒ 本轮预期在这个让出点上被丢弃。
        task::sleep_ms(SCOPE_WORK_MS).await;
        // ↓↓↓ 预算到点时以下**执行不到**（future 已被 drop，`scope` 随之 drop 并跑清理）。
        //     只有把预算调到 [`SCOPE_WORK_MS`] 以上才会走到这里，那是「正常走完自动撤预算」的形态。
        scope.disarm();
        self.result_text = format!(
            "⑰ 本轮正常跑完（预算 {SCOPE_BUDGET_MS}ms 没到点就干完了 {SCOPE_WORK_MS}ms 的活儿？）：\
             清理未执行、预算已自动撤回、审计条数不变"
        );
    }

    /// 两段式 UI 段的公共实现：**不 await**，返回即已交给后台线程。
    ///
    /// 本函数自己的墙钟 `ui_us` 就是「发起有多轻」的直接读数——期望 µs 量级；若它接近
    /// `BURN_MS`，说明平台没处可挪（web / 无 TaskOps），日志里会同时有一条 warn 说明。
    fn start_task(&mut self, event: &Event, sync: SyncMode, label: &str) {
        let t0 = Instant::now();
        self.task_start = Some(t0);
        self.task_origin = label.to_string();
        let token = Task::of(event)
            .done(Self::HANDLER_CB_TASK_DONE)
            .policy(TaskPolicy::Latest)
            .sync(sync)
            .start(|| {
                // 后台段：只带一个 `usize` 出来，绝不碰 `self`（闭包签名 `FnOnce() -> T` 也拦着）。
                let start = Instant::now();
                let stop = Duration::from_millis(BURN_MS);
                while start.elapsed() < stop {
                    std::hint::spin_loop();
                }
                start.elapsed().as_millis() as usize
            });
        let ui_us = t0.elapsed().as_micros();
        self.result_text = format!(
            "{label} 已发起 token={token}：UI 段自身 {ui_us}us（期望 µs 级，不是 {BURN_MS}ms）· 等 done 写回"
        );
        self.status_label = format!(
            "{label} 在途：这 {BURN_MS}ms 期间心跳与 Loading 照常，就说明 CPU 真没落在 UI 线程上"
        );
    }

    /// 装载洪水：`auto` = true 走 `SyncMode::Auto`（⑩），false 走 `Never`（⑨）。
    /// 计数在此一并清零，所以两次对照跑之间不必额外点「清零」。
    fn arm_flood(&mut self, auto: bool) {
        self.flood_left = FLOOD_TICKS;
        self.flood_sent = 0;
        self.flood_taken = 0;
        self.flood_abnormal = 0;
        self.flood_sync_auto = auto;
        self.flood_text = format!(
            "洪水装载：{} 帧 · 每帧一条 · in_flight=1 · Latest · SyncMode={}",
            FLOOD_TICKS,
            if auto { "Auto" } else { "Never" }
        );
        self.status_label = "洪水期间请勿点别的按钮：读数会混进同一张表".to_string();
    }

    /// 距基准的毫秒数（首次调用时在**本视图实例**上确立基准，见 [`Self::tick_base`] 字段注释）。
    fn elapsed_ms(&self) -> usize {
        let base = self.tick_base.get_or_init(Instant::now);
        Instant::now().saturating_duration_since(*base).as_millis() as usize
    }

    /// 把一次回调折成一行结论：墙钟、CPU 增量与占比、口径，以及「在等 / 在烧」的分类。
    ///
    /// CPU 取不到（wasm32）时**如实写明不可测**，不假装有数——这正是计划里对 Web 侧
    /// 「同步重活不可达」的那条承诺在读数上的体现。
    fn verdict(label: &str, t0: Instant, c0: Option<u128>) -> String {
        let wall_ms = t0.elapsed().as_millis();
        match c0.and_then(|c0| perf::cpu_us().map(|c1| c1.saturating_sub(c0))) {
            Some(cpu_us) => {
                let cpu_ms = cpu_us as f64 / 1000.0;
                let pct = cpu_us as f64 * 100.0 / (wall_ms.max(1) as f64 * 1000.0);
                let kind = if pct > 50.0 {
                    "在烧 CPU（同步不可抢占，只能移出 UI 线程 / 分片）"
                } else {
                    "在等（不占 CPU，画面本不该跟着停）"
                };
                format!(
                    "{label}：墙钟 {}ms · CPU {cpu_ms:.1}ms（占比 {:.0}% · 口径 {}）→ {kind}",
                    wall_ms, pct, perf::cpu_scope()
                )
            }
            None => format!(
                "{label}：墙钟 {}ms · 本平台测不到线程 CPU 时间（Web 侧同步忙等无法移出，只能分片）",
                wall_ms
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use huiyu_gui::core::common::global_api;

    #[test]
    fn callback_stress_view_is_registered_and_not_window_root() {
        let v = global_api::create_view("ui/ac/callback_stress")
            .expect("view 'ui/ac/callback_stress' not registered");
        let ui = v.get_ui_content();
        assert!(!ui.trim().is_empty(), "callback_stress 内容为空");
        // 非 Window 根：从启动中心原地进入、原地返回。
        assert!(
            !global_api::check_ui_is_window_root("ui/ac/callback_stress"),
            "callback_stress 根应为 VLayout（原地导航）"
        );
    }

    #[test]
    fn fixture_binds_all_callbacks_and_frame_tick() {
        let v = global_api::create_view("ui/ac/callback_stress").expect("未注册");
        let ui = v.get_ui_content();
        // 挂载清单：原有 6 个按钮 + 清零 + 两段式 5 个按钮 + 帧心跳，缺一即夹具不可用。
        // 清单与上方 `cb_*` 方法一一对应：新增出路按钮必须同时进 DSL，否则点不到、也量不了。
        //
        // ⚠ **done 段不在本清单里**（`cb_task_done` / `cb_task_flood_done`）：回投走
        // `background_task::dispatch`，按发起时记下的 handler 名直接构造回调，不查事件路由表，
        // 所以它们既不必、也不该出现在 DSL 中（DSL 标注形态属 M23·G8-C）。
        for handler in [
            "cb_await",
            "cb_burn",
            "cb_reentrant",
            "cb_counter",
            "cb_blocking",
            "cb_chunked",
            "cb_burn_adaptive",
            "cb_never",
            "cb_reset",
            "cb_task",
            "cb_task_never",
            "cb_task_flood",
            "cb_task_flood_auto",
            "cb_task_stale",
            "cb_render_hang",
            "cb_task_cancel",
            "cb_cancel_scope",
            "on_tick",
        ] {
            assert!(
                ui.contains(&format!("\"{handler}\"")),
                "DSL 未挂载回调 {handler}"
            );
        }
        // 帧节拍读数必须由 FrameAnimation 驱动（否则「画面是否冻结」无从判读）。
        assert!(ui.contains("FrameAnimation"), "缺少 FrameAnimation 帧心跳");
        // 「画面在动」的主证据：Loading 由渲染管线自转，不受同视图回调排队影响（见模块头口径）。
        assert!(ui.contains("Loading"), "缺少 Loading 作为画面未冻结的主证据");
    }

    /// `#[state]` 字段必须对 DSL 绑定臂**完全隐形**（决策 D5 的验收点）。
    ///
    /// 存在理由：本夹具的 `tick_base` 是 `OnceLock<Instant>`，既非 `FromStr` 也非 `Display`。
    /// 若宏仍为它生成臂，视图一编译就挂；反过来若哪天漏标了 `#[state]`，这里也不会报错——
    /// 所以两边都要钉住：绑定臂里查不到它（`None` / 写入无效），而普通绑定字段照常可读写。
    #[test]
    fn state_field_is_invisible_to_binding_arms() {
        use crate::view::callback_stress::CallbackStress;

        let mut model = CallbackStress::new();
        // ① `#[state]` 字段：取不到、也写不动（走的是 match 的 `_ => ` 兜底分支）。
        assert!(
            model.get_field_inner("tick_base").is_none(),
            "#[state] 字段不该有 get 臂"
        );
        model.set_field_inner("tick_base", "123");
        // ② 普通绑定字段仍可双向读写，证明过滤没有把别的字段一起带倒。
        model.set_field_inner("ticks", "7");
        assert_eq!(model.ticks, 7, "普通字段应能被 parse 臂写入");
        assert_eq!(model.get_field_inner("ticks").as_deref(), Some("7"));
    }

    /// DSL 里每个 `{{xxx}}` 绑定都必须对上视图字段名。
    ///
    /// 存在理由：绑定名写错时框架**静不回显**（`apply_attr_bindings` 查不到字段就当普通文本），
    /// 夹具于是少掉一个读数还以为是真的——这正是验收夹具最不该有的失效形态。
    #[test]
    fn every_dsl_binding_names_a_real_field() {
        let v = global_api::create_view("ui/ac/callback_stress").expect("未注册");
        let ui = v.get_ui_content();
        let fields = [
            "tick_text",
            "gap_text",
            "result_text",
            "env_text",
            "clicks_text",
            "order_text",
            "flood_text",
            "status_label",
        ];
        let bytes: Vec<char> = ui.chars().collect();
        let mut i = 0;
        let mut found = 0usize;
        while i + 1 < bytes.len() {
            if bytes[i] == '{' && bytes[i + 1] == '{' {
                let start = i + 2;
                let mut j = start;
                while j < bytes.len() && bytes[j] != '}' {
                    j += 1;
                }
                let name: String = bytes[start..j].iter().collect();
                assert!(
                    fields.contains(&name.as_str()),
                    "DSL 绑定 {{{{{name}}}}} 不是任何视图字段（写错的绑定会静默失效）"
                );
                found += 1;
                i = j + 2;
            } else {
                i += 1;
            }
        }
        assert!(found >= fields.len(), "夹具应有 {fields:?} 全部 {found} 处绑定");
    }
}
