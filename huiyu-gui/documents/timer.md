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

## 相关组件

- [FrameAnimation 帧动画](frame_animation.md)
- [PropertyAnimation 属性动画](property_animation.md)
- [Loading 加载](loading.md)
- [WidgetFactory 组件工厂](widget_factory.md)
