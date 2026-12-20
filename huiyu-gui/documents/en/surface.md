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

## Differences from Android's SurfaceView

Huiyu GUI's `Surface` only follows the **API semantics** of Android `SurfaceView` (the three-state
lifecycle plus `lockCanvas` / `unlockCanvasAndPost`); it does **not** follow its **hardware model**.
What is double-buffered here is a **command list**, not a **pixel buffer**, and each frame still
travels through the same `Render` and the same whole-surface commit as neighbouring widgets (source
anchor: `huiyu-gui-core/src/component/widget/surface.rs`).

| Aspect | Android `SurfaceView` | Huiyu GUI `Surface` | Difference |
|--------|-----------------------|---------------------|------------|
| Composition | SurfaceFlinger **independent hardware layer**; the app window and this surface are composed separately by the system compositor | Shares the **same `Render`** with neighbouring widgets and the same whole-window commit (`render()` uses `push_clip` + `draw_shape` to push commands back into the UI pipeline) | ⚠ Any UI repaint still drags the surface along |
| Buffer type | `BufferQueue` (**pixel** buffer, producer / consumer) | `Vec<Shape>` (**command** double buffer; only the “atomic commit” semantics match Android) | Fundamentally different: Android accepts bitmaps per frame, this framework accepts draw commands |
| Threading | `SurfaceHolder#lockCanvas` is safe from any thread; drawing does not occupy the UI thread | `lock_canvas(&mut self)` — the borrow itself is exclusive, so only the host thread may call it | No cross-thread drawing; background threads must re-post to the host |
| Z-order | `setZOrderOnTop(true)` really places the surface above normal Views | `z-order-on-top` is only a **compositing hint**; real stacking follows `.ui` declaration order | The field is **inert** in the current implementation |
| Lifecycle trigger | Fired by the system (Activity switch / View attach / window state change) | Driven by the app via `create()` / `destroy()`; `set_size` calls `notify_changed()` automatically on resize | No system callbacks; the application drives state transitions |
| Resize behaviour | BufferQueue is rebuilt and old frames are dropped | `notify_changed()` only bumps `changed_count` and marks dirty; **`front_buffer` is not cleared** | Already-committed content still shows at the new size, may overflow or leave gaps |
| Frame cadence | System vsync drives SurfaceFlinger commits, decoupled from the app main loop | After `post`, follows `request_redraw_dirty` and the UI main loop | Frame rate is bound to the UI loop; a stalled UI stalls the video |
| Transparency | `PixelFormat.TRANSLUCENT` (independent surface alpha that blends with the window) | Achieved through `background-color` alpha and the premultiplied alpha of `Shape::Image` | No independent surface alpha; blending happens inside the UI raster stage |
| Handle model | `SurfaceView` + `SurfaceHolder` + `Surface` are three decoupled layers; `lockCanvas` comes from the holder | Directly on `&mut Surface` with `lock_canvas`; no holder layer | API looks similar but the semantic layering differs |

### Three pitfalls

