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
//! （见 [`defer_service_if_reentrant`]），语义从「死等」变成「下帧生效」。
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
//! `apply_layout_bindings` / `apply_attr_bindings_min`（新增的字段级最小重放，
//! 回调收尾的实际入口；全量入口仍留在表里供 `UpdateRegion` / `SyncViewData` 使用）。
//!
//! ****：同一个判据再多一维——生命周期钩子 `View::on_update` 也由
//! 框架持着 `view_ref` 调用（`WidgetFactory::on_dirty_update`），业务在那里 `await` 上述四个服务
//! 过去是**静默空操作**。现由 [`scoped_lifecycle`] 建立第二个 task_local 作用域，`defer_*` 认出
//! 钩子上下文后**不转投消息**（`SyncViewData` 臂末尾的 `render_dirty_window` 会再次调到
//! `on_dirty_update`，无条件写在 `on_update` 里的一行请求就是每帧消息环），而是记进位掩码，
//! 由调用点在 guard 释放后**就地补做**被请求的那几步。一次钩子至多补做一遍、补做不再设作用域，
//! 故环在结构上不存在。
//!
//! ## 停摆自检与在途兜底
//!
//! 现场形态是「渲染与输入同步链照常，所有视图的异步回调全灭」，而当时**没有任何一行日志能
//! 回答最基本的一问**：任务没被轮询，还是 parked 在某个 await。本模块因此做了三件事——
//! 1. **阶段探针**（[`Probe`] / [`note_phase`]）：每个让出点前标一次阶段，停摆时把
//!    「视图 × 阶段 × 停留时长 × 队列深度 × 已完成轮次」一次打出。日志契约（`phase=` 取值）：
//!    `spawned` / `wait-view-lock` / `in-callback` / `in-replay` / `in-data-sync` / `in-redraw`
//!    / `draining`。完全没有 `perf|callback.stall` 行 = 没被轮询；有 = 读 `phase=` 即知卡在
//!    哪个 await；多个视图卡在同一种 `phase` 则指向锁环而不是单点卡死。
//! 2. **在途兜底**（[`InflightGuard`]）：`inflight` 漏清就是「该视图此后只入队」那个永久死法，
//!    故把回收挂在 `Drop` 上（panic / 取消 / 正常跑完三种死法都经过它），并在「队列非空却退出」
//!    时补一个排水任务；`spawn_ui` 失败也一律反认领，条目留在队列里不丢。
//! 3. **泵尾让出**（[`has_backlog`]，调用点在 `app::Application::handle_ui_message`）：不再把
//!    「回调被轮询」寄托在「泵恰好 park 在 `recv()`」上。
//!
//! ⚠ 自检寄生在**提交路径**上而非常设定器：本模块不做 `tokio_with_wasm as tokio` 重定向
//! （模块头 task_local 那段说明），起不了定时器；而「点什么都没反应」必然伴随用户继续点击，
//! 于是每次提交顺手看一次时间戳就够了（`probes` 为空时只多一次 `is_empty`）。告警冷却见
//! [`STALL_REARM_MS`]，阈值旋钮是 [`perf::stall_callback_ms`](crate::common::perf::stall_callback_ms)。
//!
//! ## 在途 await 的抢占式取消
//!
//! 停摆检测此前已做成**可诊断、可报警**，但只能报警：合作式令牌只在取件点
//! （[`take_tick_in`]）被读，而任务 parked 在一个不再被 poll 的 `await` 里时，那个检查点
//! 永远到不了。本项补最后一环：
//! 1. **可唤醒令牌**（[`CancelToken`]）：`AtomicBool` + `tokio::sync::Notify`。置位即
//!    `notify_one()`，任务**立刻被调度回来**；`Notify` 的 permit 语义保证「置位早于注册等待」
//!    也不丢唤醒。
//! 2. **每轮竞速**（[`run_view_queue`]）：`run_round` 与 `token.wait_cancelled()` 做
//!    `tokio::select!`；取消胜出 ⇒ drop 掉这一轮的 future，回调体在它的让出点被丢弃、
//!    `view_ref` 锁随 guard 归还。
//! 3. **取消收尾**（[`purge_cancelled_in`]）：清队列 / 在途 / 令牌，探针改标 `cancelled`，
//!    并打一条 `perf|callback.cancel`；[`InflightGuard`] 随后看到「队列已空」⇒ 不刷 error、
//!    不补排水。
//!
//! ⚠ 边界（如实声明）：**同步死循环取消不了**（`select!` 的取消分支压根没机会被 poll）；
//! 取消会丢弃正在写的半成品状态，业务需自行幂等；触发面只有看门狗判死
//! （见 [`crate::app::watchdog`]），正常慢回调零影响。
//!
//! ## 把取消交给业务（对外门面）
//!
//!  的取消链此前**只对内**：令牌与「当前在跑哪个视图」全是 `pub(crate)`，业务回调既问不到
//! 「我是不是要被打断了」，也没法在被打断时把半成品收拾干净。 逐项补的都是这条链的**出口**，
//! **不改取消机制本身**：
//! 1. [`CancelHandle`]：回调体里取到的句柄，`is_cancelled()` / `cancelled().await` / `view_id()`，
//!    与判死链路的令牌是**同一个 `Arc`**（不新建第二条取消链）。
//! 2. [`current_cancel_handle`]：唯一取法。载体是只包住 `invoke_callback` 那一下的 task_local，
//!    **不覆盖收尾三段**——绑定重放/数据回灌/补投渲染不是业务代码，不该在「业务已取消」的
//!    上下文里跑。
//! 3. [`CancelScope`]：登记式清理。被 drop 时若令牌已置位就执行闭包，正常返回则静默；
//!    `disarm()` 显式放弃。
//! 4. [`CancelScope::deadline`] / [`CancelScope::arm_deadline`]（**G4 · 按回调的超时预算**，A5）：
//!    业务自己声明「这一步最多值多少毫秒」，到点由 [`CancelToken::wait_cancelled`] 折算成一次
//!    **真实取消**（置位 + 唤醒），于是本轮在下一个让出点被 drop —— 不必等看门狗的全局阈值
//!    （`HYGUI_CB_DEADLOCK_MS` 是进程一个值，答不出「这个导入只许花 2 秒」）。
//! 5. [`CancelHandle::last_cancel`] / [`CancelHandle::last_phase`] / [`CancelHandle::rounds`]
//!    （**G5 · 取消现场回传**，C3）：数据源就是那条 [`CancelReport`] 队列（**不另建一份存储**），
//!    句柄按 `view_id` **peek** 本视图最近一条 ⇒ 业务在下一轮回调里能问出「上一轮我是断在哪一步、
//!    跑了几轮、丢了几条积压」。
//!
//! ⚠ 边界（如实声明）：取消仍是**协作式**的——句柄只能让业务自己「在让出点提前收摊」，不能让
//! 同步死循环停下；`CancelScope` 依赖 `select!` 真的 drop 掉本轮 future（已保证），
//! 若业务把 future `mem::forget` 掉或转投到别的任务上跑，清理不会触发。
//! 超时预算同样**只在让出点生效**（它与取消共用同一条竞速分支，没有第二种抢占手段），
//! 且 G5 读的是那条**共享**回执队列：业务若已用 [`take_cancel_reports`] 取走补偿线索，
//! 同一现场不会留在句柄里（两个消费口、一份数据，不重复存）。
//!
//! ## 定点取消与丢弃回执
//!
//! 早期的取消是**全量广播**：判死时遍历令牌表，把所有在途视图一起打掉。多视图并发时这是一把
//! 钝刀——一个视图的真卡死会把旁边正常跑收尾的视图一起清空积压，而「被丢掉的十次点击」事后
//! 也没有任何可读记录。本项补两件事（取消机制本身不动）：
//! 1. [`cancel_stalled_best_effort`]：先找**真停摆者**（`phase=in-callback` 且 `held` 最长），
//!    命中就只置位它；一条 `in-callback` 都没有才回退全量（此时卡点在框架侧，定点已无意义）。
//!    对外的直接入口是 [`cancel_view_callbacks`]（`global_api::cancel_view_callbacks`）。
//! 2. [`take_cancel_reports`]：[`purge_cancelled_in`] 在丢积压的同时把 [`CancelReport`] 写进
//!    进程级回执队列（上限 [`CANCEL_REPORT_CAP`]，溢出只计数不堆积），业务据此做补偿。
//!
//! ⚠ 边界：回执只说明「丢了什么」，**不含被丢事件本身**（载荷在 purge 时已 drop）；要逐条重放
//! 请在提交侧自己留档。回执是补偿线索而非事件日志，故有上限、也不保证覆盖每一次取消。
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
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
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

    // （**改造版**）：「本任务正持着 `view_id` 的 `view_ref` 跑生命周期
    // 钩子」的载体，第二位是钩子体请求过的**降级服务位掩码**。载体与 CALLBACK_VIEW 同形、同一
    // 失效边界（poll 区间内可见），判据天然与回调侧一致。
    static LIFECYCLE_HOOK: (ViewId, Arc<AtomicUsize>);
}

/// 在「本任务正在为 `view_id` 跑回调体」的上下文中执行 `fut`，并回报它**让出过几次**。
///
/// 由 [`WidgetFactory::invoke_callback`](crate::ui::widget_factory::WidgetFactory::invoke_callback)
/// **只包住回调本体**：收尾的绑定重放 / 数据回灌必须留在作用域外，否则框架自己的收尾三段也会被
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
/// -B 的发起端用它确定「后台任务的 done 该投回哪个视图」：在回调里发起时这个值比
/// [`Application::get_current_view_id`](crate::app::app::Application::get_current_view_id) 更准
/// ——后者反映的是**当前窗口**，多窗口并发时两件事可能不在一个视图上（task_local 随任务传播，
/// 判据与 `defer_service_if_reentrant` 同源，见模块头 Phase 3 的说明）。
pub(crate) fn current_callback_view() -> Option<ViewId> {
    CALLBACK_VIEW.try_with(|current| *current).ok()
}

/// 「当前回调正等待外部模态系统」的租约表：`view（None = 全局） → 活跃租约数`。
///
/// 典型场景：原生文件/目录/保存对话框、系统权限弹窗。这类等待的时长由**用户**决定，
/// 在探针上与「用户代码卡死」长得完全一样（同一 `phase=in-callback`、泵心跳同样可能静止），
/// 但它既不是缺陷，也不该被 `callback.stall` / `callback.deadlock` 判死并取消。
///
/// 租约只由 [`begin_external_wait`] 返回的 guard 维护；所有读取点一律 `try_lock`，
/// 看门狗线程绝不为此阻塞（与 `STATE` 同一条铁律）。
#[cfg(not(target_arch = "wasm32"))]
static EXTERNAL_WAITS: Lazy<Mutex<HashMap<Option<ViewId>, usize>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// 登记一次「外部模态等待」并返回一个随析构自动撤销的租约。
///
/// 在回调体内 await 原生对话框前持有它即可：租约存续期间该视图不参与停摆告警、
/// 不被看门狗定点/全量取消，看门狗的泵心跳静止计时也会暂停（避免把模态等待时长算进判死）。
/// 嵌套持有同一视图的多个租约按引用计数处理；在回调体外调用时仅登记一条全局租约
/// （无视图归属，同样能暂停全局误判，但不会给任何视图开豁免）。
#[must_use = "租约必须在等待期间持有；立即丢弃等于没有登记"]
pub struct ExternalWaitGuard {
    #[cfg(not(target_arch = "wasm32"))]
    view: Option<ViewId>,
}

impl ExternalWaitGuard {
    /// 撤销本租约（幂等，`Drop` 自动调用）。
    pub fn release(mut self) {
        self.drop_impl();
    }

    fn drop_impl(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        let key = self.view.take();
        if let Ok(mut waits) = EXTERNAL_WAITS.try_lock()
            && let Some(count) = waits.get_mut(&key)
        {
            *count = count.saturating_sub(1);
            if *count == 0 {
                waits.remove(&key);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = self;
        }
    }
}

impl Drop for ExternalWaitGuard {
    fn drop(&mut self) {
        self.drop_impl();
    }
}

/// 登记一次外部模态等待（详见 [`ExternalWaitGuard`]）。
pub fn begin_external_wait() -> ExternalWaitGuard {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let view = current_callback_view();
        if let Ok(mut waits) = EXTERNAL_WAITS.try_lock() {
            *waits.entry(view).or_insert(0) += 1;
        }
        ExternalWaitGuard { view }
    }
    #[cfg(target_arch = "wasm32")]
    {
        ExternalWaitGuard {}
    }
}

/// 是否有任一外部模态等待租约生效（看门狗据此暂停泵心跳静止计时）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn has_external_wait() -> bool {
    EXTERNAL_WAITS.try_lock().is_ok_and(|w| !w.is_empty())
}

/// 指定视图是否持有外部模态等待租约（停摆告警 / 定点取消据此豁免）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn is_external_waiting(view: ViewId) -> bool {
    EXTERNAL_WAITS.try_lock().is_ok_and(|w| w.contains_key(&Some(view)) || w.contains_key(&None))
}

/// 框架服务入口的**重入降级**：若调用者正是持有该视图回调锁的任务、或正在该视图的生命周期
/// 钩子里跑，则拦下本次请求并返回 `true`（调用方须立即 `return`）；否则返回 `false`，
/// 调用方按原路径同步做完。
///
/// 为什么必须降级而不是让它 `lock().await`：回调体正持着这把 `view_ref` 异步锁，同一个任务再
/// await 它即与自身构成环——永久 park、界面无响应且无法恢复。转投后本调用**立即返回**，
/// 回调里那行 `.await` 的写法与文档口径都不用改（只保留一套 async API）。
///
/// 转投目标是 [`UiMessage::SyncViewData`](crate::event::UiMessage::SyncViewData)，其处理臂本就
/// 做完「数据回灌 + 属性绑定 + 布局绑定」三步，故三个入口共用同一条消息即可，不新增消息变体。
/// 生效时刻是泵下一次取消息（回调让出点或跑完之后），即「下帧生效」。
///
/// 后本函数有**两个上下文分支，补救方式不同**：回调那一支照旧
/// 转投消息（下帧生效），生命周期钩子那一支改为只记位、由 [`WidgetFactory::on_dirty_update`]
/// 在锁放手后**就地补做**（本轮生效）。参数 `service` 就是给后一支挑明「被拦下的是哪一步」。
pub(crate) fn defer_service_if_reentrant(view_id: ViewId, service: DeferredService) -> bool {
    if in_callback_for(view_id) {
        WidgetFactory::request_data_sync(view_id);
        // 可观测性：重入降级发生在「回调写了不该写的自等待」时，默认日志不刷屏（门关零开销），
        // `HYGUI_PERF=1` 下每次一条，便于把「靠降级才没卡死」的调用点在验收期揪出来。
        crate::common::perf::mark("callback.reentrant", 0, &format!("view={}", view_id));
        return true;
    }
    // 生命周期钩子（`View::on_update`）同样持着本视图的 `view_ref`，
    // 改造前在那里 `await sync_view_data(自己)` 是**静默空操作**——降级判据只认回调上下文，走不到
    // 这种上下文，于是让路版 `try_lock` 拿不到锁、不报错也不做事。现在记位后由
    // [`WidgetFactory::on_dirty_update`] 在**释放视图锁之后**当场补做，把静默失效变成「本轮生效」。
    //
    // ⚠ 为什么这里**绝不**沿用回调那一支的「转投 `SyncViewData` 消息」（早期方案）：
    // `SyncViewData` 的处理臂末尾会调 `render_dirty_window`，而它的收尾正是 `on_dirty_update`
    // ⇒ `on_update` 里请求回灌 → 消息 → 脏渲染 → `on_update` → 又请求…… 业务只要把这一行
    // 无条件写在 `on_update` 里（很常见的写法），就得到一个**每帧全量回灌**的消息环——比原来
    // 的「不刷新」严重一个量级。改为「同一次钩子调用内至多补做一遍、且补做路径不再设作用域」
    // 后，环在结构上不存在：补做是就地 await，不投递任何消息。
    if note_lifecycle_defer(view_id, service) {
        crate::common::perf::mark(
            "callback.reentrant-in-hook",
            0,
            &format!("view={view_id} svc={service:?}"),
        );
        return true;
    }
    false
}

/// 被重入降级拦下的框架服务。位值即 [`LIFECYCLE_HOOK`] 掩码里的一位，
/// 三个入口与模块头「需要降级的四个」清单一一对应（两个 `apply_attr_bindings*` 共用一位，
/// 补做时统一走全量重放——它是 min 的超集，不会少推）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DeferredService {
    /// `WidgetFactory::sync_view_data` / `sync_view_data_for`：模型行数据回灌
    DataSync = 1,
    /// `WidgetFactory::apply_attr_bindings` / `apply_attr_bindings_min`：`{{}}` 属性绑定重放
    AttrReplay = 2,
    /// `WidgetFactory::apply_layout_bindings`：布局绑定重放（可能触发整树重建，代价最高）
    LayoutReplay = 4,
}

impl DeferredService {
    /// 本服务在掩码里占的那一位（[`scoped_lifecycle`] 的第二个返回值按它做与运算）。
    pub(crate) fn bit(self) -> usize {
        self as usize
    }
}

/// 在「本任务正持着 `view_id` 的视图锁跑生命周期钩子」的上下文中执行 `fut`，
/// 返回 `(钩子输出, 钩子请求过的降级服务位掩码)`。
///
/// 与 [`scoped`] 的分工：那个包住**回调体**（重入即转投消息，下帧生效），这个包住
/// **钩子体**（重入只记位，由调用点在 guard 释放后就地补做）。两者判据相同、补救不同，
/// 差异的理由见 [`defer_service_if_reentrant`] 里那段「消息环」说明。
///
/// ⚠ 同样**只包钩子本体**：补做的三步必须留在作用域外，否则它们自己又会被判为重入。
pub(crate) async fn scoped_lifecycle<F>(view_id: ViewId, fut: F) -> (F::Output, usize)
where
    F: std::future::Future,
{
    let mask = Arc::new(AtomicUsize::new(0));
    let output = LIFECYCLE_HOOK.scope((view_id, mask.clone()), fut).await;
    (output, mask.load(Ordering::Relaxed))
}

