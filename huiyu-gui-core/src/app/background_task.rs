//! -B 显式后台执行形态：把「同步烧 CPU 的长活儿」移出 UI 线程的框架能力。
//!
//! ## 这块解决什么，为什么不直接沿用 `task::run_blocking`
//!
//! `run_blocking` 已经是「把同步重活挪到阻塞线程池」的正确原语，但它有个绕不过去的结构性代价：
//! 调用点必须 `.await` 取结果，而那行代码写在**回调体**里 —— 回调体执行期间正持着本视图的
//! `view_ref` 异步锁（借用检查要求 `&mut Box<dyn View>` 只能来自 guard）。于是：
//! - 本视图自己的模型驱动内容在整个回调期间不更新（同视图 FIFO 全序，决策 D4）；
//! - 结果写回 `self` 也发生在同一段代码里，用户没法把它拆成「算」与「写」两截。
//!
//! 本模块补的就是这一截：**把一次回调切成两段** —— UI 段只取快照 + 起活儿 + 立即返回，后台段
//! 在阻塞线程池里算，算完的结果**投回 UI 泵**、由一个普通回调（done 段）写回 `self`。
//! done 段跑在 UI 线程、跑在正常的回调事务里，锁、渲染让路、收尾回灌全部复用既有机制，
//! 本模块不新造任何并发语义。
//!
//! ## 边界铁律（不可协商）
//!
//! 1. **后台段闭包绝不能碰 `self` / 视图 / 任何 `Rc` 或非 `Send` 数据**。闭包签名只有
//!    `FnOnce() -> T`（`T: Send`），类型系统即硬边界；要用的数据必须在 UI 段先 clone 出来
//!    挪进捕获（这就是「快照」）。
//! 2. **写回只发生在 done handler 里**，那里是普通回调，`&mut self` 合法。
//! 3. 结果**不进 `Event` 字段**，只带一个 `token`：`Event::clone` 会抹掉 `item_data_any`，
//!    且它要求 `Send + Sync`（装箱结果只 `Send`）。故结果落进程侧表，`Task::take` 按 token 取。
//!
//! ## 回投路径（为什么是 UiMessage 而不是后台线程直接 await 视图）
//!
//! `后台段算完 → 结果入侧表 → [`UiMessage::TaskDone`] → UI 泵 → 按归属构造
//! [`PendingCallback`] → 该视图 FIFO → 正常回调事务`。选这条路有三个理由：
//! - 泵侧本就运行在 UI 线程且**不持**任何 `view_ref`，锁序
//!   （`windows → window → VIEW_REGISTRY → widget_registry → 单 widget`）不被破坏；
//! - 跨视图仍然并行、同视图仍然按 FIFO 排队（复用 D4，不新造调度器）；
//! - 投递方即使在非 UI 线程被调用，也只碰一条 `UnboundedSender`，天然安全。
//!
//! ## 一处已知语义代价（知情后再用）
//!
//! `done` 段是经消息队列回来的，**不保证**排在「同视图内紧随其后的那次点击回调」之后——两条
//! 链路不同源（前者来自后台线程的 `send`，后者来自输入派发）。也就是说同视图 FIFO 全序在
//! 「跨出 UI 线程」这一步被打断了一次。第一版**不加 generation 比对**：加了就等于要求每次 done
//! 携带版本号并与模型字段核对，用户侧的书写成本与心智负担都超出本期预算。后果是极小概率的
//! 「旧结果覆盖新交互」，缓解手段是 `TaskPolicy::Latest`（只认最后一次），已列为连续输入
//! 场景的推荐档。
//!
//! ## 平台差别（写在这里，不藏在实现里）
//!
//! - **native**（桌面/Android/iOS）：真后台线程（`spawn_blocking` 的阻塞池），UI Runtime 是
//!   `current_thread` 也照常工作；计算期间 UI 线程完全空闲。
//! - **web**：JS 单线程无处可去，`Task` 仍然给出**正确的两段结构**，但后台段会**就地执行**并打
//!   一条 `warn`（等价于没挪）。Web 侧真正的出路是在闭包里用 `task::chunked` 分片：结构不变，
//!   画面照样能呼吸。
//! - **无 TaskOps 槽位**（core 单测 / headless）：同样就地执行 + `warn`，绝不静默丢任务
//!   （`common::task::spawn` 在 wasm 上踩过的坑不在这里重演）。
//!
//! ## 取消
//!
//! `Task::cancel` 是**协作式取消**：它在框架侧立刻完成三件事——从在途表摘除归属、丢弃可能
//! 已算完的结果、回投一条 `UiMessage::TaskCancelled`（done 段照常被调一次，`Task::take` 返回
//! `TaskOutcome::Cancelled`）。这样「取消」与「完成」共用同一种回调形态，业务不必为取消
//! 单独排一条路。
//!
//! **它不能杀死后台段**（N2 的物理边界）：native 的 `spawn_blocking` 无法中断线程，取消只是
//! 「不再要它的结果」——那段活儿会跑完、 CPU 照付，取消日志以 `thread_leaked=1` 记明。要真的
//! 停下来，闭包必须自己看一个外部原子/令牌并在内部提前 `return`（协作退出）；框架不提供、
//! 也不会提供 panic 式中断（N3：`abort` 任务会破坏阻塞池语义）。
//!
//! ## 典型写法
//!
//! ```ignore
//! // UI 段：取快照、起活儿、立即返回
//! #[callback]
//! async fn on_export(&mut self, event: &Event) {
//!     let rows = self.rows.clone();                 // 快照：非 Send 的东西一律不带出去
//!     self.status = "导出中…".to_string();
//!     background_task::Task::of(event)
//!         .done(Self::ON_EXPORT_DONE)               // 结果回来后执行哪个处理器
//!         .policy(TaskPolicy::Latest)               // 连点只认最后一次
//!         .start(move || build_xlsx(rows));         // 后台段：不碰 self
//! }
//!
//! // done 段：普通回调，写回 self 合法
//! #[callback]
//! async fn on_export_done(&mut self, event: &Event) {
//!     match background_task::Task::take::<Vec<u8>>(event) {
//!         TaskOutcome::Done(bytes) => { self.bytes = bytes; self.status = "导出完成".into(); }
//!         TaskOutcome::Failed(e) => self.status = format!("导出失败：{}", e.message),
//!         TaskOutcome::Stale => self.status = "已被新的导出取代".into(),
//!         TaskOutcome::TypeMismatch => self.status = "导出结果类型不符（框架内部错误）".into(),
//!     }
//! }
//! ```

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use once_cell::sync::Lazy;

