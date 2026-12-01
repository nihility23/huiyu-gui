# PropertyAnimation

## Overview

`PropertyAnimation` smoothly interpolates a specified property of a target widget between `from`
and `to`, with configurable duration, easing, looping and reversal. It is a **non-visual component**
driven by the render pipeline's frame tick and points at the widget to animate through `target`. It
can be declared in `.ui` as `PropertyAnimation`.

`property` accepts **any numeric property name**: named properties use their dedicated paths (see
below), while all other names are written back through the generic `Widget::set_attr` numeric path —
whatever the widget understands, the animation can animate.

### `property` values

| `property` value | Path | Notes |
|------------------|------|-------|
| `x` / `y` / `width` / `height` | geometry (`anim_rects` override rectangle) | absolute coordinate / size semantics, see the warnings below |
| `opacity` (alias `alpha`) | render-layer opacity table (`ALPHA_OWN`) | applies to the target widget **and its subtree**, not a widget field |
| `position-x/y/z`, `scale`, `rotate` | Scene3D entity fields | requires `entity:` pointing at the entity name |
| `path-x` / `path-y` / `path-rotation` | internal PathAnimation slots | normally not used directly from DSL |
| **any other property name** | `Widget::set_attr(name, current frame value)` | properties the target does not know are naturally no-ops |

Typical use of an **arbitrary numeric property** — smooth scrolling (`ScrollView` exposes
`scroll-offset` / `scroll-offset-y` / `scroll-offset-x`, using the same scale as user scrolling:
clamping, physical pixel snapping and `@scroll` bubbling):

```qml
ScrollView {
    id: "detail_pane"
    width: 400px
    height: 300px
}
PropertyAnimation {
    target: "detail_pane"
    property: "scroll-offset"
    from: 0
    to: 1200
    duration: 600
    easing: "ease-out"
    auto-start: true
    @finished: "on_scroll_done"
}
```

> The changing offset bubbles `@scroll` every frame during the animation; if the `.ui` `@scroll`
> callback writes the offset back, avoid fighting the animation.

## Code examples

### Translation

Animate the `x` of widget `myButton` from 0 to 200 over 500ms, ease-in-out:

```qml
PropertyAnimation {
    target: "myButton"
    property: "x"
    from: 0
    to: 200
    duration: 500
    easing: "ease-in-out"
    auto-start: true
    @finished: "on_anim_finished"
}
```

```rust
#[callback]
async fn on_anim_finished(&mut self) {
    // animation finished callback
}
```

### Size plus looping

```qml
PropertyAnimation {
    target: "box"
    property: "width"
    from: 100
    to: 300
    duration: 800
    easing: "out-bounce"
    loop: true
    auto-start: true
}
```

### Marquee scrolling

Animate the `x` of a fixed-width `Label` with a background from just outside the viewport on the
right to outside on the left; with `loop: true` and `linear` easing this gives a looping marquee.
When the target is inside a `ScrollView` (such as the example's `content_slot`), the animation's
absolute `x` is **clipped to the viewport rectangle** (`[self.x, self.x + inner_width]`), so text
overflowing both ends is automatically invisible and cannot pollute adjacent areas.

```qml
Label {
    id: "marquee_text"
    text: "Welcome to huiyu-gui property animation marquee, driven by PropertyAnimation, entering from the right and looping left, with overflow clipped automatically."
    font-size: 18px
    color: #ffd54d
    background-color: #1f2329
    width: 900px
    height: 40px
    v-align: center
}
PropertyAnimation {
    target: "marquee_text"
    property: "x"
    # x is absolute: start just outside the right edge, end at left edge minus text width
    from: 1060
    to: -680
    duration: 10000
    easing: "linear"
    loop: true
    auto-start: true
}
```

> `from` / `to` are absolute coordinates and must be chosen for the target's container (for example
> the `content_slot` viewport `x[221,1050]`) so the text fully enters from the right and fully exits
> left (avoiding ghost remnants when the loop restarts). DSL numeric literals accept an optional
> leading minus sign (such as `to: -680`), so the end point can be negative to move fully out of the
> left edge.

## PropertyAnimation attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `target` | Target widget's ui_name (id) | string | — | none |
| `property` | Property to animate: named properties use dedicated paths, **any other numeric name** uses the generic `set_attr` path | string | x / y / width / height / opacity / Scene3D entity properties / any numeric name (e.g. `scroll-offset`, `scroll-offset-x`) | x |
| `from` | Start value | number | — | 0 |
| `to` | End value | number | — | 100 |
| `duration` | Duration in milliseconds | number | — | 300 |
| `easing` | Easing curve | string | linear / ease-in / ease-out / ease-in-out / out-bounce / in-out-cubic | linear |
| `loop` | Whether to loop | boolean | true / false | false |
| `reverse` | Whether to reverse (`to → from`) | boolean | true / false | false |
| `auto-start` | Whether to start automatically on creation | boolean | true / false | false |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## Events

| Event | Description | Callback arguments |
|-------|-------------|--------------------|
| `@finished` | Fired when the animation finishes (not looping and reaches the end value) | — |

## API

| Method | Description | Returns |
|--------|-------------|---------|
| `start()` | Start playing (reset progress) | — |
| `pause()` / `resume()` | Pause / resume | — |
| `stop()` | Stop and return to the start value | — |
| `tick(now_ms)` | Frame-sync drive: interpolate and return whether the property changed | `bool` |
| `apply_to_widget(widget)` | Apply the current interpolated value to the target widget | — |
| `is_running()` / `is_finished()` | Playing / finished | `bool` |

::: warning Notes
- `property` value `opacity` (`alpha`) **is implemented**: the interpolated value is written into
  the render-layer opacity scope (`ALPHA_OWN` single source of truth), **not** a widget field ⇒ the
  target and its whole subtree fade together. Values accept `0..1` fractions, `0..255` bytes and
  `%`, using the same scale as static DSL declarations. See [Container](container.md).
- `duration` of 0 reaches the end value immediately.
- With `reverse` true, interpolation runs `to → from`.
- Easing aliases: `width` / `w`, `height` / `h`, `opacity` / `alpha`; both `ease-in-out` and
  `easeinout` spellings work.
- A looping animation resets its timer at the end and therefore **does not** fire `@finished`.
- **Arbitrary numeric properties** (non-named `property`): each frame writes the current
  interpolated value through the target's `set_attr`, the same path as BehaviorAnimation's Custom
  mode; names are normalised to lowercase. A typo no longer silently discards the whole animation
  declaration — it writes an unknown property and the animation spins uselessly; use logs to
  diagnose DSL typos.
- `x` / `y` use **absolute coordinate semantics** (not relative offsets). If the target is inside a
  `ScrollView`, the animation rectangle is clipped horizontally to the viewport
  `[self.x, self.x + inner_width]` and out-of-bounds parts are not drawn (ideal for marquees). If
  the target is top-level and moves outside its container, ghost trails may remain on neighbours;
  keep the displacement inside the container.
:::

## Related components

- [Visual states](visual_state.md) — three-way distinction: PropertyAnimation is "time-driven
  one-shot tweening pointing at another widget via `target`"; visual_state is "a host switching and
  transitioning itself according to named states", with no separate driver widget
- [FrameAnimation](frame_animation.md)
- [SpriteAnimation](sprite_animation.md)