/// 若本任务正持着 `view_id` 的视图锁跑钩子，则把 `service` 记进掩码并返回 true。
/// 未建立作用域（泵侧、单测、后台线程）或钩的是别的视图 ⇒ false（不降级，照常同步做完）。
fn note_lifecycle_defer(view_id: ViewId, service: DeferredService) -> bool {
    LIFECYCLE_HOOK
        .try_with(|(current, mask)| {
            if *current != view_id {
                return false;
            }
            mask.fetch_or(service.bit(), Ordering::Relaxed);
            true
        })
        .unwrap_or(false)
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
    /// -B：**显式**跳过收尾的模型数据回灌（true = 本轮不回灌）。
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
    /// 每视图回调任务的**阶段探针**。只在有在途任务期间存在，
    /// 任务正常排空即移除（见 [`finish_task_in`]），不随导航次数增长。
    probes: HashMap<ViewId, Probe>,
    /// 每视图的**取消令牌**（→）。首次提交/取件时建（未取消），
    /// 看门狗判死时置位并**唤醒**该视图任务：除「轮间补查」外，[`run_view_queue`] 每轮还用它
    /// 与 `run_round` 竞速，故 parked 在 await 里的任务同样能被打断。
    /// 排空/取消/注销时一并移除，不随导航增长。
    cancels: HashMap<ViewId, Arc<CancelToken>>,
    /// 取消回执队列：[`purge_cancelled_in`] 每次真丢掉东西时写一条，等业务
    /// [`take_cancel_reports`] 取走。上限 [`CANCEL_REPORT_CAP`]，溢出丢最旧的并计数。
    reports: VecDeque<CancelReport>,
    /// 溢出丢弃的回执条数（进程级累计；`take_cancel_reports` **不**清零，它是「有没有人读」
    /// 的另一种证据）。
    reports_dropped: u64,
}

static STATE: Lazy<Mutex<State>> = Lazy::new(|| Mutex::new(State::default()));

// ========== 泵心跳与停摆看门狗 ==========
//
// 的自检寄生在 `submit`（有人点击才扫一眼探针），留下两格盲区：用户「点什么都没反应后
// 停止点击」时无 submit ⇒ 免检；泵/UI 线程整体死（同步死循环 / `block_on` 被打死）⇒ submit
// 根本不跑 ⇒ 全免检。这里补两格：
// - 泵内探针重查（[`probe_stall_tick`]）：每轮泵消息节流扫一次，**不依赖 submit**（关a）；
// - 外部看门狗（[`crate::app::watchdog`]）：观察 [`HEARTBEAT`]，泵真死时告警。
// native 恒有 33ms `LoadingTick` 驱动泵 ⇒ 心跳只在泵真死时停摆，是可靠存活信号；
// web 单线程下同步死循环连浏览器一起冻，结构性不可检（见 watchdog 模块头，不假装兜住）。

/// 泵消息计数：每轮 `Application::handle_ui_message` 尾（经 [`on_pump_round`]）自增。
static HEARTBEAT: AtomicU64 = AtomicU64::new(0);

/// 上次泵内探针重查的时刻（ms since [`PROBE_START`]），节流用。
#[cfg(not(target_arch = "wasm32"))]
static LAST_PROBE_MS: AtomicU64 = AtomicU64::new(0);

/// 泵内探针重查的时间基准。
#[cfg(not(target_arch = "wasm32"))]
static PROBE_START: Lazy<std::time::Instant> = Lazy::new(std::time::Instant::now);

/// 泵内探针重查的最小间隔（ms），~2 次/秒。
#[cfg(not(target_arch = "wasm32"))]
const PROBE_TICK_MS: u64 = 500;

/// 取调度器状态锁。
///
/// 这是一把 std 同步锁且只在同步栈内短暂持有，中毒只可能来自本模块自身的 panic；此时继续
/// 执行（`unwrap_or_else(poisoned)`）比整条 UI 线程跟着崩更有价值——队列数据本身并未撕裂。
fn state() -> MutexGuard<'static, State> {
    STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// [`state`] 的非阻塞版本（a）：拿不到锁返回 `None` 而**不阻塞调用者**。
///
/// 唯一调用方是看门狗：泵若死在「持着 `STATE` 锁的同步循环」里，阻塞式 `state()` 会把看门狗
/// 一起拖死（连告警都发不出）。这里失败即降级，绝不让观察者成为第二个受害者。
#[cfg(not(target_arch = "wasm32"))]
fn try_state() -> Option<MutexGuard<'static, State>> {
    STATE.try_lock().ok()
}

/// 回调并发调度器（无实例：状态进程级，与 `VIEW_REGISTRY` 同款生命周期）。
pub(crate) struct CallbackScheduler;

// ========== 阶段探针与停摆自检 ==========
//
// 现场形态：「渲染与输入同步链照常，所有视图的异步回调全灭」，而当时**没有任何一行日志能
// 回答最基本的一问**：任务没被轮询，还是 parked 在某个 await。台账自己在取证第 5 条也承认
// 「纯饿死模型存在自洽性疑点」（LoadingTick 本身就是同一条 Runtime 上的 spawn 任务，它照旧
// 33ms 一跳 ⇒ 任务确实被轮询，饿死说不圆）。
//
// 本轮不复现就不猜根因，改成把**可诊断性**做进去：每一处让出点前标一次阶段、记下进入时刻，
// 停摆时直接把「视图 × 阶段 × 停留时长 × 队列深度 × 已完成轮次」打出来。上面那两种病因自此
// 一行可分：完全没有 `callback.stall` 行 = 没被轮询；有 = 读 `phase=` 即知卡在哪个 await，
// 多个视图卡在同一种 phase 则指向锁环而不是单点卡死。

/// 回调任务当前停在哪个阶段（[`Probe`] 的一维）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    /// 任务已 spawn，尚未进入第一轮。
    Spawned,
    /// 正等 `view_ref` 异步锁（回调体要 `&mut Box<dyn View>`，只能来自它的 guard）。
    WaitViewLock,
    /// 回调体执行中（用户代码里的 await 全算在这一档）。
    InCallback,
    /// 收尾 ①②：`{{}}` 属性 / 布局绑定重放。
    InReplay,
    /// 收尾 ③：模型行数据同步（`sync_view_data`，整表 clone + 重建缓存）。
    InDataSync,
    /// 收尾补投脏渲染（`request_redraw_dirty_for_view`）。
    InRedraw,
    /// 本轮结束，正在取下一条。
    Draining,
    /// 该视图这一轮被**取消**。它是取消日志的契约值：`perf|callback.cancel` 恒以
    /// `phase=cancelled` 输出，而「真正卡在哪一档」由同一行的 `was=` 给出（探针在回收前取快照）。
    Cancelled,
}

impl Phase {
    /// 阶段名，写进停摆快照供 grep。**改字符串等于改日志契约**，须同步文档与取证脚本。
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Phase::Spawned => "spawned",
            Phase::WaitViewLock => "wait-view-lock",
            Phase::InCallback => "in-callback",
            Phase::InReplay => "in-replay",
            Phase::InDataSync => "in-data-sync",
            Phase::InRedraw => "in-redraw",
            Phase::Draining => "draining",
            Phase::Cancelled => "cancelled",
        }
    }
}

/// 一个视图的回调任务探针。
struct Probe {
    phase: Phase,
    /// 进入当前阶段的时刻。同阶段重复标注**不**重置它，否则「停留多久」永远读不出来
    /// （收尾补投这类一帧内被标好几次的位置尤其如此）。
    since: crate::common::time_compat::Instant,
    /// 当前这一轮的 handler 名（停摆快照里唯一能指名道姓的东西）。
    handler: String,
    /// 已完成的回调轮数。`rounds=0` 且已停留超阈 = 「起任务后首轮就没走完」，
    /// 与「跑了很久之后卡住」是两类病，必须在日志里分开。
    rounds: u64,
    /// [`crate::common::perf::cb_trace`] 开启时，本轮回调**进入那一刻**抓的栈（P1b）。
    /// 用于停摆 dump 里定位「卡住的这条调用链」，默认关闭故恒 None。
    #[cfg(not(target_arch = "wasm32"))]
    entry_bt: Option<String>,
    /// 上次停摆告警时刻（冷却，见 [`is_stalled`]）。
    warned: Option<crate::common::time_compat::Instant>,
}

/// 同一视图两次停摆告警的最小间隔（ms）。
///
/// 停摆是持续状态而非瞬时事件：用户还会继续点，每一次提交都会重新命中判据，不设冷却
/// 就是每点一次刷一行同质告警。取 10s 与 [`crate::common::perf::CB_WINDOW_US`] 同量级
/// ——够短能在现场等到下一次，够长不至于盖掉别的日志。
const STALL_REARM_MS: u128 = 10_000;

/// 停摆判据（纯函数，门禁直喂参数）：在任务于当前阶段停留 `held_ms`，且距上次告警
/// 不少于 [`STALL_REARM_MS`]（无历史告警视为可告）。
///
/// 阈值取 [`crate::common::perf::stall_callback_ms`] 而不是入参：它是进程级旋钮（env 一次
/// 读定），把它当参数传只会让单测「测的是自己喂的那个数」而不是线上真用的那个。
pub(crate) fn is_stalled(held_ms: u128, since_last_warn_ms: Option<u128>) -> bool {
    held_ms >= crate::common::perf::stall_callback_ms()
        && since_last_warn_ms.is_none_or(|gap| gap >= STALL_REARM_MS)
}

/// 一条停摆读数（[`stalled_rows_in`] 的产出，字段全展开便于断言）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StallRow {
    pub(crate) view_id: ViewId,
    /// [`Phase::as_str`] 的取值（存字串而非枚举：快照是日志正文的一部分，可直接比对）。
    pub(crate) phase: &'static str,
    pub(crate) held_ms: u128,
    pub(crate) handler: String,
    /// 该视图队列里还有多少条没跑（不含正在跑的这一条）。
    pub(crate) queued: usize,
    pub(crate) rounds: u64,
}

/// 扫出「有在途任务且已在同一阶段停过阈值」的**全部**视图，并顺手记本次告警时刻。
///
/// 为何不只报本次提交的那个视图：现场是**跨视图同灭**，只报一个看不出「几个视图卡在同一个
/// phase」——那正是区分「单视图自锁」与「全局卡死」的唯一线索，而这条线索在事后无法重建。
fn stalled_rows_in(st: &mut State, now: crate::common::time_compat::Instant) -> Vec<StallRow> {
    let mut rows = Vec::new();
    for (view_id, probe) in &mut st.probes {
        // 探针只在有在途任务期间存在；再确认一次 `inflight`，避免「刚排空但探针待回收」的窗口误报。
        // 持有外部模态等待租约的视图（原生文件选择器等）由用户决定时长，不算停摆。
        if !st.inflight.contains(view_id)
            || (cfg!(not(target_arch = "wasm32")) && is_external_waiting(*view_id))
        {
            continue;
        }
        let held_ms = now.saturating_duration_since(probe.since).as_millis();
        if !is_stalled(held_ms, probe.warned.map(|w| now.saturating_duration_since(w).as_millis())) {
            continue;
        }
        probe.warned = Some(now);
        rows.push(StallRow {
            view_id: *view_id,
            phase: probe.phase.as_str(),
            held_ms,
            handler: probe.handler.clone(),
            queued: st.queues.get(view_id).map(|q| q.len()).unwrap_or(0),
            rounds: probe.rounds,
        });
    }
    //  HashMap 遍历序不定，而日志要能逐行对比 ⇒ 按停留时长降序（最久的在前，即「首个卡住的」）。
    rows.sort_by_key(|r| std::cmp::Reverse(r.held_ms));
    rows
}

/// 停摆快照的日志正文（纯函数）：焦点视图在前，其余卡住的视图并列在后。
///
/// `focus` 是本次提交命中的视图（用户刚点的那个）；把它排第一位是为了在日志里一眼看到
/// 「我点了哪里、它卡在哪」，而不必先解析数组。
pub(crate) fn stall_line(rows: &[StallRow], focus: ViewId) -> String {
    let one = |r: &StallRow| {
        format!(
            "view={};phase={};held={}ms;handler={};queued={};rounds={}",
            r.view_id, r.phase, r.held_ms, r.handler, r.queued, r.rounds
        )
    };
    let mut out = rows
        .iter()
        .find(|r| r.view_id == focus)
        .map(one)
        .unwrap_or_else(|| format!("view={focus};phase=unknown;held=0ms;handler=;queued=0;rounds=0"));
    let others: Vec<String> = rows.iter().filter(|r| r.view_id != focus).map(one).collect();
    if !others.is_empty() {
        out.push_str(&format!(";also-stuck=[{}]", others.join(" | ")));
    }
    out
}

/// 泵每轮收尾的唯一钩子（`Application::handle_ui_message` 尾调用）：刷心跳、按需做一次
/// **不依赖 submit** 的停摆重查，并惰性拉起外部看门狗线程。
///
/// 常态成本：一次原子自增 + 一次毫秒差值比较；探针扫描被 [`PROBE_TICK_MS`] 节流到 ~2 次/秒。
pub(crate) fn on_pump_round() {
    HEARTBEAT.fetch_add(1, Ordering::Relaxed);
    // 看门狗线程只在**泵已存活**（首个泵轮）之后起，它观察的是后续心跳。
    crate::app::watchdog::ensure_started();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let now_ms = PROBE_START.elapsed().as_millis() as u64;
        let last = LAST_PROBE_MS.load(Ordering::Relaxed);
        if now_ms.saturating_sub(last) >= PROBE_TICK_MS
            && LAST_PROBE_MS
                .compare_exchange(last, now_ms, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
        {
            probe_stall_tick();
        }
    }
}

/// 泵内探针重查（关 a）：**不看是否有新 submit**，直接扫当前在途探针，
/// 停留超阈即打一条 `callback.stall`。用户「停点后再无提交」时原自检完全免检，本函数补上。
///
/// 无用户焦点视图时，焦点取持有最久的那个（[`stalled_rows_in`] 已按 held 降序）。
#[cfg(not(target_arch = "wasm32"))]
fn probe_stall_tick() {
    let now = crate::common::time_compat::Instant::now();
    let rows = {
        let mut st = state();
        if st.probes.is_empty() {
            return;
        }
        stalled_rows_in(&mut st, now)
    };
    if rows.is_empty() {
        return;
    }
    // 出锁后再打日志（与 submit 同约定：持锁格式化等于给停摆再加一个可能卡住的点）。
    crate::common::perf::warn_mark(
        "callback.stall",
        crate::common::perf::stall_callback_us(),
        &stall_line(&rows, rows[0].view_id),
    );
}

/// 当前泵消息计数（供 [`crate::app::watchdog`] 采样）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn heartbeat() -> u64 {
    HEARTBEAT.load(Ordering::Relaxed)
}

/// 看门狗判死时的**结构化**快照（ `StallEvent.views` 数据源）。
///
/// 与 [`stalled_dump`] 读同一份 `probes / queues`，区别只在产出形态：dump 拼正文给工件，
/// 这里给钩子留字段。**不走** [`stalled_rows_in`]：那条路会写 `probe.warned`（泵内重查的告警
/// 冷却账），而看门狗判死与泵内重查是两套独立告警，不应互相对方冷却打掉——否则先判死一次，
/// 泵活过来后的那次真快回调就会被静默。
///
/// 拿不到 `STATE` 锁 ⇒ 返回空表（与 [`stalled_dump`] 同一条铁律：泵可能正死在持锁循环里，
/// 阻塞取锁会把看门狗一起拖死）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stalled_heads() -> Vec<StallRow> {
    let st = match try_state() {
        Some(st) => st,
        None => return Vec::new(),
    };
    let now = crate::common::time_compat::Instant::now();
    let mut rows: Vec<StallRow> = st
        .probes
        .iter()
        .filter(|(view_id, _)| {
            st.inflight.contains(view_id)
                && !(cfg!(not(target_arch = "wasm32")) && is_external_waiting(**view_id))
        })
        .map(|(view_id, probe)| StallRow {
            view_id: *view_id,
            phase: probe.phase.as_str(),
            held_ms: now.saturating_duration_since(probe.since).as_millis(),
            handler: probe.handler.clone(),
            queued: st.queues.get(view_id).map(|q| q.len()).unwrap_or(0),
            rounds: probe.rounds,
        })
        .collect();
    // 与 `stalled_dump` / `stalled_rows_in` 同口径：最久的在前（= 首个卡住的）。
    rows.sort_by_key(|r| std::cmp::Reverse(r.held_ms));
    rows
}

/// 泵整体死时由看门狗拿去 dump 的现场快照：把当前 `probes / 队列深度` 拼成一行可 grep 正文。
///
/// P1a：改用 [`try_state`]——泵若死在持 `STATE` 锁的循环里，阻塞取锁会把看门狗也拖死。
/// 拿不到锁就输出占位文本（本身即一条有价值的线索：泵可能正死在调度器锁上）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn stalled_dump() -> String {
    let st = match try_state() {
        Some(st) => st,
        None => return "state-locked(possible-owner-deadloop)".to_string(),
    };
    let now = crate::common::time_compat::Instant::now();
    type ProbeRow = (ViewId, &'static str, u128, String, usize, u64, Option<String>);
    let rows: Vec<ProbeRow> = st
        .probes
        .iter()
        .map(|(v, p)| {
            (
                *v,
                p.phase.as_str(),
                now.saturating_duration_since(p.since).as_millis(),
                p.handler.clone(),
                st.queues.get(v).map(|q| q.len()).unwrap_or(0),
                p.rounds,
                p.entry_bt.clone(),
            )
        })
        .collect();
    let queued_views = st.queues.len();
    // 先把锁放下再拼字符串：entry_bt 可能很长，持锁格式化没必要地扩大锁窗口。
    drop(st);
    if rows.is_empty() {
        return if queued_views == 0 {
            "no-inflight-callbacks".to_string()
        } else {
            format!("queued-views={queued_views};no-probes")
        };
    }
    let mut out = rows
        .iter()
        .map(|(v, ph, held, h, q, r, _)| {
            format!("view={v};phase={ph};held={held}ms;handler={h};queued={q};rounds={r}")
        })
        .collect::<Vec<_>>()
        .join(" | ");
    // P1b：有入口栈的视图单独成段，把「卡住那一轮是从哪条调用链进来的」一并落盘。
    for (v, _, _, h, _, _, bt) in &rows {
        if let Some(bt) = bt {
            out.push_str(&format!("\n[entry-stack] view={v};handler={h}{}", truncate_bt(bt)));
        }
    }
    out
}

/// 入口栈截断：落盘/进日志都要防一条几百行的栈把文件撑爆（保留前 48 行足够定位）。
#[cfg(not(target_arch = "wasm32"))]
fn truncate_bt(bt: &str) -> String {
    const MAX_LINES: usize = 48;
    let mut out = String::new();
    for (i, line) in bt.lines().enumerate() {
        if i >= MAX_LINES {
            out.push_str("\n  ...（其余帧已省略）");
            break;
        }
        out.push_str("\n  ");
        out.push_str(line);
    }
    out
}

/// 看门狗判定「泵整体死」的纯函数内核（门禁直喂）：心跳计数自上次观察**未推进**且已静止
/// `idle_ms` 达阈值 ⇒ 判死。心跳推进（哪怕很慢）恒为存活，绝不误报。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn beat_is_stale(prev_beat: u64, now_beat: u64, idle_ms: u128, threshold_ms: u128) -> bool {
    prev_beat == now_beat && idle_ms >= threshold_ms
}

