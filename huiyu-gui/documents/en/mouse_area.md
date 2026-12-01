# MouseArea

## Overview

`MouseArea` mirrors QML's `MouseArea`: an **invisible** rectangular region (with an optional debug
fill / border) dedicated to **capturing and forwarding mouse interaction signals**. It has no
drawing responsibility. A typical setup places it over a `Canvas` / content area in a `BoxLayout`
(a stack layout): with both children `match_parent` they occupy the same rectangle; declaring
`MouseArea` later gives it a higher z-order, so it is transparent but intercepts the mouse. The
application's `#[callback]` functions maintain interaction state from those signals.

It reuses the same "region → local coordinates" dispatch mechanism as `Canvas`: the `value` of
`@mousedown` / `@mousedrag` / `@mouseup` / `@mousemove` is consistently the region-relative
`"x,y"` (`@wheel` adds a delta as `"x,y,delta"`, positive delta means up; `@click` is emitted on
release if still inside the region; `@doubleclick` fires when the region is hit). `MouseArea` is
nearly stateless, tracking only the pressed state and `containsMouse` for event-sequence
decisions.

## Code example

`BoxLayout` is a stack layout: `Canvas` draws underneath while the transparent `MouseArea` covers
it and captures all mouse events.

```qml
BoxLayout {
    width: match_parent
    height: 0
    weight: 1

    Canvas { id: "ma_canvas" width: match_parent height: match_parent background-color: #eef3fb }

    MouseArea {
        id: "ma_overlay"
        width: match_parent
        height: match_parent
        hover-enabled: "true"       # enable @mouseenter/@mouseleave/@mousemove
        accepted-buttons: "left"    # left / right / all (controls press/click/drag/release signals)
        event-throttle: "16"        # leading-edge throttle for @mousedrag/@mousemove in ms, 0 = none
        @mousedown:   "on_area_down"
        @mousedrag:   "on_area_drag"
        @mouseup:     "on_area_up"
        @click:       "on_area_click"
        @doubleclick: "on_area_double"   # alias @dblclick
        @wheel:       "on_area_wheel"
        @mouseenter:  "on_area_enter"    # alias @entered
        @mouseleave:  "on_area_leave"    # alias @exited
        @mousemove:   "on_area_move"
    }
}
```

Parsing local coordinates in a callback:

```rust
// Parse the "x,y" local-coordinate string
fn parse_xy(event: &Event) -> Option<(f32, f32)> {
    let s = event.value.as_ref().and_then(|v| v.as_str())?;
    let (a, b) = s.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

// @mousedrag: move the drawing target to the cursor's local coordinates and repaint the Canvas
#[callback]
async fn on_area_drag(&mut self, event: &Event) {
    if self.dragging.get() {
        if let Some((lx, ly)) = parse_xy(event) {
            let (gx, gy) = self.grab.get();
            self.ball.set(Some((lx - gx, ly - gy)));
            self.status_label = format!("Dragging @ ({:.0}, {:.0})", lx, ly);
            self.repaint();   // global_api::update_all_canvases finds ma_canvas and rebuilds primitives
        }
    }
}
```

Interaction state (ball position / radius / dragging / grab offset) lives directly in view fields
marked `#[state]`. Types such as coordinate tuples have no DSL text counterpart and do not satisfy
`FromStr + Display`; marking them `#[state]` makes the `#[view]` macro skip all binding arms, so the
state follows the page instance (reset on re-entry) and no keyless `thread_local` is needed (see
`view/mouse_area_demo.rs`). `Cell` is used because the `repaint` drawing closure is handed to the
global canvas walk and cannot borrow `self` again inside the closure.

## MouseArea attributes

| Attribute | Description | Default |
|-----------|-------------|---------|
| `x` / `y` / `width` / `height` | Region rectangle (basis for local coordinates; `is_inside` hit testing uses this) | set by layout |
| `enabled` | When `false`, no press / drag / release / click / double-click / wheel / hover signals are dispatched (QML `enabled`) | `true` |
| `hover-enabled` | Whether to enable `@mousemove` / `@mouseenter` / `@mouseleave` (QML `hoverEnabled`) | `false` |
| `accepted-buttons` | Accepted buttons `"left"` / `"right"` / `"all"` (only affects press / click / drag / release; right-click is always dispatched globally through `@contextmenu`) | `"left"` |
| `event-throttle` | Leading-edge throttle interval for high-frequency `@mousedrag` / `@mousemove` in milliseconds (`0` = no throttle) | `0` |
| `background-color` / `border-*` | Optional debug fill / border to visualise the hit region; fully invisible by default | empty (transparent) |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions. Events are listed
> in the `Events` section of each component document and in
> [ReadMe-en §6.1](../../../ReadMe-en.md).

## MouseArea events

Events align with QML signals:

| Event | QML signal | `event.value` |
|-------|------------|---------------|
| `@mousedown` | pressed | `"x,y"` local coordinates |
| `@mousedrag` | positionChanged while dragging | `"x,y"` local coordinates (throttled by `event-throttle`) |
| `@mouseup` | released | `"x,y"` local coordinates |
| `@click` | clicked | emitted when release is still inside the region |
| `@doubleclick` / `@dblclick` | doubleClicked | `"x,y"`; fires when the region is hit |
| `@wheel` | wheel | `"x,y,delta"` (positive delta = up) |
| `@mouseenter` / `@entered` | entered | `"x,y"` (requires `hover-enabled`) |
| `@mouseleave` / `@exited` | exited | `"x,y"` (requires `hover-enabled`) |
| `@mousemove` | positionChanged while hovering | `"x,y"` (requires `hover-enabled`) |
| `@contextmenu` | right-click | always dispatched globally |

- `containsMouse` (same name as QML) drives `@mouseenter` / `@mouseleave` on entry / exit, which
  the application can use to maintain highlight state.

## Runnable example

The launcher card "MouseArea mouse interaction" (`huiyu-gui-example/assets/ui/ac/mouse_area.ui`
plus `huiyu-gui-example/src/view/mouse_area_demo.rs`) demonstrates **overlay dragging** (moving a
ball to the cursor), wheel scaling of the radius, double-click reset to centre, hover
enter/leave highlight strokes and live cursor-coordinate reporting.

> Difference from `Canvas` mouse interaction: `Canvas` both draws and receives mouse events;
> `MouseArea` **only receives mouse events and does not draw**, making it suitable for decoupling
> an "interaction layer" from "visible content" (for example box selection, drag-and-drop or gesture
> hot zones over any widget tree, image or table). After changing the `.ui` resource, run
> `cargo clean -p huiyu-gui-example` to force re-baking.

## Related components

- [Canvas](canvas.md)
- [Surface](surface.md)
- [Image](image.md)
