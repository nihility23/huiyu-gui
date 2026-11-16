# 界面自动化与进程内事件注入 ui_automation（M62·H22）

## 概述

huiyu-gui 提供按组件注入已接线事件回调的公开入口，供登录后自动查询、无人值守回归、
headless 测试等场景驱动界面业务链。注入与真实鼠标最终共用
`WidgetFactory::dispatch_event`，因此 handler 路由、回调限流、绑定重放、数据回灌与补绘
走同一套回调体系；它**不模拟鼠标输入的机械过程**。

- 公开门面：`huiyu_gui::core::common::global_api`（直接依赖 core 时为
  `huiyu_gui_core::common::global_api`）。
- 寻址键：`.ui` 中声明的字符串 `id:`，或同一视图内对应的数值 `widget_id`。
- 路由键：`(widget_id, EventType)`；只有该件确实注册了对应事件回调才会命中。
- 典型用途：进程内触发 `@click`，不要求窗口置前，也不接管用户鼠标。

> “后台 / 无人值守”指不依赖窗口前台和系统输入队列，不等于可以从任意工作线程直接操作
> UI。请在应用的 UI 异步上下文中调用；跨线程任务应先回投到 UI 消息 / 任务体系。

---

## 1. 为什么不用 PostMessage 伪造鼠标消息

Windows 业务侧 A/B 实测已经区分了两条系统输入路径：

| 方式 | 实测结果 | 自动化边界 |
|---|---|---|
| `PostMessageW(WM_MOUSEMOVE / WM_LBUTTONDOWN / WM_LBUTTONUP)` | 未触发框架 `@click` | 消息没有进入框架实际消费的平台输入路径，不能作为点击回归依据 |
| `SendInput` | 能触发真实点击 | 需要目标窗口置前，会移动并接管用户鼠标，不适合后台并行或无人值守回归 |

进程内注入因此解决的是“**怎样可靠驱动已接线的业务回调**”，不是“怎样伪造一次完整
操作系统鼠标输入”。需要验证坐标命中、窗口置前、真实指针轨迹或系统级输入时，仍应使用
真实输入工具并单独取证，不能用本入口代替。

## 2. 公开 API

| 入口 | 签名 | 用途 |
|---|---|---|
| `widget_id_by_dsl_id` | `pub fn widget_id_by_dsl_id(view_id: ViewId, id: &str) -> Option<u64>` | 在指定视图内把 DSL 字符串 `id:` 换算成事件路由使用的数值 id；查不到返回 `None` |
| `trigger_widget_event` | `pub async fn trigger_widget_event(view_id: ViewId, widget_id: u64, event_type: EventType) -> bool` | 按数值 id 构造一个无额外载荷的事件并派发 |
| `trigger_widget_event_by_id` | `pub async fn trigger_widget_event_by_id(view_id: ViewId, id: &str, event_type: EventType) -> bool` | 按 DSL `id:` 寻址并派发，是回归脚本的首选形式 |

`EventType` 已由 `global_api` 重导出，无需另引一份类型。两个注入入口都只查调用方指定的
`view_id`，不会跨视图抢走另一个 Include 实例里的同名 id。

### 2.1 按 DSL id 注入 `@click`

`.ui` 中给目标件声明稳定 id，并正常接线回调：

```qml
Button {
    id: "query_btn"
    text: "查询"
    @click: "on_query"
}
```

应用侧驱动：

```rust
use huiyu_gui::core::common::global_api;

let accepted = global_api::trigger_widget_event_by_id(
    view_id,
    "query_btn",
    global_api::EventType::Click,
)
.await;

if !accepted {
    tracing::warn!("query_btn 的 Click 未命中：请检查 view_id、id 与 @click 接线");
}
```

这条调用不会先查询坐标，也不会检查鼠标是否落在按钮矩形内；它直接把
`Event::new(EventType::Click, widget_id)` 递进回调派发入口。

### 2.2 复用数值 id

同一件需要连续注入多类事件时，可以先换算一次：

```rust
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::EventType;

if let Some(widget_id) = global_api::widget_id_by_dsl_id(view_id, "query_btn") {
    let accepted = global_api::trigger_widget_event(
        view_id,
        widget_id,
        EventType::Click,
    )
    .await;
    tracing::debug!(accepted, "进程内 Click 派发结果");
}
```

数值 id 只可在**同一视图且组件未重建**时复用。视图导航、热重载、局部刷新或整树重建后，
旧 id 可能已经失效；此时应重新按 DSL id 查询，或直接用
`trigger_widget_event_by_id`，不要跨视图、跨生命周期缓存。