use crate::app::app::Application;
use crate::app::callback_pump::{self, CallbackScheduler, PendingCallback};
use crate::common::perf;
use crate::common::task::{self, Payload, TaskPanic};
use crate::common::time_compat;
use crate::event::{Event, EventType, UiMessage};
use crate::ui::widget_factory::{ViewId, WidgetFactory};

/// 同时在途任务的全局硬上限（护栏，非性能参数）。
///
/// 后台段的实际并发由 tokio 阻塞池决定（默认 512 线程），本上限管的是**框架侧记账**：
/// 侧表里每多一条在途就多一份 `Owner`、并多一份待取结果，必须可界定数。
const MAX_TOTAL_IN_FLIGHT: usize = 16;

/// 每个 `(视图, handler)` 的默认在途上限（[`TaskSpec::in_flight`] 可调）。
const DEFAULT_IN_FLIGHT: usize = 2;

/// 结果在侧表里的最长驻留时间。
///
/// 覆盖的场景：done handler 名写错、视图在结果回来前被注销、`Task::take` 从没被调用。
/// 取值远大于「一次回投 + 一轮 FIFO」的正常延迟（那是毫秒量级），否则就会把慢队列里的
/// 正常结果误清掉——那会让 `Task::take` 报 [`TaskOutcome::Stale`]，把框架的清理误导成
/// 用户的策略问题。
const RESULT_TTL: std::time::Duration = std::time::Duration::from_secs(60);

/// 结果表条数上限（时间护栏之外的第二道闸，防「done 从不消费」在高频发起下堆积）。
const RESULT_MAX: usize = 64;

/// 「已取消」标记的最长驻留时间。
///
/// 比 [`RESULT_TTL`] 长得多：标记要活到**后台段真的跑完**为止，而一个被取消的重活完全可能
/// 跑几分钟。超过本时长仍未回来（线程卡死），标记被剪掉——此后它回来只会落进「无人认领」
/// 分支，依旧有日志，不会静默。
const CANCEL_TTL: std::time::Duration = std::time::Duration::from_secs(600);

/// 「已取消」标记的条数上限（第三个护栏，防「取消了但线程永不返回」堆积）。
const CANCEL_MAX: usize = 64;

/// 在途数达上限时的处置策略。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskPolicy {
    /// **挤掉最旧的在途任务**，只认最后一次。适合「输入连续变化」的场景（搜索词、筛选条件、
    /// 反复导出）：被取代的任务一旦算完，结果直接丢弃并留痕（发起时记 `perf|task.stale`、
    /// 完成时记一条 warn）。
    Latest,
    /// **不挤掉任何已在途任务**，达上限则拒绝发起（[`TaskSpec::start`] 返回 0 并 `error!`）。
    /// 适合每条结果都必须交付的场景（批量导出、逐张压缩）。
    All,
}

/// done 段收尾是否要做「模型 → 组件」的**全量行数据回灌**。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncMode {
    /// 按**发起时的来源事件**决定：来源属高频档（滚动 / 指针采样 / 逐字符输入）⇒ 不回灌，
    /// 低频 ⇒ 回灌。
    ///
    /// 判据与 `callback_pump::needs_data_sync` 同源（共用一张 `is_high_frequency` 表）。为什么
    /// 不能一律回灌：高频来源的任务其 done 也可能每帧来一条，而 `TaskDone` 本身不在高频表里
    /// （它是离散回投），若不看来源就一律回灌，等于把「滚动每帧全量重推行数据、帧率砍半」
    /// 那个回归从另一条路径请回来。
    Auto,
    /// 强制回灌：结果写进了 `data:` 绑定的行模型、又希望画面立刻跟上时用。
    Always,
    /// 强制不回灌：结果只写状态字段、由 `{{}}` 属性绑定呈现时用（属性绑定重放不受本开关影响）。
    Never,
}

