# ScrollView

## Overview

The ScrollView hosts content that exceeds the visible area. When content height exceeds the viewport, an **attached scrollbar** appears automatically at the window's far right edge; inner widgets scroll together with `scroll_offset`, and nested ScrollViews are supported.

## Code examples

### Basic usage

Place the ScrollView directly under `Window` with `match_parent`, and put everything that needs scrolling inside.

```qml
Window {
    title: "Huiyu GUI Demo"
    width: 1000px
    height: 800px

    ScrollView {
        width: match_parent
        height: match_parent
        space: 8px                       # vertical gap between inner children
        background-color: #1e1e23

        Label { text: "Section 1" }
        # ... lots of content
        Button { text: "Load More" @click: "on_load_more" }
    }
}
```

### Content organization

- ScrollView wraps its children into an internal `VLayout` vertical stack, with `space` as their vertical gap.
- Overlay widgets ([Dialog](dialog.md) / [Popup](popup.md)) belong under `Window`, not inside the ScrollView, so they don't shift with scrolling.

```qml
ScrollView {
    width: match_parent
    height: match_parent
    space: 12px
    HLayout { /* one row of widgets */ }
    Table { /* ... */ }
    List  { /* ... */ }
}
```

## ScrollView Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| width / height | Viewport size | — | px / match_parent | — |
| space | Vertical gap between inner children | number (px) | — | 0 |
| scroll-speed | Pixel factor that a single wheel delta converts into | number | — | 1 |
| scroll-easing | Easing curve toggle: wheel notches tween; track clicks / programmatic jumps ease out smoothly | string | `on` / `off` | `on` |
| scroll-inertia | Inertia (fling) toggle: after continuous scrolling / dragging, coast with exponential decay | string | `on` / `off` | `on` |
| background-color | Content area background colour | string | colour value | — |
| border-width | Border width | number (px) | — | — |
| border-color | Border colour | string | colour value | — |
| border-radius | Corner radius | number (px) | — | — |

::: tip Turning off easing/inertia
`scroll-easing: "off"` and `scroll-inertia: "off"` can be turned off separately or together; with both `off`, the old "immediate jump" behaviour returns (wheel / track click / programmatic scroll land in one step, no tweening) — good for latency-sensitive scenarios.
:::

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

## Easing curve and inertia

ScrollView adds **easing** and **inertia coasting** to scrolling by default, both frame-driven (`LoadingTick`) with no business code involved:

| Trigger | Behaviour | Switch |
|----------|------|----------|
| Wheel (per notch) | Each delta enters the target buffer first, then tweens along the ease curve | `scroll-easing` |
| Release after continuous scrolling / touch drag | Samples the final velocity and coasts with exponential decay | `scroll-inertia` |
| Blank-track click / programmatic jump | Smooth ease-out cubic transition to the target offset (duration adapts to distance, clamped 140~460ms) | `scroll-easing` |
| Dragging the scrollbar thumb | 1:1 with the hand; entering drag cancels any ongoing tween/inertia | always immediate |

Key curve constants (source `scrollview.rs`): `SCROLL_FOLLOW_TAU` (exponential smoothing time constant for offset chasing target), `SCROLL_FLING_TAU` (inertia velocity decay time constant), `SCROLL_JUMP_MS_PER_PX` (jump duration per pixel). Programmatic calls can use `animate_scroll_to(offset)` / `animate_scroll_to_x(offset)` for eased jumps; `set_scroll_offset` stays immediate and keeps physical-pixel grid snapping.

```qml
ScrollView {
    width: match_parent
    height: 320px
    scroll-easing: "on"     # on by default, can be omitted
    scroll-inertia: "on"
    # ... content
}
```

### Programmatic scrolling

Give the ScrollView an `id`, then in a View callback hit it via `global_api::with_scrollview_by_id` and call
`animate_scroll_to` / `animate_scroll_to_x`: with easing on it glides into place; with it off, immediate positioning.
Offsets outside range are auto-clamped to `[0, max scroll]` (so a sufficiently large value means "scroll to bottom"). On hit the framework
auto-marks the host dirty and repaints; child ScrollViews nested in other ScrollViews are animation-driven per frame by their host.

