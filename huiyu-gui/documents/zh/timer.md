# Timer 定时器

## 概述

定时器（Timer）是一种**按时间到点**派发 `@triggered` 信号的**非可视组件**：它不绘制任何内容，只负责"到点给你一个信号"，真正的状态更新由 View 回调完成。它支持两种互斥的触发模式：

- **固定频率（interval）**：按毫秒周期重复触发，例如每 1 秒一次。
- **crontab 表达式（cron）**：按 cron 表达式命中的日历时刻触发，例如每分钟第 0 秒、每周二 9:30。

时间到点的判定复用框架既有的**帧驱动**（约 33ms 一次），与 `FrameAnimation` 同构：不申请平台定时器、不额外起线程或异步任务，因此**桌面 / Web(wasm) / Android / iOS 四端行为完全一致**（代价是触发精度受帧间隔限制，约 ±1 帧）。表达式解析与时区换算分别由跨平台的纯 Rust [`cron`](https://docs.rs/cron) 与 [`chrono`](https://docs.rs/chrono) 承担，零 C/FFI 依赖，可直接编译到 `wasm32-unknown-unknown`。

## 代码演示

### 固定频率

`running: true` 启动后，每 `interval` 毫秒触发一次回调；`@triggered` 的事件值即组件的累计触发次数，可直接绑给 `Label` 显示。

```qml
Timer {
    id: tick1s
    interval: 1000
    running: true
    @triggered: "on_timer_tick"
}
```

```rust
/// event.value 为累计触发次数（数值型）。
#[callback]
async fn on_timer_tick(&mut self, event: &Event) {
    self.timer_count = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
}
```

回调返回后框架会自动重放 `{{}}` 绑定，无需手动 `request_redraw`；只有当回调改动了 `data:` 行模型集合时，才需要 `global_api::request_data_sync(view_id)`（见 [WidgetFactory 数据同步](widget_factory.md)）。

### crontab 表达式

声明了 `cron` 即以 cron 模式为准，`interval` 被忽略。

```qml
Timer {
    id: cron5s
    cron: "*/5 * * * * *"
    timezone-offset: 480
    running: true
    @triggered: "on_cron_fire"
}
```

常用表达式：

| 表达式 | 含义 |
|--------|------|
| `*/5 * * * * *` | 每 5 秒（六个字段：秒 分 时 日 月 周） |
| `0 * * * * *` | 每小时整点 |
| `0 30 9 * * 1-5` | 工作日 9:30 |
| `0 0 1 1 * *` | 每年 1 月 1 日 0 点 |
| `@hourly` / `@daily` | 宏写法，等价于整点 / 每日零点 |

### 单次定时

`repeat: false` 时只触发一次，触发后自动置 `running = false`，不再占用帧节拍。

```qml
Timer {
    id: once
    interval: 3000
    repeat: false
    running: true
    @triggered: "on_boot_done"
}
```

### 运行期启停

可通过 `id` 拿到组件实例做命令式控制（命中后框架自动标脏重绘）。

```rust
global_api::with_widget_by_id::<Timer>("tick1s", |t| t.start());
global_api::with_widget_by_id::<Timer>("tick1s", |t| t.stop());
```

`running: {{flag}}` 这类绑定形态同样可用——构建期拿不到字面量布尔时，由绑定回放在运行期置位。

## Timer Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| running | 是否运行 | boolean | true / false | false |
| interval | 固定频率周期（毫秒，最小 1） | number | — | 1000 |
| cron | crontab 表达式；**声明即切换到 cron 模式并忽略 interval** | string | 5 / 6 / 7 字段、`@daily` 等宏 | —（未声明 = interval 模式） |
| repeat | 是否重复触发；false 时触发一次后自动停止 | boolean | true / false | true |
| timezone-offset | cron 模式解释表达式所用的时区偏移（**分钟**，东正西负；`0` = UTC；不声明 = 设备本地时区） | number | -720 ~ 840 | —（本地时区） |

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

## Timer Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @triggered | 到点触发一次（`@trigger` 为别名） | `event.value` = 累计触发次数 |

## Timer API

| 方法 | 说明 | 返回 |
|------|------|------|
| `start()` | 启动；从下一个周期/命中点开始，不立即补发一次 | — |
| `stop()` | 停止；保留累计次数，重新 `start()` 后继续累加 | — |
| `reset()` | 累计次数清零并丢弃当前锚点 | — |
| `tick(now_ms)` | 由帧驱动每帧调用；到点则递增计数并返回是否需要触发回调 | `bool` |
| `is_running()` | 是否正在运行 | `bool` |
| `is_cron_mode()` | 是否处于 cron 模式 | `bool` |
| `fire_count()` | 累计触发次数 | `u64` |
| `set_interval(ms)` | 设置固定频率周期 | — |
| `set_cron(expr)` | 设置 crontab 表达式（传空串回到 interval 模式） | — |
| `set_timezone_offset(minutes)` | 设置时区偏移；`None` 表示设备本地时区 | — |
| `cron_error()` | cron 表达式的解析错误，`None` = 无错误或未使用 cron | `Option<&str>` |
| `next_due()` | 下一次触发的 unix 毫秒（未锚定时为 0，调试用） | `u64` |

::: warning 注意
- **两种模式互斥**：只要声明了 `cron`（含 `running: false` 的写法），`interval` 就不参与触发。
- **表达式宽容但不猜测**：标准 5 字段 crontab（`分 时 日 月 周`）会自动补秒字段，Quartz/Spring 风格的 `?` 会被替换为 `*`；若仍解析失败，则记录 `cron_error` 且该定时器**永不触发**——不会静默退回 interval 模式，以免"配置写错却按另一种频率跑起来"更难排查。构建期会打印 `tracing::warn!`。
- **精度与粒度**：触发精度约 ±1 帧（33ms）；cron 模式最小粒度为 1 秒，同一秒内不会重复触发。
- **落后不补发**：窗口挂起、Web 后台节流等导致跨过若干周期时，`interval` 模式会重锚到 `now + interval`，只补发当次到点的那一个信号；cron 模式错过的命中点同样跳过，只对下一个未来命中点触发。
- **`timezone-offset` 只影响 cron**：它决定"表达式里的 9:30 是哪个 9:30"；不声明时按设备本地时区解释，Web 端由浏览器时区决定，跨端复现请显式给出偏移。
- **常驻节拍**：`running: true` 的 Timer 会被登记进动画集合，只要它还在运行，Web 侧就不会关闭 30fps 的帧驱动（与 `FrameAnimation` 一致）。单次定时器触发即停，不会有这个副作用。
- 该组件不可见，`width/height/x/y` 仅为满足 `Widget` trait，不影响显示；触发时它**绝不把自己标脏**，视觉变化全部来自回调去修改可见控件。
:::

## 运行期态（整树重建接续）

整树重建（窗口 resize、切页、数据变更触发的全量重建）会造出全新的 `Timer` 实例。若不接续，
`anchored` / `next_due_ms` 归零、`fire_count` 清零，下个 tick 会以 `now + interval` 重新建锚——
刷新节拍被重建打乱，观感就是全量更新时 UI 节拍「跳一下」。因此 `Timer` 实现运行期态快照/恢复
（`runtime_state_snapshot` / `restore_runtime_state`）：

| 项 | 搬运口径 |
|----|----------|
| 早退 | 未锚定且 `fire_count == 0` 时返回 `None`：与全新实例等价，下个 tick 自然重新建锚 |
| `fire_count` | 总是搬运，累计次数跨重建连续（`event.value` 不回跳） |
| `running` / `repeat` | 仅对应属性**未用 `{{}}` 绑定**时才认领；被绑定时归模型所有，以绑定重放后的新值为准 |
| 锚点 `next_due_ms` / `anchored` | `interval` / `cron` / `running` 均**未绑定**时搬运（`keep_anchor = true`）；三者任一被绑定，旧锚点按旧配置算出、已失效，丢弃后由绑定重放后的新配置重新建锚 |

不搬几何（`x/y/width/height`，新实例已按最新布局重建）；`@triggered` 处理函数名在建树时烤入，
不支持运行期改写。门禁测试：`runtime_state_keeps_anchor_across_rebuild`、
`runtime_state_skips_bound_interval_props`（`timer.rs` 单测）。

## 同拍多个 Timer 与泵尾让出配额（`advice §6.1`）

一个视图里放**多条** `Timer`（例如 `interval: 10` 的视频上屏 + `interval: 1000` 的数据刷新）是
**合法且不再互相挤掉**的形态。理解口径要分清两件事：

| 维度 | 结论 |
|---|---|
| 触发 | 每条 `Timer` 各自到点、各自投一条回调事件，互不合并、互不吞计数（`event.value` 各数各的） |
| 执行名额 | 回调事件跑不跑，取决于**泵尾让出几轮**，与回调本身贵不贵无关——单条 `on_tick` 只 1-2ms 也照样会排到下一拍 |

泵（`app.rs` 的 `yield_to_callback_tasks`）在处理完一条 UI 消息后会把自己排到队尾，给回调任务
一个推进窗口。早期实现**每拍只让一次**，而同拍齐发的多条定时器回调在视图队列里排成一串：跑完
一条就回到泵，于是「这一拍跑 1 轮、下一拍空 1 轮」交替出现——被空掉的恰好是每帧都要上屏的那轮，
观感即「画面每秒抖一下」。现在改成**有界地连让多轮**：

- 缺省配额 `PUMP_YIELD_ROUNDS = 8`，判据 `should_yield(done, backlog, limit)` = 「仍有积压 **且**
  未撞配额」。排空即回，所以**常态零额外成本**；上限有界，防回调里 `loop { spawn_ui(..) }` 自灌
  积压把泵钉死在这一拍。
- `yield_now` 不睡：Runtime 手上没有别的可跑就立刻回来，多让几轮**不给帧节拍加延迟**，代价只是
  常数级的取锁 + `is_empty`。
- 环境变量 `HYGUI_CB_YIELD_ROUNDS` 可覆盖档值（进程内只读一次），**`=0` 退回旧的「一次不让出」**
  形态用于对照取证；非法值回落缺省。Web 端泵与回调本就在同一条宏任务队列上、无此问题，故整段
  让出逻辑只在原生侧生效。
- 这条放开**不改变**「每视图同时最多一个在途回调任务」的既有契约（D4）：多让的是**轮数**，不是
  并发度。

::: warning 仍然要省的不是 Timer 条数，而是回调里的同步重活
放开配额只解决「名额」，不解决「耗时」。回调体若同步做重活（整树重建、大文件 IO）依然会拖住泵——
那属 [BackgroundTask 后台任务](background_task.md) 的范畴。低频数据刷新优先在既有上屏回调里按到点
直接调用（普通 `async fn`），能不建 `Timer` 就不建，这是更省的形态。
:::

## 相关组件

- [FrameAnimation 帧动画](frame_animation.md)
- [PropertyAnimation 属性动画](property_animation.md)
- [Loading 加载](loading.md)
- [WidgetFactory 组件工厂](widget_factory.md)