/// 标注本视图回调任务的当前阶段（阶段不变则不重置停留时长）。
pub(crate) fn note_phase(view_id: ViewId, phase: Phase) {
    let mut st = state();
    note_phase_in(&mut st, view_id, phase, None);
}

/// [`note_phase`] 的纯逻辑内核：`handler` 给出时一并刷新（只在一轮开始时给）。
fn note_phase_in(
    st: &mut State,
    view_id: ViewId,
    phase: Phase,
    handler: Option<&str>,
) {
    // 探针必须**跟着在途任务走**：`invoke_callback` 也会被无平台槽位的串行兜底路径
    // （[`CallbackScheduler::run_one`]）调用，那条路上没有 [`InflightGuard`] 负责回收，
    // 在此建探针就是随导航次数无界增长的泄漏。
    if !st.inflight.contains(&view_id) {
        return;
    }
    let now = crate::common::time_compat::Instant::now();
    match st.probes.get_mut(&view_id) {
        Some(probe) => {
            if probe.phase != phase {
                probe.phase = phase;
                probe.since = now;
            }
            if let Some(name) = handler {
                probe.handler = name.to_string();
            }
        }
        None => {
            st.probes.insert(
                view_id,
                Probe {
                    phase,
                    since: now,
                    handler: handler.unwrap_or_default().to_string(),
                    rounds: 0,
                    #[cfg(not(target_arch = "wasm32"))]
                    entry_bt: None,
                    warned: None,
                },
            );
        }
    }
}

/// 一轮回调开始：写下 handler 并把阶段置回 [`Phase::WaitViewLock`]。
///
/// 由 [`run_round`] 调用（而不是 `invoke_callback` 内部）：排队项在那里才被解开，
/// handler 名只有那里拿得到，而「等锁」本身就是从这一轮开始算的。
pub(crate) fn note_round_begin(view_id: ViewId, handler: &str) {
    let mut st = state();
    note_phase_in(&mut st, view_id, Phase::WaitViewLock, Some(handler));
    // P1b：取证开关打开时刷新「本轮入口栈」——停摆时能把它连同 phase/handler 一起 dump。
    // 默认关闭（`cb_trace()` 读 env 一次），故常态零成本。
    #[cfg(not(target_arch = "wasm32"))]
    if crate::common::perf::cb_trace()
        && let Some(probe) = st.probes.get_mut(&view_id) {
            probe.entry_bt = Some(std::backtrace::Backtrace::force_capture().to_string());
        }
}

/// 一轮回调结束（回调体 + 收尾三段全部跑完）。
fn note_round_end(view_id: ViewId) {
    let mut st = state();
    note_phase_in(&mut st, view_id, Phase::Draining, None);
    if let Some(probe) = st.probes.get_mut(&view_id) {
        probe.rounds += 1;
    }
}

/// [`InflightGuard`] 的决策内核（不碰全局，便给单测直喂本地 `State`）：
/// 清掉在途标记，并回报「队列里还剩多少条没跑」（0 = 任务确实排空了）。
///
/// 正常收尾路径里 [`take_tick_in`] 已在同一把锁内清好了标记并移除了空队列，本函数只是
/// 幂等再过一道；真正服务的是**非正常退出**（panic / 被取消）——那里取件点根本没能执行。
fn finish_task_in(st: &mut State, view_id: ViewId) -> usize {
    st.inflight.remove(&view_id);
    let queued = st.queues.get(&view_id).map(|q| q.len()).unwrap_or(0);
    if queued == 0 {
        // 任务真正结束 ⇒ 探针一并回收，否则 `probes` 会随视图数量单调增长（它只在有在途任务时有意义）。
        st.probes.remove(&view_id);
    }
    queued
}

/// 原子地**重新认领**某视图的队列：该视图当前无在途任务**且**队列非空 ⇒ 置在途标记并返回
/// `true`（调用方随后必须起一个 [`run_view_queue`] 任务）；否则原样返回 `false`、什么都不动。
///
/// 与 [`CallbackScheduler::submit`] 里「置 inflight」那一步同构（两边的条目都由
/// [`run_view_queue`] 自己从队列取），区别是本函数不入队新条目：
/// 兜底排水与 spawn 失败回滚都需要「先确认自己接管了，再起任务」，否则可能起出**两个**任务
/// 跑同一个视图——D4 的同视图全序当场破防，两次回调会交错改同一份模型字段。
fn claim_backlog(st: &mut State, view_id: ViewId) -> bool {
    if st.inflight.contains(&view_id) {
        return false;
    }
    let has_work = st.queues.get(&view_id).map(|q| !q.is_empty()).unwrap_or(false);
    if !has_work {
        return false;
    }
    st.inflight.insert(view_id);
    true
}

/// [`CallbackScheduler::submit`] 的 spawn 失败回滚内核：清掉在途标记与探针，并回报队列里还剩
/// 多少条待跑（条目本身始终留在队列里，故不会丢事件）。
///
/// 不回滚的后果与  现场是同一种死法：`inflight` 悬着 ⇒ 该视图此后只入队、永不起任务。
/// 本函数是 [`claim_backlog`] 的反操作，两条「认领了却起不来」的路（提交与兜底排水）共用。
fn undo_claim_in(st: &mut State, view_id: ViewId) -> usize {
    st.inflight.remove(&view_id);
    st.probes.remove(&view_id);
    st.queues.get(&view_id).map(|q| q.len()).unwrap_or(0)
}

/// 在途标记的**兜底回收**。
///
/// 不兜底的后果是永久性的：`inflight` 漏清 ⇒ 该视图此后所有事件只入队、再不起任务，
/// 就是现场「点什么都没反应、重启就好」的那个形态。回调任务有三种死法，前两种都不经过
/// [`take_tick_in`]：用户 handler 里 panic、future 被取消、正常跑完。故把回收挂在 `Drop` 上，
/// 与「怎么死的」无关；还能区分出「没排空就退出」（队列仍非空）并补一个排水任务。
///
/// ⚠ 本兜底成立的前提是既有**单线程契约**（决策 D2：泵与全部回调任务同在 `huiyu-ui-loop`
/// 一条线程，且 `take_tick_in` 到本 guard drop 之间没有 await 点）⇒ 「此刻清掉的标记一定属于我」。
/// 若将来回调跨线程，得把 `inflight` 换成带代际的表，否则可能拆掉另一个任务的在途标记。
struct InflightGuard {
    view_id: ViewId,
}

impl Drop for InflightGuard {
    fn drop(&mut self) {
        let (pending, snapshot) = {
            let mut st = state();
            // 快照必须在 `finish_task_in` 之前取：后者会在排空时把探针一起移除。
            let snapshot = st
                .probes
                .get(&self.view_id)
                .map(|p| (p.handler.clone(), p.phase.as_str(), p.rounds));
            (finish_task_in(&mut st, self.view_id), snapshot)
        };
        if pending == 0 {
            return;
        }
        // 队列非空却走到了这里 ⇒ 任务没排空就退出了（正常路径下 `take_tick_in` 会把队列清完）。
        let (handler, phase, rounds) = snapshot.unwrap_or_else(|| (String::new(), "unknown", 0));
        let via = if std::thread::panicking() { "panic" } else { "cancelled-or-early-exit" };
        tracing::error!(
            "callback_pump: view={:?} 的回调任务未排空即退出（{via}），在途标记已兜底回收：\
             handler={handler} 停在 phase={phase}（rounds={rounds}），队列尚有 {pending} 条待跑",
            self.view_id
        );
        // 补排水：必须**先原子认领**再起任务（理由见 [`claim_backlog`]），否则本路径与同一时刻
        // 的 `submit` 会各起一个任务跑同一视图。
        let claimed = claim_backlog(&mut state(), self.view_id);
        if claimed && !crate::platform::spawn_ui(Box::pin(run_view_queue(self.view_id))) {
            // 认领了却起不来 ⇒ 必须反认领，否则又留下一个 `inflight` 僵尸（正是本护栏要治的病）。
            let pending = undo_claim_in(&mut state(), self.view_id);
            tracing::error!(
                "callback_pump: view={:?} 补排水任务起不来（TaskOps 槽位消失），已反认领在途标记，\
                 队列里剩余 {pending} 条将由该视图下一次事件提交重新起任务",
                self.view_id
            );
        }
    }
}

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
        // 本函数**不再**把首条从队列里取出来交给任务：`spawn_ui` 按值拿 future，一旦投递失败
        // 就再也摸不到那条条目（起初正是这么写的，代价是「回滚只能看着事件丢」）。
        // 现在条目一律留在队列里，由 [`run_view_queue`] 自己按序取 —— 起不来就原样滞留，不丢。
        let (started, stalled) = {
            let mut st = state();
            let dropped = push(&mut st, view_id, item);
            // P2：保证该视图有取消令牌（false）。令牌在排空/取消时移除，故新提交拿到的是新令牌；
            // 已置位（看门狗刚取消）则保留 true，让「止损」先于本次新积压生效。
            cancel_token_in(&mut st, view_id);
            if dropped > 0 {
                tracing::warn!(
                    "callback_pump: view={view_id:?} 回调队列溢出，丢弃最旧 {dropped} 条（回调慢于事件产生速率）"
                );
            }
            // 停摆自检**寄生在提交路径**上而不是常驻定时器 —— 现场那种
            // 「点什么都没反应」必然伴随用户继续点击，于是每次提交顺手看一眼时间戳就能把
            // 静默死亡变成一条带 `phase=` 的告警（本模块也起不了 tokio 定时器，理由见模块头
            // 关于 task_local 的那段：此处不做 `tokio_with_wasm as tokio` 重定向）。
            // 常态成本：`probes` 为空（即没有任何在途回调）时只多一次 `is_empty`。
            let stalled = if st.probes.is_empty() {
                Vec::new()
            } else {
                stalled_rows_in(&mut st, crate::common::time_compat::Instant::now())
            };
            if st.inflight.contains(&view_id) {
                // 该视图已有任务在跑，本条排入 FIFO 即完成（全序由任务收尾时的取件保证）。
                (false, stalled)
            } else {
                st.inflight.insert(view_id);
                (true, stalled)
            }
        };
        if !stalled.is_empty() {
            // 出锁之后才打日志：`warn_mark` 会进 tracing，持着调度器锁格式化等于把停摆告警
            // 变成又一次能卡住提交的动作。
            crate::common::perf::warn_mark(
                "callback.stall",
                crate::common::perf::stall_callback_us(),
                &stall_line(&stalled, view_id),
            );
        }
        if started {
            // 槽位已在上面探明（`has_task_ops`），此处只可能为 true；false 意味着启动后被反注入，
            // 框架无此路径，故只把假设写进注释，失败路径则老实回滚而不静默吞掉。
            if !crate::platform::spawn_ui(Box::pin(run_view_queue(view_id))) {
                tracing::error!("callback_pump: spawn_ui 投递失败（TaskOps 槽位在运行期消失），回调任务未起");
                // 清掉在途标记，该视图下一次提交仍能正常起任务
                // （不回滚就是  那个「此后只入队」的永久死法）。
                let pending = undo_claim_in(&mut state(), view_id);
                tracing::error!(
                    "callback_pump: view={view_id:?} 已回滚，队列保留 {pending} 条待下次提交重新起任务"
                );
            }
        }
        None
    }

    /// 就地执行「一轮回调 + 收尾」（无平台槽位时的串行路径，与改造前逐行等价）。
    ///
    /// 公开给 [`WidgetFactory::dispatch_event`](crate::ui::widget_factory::WidgetFactory::dispatch_event)
    /// 的兜底分支使用；走这条路时本模块完全不记账（不排队、不置在途标记），执行链与改造前的
    /// `invoke_callback(...).await` 逐行一致。
    ///
    /// 令牌传 `None` 而不是新建一块永不置位的：这条路径**本来就没人能取消它**（不在 `cancels`
    /// 表里，看门狗遍历不到），此时 [`current_cancel_handle`] 返回 `None` 才是实话；凭空给一个
    /// 永远不置位的句柄，会让业务误以为「我正被看门狗盯着」。
    pub(crate) async fn run_one(view_id: ViewId, item: PendingCallback) {
        run_round(view_id, item, None).await;
    }

    /// 视图销毁 / 反注册时清空其队列与在途标记（否则排队事件会在任务里继续跑一个已死视图）。
    ///
    /// 在途任务无需打断：它已经取走了自己的 `view_ref`（Arc 保活），跑完发现队列为空即退出。
    ///
    /// 探针一并清掉：它跟的是「在途任务」而不是视图本身，视图都没了留着就是一个
    /// 指不到任何任务的 `phase`，会把后来的停摆快照污染成假线索。
    pub(crate) fn forget(view_id: ViewId) {
        {
            let mut st = state();
            st.queues.remove(&view_id);
            st.inflight.remove(&view_id);
            st.probes.remove(&view_id);
            st.cancels.remove(&view_id);
        }
        // -B：一并清掉该视图的在途后台任务归属与待取结果。不挂钩的后果是「导航走以后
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
    )
        && let Some(slot) = queue.iter_mut().find(|p| {
            p.event.event_type == item.event.event_type && p.event.widget_id == item.event.widget_id
        }) {
            slot.event = item.event;
            return 0;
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

/// 是否存在「已入队但尚未跑完」的积压（**泵尾让出**判据）。
///
/// 泵在每轮末尾据此决定是否主动 `yield_now`：常态（无积压）只多一次取锁 + 几个 `is_empty`；
/// 有积压时则不等「泵恰好 park 在 `recv()`」这个现场并不总成立的隐含前提，直接给回调任务
/// 一个 poll 窗口（ 取证 5 的疑点由此不再需要靠推理兜）。
///
/// ⚠ **仅 native**：web 侧泵是「一个浏览器事件 = 一条消息」，处理完必然 park 在 `recv()`，
/// 那个前提在浏览器上天然成立；而 `tokio_with_wasm` 的 `yield_now` 走 `setTimeout(0)`（钳位说明见
/// `common::task::yield_to_loop` 的文档），每条消息多跳一个宏任务会把浏览器
/// 定时器钳位（≥ 1ms）请进泵循环。故本判据在 wasm 上无调用点，靠 `#[cfg]` 如实剔除而不是
/// 强行接线把未知代价带上线。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn has_backlog() -> bool {
    has_backlog_in(&state())
}

/// [`has_backlog`] 的纯逻辑内核（门禁直喂本地 `State`，与 [`take_tick_in`] 同款取舍）。
///
/// 判据是「队列里是否还躺着东西」而不是「是否有在途任务」：后者恒为真时会每轮都让出，
/// 前者在「正在跑、队列已空」这种常态下不让出，正是「常态零成本」的那一半。
#[cfg(any(not(target_arch = "wasm32"), test))]
fn has_backlog_in(st: &State) -> bool {
    st.queues.values().any(|q| !q.is_empty())
}

/// 泵尾一次最多让出几轮（`advice §6.1`，env `HYGUI_CB_YIELD_ROUNDS` 可覆盖）。
///
/// 为什么「一次」不够：`yield_now` 只给回调任务**一个 poll 窗口**，而那个窗口里它能跑多少
/// 取决于回调自己在哪让出——同拍齐发的多条 `Timer` 事件（`Timer(10)` + `Timer(1000)`）在队列里
/// 排成一串，跑完一条就回到泵，于是「这一拍跑 1 轮、下一拍空 1 轮」交替，被空掉的恰是上屏那轮
/// （台账 6.1 的实测读数：`1 轮:5682 / 2 轮:189 / 0 轮:189`）。名额在**让出次数**上而不在回调
/// 耗时上，故补让出几轮即可把当拍已入队的事件就地排空，不需要动「每视图单在途」（D4）那条契约。
///
/// 取 8 的口径：一条 `LoadingTick` 拍内可能齐发的自驱动回调量级是个位数，8 已远超现场需要；
/// 而上限必须**有界**——回调里若有人 `loop { spawn_ui(...) }` 自灌积压，无界让出等于把泵钉死。
/// 让出本身不睡（Runtime 没别的可跑就立刻回来），故多让几轮不给帧节拍加延迟，代价只是常数级
/// 的取锁 + `is_empty`。
pub const PUMP_YIELD_ROUNDS: usize = 8;

/// 实际生效的让出轮数上限（进程内读定一次：泵尾是每拍热点，不该反复碰 env）。
///
/// `HYGUI_CB_YIELD_ROUNDS=0` ⇒ 退回本项之前的「一次不让出」形态（对照取证用）；非法值回落缺省。
#[cfg(not(target_arch = "wasm32"))]
static YIELD_ROUNDS: Lazy<usize> = Lazy::new(|| {
    huiyu_gui_common::knob::env_parsed::<usize>("HYGUI_CB_YIELD_ROUNDS").unwrap_or(PUMP_YIELD_ROUNDS)
});

/// [`YIELD_ROUNDS`] 的读取口（wasm 无 env 能力，恒为缺省档）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn pump_yield_rounds() -> usize {
    *YIELD_ROUNDS
}

/// 泵尾是否还需要再让出一轮的**纯判据**（把「取 env」与「是否继续」分开，判据本身可门禁直测）。
///
/// 两个停机条件缺一不可：`backlog` 为假 ⇒ 已排空，立刻回去处理下一条消息（常态零成本）；
/// `done >= limit` ⇒ 撞上配额上限，宁可把这拍让给泵，也不给「自灌积压」留出无界窗口。
#[cfg(any(not(target_arch = "wasm32"), test))]
pub(crate) fn should_yield(done: usize, backlog: bool, limit: usize) -> bool {
    backlog && done < limit
}

/// 一轮循环的取件结果（[`take_tick_in`] 的产出）。
///
/// 为什么要把「取消」与「排空」分开：两者对任务都是「退出循环」，但对**日志**是两件事——
/// 排空是常态（一行不写），取消必须留下 `perf|callback.cancel`。
#[allow(clippy::large_enum_variant)] // 事件枚举布局稳定，不改外部形态
enum Tick {
    /// 取下了一条，随附本轮竞速用的取消令牌。
    Run(PendingCallback, Arc<CancelToken>),
    /// 已被取消：清理已完成，`PurgeInfo` 供**锁外**打日志。
    Cancelled(PurgeInfo),
    /// 队列已空且记账已清 —— 任务正常结束。
    Idle,
}

