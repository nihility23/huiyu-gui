# SpeedDial

## Overview

A Speed-Dial (floating action button) is a **circular trigger button** that floats over content: it
takes no layout space, is declared at the `Window` root and is rendered through a persistent
overlay. Clicking the trigger expands a **non-modal overlay** with a group of self-drawn data items
(modelled on [ContextMenu](context_menu.md)); clicking the trigger again or outside collapses it.
A tap toggles the menu; a drag moves the FAB (4px displacement threshold).

Visibility is the component's own capability: `visible` supports `{{field}}` binding, and the
framework registers / unregisters the persistent overlay **only on state transitions** during
binding replay (see "Visibility control"). Business code need not compare state every frame in
`on_update` or call show/hide by name.

It complements [FloatLayout](float_layout.md): SpeedDial carries "a group of shortcut actions",
while FloatLayout carries "an interactive content area".

## Code example

```qml
Window {
    # ... page content
    SpeedDial {
        name: "sd_linear"
        visible: false
        position: "bottom-right"
        width: 56px
        height: 56px
        icon: "+"
        background-color: #2196F3
        icon-color: #ffffff
        direction: up
        arrangement: linear
        item-shape: circle
        item-size: 44px
        spacing: 12px
        SpeedDialItem { icon: "*" @click: "on_sd_fav" }
        SpeedDialItem { icon: "#" @click: "on_sd_edit" }
        SpeedDialItem { icon: "=" enabled: false }
    }
}
```

```rust
// The child @click handler name is routed by event value to a same-named #[callback] on the view
#[callback]
async fn on_sd_fav(&mut self) { self.speed_dial_status = "Favourite (on_sd_fav)".to_string(); }
```

## Visibility control

**Prefer declarative**: bind `visible: {{field}}` to a model boolean. When switching pages or state,
only change the field; the framework automatically registers / unregisters the overlay during
post-callback binding replay.

```qml
SpeedDial {
    name: "sd_linear"
    visible: {{speed_dial_shown}}   # visibility follows the model field, no imperative calls
    # ...
}
```

```rust
// Switching category pages only sets the field; UpdateRegion binding replay syncs FAB visibility
fn apply_category(&mut self, index: usize) {
    self.speed_dial_shown = PAGES.get(index).map(|p| *p == "ac/speed_dial").unwrap_or(false);
    huiyu_gui::core::common::global_api::update_region_from_view("content_slot", PAGES[index]);
}
```

Name-based imperative APIs (`show_speed_dial_by_name`, etc.) are only for temporary triggers that
cannot be expressed with a model field.

Full example: `huiyu-gui-example/assets/ui/ac/speed_dial.ui` (description fragment) plus three FABs
at the shell root of `huiyu-gui-example/assets/ui/ac/all_components.ui` (`sd_linear` linear circles,
`sd_pill` pills plus a panel background, `sd_grid` grid arrangement).

## SpeedDial attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `name` | Component name for name-based show / hide / toggle | string | — | empty |
| `id` | DSL string identifier | string | — | empty |
| `visible` | Whether shown (drives overlay registration); accepts `true` / `"true"`; supports `{{field}}` | boolean | true / false | false |
| `width` / `height` | Trigger size | number (px) | — | 56 |
| `position` | Nine-grid placement (common to overlays, see ReadMe §4.1) | string | center / top-left / ... / bottom-right | — |
| `icon` | Trigger glyph; default `+` / expanded `x` are vector strokes scaled with the button; custom strings use text glyphs | string | — | `+` |
| `background-color` | Trigger background | color | — | `#2196F3` |
| `icon-color` | Trigger icon colour | color | — | white |
| `direction` | Submenu expansion direction | string | `up` / `down` / `left` / `right` | up |
| `arrangement` | Item layout | string | `linear` / `grid` (2 columns vertically / 2 rows horizontally) | linear |
| `item-shape` | Item appearance | string | `circle` (icon-only) / `pill` (icon + text) | circle |
| `item-size` | Item size (circle diameter / pill height) | number (px) | — | 40 |
| `item-width` | Item width (pill only) | number (px) | — | 110 |
| `spacing` | Gap between items | number (px) | — | 12 |
| `show-panel-bg` | Whether to draw a rounded background panel for the submenu | boolean | true / false | false |
| `panel-bg-color` | Panel background colour | color | — | white at 94% opacity |
| `panel-radius` | Panel corner radius | number (px) | — | 16 |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## `SpeedDialItem` children

`SpeedDialItem` (alias `SpeedDial-Item`) is a **data item**, not a real widget (like MenuBar items,
self-drawn by the overlay):

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `label` / `text` | Text label (shown to the right of the icon for pills; may be empty for circles) | string | empty |
| `icon` | Icon glyph | string | none |
| `enabled` / `disabled` | Whether usable (`false` greys out, no hover highlight, no click dispatch) | boolean | true |
| `background-color` | Item background override | color | built-in light grey |
| `@click` | Callback name dispatched when the item is clicked | string | — |

## Events

| Event | When | Callback argument |
|-------|------|-------------------|
| `@click` | Clicking an expanded item (while collapsing the submenu) | `event.value` = that item's declared `@click` name, routed to a same-named view `#[callback]` |

Clicking a disabled item or outside the panel only collapses / refreshes hover and dispatches no
event.

## Runtime API (`global_api`)

| Method | Description |
|--------|-------------|
| `show_speed_dial_by_name(name)` | Show by `name` (register persistent overlay) |
| `hide_speed_dial_by_name(name)` | Hide by `name` (collapse submenu and unregister overlay) |
| `toggle_speed_dial_by_name(name)` | Toggle visibility by `name` |

::: tip Prefer declarative
For normal "show with page / state" behaviour write `visible: {{field}}` (see "Visibility
control"): a name-based imperative call needs a query entry to compare against the component's
actual visibility, which in `on_update` is per-frame polling. The framework's binding replay can
already register / unregister the overlay on state transitions, so avoid needless polling and full
redraws.
:::

::: warning
- Overlay components must be declared at the `Window` root; inside a ScrollView fragment in an
  `update_region` slot, name-based lookup will miss them.
- Items are self-drawn data items and cannot contain child widgets; item colours other than
  item colours can be overridden via attributes: `item-bg-color`, `item-fg-color`, `item-hover-bg-color` (light-blue hover), `item-disabled-fg-color` (grey disabled text); individual items can still use `background-color`. Undeclared attributes keep their built-in defaults.
- A dragged FAB position and runtime visibility **survive whole-tree rebuilds** (resize /
  maximise): the framework captures `(name, visibility, coordinates)` before rebuilding and
  reinjects / re-registers by `name` afterwards. **Requirement:** the component must declare
  `name`; unnamed instances revert to declared coordinates and DSL default visibility.
:::

## Related components

- [FloatLayout](float_layout.md)
- [ContextMenu](context_menu.md)
- [MenuBar](menu_bar.md)
- [Button](button.md)
- [Dropdown](dropdown.md)