```rust,ignore
// .ui: ScrollView { id: "demo_sv" ... } + Button { @click: "on_scroll_bottom" }
#[callback]
async fn on_scroll_bottom(&mut self) {
    global_api::with_scrollview_by_id("demo_sv", |sv| sv.animate_scroll_to(1e9));
}
```

> For immediate positioning (no easing) still use `set_scroll_offset` / `set_scroll_offset_x` directly — they skip animation and keep physical-pixel grid snapping.

## Interaction notes

| Action | Behaviour |
|------|------|
| Wheel / dragging the scrollbar | Scrolls content vertically; dispatches `@scroll` when the offset changes |
| Content exceeds viewport | The right-side attached scrollbar appears automatically |
| Interactive inner widgets (Button/Select etc.) | Hit-testing subtracts the scroll offset; coordinates convert automatically |

## ScrollView Events

ScrollView emits its own `@scroll` and **forwards events of inner content widgets** (per source `WidgetRegistry` / `ScrollView::set_scroll_offset`):

| Event | When | Callback |
|--------|----------|----------|
| @scroll | Scroll offset **actually changes** (wheel, thumb drag, track click, programmatic scroll all go through `set_scroll_offset(_x)`; nested inner ScrollView scrolling also bubbles up) | `event.value` = new scroll offset (vertical: scroll_offset, horizontal: scroll_offset_x; same event type regardless of axis) |
| @click | A widget with a handler inside the content is clicked | `event.value` = the clicked child widget's handler name |
| @input | Keyboard input forwarded to an input widget inside the content, and content changed | no value (the inner input widget's own `@input` carries its real-time text, dispatched under the inner widget's id) |

```qml
ScrollView {
    id: "content_slot"
    width: match_parent
    height: match_parent
    @scroll: "on_content_scroll"   # event.value in the callback is the latest scroll offset
    # ... content
}
```

::: tip
Inner widgets (Button/Input/Select…) normally just declare `@click` / `@change` on their own nodes and events dispatch normally; the ScrollView's events above serve the few cases of handling content clicks/scrolling at the container level (e.g. hiding floating elements while scrolling, scroll shadows based on offset).
:::

::: tip Calendar / DatePicker `@change` inside content
`Calendar` / `DatePicker` in content templates share top-level semantics: the selected date dispatches as `year-month-day` (range mode: `start ~ end`),
and with `clearable` on, clicking `×` dispatches one `@change` with an **empty-string value** — both bubble under **that child's own component id**
(`has handler` need not be written on the container). Early on this path swallowed clicks without dispatching anything, so the page calendar's `@change`
was broken; if clear didn't emit an explicit empty value, "the screen cleared but business code never noticed".
See [Calendar](calendar.md), [DatePicker](date_picker.md).
:::