/// 取该视图的下一条待执行回调；队列空或已取消则**在同一把锁内**清掉记账。
///
/// 「pop 与清标记原子」是 D4 的关键：若分两步，`submit` 可能在两步之间看到 `inflight` 仍为真
/// 而只入队不起任务，该条事件就永久躺在队列里（没人再来取）——表现为「点一下没反应，第二下
/// 才生效」。
///
/// 只给单测用：丢掉「为什么没取到」与令牌（全局 `STATE` 需平台注入 TaskOps 才有写入）。
#[cfg(test)]
fn take_next_in(st: &mut State, view_id: ViewId) -> Option<PendingCallback> {
    match take_tick_in(st, view_id) {
        Tick::Run(item, _) => Some(item),
        Tick::Cancelled(_) | Tick::Idle => None,
    }
}

/// 取件的**完整形态**：区分「取消 / 排空」，并把本轮竞速用的令牌一并交出去。
fn take_tick_in(st: &mut State, view_id: ViewId) -> Tick {
    // 已取消 ⇒ 丢弃剩余积压并回收全部记账。这里只是「轮间补查」；真正打断在途
    // await 的是 [`run_view_queue`] 每轮的 `select!`（parked 的任务根本走不到本检查点）。
    if st.cancels.get(&view_id).map(|t| t.is_cancelled()).unwrap_or(false) {
        return Tick::Cancelled(purge_cancelled_in(st, view_id));
    }
    let empty = st.queues.get(&view_id).map(|q| q.is_empty()).unwrap_or(true);
    if empty {
        st.queues.remove(&view_id);
        st.inflight.remove(&view_id);
        st.cancels.remove(&view_id);
        return Tick::Idle;
    }
    // 令牌必须在**放锁前**取到：本轮竞速要的正是「当下这一块」。`forget` 之后再被移出表也不
    // 影响手上这份 Arc 的有效性——只是没人会再置位它，而视图已注销，那正是应有的行为。
    let token = cancel_token_in(st, view_id);
    let item = st
        .queues
        .get_mut(&view_id)
        .and_then(|q| q.pop_front())
        .expect("empty 分支已排除空队列");
    Tick::Run(item, token)
}

/// 取消收尾时交给调用方打日志的现场快照（[`purge_cancelled_in`] 的产出）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PurgeInfo {
    /// 取消那一刻停在哪一档（`Phase::as_str` 的取值；无探针时为 `unknown`）。
    /// 这是「到底应不应当取消」的唯一判据——它恒在 `in-callback` 之外时，说明打断的不是一条
    /// 真卡死的回调而是框架自己的收尾。
    pub(crate) phase: &'static str,
    /// 该轮（或最后完成的那一轮）的 handler 名。
    pub(crate) handler: String,
    /// 已完成轮数。
    pub(crate) rounds: u64,
    /// 在该阶段停留了多久（ms）。
    pub(crate) held_ms: u128,
    /// 被一并丢弃的积压条数（不含正在跑的那一条）。
    pub(crate) queued: usize,
}

/// 取消收尾：清队列 / 在途 / 探针 / 令牌，并交出**清理前**的现场快照。
///
/// 幂等：在途取消与轮间取消两个入口都会调用它，第二遍什么都找不到也照样返回。
/// 为什么不在这里打日志：两个调用点都在（或可能退化到）同步栈上，日志必须**出锁后**打
/// ——与 [`CallbackScheduler::submit`] 同一条约定：持调度器锁做格式化等于给停摆再加一个卡点。
///
/// 探针一并回收（与 [`finish_task_in`] 同口径）：它只在「有在途任务」期间存有意义，取消后这块
/// 视图已无任务可指，留下就是一个指不到东西的 `phase`，会把后来的 dump 污染成假线索。
fn purge_cancelled_in(st: &mut State, view_id: ViewId) -> PurgeInfo {
    let now = crate::common::time_compat::Instant::now();
    let queued = st.queues.get(&view_id).map(|q| q.len()).unwrap_or(0);
    let info = match st.probes.get(&view_id) {
        Some(p) => PurgeInfo {
            phase: p.phase.as_str(),
            handler: p.handler.clone(),
            rounds: p.rounds,
            held_ms: now.saturating_duration_since(p.since).as_millis(),
            queued,
        },
        None => PurgeInfo { phase: "unknown", queued, ..PurgeInfo::default() },
    };
    // 回执必须在**清表之前**写（字段全取自 info，但语义上它是「被丢现场」的存档）；
    // 幂等的第二遍不写（那时 `phase=unknown && queued=0`，产出一条只会让业务多一次空转）。
    record_cancel_in(st, view_id, &info);
    st.queues.remove(&view_id);
    st.inflight.remove(&view_id);
    st.probes.remove(&view_id);
    st.cancels.remove(&view_id);
    info
}

/// 回执队列上限（条，进程级）。
///
/// 回执是**补偿线索**而非事件日志：一次停摆里被取消的视图通常只有几个，32 条足够覆盖；
/// 设上限是为了不因为「业务一直没取」而随取消次数无界增长。
pub const CANCEL_REPORT_CAP: usize = 32;

/// 一条「丢弃回执」：哪次取消、丢了多少条、当时停在哪。
///
/// 字段与 `perf|callback.cancel` 那行**同源同义**（同一份 `PurgeInfo`），故日志与回执可以
/// 逐字对照——这正是判据「回执 `queued` 与日志一致」的可验证形态。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CancelReport {
    /// 被取消的是哪个视图。
    pub view_id: ViewId,
    /// 被打断的 handler 名（无探针时为空串）。
    pub handler: String,
    /// 取消前停在哪一档（`Phase::as_str` 取值；无探针时为 `unknown`）。
    pub phase: &'static str,
    /// 已完成轮数。
    pub rounds: u64,
    /// 在该阶段停留了多久（ms）。
    pub held_ms: u128,
    /// 被一并丢弃的积压条数（不含正在跑的那一条）——业务补偿时最关心的一维。
    pub queued: usize,
}

impl CancelReport {
    /// 从取消现场快照折算（两者字段一一对应，不新增任何统计口径）。
    fn from_purge(view_id: ViewId, info: &PurgeInfo) -> Self {
        Self {
            view_id,
            handler: info.handler.clone(),
            phase: info.phase,
            rounds: info.rounds,
            held_ms: info.held_ms,
            queued: info.queued,
        }
    }
}

/// 写一条回执：满了丢**最旧**的并计数。
///
/// 为什么丢最旧而不是丢最新：业务最需要的是「刚刚那一下丢了什么」，陈年回执价值衰减最快；
/// 而溢出条数由 [`cancel_reports_dropped`] 单独交代，不会静默。
fn record_cancel_in(st: &mut State, view_id: ViewId, info: &PurgeInfo) {
    if info.phase == "unknown" && info.queued == 0 {
        return;
    }
    while st.reports.len() >= CANCEL_REPORT_CAP {
        st.reports.pop_front();
        st.reports_dropped += 1;
    }
    st.reports.push_back(CancelReport::from_purge(view_id, info));
}

/// 取某视图**最近一条**取消现场（读取侧，`CancelHandle::last_cancel` 的实现）。
///
/// 从尾往前找：队列是追加式的，同视图多次取消时最后那条才是「刚刚发生了什么」。
/// **不取走**（与 [`take_cancel_reports`] 的 drain 式互补，两者读同一份数据）。
///
/// 抽成收 `&State` 的纯函数与 [`record_cancel_in`] / [`take_tick_in`] 同款理由：全局 `STATE`
/// 在单测里是跨用例共享的（别的用例会 drain 它），把决策本身拿出来才能钉准。
fn latest_report_in(st: &State, view_id: ViewId) -> Option<CancelReport> {
    st.reports.iter().rev().find(|report| report.view_id == view_id).cloned()
}

/// 取走累计的丢弃回执，最旧在前；空 = 没有取消发生。
///
/// 只在同步栈上短暂取锁（与取件点同一条约定：不跨 `.await` 持锁），不触碰队列与探针，
/// 因此可以在回调体内安全调用。
pub fn take_cancel_reports() -> Vec<CancelReport> {
    let mut st = state();
    st.reports.drain(..).collect()
}

/// 溢出丢弃的回执条数：进程级累计，`take_cancel_reports` 不清零。
///
/// 非零即说明「取消比业务消费得快」，该调大补偿频率或改用切片（只看最近一条）。
pub fn cancel_reports_dropped() -> u64 {
    state().reports_dropped
}

/// 取消日志（`perf|callback.cancel`，warn 级：不靠 `HYGUI_PERF` 门控）。
///
/// 一行四栏回答「谁被打断 / 停在哪 / 跑了多少轮 / 丢了多少积压」：取消是破坏性动作，
/// 每一次都必须能在默认日志里被看见（与 `callback.stall` / `callback.deadlock` 同一分级）。
fn report_cancel(view_id: ViewId, info: &PurgeInfo) {
    crate::common::perf::warn_mark(
        "callback.cancel",
        info.held_ms.saturating_mul(1_000),
        &format!(
            "view={};handler={};phase={};was={};rounds={};queued={};held={}ms",
            view_id,
            info.handler,
            Phase::Cancelled.as_str(),
            info.phase,
            info.rounds,
            info.queued,
            info.held_ms
        ),
    );
}

/// 视图级取消令牌：一个标志位 + 一次唤醒。
///
/// 为什么不能只用 [`AtomicBool`]（改造前的形态）：置位由**另一个线程**（看门狗）做，而任务若
/// parked 在一个不再被 poll 的 `await` 里，就再没有任何东西会 poll 它——标志位永远没机会被读到，
/// 任务也就永远死在 parking 位上。`notify_one()` 会把该任务的 waker 叫醒，
/// [`run_view_queue`] 随即在下一个 poll 里看到取消分支 Ready。
///
/// 为什么不担心「置位早于等待注册」：`Notify` 在没有等待者时保留一个 permit，下一次
/// `notified()` 立刻就绪——唤醒不丢。且权威判据始终是标志位（`notified()` 只负责叫醒，
/// 不负责语义），故即使某次唤醒被合并/延后，下一轮也会读到已置位。
#[derive(Default)]
pub(crate) struct CancelToken {
    cancelled: AtomicBool,
    notify: tokio::sync::Notify,
    /// 本轮的**超时预算**到点时刻（ms since [`BUDGET_START`]，`0` = 未挂预算）。
    ///
    /// 为什么是一个原子整数而不是 `Option<Instant>` 塞进 `Mutex`：它要在看门狗之外被**业务线程
    /// 自己**读写（`CancelScope` 的登记与 Drop），而等待侧每一轮 poll 都要读它一次 —— 与探针重查
    /// 那颗 `LAST_PROBE_MS`（native-only）同形的一颗原子，比在取消链上挂一把锁更划算。
    /// 用「绝对时刻」而不是「剩余毫秒」：后者需要有人持续递减，而这里只有等待侧的 poll 时机。
    deadline_ms: AtomicU64,
}

/// 超时预算的时间基准。
///
/// 与探针重查用的 `PROBE_START` 分开是**必须**的：那颗是 `std::time::Instant`，只在 native 的
/// 探针重查里用（wasm 上一调用即 panic），而预算的 await 四端都要能跑，故这里用
/// `common::time_compat::Instant`（wasm 侧是 `web_time`）。
static BUDGET_START: Lazy<crate::common::time_compat::Instant> =
    Lazy::new(crate::common::time_compat::Instant::now);

/// 预算时钟：进程启动至今的毫秒数（单调、四端可用）。
fn budget_now_ms() -> u64 {
    BUDGET_START.elapsed().as_millis() as u64
}

impl CancelToken {
    /// 新建未取消、未挂预算的令牌。
    fn new() -> Self {
        Self::default()
    }

    /// 置位并唤醒等待者（幂等；重复调用只多一次 `notify_one`）。
    ///
    /// ⚠ 可在持 `STATE` 锁时调用（看门狗需要「一次遍历全部置位」）：`notify_one` 取的是
    /// `Notify` **内部**的锁，而等待侧（[`Self::wait_cancelled`]）从不持 `STATE` 锁去等，
    /// 两侧锁序不构成环。
    pub(crate) fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        // 预算随取消一并作废：真取消已经发生，留着那条到点时刻只会让 [`Self::wait_cancelled`]
        // 在下一轮里再折算一次「取消」，多此一举（且会让 Drop 侧的 CAS 撤预算失手）。
        self.deadline_ms.store(0, Ordering::Relaxed);
        self.notify.notify_one();
    }

    /// 是否已取消。
    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    /// 挂一次超时预算：返回写入的**绝对到点时刻**，供 [`CancelScope`] 在 Drop 时
    /// 按值 CAS 撤回（见 [`Self::disarm_deadline`] 为什么必须按值）。
    ///
    /// `ms = 0` 表示「本轮立刻作废」，故到点时刻用 `.max(1)` 抬离 `0` —— `0` 是「未挂」的编码，
    /// 不能同时表示「现在就到期」。
    ///
    /// 为什么挂上后还要 `notify_one()`：等待侧可能**已经 park 在纯 `notified()` 上**（它开始等时
    /// 预算还没挂）。不叫醒它，这条预算就只能等回调体自己下一次让出时才被看到 —— 而「在让出点
    /// 之前不动、让出后立刻收摊」正是靠这次唤醒才成立的。
    pub(crate) fn arm_deadline(&self, ms: u64) -> u64 {
        let armed = budget_now_ms().saturating_add(ms).max(1);
        self.deadline_ms.store(armed, Ordering::Relaxed);
        self.notify.notify_one();
        armed
    }

    /// 撤回超时预算（**按值** CAS）：只有仍挂着「自己挂上去的那条」时才摘掉。
    ///
    /// 为什么不能无条件置 `0`：令牌按视图**复用**（同一视图的下一轮拿到的可能是同一个 `Arc`，
    /// 嵌套的两个 `CancelScope` 也共享它），旧 scope 的 Drop 若直接清零，就会把内层/下一轮刚挂的
    /// 预算顺手抹掉 —— 那就是「预算悄悄失效」这种最难查的静默缺陷。值不匹配即说明有人接了手，
    /// 让它去。
    pub(crate) fn disarm_deadline(&self, armed: u64) {
        let _ = self.deadline_ms.compare_exchange(armed, 0, Ordering::Relaxed, Ordering::Relaxed);
    }

    /// 取消通知：已取消则立即返回，否则挂起到 [`cancel`](Self::cancel) 被调用**或预算到点**。
    ///
    /// 循环包 `notified()` 是为了「唤醒即复查」：`notify_one` 允许被其它等待者消费、也可能与
    /// `select!` 里被丢弃的 future 交错，只有标志位是权威。常态下最多两轮。
    ///
    /// 挂上预算的那几轮额外与一次 `task::sleep_ms` 竞速：到点即**折算成一次真实取消**
    /// （置位 + 唤醒）后返回，于是「本轮作废」在 [`CancelScope`] 的 Drop、`is_cancelled()` 与
    /// [`run_view_queue`] 的竞速分支三侧看到的是同一个事实，而不是两套并行的到期判据。
    /// 用 `common::task::sleep_ms` 而不是 `tokio::time::sleep`：本模块刻意不做
    /// `tokio_with_wasm as tokio` 重定向（见文件末注），而 wasm 的定时器只在前者那条路上。
    async fn wait_cancelled(&self) {
        while !self.is_cancelled() {
            let deadline = self.deadline_ms.load(Ordering::Relaxed);
            if deadline == 0 {
                self.notify.notified().await;
                continue;
            }
            let remaining = deadline.saturating_sub(budget_now_ms());
            if remaining == 0 {
                self.cancel();
                return;
            }
            tokio::select! {
                _ = self.notify.notified() => {}
                _ = crate::common::task::sleep_ms(remaining) => {}
            }
        }
    }
}

// 「本轮回调可用的取消令牌」的 task-local 载体。
//
// 为什么与 `CALLBACK_VIEW` 分开两次宏调用而不是塞进同一个 key：两者的作用域**不重合**——
// `CALLBACK_VIEW` 包住整个回调体（含让出计数），这里只包 `invoke_callback` 那一下，收尾三段
// 必须留在作用域外。合进一个 key 就只能二选一。
// 元组里带上 `view_id`：句柄要自报「打断的是哪个视图」，这样取句柄不必再去读第二个 task_local。
// ⚠ 同理必须是普通注释：文档注释挂在宏调用上不生成文档，rustc 直接告警。
tokio::task_local! {
    static CALLBACK_CANCEL: (ViewId, Arc<CancelToken>);
}

/// 业务侧的回调取消句柄。
///
/// 只能在回调体里经 [`current_cancel_handle`] 取得；内部是  令牌的 `Arc` 克隆，因此
/// 「句柄看到已取消」与「`run_view_queue` 的竞速分支胜出」是同一个事实，不存在两条链
/// 互相不知道的情况。`Clone` 是廉价的（一次 `Arc` 自增），可以带着它去别的任务里等。
#[derive(Clone)]
pub struct CancelHandle {
    /// 与调度器共享的令牌。
    token: Arc<CancelToken>,
    /// 被打断的是哪个视图。
    view_id: ViewId,
}

impl CancelHandle {
    /// 被打断的视图。
    pub fn view_id(&self) -> ViewId {
        self.view_id
    }

    /// 是否已收到取消（同步读标志位，不 park）。
    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }

    /// 等到取消发生：已取消则立即返回，否则挂起到被置位。
    ///
    /// 用法是丢进 `tokio::select!` 与自己的业务 await 竞速，从而在**让出点**提前收摊
    /// （这正是旧 `AtomicBool` 做不到的那一半，见 `CancelToken` 文档）。
    /// 本轮挂过超时预算时，到点也走这条分支（预算被折算成一次取消，见
    /// `CancelToken::wait_cancelled`）。
    pub async fn cancelled(&self) {
        self.token.wait_cancelled().await
    }

    /// 本轮**上一次被取消的现场**（C3）：本视图最近一条 [`CancelReport`]，无则 `None`。
    ///
    /// 典型用法不是「正在被取消的这一轮」（那一刻 future 马上就要被 drop，问了也没时间处理），
    /// 而是**下一轮**开头：「上一轮我是断在 `in-callback` 还是 `in-data-sync`？丢了几条积压？」
    /// 数据源是  那条进程级回执队列（**合并实现，不另建一份存储**），按 `view_id` 过滤后
    /// 取最近一条，**只 peek 不取走**。
    ///
    /// ⚠ 与 `take_cancel_reports` 是同一条队列的两个消费口：业务若已把补偿线索 drain 走，
    /// 这里就读不到那条现场了（框架不为了句柄再存一份重复数据）。
    pub fn last_cancel(&self) -> Option<CancelReport> {
        latest_report_in(&state(), self.view_id)
    }

    /// 上一次取消发生时停在**哪一档**（[`CancelReport::phase`]）；没有现场时 `None`。
    pub fn last_phase(&self) -> Option<&'static str> {
        self.last_cancel().map(|report| report.phase)
    }

    /// 上一次取消时该视图**已完成的轮数**（[`CancelReport::rounds`]）；没有现场时 `None`。
    ///
    /// 这一维用来区分「第一轮就被打断」与「跑了很多轮之后才被掐掉」——补偿时两者的代价完全不同。
    pub fn rounds(&self) -> Option<u64> {
        self.last_cancel().map(|report| report.rounds)
    }
}

