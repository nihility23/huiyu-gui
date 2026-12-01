# Canvas

## Overview

The Canvas is a 2D drawing surface where you can draw rectangles, circles, ellipses, arcs/sectors, lines, polylines, polygons, images, text and more. It supports **translate / scale / rotate transforms** (a matrix state model similar to the HTML5 / Android Canvas) and the **even-odd fill rule** (self-intersections stay hollow; multi-contour holes). It implements the `Widget` trait and can be declared via the `Canvas` tag in `.ui` files. Drawing commands are stored as a list (`Vec<Shape>`) and emitted in order during `render`. Combined with the view's `on_update` lifecycle callback, this enables frame-by-frame animation.

## Code examples

### Declaring a canvas in UI

```qml
Canvas {
    id: my_canvas
    width: 300px
    height: 200px
    background-color: #1e1e23
    border-color: #409EFF
    border-width: 1px
    border-radius: 6px
}
```

### Drawing in on_update

Get the canvas closure via `global_api::update_canvas_by_ui_name`, call `clear_shapes` first, then draw shapes one by one.

```rust
async fn on_update(&mut self) {
    self.canvas_frame = self.canvas_frame.wrapping_add(1);
    let frame = self.canvas_frame;

    huiyu_gui_core::common::global_api::update_canvas_by_ui_name(
        &self.ui_name,
        move |canvas| {
            canvas.clear_shapes();
            // Rectangle moving with the frame
            let offset = (frame % 200) as i32;
            canvas.draw_rect(canvas.x as i32 + 10 + offset, canvas.y as i32 + 10, 100, 60,
                huiyu_gui_core::theme::Color::rgb(70, 130, 180));
            // Centered circle
            canvas.draw_circle(canvas.x + canvas.width / 2.0, canvas.y + canvas.height / 2.0, 40.0,
                huiyu_gui_core::theme::Color::rgb(220, 80, 60));
            // Bottom horizontal line
            canvas.draw_line(canvas.x as i32 + 10, canvas.y as i32 + canvas.height as i32 - 30,
                canvas.x as i32 + canvas.width as i32 - 10, canvas.y as i32 + canvas.height as i32 - 30,
                huiyu_gui_core::theme::Color::rgb(100, 200, 100), 2.0);
            // Frame number text
            canvas.draw_text(canvas.x as i32 + 10, canvas.y as i32 + 80,
                format!("Frame: {}", frame), 14.0, huiyu_gui_core::theme::Color::rgb(200, 200, 200));
        }
    );
}
```

## Redraw and refresh patterns

The content of **self-drawing widgets** such as Canvas/Surface does not update automatically with data bindings — the framework only renders the `Vec<Shape>` command list onto the canvas. "When to redraw, which path to use, and how to recover after resize" is up to the application, following the contracts below. This is the core mental model for building correct, high-performance canvases and charts.

### 1. Rendering trigger: `on_update` is the redraw entry point

The framework **never redraws the canvas for you**. The view's `on_update` is invoked at the end of every dirty-render pass; `handle_window_resize` (maximize / drag) also triggers one extra `on_update` via `on_dirty_update` after the full tree rebuild. Put all "should I redraw" logic inside `on_update`.

### 2. Resize redraw pattern (eliminates blank screens after maximize)

A window resize goes through `handle_window_resize` → **full tree rebuild (canvas `shapes` cleared)** → `win.draw()` (presents an empty canvas) → `on_update`. If `on_update` does not detect "a resize just happened", the canvas stays cleared → **blank screen**. Which detection signal to use depends on how the canvas size is declared in the `.ui`:

| Sub-pattern | Applies to | Resize detection signal | Reference |
|--------|----------|-----------------|----------|
| **R-1 canvas size detection** | Adaptive `match_parent` (canvas size follows the window) | Compare `canvas.width/height` against the previous `painted_w/h` snapshot | `evenodd_mask` |
| **R-2 window size detection** | Fixed size (e.g. `width:420px`; canvas size does not follow the window) | Compare the **logical window size** `global_api::get_current_view_size()` against the previous snapshot | `all_components` |

::: warning Pitfalls
- Using R-1 on a **fixed-size** canvas: `canvas.width/height` never changes with the window, so detection **never fires** → blank screen on maximize. Use R-2 instead.
- Both patterns should use a `>0.5` threshold so only real changes trigger a redraw — otherwise every passive `on_update` (mouse moves etc.) repaints and causes frame drops.
- Read sizes through the **read-only** channel (see pattern 7); never use the dirty-marking `update_all_canvases` to read sizes.
:::

### 3. Region-ready first-paint pattern (`update_region` partial rebuild)

A canvas swapped in via `update_region` only exists after **render finalization following the region rebuild**. Pattern: set a one-shot `dirty` flag when switching pages → call the draw entry inside `on_update`, **reset the flag and request a redraw only when it hits (canvas exists and drawing completed)**; otherwise keep the flag and wait for the next finalization. Have the draw entry return a bool for "all hits" to naturally filter out pages where the canvas is absent (no repaint, no side effects).

