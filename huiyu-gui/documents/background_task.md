# Background Task 后台任务（长回调移出 UI 线程）

## 概述

`background_task::Task` 是 M23·G8 交付的**两段式（可选三段式）执行框架**，把回调体内的耗时计算
从 UI 线程上剥离：UI 段只取快照 + 起活儿 + **立即返回**（µs 量级），后台段在阻塞线程池里算，
算完后结果**投回 UI 泵**、由 done 段（一次普通回调）写回视图模型。

| 适用场景 | 典型例子 |
|----------|----------|
| 同步重计算 | 导出文件（xlsx/PDF）、图片批处理、加密哈希、大表排序 |
| 阻塞 IO | 数据库查询、文件读写、同步网络请求 |
| 连续输入去抖 | 搜索框逐字符过滤、实时预览渲染 |
| 后台帧节拍回投 | 流式数据每帧一条计算结果（洪水场景） |

::: warning 长任务禁止在回调体里同步做
在 D6 泵线程契约下，`yields==0` 的同步回调（自旋 / 阻塞 IO / 重计算）**无法靠 `try_lock` 让路治理**——
它不返回执行器，让路点根本没机会被轮询。唯一出路是**别让它独占 UI 线程**。
本模块就是这条出路的框架级形态。
:::

## 核心概念：两段式边界

```text
┌─── UI 段（回调体，持 view_ref 锁）────┐
│  let rows = self.rows.clone();         │  ← 快照：非 Send 数据在此 clone 出来
│  Task::of(event)                       │
│      .done("handler_done")             │  ← 结果回来后执行哪个处理器
│      .policy(TaskPolicy::Latest)       │  ← 连点只认最后一次
│      .start(move || heavy(rows));      │  ← 起活儿，立即返回
└────────────────────────────────────────┘
          │ token (u64)
          ▼
┌─── 后台段（阻塞线程池，不持任何视图锁）──┐
│  FnOnce() -> T                         │  ← T: Send + 'static
│  绝不碰 self / 视图 / Rc / 非 Send 数据 │
└─────────────────────────────────────────┘
          │ UiMessage::TaskDone → UI 泵
          ▼
┌─── done 段（普通回调，持 view_ref 锁）─────┐
│  match Task::take::<T>(event) {            │  ← 按 token 取回结果
│      TaskOutcome::Done(data) => ...,       │
│      TaskOutcome::Failed(e) => ...,        │
│      TaskOutcome::Stale => ...,            │
│      TaskOutcome::TypeMismatch => ...,     │
│  }                                         │
└────────────────────────────────────────────┘
```

**边界铁律（不可协商）**：
1. 后台段闭包绝不能碰 `self` / 视图 / 任何 `Rc` 或非 `Send` 数据——类型系统即硬边界。
2. 写回只发生在 done handler 里，那里是普通回调，`&mut self` 合法。
3. 结果不进 `Event` 字段，只带一个 `token`：结果落进程侧表，`Task::take` 按 token 取。

## API 形态

### 发起（UI 段）

```rust
use huiyu_gui::core::app::background_task::{Task, TaskPolicy, SyncMode};

#[callback]
async fn on_export(&mut self, event: &Event) {
    let rows = self.rows.clone();           // 快照
    self.status = "导出中…".to_string();
    Task::of(event)
        .done(Self::HANDLER_ON_EXPORT_DONE) // G8-C 编译期常量
        .policy(TaskPolicy::Latest)
        .in_flight(2)                       // 默认 2，本 (视图,handler) 最多同时在途 2 条
        .sync(SyncMode::Auto)
        .start(move || build_xlsx(rows));   // 后台段：不碰 self
}
```

### 收尾（done 段）

```rust
#[callback]
async fn on_export_done(&mut self, event: &Event) {
    match Task::take::<Vec<u8>>(event) {
        TaskOutcome::Done(bytes) => { self.file = bytes; self.status = "完成".into(); }
        TaskOutcome::Failed(e) => self.status = format!("失败：{}", e.message),
        TaskOutcome::Stale => self.status = "已被新的导出取代".into(),
        TaskOutcome::TypeMismatch => self.status = "内部类型错误".into(),
        TaskOutcome::Cancelled => self.status = "已取消".into(),
    }
}
```