/// [`Task::take`] 的结果分类。
///
/// 为什么不是设计草图里的 `Option<Result<T, TaskPanic>>`：那个形状把「事件不带 token」「结果
/// 已被取代」「类型不符」全塌进 `None`，用户把泛型参数写错时的表现就成了「结果静默不来」，
/// 正是本项目最反对的形态。四种情况给四种名字。
#[derive(Debug)]
pub enum TaskOutcome<T> {
    /// 取到结果。
    Done(T),
    /// 后台段 panic（已折成错误，UI 线程未受影响）。**必须**显示给用户，不得 `let _ =`。
    Failed(TaskPanic),
    /// 本次事件不带有效 token：这条回调不是 `Task` 发起的（handler 被别的 DSL 事件复用）、
    /// 结果已被 [`TaskPolicy::Latest`] 取代、或超过 `RESULT_TTL` 未被取用。
    Stale,
    /// 结果在表里，但装箱类型与 `T` 不符（发起端闭包返回类型与 done 端写的 `T` 不一致）。
    /// 结果已**放回**表中，用正确类型再取一次即可命中——写错类型不该丢数据。
    TypeMismatch,
    /// 本任务已被 [`Task::cancel`] 取消：done 段照常被调一次，但没有载荷。
    ///
    /// 单独给一个名字而不是塌进 [`Self::Stale`]：两者对业务的意义正相反——`Stale` 是「结果
    /// 没了但活儿可能还在别人手里」，`Cancelled` 是「这条活儿是我自己叫停的」。
    Cancelled,
}

/// 一个在途任务的「归属」：结果回来后该投给谁。
struct Owner {
    view_id: ViewId,
    widget_id: u64,
    /// done 段的处理器名（`#[callback]` 方法名）。
    handler: String,
    /// 收尾是否跳过数据回灌（由 [`SyncMode`] 折算出的**布尔结论**，不再存枚举以免二次判读）。
    skip_data_sync: bool,
    /// 发起时刻：算 `task.done_latency` 与全局挤占时挑最旧都用它。
    started: time_compat::Instant,
}

/// 后台段的完成结果（`Payload` 只 `Send`，故侧表值不要求 `Sync`）。
type Finished = Result<Payload, TaskPanic>;

/// 侧表键：`(视图, handler)`。同一 handler 在不同视图上各自计数（跨视图并行原则）。
type Key = (ViewId, String);

#[derive(Default)]
struct State {
    /// token → 归属。任务在途期间存在，完成或被取代时移除。
    owners: HashMap<u64, Owner>,
    /// token → (完成时刻, 结果)。done 段 [`Task::take`] 消费即移除。
    results: HashMap<u64, (time_compat::Instant, Finished)>,
    /// `(视图, handler)` → 该键下在途 token 的到达顺序队列（`Latest` 从这里摘最旧）。
    inflight: HashMap<Key, VecDeque<u64>>,
    /// token → 取消时刻：已取消但后台段还没跑完的任务。`deliver` 靠它把
    /// 「结果该丢」与「归属被摘的其它原因」区分开（两者日志口径不同）。
    cancelled: HashMap<u64, time_compat::Instant>,
    /// 在途总数（与 `owners.len()` 同步维护，便于不变量交叉校验）。
    total: usize,
}

static STATE: Lazy<Mutex<State>> = Lazy::new(|| Mutex::new(State::default()));

/// 侧表锁。
///
/// 与 `callback_pump::state()` 同理：std 同步锁只在**同步栈内**短暂持有，中毒只可能来自本模块
/// 自身 panic；此时继续执行（`into_inner`）比把整条 UI 线程跟着带崩更有价值——表数据并未撕裂。
fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// token 发号器：从 **1** 起，`0` 永久保留为「未发起 / 无效」哨兵（见 [`TaskSpec::start`] 的
/// 返回值与 [`UiMessage::TaskDone`] 的 `token` 字段说明）。
static NEXT_TOKEN: AtomicU64 = AtomicU64::new(1);

fn next_token() -> u64 {
    NEXT_TOKEN.fetch_add(1, Ordering::Relaxed)
}

/// [`register`] 的决策。
enum Decision {
    /// 已受理；`superseded` 为被 [`TaskPolicy::Latest`] 挤掉的旧 token（调用方逐个打 `task.stale`）。
    Accepted { superseded: Vec<u64> },
    /// 未发起：策略为 [`TaskPolicy::All`] 且在途数已达上限。
    Refused,
}

/// 后台任务发起 / 回投的门面（无实例：侧表是进程级状态，与 `VIEW_REGISTRY` 同款生命周期）。
pub struct Task;

impl Task {
    /// 在**回调体内**发起一次后台执行：从 `event` 采集目标组件与来源频率档。
    ///
    /// 返回 builder，且必须接 `.done(handler)`——类型强制：没给 done handler 就编译不过，
    /// 因为 [`TaskSpec::start`] 只长在 [`TaskSpec`] 上。
    ///
    /// 为什么是「先配置、后 `start(closure)`」，而不是设计草图的 `Task::spawn(rows, f).done(..)`：
    /// 后者「先起活儿、再登记 done」，登记与后台完成线程的 `deliver` 查表构成竞态——算得快的那次
    /// `deliver` 会看不到归属而把结果丢掉。顺序反过来（先登记、再起活儿）在类型与实现上都自然
    /// 成立，代价只是配置项写在闭包前面，而这本就是更常见的读法。顺带避开与
    /// [`crate::common::task::spawn`]（裸线程、无上限、无回投）同名带来的混淆。
    pub fn of(event: &Event) -> TaskBuilder {
        TaskBuilder {
            view_id: current_view_id(),
            widget_id: event.widget_id,
            source_high_freq: callback_pump::is_high_frequency(event.event_type),
        }
    }

    /// 无事件上下文时的发起入口（定时器 tick、框架侧触发等）：目标视图取「当前回调视图」，
    /// 取不到再退回「当前窗口绑定的视图」。`widget_id` 必须由调用方给出（done handler 挂在它上面）。
    pub fn current(widget_id: u64) -> TaskBuilder {
        TaskBuilder {
            view_id: current_view_id(),
            widget_id,
            // 无来源事件即无从判断频率，按低频处理（保守：宁可多付一次回灌也不丢终态）。
            source_high_freq: false,
        }
    }

