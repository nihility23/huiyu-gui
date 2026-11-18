//! 应用程序模块
//! 
//! 提供 GUI 应用的核心入口和生命周期管理。
//! 包含 `Application` 结构体：平台无关的应用状态与异步处理逻辑
//! （多窗口管理、UI 消息处理、渲染调度等）。
//! winit 事件循环接缝（阻塞/非阻塞回调、建窗、运行时 Executor）已拆入
//! 独立成员：`huiyu-gui-platform-desktop` / `huiyu-gui-platform-android` / `huiyu-gui-platform-web`。

pub mod app;
/// M33·K3 声明式 Action 注册表（进程级）：视图内 `Action` 结构标签构建期折叠进此表，
/// 供 `Button`/`MenuItem`/`ToolButton` 以 `action:` 引用同一 id ⇒ 同一 handler + 同一快捷键。
/// 边界（非可视件、随进程存续不随视图销毁反注册）见模块头。
pub mod action;
/// M26 状态机与隐式动画：DSL 结构标签 `VisualState`/`VisualStateTransition`/`ImplicitAnimation`
/// 的构建期数据模型（三定义结构 + 跃变/隐式匹配助手）。解析与摘除在 `widget_factory::collect_state_declarations`，
/// 运行期驱动在 `widget_trait::WidgetRegistry`（`reconcile_states` / 隐式动画拦截）。边界见模块头。
pub mod state;
/// M23·G8-B 显式后台执行形态（`Task::of(..).done(..).start(闭包)` 两段式）：把同步烧 CPU 的
/// 长活儿移出 UI 线程，结果经 `UiMessage::TaskDone` 投回 UI 泵、由 done 段（普通回调）写回模型。
/// 边界铁律、平台差别与那处已知语义代价（done 不保证排在同视图后续点击之后）见模块头。
pub mod background_task;
/// 回调并发调度器（Phase 2 · D1/D3/D4）：每视图一条 FIFO + 单在途任务，
/// 把回调从「泵的 inline await」改成「UI 线程上的并发任务」，渲染因此不再等回调。
pub(crate) mod callback_pump;
/// M81 回调取消的**公开门面**：把 `callback_pump` 里的 [`CancelHandle`](cancellation::CancelHandle)
/// / [`CancelScope`](cancellation::CancelScope) / [`current_cancel_handle`](cancellation::current_cancel_handle)
/// 三样抬到 `pub`，业务回调据此「在让出点自查取消 + 登记回滚」。底层仍是 M79 那一条取消链。
pub mod cancellation;
/// M82 停摆/abort 的**应用层钩子**：判死时把结构化现场交给业务（弹“操作超时”、上报监控），
/// abort 前留一次带硬预算的同步机会。未注册时判死路径只多一次空槽判断，常态零成本。
pub mod stall_hook;
/// M84 UI 主线程的**阶段归因**：把「此刻在事件分发 / 整树重建 / 全量光栅 / 增量光栅 / 上屏」
/// 告诉看门狗，停摆日志与工件因此能区分「回调停摆」与「渲染停摆」。纯原子、无锁、无分配。
pub mod main_phase;
/// 回调泵停摆看门狗（advice §37）：独立 OS 线程观察泵心跳，泵/UI 线程整体死时告警。
/// 与 `callback_pump` 的泵内探针重查（不依赖 submit）合起来关掉「静默停摆」两格盲区。
pub(crate) mod watchdog;
/// 视图导航上下文（跨视图传值基座，M17 L8）：进程级 key→value 上下文袋，
/// 供原地导航前写入、目标视图回读（消费式 `take` / 持久式 `get`）。
pub mod nav_context;
/// M36·N4 命令行 argv 预解析（`--hy-*` 框架预留 / `--` 透传 / 其余入应用可读表）+ 进程级应用参数。
pub mod argv;
/// M36·N4 单实例（桌面专属）：loopback TCP 锁、次实例 argv 转发、首实例 accept 线程投 [`UserEvent::SecondaryArgs`]。
pub mod single_instance;