### 取消（UI 段，M85）

```rust
let token = Task::of(event).done(Self::HANDLER_ON_EXPORT_DONE).start(move || build(rows));
// …任意时刻（同视图或别处）
Task::cancel(token);        // 等价入口：global_api::cancel_task(token)
```

### 无事件上下文时发起（定时器 tick 等）

```rust
Task::current(widget_id)
    .done("handler_name")
    .start(move || compute());
```

## 配置项

### TaskPolicy — 在途满位时的处置

| 档位 | 行为 | 适用场景 |
|------|------|----------|
| `Latest`（默认） | 挤掉最旧的在途任务，只认最后一次；被取代任务算完后结果丢弃并留痕 | 搜索框、筛选条件、反复导出 |
| `All` | 不挤掉任何已在途任务，达上限则拒绝发起（`start` 返回 `0` + `error!` 日志） | 批量导出、逐张压缩（每条必须交付） |

### SyncMode — done 收尾是否做全量行数据回灌

| 档位 | 行为 | 适用 |
|------|------|------|
| `Auto`（默认） | 来源事件属高频档（滚动/指针/输入）⇒ 不回灌；低频 ⇒ 回灌 | 通用 |
| `Always` | 强制回灌 | 结果写进了 `data:` 绑定的行模型且需画面立刻跟上 |
| `Never` | 强制不回灌 | 结果只写状态字段、由 `{{}}` 属性绑定呈现 |

### 关键常量

| 名称 | 值 | 说明 |
|------|---|------|
| `DEFAULT_IN_FLIGHT` | 2 | 每个 `(视图, handler)` 默认在途上限 |
| `MAX_TOTAL_IN_FLIGHT` | 16 | 全局在途硬上限（护栏，非性能参数） |
| `RESULT_TTL` | 60s | 结果在侧表的最长驻留时间 |
| `RESULT_MAX` | 64 | 结果表条数上限 |
| `CANCEL_TTL` | 600s | 「已取消」标记的最长驻留（要活到后台段真的跑完） |
| `CANCEL_MAX` | 64 | 「已取消」标记条数上限（防「取消了但线程永不返回」堆积） |

## Handler 名编译期常量（G8-C）

`#[view_impl]` 宏为每个 `#[callback]` 方法自动生成一条编译期常量：

```rust
impl MyView {
    pub const HANDLER_ON_EXPORT: &'static str = "on_export";
    pub const HANDLER_ON_EXPORT_DONE: &'static str = "on_export_done";
    // ... 对每个 #[callback] 方法逐一生成
}
```

命名规则：`HANDLER_` + 方法名大写（snake_case → SCREAMING_SNAKE_CASE）。

用途：在 `Task::done()` 等需要 handler 名字符串的位置引用常量，**杜绝拼写错误并让方法重命名自动跟随**。
`done("wrong_name")` 在 G8-C 之前只能在运行时打出 `callback.unhandled` 才发现；改写成
`done(Self::HANDLER_WRONG_NAME)` 时若该方法不存在，编译器直接报 `no associated constant`。

::: tip 故意用字面量的例外
验收夹具中有一处 `Task::done("cb_task_stale_done")` 刻意保留字面量——对应的 `#[callback]` 方法
**故意不实现**，目的是验证视图注销后若归属没摘干净，`handle_callback` 会打出 `callback.unhandled`，
把缺陷暴露出来。正常业务代码一律应用常量。
:::

## 性能度量节点

`HYGUI_PERF=1` 下本模块产出三个独立计时节点，分工如下：

| 节点 | 度量区间 | 判读 |
|------|---------|------|
| `task.result_ready` | 发起(`start`) → 结果入侧表 | 含后台工作量；不是回投延迟 |
| `task.done_latency` | 结果入侧表 → 泵取出并派发 | 回投唤醒延迟；判据 ≤1 帧 |
| `task.take_wait` | 结果入侧表 → done 真正 `take` 到 | 含同视图 FIFO 排队 |