    /// 在 done 段取回结果，`T` 必须与后台段闭包的返回类型一致。
    ///
    /// 消费式：取走即从侧表移除（从不消费的结果由 `RESULT_TTL` 兜底清理）。类型不符时结果
    /// **放回**表里并返回 [`TaskOutcome::TypeMismatch`]，不会因写错泛型参数而丢数据。
    ///
    /// 取消回投先看事件类型：`TaskCancelled` 恒返回 [`TaskOutcome::Cancelled`]，
    /// 不去碰结果表——被取消的结果在取消那一刻就已经丢了，表里本来就不应该有它。
    pub fn take<T: Send + 'static>(event: &Event) -> TaskOutcome<T> {
        if event.event_type == EventType::TaskCancelled {
            return TaskOutcome::Cancelled;
        }
        take_result::<T>(&mut state(), event)
    }

    /// 取消一条在途任务：返回 `true` = 真的取消了一条在途任务。
    ///
    /// 幂等：token 未发起 / 已完成 / 已被取代 / 已取消过，一律返回 `false` 且无副作用
    /// （不重复回投、不重复打点）。
    ///
    /// 取消在框架侧做三件事，顺序有意义：
    /// 1. **摘归属**（在途表 / 总数 / 结果表）：此后 `Latest` 的挤占与 `forget_view` 都不会
    ///    再碰到它；
    /// 2. **记标记**：留一个「已取消」痕迹，供后台段跑完后 `deliver` 认出「结果该丢」
    ///    而不是误报「无人认领」；
    /// 3. **立刻回投** `TaskCancelled`：done 段照常被调一次，`Task::take` 返回
    ///    [`TaskOutcome::Cancelled`]，业务在同一处把载入态收干净。
    ///
    /// ⚠ 后台线程杀不掉（模块头「取消」）：本函数是「不再要这个结果」，不是「让它停下」。
    /// 唯一能让它真的提前结束的办法是闭包自己检查外部标志（协作退出）。
    pub fn cancel(token: u64) -> bool {
        if token == 0 {
            // 0 是「未发起」哨兵（见 [`TaskSpec::start`] 的返回值），从来没有对应任务。
            return false;
        }
        let owner = {
            let mut st = state();
            let now = time_compat::Instant::now();
            let Some(owner) = cancel_in(&mut st, token, now) else {
                return false;
            };
            owner
        };
        perf::warn_mark(
            "task.cancel",
            0,
            &format!("handler={},view={},token={token}", owner.handler, owner.view_id),
        );
        // `thread_leaked=1` 是 N2 要求的取证字段：取消只丢结果，不中断那段活儿。
        tracing::warn!(
            "background_task: handler={} view={:?} token={token} 已取消，回投改为 TaskCancelled；\
             native 阻塞线程不可中断 ⇒ 后台段仍会跑完且 CPU 照付（thread_leaked=1）",
            owner.handler, owner.view_id
        );
        post_to_pump(
            UiMessage::TaskCancelled {
                view_id: owner.view_id,
                widget_id: owner.widget_id,
                handler: owner.handler,
                token,
                skip_data_sync: owner.skip_data_sync,
            },
            token,
        );
        true
    }

    /// 视图注销时清理其全部在途任务与待取结果（由
    /// `CallbackScheduler::forget`` 挂钩调用）。
    ///
    /// 不做的后果：排队中的后台任务算完照样把 done 投给一个已不存在的视图，结果永远无人认领；
    /// `owners` 随导航次数无界增长。
    pub fn forget_view(view_id: ViewId) {
        let mut st = state();
        let tokens: Vec<u64> = st
            .owners
            .iter()
            .filter(|(_, o)| o.view_id == view_id)
            .map(|(t, _)| *t)
            .collect();
        for token in &tokens {
            retire(&mut st, *token);
        }
        let orphan_results = forget_view_results(&mut st, view_id, &tokens);
        let cleaned = tokens.len() + orphan_results;
        if cleaned > 0 {
            tracing::warn!("background_task: view={view_id:?} 注销，清理 {cleaned} 条在途/待取的任务结果");
        }
    }
}

/// [`Task::of`] / [`Task::current`] 的返回：还差一个 done handler。
pub struct TaskBuilder {
    view_id: ViewId,
    widget_id: u64,
    source_high_freq: bool,
}

impl TaskBuilder {
    /// 指定结果回来时执行哪个处理器（`#[callback]` 方法名）。它必须挂在 [`Self::done`] 所属
    /// 那次事件的**同一个组件**上：回投按 `widget_id` 定向（见 [`TaskSpec::start`] 的派发说明）。
    pub fn done(self, handler: impl Into<String>) -> TaskSpec {
        TaskSpec {
            view_id: self.view_id,
            widget_id: self.widget_id,
            handler: handler.into(),
            source_high_freq: self.source_high_freq,
            policy: TaskPolicy::Latest,
            in_flight: DEFAULT_IN_FLIGHT,
            sync: SyncMode::Auto,
        }
    }
}

/// 已配好 done handler 的任务规格：[`Self::start`] 只在这里可用（没 handler 就起不了活儿）。
pub struct TaskSpec {
    view_id: ViewId,
    widget_id: u64,
    handler: String,
    source_high_freq: bool,
    policy: TaskPolicy,
    in_flight: usize,
    sync: SyncMode,
}

impl TaskSpec {
    /// 设置在途满位时的处置，默认 [`TaskPolicy::Latest`]。
    pub fn policy(mut self, policy: TaskPolicy) -> Self {
        self.policy = policy;
        self
    }