::: warning Notes
- Scrolling defaults to "strip blit reuse": existing rendered pixels are translated row by row on the persistent canvas, and only the newly exposed narrow strip is repainted. Early on this fast path left old-frame pixels uncovered by repainted strips at fractional DPI, accumulating into vertical ghost trails (most visible with Android touch dragging); it is now fixed and permanently enabled (the `HYGUI_SCROLL_BLIT` environment variable has been removed) — the renderer reports physical-pixel scroll geometry via `scroll_blit_geometry`, and the repaint strip is expanded by 1 physical row toward the moved region as overlap insurance.
- State of Select / RadioGroup etc. inside a ScrollView (selected item) survives view rebuilds; their overlays (dropdown panels) render as Overlays and **do not scroll with content**.
- Precisely because overlays anchor to screen coordinates, **any content scroll (offset change ≥1px) collapses open overlays** and unregisters their Overlays: `Select` / `DatePicker` /
  `ColorPicker` / `Cascader` / `TreeSelect` / `Pagination`'s page-size dropdown / `Dropdown` all behave this way. Such host-side collapses **do not dispatch**
  `@change` / `@visible-change` (not a user choice; business code shouldn't receive an event). The early list missed `Dropdown`, leaving the menu panel hanging in place while clicks on rows long scrolled out of viewport still dispatched `@command` (fixed).
:::

::: tip Text-selection dragging for inner text widgets
`TextArea` / `Input` / `RichEditor` children declaring `draggable: true` + `drop-target: true` also get, inside this container, the press-time yield check
("press inside an existing non-empty selection → hand over to the drag bus, don't start native selection extension"; `handle_content_click` fetches the
`draggable_ids` set from the registry and checks each), identical to top-level behaviour. See [Drag & drop](drag_drop.md).
:::

## Implementation of easing/inertia

> Source: `huiyu-gui-core/src/component/widget/scrollview.rs` (animation state machine `ScrollAnim`, constants,
> `advance_scroll_anim` / `step_scroll_anim`, recursive `tick_animations` driver, `has_animation`,
> `anim_children` registration in `ensure_content_widgets`); `WidgetRegistry::tick_loading_widgets` in `widget_trait.rs`
> (top-level frame-drive hook) and the DSL factory ScrollView branch (`scroll-easing` / `scroll-inertia` parsing); `global_api::with_scrollview_by_id` (programmatic jump entry).

### 1. Data structure: one `ScrollAnim` per axis, stored in a `Cell`

The vertical and horizontal axes each hold a `ScrollAnim` (`y_anim` / `x_anim`), independent. It's an all-`Copy` numeric struct
placed in `Cell<ScrollAnim>` to serve both access paths: `has_animation` (`&self` liveness probe) and
`advance_scroll_anim` (`&mut self` per-frame advance, since it writes the plain field `scroll_offset`).

```rust
struct ScrollAnim {
    mode: u8,      // state machine: IDLE / FOLLOW / TWEEN
    target: f32,   // Follow chase target; Tween endpoint
    vel: f32,      // Follow inertia velocity (px/ms, signed)
    from: f32,     // Tween start
    start_ms: u64, // Tween start timestamp
    dur_ms: f32,   // Tween duration
    last_ms: u64,  // last input/advance moment (for dt, velocity sampling)
}
```

### 2. Three-state machine and two curves

| Mode | Trigger | Algorithm |
|------|------|------|
| `IDLE` | At rest | no advance |
| `FOLLOW` | Wheel notches / continuous drag | `target` advances with input velocity and inertia decay; `offset` exponentially chases `target` |
| `TWEEN` | Track click / programmatic `animate_scroll_to` | Timed **ease-out cubic**: `e = 1-(1-t)^3`, `t` normalized progress |

**FOLLOW's two key steps** (`feed_scroll_input` + `step_scroll_anim`):
- Input sampling: `v_inst = (new_target - base) / dt`, then EMA smoothing `vel = vel*0.45 + v_inst*0.55`, clamped to `±SCROLL_FLING_MAX_VEL` (prevents explosive velocity from tiny dt / anomalous deltas). A lone single-notch wheel entering from Idle estimates dt from the typical frame interval, avoiding a misread high-speed trigger spawning unintended inertia.
- Per-frame advance: with inertia on and `|vel| > SCROLL_FLING_MIN_VEL`, first coast `target += vel*dt`, then decelerate `vel *= (-dt/SCROLL_FLING_TAU).exp()` (velocity zeroes at boundaries, no bounce); then `offset` smooths toward `target` with `k = 1-(-dt/SCROLL_FOLLOW_TAU).exp()`. When the gap `< SCROLL_SETTLE_EPS`, snap-converge to Idle.

**TWEEN adaptive duration** (`begin_scroll_jump`): `dur = distance * SCROLL_JUMP_MS_PER_PX`, clamped to
`[SCROLL_JUMP_MIN_DUR, SCROLL_JUMP_MAX_DUR]` — short near, long far, with a cap.

### 3. Frame-drive integration

`scroll_offset` is a plain `pub f32` field (not a `Cell`), so advancing must happen in `&mut` context, driven by the app frame loop
`LoadingTick` calling `advance_scroll_anim()` (timestamps via `time_compat::scroll_now_ms()`, unified cross-platform):

- **Top-level ScrollViews**: `WidgetRegistry::tick_loading_widgets` walks top-level `widgets` for ScrollViews,
  first `advance_scroll_anim()` for itself, then `tick_animations()` for animated inner children; any advance marks dirty and repaints, and keeps Html/Video overlays translating along.
- **Nested ScrollViews** (inside another ScrollView's content subtree, not in the top-level registry): their only driver is the host's
  recursive `tick_animations` branch — nested ScrollViews in `anim_children` get `advance_scroll_anim()` recursively. **Note**: nested ScrollViews are **permanently registered** in the host's `anim_children` (not filtered by `has_animation` at collection time); otherwise an idle inner one is unregistered, and once activated by wheel/program at runtime nothing advances it — the animation freezes on frame one. Whether `LoadingTick` stays on is decided by recursive liveness via `has_animation`, letting idle hosts still shut off timers on Web.

### 4. Coexistence with existing paths (zero regression)

- Each animation step still lands via `set_scroll_offset(_x)`, keeping **physical-pixel grid snapping** (fractional DPI anti-striping) and `@scroll` bubbling.
- Thumb dragging (`handle_thumb_drag`) calls `cancel_scroll_anim()` to Idle first, so 1:1 dragging and animation never fight.
- With `scroll-easing` and `scroll-inertia` **both off**, `handle_scroll` / `handle_wheel_x` take the old immediate `set_scroll_offset` path, bypassing animation entirely.

### 5. Key constants (`scrollview.rs`; tuning the feel = changing these)

| Constant | Meaning | Default |
|------|------|--------|
| `SCROLL_FOLLOW_TAU` | Exponential smoothing time constant (ms) for offset chasing target; larger = smoother | 55.0 |
| `SCROLL_FLING_TAU` | Inertia velocity decay time constant (ms); larger = longer coast | 380.0 (Android 240.0) |
| `SCROLL_FLING_MIN_VEL` | Min velocity to trigger/sustain inertia (px/ms) | 0.03 |
| `SCROLL_FLING_MAX_VEL` | Input velocity clamp (px/ms), anti-explosion | 4.0 (Android 2.0) |
| `SCROLL_SETTLE_EPS` | Convergence threshold between offset and target (logical px) | 0.5 |
| `SCROLL_JUMP_MS_PER_PX` | Jump duration per pixel factor | 1.4 |
| `SCROLL_JUMP_MIN_DUR` / `MAX_DUR` | Jump easing duration lower/upper bounds (ms) | 140 / 460 |

> Android touch drags are synthesized into wheel input carrying the **real finger speed** (desktop wheels are discrete notch values); the same τ/clamp makes coasting distance (≈vel×τ) far longer than desktop feel on phones, so `SCROLL_FLING_TAU` / `SCROLL_FLING_MAX_VEL` are tightened per-platform with `cfg!(target_os = "android")` (max coast ~1520px → ~480px, close to native list feel); desktop/Web values unchanged, zero regression.

## Addressing content children by id

The content area doesn't enter the main registry, but **any tag (including children nested multiple containers deep) with an `id:` can be hit by
`global_api::with_widget_by_id`** — the ScrollView records the template's `id:` into `Widget::inner_dsl_entries` while building content and hands it out, without requiring children to have an `id` field or override `Widget::dsl_id`.
Content is inside the dirty-rect system; on hit only the ScrollView itself needs marking dirty (not necessarily a full-frame repaint).

## id lifecycle and invalidation

Content ids follow "**scrolling never invalidates; swapping the template does**" (gate test
`with_widget_by_id_forgets_content_child_after_scrollview_rebuild`):

- **Scrolling / inertia / resize never invalidate**: content children stay alive; scrolling changes only offset and clipping, never rebuilds children; ids keep hitting.
- **Invalidated after swapping the content template (`set_content_template`)**: that entry clears the child cache while writing the new template — all old ids invalidate immediately; after the next on-demand build, ids in the new template become hittable.
- **Full tree rebuild**: content rebuilds from the template; ids still hit, but point at new instances (old instances' runtime state isn't kept).

## See also

- [Unified container layout semantics: padding-* / space / hidden / weight](container.md)
- [Container](container.md)
- [List](list.md)
- [Table](table.md)