## 3. 返回值：已受理，不等于已完成

两个 `trigger_*` 入口的 `bool` 表示“**是否命中并被回调派发链受理**”：

- `false`：视图不存在、DSL id 当前找不到，或该件没有注册这一类事件回调；未命中不会执行
  业务 handler。
- `true`：已经找到 handler 并交给回调调度链；不表示 handler 已执行完毕，也不表示业务请求
  已成功、目标窗口已打开或下一帧已绘制。

平台运行时提供 `TaskOps` 时，回调进入**每视图 FIFO、单在途任务**的调度队列，
`trigger_*().await` 可以在入队后返回。同一视图事件按到达顺序执行，不同视图之间不设串行屏障。
headless core 测试没有 `TaskOps` 时，派发入口会就地 `await` 跑完，不能把这个测试环境中的
时序外推成真实应用的完成保证。

因此，自动化脚本不要用固定 `sleep` 把“受理”伪装成“完成”。后续步骤应等待并核验业务可观察
条件，例如目标 handler 日志、模型字段、接口响应、目标视图注册或渲染结果；接口失败与 UI
未刷新也必须分别取证。

## 4. 注入不做什么

进程内注入只覆盖回调派发段，明确**不做**以下事情：

1. 不做坐标命中、可见性命中、窗口置前或真实鼠标移动；
2. 不沿祖先父链自动补做冒泡；
3. 不先切换组件交互态：`Button` 不经过 pressed 态，`CheckBox` / `Switch` 不自动翻转勾选态；
4. 不自动填写 `event.value`、`old_value`、`item_index`、`item_data` 或 `item_data_any`；
5. 不证明真实鼠标路径、焦点路径、键盘路径或系统输入路径正常。

所以“注入 `@click` 成功”可以证明 handler 及其后续业务链被驱动，不能单独证明按钮在屏幕上
可点、布局坐标正确或组件视觉状态正确。这些维度仍需截图、几何查询或真实输入回归补足。

## 5. 需要事件载荷时

`trigger_widget_event*` 是空载荷便捷入口。回调依赖选中值或项下标时，由调用方显式构造
`Event`，走同一个公开 `WidgetFactory::dispatch_event`：

```rust
use huiyu_gui::core::event::{Event, EventType};
use huiyu_gui::core::ui::WidgetFactory;

let event = Event::new(EventType::Change, widget_id)
    .with_value("doctor07")
    .with_item_index(2);
let accepted = WidgetFactory::dispatch_event(view_id, event).await;
```

载荷必须由测试或业务调用方如实提供，框架不会根据空载荷反推“用户点了哪一项”。这条入口
同样只派发回调，不补做坐标命中、冒泡或组件状态切换，返回值仍是“已受理”口径。

## 6. 与坐标、渲染取证配合

进程内事件注入与几何 / 渲染取证回答的是不同问题，建议组合使用：

- Table 单元格位置用 `global_api::table_cell_rect`、`table_column_widths`、`table_row_y`；
  自定义单元格绘制看 `Table::render_cell_child called`，默认文本格看
  `Table::render_cell_text called`，详见 [Table · 单元格几何查询与渲染日志](table.md#单元格几何查询外部定位--调试取证)。
- 普通静态件的位置与实际文本看 `Label::render called` / `Button::render called` 等渲染日志。
- 多窗 / 多视图同时存在时，用日志行首的 `view=<id> window=<id>` 对齐注入目标，避免把另一
  视图的同名 id 或另一窗口的画面当成证据。

完整验收至少应分开记录：① 注入是否受理；② handler / 接口是否完成；③ 模型与渲染是否达到
预期；④ 若需求包含真实可操作性，再补真实输入与截图证据。

## 7. 常驻回归测试

聚焦门禁：

```powershell
cargo test -p huiyu-gui-core trigger_event_by_dsl_id_injects_without_the_input_queue -- --nocapture
```

该测试覆盖：

- DSL id 与数值 id 两个公开门面均进入同一派发链；
- 已接线的 `Click` / `Change` 能命中对应 handler；
- id 不存在、视图不存在、组件存在但该事件未接线时返回未命中且不调用回调；
- 全程不依赖系统输入队列。

它不声称覆盖真实鼠标命中、冒泡、组件 pressed / 勾选态、自定义事件载荷或平台异步入队后的
完成时序；这些正是上文保留的边界。

---

## 相关

- [WidgetFactory 视图与组件工厂](widget_factory.md)
- [Table 表格](table.md)
- [表达式绑定 bindingExpression](binding_expression.md)
- [后台任务 backgroundTask](background_task.md)