辅助节点：

| 节点 | 触发条件 |
|------|---------|
| `task.inflight` | 每次 `start` 记账一条（可统计峰值与总量） |
| `task.stale` | `TaskPolicy::Latest` 挤占时打一条（warn 级，不受门控） |
| `task.cancel` | `Task::cancel` 真的取消了一条在途任务时打一条（warn 级，不受门控；带 `handler=,view=,token=`） |
| `task.chunk.slow` | `chunked` / `chunked_adaptive` 单片耗时超一帧（warn 级）。`chunked_adaptive` 在「单件本身就超预算」时额外带 `single_item=1`：此时问题不在粒度，须改 `run_blocking` 或拆算法 |
| `callback.stall_scale` | 单次回调墙钟 ≥ 停摆阈值（`HYGUI_PERF_STALL_CB`，默认 3000ms）且 `yielded==0`：**error 级、固定前缀、单次即报**，不等累计次数也不依赖看门狗开关 |

## 回调阻塞的四端事实与禁止清单（2026-11-18 实测）

四端用同一夹具页（`ac/callback_stress`）跑「同步忙等 3000ms」得到的结论：

| 平台 | 异步 `await` 300ms | 同步忙等 3000ms | 框架能做什么 |
|------|------------------|----------------|--------------|
| 桌面 Windows | 零事件循环间隙，画面照常 | 泵心跳停 1500ms 即被看门狗点名，探针给出 `view/handler/held`，工件落 `%TEMP%` | 探针 + 工件 + opt-in abort |
| Android | 同上 | 同上（工件落 `internal_data_path()/tmp`），另见 `perf\|callback.slow` | 同上 |
| Web (wasm) | 实测事件循环间隙为空（3005ms 回调不冻页） | **主线程被占 3031ms，整页冻结**；无第二线程 ⇒ 看门狗空实现 | **只能预防**：分片或 Worker；告警经 console 桥可见（M72·G6） |

由此定下的禁止清单（回调体内一律不做）：

