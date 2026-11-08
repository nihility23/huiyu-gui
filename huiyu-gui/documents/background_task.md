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
    }
}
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
| `task.chunk.slow` | `chunked` 分片单片耗时超一帧（warn 级） |

## 平台差别

| 平台 | 后台段行为 | 注意 |
|------|-----------|------|
| **桌面 / Android / iOS** | 真后台线程（`spawn_blocking`），UI 线程整段空闲 | 标准形态 |
| **Web (wasm32)** | 无处可挪，后台段**就地执行**并打一条 `warn` | Web 侧真正的出路是在闭包里用 `task::chunked` 分片：结构不变，画面照样能呼吸 |
| **无 TaskOps（core 单测 / headless）** | 同 web，就地执行 + `warn` | 绝不静默丢任务 |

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
| `background_task::Task` | **UI 段立即返回**（同视图 FIFO 释放） | 心跳/其它点击照常 | 需要回调栈立即返回，结果异步写回 |

三者可混合使用：比如 `Task` 的后台段闭包内部可以用 `chunked` 分片（Web 退化路径时有效）。

## 注意

- 后台段闭包返回值 `T` 必须 `Send + 'static`——不能返回引用或 `Rc`。
- `Task::take::<T>()` 的泛型参数 `T` 必须与闭包返回类型逐字一致，否则得到 `TaskOutcome::TypeMismatch`（结果放回表里，不会丢数据）。
- `start()` 返回 `0` 意味着未发起（`All` 策略满位拒绝）——必须检查并处理。
- 不要在 done handler 里再次发起同 handler 的任务——会导致无限循环。换 handler 或用 `in_flight` 限住。
- `SyncMode::Auto` 的判定依据是**发起时的来源事件**（`Task::of(event)` 里的 `event.event_type`），
  不是 done 事件本身的类型（`TaskDone` 恒属低频）。

## 相关组件

- [Button 按钮](button.md) — 常见发起入口
- [Loading 加载指示](loading.md) — 后台执行期间可用的进度反馈
- [Progress Dialog 进度对话框](progress_dialog.md) — 配合 Task 做带取消的长操作
- [Network 网卡与网络状态](network.md) — 示例：后台 TCP ping / DNS 解析
- [Custom Component 自定义组件](custom_component.md) — `#[callback]` 标注体系