    /// 设置本 `(视图, handler)` 的在途上限，默认 `DEFAULT_IN_FLIGHT`；`0` 视为 1。
    pub fn in_flight(mut self, limit: usize) -> Self {
        self.in_flight = limit.max(1);
        self
    }

    /// 设置收尾数据回灌档，默认 [`SyncMode::Auto`]。
    pub fn sync(mut self, mode: SyncMode) -> Self {
        self.sync = mode;
        self
    }

    /// 起活儿：先登记归属，再把闭包送后台段，**立即返回**。返回 token，`0` = 未发起。
    ///
    /// ⚠ 闭包不得捕获 `self` / 视图 / 任何非 `Send` 数据。要读模型字段就在 UI 段先 clone：
    /// `let rows = self.rows.clone();` 然后 `move || export(rows)`。
    pub fn start<T>(self, work: impl FnOnce() -> T + Send + 'static) -> u64
    where
        T: Send + 'static,
    {
        let token = next_token();
        let skip_data_sync = match self.sync {
            SyncMode::Always => false,
            SyncMode::Never => true,
            SyncMode::Auto => self.source_high_freq,
        };
        let owner = Owner {
            view_id: self.view_id,
            widget_id: self.widget_id,
            handler: self.handler.clone(),
            skip_data_sync,
            started: time_compat::Instant::now(),
        };

        // 第一步：登记 + 按策略挤占（锁内完成，出锁后才构造 future）。
        let mut superseded = Vec::new();
        let accepted = {
            let mut st = state();
            match register(&mut st, token, owner, self.policy, self.in_flight) {
                Decision::Accepted { superseded: dropped } => {
                    superseded = dropped;
                    true
                }
                Decision::Refused => false,
            }
        };
        if !accepted {
            // 绝不静默：任务没起来，用户看到的是「点了没反应」，必须留一条对得上的日志。
            tracing::error!(
                "background_task: handler={} view={:?} 在途任务已达上限 {} 且策略为 All，本次未发起（要只认最后一次请改 TaskPolicy::Latest，要并行请提高 in_flight）",
                self.handler, self.view_id, self.in_flight
            );
            return 0;
        }
        for old in superseded {
            perf::warn_mark(
                "task.stale",
                0,
                &format!("handler={},view={},token={old},by=new_token={token}", self.handler, self.view_id),
            );
        }
        // 记账让诊断建议换档：`callback.slow` 的 `advice=run_blocking` 是「你还没用两段式」的
        // 措辞，用过之后应改成 `task_start`（判据见 perf::slow_advice）。
        perf::note_task_form();
        perf::mark(
            "task.inflight",
            0,
            &format!("handler={},view={},token={}", self.handler, self.view_id, token),
        );

        // 第二步：交出去。三条路径的差别只在「在哪个线程算」，回投口径完全一致。
        if crate::platform::has_task_ops() && task::supports_background_thread() {
            // 载荷一旦构造就被 `spawn_ui` 消费，取不回来（其文档明写），故失败分支只能丢弃并留痕，
            // 不能退回去就地执行——`common::task::spawn` 那侧的教训是「有槽位却没人收」要响。
            if !crate::platform::spawn_ui(Box::pin(async move {
                let finished = run_background(work).await;
                deliver(token, finished);
            })) {
                tracing::error!("background_task: spawn_ui 投递失败（TaskOps 槽位在运行期消失），token={token} 的后台任务被丢弃");
                retire(&mut state(), token);
            }
        } else {
            tracing::warn!(
                "background_task: 本平台无处可挪（web 单线程 / 未注入 TaskOps），后台段已就地执行——\
                 UI 线程在这段活儿上会停住（等同未优化）；Web 侧请在闭包内改用 task::chunked 分片"
            );
            let finished = run_inline(work);
            deliver(token, finished);
        }
        token
    }
}

/// native 后台段：`run_blocking` + panic 折算 + 结果装箱。
async fn run_background<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Finished {
    match task::run_blocking(work).await {
        Ok(value) => Ok(Box::new(value) as Payload),
        Err(panic) => Err(panic),
    }
}

/// 退化路径：就地执行（web / 无 TaskOps）。折 panic 的口径与 `run_blocking` 逐字一致，
/// 免得「闭包 panic 会变成什么」在两条路径下有两种答案。
///
/// `T: Send` 与 native 路径同约束（装箱成 `Payload` 要求 `Send`）——四端一个签名，不在
/// wasm 侧放宽，否则同一段代码换平台就会因为「结果能不能送出去」而有两种写法。
fn run_inline<T: Send + 'static>(work: impl FnOnce() -> T) -> Finished {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
        .map(|value| Box::new(value) as Payload)
        .map_err(|e| TaskPanic { message: panic_message(&e) })
}

/// 从 panic 载荷里取一条人类可读消息（口径与 `common::task::panic_message` 一致，后者是私有的）。
///
/// ⚠ 参数必须是 `&Box<dyn Any + Send>`：写成 `&(dyn Any + Send)` 时 deref 协变会让
/// `downcast_ref::<&'static str>()` 恒为 `None`，所有 panic 消息都退化成占位文案
/// （`common::task` 的单测正是这样抓出来的，此处照抄其结论）。
fn panic_message(payload: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&'static str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "后台任务 panic（panic 载荷非文本，无更多信息）".to_string()
    }
}