/// 取本次回调的取消句柄。
///
/// 返回 `None` 的三种情形都是**正确**的：不在回调体内（泵侧、收尾三段、后台线程）、正在跑
/// 框架收尾（有意排除，理由见模块头）、以及单测里裸调用。业务侧应把 `None` 当作
/// 「本次没有任何人打算打断我」照常执行。
pub fn current_cancel_handle() -> Option<CancelHandle> {
    CALLBACK_CANCEL
        .try_with(|(view_id, token)| CancelHandle { token: token.clone(), view_id: *view_id })
        .ok()
}

/// 取消时执行的清理登记。
///
/// 形态是「构造函数 + `Drop`」：
/// ```ignore
/// let _scope = CancelScope::new(|| store.write().unwrap().rollback());
/// do_work_that_may_yield().await;   // 被取消 ⇒ 本轮 future 被 drop ⇒ 闭包执行
/// ```
/// 正常返回时闭包**不执行**（本轮结果已经生效，回滚反而是破坏）；确实不需要回滚时用
/// [`disarm`](Self::disarm) 显式放弃，比依赖「别 drop」更不容易写错。
///
/// 为什么清理必须挂在 `Drop` 而不是「业务自己捕获取消」： 打断的方式就是 drop 本轮
/// future，局部变量的 `Drop` 是那条路径上**唯一**保证会被执行的东西（连 `?`/`return` 都走不到）。
pub struct CancelScope {
    /// 与调度器共享的令牌。
    token: Arc<CancelToken>,
    /// 待执行的清理；`None` = 已执行或已放弃，保证至多一次。
    cleanup: Option<Box<dyn FnOnce() + Send + 'static>>,
    /// 本 scope 挂上的超时预算到点时刻（`0` = 没挂过）。
    ///
    /// 存**值**而不是存布尔：Drop 时按值 CAS 才能只摘自己那一条（见
    /// [`CancelToken::disarm_deadline`]）。
    armed: u64,
}

impl CancelScope {
    /// 登记清理闭包；不在回调体内（见 [`current_cancel_handle`]）时返回 `None`。
    ///
    /// 闭包要求 `Send + 'static`：native 的回调任务受 `Send` 约束，且  的取消来自另一个
    /// 线程（看门狗），闭包可能在该任务的最后一个 poll 上执行。
    pub fn new<F>(cleanup: F) -> Option<Self>
    where
        F: FnOnce() + Send + 'static,
    {
        let token = CALLBACK_CANCEL.try_with(|(_, token)| token.clone()).ok()?;
        Some(Self { token, cleanup: Some(Box::new(cleanup)), armed: 0 })
    }

    /// 只挂**超时预算**、不登记清理（A5）：`ms` 毫秒后本轮作废。
    ///
    /// 与 [`new`](Self::new) 的区别只在于「本轮被取消时有没有要做的事」——两者共享同一个
    /// `Drop` 语义：**正常走完就自动撤预算**，因此不必手动 `disarm()`，也不会把预算漏给
    /// 同一视图的下一轮（令牌是按视图复用的，这一点是硬要求）。
    ///
    /// ```ignore
    /// // 「这次导入最多值 2 秒」：超了就作废，不等到看门狗的全局阈值
    /// let _budget = CancelScope::deadline(2_000);
    /// ```
    ///
    /// 边界（不夸大）：到点后仍需一个**让出点**才能真的丢弃本轮——全程不 await 的同步死循环
    /// 谁都抢占不了（那条路只有看门狗的 `HYGUI_CB_WATCHDOG_ABORT`）。
    pub fn deadline(ms: u64) -> Option<Self> {
        let mut scope = Self::new(|| {})?;
        scope.cleanup = None;
        scope.arm_deadline(ms);
        Some(scope)
    }

    /// 给已登记的 scope 追加/替换超时预算。返回是否挂上（令牌已置位时挂不上，
    /// 因为本轮已经作废，再挂一条只会白占一次唤醒）。
    ///
    /// 替换语义：已有预算时**先按值撤回旧的**再挂新的，于是「同一条 scope 上多次调用」等于
    /// 续期；而另一条 scope（或下一轮）挂的预算不会被误伤。
    pub fn arm_deadline(&mut self, ms: u64) -> bool {
        if self.token.is_cancelled() {
            return false;
        }
        if self.armed != 0 {
            self.token.disarm_deadline(self.armed);
        }
        self.armed = self.token.arm_deadline(ms);
        true
    }

    /// 本轮是否已被取消（供业务在收尾前自查，避免多做一次无用的回滚判断）。
    pub fn is_cancelled(&self) -> bool {
        self.token.is_cancelled()
    }

    /// 放弃本次清理与预算（正常走完、结果已提交时调用）。
    ///
    /// 不显式调用也会在 `Drop` 里做同样的收尾——`disarm()` 的存在是为了让「我已经安顿好了」
    /// 这件事写在代码里，而不是依赖读者知道 Drop 的行为。
    pub fn disarm(mut self) {
        self.cleanup = None;
    }
}

impl Drop for CancelScope {
    fn drop(&mut self) {
        if self.token.is_cancelled()
            && let Some(cleanup) = self.cleanup.take() {
                cleanup();
            }
        // 预算随 scope 一起收摊。顺序上放在清理**之后**，因为真取消发生时
        // `cancel()` 早已把到点时刻清零，这里的 CAS 自然失手，什么都不会多做。
        if self.armed != 0 {
            self.token.disarm_deadline(self.armed);
        }
    }
}

/// 取（必要时建）某视图的取消令牌；未取消时为未置位状态。提交路径用它保证「每个在途视图都有
/// 一块可被置位的令牌」；处理时自动移除，因此下一次提交拿到的是新鲜令牌。
fn cancel_token_in(st: &mut State, view_id: ViewId) -> Arc<CancelToken> {
    st.cancels
        .entry(view_id)
        .or_insert_with(|| Arc::new(CancelToken::new()))
        .clone()
}

/// 看门狗专用：尽力取消全部在途视图的后续积压与**当前这一轮**（→）。
/// 拿不到 `STATE` 锁就放弃——泵可能正死在持锁循环里，阻塞会连看门狗一起拖死
/// （与 [`try_state`] 同一条铁律）。
///
/// 返回置位的令牌个数（供日志/工件回填）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cancel_all_best_effort() -> usize {
    match try_state() {
        Some(st) => {
            for token in st.cancels.values() {
                // 置位 + `notify_one`：parked 在 await 里的任务被叫醒后会自己在下一个 `select!`
                // 边界退出（唤醒本身不做 IO、不取 `STATE` 锁，可安全地在锁内做）。
                token.cancel();
            }
            st.cancels.len()
        }
        None => 0,
    }
}

/// 定向取消某个视图的在途回调与全部积压。
///
/// 返回置位个数（1 = 确有在途令牌被置位；0 = 该视图没有在途任务 / 拿不到 `STATE` 锁）。
/// 与 [`cancel_all_best_effort`] 同一条铁律：**不阻塞**取锁——它的调用方之一正是看门狗。
///
/// 语义与全量版逐字相同（置位 + `notify_one`），差别只在**范围**：其余视图的积压一条不动。
/// 业务侧可以直接拿它当止损口（「这一步已经作废，把排队的后续点击丢掉」）。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cancel_view_callbacks(view_id: ViewId) -> usize {
    match try_state() {
        Some(st) => match st.cancels.get(&view_id) {
            Some(token) => {
                token.cancel();
                1
            }
            None => 0,
        },
        None => 0,
    }
}

/// wasm：浏览器上不存在跨线程置位者（泵与回调同一条 JS 主线程），回调取消不成立。
/// 保留同名入口只为四端共用一套门面签名——返回 0 是**实话**，不是降级。
#[cfg(target_arch = "wasm32")]
pub(crate) fn cancel_view_callbacks(_view_id: ViewId) -> usize {
    0
}

/// 看门狗专用：**定点**取消真停摆者，未命中才回退全量。
///
/// 判据是 `phase=in-callback` 且 `held` 最长——只有这一档能证明「用户代码正在跑」。其余在途
/// 视图（等锁 / 绑定重放 / 数据回灌 / draining）只是被同一条 Runtime 拖着，取消它们等于把无辜
/// 视图的积压一起清空，那正是 B1 报的钝刀效应。
///
/// `heads` 必须是**取消前**的快照（[`stalled_heads`]）：置位之后任务会在下一个 poll 里退出、
/// 探针被回收，再来找就什么都没了。
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn cancel_stalled_best_effort(heads: &[StallRow]) -> usize {
    // 存在外部模态等待租约时**不得**回退全量取消：那会把正在等用户选目录的回调一并打断
    // （表现为对话框关闭后界面短暂卡顿、选择结果被丢弃）。此时只定点取消真正无租约的停摆者。
    #[cfg(not(target_arch = "wasm32"))]
    if has_external_wait() {
        return heads
            .iter()
            .filter(|r| r.phase == Phase::InCallback.as_str() && !is_external_waiting(r.view_id))
            .max_by_key(|r| r.held_ms)
            .map(|row| cancel_view_callbacks(row.view_id))
            .unwrap_or(0);
    }
    let target = heads
        .iter()
        .filter(|r| r.phase == Phase::InCallback.as_str())
        .max_by_key(|r| r.held_ms);
    match target {
        Some(row) => cancel_view_callbacks(row.view_id),
        // 一条 `in-callback` 都没有 ⇒ 卡点在框架侧（等锁 / 收尾 / 或根本没探针），
        // 定点已无意义，全量取消是唯一还能做的止损。
        None => cancel_all_best_effort(),
    }
}

/// 视图级任务主体：串起「该视图从入队到清空」的全部回调轮次。
///
/// 本 future 由 [`crate::platform::spawn_ui`] 交到 **UI 线程所属 Runtime**，与消息泵交替被
/// 轮询；同视图内是 `loop` 串行（全序），跨视图之间互不阻塞（并行）。
///
/// 条目全部从队列自取（不包「构造时递一条」的入口）：调用方只负责「已置好 `inflight`」，
/// 于是投递失败也不会丢任何条目（见 [`CallbackScheduler::submit`] 里同段注释）。
async fn run_view_queue(view_id: ViewId) {
    // 兜底 guard **先于任何 await 点**建立 —— 回调体 panic / 任务被取消
    // 都不经过取件点，没有 guard 就是在途标记的永久泄漏（该视图此后只入队）。
    let _guard = InflightGuard { view_id };
    note_phase(view_id, Phase::Spawned);
    loop {
        // 锁内只做「记账 + 取件」，日志一律出锁再打（与 `submit` 同约定）。
        let (item, token) = match take_tick(view_id) {
            Tick::Run(item, token) => (item, token),
            Tick::Cancelled(info) => {
                // 轮间取消：清理已由 take_tick_in 做完，这里只需把读数报出去。
                report_cancel(view_id, &info);
                return;
            }
            Tick::Idle => return,
        };
        // 每轮把「跑这一轮」与「取消通知」竞速。取消胜出 ⇒ 直接 drop 掉这一轮的
        // future（回调体在它的下一个让出点被丢弃、`view_ref` 锁随 guard 归还），然后走取消
        // 收尾。这正是「诊断 → 止损」的最后一环：parked 的任务一定有下一个 poll，
        // 而那个 poll 就是 `select!` 的取消分支。
        // `biased` 让取消优先：令牌已置位时连这一轮都不开始，积压不再被执行。
        let cancelled = {
            let wait = token.wait_cancelled();
            tokio::select! {
                biased;
                _ = wait => true,
                _ = run_round(view_id, item, Some(token.clone())) => false,
            }
        };
        if cancelled {
            let info = purge_cancelled_in(&mut state(), view_id);
            report_cancel(view_id, &info);
            return;
        }
    }
}

/// [`take_tick_in`] 的全局状态版（任务的唯一取件入口）。
fn take_tick(view_id: ViewId) -> Tick {
    take_tick_in(&mut state(), view_id)
}

