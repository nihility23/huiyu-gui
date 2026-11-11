//! 回调并发调度器（Phase 2 · D1/D3/D4）。
//!
//! ## 本模块解决什么
//!
//! 改造前四端消息泵都是**单任务串行**：`recv().await → handle_ui_message().await`，用户回调
//! 被夹在中间 inline await，于是「回调等多久，画面就停多久」。本模块把回调从泵里摘出来，
//! 变成**同线程的并发任务**（D1）：泵投递完事件即刻回到 `recv()`，回调任务在泵 park 时被
//! 同一个 Runtime 轮询推进，两者交替——回调 `await` 期间渲染节拍不受影响。
//!
//! 线程安全的前提由平台侧交付（D2）：native UI Runtime 已换 `current_thread` 且只由
//! `huiyu-ui-loop` 线程驱动，`spawn_ui` 出去的任务**不会迁移线程**，故视图交互态赖以成立的
//! `thread_local!` 契约在并发下依然成立（wasm 本就单线程，天然同形）。入口侧守卫见
//! [`WidgetFactory::invoke_callback`](crate::ui::widget_factory::WidgetFactory) 里的
//! `debug_assert!(on_ui_thread())`。
//!
//! ## 为什么是「每视图一条 FIFO + 单在途任务」（D4）
//!
//! 既有隐式前提：**同一视图的两次回调不重叠**（模型字段读写、`sync_view_data` 的时序都靠它）。
//! 故本调度器只做两件事——
//! - 同一 `ViewId` 的事件严格按到达顺序排队，且同时**至多一个在途任务**跑该视图；
//! - 不同视图之间不设屏障（跨视图并行，各自 FIFO）。
//!
//! 完全并行（同视图交错）会出现同一模型的两次回调交错改字段，属不可控回归，被否。
//!
//! ## 与渲染的衔接（D3）
//!
//! 回调体执行期间持有该视图 `view_ref` 异步锁（借用检查要求 `&mut Box<dyn View>` 必须来自
//! guard）。渲染侧因此一律降级 `try_lock`：拿不到锁 = 该视图正跑回调 → 本帧沿用上一帧像素，
//! 并记一条 `perf|render.skip|view_busy`（见 [`common::perf::render_skip`](crate::common::perf)）。
//! **补绘由 [`run_round`] 的收尾负责**：每轮回调结束都会补投一次脏渲染，故被跳过的
//! 帧不会丢终态——「登记」与「补投」因此是同一件事的两端，无需额外的脏标志表。
//! 收尾里的**模型行数据回灌**则按事件类型分档（判据与量级分析见 [`needs_data_sync`]）：
//! 高频的滚动/指针事件不回灌，否则每帧多付一次整表全量重推 + 由此逼出的重绘。
//!
//! ## 队列护栏
//!
//! 泵不再等回调，意味着慢回调期间事件会**堆积**（改造前是被回调天然「背压」掉的）。故 `push`
//! 内建两条护栏：value 为**绝对量**的高频事件（`MouseMove` / `MouseDrag` / `Scroll`）在同件
//! 同类下**合并取最新**，以及每视图队列长度上限 [`MAX_QUEUE_PER_VIEW`]（溢出丢弃最旧并 `warn`）。
//! 取舍原则是「宁可跳变也不无限滞后」。滚轮（`Wheel`）**不合并**——其 value 携带增量 delta，
//! 合并等于丢增量，与泵侧 [`coalesce_mouse_events`](crate::app::app::Application::coalesce_mouse_events)
//! 「滚轮累加」的既有语义保持一致。
//!
//! ## Phase 3 · 重入降级（回调内 `await` 框架服务不再自锁）
//!
//! 回调体执行期间持有该视图的 `view_ref` 异步锁，因此「回调里 `await sync_view_data(同一个视图)`」
//! 历史上是**永久自锁**（整个应用卡死，只能重启进程）。本模块用 [`tokio::task_local`] 记下
//! 「当前任务正在为哪个视图跑回调」，框架服务入口据此把请求**转投 UI 消息队列并立即返回**
//! （见 [`defer_if_reentrant`]），语义从「死等」变成「下帧生效」。
//!
//! 为什么是 task_local 而不是 `thread_local!`：四端 UI 线程上跑着**多个**任务（泵 + N 个回调
//! 任务），它们在 await 点交替；thread_local 会被泵侧代码在同一线程上读到，判据即失真。
//! task_local 随任务传播，正是「谁是这条回调的执行者」的准确表达（wasm 同样成立）。
//! 载体是 tokio 的 `LocalKey`（`scope` 在**每次 poll 前后**换入换出），所以「任务」的粒度实际
//! 是「一次 poll 的区间」——对我们够用了：回调任务与泵任务在同一线程上交替 poll，区间互不重叠。
//!
//! ⚠ 已审其余可能被回调 await 的框架入口：`platform::request_paste`（同步、内部 `spawn`）、
//! `platform::pick_*` / `request_file_pick`（只等对话框槽）、`global_api` 的导航/弹窗系列（一律
//! 转投 `UiMessage`）——它们都不取 `view_ref` 异步锁，不构成重入环，故**不在**降级表内。
//! 需要降级的只有会锁视图的四个：`sync_view_data` / `apply_attr_bindings` /
//! `apply_layout_bindings` / `apply_attr_bindings_min`（M25·B2 新增的字段级最小重放，
//! 回调收尾的实际入口；全量入口仍留在表里供 `UpdateRegion` / `SyncViewData` 使用）。
//!
//! ## Phase 3 · 慢回调护栏的让出计数（附带的第二件事）
//!
//! 同一处 `scoped` 包裹顺带统计回调体的 **`Poll::Pending` 次数**（判据见 [`scoped`] 文档），供
//! [`perf::callback_slow`](crate::common::perf::callback_slow) 判「超阈的回调是不是全程占着
//! UI 线程」：一次都没让出 = 必然在烧 CPU（`perf|callback.slow` 默认可见）；让出过 = 泵与渲染
//! 本就有机会插进来，不该被记为违规（否则 [`crate::common::task::chunked`] 这类**正当**的分片
//! 长任务会天天刷屏）。这一维只能在此处取：poll 边界是 future 与 runtime 之间唯一的接触点。