/// 后台段完成后的投递：摘归属 → 结果入表 → 投 [`UiMessage::TaskDone`]。
///
/// 本函数可能在**任意线程**被调用（native 走 UI 线程上的 `spawn_ui` future，退化路径走回调体
/// 所在线程），因此这里只做三件线程安全的事：短持同步锁改表、读时钟、`UnboundedSender::send`。
/// 一次 `view_ref` 异步锁都不碰——那才是跨线程死锁的真正来源。
fn deliver(token: u64, finished: Finished) {
    let (owner, latency_us) = {
        let mut st = state();
        let now = time_compat::Instant::now();
        match finish_in(&mut st, token, finished, now) {
            Finish::Delivered(owner) => {
                let latency = now.saturating_duration_since(owner.started).as_micros();
                (owner, latency)
            }
            Finish::Cancelled => {
                // 任务早已被取消，后台段却把活儿跑完了——这正是「线程杀不掉」的
                // 现场。结果已随 `finished` 一起 drop，这里只留一条可检索的痕迹。
                tracing::warn!(
                    "background_task: token={token} 已被取消，后台线程跑完后结果丢弃（thread_leaked=1）"
                );
                return;
            }
            Finish::Orphan => {
                // 归属已被摘除：视图注销，或该 token 已被 `Latest` 取代。两种都在**摘除时**
                // 留过痕，这里再补一条 warn，确保「算完的活儿没人收」永远有据可查。
                tracing::warn!("background_task: token={token} 的结果无人认领（视图已注销或已被取代），已丢弃");
                return;
            }
        }
    };
    // 结果表护栏：超驻留时间 / 超条数的先剪（在锁内做，但保持临界区只有表操作）。
    prune_results(&mut state(), time_compat::Instant::now());
    // `task.result_ready` = 从 `start()` 到结果进侧表的墙钟，**含后台段工作量**，
    // 因此它不是回投延迟（补测项 ② 要的那个在 [`dispatch`]，只量「入表→泵派发」）。
    // 两者分开是为了不把「活儿本来就重」误读成「通道慢」。
    perf::mark(
        "task.result_ready",
        latency_us,
        &format!("handler={},view={},token={}", owner.handler, owner.view_id, token),
    );

    post_to_pump(
        UiMessage::TaskDone {
            view_id: owner.view_id,
            widget_id: owner.widget_id,
            handler: owner.handler,
            token,
            skip_data_sync: owner.skip_data_sync,
        },
        token,
    );
}

/// 投一条后台任务消息回 UI 泵（TaskDone / TaskCancelled 共用的唯一出口）。
///
/// 可能在**任意线程**被调用：只碰 `UnboundedSender`，不取任何异步锁。
fn post_to_pump(message: UiMessage, token: u64) {
    match Application::get_ui_sender() {
        Some(sender) => {
            if sender.send(message).is_err() {
                tracing::error!("background_task: UI 消息通道已关闭，token={token} 的 done 回调不会执行");
            }
        }
        None => {
            // 没有泵 = 应用未启动 / 已退出 / headless。结果留在表里等 TTL 清理，同时 error 级留痕。
            tracing::error!(
                "background_task: 无 UI 消息泵（Application 未运行），token={token} 的结果无法回投 done handler"
            );
        }
    }
}

/// [`deliver`] 的内核（纯逻辑，可单测）：摘归属并决定结果去向。
///
/// 为什么要把「已取消」与「无人认领」分开：两者都是丢结果，但对使用者的含义不同——前者是
/// 「你自己叫停的」（正常），后者是「归属丢了」（可疑，可能是注销竞争或策略问题）。混成一条
/// 日志就会让真正的异常被正常的取消行为淹没。
enum Finish {
    /// 未被取消：结果已入表，等 done 段取。
    Delivered(Owner),
    /// 已被取消：结果丢弃（后台线程已跑完）。
    Cancelled,
    /// 归属早已不在（视图注销 / 被 `Latest` 取代）：结果丢弃。
    Orphan,
}

fn finish_in(st: &mut State, token: u64, finished: Finished, now: time_compat::Instant) -> Finish {
    match retire(st, token) {
        Some(owner) => {
            st.results.insert(token, (now, finished));
            Finish::Delivered(owner)
        }
        None => {
            if st.cancelled.remove(&token).is_some() {
                Finish::Cancelled
            } else {
                Finish::Orphan
            }
        }
    }
}

/// [`Task::cancel`] 的内核（纯逻辑，可单测）：摘归属 + 丢未取结果 + 记取消标记。
///
/// 返回 `None` = token 不在途（已完成 / 已被取代 / 已取消过）⇒ 调用方幂等返回 `false`。
fn cancel_in(st: &mut State, token: u64, now: time_compat::Instant) -> Option<Owner> {
    let owner = retire(st, token)?;
    // 已经算完、正躺在结果表里等 done 段取：取消即作废，留着只会让下一次 `take` 拿到旧结果。
    st.results.remove(&token);
    // 先将旧标记理到「插完这一条恰好不超上限」：否则先插再理会把**刚插的**也当成可淘汰的，
    // 于是取消标记的归属在存活时间上变成掷骰子（同一毫秒内多条时尤其明显）。
    prune_cancelled(st, now, CANCEL_MAX.saturating_sub(1));
    st.cancelled.insert(token, now);
    Some(owner)
}

/// 「已取消」标记的护栏：超时或超过 `keep` 条的先剪（剪掉不影响正确性，只会让后续日志
/// 落回 [`Finish::Orphan`]）。
fn prune_cancelled(st: &mut State, now: time_compat::Instant, keep: usize) {
    st.cancelled
        .retain(|_, at| now.saturating_duration_since(*at) <= CANCEL_TTL);
    if st.cancelled.len() > keep {
        let mut order: Vec<(time_compat::Instant, u64)> =
            st.cancelled.iter().map(|(t, at)| (*at, *t)).collect();
        order.sort_by_key(|(at, _)| *at);
        let cut = order.len() - keep;
        for (_, token) in order.into_iter().take(cut) {
            st.cancelled.remove(&token);
        }
    }
}