1. 同步忙等 / `std::thread::sleep` / `while` 轮询任何「等别人」的条件（Web 上等于整页冻结，native 上等于掉帧到看门狗报警）；
2. 整段解析大文件 / 全量重算（改 `run_blocking` 或 `background_task::Task`，native 真挪线程，web 就地执行并 warn）；
3. 逐件循环超过一帧（改 `chunked` 或 [`chunked_adaptive`](#与-run_blocking--chunked-的关系)）；
4. 在 web 回调里期待「另一个线程来打断我」——单线程物理上不存在打断者。

取舍速记：**能挪线程就挪（`run_blocking` / `Task`），挪不动就分片（`chunked_adaptive`），两样都不行就是算法要拆**。告警链上 `callback.slow`（16ms 档）→ `callback.stall_scale`（停摆档，error）→ 看门狗 `callback.deadlock`（原生整体停摆）三层按粒度递进，读数不会只有一套口径。

### 判死即打断在途 await（M79，仅原生）

上面那条链原本只做到「看得见」，卡死的回调仍只能重启进程。M79 在原生端补上了第二个半环：

1. 每个视图一张**可唤醒**取消令牌（`AtomicBool` + `tokio::sync::Notify`）。`cancel()` 先置位再 `notify_one()`；
   因为 Notify 带 permit，即使置位发生在任务注册等待**之前**也不会丢唤醒；
2. 泵的视图队列每轮把「跑这一轮」与「令牌被取消」做 `tokio::select!` ⇒ 取消胜出即**丢弃该轮 future**，
   回调体在它正 park 的那个 await 点被 drop；
3. 随后做取消收尾：同一视图的队列 / 在途标记 / 阶段探针一并清空（幂等），并打一条 warn：
   `perf|callback.cancel|<held_us>|view=…;handler=…;phase=cancelled;was=…;rounds=…;queued=…;held=…ms`。
   正常跑完的轮次报 `phase=done`，被丢弃的报 `phase=cancelled`，`was=` 指出停在哪一段。

开关与边界：

- 触发条件只有一个：看门狗判死（泵心跳静止 ≥ `HYGUI_CB_DEADLOCK_MS`，缺省 1500ms）。
  **没判死就绝不取消** ⇒ 正常慢回调（`cb_await` 300ms 之类）零影响。
- `HYGUI_CB_CANCEL_ON_STALL=0` 退回旧的「只报警、要重启」行为（反向对照门禁用它）。
- **同步死循环仍然取消不了**：取消只能在 await 点生效，全程不 await 的回调没有任何让出点。
  这仍是禁止清单第 1 条的地盘，也是 Web 上唯一形态。此类停摆的**唯一出路**是
  `HYGUI_CB_WATCHDOG_ABORT`（判死后先发 `Stalled{kind=Aborted}`、跑 abort 前钩子，再 `process::abort()`）
  或由外部看守重启进程；把 `Task::cancel` / `cancel_view_callbacks` 当「救同步死循环」用一定落空。
  三条边界（取消只在让出点生效 / 同步死循环的唯一出路 / Web 结构性无检测）在
  [ReadMe §6.12.11](../../ReadMe.md#61211-本批次的能力边界与主线程归因m83m86) 里是同一段的三种表述。
- 取消会丢弃这一轮的半成品写入 ⇒ 回调体应幂等（不假设自己总能跑完）；框架不做重试、不跨视图级联。
- Web 无 OS 线程看门狗，本能力**结构性不可用**（不是配置问题）。

取证实跑用的是临时脚本 `verify_cb_cancel.ps1`（点夹具页 ⑭ `cb_never` → 期望 `callback.deadlock` →
`perf|callback.cancel` → 再点 ① 仍正常返回；加 `-Reverse` 跑反向对照）。该类取证脚本**不入版本库、验完即删**，
本文只保留命令形状与读数。

上面这条链的触发者始终是**看门狗**。业务侧想主动感知、主动止损（句柄自查 / 取消时清理 / 自己的超时预算 /
上一轮现场回传）见下文「回调内的协作式取消（M81）」。

### 同一份 3s 活儿的两种写法（M72 真机读数）

桌面 release、未设 `HYGUI_PERF`、`HYGUI_CB_DEADLOCK_MS=600000`（看门狗整轮沉默），夹具页同一份
3000 件 × 1ms 忙等只换写法（门禁：`scripts/verify_cb_stall_scale.ps1`）：

| 写法 | 读数 |
|---|---|
| ② 同步忙等 | `callback.stall_scale: handler=cb_burn view=3 wall=3000ms … yielded==0`（error，单次即报） |
| ⑬ `task::chunked_adaptive`（预算 8ms/片） | 墙钟 3826ms / 443 片 / 片均 6.8ms；**无** `stall_scale`、**无** `callback.slow` |

两列差 826ms，就是 443 次让出的成本。所以分片买的是**可响应**，不是更快；它也不是「换个 API 就不卡」，
而是「主动把一段占死拆成几十上百次可插入的片段」。

### Web 侧告警可见性（M72·G6，2026-11-18）

`callback.slow` / `callback.stall_scale` 都走 `tracing`。wasm 入口原本没有 subscriber（只装了
`console_error_panic_hook`），所以旧注解里的「tracing 在 Web 上是空操作」是真事：3s 忙等在浏览器
控制台里**一条都没有**。平台层现在在 `start()` 第一行装了 tracing→console 桥，默认只放 `WARN` 及以上，
调试时用 `?hygui-log=info`（或 `debug` / `trace` / `off`）改档。

实测（无头 Edge + CDP，夹具页同一份 3000 件 × 1ms 忙等）：桥装之前腿 D 读数 `count=0`；
装上之后连跑两次都是 `count=1`（`callback.stall_scale: handler=cb_burn view=3 wall=3000ms`），
而 await 那条回调恒为 0 条。变的只是「事后能看见」，Web 上仍然没有看门狗、也仍然不能中断。

## 回调内的协作式取消（M81）

上一节讲的是**框架侧**的止损：看门狗判死 → 置位令牌 → 丢弃本轮。M81 补的是**业务侧**的那半边：
让回调体自己能问「我还要不要继续跑」、能在被取消时把现场收拾干净，并且**不必等那个全局阈值**。

入口只有一个模块：`huiyu_gui::core::app::cancellation`（`global_api` 里也有同名转发）。它不是第二套
取消机制——背后是 M79 那同一个 `Arc<CancelToken>`，看门狗怎么置位，业务就怎么被通知；G4 的预算到点
也只是把同一块令牌置位一次，于是 `Drop`、`is_cancelled()`、泵的 `select!` 三侧读到同一个事实。

### 四件套

| 能力 | API | 语义 | 触发者 |
|------|-----|------|--------|
| 自查 / 等待 | `current_cancel_handle()` → `CancelHandle`（读取项见下文「CancelHandle 的读取项」） | 回调体内取句柄；`None` = 没人打算打断我 | 看门狗判死、`cancel_view_callbacks`、预算到点 |
| 取消时清理 | `CancelScope::new(closure)` | 本轮**被取消**才执行闭包（正常返回不执行）；`disarm()` 显式放弃 | M79·G2「取消即 drop 本轮 future」 |
| 超时预算（G4） | `CancelScope::deadline(ms)` / `scope.arm_deadline(ms)` | 本轮活到 `ms` 毫秒就作废；正常走完自动撤预算 | 业务自己（不依赖看门狗阈值） |
| 现场回传（G5） | `handle.last_cancel()` / `last_phase()` / `rounds()` | **下一轮**开头读「上一轮我断在哪、丢了几条积压、跑了几轮」 | 只读 M83 那条回执队列，peek 不取走 |

### 典型写法

```rust
use huiyu_gui::core::app::cancellation::{current_cancel_handle, CancelScope};

#[callback]
async fn on_import(&mut self) {
    // ① 下一轮开头先回读上一轮的现场，再决定怎么补（G5）
    if let Some(handle) = current_cancel_handle() {
        match (handle.last_phase(), handle.rounds()) {
            (Some("in-callback"), Some(0)) => self.status = "上次第一步就断了，重来".into(),
            (Some(_), Some(rounds)) => self.status = format!("上次跑了 {rounds} 轮后被打断"),
            _ => {}
        }
    }
    // ② 登记回滚 + 挂预算：这两件事在正常返回时都静默（结果已生效，回滚反而是破坏）
    let audit = self.audit.clone();
    let mut scope = CancelScope::new(move || audit.lock().unwrap().push("导入已回滚".to_string()))
        .expect("在回调体内一定拿得到");
    scope.arm_deadline(2_000); // 「这次导入最多值 2 秒」，不用等 18s 的全局判死阈值
    // ③ 长活儿里在每个让出点自查，尽早收摊而不是干完再被丢弃
    for chunk in chunks {
        if current_cancel_handle().is_some_and(|h| h.is_cancelled()) { return; }
        process(chunk).await;
    }
}
```

`arm_deadline` 是**替换**语义：同一条 scope 上多次调用等于续期，而另一条 scope（或下一轮）挂的预算
不会被误伤。预算随 `CancelScope` 一起收摊（Drop 里按值 CAS 撤回）——令牌是**按视图复用**的，
若摘不干净就会把预算漏给同一视图的下一轮，那正是「上一轮的超时误杀这一轮」的事故形态。

### CancelHandle 的读取项

| 读取项 | 类型 | 说明 |
|--------|------|------|
| `view_id()` | `ViewId` | 被打断的是哪个视图 |
| `is_cancelled()` | `bool` | 同步读标志位，不 park（让出点自查用） |
| `cancelled().await` | `()` | 等到取消发生；丢进 `tokio::select!` 与业务 await 竞速，在**让出点**提前收摊。挂过预算时到点也走这条分支 |
| `last_cancel()` | `Option<CancelReport>` | 本视图最近一条取消现场（`view_id/handler/phase/rounds/held_ms/queued`） |
| `last_phase()` / `rounds()` | `Option<&'static str>` / `Option<u64>` | 上面那条的两个常用维度：断在哪一档、当时已跑几轮 |

::: warning 现场回传与 `take_cancel_reports` 是同一条队列
G5 按 Roadmap 原定的**合并实现**走：不另建一份 per-view 存储（那就得多一套 cap 与淘汰策略），
句柄直接 peek M83 那条进程级回执队列（cap 32，溢出条数由 `cancel_reports_dropped()` 单独交代）。
代价是显式的：业务若已经把补偿线索 `take_cancel_reports()` drain 走，`last_cancel()` 就读不到那条现场了。
:::

### 边界（与看门狗那一节的分工，不夸大）

- **预算到点仍需一个让出点**才真的丢弃本轮：全程不 await 的同步死循环谁都抢占不了（那条路只有
  `HYGUI_CB_WATCHDOG_ABORT`）。所以预算管的是「await 链太长 / 外部 IO 迟迟不回来」，不是 ② 那种忙等。
- 本轮被丢弃 ⇒ park **之后**的写入不会发生（park 之前写进视图模型的已经生效）。框架不回滚半成品，
  回滚是 `CancelScope` 的职责；也因此闭包必须自己保证**幂等且快**——它跑在回调任务的最后一个 poll 上，
  卡住它就是又一次停摆。
- `current_cancel_handle()` 只覆盖**回调体**。框架收尾三段（属性/布局重放、数据回灌、补投渲染）在作用域外，
  那里返回 `None` 是有意设计：它们不是业务代码，不该读到「已取消」。
- **Web 上预算与自查照样可用**（这是 M81 与 M79 最大的差别）：取消链的等待侧不需要第二条线程，
  wasm 侧的时间源走 `common::time_compat` + `task::sleep_ms`。Web 缺的是**检测**（看门狗空实现），
  不是**打断**——业务自己知道「这步值 2 秒」时，那里也照样能止损。
- `ms = 0` 表示「本轮尽快作废」：内部抬到最小 1ms（`0` 是「未挂预算」的编码，不能同时表示「现在到期」）。

### 常驻门禁与实机取证

| 判据 | 落点 |
|------|------|
| 预算到点在**下一个让出点**丢弃本轮（含 cleanup 执行、标志位与预算归零） | `cancel_scope_deadline_voids_the_round_at_the_next_yield_point` |
| 正常走完自动撤预算 + **按值** CAS 不误摘他人 + 已置位时挂不上 | `cancel_scope_deadline_is_withdrawn_on_normal_completion_and_only_by_value` |
| 现场回传：按视图过滤、同视图取最近一条、不串台 | `latest_cancel_scene_is_per_view_and_newest_wins` |
| 句柄 peek 与 `take_cancel_reports` 共用一条队列（drain 之后读不到） | `cancel_handle_reads_the_scene_back_from_the_shared_report_queue` |
| 清理只在取消时执行、`disarm()` 可显式放弃（G3 原有门禁） | `cancel_scope_fires_cleanup_only_when_cancelled_and_disarm_opts_out` |

实机取证是夹具页 `ac/callback_stress` 的按钮 ⑰ `cb_cancel_scope`：挂 300ms 预算去 await 2s，
期望本轮在预算到点时被丢弃、审计行由 `CancelScope` 写下（而 park 之后的状态条写入**不会**出现），
再点一次 ⑰ 则从 `last_phase()/rounds()` 回读到上一条现场。与 ⑭ 的区别是刻意的：⑭ 走的是
**看门狗判死**那条（需要 `cb-hang` 压低阈值），⑰ 走的是**业务预算**那条（默认档就能点）。

## 平台差别

| 平台 | 后台段行为 | 注意 |
|------|-----------|------|
| **桌面 / Android / iOS** | 真后台线程（`spawn_blocking`），UI 线程整段空闲 | 标准形态 |
| **Web (wasm32)** | 无处可挪，后台段**就地执行**并打一条 `warn` | Web 侧真正的出路是在闭包里用 `task::chunked` 分片：结构不变，画面照样能呼吸；另因已在起活儿时就跑完，`Task::cancel` 恒返回 `false` |
| **无 TaskOps（core 单测 / headless）** | 同 web，就地执行 + `warn` | 绝不静默丢任务；取消同样恒返回 `false` |

## 取消（M85）

`Task::cancel(token) -> bool` 是**协作式取消**，不是「杀掉线程」。它做三件事：

1. **摘归属**：从在途表 / `(视图, handler)` 队列 / 总数里摘掉，此后 `Latest` 挤占与
   `forget_view` 都不会再碰到它；已算完但还没被 `take` 的结果**连带作废**；
2. **记标记**：留一条「已取消」痕迹（有 TTL 与条数上限），供后台段跑完后认出「结果该丢」；
3. **立刻回投** `UiMessage::TaskCancelled`：done handler **照常被调一次**，`Task::take` 返回
   `TaskOutcome::Cancelled`（无载荷）。`skip_data_sync` 沿用发起时的口径，不另造一套。

幂等：token 未发起 / 已完成 / 已被取代 / 已取消过，一律返回 `false` 且无副作用（不重复回投）。

### 取消之后：不重试、不跨视图级联（C2，M86·P2）

取消是**终点**，不是**分支**：被取消的那条任务不会再被框架重放、重试，也不会因为「A 视图的任务被取消」
去动 B 视图的任何任务（跨视图各自独立，与回调侧的全序「跨视图并发、同视图串行」同一口径）。

补偿点只有 `done` 段的 `TaskOutcome::Cancelled` 臂：在这里把载入态收干净、或按业务需要自己决定要不要重发。
框架不持模型快照，半成品写入无法回滚（C1 边界）——这也是为什么「取消」用在只为省掉一次写入的场景时，
收益往往不如直接让结果跑完。Web / 无 TaskOps 的退化路径上没有在途任务，取消恒 `false`，因此不存在「取消后
该不该重试」的问题（原地跑完就是终态）。

### 物理边界：阻塞线程杀不掉（N2）

native 的后台段跑在 `spawn_blocking` 的阻塞池线程上，**无法中断**。所以：

- 取消之后那段活儿**仍会跑完、CPU 照付**；结果被丢弃，日志里以 `thread_leaked=1` 记明
  （取消当时一条 warn，后台段跑完时再一条 warn）；
- 想让活儿真的提前停，只能**闭包自己看一个外部标志并在内部 `return`**（`Arc<AtomicBool>` 之类，
  由业务自己持有）——框架不提供、也不会提供 panic 式中断（N3：`abort` 任务会破坏阻塞池语义）；
- Web / 无 TaskOps 的退化路径是**就地执行**：起活儿时活儿就已经跑完了，取消恒返回 `false`，
  done 段读到的是正常 `Done`——这不是缺陷，是「单线程没有可取消的在途任务」。

### 与取消相关的日志

| 日志 | 时机 |
|---|---|
| `perf|task.cancel` + warn（含 `thread_leaked=1`） | `Task::cancel` 真的取消了一条在途任务 |
| warn「已被取消，后台线程跑完后结果丢弃（thread_leaked=1）」 | 被取消的后台段跑完时 |
| warn「结果无人认领」 | 归属因**其它**原因消失（视图注销 / 被 `Latest` 取代），与取消分开记 |

夹具页按钮 ⑯ `cb_task_cancel` 是这条链的实机取证：起 3s 活儿、300ms 后取消，期望 done 段只被调
一次且拿到 `Cancelled`，此后不再有 `TaskDone`。

**真机读数（2026-11-18 Windows 桌面，debug + `cb-hang`）**：`Task::cancel(token=1) → true`；两条 warn
（取消当刻 + 后台段跑完，均带 `thread_leaked=1`）；`perf|task.cancel` 打点 + `pump.lag|msg=TaskCancelled`
回投；done 段 `cb=5us` 拿到 `Cancelled`、无 `TaskDone`，视图此后照常可点——上述协议每一环都落在真机上。
Web / 无 TaskOps 退化路径（`cancel → false`、done 拿到 `Done`）仍只有单测与同源编译（Web 端夹具页
⑭⑮⑯ 按钮实测不渲染、无入口可点，见 ReadMe §6.12.11⑥）。

## 视图注销与清理

视图被注销时（`CallbackScheduler::forget`），框架自动调用 `Task::forget_view(view_id)`：
- 摘除该视图全部在途归属（后续 `deliver` 走「结果无人认领」分支丢弃）
- 清除已算完但尚未被 `take` 的结果

期望日志只有两条 warn：`view=… 注销，清理 N 条` 与 `token=… 的结果无人认领，已丢弃`。
出现 `Unhandled callback` 或对已注销视图 dispatch = 挂钩失效，必须排查。

## 已知语义代价

`done` 段经消息队列回来，**不保证**排在「同视图内紧随其后的那次点击回调」之后——两条链路不同源
（前者来自后台线程的 `send`，后者来自输入派发）。同视图 FIFO 全序在「跨出 UI 线程」这一步被打断了一次。
第一版不加 generation 比对；后果是极小概率的「旧结果覆盖新交互」，
缓解手段是 `TaskPolicy::Latest`（只认最后一次），已列为连续输入场景的推荐档。

## 与 run_blocking / chunked 的关系

| 形态 | 本视图回调链 | 画面 | 适用 |
|------|------------|------|------|
| `task::run_blocking` | 回调体 `await` 整段（占住同视图 FIFO） | Loading 不顿（UI 线程空闲） | 单次、不需要立即返回回调栈 |
| `task::chunked` | 回调体分片让出（同视图 FIFO 仍被占住） | 每片间画面可插入 | Web 侧、或单件极快的循环 |
| `task::chunked_adaptive` | 同上 | 同上，且片大小自动逼近时间预算 | 单件成本未知（首次解析 / 字体重排 / 解码）时首选；不必猜 `per_chunk` |
| `background_task::Task` | **UI 段立即返回**（同视图 FIFO 释放） | 心跳/其它点击照常 | 需要回调栈立即返回，结果异步写回 |

三者可混合使用：比如 `Task` 的后台段闭包内部可以用 `chunked` 分片（Web 退化路径时有效）。

## 注意

- 后台段闭包返回值 `T` 必须 `Send + 'static`——不能返回引用或 `Rc`。
- `Task::take::<T>()` 的泛型参数 `T` 必须与闭包返回类型逐字一致，否则得到 `TaskOutcome::TypeMismatch`（结果放回表里，不会丢数据）。
- `start()` 返回 `0` 意味着未发起（`All` 策略满位拒绝）——必须检查并处理。
- 不要在 done handler 里再次发起同 handler 的任务——会导致无限循环。换 handler 或用 `in_flight` 限住。
- `SyncMode::Auto` 的判定依据是**发起时的来源事件**（`Task::of(event)` 里的 `event.event_type`），
  不是 done 事件本身的类型（`TaskDone` 恒属低频）。
- 取消**不保证**后台段停下（见「物理边界」）：`Task::cancel` 的返回值只代表「这条在途任务被摘掉了」，
  不代表「活儿停了」。把取消当「省 CPU」用会落空。
- 取消**不重试、不级联**（C2）：要重发由业务在 `Cancelled` 臂里自行发起，框架不会替你再来一次。
- Web 上不仅 `cancel` 恒 `false`，看门狗与主线程阶段归因也**结构性为空**（单线程，没有第二条线程可观测）：
  那里能做的只有分片与事后看 `callback.slow` / `callback.stall_scale`（详见 ReadMe §6.12.11④）。

## 相关组件

- [Button 按钮](button.md) — 常见发起入口
- [Loading 加载指示](loading.md) — 后台执行期间可用的进度反馈
- [Progress Dialog 进度对话框](progress_dialog.md) — 配合 Task 做带取消的长操作
- [Network 网卡与网络状态](network.md) — 示例：后台 TCP ping / DNS 解析
- [Custom Component 自定义组件](custom_component.md) — `#[callback]` 标注体系