::: warning One-shot dirty flags get consumed early by rapid rebuilds (self-healing repaint)
When List / sidebar clicks trigger page switches, `@click` **fires on every click** (no dedup — see [List](list.md)). Rapidly clicking the same category queues several `update_region` messages, each rebuilding a brand-new empty self-drawing widget; the shared one-shot `dirty` flag is consumed to `false` by the first message's render finalization, so later rebuilt blank canvases skip the repaint and stay **permanently blank**.

The robust approach: do not rely solely on the click-set one-shot `dirty` flag; add a **read-only content probe** — decide whether to repaint based on buffer emptiness, independent of message count / ordering, self-healing by design:

- **Surface**: `Surface::has_content()` (front buffer non-empty); for cross-view read-only probing use `global_api::any_surface_blank()` (including surfaces inside slotted ScrollViews), OR-ed into the repaint condition in `on_update`. The probe is read-only and does not `mark_dirty`, so it can be called every render without a read→dirty→repaint loop (repaints of fixed-size self-drawing widgets always produce content and converge immediately).
- **Canvas**: the same hazard can be detected with `canvas.shape_count() == 0` ("rebuild baked no shapes yet") and repainted on demand.

Even better: **deduplicate at the source** — record the current page index in the switch callback and `return` immediately when the page has not changed (see the app-layer dedup pattern in [List](list.md)). Then normal rapid clicks never queue a second `update_region`; the read-only probe remains as a fallback.
:::

### 4. Full vs incremental redraw

| Method | Behaviour | Use case | Note |
|------|------|------|------|
| `Application::request_redraw()` | `clear()` the whole frame, rebuild **all** widgets recursively, then `present` | First paint, resize, full recovery | Before triggering a full canvas refresh you must `clear_damage_rects`, otherwise areas outside the dirty rects stay blank |
| `Application::request_redraw_dirty()` | No clear; reuses last frame pixels, redraws only widgets marked `mark_dirty`, commits per dirty rect | Local content changes | Transparent widgets without a background (e.g. Label) will **overprint into garbage** on incremental redraw; such widgets should fall back to full redraw |

### 5. Dirty-rect partial redraw (`damage_rects`)

"Dirty" has two levels, which are not equivalent:
1. **Widget level** `dirty_widgets`: decides which widgets the incremental path repaints.
2. **Canvas level** `Canvas::damage_rects`: inside a marked-dirty canvas, further narrows drawing to dirty sub-rects, skipping shapes outside them.

For Chart/Surface "local changes": register dirty sub-rects with `global_api::set_canvas_damage_rect(id, x, y, w, h)` + commit via `request_redraw_dirty`. For full recovery, reset with `clear_damage_rects` (or `global_api::clear_canvas_damage_rects`).

### 6. Event-driven redraw (mouse interaction + throttling)

The canvas supports `@mousedown` / `@mousedrag` / `@mouseup` (plus hover `@mousemove`), with canvas-local `lx,ly` coordinates delivered via `event.value`. High-frequency `@mousedrag`/`@mousemove` can be **leading-edge throttled** with the DSL attribute **`event-throttle`** (milliseconds, `0` = no throttle): dispatch happens only after the interval elapses; `@mouseup` always carries the final value with compensation, so the last position is never lost. `@mousedown`/`@mouseup` are never throttled.

### 7. Dispatch and read-only queries

- **Imperative dispatch (marks dirty)**: `global_api::update_all_canvases(|c| …)` walks all canvases, dispatches by `c.id` and internally calls `mark_dirty`. Use only when "content changed, needs repaint".
- **Dispatch variants**: `update_all_canvases_incremental` (incremental, no forced full frame); `update_canvases_in_view(view_id, …)` / `update_canvases_in_view_incremental(view_id, …)` (view-scoped, avoids touching canvases in other windows); all return the number of canvases hit and marked dirty.
- **Pure read (no dirty)**: `global_api::read_canvas_by_id(id, |c| …)` reads canvas state only (e.g. size). In `on_update` you **must** use this to read sizes — misusing `update_all_canvases` marks the whole canvas dirty and triggers chained full repaints and jank.
- **View-scoped read**: `global_api::read_canvas_by_id_in_view(view_id, id, |c| …)`; when multiple views share the same `id`, combine with `global_api::get_current_view_id()` to disambiguate.
- **Queue management (static layer + overlay)**: snapshot with `canvas.shape_count()` → each frame `canvas.truncate_shapes(mark)` cuts back to the end of the static layer before appending overlay shapes; the static layer's `shapes` is fully reused without re-baking. (`n==0` does not reset `painted_x/y`; use `clear_shapes` to return to the initial state.)

## Canvas Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| background-color | Canvas background colour | string | colour value | none (transparent) |
| border-color | Border colour | string | colour value | none |
| border-width | Border width | number (px) | — | none (1) |
| border-radius | Corner radius | number (px) | — | 0 |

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

## Canvas API

### Basic shapes