/// 泵侧收到 `TaskDone` / `TaskCancelled`后的派发：构造 done 段回调并交回该视图的 FIFO。
///
/// **不走** [`WidgetFactory::dispatch_event`]：路由表里不存在「某组件注册了 `@taskdone`」这条
/// 记录（handler 名来自 `Task::done`，DSL 标注形态属 G8-C），查表必然 Miss。这里直接用归属里
/// 带来的 handler 名构造 [`PendingCallback`]，其余执行链与一次普通回调逐字相同（持 `view_ref`
/// 锁、跑 `handle_callback`、重放绑定、按需回灌、补投渲染）。
///
/// `cancelled = true` 时事件类型换成 [`EventType::TaskCancelled`]：done 段照常进（业务在同一处
/// 收尾），但 `Task::take` 恒返回 [`TaskOutcome::Cancelled`]、没有任何载荷。
pub(crate) async fn dispatch(
    view_id: ViewId,
    widget_id: u64,
    handler: String,
    token: u64,
    skip_data_sync: bool,
    cancelled: bool,
) {
    let Some(view_ref) = WidgetFactory::get_view_ref(view_id) else {
        tracing::warn!("background_task: view={view_id:?} 已不在注册表，token={token} 的 done 回调取消");
        return;
    };
    // 补测项 ② 的正面读数：**结果入表 → 泵取出并派发**。这段只可能由「blocking 完成事件的
    // waker 没能及时叫醒 current_thread Runtime」拖长，与后台工作量无关，故判据是「≤ 1 帧」。
    // 查不到结果 = 已被 `Task::take` 之前的别的路径清掉（TTL/取代），不补 0 假装量到了。
    // 取消回投没有结果入表这一步，量不到也不该量——硬量会把取消误报成「派发很慢」。
    if !cancelled && perf::enabled() {
        let wake_us = state()
            .results
            .get(&token)
            .map(|(at, _)| time_compat::Instant::now().saturating_duration_since(*at).as_micros());
        if let Some(wake_us) = wake_us {
            perf::mark(
                "task.done_latency",
                wake_us,
                &format!("handler={handler},view={view_id:?},token={token}"),
            );
        }
    }
    let event_type = if cancelled {
        EventType::TaskCancelled
    } else {
        EventType::TaskDone
    };
    let event = Event::new(event_type, widget_id).with_value(token);
    let item = PendingCallback {
        handler,
        view_ref,
        event,
        skip_data_sync,
    };
    // `Some(item)` = 无 TaskOps 槽（单测 / headless），就地跑完；`None` = 已入该视图 FIFO。
    if let Some(item) = CallbackScheduler::submit(view_id, item) {
        CallbackScheduler::run_one(view_id, item).await;
    }
}

/// 发起时的登记（纯逻辑，可单测）：写归属、按策略挤占、返回 [`Decision`]。
fn register(st: &mut State, token: u64, owner: Owner, policy: TaskPolicy, limit: usize) -> Decision {
    let now = owner.started;
    prune_results(st, now);
    let mut superseded = Vec::new();
    let key: Key = (owner.view_id, owner.handler.clone());

    // 1) 本键在途数：`Latest` 摘最旧直到有空位；`All` 直接拒绝。
    while st.inflight.get(&key).map_or(0, VecDeque::len) >= limit {
        match policy {
            TaskPolicy::All => return Decision::Refused,
            TaskPolicy::Latest => {
                let Some(old) = st.inflight.get_mut(&key).and_then(VecDeque::pop_front) else {
                    break;
                };
                supersede(st, old);
                superseded.push(old);
            }
        }
    }

    // 2) 全局硬上限：摘掉**全表最旧**的一条（跨键），避免一个 handler 挤爆而别的键还在跑。
    while st.total >= MAX_TOTAL_IN_FLIGHT {
        match policy {
            TaskPolicy::All => return Decision::Refused,
            TaskPolicy::Latest => {
                let Some(old) = oldest_token(st, &superseded) else {
                    break;
                };
                supersede(st, old);
                superseded.push(old);
            }
        }
    }

    st.owners.insert(token, owner);
    st.inflight.entry(key).or_default().push_back(token);
    st.total += 1;
    Decision::Accepted { superseded }
}

/// 任务正常结束（`deliver`）时摘除归属。返回 `None` = 归属早已被摘，调用方据此判「无人认领」。
fn retire(st: &mut State, token: u64) -> Option<Owner> {
    let owner = st.owners.remove(&token)?;
    unlink_inflight(st, token, &owner);
    st.total = st.total.saturating_sub(1);
    Some(owner)
}

/// 被 `Latest` 取代：除摘归属外，连带丢弃它可能已经算完的**结果**（否则一个没人认领的结果
/// 会白占一个表位）。
fn supersede(st: &mut State, token: u64) {
    if retire(st, token).is_some() {
        st.results.remove(&token);
    }
}

/// 把 token 从 `(视图, handler)` 的在途队列里摘掉，并在排空后移除整个键。
///
/// 键用 `owner.handler` 的**克隆**构造：`st.inflight` 的借用在判空之后就结束，随后还要
/// `remove` 同一个 map，若直接把 `owner.handler` move 进元组就会与 `Some(owner)` 的返回冲突。
fn unlink_inflight(st: &mut State, token: u64, owner: &Owner) {
    let key: Key = (owner.view_id, owner.handler.clone());
    let Some(queue) = st.inflight.get_mut(&key) else {
        return;
    };
    queue.retain(|t| *t != token);
    let empty = queue.is_empty();
    if empty {
        st.inflight.remove(&key);
    }
}