/// 一轮回调：执行回调体 → （按需）模型数据重注入 → 补投渲染。
///
/// 后两步是「收尾」，把改造前由泵在派发之后立刻执行的 `sync_view_data` +
/// `render_dirty_window` 搬到回调自己的事务里——因为泵已经不等回调了，若还由泵去同步/渲染，
/// 做的会是**回调前**的状态（决策 D1：派发即刻返回，回调自己负责把终态推上屏）。
///
/// `perf|callback` 这一行**在此输出**而不是在 `invoke_callback` 里——收尾三段中
/// ①② 在 `invoke_callback` 内、③ 在此，只有在这里才四栏齐全（`cb/attr/layout/sync`）并能
/// 带上 ① 的下发计数。此前 ③ 完全落在计时窗之外，「回灌占收尾成本多少」根本问不出来，
/// 而 A0 的全部意义就是先算出这个下界、再决定 B 组做到哪一档。
async fn run_round(view_id: ViewId, item: PendingCallback, token: Option<Arc<CancelToken>>) {
    let PendingCallback { handler, view_ref, event, skip_data_sync } = item;
    // 事件类型要在回调体被 move 之前取：下面的收尾分档判据用它。
    let event_type = event.event_type;
    // 本轮开始即写下 handler 并把阶段置回「等视图锁」——停摆快照里能
    // 指名道姓的只有 handler，而排队项到**这里**才被解开，别处拿不到这个名字。
    note_round_begin(view_id, &handler);
    // 回调体 + `{{}}` 属性/布局绑定重放（持 view_ref 锁的区间即「渲染让路」的区间）。
    // 绑定重放对所有事件一律执行——它是 per-attr 的短比较，成本与数据回灌不是一个量级。
    // 只把**回调体**放进取消句柄的作用域。收尾三段在作用域外——它们不是业务代码，
    // 不该读到「已取消」；`CancelScope` 也因此只在纯粹的业务区间里被登记。
    // `None` = 串行兜底路径（[`run_one`]），没有令牌可挂，作用域不建。
    let body = WidgetFactory::invoke_callback(view_id, view_ref, &handler, &event);
    let round = match token {
        Some(token) => CALLBACK_CANCEL.scope((view_id, token), body).await,
        None => body.await,
    };
    // 模型行数据（List/Table/Tree 的 `data:`）重注入：**只在低频事件后做**，理由见
    // [`needs_data_sync`]。高频事件处跳过不会丢终态——回调里真改了行数据模型的用户仍可用
    // `global_api::request_data_sync(view_id)` 显式要求回灌。
    // `skip_data_sync` 是发起方（目前只有 -B 的后台任务回投）带走的**显式**结论：
    // 两个条件都判「该回灌」才回灌，任一说不回灌就跳过（判据来源见字段文档）。
    let synced = should_sync_view(skip_data_sync, event_type);
    let sync_start = crate::common::perf::now_opt();
    if synced {
        note_phase(view_id, Phase::InDataSync);
        // 收尾三档（前两档沿用  的定案，只在低频档内再细分）：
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
    //
    // 数据驱动的常驻层显隐。本轮回调可能换了行集（`rows.clear()` /
    // 翻页赋值），而这条路径上没有任何导航或 resize 会再触发重排，故在补投渲染**之前**按当前模型
    // 重求值一次 `rail-visible: {{表达式}}`；值翻转即走一次「重排 + 全量重绘」，与手动 API 共用
    // 同一条落地通路。放在 ③ 之后是为了读到最后一次回灌的行数据，放在 `InRedraw` 之前是为了让
    // 翻转请求的全量帧由同一次的补投消费掉（不多排一帧）。未声明该属性的应用在此一次原子读即早退。
    WidgetFactory::sync_rail_visible_binding(None, view_id).await;
    // Loader 的动态装载同样要「按当前模型重评一次」。本轮回调可能翻了 `active`
    // 或换了 `source` 的绑定值，而这条路径上没有任何导航/resize 会再改组件树。
    // 放在 ③ 之后是为了读到本轮最后一次回灌的字段值；放在 `InRedraw` 之前是为了让装载逼出的
    // 那一帧由同一次的补投消费掉（不多排一帧）。`rebuild: true`：这里就是唯一的落地现场。
    // 成本剖面与 `sync_rail_visible_binding` 同一档：页面没有 Loader 时，一次 VIEW_REGISTRY
    // 短读锁 + 一次借用式树遍历即返回，不克隆树（判据见 `WidgetFactory::sync_loaders`）。
    WidgetFactory::sync_loaders(view_id, true).await;
    note_phase(view_id, Phase::InRedraw);
    Application::request_redraw_dirty_for_view(view_id);
    // 本轮走完（阶段置 Draining + `rounds += 1`）。下一条若继续入同一个任务的 while
    // 循环，`note_round_begin` 会把阶段重新置回等锁；`rounds` 则是区分「起任务后首轮就没走完」
    // 与「跑了很久之后才卡住」的那一维。
    note_round_end(view_id);
}

/// 本次事件是否属**高频档**（每帧都可能来一条：滚动 / 指针采样 / 逐字符或逐采样点输入）。
///
/// 这张表与 [`needs_data_sync`] 共用不是巧合——两者判的是同一件事：「这类事件来得有多密」。
/// 密 ⇒ 每帧白付一次全量行数据回灌（回归修复依据见 [`needs_data_sync`]）；密 ⇒ 同步忙等会
/// 把帧节拍一条一条吃掉，于是它也是  处置分级里**唯一允许限流**的范围（见
/// [`crate::common::perf::CB_THROTTLE_MIN`]：低频离散事件永不进 L3，丢点击属静默丢交互）。
///
/// 合并成一处而非两个各自的 `matches!` 列表，是为了杜绝「加了高频事件却忘了同步另一张表」
/// 这类必然发生的漂移。
///
/// ⚠ [`EventType::TaskDone`](crate::event::EventType::TaskDone)（-B 的后台任务回投）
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
            // M32 手势分档：Pan/Pinch 是每帧连续采样（同 MouseDrag 的 90–240Hz 量级），
            // 归高频走两级合并、不回灌数据；Tap/DoubleTap/LongPress/Swipe 是离散收尾事件，
            // 落低频档（复用 M25·B4 三档判据，不另立门）。
            | EventType::Pan
            | EventType::Pinch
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
/// 平台槽位，core 单测两者都没有（同 [`take_tick_in`] 的取舍）。
fn should_sync_view(skip_data_sync: bool, event_type: EventType) -> bool {
    !skip_data_sync && needs_data_sync(event_type)
}

///  收尾第 ③ 段的三档决策结果。
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SyncPlan {
    /// 本轮**不回灌**（低频 + 视图参与脏集协议 + 脏集为空）。
    Skip,
    /// 只回灌列出的字段（低频 + 脏集非空）。
    Only(Vec<String>),
    /// 全量回灌 —— 与改造前逐字一致的那条路。
    Full,
}

/// 把「脏集读数 + 回归开关」折成本轮回灌档位。
///
/// 抽成纯函数的理由与 [`should_sync_view`] / [`take_tick_in`] 完全同款：`run_round` 需要真实视图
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

/// **集合自动标脏**的并档规则：把手动脏集与指纹 diff 结果折成
/// [`plan_view_sync`] 消费的最终脏集读数。
///
/// 两条规则各自的「为什么」：
/// 1. **手动参与者（`Some(m)`）⇒ `m ∪ auto`**：视图既然已靠 `mark_dirty` 进入节流档，
///    auto 只补它漏标的集合字段（多回灌方向），不会关掉它显式声明的节流，与「失败面恒为多执行」的兜底同向。
/// 2. **未参与（`None`）⇒ `None`（全量），不看 auto 是否为空**：`(len, 首行键)` 指纹
///    看不见等长就地改（中间行改动、首行不变）；曾把 auto 非空升成 `Some(auto)` ⇒ `Only(auto)`，
///    同一回调里只要有别的表改了长度，这些就地改过的表就被整档跳过（advice §19）。
///    「未知 ⇒ 全量」优先于节流收益：没参与脏集协议的视图一律全量，指纹只给已 opt-in 的视图补漏。
///    **自动标脏永远不产生 Skip、也不单独收窄成 Only**。
pub(crate) fn merge_collection_diff(
    manual: Option<Vec<String>>,
    auto: Vec<String>,
) -> Option<Vec<String>> {
    match manual {
        Some(mut m) => {
            for f in auto {
                if !m.contains(&f) {
                    m.push(f);
                }
            }
            Some(m)
        }
        None => None,
    }
}

/// 调度器队列逻辑单测（D4 全序 + 护栏）。
///
/// 只测**纯逻辑**（`push` / `take_tick_in` / 无槽位时的串行兜底）：全局 `STATE` 只有在平台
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

    /// [`item`] 的完整版：带上 `skip_data_sync`（-B 后台任务回投专用维度）。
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

    /// `forget`（视图注销）必须同时清掉队列、在途标记与探针，否则排队事件会跑一个已死视图，
    /// 而留下的探针会成一个指不到任何任务的 `phase` —— 把后来的停摆快照污染成假线索。
    #[test]
    fn forget_drops_both_queue_and_inflight() {
        let vid = 6;
        {
            let mut st = state();
            push(&mut st, vid, item("a", EventType::Click, 7, 0));
            st.inflight.insert(vid);
            st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "a", 0, None));
        }
        CallbackScheduler::forget(vid);
        let st = state();
        assert!(!st.queues.contains_key(&vid));
        assert!(!st.inflight.contains(&vid));
        assert!(!st.probes.contains_key(&vid), "视图注销要连探针一并回收");
    }

    /// 高频档表与回灌表**必须是同一张表**——两者现在共用一处 `matches!`，漂移在类型上不可能，
    /// 但「有人把它拆成两个列表」是可发生的回退，故用断言钉住。
    ///
    /// 顺带钉住处置分级的边界：点击类必须落在低频档，否则  的限流会丢用户交互
    /// （`perf::CB_THROTTLE_MIN` 文档里那条「低频离散事件永不进 L3」的实际生效处）。
    #[test]
    fn high_frequency_table_is_the_same_ruling_as_data_sync() {
        for et in [
            EventType::Scroll,
            EventType::Wheel,
            EventType::MouseMove,
            EventType::MouseDrag,
            EventType::Input,
            // M32 手势：Pan/Pinch 连续采样归高频、不回灌
            EventType::Pan,
            EventType::Pinch,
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
            // M32 手势：Tap/DoubleTap/LongPress/Swipe 离散收尾，落低频档
            EventType::Tap,
            EventType::DoubleTap,
            EventType::LongPress,
            EventType::Swipe,
        ] {
            assert!(!is_high_frequency(et), "{et:?} 是离散交互，限流它 = 静默丢用户操作");
            assert!(needs_data_sync(et), "{et:?} 一次交互一条，回灌得起也该回灌");
        }
    }

    /// M32 验收判据 4：新增的每个手势 EventType 在 `from_str` 有 DSL 名，
    /// 且长/短写法都登记（专防「漏一个 match 臂 ⇒ DSL 写 `@pinch:` 静默不响」）。
    #[test]
    fn gesture_event_types_all_map_from_dsl_names() {
        for (name, expect) in [
            ("tap", EventType::Tap),
            ("doubletap", EventType::DoubleTap),
            ("double-tap", EventType::DoubleTap),
            ("longpress", EventType::LongPress),
            ("long-press", EventType::LongPress),
            ("pan", EventType::Pan),
            ("swipe", EventType::Swipe),
            ("pinch", EventType::Pinch),
            ("rotate", EventType::Rotate),
        ] {
            assert_eq!(
                EventType::from_dsl(name),
                Some(expect),
                "DSL @{name} 必须映射到 {expect:?}"
            );
        }
    }

    /// -B 回投事件的收尾档位：**默认回灌**（结果写回模型后画面自动跟上），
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
        assert!(!should_sync_view(false, EventType::Scroll), "滚动仍不回灌（帧率护栏）");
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

    /// 三档交叉：收尾第 ③ 段的档位必须在「高频 / 空脏集 / 非空脏集」三档上
    /// 各自正确，且 `HYGUI_SYNC_STRICT` 只会把档位**退回全量**。
    ///
    /// 与 [`should_sync_view`] / `take_tick_in` 同款取舍：`run_round` 要真实视图与平台 TaskOps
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

    /// **集合自动标脏并档**：指纹 diff 只能给**已参与协议**的视图加脏，永远不能把
    /// 「未参与协议」的视图折成名单过滤——等长就地改看不见，收窄即静默陈旧（advice §19）。
    #[test]
    fn collection_diff_merge_never_introduces_silence() {
        let f = |names: &[&str]| -> Vec<String> { names.iter().map(|s| s.to_string()).collect() };

        // 规则 1：手动参与者 ⇒ 并集（auto 只补漏标，方向恒为多回灌；manual 顺序原样，auto 追加去重）。
        assert_eq!(
            merge_collection_diff(Some(f(&["rows"])), f(&["rows", "dept_options"])),
            Some(f(&["rows", "dept_options"])),
            "手动脏集必须原样在前，diff 增量在后且去重"
        );
        assert_eq!(
            merge_collection_diff(Some(f(&["rows"])), Vec::new()),
            Some(f(&["rows"])),
            "指纹无变时手动语义逐字不变"
        );

        // 规则 2：未参与 ⇒ 恒为「未知」（全量），与 auto 是否为空无关。
        // **绝不能**折成 Some(空)=Skip，也**绝不能**升成 Some(auto)=Only。
        assert_eq!(
            merge_collection_diff(None, Vec::new()),
            None,
            "指纹没变 ≠ 没有变，未参与视图的默认结局必须还是全量"
        );
        assert_eq!(
            merge_collection_diff(None, f(&["history"])),
            None,
            "§19：同一轮里虽有别的表改了长度，未参与视图仍须全量——等长就地改的那几张表不能被 Only 名单跳过"
        );

        // 与档位决策的贯通：未参与视图的读数经 plan_view_sync 必落在 Full。
        assert_eq!(
            plan_view_sync(merge_collection_diff(None, f(&["rows"])), false),
            SyncPlan::Full,
            "自动标脏只给手动参与者节流，未参与视图永远走全量"
        );
    }

    // ==================== 停摆自检与在途兜底 ====================

    use crate::common::time_compat::Instant;

    /// 造一个「已进入 `phase` 达 `held_ms`」的探针（`warned_ago_ms` = 上次告警距今多少毫秒）。
    ///
    /// 全部时刻都以**传入的 `now`** 为基准反推：`Instant` 只能减不能加，而 [`stalled_rows_in`]
    /// 判的就是「相对那个 `now`」的停留与冷却。若探针自己取一次 `Instant::now()`、扫描时再取
    /// 一次，两次采样之差会掺进 `held_ms`，冷却那几条断言就会在机器抖动时偶发翻转。
    fn probe_at(
        now: Instant,
        phase: Phase,
        held_ms: u128,
        handler: &str,
        rounds: u64,
        warned_ago_ms: Option<u128>,
    ) -> Probe {
        let back = |ms: u128| {
            now.checked_sub(std::time::Duration::from_millis(ms as u64))
                .unwrap_or_else(Instant::now)
        };
        Probe {
            phase,
            since: back(held_ms),
            handler: handler.to_string(),
            rounds,
            #[cfg(not(target_arch = "wasm32"))]
            entry_bt: None,
            warned: warned_ago_ms.map(back),
        }
    }

    /// 停摆 = 「停留超阈」**与**「不在告警冷却里」，两个条件缺一不可。
    ///
    /// 阈值不当参数传而是取线上旋钮：否则门禁测的是「自己喂的那个数」，env 一改就测不到真值。
    #[test]
    fn stall_requires_both_threshold_and_cooling_expiry() {
        let th = crate::common::perf::stall_callback_ms();
        assert!(!is_stalled(0, None), "刚进入阶段不算停摆");
        assert!(!is_stalled(th - 1, None), "未达阈值不算停摆");
        assert!(is_stalled(th, None), "达阈值且无历史告警 ⇒ 可告");
        assert!(!is_stalled(th * 4, Some(STALL_REARM_MS - 1)), "冷却期内不得重复刷屏");
        assert!(is_stalled(th * 4, Some(STALL_REARM_MS)), "冷却到期后可再报一次");
    }

    /// 快照只报**真有在途任务**的视图，并按停留时长降序；顺带把「命中即记冷却」钉住。
    #[test]
    fn stalled_rows_report_only_inflight_views_and_carry_the_phase_snapshot() {
        let mut st = State::default();
        let th = crate::common::perf::stall_callback_ms();
        let now = Instant::now();

        // 视图 30：卡在 in-callback 刚达阈值 ⇒ 应上报（带 handler / 积压 / 轮次）。
        st.inflight.insert(30);
        push(&mut st, 30, item("a", EventType::Click, 7, 0));
        push(&mut st, 30, item("b", EventType::Click, 7, 1));
        st.probes.insert(30, probe_at(now, Phase::InCallback, th, "load_rows", 4, None));
        // 视图 31：有探针却**无在途任务**（刚排空、待回收的窗口）⇒ 不得上报。
        st.probes.insert(31, probe_at(now, Phase::InDataSync, th * 2, "heavy", 0, None));
        // 视图 32：在途但只停了一瞬 ⇒ 不上报。
        st.inflight.insert(32);
        st.probes.insert(32, probe_at(now, Phase::WaitViewLock, 0, "on_click", 0, None));
        // 视图 33：在途 + 超阈，但上次告警还在冷却里 ⇒ 不上报（否则每点一次刷一行同质告警）。
        st.inflight.insert(33);
        st.probes.insert(33, probe_at(now, Phase::InCallback, th, "dup", 9, Some(1)));
        // 视图 34：在途 + 停留最久 ⇒ 必须排在第一位（「首个卡住的」就是嫌疑人）。
        st.inflight.insert(34);
        st.probes.insert(34, probe_at(now, Phase::Spawned, th + 500, "never_ran", 0, None));

        let rows = stalled_rows_in(&mut st, now);
        assert_eq!(
            rows.iter().map(|r| r.view_id).collect::<Vec<_>>(),
            vec![34, 30],
            "只报在途且超阈的视图，且停留最久在前"
        );
        let focus = rows.iter().find(|r| r.view_id == 30).unwrap();
        assert_eq!(focus.phase, "in-callback", "phase 串是日志契约，改名等于改契约");
        assert_eq!(focus.handler, "load_rows");
        assert_eq!(focus.queued, 2, "快照要带上「还有多少条没跑」，这才是积压的直接证据");
        assert_eq!(focus.rounds, 4, "轮次用来区分「首轮就没走完」与「跑了很久之后卡住」");

        // 命中即记告警时刻 ⇒ 紧接着再扫一次必须被冷却全部挡掉（不重复刷屏）。
        let again = stalled_rows_in(&mut st, now);
        assert!(
            again.is_empty(),
            "同一次扫描后立刻再扫必须被冷却挡掉，实际仍报：{again:?}"
        );
    }

    /// 日志正文：焦点视图排第一，其余卡住的并列在 `also-stuck`，只有自己不追加该段。
    #[test]
    fn stall_line_puts_the_focus_view_first_and_appends_the_others() {
        let rows = vec![
            StallRow {
                view_id: 40,
                phase: "spawned",
                held_ms: 9_000,
                handler: "never_ran".to_string(),
                queued: 0,
                rounds: 0,
            },
            StallRow {
                view_id: 41,
                phase: "in-callback",
                held_ms: 5_000,
                handler: "load_rows".to_string(),
                queued: 2,
                rounds: 3,
            },
        ];
        let line = stall_line(&rows, 41);
        assert!(
            line.starts_with("view=41;phase=in-callback;held=5000ms;handler=load_rows;queued=2;rounds=3"),
            "用户刚点的那个视图必须排在最前，实际：{line}"
        );
        assert!(
            line.contains(";also-stuck=[view=40;phase=spawned"),
            "其余卡住的视图要并列在后面——这是「跨视图同灭」的唯一线索，事后无法重建，实际：{line}"
        );

        // 焦点视图不在表里（它自己是本次新起任务的视图）⇒ 仍要给一行可 grep 的输出。
        let solo = stall_line(&rows[..1], 99);
        assert!(solo.starts_with("view=99;phase=unknown"), "焦点无探针时降级成占位段，实际：{solo}");
        assert!(solo.contains("also-stuck=[view=40"), "焦点之外仍卡着的必须报出来，实际：{solo}");

        // 只有焦点视图自己 ⇒ 不追加空段（免得日志里出现 `also-stuck=[]` 这种噪声）。
        assert!(!stall_line(&rows[..1], 40).contains("also-stuck"), "单视图停摆不该带 also-stuck");
    }

    /// 任务收尾：在途标记无条件清，探针只在**确实排空**时回收（否则 `probes` 会泄漏）。
    #[test]
    fn finish_task_in_clears_the_mark_and_reclaims_the_probe_only_when_drained() {
        let mut st = State::default();
        let now = Instant::now();
        st.inflight.insert(50);
        st.probes.insert(50, probe_at(now, Phase::InCallback, 0, "a", 1, None));
        push(&mut st, 50, item("a", EventType::Click, 7, 0));

        assert_eq!(finish_task_in(&mut st, 50), 1, "回报的是「还剩多少条没跑」");
        assert!(!st.inflight.contains(&50), "在途标记必须无条件清掉");
        assert!(st.probes.contains_key(&50), "还有积压 ⇒ 探针要留给下一轮");

        take_next_in(&mut st, 50).unwrap();
        assert_eq!(finish_task_in(&mut st, 50), 0);
        assert!(
            !st.probes.contains_key(&50),
            "任务真正结束必须回收探针，这是 `probes` 不随视图数单调增长的唯一保证"
        );
    }

    /// 「认领 → 起任务」必须原子：否则兜底排水会与同一时刻的提交各起一个任务跑同一视图。
    #[test]
    fn claim_backlog_never_hands_the_same_view_to_two_tasks() {
        let mut st = State::default();
        let vid = 60;
        assert!(!claim_backlog(&mut st, vid), "空队列 ⇒ 不认领（否则会起一个空任务把标记悬着）");
        assert!(!st.inflight.contains(&vid));

        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        assert!(claim_backlog(&mut st, vid), "有积压且无在途 ⇒ 认领成功");
        assert!(!claim_backlog(&mut st, vid), "已有在途 ⇒ 第二次认领必须失败（D4 单在途）");

        assert_eq!(undo_claim_in(&mut st, vid), 1, "反认领回报队列剩余条数");
        assert!(!st.inflight.contains(&vid) && !st.probes.contains_key(&vid));
        assert_eq!(
            st.queues.get(&vid).map(|q| q.len()),
            Some(1),
            "条目必须完好留在队列里 ⇒ 丢任务只能发生在「起不来」那一瞬，不能丢事件"
        );
    }

    /// 探针必须跟着在途任务走，且同阶段重复标注不重置停留起点。
    #[test]
    fn probes_follow_the_inflight_task_and_same_phase_does_not_reset_the_clock() {
        let mut st = State::default();
        // 无在途任务 ⇒ 一个字都不写：`invoke_callback` 也会经由串行兜底路径（`run_one`）被调用，
        // 那条路上没人在事后回收，建了探针就是随导航次数无界增长的泄漏。
        note_phase_in(&mut st, 70, Phase::InCallback, Some("orphan"));
        assert!(st.probes.is_empty(), "无在途任务却建探针 = 泄漏");

        st.inflight.insert(70);
        note_phase_in(&mut st, 70, Phase::WaitViewLock, Some("load_rows"));
        let since = st.probes.get(&70).unwrap().since;
        note_phase_in(&mut st, 70, Phase::WaitViewLock, None);
        let p = st.probes.get(&70).unwrap();
        assert_eq!(p.since, since, "同阶段不得重置停留起点，否则「停留多久」永远读不出来");
        assert_eq!(p.handler, "load_rows", "不给 handler 就保留原值");

        std::thread::sleep(std::time::Duration::from_millis(2));
        note_phase_in(&mut st, 70, Phase::InCallback, None);
        let p = st.probes.get(&70).unwrap();
        assert_ne!(p.since, since, "换阶段必须重开计时");
        assert_eq!(p.phase, Phase::InCallback);
        assert_eq!(p.rounds, 0, "轮次只在一轮结束时自增，与阶段标注无关");
    }

    /// b：看门狗「泵整体死」判据——心跳不推进且静止达阈值才判死；推进即存活。
    #[test]
    fn beat_is_stale_only_when_frozen_past_threshold() {
        assert!(beat_is_stale(10, 10, 3_000, 2_500), "心跳静止超阈应判死");
        assert!(!beat_is_stale(10, 10, 1_000, 2_500), "未到阈值不得误报");
        assert!(!beat_is_stale(10, 11, 9_999, 2_500), "心跳推进恒为存活，不误报");
    }

    /// a：泵内探针重查**不依赖 submit**——无任何入队/提交，仅一条在途探针
    /// 停留超阈，也应被重查出来（「用户停点后自检免检」那一格的逻辑内核）。
    #[test]
    fn probe_rescan_reports_held_without_any_submit() {
        let mut st = State::default();
        let th = crate::common::perf::stall_callback_ms();
        let now = Instant::now();
        // 只有一条在途探针，**不** push 任何队列项：模拟「用户已停止点击」。
        st.inflight.insert(80);
        st.probes.insert(80, probe_at(now, Phase::InCallback, th + 1_000, "on_click", 0, None));
        let rows = stalled_rows_in(&mut st, now);
        assert_eq!(rows.len(), 1, "无 submit 也应重查出停摆");
        assert_eq!(rows[0].view_id, 80);
        assert_eq!(rows[0].phase, "in-callback");
        assert!(stalled_rows_in(&mut st, now).is_empty(), "命中即记冷却，重查不得重复刷屏");
    }

    /// 取消在取件点生效——丢弃剩余积压、回收全部记账，且把
    /// 「卡在哪一档」作为读数交出去（日志就是靠它区分「真卡死」与「打断在框架收尾」）。
    #[test]
    fn cancel_drops_backlog_and_clears_all_bookkeeping() {
        let mut st = State::default();
        let vid = 81;
        st.inflight.insert(vid);
        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        push(&mut st, vid, item("b", EventType::Click, 7, 1));
        st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "a", 2, None));
        // 建令牌并置取消（等价于看门狗 cancel_all 的逐视图效果）。
        cancel_token_in(&mut st, vid).cancel();

        match take_tick_in(&mut st, vid) {
            Tick::Cancelled(info) => {
                assert_eq!(info.phase, "in-callback", "读数必须是「取消前停在哪」，而不是 cancelled 本身");
                assert_eq!(info.handler, "a");
                assert_eq!(info.rounds, 2);
                assert_eq!(info.queued, 2, "两条积压都被丢弃，且要能报出来");
            }
            Tick::Run(..) => panic!("取消后不得再取下一条"),
            Tick::Idle => panic!("已取消必须走 Cancelled 而不是悄悄变成「排空」"),
        }
        assert!(!st.inflight.contains(&vid), "取消须清在途标记");
        assert!(!st.probes.contains_key(&vid), "取消须回收探针（否则就是一个指不到任务的 phase）");
        assert!(!st.queues.contains_key(&vid), "取消须丢弃剩余积压");
        assert!(!st.cancels.contains_key(&vid), "取消令牌一并回收");

        // 幂等：第二遍什么都找不到，也不得 panic（在途取消 + 轮间取消会各调一次）。
        let again = purge_cancelled_in(&mut st, vid);
        assert_eq!(again.queued, 0);
        assert_eq!(again.phase, "unknown", "无探针时降级成占位，不得谎报一个阶段");
    }

    /// 取消时丢弃的积压要留下**可读回执**，字段与 `perf|callback.cancel` 同源；
    /// 幂等的空 purge 不产生回执（否则业务每次补偿都要多读一条空记录）。
    #[test]
    fn purge_records_a_report_matching_the_dropped_backlog() {
        let mut st = State::default();
        let vid = 82;
        st.inflight.insert(vid);
        push(&mut st, vid, item("slow", EventType::Click, 7, 0));
        push(&mut st, vid, item("slow", EventType::Click, 7, 1));
        st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "slow", 3, None));
        cancel_token_in(&mut st, vid).cancel();

        let info = purge_cancelled_in(&mut st, vid);
        assert_eq!(st.reports.len(), 1, "丢掉 2 条积压 ⇒ 必须有一条回执");
        let r = st.reports.front().unwrap();
        assert_eq!(r.view_id, vid);
        assert_eq!(r.queued, info.queued, "回执与日志必须同一个读数（判据 ②）");
        assert_eq!(r.queued, 2);
        assert_eq!(r.handler, "slow");
        assert_eq!(r.phase, "in-callback");
        assert_eq!(r.rounds, 3);

        // 幂等重跑：什么都没丢 ⇒ 不写回执。
        purge_cancelled_in(&mut st, vid);
        assert_eq!(st.reports.len(), 1, "空 purge 不得伪造一条 queued=0 的回执");
    }

    /// 回执队列有上限，溢出**丢最旧并计数**，绝不无界增长。
    #[test]
    fn cancel_reports_stop_at_the_cap_and_count_the_overflow() {
        let mut st = State::default();
        let info = PurgeInfo {
            phase: "in-callback",
            handler: "slow".to_string(),
            rounds: 1,
            held_ms: 100,
            queued: 1,
        };
        for i in 0..CANCEL_REPORT_CAP + 5 {
            record_cancel_in(&mut st, 100 + i as ViewId, &info);
        }
        assert_eq!(st.reports.len(), CANCEL_REPORT_CAP, "回执表不得越过上限");
        assert_eq!(st.reports_dropped, 5, "溢出的 5 条必须计数，不能静默");
        assert_eq!(
            st.reports.front().map(|r| r.view_id),
            Some(100 + 5),
            "丢的必须是最旧的（业务最需要「刚刚那一下丢了什么」）"
        );
    }

    /// 定点取消只打 `phase=in-callback` 且停留最久的那个；一条都没有时才回退全量。
    ///
    /// 反面（全量广播）就是 B1 的钝刀效应：旁边停留更久、但正正常跑绑定重放的视图会被白白清空。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn targeted_cancel_only_hits_the_in_callback_view_and_falls_back_to_all() {
        let _serial = EXTERNAL_WAIT_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let (a, b, c) = (9_101, 9_102, 9_103);
        let (ta, tb, tc) = {
            let mut st = state();
            let ta = cancel_token_in(&mut st, a);
            let tb = cancel_token_in(&mut st, b);
            let tc = cancel_token_in(&mut st, c);
            (ta, tb, tc)
        };
        let heads = vec![
            StallRow {
                view_id: a,
                phase: "in-callback",
                held_ms: 5_000,
                handler: "slow".to_string(),
                queued: 3,
                rounds: 1,
            },
            StallRow {
                view_id: b,
                phase: "in-replay",
                held_ms: 9_000,
                handler: "replay".to_string(),
                queued: 1,
                rounds: 2,
            },
        ];
        assert_eq!(cancel_stalled_best_effort(&heads), 1, "只置位一个令牌");
        assert!(ta.is_cancelled(), "真正的停摆者必须被打掉");
        assert!(
            !tb.is_cancelled(),
            "停留更久但不在 in-callback 的视图是无辜的：全量广播会连它一起清空"
        );
        assert!(!tc.is_cancelled(), "不在快照里的视图更不应受影响");

        // 回退：一条 `in-callback` 都没有 ⇒ 卡点在框架侧，只能全量取消。
        // 先把 c 撤出令牌表，否则全量回退必然把它也打掉（那样就测不出「回退＝全部」了）；
        // 且 `STATE` 是进程级的，并行用例可能另有令牌 ⇒ 只断言「不少于 a/b」。
        {
            let mut st = state();
            st.cancels.remove(&c);
        }
        let no_cb = vec![StallRow {
            view_id: b,
            phase: "wait-view-lock",
            held_ms: 9_000,
            handler: "lock".to_string(),
            queued: 1,
            rounds: 0,
        }];
        assert!(
            cancel_stalled_best_effort(&no_cb) >= 2,
            "回退全量：a/b 两个令牌都应被置位"
        );
        assert!(tb.is_cancelled() && ta.is_cancelled());

        // 清理进程级现场，避免影响并行用例。
        let mut st = state();
        st.cancels.remove(&a);
        st.cancels.remove(&b);
    }

    /// 回执队列是**取走式**（drain），读一次即清；重复读只能看到新产生的。
    #[test]
    fn take_cancel_reports_drains_the_queue() {
        // 与  那条共享全局队列的用例互斥（见 [`REPORT_QUEUE_TEST_LOCK`]）。
        let _serial = REPORT_QUEUE_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let vid = 9_201;
        { let _ = take_cancel_reports(); }
        {
            let mut st = state();
            record_cancel_in(
                &mut st,
                vid,
                &PurgeInfo {
                    phase: "in-callback",
                    handler: "slow".to_string(),
                    rounds: 4,
                    held_ms: 7_000,
                    queued: 10,
                },
            );
        }
        let got = take_cancel_reports();
        let mine: Vec<&CancelReport> = got.iter().filter(|r| r.view_id == vid).collect();
        assert_eq!(mine.len(), 1, "回执必须能取到（判据 ③：连点 10 次 ⇒ queued=10）");
        assert_eq!(mine[0].queued, 10);
        assert_eq!(mine[0].held_ms, 7_000);
        assert!(
            !take_cancel_reports().iter().any(|r| r.view_id == vid),
            "取走即清空，重复读不得再看见同一条"
        );
    }

    /// 令牌的两半——「置位早于注册」不丢唤醒（permit 语义），以及「真的能把挂起的
    /// 等待者叫起来」。后者正是旧 `AtomicBool` 做不到的那一半（置位后没人再 poll 它）。
    #[test]
    fn cancel_token_wakes_a_parked_waiter_and_never_loses_the_wakeup() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");

        // ① 先置位、后等待：`Notify` 的 permit 使 `notified()` 立刻就绪。
        let early = Arc::new(CancelToken::new());
        early.cancel();
        rt.block_on(async {
            tokio::time::timeout(std::time::Duration::from_millis(200), early.wait_cancelled())
                .await
                .expect("已置位的令牌必须立即返回，否则「先取消、后跑任务」的那条路就丢了");
        });
        assert!(early.is_cancelled());

        // ② 先挂起、后置位：等待者必须被**唤醒**而不仅仅是「下次 poll 时看到标志」。
        let parked = Arc::new(CancelToken::new());
        let for_task = parked.clone();
        rt.block_on(async {
            let waiter = tokio::spawn(async move { for_task.wait_cancelled().await });
            // 给它一个 poll 窗口进入挂起状态。
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            assert!(!waiter.is_finished(), "未置位前等待者应仍挂起（否则本用例什么都没验证）");
            parked.cancel();
            tokio::time::timeout(std::time::Duration::from_millis(500), waiter)
                .await
                .expect("cancel 必须唤醒挂起的等待者")
                .expect("等待任务不得 panic");
        });
    }

    /// 句柄只在回调体的作用域里存在，且与  的令牌是**同一个 `Arc`**。
    #[test]
    fn cancel_handle_exists_only_inside_the_callback_scope_and_shares_the_token() {
        // 作用域外（泵侧、单测裸调用）恒为 None：它们不是业务代码，不该拿到句柄。
        assert!(current_cancel_handle().is_none(), "回调体之外不得凭空拿到句柄");
        // 判据 2 的第二个入口：后台线程不在任何 task 的 task_local 作用域里。
        let from_thread = std::thread::spawn(current_cancel_handle)
            .join()
            .expect("后台线程不得 panic");
        assert!(from_thread.is_none(), "后台线程必须同样返回 None");

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let token = Arc::new(CancelToken::new());
        let handle = rt
            .block_on(CALLBACK_CANCEL.scope((7, token.clone()), async { current_cancel_handle() }))
            .expect("回调体作用域内必须取得到句柄");
        assert_eq!(handle.view_id(), 7, "句柄要自报打断的是哪个视图");
        assert!(!handle.is_cancelled(), "未置位时不得谎报已取消");
        assert!(
            Arc::ptr_eq(&handle.token, &token),
            "必须复用同一条取消链的 Arc，另建令牌就是两条互不相知的取消链"
        );

        // `cancelled()` 与 `wait_cancelled` 同源：置位后立即就绪（句柄是 Clone，可带出作用域等）。
        let cloned = handle.clone();
        rt.block_on(async {
            token.cancel();
            tokio::time::timeout(std::time::Duration::from_millis(200), cloned.cancelled())
                .await
                .expect("置位后 cancelled() 必须立即返回");
        });
        assert!(handle.is_cancelled(), "句柄读到的状态必须与调度器看到的一致");

        // 作用域结束后 task_local 自动清空（task_local 的语义，不靠手工收尾）。
        assert!(current_cancel_handle().is_none(), "作用域结束即失效");
    }

    /// 清理只在令牌置位时执行，且至多一次；`disarm()` 可显式放弃。
    #[test]
    fn cancel_scope_fires_cleanup_only_when_cancelled_and_disarm_opts_out() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");

        // ① 正常返回：本轮结果已生效，回滚反而是破坏 ⇒ 一字不执行。
        let token = Arc::new(CancelToken::new());
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        rt.block_on(CALLBACK_CANCEL.scope((7, token), async move {
            let _scope = CancelScope::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            });
        }));
        assert_eq!(hits.load(Ordering::SeqCst), 0, "未取消时 drop 不得触发清理");

        // ② 已置位：drop 即执行（`select!` 打断本轮 future 时的现场）。
        let token = Arc::new(CancelToken::new());
        token.cancel();
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        rt.block_on(CALLBACK_CANCEL.scope((8, token), async move {
            let _scope = CancelScope::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            });
        }));
        assert_eq!(hits.load(Ordering::SeqCst), 1, "取消后 drop 必须执行且只执行一次");

        // ③ disarm：已取消也照样不执行（业务已自行安顿好的场景）。
        let token = Arc::new(CancelToken::new());
        token.cancel();
        let hits = Arc::new(AtomicUsize::new(0));
        let counter = hits.clone();
        rt.block_on(CALLBACK_CANCEL.scope((9, token), async move {
            if let Some(scope) = CancelScope::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }) {
                scope.disarm();
            }
        }));
        assert_eq!(hits.load(Ordering::SeqCst), 0, "disarm 后不得再执行清理");

        // ④ 作用域外：无从感知取消 ⇒ 返回 None，业务照原路执行。
        assert!(CancelScope::new(|| {}).is_none(), "回调体外只能返回 None");
    }

    /// 超时预算到点 ⇒ 折算成**一次真实取消**，本轮在让出点被丢弃、`CancelScope` 清理执行。
    ///
    /// 用例刻意复刻 [`run_view_queue`] 的竞速形状：`wait_cancelled()` future 在**挂预算之前**就建好
    /// （它当时只会 park 在 `notified()` 上），预算由回调体自己挂。这正是「运行期才决定这一步值
    /// 多少毫秒」的真实形态 —— 如果 `arm_deadline` 不唤醒等待侧，这条用例就会跑满 2s 而不是一路
    /// 到点，判据即失效。
    #[test]
    fn cancel_scope_deadline_voids_the_round_at_the_next_yield_point() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let token = Arc::new(CancelToken::new());
        let cleaned = Arc::new(AtomicBool::new(false));
        let completed = Arc::new(AtomicBool::new(false));
        let (t, c, d) = (token.clone(), cleaned.clone(), completed.clone());

        let start = crate::common::time_compat::Instant::now();
        let cancelled_branch_won = rt.block_on(async move {
            let wait = t.wait_cancelled();
            tokio::select! {
                biased;
                _ = wait => true,
                _ = CALLBACK_CANCEL.scope((7, t.clone()), async move {
                    let mut scope = CancelScope::new(move || {
                        c.store(true, Ordering::SeqCst);
                    })
                    .expect("回调体内应登记得到 scope");
                    assert!(scope.arm_deadline(30), "未取消时预算应挂得上");
                    // 远长于预算：本轮正常跑不完，被预算在让出点掐掉
                    crate::common::task::sleep_ms(2_000).await;
                    d.store(true, Ordering::SeqCst);
                }) => false,
            }
        });
        let held = start.elapsed().as_millis();

        assert!(cancelled_branch_won, "预算到点必须折算成一次取消（与看门狗走同一条竞速分支）");
        assert!(!completed.load(Ordering::SeqCst), "本轮 future 应被丢弃，不得跑到末尾");
        assert!(cleaned.load(Ordering::SeqCst), "预算作废即「本轮被取消」⇒ CancelScope 清理必须执行");
        assert!(token.is_cancelled(), "标志位是唯一权威：业务自查 `is_cancelled()` 也要看得到");
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "到点后预算须作废，不留残值");
        assert!(held < 1_500, "应在预算 30ms 附近收摊，实得 {held}ms（跑满 2s = 预算根本没生效）");
    }

    ///  的反面与护栏：**没到点就不许咬人**，走完必须撤预算（令牌按视图复用），
    /// 且撤回是**按值** CAS —— 别人（下一轮 / 另一条 scope）挂的那条不许被我摘掉。
    #[test]
    fn cancel_scope_deadline_is_withdrawn_on_normal_completion_and_only_by_value() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let token = Arc::new(CancelToken::new());

        // ① 挂 5s 预算、只让出 1ms ⇒ 正常走完：不取消、且预算被 Drop 撤干净。
        let for_scope = token.clone();
        rt.block_on(CALLBACK_CANCEL.scope((7, for_scope), async {
            let _budget = CancelScope::deadline(5_000).expect("回调体内应挂得上预算");
            crate::common::task::sleep_ms(1).await;
        }));
        assert!(!token.is_cancelled(), "预算没到点就不得取消本轮");
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "漏撤会让同一视图的下一轮被误伤");

        // ② 按值 CAS：值不匹配即说明有人接了手，只能让它去。
        let armed = token.arm_deadline(9_000);
        assert_ne!(armed, 0, "`0` 是「未挂」的编码，挂上后不得仍读作未挂");
        token.disarm_deadline(armed + 1);
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), armed, "不得摘掉别人挂的预算");
        token.disarm_deadline(armed);
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "按自己的值撤才生效");

        // ③ 本轮已作废（令牌已置位）⇒ 再挂预算没有意义，须如实返回 false，不静默接受。
        token.cancel();
        let for_scope = token.clone();
        let armed_after_cancel = rt.block_on(CALLBACK_CANCEL.scope((7, for_scope), async {
            CancelScope::new(|| {}).map(|mut scope| scope.arm_deadline(10))
        }));
        assert_eq!(armed_after_cancel, Some(false), "已取消的轮次不得再接预算");
        assert_eq!(token.deadline_ms.load(Ordering::Relaxed), 0, "接不上就不该留值");
    }

    /// 句柄读回的取消现场按 `view_id` 过滤、同视图取**最近**一条。
    ///
    /// 走纯函数 `latest_report_in`（收 `&State`）而不是全局 `STATE`：后者是全进程共享的，
    /// 并行用例的 `take_cancel_reports` 会把这条现场 drain 走 ⇒ 判据会变成偶发红。
    #[test]
    fn latest_cancel_scene_is_per_view_and_newest_wins() {
        let mut st = State::default();
        assert!(latest_report_in(&st, 5).is_none(), "没取消过就没有现场，不得编一个 `unknown` 出来");

        let scene = |phase: &'static str, handler: &str, rounds: u64, queued: usize| PurgeInfo {
            phase,
            handler: handler.to_string(),
            rounds,
            held_ms: 100,
            queued,
        };
        record_cancel_in(&mut st, 5, &scene("in-callback", "a", 1, 1));
        record_cancel_in(&mut st, 6, &scene("in-data-sync", "b", 7, 2));
        record_cancel_in(&mut st, 5, &scene("in-replay", "c", 4, 9));

        let mine = latest_report_in(&st, 5).expect("本视图应有现场");
        assert_eq!(mine.phase, "in-replay", "同视图多次取消 ⇒ 取最近那条");
        assert_eq!(mine.rounds, 4);
        assert_eq!(mine.queued, 9);
        assert_eq!(
            latest_report_in(&st, 6).map(|report| report.handler),
            Some("b".to_string()),
            "别的视图的现场不得串台（句柄是按 view_id 过滤的）"
        );
        assert!(latest_report_in(&st, 7).is_none(), "没在场的视图仍是 None");
    }

    /// 全局回执队列的**测试串行闸**（只锁测试，不动生产代码）：`STATE` 是进程级的，
    /// `take_cancel_reports` 会 drain 它 ⇒ 与同模块别的用例并发时互相偷数据
    /// （口径同 `common::asset_image` 的 `CACHE_TEST_LOCK`）。
    static REPORT_QUEUE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    ///  的接线侧：句柄读的确实**是**  那条共享队列（合并实现，不另建存储），
    /// 且 peek 不取走、`take_cancel_reports` 取走后句柄侧同步看不到。
    #[test]
    fn cancel_handle_reads_the_scene_back_from_the_shared_report_queue() {
        let _serial = REPORT_QUEUE_TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let vid: ViewId = 9_307;
        let _ = take_cancel_reports();
        {
            let mut st = state();
            record_cancel_in(
                &mut st,
                vid,
                &PurgeInfo {
                    phase: "in-callback",
                    handler: "slow".to_string(),
                    rounds: 4,
                    held_ms: 7_000,
                    queued: 10,
                },
            );
        }

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let peek = |rt: &tokio::runtime::Runtime| {
            rt.block_on(CALLBACK_CANCEL.scope((vid, Arc::new(CancelToken::new())), async {
                let handle = current_cancel_handle().expect("回调体内应有句柄");
                (handle.last_phase(), handle.rounds(), handle.last_cancel().map(|r| r.queued))
            }))
        };

        let (phase, rounds, queued) = peek(&rt);
        assert_eq!(phase, Some("in-callback"), "C3 要答的就是「被打断在哪一步」");
        assert_eq!(rounds, Some(4));
        assert_eq!(queued, Some(10));
        assert!(peek(&rt).0.is_some(), "peek **不取走**：同一现场第二次仍读得到");

        let drained = take_cancel_reports();
        assert!(drained.iter().any(|report| report.view_id == vid), "补偿侧仍按同一口径取走");
        assert!(peek(&rt).0.is_none(), "两个消费口共用一份数据：被 drain 走就不该再留一份影子");

        let _ = take_cancel_reports();
    }

    /// 端到端（仅手动）：看门狗能检出「泵心跳静止」并落盘带探针的工件（P0 检测 + P1c）。
    ///
    /// 与单测的区别：这里**真起** `huiyu-cb-watchdog` 线程、真读 env、真写 `%TEMP%` 文件，
    /// 验证的是「停摆发生时机制真的在工作」而不是「纯函数判对了」。
    /// 运行：
    /// cargo test -p huiyu-gui-core --lib -- --ignored --nocapture watchdog_e2e_writes_artifact
    ///
    /// 不测 abort（会杀整个测试进程）与 probe_stall_tick（需真实泵，逻辑已由
    /// `probe_rescan_reports_held_without_any_submit` 覆盖）。
    #[test]
    #[ignore = "起常驻看门狗线程 + sleep，仅手动端到端验证"]
    fn watchdog_e2e_writes_artifact() {
        // 阈值调小到 400ms；必须在看门狗线程首次读 DEADLOCK_MS 之前设。
        // SAFETY: 本测试为 `#[ignore]` 手动单跑（过滤器只命中它），进程内无其它测试并发读写该 env。
        unsafe { std::env::set_var("HYGUI_CB_DEADLOCK_MS", "400") };

        // 模拟「泵卡在回调里」：塞一条在途探针，之后**不再**推进心跳（不调 on_pump_round）。
        {
            let mut st = state();
            st.inflight.insert(9001);
            st.probes.insert(
                9001,
                Probe {
                    phase: Phase::InCallback,
                    since: crate::common::time_compat::Instant::now(),
                    handler: "e2e_deadloop".to_string(),
                    rounds: 0,
                    #[cfg(not(target_arch = "wasm32"))]
                    entry_bt: None,
                    warned: None,
                },
            );
        }

        crate::app::watchdog::ensure_started();
        // 采样 500ms + 阈值 400ms ⇒ 1.5s 内必触发一次。
        std::thread::sleep(std::time::Duration::from_millis(1_500));

        let path = std::env::temp_dir().join(format!("huiyu-cb-deadlock-{}.txt", std::process::id()));
        let body = std::fs::read_to_string(&path).expect("看门狗应已落盘工件");
        assert!(body.contains("huiyu-gui callback deadlock dump"), "工件正文头缺失:\n{body}");
        assert!(body.contains("view=9001"), "工件应含卡住的视图探针:\n{body}");
        assert!(body.contains("handler=e2e_deadloop"), "工件应含 handler 名:\n{body}");
        assert!(body.contains("phase=in-callback"), "工件应含阶段:\n{body}");

        // 清理：移除测试探针并删工件，不污染同进程后续。
        {
            let mut st = state();
            st.inflight.remove(&9001);
            st.probes.remove(&9001);
        }
        let _ = std::fs::remove_file(&path);
    }

    /// P1a：泵若死在「持着调度器锁」的循环里，看门狗 dump 不得阻塞，而是降级成占位文本。
    #[test]
    fn stalled_dump_degrades_when_state_lock_is_held() {
        let guard = state(); // 本线程持锁，模拟「泵死在持锁循环」
        // std::sync::Mutex 的 try_lock 对「已被任何线程（含自己）持着」都返回 Err，
        // 故这里一定走降级分支，而不会阻塞。
        assert_eq!(
            stalled_dump(),
            "state-locked(possible-owner-deadloop)",
            "拿不到 STATE 锁时必须降级，绝不能让看门狗跟着卡死"
        );
        drop(guard);
    }

    /// 看门狗快照与日志/工件读同一份 `probes`，但**不**写 `warned`
    /// （否则一次判死会把泵内重查的告警冷却打掉，让下一次真快回调被静默）。
    ///
    /// 另一处与 `stalled_rows_in` 的区别：这里**不卡阈值**——看门狗判的是「整体已静止」，
    /// 此时任何在途探针都是现场的一部分，漏掉反而丢线索。
    #[test]
    fn stalled_heads_mirror_probes_without_touching_the_warn_cooldown() {
        let vid_a = 96;
        let vid_b = 97;
        {
            let mut st = state();
            st.inflight.insert(vid_a);
            st.inflight.insert(vid_b);
            push(&mut st, vid_a, item("q", EventType::Click, 7, 0));
            let now = Instant::now();
            st.probes.insert(vid_a, probe_at(now, Phase::InCallback, 900, "on_click", 3, None));
            st.probes.insert(vid_b, probe_at(now, Phase::WaitViewLock, 100, "on_load", 1, None));
        }

        let rows = stalled_heads();
        let ours: Vec<_> = rows
            .iter()
            .filter(|r| r.view_id == vid_a || r.view_id == vid_b)
            .collect();
        assert_eq!(ours.len(), 2, "在途视图都必须出现（不分阈值：整体已静止）");
        assert_eq!(ours[0].view_id, vid_a, "停留最久的在前，与 dump 同口径");
        assert_eq!(ours[0].phase, "in-callback", "阶段串是日志契约，钩子拿到的必须同源");
        assert_eq!(ours[0].handler, "on_click");
        assert_eq!(ours[0].queued, 1);
        assert_eq!(ours[0].rounds, 3);

        {
            let st = state();
            assert!(st.probes[&vid_a].warned.is_none(), "读快照不得打掉泵内重查的告警冷却");
            assert!(st.probes[&vid_b].warned.is_none());
        }

        // 收尾：清掉全局 STATE 的残留，避免影响并行用例。
        {
            let mut st = state();
            st.inflight.remove(&vid_a);
            st.inflight.remove(&vid_b);
            st.probes.remove(&vid_a);
            st.probes.remove(&vid_b);
            st.queues.remove(&vid_a);
            st.queues.remove(&vid_b);
        }
    }

    /// 泵尾让出的判据：只看「队列里是否还躺着东西」，常态（无积压）一律不让出。
    #[test]
    fn pump_yield_happens_only_while_a_queue_actually_holds_items() {
        let mut st = State::default();
        let vid = 90;
        assert!(!has_backlog_in(&st), "空表 ⇒ 不让出（这是「常态零成本」的那一半）");

        push(&mut st, vid, item("a", EventType::Click, 7, 0));
        assert!(has_backlog_in(&st), "有积压 ⇒ 泵尾必须给回调任务一个 poll 窗口");

        st.inflight.insert(vid);
        take_next_in(&mut st, vid).unwrap();
        assert!(!has_backlog_in(&st), "正在跑但队列已空 ⇒ 不必让出");

        push(&mut st, vid, item("b", EventType::Click, 7, 1));
        assert!(has_backlog_in(&st), "在途期间新入队的条目同样算积压");
    }

    /// `advice §6.1`：泵尾一次要让**有界的多轮**，不是只让一次。
    ///
    /// 一次 `yield_now` 只换一个 poll 窗口，而同拍齐发的多条定时器回调在视图队列里排成一串，
    /// 于是「这拍跑 1 轮、下拍空 1 轮」交替（台账读数 `1 轮:5682 / 0 轮:189`）。这里钉住判据的
    /// 三个方向：排空即停（常态零成本不变）、有积压就让到配额、配额 0 退回旧行为。
    #[test]
    fn pump_yields_up_to_the_quota_while_the_backlog_drains() {
        assert!(!should_yield(0, false, PUMP_YIELD_ROUNDS), "无积压 ⇒ 一轮都不该让");
        assert!(!should_yield(PUMP_YIELD_ROUNDS, true, PUMP_YIELD_ROUNDS), "到配额 ⇒ 必须停，防自灌积压钉死泵");
        assert!(should_yield(0, true, PUMP_YIELD_ROUNDS), "有积压 ⇒ 至少要能让一轮");

        let mut done = 0;
        while should_yield(done, true, PUMP_YIELD_ROUNDS) {
            done += 1;
        }
        assert_eq!(done, PUMP_YIELD_ROUNDS, "积压不空时应让满配额（旧的「一拍一轮」限额已放开）");
        assert!(!should_yield(0, true, 0), "`HYGUI_CB_YIELD_ROUNDS=0` ⇒ 彻底不让出，env 开关须真的有效");
        const { assert!(PUMP_YIELD_ROUNDS >= 4, "配额小到接近 1 等于没改：同拍齐发的定时器须能在当拍排空"); }
    }

    /// `advice §6.1` 的行为门禁：把「让出」与「回调任务每轮跑掉一条」拼起来看收敛——
    /// 两条积压必须在**同一拍**内被两轮让出跑完，且跑完立刻停止让出（不把泵钉在空转上）。
    #[test]
    fn yielding_drains_a_two_item_backlog_within_one_tick() {
        let mut st = State::default();
        let vid = 91;
        push(&mut st, vid, item("tick_10ms", EventType::Click, 7, 0));
        push(&mut st, vid, item("tick_1000ms", EventType::Click, 7, 1));
        st.inflight.insert(vid);

        let mut rounds = 0;
        while should_yield(rounds, has_backlog_in(&st), PUMP_YIELD_ROUNDS) {
            // 一次 poll 窗口 ≈ 回调任务跑掉队首一条（真实泵里每轮还会 await 绑定重放）。
            assert!(take_next_in(&mut st, vid).is_some(), "第 {rounds} 轮必须取到待执行回调");
            rounds += 1;
        }
        assert_eq!(rounds, 2, "两条积压须在当拍被两轮让出跑完；旧版只让一次 ⇒ 第二条拖到下一拍");
        assert!(!has_backlog_in(&st), "排空后判据须立刻转假，多让的那些轮不得变成空转");
    }

    ///   的**行为**门禁：回调任务中途 panic 也必须把在途标记收掉，且不得丢队列条目。
    ///
    /// 走的是真实 [`InflightGuard::drop`]（不是它的纯内核），因此这一条能同时钉住三件事：
    /// 标记被清、条目原样留在队列、以及 core 单测环境（无 TaskOps 槽位）下「补排水起不来」时
    /// 必须**反认领**，而不是留一个 `inflight` 僵尸 —— 那正是现场「此后点什么都没反应」的形态。
    #[test]
    fn inflight_guard_reclaims_the_mark_even_when_the_task_panics_midway() {
        let vid = 95;
        {
            let mut st = state();
            st.inflight.insert(vid);
            push(&mut st, vid, item("boom", EventType::Click, 7, 0));
            st.probes.insert(vid, probe_at(Instant::now(), Phase::InCallback, 0, "boom", 2, None));
        }
        // 只拦住抛出来的值，不动全局 panic hook（那会与并行跑的其他测试相互干扰）。
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = InflightGuard { view_id: vid };
            panic!("回调体模拟炸锅");
        }));
        assert!(r.is_err());
        {
            let st = state();
            assert!(!st.inflight.contains(&vid), "panic 后在途标记必须被兜底清掉，否则该视图永久只入队");
            assert_eq!(
                st.queues.get(&vid).map(|q| q.len()),
                Some(1),
                "条目必须留在队列里等下一次起任务（兜底只回收标记，不得顺带丢事件）"
            );
            assert!(
                !st.probes.contains_key(&vid),
                "补排水起不来 ⇒ 探针随反认领一并回收，不能留个指不到任务的 phase"
            );
        }
        // 回收后该视图必须能重新被受理：本环境无槽位 ⇒ 走串行兜底，且完全不记账。
        assert!(
            CallbackScheduler::submit(vid, item("next", EventType::Click, 7, 1)).is_some(),
            "标记被兜底回收后，下一次提交必须回到「可起任务」的常态"
        );
        assert_eq!(
            state().queues.get(&vid).map(|q| q.len()),
            Some(1),
            "串行兜底不该往队列里再加东西（剩下的只有 panic 前那一条）"
        );
        // 收尾自清：别把全局 STATE 里的残留留给其他测试。
        CallbackScheduler::forget(vid);
        assert!(!state().queues.contains_key(&vid));
    }

    /// **钩子作用域**的降级分支。
    ///
    /// 钉住三件在真机上看不出来的事：
    /// 1. 钩子内请求本视图服务 ⇒ 判为重入且**记进掩码**（去重：同一服务请求两次仍是一位）；
    /// 2. 钩的是**别的视图**不得牵连本作用域（跨视图并行时必须各判各的）；
    /// 3. 回调分支优先于钩子分支（两层作用域同时成立时只走转投消息那一条，
    ///    否则「消息 + 就地补做」各来一遍，等于把同一轮回灌付两次）。
    #[test]
    fn lifecycle_scope_defers_by_mask_and_yields_to_the_callback_branch() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let vid = 9_900_001u64;

        // 作用域外（泵侧 / 单测裸调用）一律不降级——漏这条就会把正常同步整轮吞掉。
        assert!(!defer_service_if_reentrant(vid, DeferredService::DataSync), "泵侧不得被判为重入");

        let ((), mask) = rt.block_on(scoped_lifecycle(vid, async move {
            assert!(defer_service_if_reentrant(vid, DeferredService::DataSync));
            assert!(defer_service_if_reentrant(vid, DeferredService::DataSync));
            assert!(defer_service_if_reentrant(vid, DeferredService::LayoutReplay));
            assert!(
                !defer_service_if_reentrant(vid + 1, DeferredService::AttrReplay),
                "钩子作用域只对本视图生效，别的视图去等自己的锁是合法的"
            );
        }));
        assert_eq!(
            mask,
            DeferredService::DataSync.bit() | DeferredService::LayoutReplay.bit(),
            "同一服务重复请求须去重，未请求过的位不得凭空出现"
        );
        assert!(
            !defer_service_if_reentrant(vid, DeferredService::DataSync),
            "作用域结束必须复位，否则残留会把该视图此后所有同步都吞掉"
        );

        // 回调 + 钩子两层作用域同时成立：走回调那支（转投消息），钩子掩码须保持为空。
        let ((), nested_mask) = rt.block_on(scoped_lifecycle(vid, async {
            let ((), _yields) = scoped(vid, async {
                assert!(defer_service_if_reentrant(vid, DeferredService::DataSync));
            })
            .await;
        }));
        assert_eq!(nested_mask, 0, "回调分支已把请求转投泵，钩子侧不得再补做一遍");
    }

    /// 外部模态等待租约的串行闸：`has_external_wait` 是进程级的，
    /// 与 `cancel_stalled_best_effort` 的全量回退用例并发会互相干扰。
    #[cfg(not(target_arch = "wasm32"))]
    static EXTERNAL_WAIT_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// 外部模态等待租约：登记 / 嵌套引用计数 / 析构清零，且只豁免持有者视图。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn external_wait_lease_tracks_nested_guards_and_exempts_only_owner() {
        let _serial = EXTERNAL_WAIT_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let (owner, other) = (9_900_101u64, 9_900_102u64);
        assert!(!has_external_wait());
        rt.block_on(CALLBACK_VIEW.scope(owner, async {
            assert_eq!(current_callback_view(), Some(owner));
            let first = begin_external_wait();
            assert!(has_external_wait() && is_external_waiting(owner));
            assert!(!is_external_waiting(other), "只豁免持有租约的视图");
            let second = begin_external_wait();
            assert!(has_external_wait(), "同一视图嵌套租约仍生效");
            drop(first);
            assert!(is_external_waiting(owner), "内层租约仍在，不得提前豁免失效");
            drop(second);
            assert!(!has_external_wait() && !is_external_waiting(owner), "末层析构即清零");
        }));
    }

    /// 看门狗误报的核心回归：原生目录选择器等待用户超过 18s 期间，
    /// 定点取消不得打断持租约的回调，更不得回退「全量取消」。
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn cancel_stalled_best_effort_never_cancels_external_waiter() {
        let _serial = EXTERNAL_WAIT_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("current_thread runtime");
        let vid: ViewId = 9_900_201;
        let token = cancel_token_in(&mut state(), vid);
        let heads = vec![StallRow {
            view_id: vid,
            phase: "in-callback",
            held_ms: 25_000,
            handler: "on_menu_open".to_string(),
            queued: 0,
            rounds: 2,
        }];
        rt.block_on(CALLBACK_VIEW.scope(vid, async {
            let wait = begin_external_wait();
            assert_eq!(
                cancel_stalled_best_effort(&heads),
                0,
                "模态等待期间不得定点取消，也不得回退全量取消"
            );
            assert!(!token.is_cancelled(), "在途的 pick_folder 回调必须继续活着");
            drop(wait);
            assert_eq!(
                cancel_stalled_best_effort(&heads),
                1,
                "租约撤销后若真的卡住，正常取消链须照常生效"
            );
            assert!(token.is_cancelled());
        }));
    }
}
