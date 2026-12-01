# Surface

## Overview

`Surface` follows Android's `SurfaceView` design: it embeds an **independent drawing surface** in
the view hierarchy with its own drawing buffer and lifecycle state machine, suited to areas needing
high-frequency / custom drawing (live curves, animation frames, video-like pictures). Its drawing is
isolated from neighbouring ordinary widgets.

It implements `Widget` and can be declared with the `Surface` tag in `.ui`.

Differences from [Canvas](canvas.md):

- **Canvas** is a command-recording surface: `draw_*` enqueues and `render` outputs directly.
- **Surface** uses Android SurfaceView's **double buffering + lock/post** model: draw commands go
  into a back buffer, and only `unlock_canvas_and_post()` swaps it to the front buffer and marks the
  widget dirty, avoiding half-frame tearing. It explicitly manages `created / changed / destroyed`
  lifecycle and **outputs nothing after destruction** (not even background or border).

## Code example

### Declaring a surface in UI

```qml
Surface {
    id: my_surface
    width: 460px
    height: 160px
    background-color: #101418
    border-color: #409EFF
    border-width: 1px
    border-radius: 8px
    z-order-on-top: false
}
```

### Posting a frame (lock → draw → unlockAndPost)

Use `global_api::update_all_surfaces` to walk all surfaces and dispatch drawing logic by `id`. Draw
commands go only to the back buffer while locked and are committed to the front buffer on `post`.

```rust
use huiyu_gui_core::component::widget::surface::Surface;
use huiyu_gui_core::theme::Color;
use huiyu_gui_core::common::global_api;

fn paint_wave(surface: &mut Surface) {
    // Recreate if invalid (corresponds to surfaceCreated)
    if !surface.is_valid() {
        surface.create();
    }
    // Lock the back buffer to start a frame; returns false unless in Created state
    if !surface.lock_canvas() {
        return;
    }
    let (x, y, w, h) = (surface.x, surface.y, surface.width, surface.height);
    surface.draw_text((x + 14.0) as i32, (y + 22.0) as i32,
        "Wave curve".to_string(), 13.0, Color::rgb(255, 255, 255));

    let mid = y + h * 0.6;
    let amp = (h * 0.28).max(1.0);
    let steps = 60usize;
    let left = x + 16.0;
    let right = x + w - 16.0;
    let blue = Color::rgb(64, 158, 255);
    let mut prev = (left as i32, mid as i32);
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        let px = left + (right - left) * t;
        let py = mid + (t * std::f32::consts::PI * 4.0).sin() * amp;
        surface.draw_line(prev.0, prev.1, px as i32, py as i32, blue, 2.0);
        prev = (px as i32, py as i32);
    }
    // Commit: swap back to front, unlock and mark dirty (unlockCanvasAndPost)
    surface.unlock_canvas_and_post();
}
```

The host view typically posts a frame on demand in `on_update`, the same way Canvas is driven.

## Redraw and refresh pattern (shared contract with Canvas)

Surface and [Canvas](canvas.md) share the **same self-drawn widget redraw contract** — the framework
never redraws application content; "when to repaint, which path to use, and how to restore after
resize" all live in the host view's `on_update`. See [Canvas · redraw and refresh pattern](canvas.md)
for the full checklist; the shared parts and Surface-specific differences follow.

**Shared patterns** (semantically identical to Canvas):

- **Rendering trigger**: `on_update` is the only redraw entry; after `handle_window_resize`
  (maximise / drag) rebuilds the whole tree, `on_dirty_update` calls `on_update` again.
- **Resize redraw (no white screen)**: resize rebuilds the whole tree and clears Surface content,
  so `on_update` must detect "just resized" and re-run `lock → draw → post`. Use **R-1 canvas size
  detection** (adaptive `match_parent`) and **R-2 window size detection** (fixed size, compare with
  `global_api::get_current_view_size()`); see `AcSurface` in `all_components` for R-2 recovery.
- **First draw when a fragment is ready**: for a surface swapped in via `update_region`, call the
  paint entry in `on_update` and **reset the dirty flag and request redraw only on a hit**.
  A one-shot `dirty` can be consumed too early by rapid repeated clicking: a sidebar List's
  `@click` fires on every click and queues several `update_region`s, so the shared `dirty` is
  consumed by the first render and later rebuilt blank surfaces stay permanently blank. Fix: add a
  read-only probe `global_api::any_surface_blank()` to the repaint condition (no dirty marking,
  safe every render), and better, deduplicate page numbers at the source (return early if the page
  index did not change).
- **Full vs dirty redraw**: `request_redraw` (clear and rebuild the whole frame) vs
  `request_redraw_dirty` (only redraw dirty widgets, partial commit); the same caveat about
  transparent widgets overdrawing under incremental redraw applies.

**Surface vs Canvas differences**:

| Pattern | Canvas | Surface |
|---------|--------|---------|
| content model | command queue `Vec<Shape>`, `draw_*` enqueues, `render` outputs | double buffer `lock_canvas → draw_* → unlock_canvas_and_post`, front swaps only at `post` |
| per-frame erase | `clear_shapes()` | locking clears the back buffer; `clear_and_post()` erases the front buffer |
| damage rects | yes | no (Surface commits the whole double buffer, no sub-region clipping) |
| event throttle / mouse events | yes | no |
| queue management `shape_count` / `truncate_shapes` (static + overlay layers) | yes | no (with commit semantics use `clear` / re-`lock` to build a whole frame) |

> Do not look for Canvas-only APIs such as `damage_rects` / `truncate_shapes` on a Surface; the
> resize-white-screen fix is the same R-2 pattern, except "repaint" means posting a new frame rather
> than replaying `Vec<Shape>`.

## Surface attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `id` | Surface identifier, used to dispatch drawing logic with multiple surfaces | string | — | empty |
| `background-color` | Surface background | string | colour value | none (transparent) |
| `border-color` | Border colour | string | colour value | none |
| `border-width` | Border width | number (px) | — | none (1) |
| `border-radius` | Border corner radius | number (px) | — | 0 |
| `z-order-on-top` | Z-order hint, see notes below | bool | true / false | false |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## Lifecycle

A surface's state is represented by `SurfaceState`; construction enters `Created` (analogous to a
`SurfaceView` being added to the window and triggering `surfaceCreated`), with `created_count` set
to 1.

| State | Meaning |
|-------|---------|
| `Uncreated` | not yet created, cannot draw |
| `Created` | valid, can be locked and drawn, front content is rendered |
| `Destroyed` | destroyed, double buffer released, `render` outputs nothing |

| API | Android callback | Description |
|-----|------------------|-------------|
| `state()` | — | current `SurfaceState` |
| `is_valid()` | — | whether in `Created` state (lockable) |
| `has_content()` | — | **read-only**: whether the front buffer has committed content (at least one successful post). Used to detect "surface exists but not painted" and repaint truthfully (no dirty marking, no redraw) |
| `create()` | `surfaceCreated` | restore from Destroyed / Uncreated to Created, clear both buffers and mark dirty, `created_count += 1` |
| `notify_changed()` | `surfaceChanged` | in Created state record a size change (`changed_count += 1`) and mark dirty; `set_size` calls this automatically on change |
| `destroy()` | `surfaceDestroyed` | enter Destroyed, release double buffer and unlock state, `destroyed_count += 1` |

`created_count` / `changed_count` / `destroyed_count` are public counters for examples / debugging.

## Surface API (buffer and drawing)

| Method | Description |
|--------|-------------|
| `lock_canvas() -> bool` | lock the back buffer to start a frame; succeeds only in Created state, and locking clears the back buffer |
| `is_locked() -> bool` | whether currently locked |
| `unlock_canvas_and_post()` | commit back buffer to front, unlock and mark dirty; harmless no-op when unlocked or invalid |
| `clear()` | clear the back buffer (only affects the frame currently being built) |
| `clear_and_post()` | immediately post an "empty frame" to the front to erase surface content |
| `draw_rect(x, y, w, h, color)` | filled rectangle (absolute coordinates) |
| `draw_rect_with_border(x, y, w, h, fill, stroke, stroke_width)` | rectangle with a stroke |
| `draw_circle(cx, cy, radius, color)` | filled circle |
| `draw_line(x1, y1, x2, y2, color, width)` | line segment |
| `draw_text(x, y, text, font_size, colour)` | text |
| `draw_path(points, color, width)` | one connected polyline (single Shape, one stroke) |
| `draw_paths(subpaths, color, width)` | several independent polylines / segments merged into one Shape |
| `add_shape(shape)` | append any `Shape` to the back buffer |

## Runtime attributes (`set_attr`)

Attribute pushes / data bindings through `set_attr` / `set_widget_attr` can update:

| Attribute | Effect |
|-----------|--------|
| `id` | set the surface id |
| `background-color` / `border-color` | update colour and mark dirty |
| `z-order-on-top` | `true` / `1` treated as true |
| `create` | `true` triggers `create()` (rebuild surface) |
| `destroy` | `true` triggers `destroy()` (destroy surface) |

::: warning Notes
- **Lock before drawing**: `draw_*` writes to the back buffer; you must `lock_canvas()` then
  `unlock_canvas_and_post()` for it to appear. Uncommitted back-buffer content never shows on the
  front.
- **Destroyed means invisible**: after `destroy()` the surface renders nothing including background
  and border; call `create()` to restore.
- **Coordinates are screen-absolute**: compute relative positions from
  `surface.x / y / width / height`; skip drawing when `width` / `height` < 2.
- **Scroll translation**: front content is translated by "current position - baked origin" and
  clipped to the surface rectangle, moving with ScrollView scrolling.
- **`z-order-on-top` is a compositing hint**: this framework uses a single render pass and the real
  stacking order comes from `.ui` declaration order; the field is reserved for backends with
  independent surfaces and can be updated at runtime.
:::

## Related components

- [Canvas](canvas.md)
- [FrameAnimation](frame_animation.md)
- [Chart](chart.md)