/// 全表最旧的 token；`skip` 里的已经摘过，不再重复挑（防活锁）。
fn oldest_token(st: &State, skip: &[u64]) -> Option<u64> {
    st.owners
        .iter()
        .filter(|(t, _)| !skip.contains(t))
        .min_by_key(|(_, o)| o.started)
        .map(|(t, _)| *t)
}

/// 结果表清理：先按驻留时间剪，剪完仍超条数上限则丢最旧的。返回被清条数。
///
/// 被清 token 若还有归属在途，归属**不动**——它回来时会走 [`deliver`] 的「无人认领」分支并
/// 留一条 warn，比悄悄把归属一起删更容易定位。
fn prune_results(st: &mut State, now: time_compat::Instant) -> usize {
    let mut dropped = 0usize;
    st.results.retain(|_, (at, _)| {
        let expired = now.saturating_duration_since(*at) > RESULT_TTL;
        if expired {
            dropped += 1;
        }
        !expired
    });
    if st.results.len() > RESULT_MAX {
        // 按完成时刻排序，保留最新 RESULT_MAX 条（时间戳即入表顺序的近似）。
        let mut order: Vec<(time_compat::Instant, u64)> =
            st.results.iter().map(|(t, (at, _))| (*at, *t)).collect();
        order.sort_by_key(|(at, _)| *at);
        let cut = order.len() - RESULT_MAX;
        for (_, token) in order.into_iter().take(cut) {
            st.results.remove(&token);
            dropped += 1;
        }
    }
    if dropped > 0 {
        // 与 perf 表的自愈同理：这是框架自身的护栏事件，走 tracing 而不打 `perf|` 节点，
        // 免得污染按节点名 grep 的聚合结果。
        tracing::warn!("background_task: 丢弃 {dropped} 条未被取用的任务结果（超驻留时间或条数上限）");
    }
    dropped
}

/// [`Task::forget_view`] 的结果侧：清掉「归属已没、结果还在」的孤儿结果。返回清掉条数。
///
/// 单独成函数是为了让单测能喂本地 `State` 直接断言（全局 `STATE` 在没有平台与泵的测试进程里
/// 永远不会被写入）。
fn forget_view_results(st: &mut State, view_id: ViewId, tokens: &[u64]) -> usize {
    // 先按本次摘掉的 token 精确清；再兜一遍「归属已不在表里」的结果——后者可能来自别的清理路径
    // （如 `retire` 之外直接删归属），留着就是永久占位。
    let mut dropped = 0usize;
    for token in tokens {
        if st.results.remove(token).is_some() {
            dropped += 1;
        }
    }
    let orphan: Vec<u64> = st
        .results
        .keys()
        .filter(|t| matches!(st.owners.get(t), Some(o) if o.view_id == view_id) || !st.owners.contains_key(*t))
        .copied()
        .collect();
    for token in orphan {
        if st.results.remove(&token).is_some() {
            dropped += 1;
        }
    }
    dropped
}

/// [`Task::take`] 的内核（纯逻辑，可单测）：按 token 消费结果并分类。
fn take_result<T: Send + 'static>(st: &mut State, event: &Event) -> TaskOutcome<T> {
    let token = event.value.as_ref().and_then(|v| v.as_u64()).unwrap_or(0);
    if token == 0 {
        // done 事件不带 token：要么这条回调不是 Task 发起的（handler 被别的 DSL 事件复用），
        // 要么发起端返回了 0（被拒绝）。两种都不是「结果还没到」。
        return TaskOutcome::Stale;
    }
    let Some((done_at, finished)) = st.results.remove(&token) else {
        return TaskOutcome::Stale;
    };
    let waited_us = time_compat::Instant::now()
        .saturating_duration_since(done_at)
        .as_micros();
    match finished {
        Ok(payload) => match payload.downcast::<T>() {
            Ok(boxed) => {
                // `task.take_wait` = 结果入表 → 用户代码真正取到，**同视图 FIFO 排队全算进来**。
                // done 洪水有没有淹到 UI，看的就是它与 `task.done_latency` 的差值（后者只到派发）。
                perf::mark("task.take_wait", waited_us, &format!("token={token}"));
                TaskOutcome::Done(*boxed)
            }
            Err(back) => {
                // 类型不符：原样放回，让调用方有机会用正确类型再取一次。
                st.results.insert(token, (done_at, Ok(back)));
                perf::warn_mark(
                    "task.take_mismatch",
                    0,
                    &format!("token={token},wanted={}", std::any::type_name::<T>()),
                );
                TaskOutcome::TypeMismatch
            }
        },
        Err(panic) => {
            // 后台段 panic 是一条 warn 级事实：除了返回给调用方显示，自己也留一条——调用方若写了
            // `let _ = Task::take(..)`，日志里仍找得到原因。
            perf::warn_mark("task.panic", waited_us, &format!("token={token},msg={}", panic.message));
            TaskOutcome::Failed(panic)
        }
    }
}

/// 当前视图 id：优先取「本任务正在为哪个视图跑回调」的 task-local（在回调里发起时最准，
/// 多窗口并发下不会串），取不到再退回「当前窗口绑定的视图」，最后 0（单视图应用的常态）。
fn current_view_id() -> ViewId {
    callback_pump::current_callback_view().unwrap_or_else(|| Application::get_current_view_id().unwrap_or(0))
}

#[cfg(test)]
include!("../../core_tests/app/background_task.rs");
