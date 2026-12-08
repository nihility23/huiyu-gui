# Timer

## Overview

Timer fires a callback at a fixed frequency, on a crontab schedule or once after a delay.

## Code examples

### Fixed frequency

```qml
Timer { running: true interval: 1000 @triggered: "on_tick" }
```

```rust
#[callback]
async fn on_tick(&mut self) { /* runs every interval */ }
```

### Crontab expression

```qml
Timer { running: true cron: "*/5 * * * * *" @triggered: "on_cron" }
```

| Expression | Meaning |
|------------|---------|
| `*/5 * * * * *` | Every 5 seconds (six fields: sec min hour day month weekday) |
| `0 * * * * *` | Every hour on the hour |
| `0 30 9 * * 1-5` | 09:30 on weekdays |
| `0 0 1 1 * *` | Midnight on 1 January each year |
| `@hourly` / `@daily` | Macros for hourly / daily midnight |

### One-shot timer

```qml
Timer { running: true interval: 3000 once: true @triggered: "on_timeout" }
```

### Start / stop at runtime

```rust
global_api::set_widget_attr(timer_id, "running", "false");
```

## Timer Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `running` | Whether running | boolean | true / false | false |
| `interval` | Fixed-frequency period in ms (min 1) | number | — | 1000 |
| `cron` | Crontab expression; **declaring it switches to cron mode and ignores `interval`** | string | 5 / 6 / 7 fields, macros like `@daily` | unset (= interval mode) |
| `once` | Fire once then stop | boolean | true / false | false |

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `id` | DSL identifier for imperative lookup | string | — |
| `name` | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | Minimum size | number (px) | 0 |
| `max-width / max-height` | Maximum size | number (px) | — |
| `margin` | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | Visibility (instance retained) | boolean | true |
| `hidden` | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | Background colour / gradient (quote gradient values) | string | theme |
| `color` | Foreground / text colour | string | theme |
| `font-size` | Font size | number (px) | theme |
| `font-family` | Font family | string | theme |
| `font-weight` | Font weight | string | normal |
| `line-height` | Line height | number | — |
| `border` | Border shorthand: width + style + colour | string | — |
| `border-width` | Border width | number (px) | — |
| `border-color` | Border colour (quote gradient values) | string | — |
| `border-radius` | Corner radius | number (px) | 0 |
| `box-shadow` | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | Whether draggable | boolean | false |
| `drop-target` | Whether acts as a drop target | boolean | false |
| `elide` | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | Whether in Tab focus chain | boolean | per component |
| `tab-index` | Focus order overriding tree order | number | — |
| `accessible-name` | Accessibility name | string | — |
| `accessible-role` | Accessibility role | string | — |
| `accessible-hidden` | Hide from accessibility tree | boolean | false |
| `action` | Declarative action reference key (action id) | string | — |
| `stop-propagation` | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | Per-side padding, overrides padding shorthand | number (px) | 0 |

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
- [Background tasks](background_task.md)