1. **“Double buffer” name collision**: Android means a **pixel** double buffer (producer / consumer
   threads alternating framebuffer access); here it is a **command** double buffer (`Vec<Shape>`
   front / back swap). Both avoid half-frame tearing, but only Android's version lets “UI repaints
   without touching the video frame”. In this framework that capability lives on
   `PresentSurface::stream_hub` ([ReadMe §3.4](../../../ReadMe-en.md#34-render-backends)), **not** in the `Surface`
   widget's buffering model — yet a `Surface` can still attach that channel to itself with
   `stream: "true"`; see [GPU stream layer](#gpu-stream-layer).
2. **`z-order-on-top` is currently inert**: the field is reserved for a future independent
   compositing layer. Today the only way to place content above other widgets is to **declare it
   last in `.ui`** (single render pass ⇒ z-order equals declaration order).
3. **`notify_changed()` does not clear `front_buffer`**: Android rebuilds the buffer on resize and
   naturally drops stale frames; here it only marks dirty, so `render` still paints the previous
   frame under the new size (may overflow or leave blanks). After a resize the app must run
   `lock → draw → post` again — see [Canvas · redraw and refresh pattern](canvas.md).

### Selection guide

| Requirement | Recommended path |
|-------------|------------------|
| Medium / low-frequency self-drawing with sub-region dirty rects, event throttling, or static + overlay layers | `Canvas` (`damage_rects` / `event-throttle` / `truncate_shapes`) |
| High-frequency frames (30~60fps video / camera) that may share the UI layer | `Surface` widget (the Camera preview already uses this) |
| High-frequency frames that must **bypass the UI raster pipeline** so UI repaints do not disturb the video | `PresentSurface::stream_hub` (M105 stream layer, **only implemented by `GpuPresent`**) |
| One-shot static bitmaps (report rendering, thumbnails; outside the widget tree) | Offscreen API `huiyu_gui::render_offscreen` (facade crate) |

## Application scenarios and selection boundary

### Scenarios already wired in the repo

| # | Scenario | Wiring point | Cadence | Notes |
|---|----------|--------------|---------|-------|
| 1 | **Live camera preview** | `Camera::bind_surface` + `Camera::tick_paint_all` (`huiyu-gui-core/src/component/widget/camera.rs`) | `LoadingTick` 33ms | Capture thread produces RGBA → host thread posts `Shape::Image` into the `Surface` double buffer; the DSL side declares `Surface { id: cam_surface … }` in `assets/ui/ac/camera.ui`. **The only framework-driven scenario in the repo** |
| 2 | **Example-page self-drawing** (wave curve, scatter grid) | `all_components.rs::AcSurface` + `assets/ui/ac/surface.ui` | Committed once on page switch (R-2 recovery) | Demonstrates the `lock_canvas → draw_* → unlock_canvas_and_post` three-step; host `on_update` calls `paint_all()` |

### Scenarios encouraged by module semantics

The module header (`surface.rs`) positions `Surface` for “high-frequency / custom drawing regions” whose rendering is isolated from neighbouring widgets:

1. **Live curves** (ECG, oscilloscope, stock K-line) — sample updates trigger a full-frame redraw; no sub-region dirty rects needed.
2. **Animation frame carriers** (frame bitmaps / sprite sheets / video-like pictures) — `Shape::Image` swaps in per frame without reshuffling the shape list.
3. **One-shot static pictures** (first-screen heat map, report cover) — the `create → lock → draw → post → destroy` unidirectional lifecycle fits naturally.
4. **Areas that need “atomic commit” to avoid half-frame tearing** — Canvas outputs as soon as commands enqueue; Surface only swaps to front on `post`.

### Surface vs Canvas boundary

Both are “self-drawn widgets” sharing the same redraw contract, yet their sweet spots differ:

| Need | Pick | Reason |
|------|------|--------|
| Mouse-heavy interaction (drag / hover with throttling) | **Canvas** | Provides `damage_rects` / `event-throttle` / `shape_count` / `truncate_shapes` primitives for static + overlay layering |
| High-frequency whole-frame replacement, no sub-region dirty rects | **Surface** | Double-buffer commit semantics; no letterbox residue (`render` paints background first, then clips the front buffer) |
| Multiple `draw_*` calls per frame, only the final result matters | **Surface** | Uncommitted back-buffer content never shows, avoiding intermediate-state flicker |
| Incremental drawing across several calls | **Canvas** | `lock_canvas()` **clears the back buffer**, so Surface only offers a one-frame window |
| Erase content but keep the surface alive | **Canvas** (`clear_shapes`) or Surface (`clear_and_post()`) | Surface’s `clear_and_post` commits an empty frame |
| Nothing renders after destruction (not even background / border) | **Surface** | After `destroy()`, `render` returns immediately; Canvas has no equivalent state |

### Scenarios Surface is **not** suitable for

- ❌ **“Independent hardware layer video, UI repaints do not disturb it”** — `Surface` swaps a `Vec<Shape>` command list; frames still travel through the same `Render` and the same whole-window commit as Canvas. The **correct** path is `PresentSurface::stream_hub` (M105 stream layer, currently only implemented by `GpuPresent`; `Camera` / `Video` wiring pending in Roadmap M105·A3).
- ❌ **Overlay that must truly sit on top** — `z-order-on-top` is only a hint; the real stacking follows `.ui` declaration order.
- ❌ **Drawing from a non-host thread** — `lock_canvas(&mut self)` is exclusive by borrow semantics; cross-thread requires your own lock and a re-post to the host (no such usage today).
- ❌ **High-frequency mouse events with throttling** — `Surface` has an event whitelist (`catalog.rs:332`) but no `event-throttle`; every mouse event passes through and triggers a redraw. Use `Canvas` for this.
- ❌ **Sub-region erasing / dirty-rect optimisation** — `Surface` has no `damage_rects`, every `post` repaints the whole region; large content with sparse changes does not fit.

### Typical wiring templates (inside the host view’s `on_update`)

```rust
// Scenario A: first draw on page switch (matches AcSurface in ac/surface.ui)
// The two read-only probes `surface_resize` and `any_surface_blank` guard against
// “rapid repeated clicks consuming `dirty` too early”
if (self.surface_dirty || surface_resize || global_api::any_surface_blank()) && AcSurface::paint_all() {
    self.surface_dirty = false;
}

// Scenario B: driven by an external data source (matches Camera::tick_paint_all)
// Triggered by LoadingTick or a background thread pushing a new frame sequence;
// only hits the target surface and does not register a full-window rebuild
global_api::update_all_surfaces(|surface| {
    if surface.id == "my_surface" { paint_frame(surface); }
});

// Scenario C: low-frequency one-shot drawing (single hit, no auto redraw)
// Fits reports and first-screen static pictures: filter by id inside
// `update_all_surfaces`; only the hit surface is marked dirty
global_api::update_all_surfaces(|surface| {
    if surface.id != "report_cover" { return; }
    if !surface.lock_canvas() { return; }
    // ... drawing ...
    surface.unlock_canvas_and_post();
});
```

> Full references: `huiyu-gui-example/src/view/all_components.rs::AcSurface` (first draw on page switch), `huiyu-gui-core/src/component/widget/camera.rs::tick_paint_all` (per-frame driving).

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
| `fit` | Frame fit mode (shared by `set_frame*` and the GPU stream layer), same semantics as CSS `object-fit` | string | contain / cover / fill / none | contain |
| `stream` | Declares the intent to attach a GPU stream layer; falls back silently to the CPU double buffer on unsupported backends | string / bool | "true" / true | false |
| `below-ui` | Composition order of the GPU stream layer; `true` draws the layer below the UI and makes the UI punch a transparent hole over this rectangle (only participates once `stream: "true"` attaches; meaningless on the CPU double-buffer path) | bool | true / false | false |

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

### API comparison and selection

Surface exposes three kinds of frame entry: **self-drawing primitives**, **whole-frame image submission**, and **direct GPU stream delivery**. Picking the wrong one usually does not raise an error — it just costs an extra full-frame conversion, caps the frame rate, or leaves a stale picture on screen. Use this table first:

| Entry | Called on | Thread | Path actually used | When to use |
|-------|-----------|--------|--------------------|-------------|
| `lock_canvas()` → `draw_*` → `unlock_canvas_and_post()` | Surface instance | UI thread | CPU command double buffer, then the regular UI raster / present pass | Waveforms, grids, text, multi-shape composition; full control over draw order within one frame |
| `set_frame(rgba, w, h)` | Surface instance / `global_api::set_surface_frame` | UI thread | **CPU only**: premultiplies the non-premultiplied RGBA internally and posts a `Shape::Image` | External RGBA frames (decoder output is usually non-premultiplied), low-frequency or unsupported-backend cases |
| `set_frame_premultiplied(rgba, w, h)` | Surface instance / `global_api::set_surface_frame_premultiplied` | UI thread | **Auto-selects**: `StreamHandle::push_frame` when a layer is attached, otherwise the CPU double buffer | Preferred for video / camera frames; skips the per-frame alpha conversion when alpha is always 255 |
| `stream_handle()` → `push_frame(rgba, w, h)` | `StreamHandle` | Any producer thread | **GPU stream layer only**; returns `false` on rejection with no automatic fallback | Decoder / capture thread pushing at its native cadence; keeps the handle outside the widget lock and must call `request_redraw_dirty()` itself |
| `clear()` / `clear_and_post()` | Surface instance | UI thread | CPU double buffer: clear the back buffer / post an empty frame | Erasing content; with a stream attached, prefer `detach_stream()` or stop the producer instead |
| `attach_stream()` / `detach_stream()` | Surface instance / `global_api::attach_surface_stream` / `detach_surface_stream` | UI thread | Controls GPU stream-layer attachment | Runtime switch when the DSL did not declare `stream: "true"`; failure falls back to CPU |
| `is_stream_attached()` | Surface instance / `global_api::is_surface_stream_attached(id)` | Any | Read-only probe: no attach, no dirty marking | Decide whether a CPU fallback is needed; **the single source of truth** for attachment state |
| `sync_stream_rect()` | Surface instance | UI thread | Only syncs the layer display rectangle | `set_position` / `set_size` already do this; call manually only when layout is bypassed |

::: tip Three easy-to-miss differences
1. **Premultiplied is a path switch, not a pixel format**: `set_frame` and `set_frame_premultiplied` both take RGBA8. Only the latter uses the GPU stream when attached. Feeding camera/video frames to the former wastes a full-frame alpha conversion and keeps them on the CPU path even with a layer attached.
2. **UI thread vs producer thread**: the `set_frame*` variants need `&mut Surface` (or an id-based facade), so they fit ticks / callbacks. Producer threads should not fight for the widget lock: take `stream_handle()` and call `push_frame` directly, then wake up redraw themselves.
3. **One source of truth for `fit`**: the DSL `fit:` attribute or `set_attr("fit", …)`. Both CPU and GPU paths read it. For a one-frame override, change the attribute, submit, then change it back — there is no per-frame override entry any more.
:::

### Removed duplicate APIs (migration map)

| Old API | Replacement |
|---------|-------------|
| `Surface::peek_stream_ready()` | `Surface::is_stream_attached()` (the two had identical bodies) |
| `Surface::push_stream_frame(rgba, w, h)` | UI thread: `set_frame_premultiplied(Arc::new(rgba), w, h)`; producer thread: `stream_handle().unwrap().push_frame(&rgba, w, h)` plus `request_redraw_dirty()` |
| `Surface::set_frame_contain / set_frame_cover / set_frame_fill` | Call `set_attr("fit", "cover")` before `set_frame*` and `set_attr("fit", "contain")` afterwards. The GPU layer syncs the current `fit` on every frame, so no manual sync is needed |

## GPU stream layer

Every `draw_*` above travels through the UI raster pipeline. On the wgpu backend a **pixel frame**
can instead be routed through a **GPU stream layer**: the frame lands in a texture owned by the
layer itself and is composited with the UI picture only once, at present time — which breaks the
"one hover repaints the whole page and re-uploads the video texture along with it" chain. This is
the correct answer to the first item under
[Scenarios Surface is not suitable for](#scenarios-surface-is-not-suitable-for)
(implementation: `huiyu-gui-render-wgpu/src/stream.rs`).

### Enabling it

```qml
Surface {
    id: cam_preview
    stream: "true"        // intent; falls back to the CPU double buffer with a reason-carrying warn
    fit: "contain"        // contain / cover / fill / none (default: contain)
    below-ui: false       // true: the layer draws below the UI and the UI punches a transparent hole here (default false: above the UI)
}
```

The runtime equivalent is `global_api::attach_surface_stream(id)`, and success can be probed
read-only with `global_api::is_surface_stream_attached(id)` (no window yet / unsupported backend /
failed attach all yield `false`, so nothing has to be guessed). A producer thread may keep
`Surface::stream_handle()` alive indefinitely and call `push_frame` directly, outside the widget's
`Arc<Mutex<..>>` lock.

### Layer quota and rejection reasons

| Aspect | Behaviour |
|--------|-----------|
| Quota | Defaults to **8**, overridable through the `HYGUI_STREAM_MAX_LAYERS` environment variable (read once per process). The effective value is clamped to `1..=32`; an out-of-range value falls back and warns. For programmatic construction use `StreamHub::with_max_layers` |
| Why 8 | Not video memory (that is bounded by the per-layer edge cap and the ring depth) but the fixed cost on the present hot path: per layer per frame one `write_buffer` + one draw call + one lock |
| Quota scope | **One budget per present surface (`StreamHub`)**, not a global constant — each window gets its own. `global_api::stream_layer_capacity()` reports the tier actually in effect; `0` means the backend does not support stream layers at all |
| Rejection reason | A failed attach is no longer a bare `None`. `try_acquire_layer` distinguishes **quota exhausted** (`StreamReject::Capacity`: drop a layer or raise the knob) from **a conflicting layer order for the same id** (`StreamReject::Conflict`: the id was already created with the opposite `below_ui`, so it is a DSL fix and reuse is hopeless). `Surface` warns once with the id and the reason, then falls back to CPU |
| "Backend unsupported" | Deliberately **not** one of the two reasons — in that case there is no registry at all (`stream_hub()` returns `None`). The two questions stay separate: ask the registry whether the capability exists, ask the surface why a layer was refused |

### Quota reclamation and the live-layer listing

The registry holds **weak references** (`Weak<StreamLayer>`): once the host `Surface` is destroyed by
a branch rebuild or layout switch, dropping the handle makes the next compositing pass remove the
entry, freeing the quota and the texture together. **Nobody has to remember `drop_layer`.**
Before this change registration was strong, so orphan layers consumed quota permanently and after
two layout switches the whole page silently reverted to the CPU path with no way back.

The two diagnostic entry points:

```rust
use huiyu_gui_core::common::global_api;

// Layers genuinely alive on the current surface (weak ownership ⇒ anything left is
// held by the application itself)
let alive = global_api::stream_layers();
let cap = global_api::stream_layer_capacity();   // 0 = backend has no stream-layer support
println!("stream layers {alive:?} / capacity {cap}");
```

::: warning Suggested order of investigation
When a video wall "starts on the GPU path and then the whole page turns sluggish", first check
whether `stream_layers()` still lists ids that should be gone, then look for the reason-carrying
attach-failure warning in the log. Only when both look right is the producer cadence suspect.
:::

### Where `fit` actually takes effect

`fit` drives **two paths**, both sharing one vocabulary (`SurfaceFit::parse` /
`SurfaceFit::as_str`) so that "the page says `cover`, the backend does not recognise it" can never
degrade silently:

- **CPU double buffer**: `set_frame*` resolves the target rectangle by `fit` and draws a `Shape::Image`;
- **GPU stream layer**: the backend folds it into the layer uniform — `contain` / `none` express
  letterboxing by shrinking the quad, `cover` / `none` overflow express cropping through a uv sub-rectangle.

Both ways of changing the mode register onto the attached layer: the static DSL declaration
(build time) and runtime `set_attr("fit", …)` (including data bindings). Every `set_frame` /
`set_frame_premultiplied` call syncs the current `fit` to the layer; per-frame override entries
were removed, so change the attribute before submitting and restore it afterwards when needed.

### `below-ui`: drawing the layer below the UI and punching a hole

`below-ui` only decides the composition order between the **GPU stream layer** and the UI picture
(default `false` = layer above the UI, the historical zero-regression behaviour):

- With `below-ui: true` the layer draws **below** the UI, and `Surface::render` calls
  `Render::punch_transparent` over this rectangle to erase the UI frame to fully transparent
  (premultiplied alpha 0) so the video below shows through — cooperatively drawn UI such as a
  full-window Passthrough overlay cursor is not wiped by the video frame. While punching, `render`
  **also skips the background and the front buffer** (painting them back equals no hole). On
  backends without hole punching `punch_transparent` is a no-op, so the old "covered by the UI"
  behaviour returns naturally.
- **All three conditions must hold**: `below_ui == true`, a stream handle is held, and the id is
  still **registered** on the present surface (`Surface::should_punch`). When the handle is still
  around but the layer was already removed by `drop_layer`, no hole is punched (otherwise an
  ever-unhealed black hole with nothing beneath would stay), falling back to background / front
  buffer until the next attach restores it.
- It only participates once `stream` is attached and is **meaningless on the CPU double-buffer
  path**; without a stream layer even `below-ui: true` punches nothing (otherwise it would only
  erase the parent background into a transparent black block).
- `below-ui` is applied at DSL build time before `stream`, deciding the layer order passed to
  `try_acquire_layer(&id, below_ui)`; changing `below-ui` at runtime updates the field and warns
  once, but the layer order of an attached layer cannot be switched hot (detach then attach first).
- Gate tests: `below_ui_punches_hole_and_skips_background`,
  `below_ui_without_stream_does_not_punch`, `stale_stream_handle_must_not_punch`,
  `below_ui_attr_parses_and_flips_back`, `runtime_state_restores_stream_layer_and_punch_after_rebuild`
  (`surface.rs`).

## Runtime state (surviving whole-tree rebuilds)

A whole-tree rebuild (window resize, page switch, data-driven full rebuild) creates fresh `Surface`
instances. Without carrying state over, the attached stream layer handle, `below-ui` and the front
buffer all reset to zero — the video cell's layer is kept alive and registered by the producer
thread, yet the new instance "does not know it is attached and does not declare below_ui" ⇒ the
first rebuilt frame no longer punches a hole and the opaque background covers the whole video cell,
until the next `sync_layers` pass re-attaches it (the framework-side root cause of video "jittering
/ flashing one frame" on full updates); on the CPU path (e.g. screen sharing) an empty front buffer
means a blank first frame. `Surface` therefore implements runtime state snapshot / restore
(`runtime_state_snapshot` / `restore_runtime_state`):

| Item | Carry-over rule |
|------|-----------------|
| Early exit | A pristine surface returns `None`: no stream layer / hub, `!stream_wanted`, `below_ui != Some(true)`, `fit == Contain`, `Created` state, not locked, both buffers empty, `created_count <= 1` and `changed_count == destroyed_count == 0` |
| Stream fields | `stream_layer` / `stream_hub` / `stream_wanted` carry over as-is, so the first rebuilt frame composites with the UI again |
| `below-ui` / `fit` | Claimed only when the attribute is **not** declared via `{{}}` binding; when bound it belongs to the model and the replayed binding value wins |
| Lifecycle and content | `state` / `locked` / `back_buffer` / `front_buffer` / `painted_x,y` / `created_count` / `changed_count` / `destroyed_count` all carry over; the CPU front buffer survives rebuilds and is translated by "new position − old painted origin" |
| Geometry | `id/x/y/width/height` are **not** carried (the new instance already follows the latest layout and DSL) |

After restoring, a held stream layer is immediately aligned to the **new geometry and latest `fit`**:
`layer.set_rect(self.x, self.y, self.width, self.height)` + `layer.set_fit(self.fit.as_str())`,
and `dirty = true` is set (otherwise the first rebuilt frame still sits at the old position or mode,
diverging from the CPU path). Gate tests: `runtime_state_restores_stream_layer_and_punch_after_rebuild`,
`runtime_state_restores_cpu_front_buffer_and_origin`, `runtime_state_is_none_for_pristine_surface`,
`runtime_state_skips_bound_fit_and_below_ui` (`surface.rs`).

## Runtime attributes (`set_attr`)

Attribute pushes / data bindings through `set_attr` / `set_widget_attr` can update:

| Attribute | Effect |
|-----------|--------|
| `id` | set the surface id |
| `background-color` / `border-color` | update colour and mark dirty |
| `z-order-on-top` | `true` / `1` treated as true |
| `fit` | updates the frame-fit mode; **propagates to the attached GPU stream layer** (an unknown value warns once and keeps the last valid mode) |
| `below-ui` | updates the field and marks dirty; **with an attached stream layer it only warns and the layer order is not switched hot** (detach then attach first) |
| `stream` | `true` attaches a GPU stream layer (equivalent to `global_api::attach_surface_stream(id)`) |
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
