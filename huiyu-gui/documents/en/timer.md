# Timer

## Overview

Timer is a **non-visual component** that fires a `@triggered` signal **when a point in time arrives**:
it paints nothing and only hands you a signal at the due time; the actual state update is done by
the View callback. It supports two mutually exclusive trigger modes:

- **Fixed frequency (interval)**: fires repeatedly every N milliseconds, e.g. once per second.
- **Crontab expression (cron)**: fires at calendar instants matched by a cron expression, e.g. at
  second 0 of every minute, or 09:30 every Tuesday.

Due-time evaluation reuses the framework's existing **frame-driven** loop (about 33ms per tick),
isomorphic to `FrameAnimation`: no platform timer is requested and no extra thread or async task is
spawned, so **desktop / Web (wasm) / Android / iOS behave identically** (the cost is trigger precision
limited by the frame interval, about ±1 frame). Expression parsing and time-zone conversion are
handled by the cross-platform pure-Rust [`cron`](https://docs.rs/cron) and
[`chrono`](https://docs.rs/chrono) crates, with zero C/FFI dependencies, so they compile directly to
`wasm32-unknown-unknown`.

## Code examples

### Fixed frequency

After `running: true` starts it, the callback fires once every `interval` milliseconds;
`@triggered`'s event value is the widget's cumulative fire count and can be bound straight to a
`Label`.

```qml
Timer {
    id: tick1s
    interval: 1000
    running: true
    @triggered: "on_timer_tick"
}
```

```rust
/// event.value is the cumulative fire count (numeric).
#[callback]
async fn on_timer_tick(&mut self, event: &Event) {
    self.timer_count = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
}
```

After the callback returns, the framework replays `{{}}` bindings automatically — no manual
`request_redraw` is needed; only when the callback changes a `data:` row collection do you need
`global_api::request_data_sync(view_id)` (see [WidgetFactory data sync](widget_factory.md)).

### Crontab expression

Declaring `cron` switches to cron mode and `interval` is ignored.

```qml
Timer {
    id: cron5s
    cron: "*/5 * * * * *"
    timezone-offset: 480
    running: true
    @triggered: "on_cron_fire"
}
```

Common expressions:

| Expression | Meaning |
|------------|---------|
| `*/5 * * * * *` | Every 5 seconds (six fields: sec min hour day month weekday) |
| `0 * * * * *` | Every hour on the hour |
| `0 30 9 * * 1-5` | 09:30 on weekdays |
| `0 0 1 1 * *` | Midnight on 1 January each year |
| `@hourly` / `@daily` | Macros for hourly / daily midnight |

### One-shot timer

With `repeat: false` it fires once, then automatically sets `running = false` and stops occupying
the frame tick.

```qml
Timer {
    id: once
    interval: 3000
    repeat: false
    running: true
    @triggered: "on_boot_done"
}
```

### Start / stop at runtime

Look up the widget instance by `id` for imperative control (a hit marks the widget dirty for redraw
automatically).

```rust
global_api::with_widget_by_id::<Timer>("tick1s", |t| t.start());
global_api::with_widget_by_id::<Timer>("tick1s", |t| t.stop());
```

Binding forms such as `running: {{flag}}` work too — when no literal boolean is available at build
time, the binding replay sets it at runtime.

## Timer Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `running` | Whether running | boolean | true / false | false |
| `interval` | Fixed-frequency period in ms (min 1) | number | — | 1000 |
| `cron` | Crontab expression; **declaring it switches to cron mode and ignores `interval`** | string | 5 / 6 / 7 fields, macros like `@daily` | unset (= interval mode) |
| `repeat` | Whether to repeat; `false` fires once then stops automatically | boolean | true / false | true |
| `timezone-offset` | Time-zone offset used to interpret the expression in cron mode (**minutes**, east positive / west negative; `0` = UTC; unset = device local time zone) | number | -720 ~ 840 | unset (local time zone) |

<!-- UNIVERSAL_ATTRS_BEGIN -->

### Universal attributes (all components)

> Quick reference (Chinese + English). Full semantics: [Chinese reference](../zh/universal_attributes.md) / [English reference](universal_attributes.md). Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| Attribute | 说明 | English | Type | Default |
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

| Event | Description | Callback argument |
|-------|-------------|-------------------|
| `@triggered` | Fires once when due (`@trigger` is an alias) | `event.value` = cumulative fire count |

## Timer API

| Method | Description | Returns |
|--------|-------------|---------|
| `start()` | Start; anchors at the next period / hit point, does not fire immediately | — |
| `stop()` | Stop; keeps the fire count so a later `start()` continues counting | — |
| `reset()` | Zero the fire count and drop the current anchor | — |
| `tick(now_ms)` | Called by the frame driver every frame; increments the count when due and reports whether to fire the callback | `bool` |
| `is_running()` | Whether currently running | `bool` |
| `is_cron_mode()` | Whether in cron mode | `bool` |
| `fire_count()` | Cumulative fire count | `u64` |
| `set_interval(ms)` | Set the fixed-frequency period | — |
| `set_cron(expr)` | Set the crontab expression (empty string returns to interval mode) | — |
| `set_timezone_offset(minutes)` | Set the time-zone offset; `None` means device local time zone | — |
| `cron_error()` | Parse error of the cron expression, `None` = no error or cron unused | `Option<&str>` |
| `next_due()` | Unix milliseconds of the next fire (0 when unanchored, for debugging) | `u64` |

::: warning Notes
- **The two modes are mutually exclusive**: as soon as `cron` is declared (including with
  `running: false`), `interval` no longer participates in firing.
- **Tolerant but never guessing**: a standard 5-field crontab (`min hour day month weekday`)
  automatically gets a seconds field prepended, and Quartz/Spring style `?` is replaced by `*`. If
  it still fails to parse, `cron_error` is recorded and the timer **never fires** — it does not
  silently fall back to interval mode, so a typo cannot quietly run at another frequency. A
  `tracing::warn!` is printed at build time.
- **Precision and granularity**: trigger precision is about ±1 frame (33ms); cron mode has a
  1-second minimum granularity, never firing twice within one second.
- **No catch-up backlog**: when a suspended window or Web background throttling skips several
  periods, interval mode re-anchors to `now + interval` and only emits the single due signal; cron
  mode likewise skips missed hits and fires only on the next future hit.
- **`timezone-offset` only affects cron**: it decides which 09:30 the expression means; when omitted
  the device local time zone applies (on Web, the browser time zone) — pass it explicitly for
  reproducible cross-platform behaviour.
- **Resident tick**: a `running: true` Timer joins the animation set, so while it runs the Web side
  will not shut down the 30fps frame driver (same as `FrameAnimation`). A one-shot timer stops on
  firing and has no such side effect.
- The widget is invisible; `width/height/x/y` only satisfy the `Widget` trait and do not affect
  display. On firing it **never marks itself dirty**; every visual change comes from the callback
  updating real visible widgets.
:::

## Runtime state (surviving whole-tree rebuilds)

A whole-tree rebuild (window resize, page switch, data-driven full rebuild) creates fresh `Timer`
instances. Without carrying state over, `anchored` / `next_due_ms` reset to zero and `fire_count` is
cleared, so the next tick re-anchors at `now + interval` — the refresh cadence gets disturbed by the
rebuild, felt as the UI cadence "jumping" during a full update. `Timer` therefore implements runtime
state snapshot / restore (`runtime_state_snapshot` / `restore_runtime_state`):

| Item | Carry-over rule |
|------|-----------------|
| Early exit | Returns `None` when unanchored and `fire_count == 0`: equivalent to a fresh instance, the next tick anchors naturally |
| `fire_count` | Always carried, so the cumulative count continues across rebuilds (`event.value` never jumps back) |
| `running` / `repeat` | Claimed only when the attribute is **not** declared via `{{}}` binding; when bound it belongs to the model and the replayed binding value wins |
| Anchor `next_due_ms` / `anchored` | Carried only when `interval` / `cron` / `running` are all **unbound** (`keep_anchor = true`); if any of the three is bound, the old anchor was computed from the old configuration and is stale — it is dropped and the new configuration re-anchors after binding replay |

Geometry (`x/y/width/height`) is not carried (the new instance already follows the latest layout);
the `@triggered` handler name is baked in at build time and cannot be changed at runtime. Gate
tests: `runtime_state_keeps_anchor_across_rebuild`, `runtime_state_skips_bound_interval_props`
(unit tests in `timer.rs`).

## Multiple timers on one tick and the pump yield quota (`advice §6.1`)

Putting **several** `Timer` widgets in one view (say `interval: 10` for video presentation plus
`interval: 1000` for data refresh) is a **legitimate shape that no longer starves itself**. Two
separate dimensions matter:

| Dimension | Verdict |
|-----------|---------|
| Firing | Each `Timer` reaches its own due time and submits its own callback event; nothing is merged and no counter is swallowed (`event.value` counts per timer) |
| Execution slots | Whether those callbacks actually run depends on **how many rounds the pump tail yields**, not on how expensive a callback is — a 1-2 ms `on_tick` can still be pushed to the next tick |

After processing one UI message, the pump (`yield_to_callback_tasks` in `app.rs`) puts itself at the
back of the queue to give callback tasks a window to advance. The original implementation yielded
**exactly once per tick**, while several timer callbacks fired on the same tick sit in a row in the
view queue: the pump returns after each single round, so ticks alternate "1 round this tick / 0
rounds next tick" — and the round that gets skipped is precisely the per-frame presentation one. The
visible result is "the picture hitches once per second". The pump now **yields a bounded number of
rounds**:

- default quota `PUMP_YIELD_ROUNDS = 8`, gated by `should_yield(done, backlog, limit)` =
  "backlog remains **and** the quota is not hit". It returns as soon as the queue drains, so the
  **steady state stays free**; the bound is what stops a callback doing `loop { spawn_ui(..) }` from
  nailing the pump to that tick.
- `yield_now` never sleeps: if the runtime has nothing else to run it comes straight back, so extra
  rounds **add no frame-tick latency** — the cost is a constant number of lock acquisitions plus
  `is_empty`.
- The environment variable `HYGUI_CB_YIELD_ROUNDS` overrides the quota (read once per process);
  **`=0` restores the old "never yield" behaviour** for A/B forensics. Invalid values fall back to
  the default. On Web the pump and the callbacks already share one macrotask queue and never hit
  this, so the whole yield path is native-only.
- This relaxation does **not** change the existing "at most one in-flight callback task per view"
  contract (D4): more **rounds** are yielded, not more concurrency.

::: warning What still needs saving is synchronous work inside callbacks, not the timer count
Opening the quota fixes slot starvation, not cost. A callback that does heavy synchronous work
(rebuilding the whole tree, large file IO) still holds up the pump — see
[Background tasks](background_task.md). For low-frequency data refresh, calling a plain `async fn`
at its due time from the existing presentation callback is still the cheaper shape.
:::

## See also

- [Frame animation](frame_animation.md)
- [Property animation](property_animation.md)
- [Loading](loading.md)
- [WidgetFactory](widget_factory.md)
