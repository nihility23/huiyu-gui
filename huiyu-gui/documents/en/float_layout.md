# FloatLayout

## Overview

`FloatLayout` is a **non-modal floating panel** rendered above all content through the overlay
layer; clicking outside the panel **does not close it**. Visibility can be bound declaratively with
`visible: {{field}}` (the framework registers / unregisters the overlay on state transitions during
binding replay) or triggered imperatively by `name`. The panel can hold **real interactive child
widgets** (Input / Button / CheckBox, etc.), laid out and owned internally (not in the main
`WidgetRegistry`); click / character / key events are forwarded from the main registry into the
panel, children's `@click` / `@change` / `@input` dispatch through bubbling, and `{{}}` two-way
bindings write back to the model in real time.

Differences from [Dialog](dialog.md): no modal mask, no built-in buttons, no title bar; dragging
starts from **blank panel space** (Dialog uses the title bar), and it additionally supports a
bottom-right resize handle, edge snapping when dragged near a window edge, and collapse to a round
floating ball at the top-right (click the ball to restore).

## Code example

Overlay components must be declared at the `Window` root (outside the content ScrollView, so that
name-based lookup works):

```qml
Window {
    # ... page content
    FloatLayout {
        name: "fl_demo"
        visible: false
        x: 240
        y: 160
        width: 320
        height: 220
        min-width: 200
        min-height: 140
        background-color: #ffffff
        border-color: #dcdfe6
        border-width: 1px
        border-radius: 10px
        VLayout {
            width: match_parent
            height: match_parent
            space: 10px
            Label { text: "Floating content" font-size: 16px font-weight: bold }
            Input { placeholder: "Enter name" text: {{float_name}} }
            CheckBox { text: "I agree" checked: {{float_checked}} }
            Button { text: "Submit" background-color: #67c23a @click: "on_float_submit" }
        }
    }
}
```

```rust
// Button callback toggles visibility by name
#[callback]
async fn on_toggle_float(&mut self) {
    huiyu_gui::core::common::global_api::toggle_float_layout_by_name("fl_demo");
}

// Child @click bubbles by event value to a same-named callback; {{}} bindings have already written back
#[callback]
async fn on_float_submit(&mut self) {
    debug!("submit name={} checked={}", self.float_name, self.float_checked);
}
```

Full example: `huiyu-gui-example/assets/ui/ac/float_layout.ui` (description fragment) plus the
`fl_demo` panel at the shell root of `huiyu-gui-example/assets/ui/ac/all_components.ui`.

## FloatLayout attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `name` | Component name for name-based show / hide / toggle | string | — | empty |
| `id` | DSL string identifier | string | — | empty |
| `visible` | Whether shown (accepts `true` / `"true"`); supports `{{field}}` | boolean | true / false | false |
| `x` / `y` | Initial panel coordinates (overlays do not participate in parent layout; default centre when omitted) | number (px) | — | — |
| `width` / `height` | Panel size | number (px) | — | — |
| `position` | Nine-grid placement overriding `x` / `y` (common to overlays, see ReadMe §4.1) | string | center / top-left / ... / bottom-right | centre when x/y omitted |
| `min-width` / `min-height` | Lower bounds for the resize handle | number (px) | — | 160 / 120 |
| `background-color` | Panel background (supports gradients) | color | — | theme popup background |
| `border-color` / `border-width` | Panel border colour / width | string / number | — | theme border |
| `border-radius` | Panel corner radius | number (px) | — | 8 |
| `collapsible` | Whether to show / enable the top-right collapse ball; `false` hides and disables it (restoring from an already-collapsed ball is unaffected) | boolean | true / false | true |

The content area is an absolute rectangle inset 16px from each side of the panel; children are laid
out manually within it.

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## Interaction behaviour

| Interaction | Behaviour |
|-------------|-----------|
| drag blank panel space | move the panel (pointer and panel translate together) |
| drag bottom-right handle | resize (14px hit area, never below `min-width` / `min-height`) |
| drag / resize to within 24px of a window edge | snap to that edge on release |
| click the top-right round button | collapse to a 56px round floating ball; click the ball to restore the previous rectangle |
| click top-right button with `collapsible: false` | ball hidden and click falls through to dragging; an already-collapsed ball can still restore |
| click outside the panel | **does not close** (non-modal; event passes through to lower layers) |

## Runtime API (`global_api`)

| Method | Description |
|--------|-------------|
| `show_float_layout_by_name(name)` | Show by `name` (register overlay) |
| `hide_float_layout_by_name(name)` | Hide by `name` (unregister overlay, clear focus and drag state) |
| `toggle_float_layout_by_name(name)` | Toggle visibility by `name` |

For normal "show with page / state" behaviour prefer `visible: {{field}}` (the framework manages
overlay registration / unregistration); name-based imperative APIs target temporary triggers that
cannot be expressed with a model field.

## Collapse switch (`collapsible`)

"Closing" a floating window means collapsing it to a ball (non-modal, outside clicks do not close).
`collapsible: false` hides and disables the top-right ball, letting clicks in that area fall through
to dragging:

```qml
FloatLayout {
    name: "fl_locked"
    collapsible: false   # hide the ball; users can only drag / resize the panel
}
```

- Only the "collapse" entry is locked: if the panel is already collapsed (programmatically or from
  a previous session), clicking the ball to restore is not restricted by `collapsible`, otherwise
  it could never be restored.
- The panel itself never closes on outside click (inherent to non-modal), so no mask-type switch is
  needed.
- Gate tests: `default_ball_collapses_panel`,
  `collapsible_false_blocks_ball_click_and_falls_to_drag`,
  `collapsible_false_still_expands_from_ball` (in `float_layout.rs`).

## Supported content children

Same as Dialog:

- interactive: `Input`, `TextArea`, `Button`, `CheckBox`, `Switch`, `Radio`, `Slider`
- display: `Label`, `Image`
- containers: `VLayout`, `HLayout`, `Box` (multiple children stack vertically by default)

::: warning Limits
- Floating windows **cannot nest self-drawn overlays** (`Select`, `DatePicker`, `ContextMenu`, etc.).
- Must be declared at the `Window` root: inside a ScrollView fragment in an `update_region` slot,
  name-based visibility APIs will miss it.
:::

::: tip Content-child interaction (the former three Dialog-shared limits are closed)
- Form orchestration: deep read/write recurses via `child_widget_entries`, so content fields are validated/collected.
- `draggable` / `drop-target`: reported via `host_dnd_child_caps` and included in drag hit-testing.
- Window-resize rebuild: content children's runtime state (drafts, selections) is restored via `runtime_state_snapshot`/`restore_runtime_state`; panel position and collapsed state still return to declared values (panel geometry is not part of the generic runtime-state snapshot).
:::

## Addressing content children by id

Overlay content children are not in the main registry, but **any child with an `id:` can be found by
`global_api::with_widget_by_id`** — at build time the child records the template's `id:` in
`Widget::inner_dsl_entries` (no need to override `Widget::dsl_id`), with nested containers recursing
layer by layer. Content is outside the dirty-region system, so a hit triggers a full-frame redraw;
after content rebuild, old ids immediately become invalid.

## Related components

- [Container layout rules: padding-* / space / hidden / weight](container.md)
- [Dialog](dialog.md)
- [Drawer](drawer.md)
- [Popup](popup.md)
- [SpeedDial](speed_dial.md)