| Method | Description |
|------|------|
| `clear_shapes()` | Clear all stored drawing commands (does not reset the transform matrix) |
| `draw_rect(x, y, width, height, color)` | Filled rectangle (absolute coordinates) |
| `draw_rect_with_border(x, y, width, height, fill, stroke, stroke_width)` | Rectangle with stroke |
| `draw_round_rect(x, y, width, height, radius, color)` | Filled rounded rectangle |
| `draw_round_rect_with_border(...)` | Rounded rectangle (fill + stroke) |
| `draw_circle(cx, cy, radius, color)` | Filled circle |
| `draw_circle_with_border(cx, cy, radius, fill, stroke, w)` | Circle (fill + stroke) |
| `draw_circle_outline(cx, cy, radius, color, w)` | Circle outline (stroke only) |
| `draw_ellipse(cx, cy, radius_a, radius_b, color)` | Filled ellipse (center + two radii) |
| `draw_ellipse_with_border(...)` | Ellipse (fill + stroke) |
| `draw_ellipse_in_box(x, y, width, height, color)` | Axis-aligned ellipse (positioned by bounding box) |
| `draw_arc(cx, cy, radius, start, end, color, w)` | Arc segment (stroke only, radians) |
| `draw_sector(cx, cy, radius, start, end, color)` | Filled sector (pie slice) |
| `draw_sector_with_border(...)` | Sector (fill + stroke) |
| `draw_triangle(p1, p2, p3, color)` | Filled triangle |
| `draw_triangle_with_border(...)` | Triangle (fill + stroke) |
| `draw_line(x1, y1, x2, y2, color, width)` | Line segment |
| `draw_path(points, color, width)` | One polyline per Shape |
| `draw_paths(subpaths, color, width)` | Multiple polylines/segments stroked in a single Shape |
| `draw_text(x, y, text, font_size, color)` | Draw text |
| `draw_image(data, w, h, dst_x, dst_y, dst_w, dst_h)` | Draw an RGBA image into the target rect |
| `add_shape(shape)` | Add any `Shape` |

### Polygons and the even-odd fill rule

| Method | Description |
|------|------|
| `draw_polygon(points, color)` | Filled polygon (non-zero winding) |
| `draw_polygon_even_odd(points, color)` | Filled polygon (**even-odd rule**): self-intersections (e.g. a pentagram's centre) stay hollow |
| `draw_polygon_with_border(points, fill, stroke, w, even_odd)` | Polygon fill + stroke with optional even-odd rule |
| `fill_path(points, color)` / `fill_path_even_odd(points, color)` | Fill a closed path (single contour) |
| `fill_contours(contours, color, even_odd)` | Multi-contour fill; with `even_odd: true` inner contours become holes (rect with hole, double ring, etc.) |
| `draw_ring(cx, cy, outer_r, inner_r, color)` | Even-odd two-contour ring (outer fills, inner cuts) |

The even-odd rule: cast a ray from a point to infinity; an odd number of contour crossings means inside, an even number means outside. It suits self-intersecting polygons and hole contours (equivalent to SVG `fill-rule: evenodd`).

### Transforms (translate / scale / rotate)

| Method | Description |
|------|------|
| `save()` / `restore()` | Push / pop the current transform matrix (use in pairs) |
| `translate(dx, dy)` | Compose a translation to the right of the current transform |
| `scale(sx, sy)` | Compose a scale to the right of the current transform |
| `rotate(rad)` | Rotate around the current transform origin (radians) |
| `rotate_at(rad, cx, cy)` | Rotate around canvas point (cx, cy) |
| `set_transform(affine)` / `reset_transform()` | Set directly / reset to identity |
| `transform` (field) | Current `Affine` matrix, directly readable |

Transforms are **baked into each Shape's draw attributes** at call time and combined with DPI scaling at render time:

```rust
canvas.save();
canvas.rotate_at(0.3, cx, cy);      // rotate ~17° around the centre
canvas.draw_rect(x, y, w, h, color);
canvas.restore();                    // subsequent draws are unaffected

// Even-odd pentagram: connect the five points in order (self-intersecting edges); the overlapping centre stays hollow
canvas.draw_polygon_even_odd(&star_points, color);
```

::: warning Notes
- Draw-method coordinates are **absolute screen coordinates** (compute relative positions from `canvas.x / canvas.y / width / height`).
- Each animation update should call `clear_shapes()` before redrawing, otherwise commands accumulate; `clear_shapes()` does **not** reset the transform matrix — if you used `translate/rotate`, call `reset_transform()` at the start of each frame (or keep `save/restore` paired) to avoid cross-frame accumulation.
- Transforms apply to vector shapes (rects, circles, paths, etc.); `draw_text` goes through the bitmap text pipeline and is **not affected by the transform matrix** (text cannot be rotated/scaled).
- Arc/sector angles are in radians, consistent with `Sector`/`Arc` geometry: 0 is the positive x-axis, screen y points down, visually clockwise as the angle grows.
- Inside a ScrollView, scroll translation applies to the geometry coordinates; if a non-translation transform (e.g. rotation) is present, the transform anchor does not follow content while scrolling (edge case, no impact on normal usage).
- Any draw call sets the `dirty` flag and triggers a repaint.
- `background-color` / `border-color` can also be updated at runtime via `set_attr`.
:::

## See also

- [Image](image.md)
- [FrameAnimation](frame_animation.md)
- [Loading](loading.md)