// ⚠ 本模块**不**做 `tokio_with_wasm as tokio` 别名重定向（与 app.rs / platform.rs 不同）：
// `task_local!` 在 tokio_with_wasm 0.9 未导出，而官方 tokio 的 `task_local!` + `task::LocalKey`
// 只需 `rt` feature（本仓 workspace 已开），wasm32-unknown-unknown 下同样可编译——其实现在
// 一条 `thread_local!` 的 `RefCell<Option<T>>`，`TaskLocalFuture::poll` 在**每次 poll 前后**
// 换入换出（见 tokio-1.52 src/task/task_local.rs 的 `scope_inner` + `Guard::drop`），
// 于是「await 让出点之后、别的任务被 poll 期间」读不到本任务的价值——正是我们要的语义。
use std::collections::{HashMap, HashSet, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use once_cell::sync::Lazy;

use crate::app::app::Application;
use crate::event::{Event, EventType};
use crate::ui::widget_factory::{ViewId, ViewRef, WidgetFactory};

// 「当前任务正在为哪个视图执行回调体」的 task-local 载体（Phase 3 重入降级的唯一判据）。
//
// 只在 [`scoped`] 内被写入，作用域随 future 传播、任务结束自动清空——因此**不会**泄漏到同一
// 线程上的泵侧调用（那正是 `thread_local!` 在此失效的地方）。
// ⚠ 这里必须是普通注释：文档注释挂在宏调用上不会生成任何文档（rustc 直接告警）。
tokio::task_local! {
    static CALLBACK_VIEW: ViewId;
}

/// 在「本任务正在为 `view_id` 跑回调体」的上下文中执行 `fut`，并回报它**让出过几次**。
///
/// 由 [`WidgetFactory::invoke_callback`](crate::ui::widget_factory::WidgetFactory::invoke_callback)
/// **只包住回调本体**：收尾的绑定重放 / 数据回灌必须留在作用域外，否则框架自己的收尾三步也会被
/// 判定为重入、被转投成消息，终态就永远差一帧。
///
/// 第二个返回值 = 回调体被 poll 时返回 `Pending` 的次数（让出次数），供
/// [`perf::callback_slow`](crate::common::perf::callback_slow) 判「这个慢回调是不是全程占着
/// UI 线程」。为什么要在此**通用**计数而不是让每个框架 API 自己上报：用户回调可以 await
/// 任何东西（IO、fetch、别人的 future），逐个埋点既漏又脆；而 `poll` 是 future 与 runtime
/// 之间唯一的边界——在边界上数一次，语义即「有没有把线程交回去」，不多不少。
/// 成本：每次回调一次 `Box::pin`（回调体本来已是堆上 future，这里是外层再包一层）+
/// 一次原子自增，只在真返回 Pending 时发生。
pub(crate) async fn scoped<F>(view_id: ViewId, fut: F) -> (F::Output, usize)
where
    F: std::future::Future,
{
    let yields = Arc::new(AtomicUsize::new(0));
    let counted = CountYields { inner: Box::pin(fut), yields: yields.clone() };
    let output = CALLBACK_VIEW.scope(view_id, counted).await;
    (output, yields.load(Ordering::Relaxed))
}

/// 统计「返回过多少次 `Poll::Pending`」的 future 组合子（[`scoped`] 的实现载体）。
struct CountYields<F> {
    /// 被包的 future。`Pin<Box<F>>` 本身 `Unpin`，故 `poll` 无需 unsafe 投影。
    inner: Pin<Box<F>>,
    /// 让出计数（`Arc` 而非 `Rc`：native 的回调任务受 `Send` 约束）。
    yields: Arc<AtomicUsize>,
}

impl<F: Future> Future for CountYields<F> {
    type Output = F::Output;

    fn poll(mut self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Self::Output> {
        // 先取句柄再 poll：避免 `self` 的借用穿过内部 future 的执行（那里可能递归包新组合子）。
        let yields = self.yields.clone();
        let poll = self.inner.as_mut().poll(cx);
        if poll.is_pending() {
            yields.fetch_add(1, Ordering::Relaxed);
        }
        poll
    }
}

/// 当前任务是否正为 `view_id` 执行回调体。不在任何回调内、或在为别的视图跑回调时均为 false。
fn in_callback_for(view_id: ViewId) -> bool {
    // `try_with` 在未建立作用域（泵侧、单测、后台线程）时返回 Err —— 那正是「不是重入」。
    CALLBACK_VIEW.try_with(|current| *current == view_id).unwrap_or(false)
}

/// 当前正在为哪个视图跑回调体（不在回调内返回 `None`）。
///
/// M23·G8-B 的发起端用它确定「后台任务的 done 该投回哪个视图」：在回调里发起时这个值比
/// [`Application::get_current_view_id`](crate::app::app::Application::get_current_view_id) 更准
/// ——后者反映的是**当前窗口**，多窗口并发时两件事可能不在一个视图上（task_local 随任务传播，
/// 判据与 `defer_if_reentrant` 同源，见模块头 Phase 3 的说明）。
pub(crate) fn current_callback_view() -> Option<ViewId> {
    CALLBACK_VIEW.try_with(|current| *current).ok()
}

/// 框架服务入口的**重入降级**：若调用者正是持有该视图回调锁的任务，则把请求转投 UI 消息队列
/// 并返回 `true`（调用方须立即 `return`）；否则返回 `false`，调用方按原路径同步做完。
///
/// 为什么必须降级而不是让它 `lock().await`：回调体正持着这把 `view_ref` 异步锁，同一个任务再
/// await 它即与自身构成环——永久 park、界面无响应且无法恢复。转投后本调用**立即返回**，
/// 回调里那行 `.await` 的写法与文档口径都不用改（只保留一套 async API）。
///
/// 转投目标是 [`UiMessage::SyncViewData`](crate::event::UiMessage::SyncViewData)，其处理臂本就
/// 做完「数据回灌 + 属性绑定 + 布局绑定」三步，故三个入口共用同一条消息即可，不新增消息变体。
/// 生效时刻是泵下一次取消息（回调让出点或跑完之后），即「下帧生效」。
pub(crate) fn defer_if_reentrant(view_id: ViewId) -> bool {
    if !in_callback_for(view_id) {
        return false;
    }
    WidgetFactory::request_data_sync(view_id);
    // 可观测性：重入降级发生在「回调写了不该写的自等待」时，默认日志不刷屏（门关零开销），
    // `HYGUI_PERF=1` 下每次一条，便于把「靠降级才没卡死」的调用点在验收期揪出来。
    crate::common::perf::mark("callback.reentrant", 0, &format!("view={}", view_id));
    true
}

/// 每视图待执行回调队列的硬上限（护栏，见模块头「队列护栏」）。
const MAX_QUEUE_PER_VIEW: usize = 64;

/// 一条已路由到 handler、等待执行的回调。
///
/// `handler` 在**入队时**就解析好（而非执行时再查路由表）：路由表只在 UI 线程上变更，入队即
/// 快照与改造前「查到就跑」的语义逐字等价，且避免排队期间发生的导航/重建把事件打到已被替换
/// 的 handler 上。
pub(crate) struct PendingCallback {
    /// `#[callback]` 方法名（路由结果）。
    pub(crate) handler: String,
    /// 视图引用（回调体要在它上面取 `view_ref` 锁）。
    pub(crate) view_ref: ViewRef,
    /// 触发的事件（坐标/值/索引等载荷原样带走，不在队列里做二次加工）。
    pub(crate) event: Event,
    /// M23·G8-B：**显式**跳过收尾的模型数据回灌（true = 本轮不回灌）。
    ///
    /// 为什么需要第三个维度而不是只看 `event_type`：后台任务的回投事件是 `TaskDone`，它本身
    /// 不在高频档表里（离散回投），按表必然判定「回灌」。可发起方知道得更多——若它的来源是
    /// 每帧都来的滚动事件，done 也会每帧来一条，一律回灌就等于把「滚动帧率砍半」那个回归从
    /// 新路径请回来。故由 `background_task::SyncMode` 折算出这个布尔结论随队列项带走。
    /// 普通事件派发恒为 `false`（语义与改造前逐字一致）。
    pub(crate) skip_data_sync: bool,
}

/// 调度器内部状态。
///
/// ⚠ 全部访问都在**同步栈**内完成（取锁 → 改表 → 放锁），绝不跨 `.await` 持锁：一旦某处
/// 「持本锁 await 回调」，就等于把整条泵的串行性换个地方复辟。所有让出点（跑回调）都在锁外。
#[derive(Default)]
struct State {
    /// 每视图的待执行队列（不含正在跑的那一条）。
    queues: HashMap<ViewId, VecDeque<PendingCallback>>,
    /// 该视图是否已有在途任务——**单在途**（D4）的全部实现。
    inflight: HashSet<ViewId>,
}

static STATE: Lazy<Mutex<State>> = Lazy::new(|| Mutex::new(State::default()));

/// 取调度器状态锁。
///
/// 这是一把 std 同步锁且只在同步栈内短暂持有，中毒只可能来自本模块自身的 panic；此时继续
/// 执行（`unwrap_or_else(poisoned)`）比整条 UI 线程跟着崩更有价值——队列数据本身并未撕裂。
fn state() -> MutexGuard<'static, State> {
    STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// 回调并发调度器（无实例：状态进程级，与 `VIEW_REGISTRY` 同款生命周期）。
pub(crate) struct CallbackScheduler;

impl CallbackScheduler {
    /// 提交一次回调派发：**入队**，并在该视图空闲时起一个 UI 线程任务把它跑完。
    ///
    /// 返回 `Some(item)` = 平台未注入 [`TaskOps`](crate::platform::TaskOps) 槽（core 单测 /
    /// headless 无平台），本模块**不接管**该回调，调用方必须就地 await [`Self::run_one`]——
    /// 即保持改造前的串行语义，既不静默丢任务（`common::task::spawn` 在 wasm 上踩过的坑），
    /// 单测也无需真实平台。返回 `None` = 已入队或已起任务。
    pub(crate) fn submit(view_id: ViewId, item: PendingCallback) -> Option<PendingCallback> {
        if !crate::platform::has_task_ops() {
            return Some(item);
        }
        // 锁内只做「入队 + 判定是否由本次提交开启任务」，出锁后才构造并投递 future。
        let started = {
            let mut st = state();
            let dropped = push(&mut st, view_id, item);
            if dropped > 0 {
                tracing::warn!(
                    "callback_pump: view={view_id:?} 回调队列溢出，丢弃最旧 {dropped} 条（回调慢于事件产生速率）"
                );
            }
            if st.inflight.contains(&view_id) {
                // 该视图已有任务在跑，本条排入 FIFO 即完成（全序由任务收尾时的 take_next 保证）。
                None
            } else {
                st.inflight.insert(view_id);
                let first = st
                    .queues
                    .get_mut(&view_id)
                    .and_then(|q| q.pop_front())
                    .expect("callback_pump: push 后队列不应为空（内部不变量被破坏）");
                Some(first)
            }
        };
        if let Some(first) = started {
            // 槽位已在上面探明（`has_task_ops`），此处只可能为 true；false 意味着启动后被反注入，
            // 框架无此路径，故用断言把假设钉住，release 下退化为 warn 而非静默丢任务。
            if !crate::platform::spawn_ui(Box::pin(run_view_queue(view_id, Some(first)))) {
                tracing::error!("callback_pump: spawn_ui 投递失败（TaskOps 槽位在运行期消失），回调任务被丢弃");
            }
        }
        None
    }

    /// 就地执行「一轮回调 + 收尾」（无平台槽位时的串行路径，与改造前逐行等价）。
    ///
    /// 公开给 [`WidgetFactory::dispatch_event`](crate::ui::widget_factory::WidgetFactory::dispatch_event)
    /// 的兜底分支使用；走这条路时本模块完全不记账（不排队、不置在途标记），执行链与改造前的
    /// `invoke_callback(...).await` 逐行一致。
    pub(crate) async fn run_one(view_id: ViewId, item: PendingCallback) {
        run_round(view_id, item).await;
    }

    /// 视图销毁 / 反注册时清空其队列与在途标记（否则排队事件会在任务里继续跑一个已死视图）。
    ///
    /// 在途任务无需打断：它已经取走了自己的 `view_ref`（Arc 保活），跑完发现队列为空即退出。
    pub(crate) fn forget(view_id: ViewId) {
        {
            let mut st = state();
            st.queues.remove(&view_id);
            st.inflight.remove(&view_id);
        }
        // M23·G8-B：一并清掉该视图的在途后台任务归属与待取结果。不挂钩的后果是「导航走以后
        // 后台任务算完照样把 done 投给一个已注销的视图」，且侧表随导航次数无界增长
        // （记账边界见 [`crate::app::background_task::Task::forget_view`]）。
        crate::app::background_task::Task::forget_view(view_id);
    }
}

/// 入队（含高频事件合并与溢出丢弃），返回被丢弃的条数。
fn push(st: &mut State, view_id: ViewId, item: PendingCallback) -> usize {
    let queue = st.queues.entry(view_id).or_default();

    // 合并护栏：`MouseMove` / `MouseDrag` 的 value 是**绝对坐标**，同一组件的两次移动事件
    // 天然是「后覆盖前」（回调体本身也是幂等地按坐标设位置），合并即去掉中间态；
    // `Scroll` 同理——它由 `set_scroll_offset` 在每次偏移**实际变化**时冒泡，value 携带的是
    // 「新偏移」这个绝对量（渐进/惯性动画逐帧落位也各发一条），故只保留最新一条即可让
    // handler 看到终态。⚠ `Wheel` 不合并：其 value 携带**增量 delta**，合并等于丢增量，
    // 与泵侧 [`coalesce_mouse_events`](crate::app::app::Application::coalesce_mouse_events)
    // 「滚轮累加」的既有语义保持一致。
    if matches!(
        item.event.event_type,
        EventType::MouseMove | EventType::MouseDrag | EventType::Scroll
    ) {
        if let Some(slot) = queue.iter_mut().find(|p| {
            p.event.event_type == item.event.event_type && p.event.widget_id == item.event.widget_id
        }) {
            slot.event = item.event;
            return 0;
        }
    }

    // 溢出：丢最旧（保留最新交互态），并计数交由调用方 warn 一次。
    let mut dropped = 0usize;
    while queue.len() >= MAX_QUEUE_PER_VIEW {
        queue.pop_front();
        dropped += 1;
    }
    queue.push_back(item);
    dropped
}

/// 取该视图的下一条待执行回调；队列空则**在同一把锁内**清掉在途标记。
///
/// 「pop 与清标记原子」是 D4 的关键：若分两步，`submit` 可能在两步之间看到 `inflight` 仍为真
/// 而只入队不起任务，该条事件就永久躺在队列里（没人再来取）——表现为「点一下没反应，第二下
/// 才生效」。
fn take_next(view_id: ViewId) -> Option<PendingCallback> {
    take_next_in(&mut state(), view_id)
}

/// [`take_next`] 的纯逻辑内核：状态由调用方给出，便于单测直接喂一个本地 `State`
/// （全局 `STATE` 只有在平台注入 TaskOps 槽后才会被写入，core 单测无从构造）。
fn take_next_in(st: &mut State, view_id: ViewId) -> Option<PendingCallback> {
    let queue = st.queues.get_mut(&view_id)?;
    if let Some(item) = queue.pop_front() {
        return Some(item);
    }
    st.queues.remove(&view_id);
    st.inflight.remove(&view_id);
    None
}

/// 视图级任务主体：串起「该视图从入队到清空」的全部回调轮次。
///
/// 本 future 由 [`crate::platform::spawn_ui`] 交到 **UI 线程所属 Runtime**，与消息泵交替被
/// 轮询；同视图内是 `while` 串行（全序），跨视图之间互不阻塞（并行）。
async fn run_view_queue(view_id: ViewId, first: Option<PendingCallback>) {
    let mut current = first;
    while let Some(item) = current {
        run_round(view_id, item).await;
        current = take_next(view_id);
    }
}

/// 一轮回调：执行回调体 → （按需）模型数据重注入 → 补投渲染。
///
/// 后两步是「收尾」，把改造前由泵在派发之后立刻执行的 `sync_view_data` +
/// `render_dirty_window` 搬到回调自己的事务里——因为泵已经不等回调了，若还由泵去同步/渲染，
/// 做的会是**回调前**的状态（决策 D1：派发即刻返回，回调自己负责把终态推上屏）。
///
/// M25·A0：`perf|callback` 这一行**在此输出**而不是在 `invoke_callback` 里——收尾三段中
/// ①② 在 `invoke_callback` 内、③ 在此，只有在这里才四栏齐全（`cb/attr/layout/sync`）并能
/// 带上 ① 的下发计数。此前 ③ 完全落在计时窗之外，「回灌占收尾成本多少」根本问不出来，
/// 而 A0 的全部意义就是先算出这个下界、再决定 B 组做到哪一档。
async fn run_round(view_id: ViewId, item: PendingCallback) {
    let PendingCallback { handler, view_ref, event, skip_data_sync } = item;
    // 事件类型要在回调体被 move 之前取：下面的收尾分档判据用它。
    let event_type = event.event_type;
    // 回调体 + `{{}}` 属性/布局绑定重放（持 view_ref 锁的区间即「渲染让路」的区间）。
    // 绑定重放对所有事件一律执行——它是 per-attr 的短比较，成本与数据回灌不是一个量级。
    let round = WidgetFactory::invoke_callback(view_id, view_ref, &handler, &event).await;
    // 模型行数据（List/Table/Tree 的 `data:`）重注入：**只在低频事件后做**，理由见
    // [`needs_data_sync`]。高频事件处跳过不会丢终态——回调里真改了行数据模型的用户仍可用
    // `global_api::request_data_sync(view_id)` 显式要求回灌。
    // `skip_data_sync` 是发起方（目前只有 M23·G8-B 的后台任务回投）带走的**显式**结论：
    // 两个条件都判「该回灌」才回灌，任一说不回灌就跳过（判据来源见字段文档）。
    let synced = should_sync_view(skip_data_sync, event_type);
    let sync_start = crate::common::perf::now_opt();
    if synced {
        // M25·B4 收尾三档（前两档沿用 M23·G8 的定案，只在低频档内再细分）：
        // - 高频 ⇒ 不回灌：由 [`should_sync_view`] 决定，本次改动**不动**那张分档表；
        // - 低频 + 视图参与脏集协议 ⇒ 脏集为空即跳过整轮，非空则只回灌脏字段；
        // - 低频 + 不参与 / 读不到脏集（视图未挂引用、或锁被回调持着而让路）⇒ **全量**，
        //   与改造前逐字一致。把「读不到」当成「没有脏字段」就是静默丢数据，故宁可多回灌。
        // `HYGUI_SYNC_STRICT=1` 强制走全量那条（回归保险 + 判据 6 的对照面，见 perf::sync_strict）。
        let strict = crate::common::perf::sync_strict();
        // 开关关闭（常态）时 `sync_strict()` 只读一次 OnceLock 布尔，零成本；开启时**跳过**脏集
        // 读取——不是省那一次 try_lock，而是避免为一个回归调试开关凭空多出 `view_busy` 跳帧计数，
        // 污染 V1/V2 的读数口径。
        let dirty = if strict { None } else { WidgetFactory::view_dirty_fields(view_id) };
        match plan_view_sync(dirty, strict) {
            SyncPlan::Skip => {}
            SyncPlan::Only(fields) => WidgetFactory::sync_view_data_for(view_id, &fields).await,
            SyncPlan::Full => WidgetFactory::sync_view_data(view_id).await,
        }
    }
    // ③ 也纳入计时（门关时 `now_opt()` 返回 `None` ⇒ 读数恒 0，一行都不多付）。
    let sync_us = crate::common::perf::elapsed_us(&sync_start);
    if crate::common::perf::enabled() && !round.throttled {
        // 总时长取**四段之和**：段与段之间的框架开销（取快照、排队等锁）不计入，
        // 好处是各栏严格可加、聚合不会把同一段时间算两遍；代价是它比「整轮墙钟」略小。
        crate::common::perf::mark(
            "callback",
            round.cb_us + round.attr_us + round.layout_us + sync_us,
            &format!(
                "handler={},cb={}us,attr={}us,layout={}us,sync={}us,replay_calls={},replay_skipped={},yields={}{}",
                handler,
                round.cb_us,
                round.attr_us,
                round.layout_us,
                sync_us,
                round.replay.calls,
                round.replay.skipped,
                round.yields,
                round.cb_cpu_extra,
            ),
        );
    }
    // 收尾补投：**无条件**投一次增量脏渲染，保证回调期间被 `try_lock` 跳过的帧一定补回终态。
    // 跳帧计数不在此记账——渲染侧的 `perf|render.skip|view_busy`（`common::perf::render_skip`）
    // 已逐次输出，这里再打一条会污染按节点名 grep 的聚合结果。
    // `render_dirty_window` 内部按脏标记短路，无变化时近零成本；本消息在
    // `coalesce_mouse_events` 里参与折叠，不会截断高频事件的合并段。
    Application::request_redraw_dirty_for_view(view_id);
}

/// 本次事件是否属**高频档**（每帧都可能来一条：滚动 / 指针采样 / 逐字符或逐采样点输入）。
///
/// 这张表与 [`needs_data_sync`] 共用不是巧合——两者判的是同一件事：「这类事件来得有多密」。
/// 密 ⇒ 每帧白付一次全量行数据回灌（回归修复依据见 [`needs_data_sync`]）；密 ⇒ 同步忙等会
/// 把帧节拍一条一条吃掉，于是它也是 M23·G8 处置分级里**唯一允许限流**的范围（见
/// [`crate::common::perf::CB_THROTTLE_MIN`]：低频离散事件永不进 L3，丢点击属静默丢交互）。
///
/// 合并成一处而非两个各自的 `matches!` 列表，是为了杜绝「加了高频事件却忘了同步另一张表」
/// 这类必然发生的漂移。
///
/// ⚠ [`EventType::TaskDone`](crate::event::EventType::TaskDone)（M23·G8-B 的后台任务回投）
/// **不在**本表里，也不是「漏加」：它是离散回投，一条结果对应一次派发，按表判据天然落低频档。
/// 它是否需要回灌由队列项的 `skip_data_sync`（由 `background_task::SyncMode` 折算）显式决定，
/// 理由见 [`crate::app::background_task::SyncMode`]。
pub(crate) fn is_high_frequency(event_type: EventType) -> bool {
    matches!(
        event_type,
        EventType::Scroll
            | EventType::Wheel
            | EventType::MouseMove
            | EventType::MouseDrag
            | EventType::Input
    )
}

/// 本次事件后是否需要做「模型 → 组件」的**全量行数据回灌**。
///
/// 判据不是拍脑袋，而是**回归修复**：改造前 `sync_view_data` 只挂在三条路径上（视图注册、
/// 按下/抬起的点击派发、`UpdateRegion` 片段重建），滚轮/移动/拖拽这类**每帧都来**的事件从不
/// 走它。Phase 2 把收尾搬进回调任务时改成了「每一轮都做」，于是每帧多付一次
/// 逐绑定字段 `clone` 全部行 + `set_*_data` 重建缓存 + 把目标组件标脏（Table 的
/// `height: wrap_content` 还要按行数重排），并紧接着逼出一帧本可避免的重绘。在 Retina 软渲
/// （单帧光栅 ~29ms + 提交 ~9ms）下，这等于把滚动帧率直接砍半——即用户报的「滚动条变卡」。
///
/// 因此这里把高频坐标/增量类事件重新划出回灌范围，恢复改造前的成本剖面（范围即
/// [`is_high_frequency`]，那里的三条分类理由与本文档同源）：
/// - `Scroll` / `Wheel`：滚动每帧都派发（含渐进/惯性动画逐帧落位），首当其冲；
/// - `MouseMove` / `MouseDrag`：指针采样率 90–240Hz，量级同样致命；
/// - `Input`：拖动类（Slider / Splitter）与打字类的**实时**事件，逐采样点/逐字符派发，
///   手势结束才有的 `Change` 仍走回灌（那才是「改完了」的时刻）。
///
/// 其余事件（点击、`@change`、键盘、定时器 tick、异步回投等）仍逐轮回灌——它们是低频离散
/// 交互，且「点一下、行数据变了、画面立刻跟上」正是既有文档口径（见
/// [`WidgetFactory::request_data_sync`]）。
///
/// [`WidgetFactory::request_data_sync`]: crate::ui::widget_factory::WidgetFactory::request_data_sync
fn needs_data_sync(event_type: EventType) -> bool {
    !is_high_frequency(event_type)
}

/// 本轮收尾到底要不要做数据回灌：**事件档位**与**发起方显式结论**两者都同意才做。
///
/// 抽成独立函数的唯一理由是让这条「与」关系可被单测直接喂参数——`run_round` 需要真实视图与
/// 平台槽位，core 单测两者都没有（同 [`take_next_in`] 的取舍）。
fn should_sync_view(skip_data_sync: bool, event_type: EventType) -> bool {
    !skip_data_sync && needs_data_sync(event_type)
}

/// M25·B4 收尾第 ③ 段的三档决策结果。
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SyncPlan {
    /// 本轮**不回灌**（低频 + 视图参与脏集协议 + 脏集为空）。
    Skip,
    /// 只回灌列出的字段（低频 + 脏集非空）。
    Only(Vec<String>),
    /// 全量回灌 —— 与改造前逐字一致的那条路。
    Full,
}

/// 把「脏集读数 + 回归开关」折成本轮回灌档位（M25·判据 6 的可测形态）。
///
/// 抽成纯函数的理由与 [`should_sync_view`] / [`take_next_in`] 完全同款：`run_round` 需要真实视图
/// 与平台槽位，core 单测两者都没有，故只把**决策**拿出来直喂参数，执行侧留给 V2 实机与夹具。
///
/// `dirty` = [`WidgetFactory::view_dirty_fields`](crate::ui::widget_factory::WidgetFactory::view_dirty_fields)
/// 的读数，其三态必须原样传进来：`None` 是**「未知」**（视图未参与协议 / 未挂 `view_ref` / 锁被
/// 回调持着而让路），不是「没有脏字段」——把未知折成 Skip 就是静默丢数据，故折成 `Full`。
/// `strict` = `HYGUI_SYNC_STRICT`：只用于把档位**退回全量**（回归保险），不参与任何其他判断。
pub(crate) fn plan_view_sync(dirty: Option<Vec<String>>, strict: bool) -> SyncPlan {
    match (strict, dirty) {
        // 显式要求全量：脏集读数作废（对照面）。以及「未知 ⇒ 宁可多回灌」。
        (true, _) | (false, None) => SyncPlan::Full,
        (false, Some(fields)) if fields.is_empty() => SyncPlan::Skip,
        (false, Some(fields)) => SyncPlan::Only(fields),
    }
}

/// 调度器队列逻辑单测（D4 全序 + 护栏）。
///
/// 只测**纯逻辑**（`push` / `take_next_in` / 无槽位时的串行兜底）：全局 `STATE` 只有在平台
/// 注入 [`TaskOps`](crate::platform::TaskOps) 槽之后才会被写入，而 core 单测进程里没有人注入
/// （平台 backend 不在本测试二进制内），故那侧路径留给四端手测与夹具 ④ 号按钮。
#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::callback::CallbackHandler;
    use crate::ui::view::View;
    use async_trait::async_trait;

    /// 空视图：只为造出 `ViewRef`（`Arc<AsyncMutex<Box<dyn View>>>`），不参与任何断言。
    struct NullView;

    #[async_trait]
    impl CallbackHandler for NullView {}

    #[async_trait]
    impl View for NullView {
        fn get_ui_content(&self) -> &str {
            ""
        }
        fn get_ui_name(&self) -> &str {
            "NullView"
        }
    }

    fn null_view_ref() -> ViewRef {
        Arc::new(tokio::sync::Mutex::new(Box::new(NullView) as Box<dyn View>))
    }

    /// 造一条排队项：`item_index` 当作序号，便于断言顺序与「合并取了哪一个」。
    fn item(handler: &str, event_type: EventType, widget_id: u64, seq: usize) -> PendingCallback {
        item_with_sync(handler, event_type, widget_id, seq, false)
    }

    /// [`item`] 的完整版：带上 `skip_data_sync`（M23·G8-B 后台任务回投专用维度）。
    fn item_with_sync(
        handler: &str,
        event_type: EventType,
        widget_id: u64,
        seq: usize,
        skip_data_sync: bool,
    ) -> PendingCallback {
        let mut event = Event::new(event_type, widget_id);
        event.item_index = Some(seq);
        PendingCallback {
            handler: handler.to_string(),
            view_ref: null_view_ref(),
            event,
            skip_data_sync,
        }
    }

    /// 队列里当前所有序号（顺序即出队顺序）。
    fn seqs(st: &State, view_id: ViewId) -> Vec<usize> {
        st.queues
            .get(&view_id)
            .map(|q| q.iter().map(|p| p.event.item_index.unwrap()).collect())
            .unwrap_or_default()
    }

    /// 同视图入队必须保持到达顺序——这是「同视图两次回调全序」的队列侧依据。
    #[test]
    fn push_keeps_arrival_order_per_view() {
        let mut st = State::default();
        let vid = 1;
        for i in 0..5 {
            push(&mut st, vid, item("on_click", EventType::Click, 7, i));
        }
        assert_eq!(seqs(&st, vid), vec![0, 1, 2, 3, 4]);

        // 跨视图互不串队（跨视图并行、同视图全序）。
        push(&mut st, vid + 1, item("on_click", EventType::Click, 7, 100));
        assert_eq!(seqs(&st, vid), vec![0, 1, 2, 3, 4]);
        assert_eq!(seqs(&st, vid + 1), vec![100]);
    }

    /// 绝对量语义的高频事件（移动/拖拽/滚动）按「同件同类取最新」合并；滚轮必须逐条保留
    /// （其 value 是增量 delta）。
    #[test]
    fn push_coalesces_pointer_moves_but_not_wheel() {
        let mut st = State::default();
        let vid = 2;
        for i in 0..3 {
            push(&mut st, vid, item("on_move", EventType::MouseMove, 9, i));
        }
        assert_eq!(seqs(&st, vid), vec![2], "MouseMove 应合并为只剩最新一条");

        // 不同类型不合并；不同组件不合并。
        push(&mut st, vid, item("on_drag", EventType::MouseDrag, 9, 10));
        push(&mut st, vid, item("on_move", EventType::MouseMove, 11, 20));
        assert_eq!(seqs(&st, vid), vec![2, 10, 20]);

        // 合并必须保持原位置（否则「按下 -> 移动 -> 抬起」的相对顺序会被打乱）。
        push(&mut st, vid, item("on_click", EventType::Click, 9, 30));
        push(&mut st, vid, item("on_move", EventType::MouseMove, 9, 40));
        assert_eq!(
            seqs(&st, vid),
            vec![40, 10, 20, 30],
            "MouseMove 合并须就地替换，且 Click 仍排在其后"
        );

        for i in 0..3 {
            push(&mut st, vid, item("on_wheel", EventType::Wheel, 9, 100 + i));
        }
        assert_eq!(
            seqs(&st, vid).iter().filter(|s| **s >= 100).count(),
            3,
            "Wheel 携带增量，合并等于丢滚动量"
        );

        // `Scroll` 的 value 是**绝对偏移**（非增量），与 MouseMove 同档：同件同类只留最新一条。
        // 滚动每帧都派发（含渐进/惯性动画落位），不合并就会让回调轮次数与积压事件数同步膨胀。
        // 用另一个视图，避免干扰上面那段「就地替换」的顺序断言。
        for i in 0..3 {
            push(&mut st, vid + 10, item("on_scroll", EventType::Scroll, 9, 200 + i));
        }
        assert_eq!(
            seqs(&st, vid + 10),
            vec![202],
            "Scroll 必须合并取最新偏移（handler 读到的仍是终态）"
        );
    }

    /// 溢出丢最旧：慢回调期间事件不得无界堆积（内存与「越滚越远的滞后」双重护栏）。
    #[test]
    fn push_drops_oldest_beyond_capacity() {
        let mut st = State::default();
        let vid = 3;
        let mut dropped = 0;
        // 用 Click（不合并）灌满：MAX_QUEUE_PER_VIEW 条 + 额外若干条。
        for i in 0..MAX_QUEUE_PER_VIEW + 5 {
            dropped += push(&mut st, vid, item("on_click", EventType::Click, 7, i));
        }
        assert_eq!(dropped, 5, "超出上限的 5 条应被丢弃");
        let got = seqs(&st, vid);
        assert_eq!(got.len(), MAX_QUEUE_PER_VIEW);
        assert_eq!(got.first().copied(), Some(5), "丢的必须是最旧的那批");
        assert_eq!(got.last().copied(), Some(MAX_QUEUE_PER_VIEW + 4));
    }

    /// 队列排空即在同一动作里清掉在途标记，且不留空队列壳。
    #[test]
    fn take_next_clears_inflight_when_queue_drains() {
        let mut st = State::default();
        let vid = 4;
        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        push(&mut st, vid, item("b", EventType::Click, 7, 1));
        st.inflight.insert(vid);

        assert_eq!(take_next_in(&mut st, vid).unwrap().handler, "a");
        assert!(st.inflight.contains(&vid), "队列非空时在途标记必须保留");
        assert_eq!(take_next_in(&mut st, vid).unwrap().handler, "b");
        assert!(
            take_next_in(&mut st, vid).is_none(),
            "排空后不得返回幽灵条目"
        );
        assert!(!st.inflight.contains(&vid), "排空须原子清掉在途标记");
        assert!(
            !st.queues.contains_key(&vid),
            "空队列要从表里移除，否则视图泄漏"
        );
    }

    /// 未注入 TaskOps（core 单测 / headless）时，`submit` 必须把回调**原样退回**，
    /// 由调用方就地串行执行——既不静默丢任务，也让单测无需真实平台。
    #[test]
    fn submit_returns_item_when_platform_has_no_task_ops() {
        let vid = 5;
        let got = CallbackScheduler::submit(vid, item("on_click", EventType::Click, 7, 0));
        assert!(
            got.is_some(),
            "无平台槽位时 submit 不应吞掉回调（静默丢任务曾是 wasm spawn 的教训）"
        );
        assert_eq!(got.unwrap().handler, "on_click");
        // 兜底路径完全不记账：不得留下队列或 in-flight 残留。
        let st = state();
        assert!(!st.queues.contains_key(&vid) && !st.inflight.contains(&vid));
    }

    /// `forget`（视图注销）必须同时清掉队列与在途标记，否则排队事件会跑一个已死视图。
    #[test]
    fn forget_drops_both_queue_and_inflight() {
        let vid = 6;
        {
            let mut st = state();
            push(&mut st, vid, item("a", EventType::Click, 7, 0));
            st.inflight.insert(vid);
        }
        CallbackScheduler::forget(vid);
        let st = state();
        assert!(!st.queues.contains_key(&vid));
        assert!(!st.inflight.contains(&vid));
    }

    /// 高频档表与回灌表**必须是同一张表**——两者现在共用一处 `matches!`，漂移在类型上不可能，
    /// 但「有人把它拆成两个列表」是可发生的回退，故用断言钉住。
    ///
    /// 顺带钉住处置分级的边界：点击类必须落在低频档，否则 M23·G8 的限流会丢用户交互
    /// （`perf::CB_THROTTLE_MIN` 文档里那条「低频离散事件永不进 L3」的实际生效处）。
    #[test]
    fn high_frequency_table_is_the_same_ruling_as_data_sync() {
        for et in [
            EventType::Scroll,
            EventType::Wheel,
            EventType::MouseMove,
            EventType::MouseDrag,
            EventType::Input,
        ] {
            assert!(is_high_frequency(et), "{et:?} 属每帧都来的高频档");
            assert!(!needs_data_sync(et), "{et:?} 高频 ⇒ 不得每帧全量回灌行数据");
        }
        for et in [
            EventType::Click,
            EventType::Confirm,
            EventType::Change,
            EventType::Close,
            EventType::KeyDown,
        ] {
            assert!(!is_high_frequency(et), "{et:?} 是离散交互，限流它 = 静默丢用户操作");
            assert!(needs_data_sync(et), "{et:?} 一次交互一条，回灌得起也该回灌");
        }
    }

    /// M23·G8-B 回投事件的收尾档位：**默认回灌**（结果写回模型后画面自动跟上），
    /// 但发起方用 `SyncMode::Never` 显式说了不算——两条判据是「与」关系（见 [`should_sync_view`]）。
    #[test]
    fn task_done_syncs_by_default_but_honours_explicit_skip() {
        assert!(
            needs_data_sync(EventType::TaskDone),
            "TaskDone 是离散回投、不入高频表 ⇒ 默认必须回灌，否则「后台算完、画面不动」"
        );
        assert!(should_sync_view(false, EventType::TaskDone), "默认档：回灌");
        assert!(!should_sync_view(true, EventType::TaskDone), "显式 skip：不回灌");
        // 高频档位优先：skip=false 也压不过「它是高频」，回灌不会因 G8-B 而回到每帧一次。
        assert!(!should_sync_view(false, EventType::Scroll), "滚动仍不回灌（M23·G1 的帧率护栏）");
        // 反方向同理成立：skip=true 对低频事件也生效（发起方是唯一能给离散回投关掉回灌的人，
        // 普通事件派发恒传 false，见 PendingCallback 字段文档）。
        assert!(!should_sync_view(true, EventType::Click), "任一判据说不回灌就不回灌");
        assert!(should_sync_view(false, EventType::Click), "两个判据都同意才回灌");
    }

    /// 每条后台任务结果都必须保留：`TaskDone` **不得**参与高频合并（丢一条 = 丢一次结果交付，
    /// 而 done handler 会因此等到 Stale）。
    #[test]
    fn task_done_is_never_coalesced() {
        let mut st = State::default();
        let vid = 7;
        for i in 0..3 {
            push(&mut st, vid, item_with_sync("on_export_done", EventType::TaskDone, 9, i, true));
        }
        assert_eq!(seqs(&st, vid), vec![0, 1, 2], "回投事件逐条保留，合并等于丢结果");
        assert!(
            st.queues.get(&vid).unwrap().iter().all(|p| p.skip_data_sync),
            "skip 结论必须随队列项一起搬运（它来自发起方的 SyncMode）"
        );
    }

    /// M25·**判据 6**（三档交叉）：收尾第 ③ 段的档位必须在「高频 / 空脏集 / 非空脏集」三档上
    /// 各自正确，且 `HYGUI_SYNC_STRICT` 只会把档位**退回全量**。
    ///
    /// 与 [`should_sync_view`] / `take_next_in` 同款取舍：`run_round` 要真实视图与平台 TaskOps
    /// 槽位，core 单测两者都没有，故只把**决策**折成纯函数直喂参数。「非空脏集时确实只回灌这些
    /// 字段」的执行侧由 `widget_factory::min_replay_tests` 的脏集三态那条 + V2 实机读数兜住。
    #[test]
    fn view_sync_plan_covers_the_three_tiers_and_strict_fallback() {
        let fields = |names: &[&str]| -> Vec<String> { names.iter().map(|s| s.to_string()).collect() };

        // 档 1（高频 ⇒ 不回灌）不归本函数管：`should_sync_view` 说不回灌时根本不会走到决策。
        assert!(!should_sync_view(false, EventType::Scroll), "高频仍由上游短路，本函数无从参与");

        // 档 2（低频 + 参与脏集协议 + 脏集为空）⇒ 跳过整轮。
        assert_eq!(plan_view_sync(Some(vec![]), false), SyncPlan::Skip, "空脏集 ⇒ 整轮回灌跳过");

        // 档 3（低频 + 脏集非空）⇒ 只回灌名单内的字段，且名单**原样搬运**（不得排序/去重/丢项）。
        assert_eq!(
            plan_view_sync(Some(fields(&["rows", "tree_data"])), false),
            SyncPlan::Only(fields(&["rows", "tree_data"])),
            "非空脏集必须折成脏字段名单，且顺序内容都不得改动"
        );

        // 最危险的一档（反向）：读不到脏集 = **「未知」**（未参与协议 / 未挂 view_ref / 锁被
        // 回调持着而让路），绝不能折成 Skip —— 那等于静默丢数据，是判据 6 唯一不可原谅的反例。
        assert_eq!(plan_view_sync(None, false), SyncPlan::Full, "「未知」必须退回全量");

        // 回归保险：strict 下任何读数都作废并退回全量（对照面，用于 V2 实机做等量比对）。
        assert_eq!(plan_view_sync(None, true), SyncPlan::Full);
        assert_eq!(plan_view_sync(Some(vec![]), true), SyncPlan::Full, "strict 连「跳过整轮」也不允许");
        assert_eq!(plan_view_sync(Some(fields(&["rows"])), true), SyncPlan::Full);
    }
}
