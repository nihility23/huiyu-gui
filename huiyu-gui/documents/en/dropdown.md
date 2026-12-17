# Dropdown

## Overview

A `Dropdown` consists of a **trigger button** plus a **floating menu panel**. Clicking (or hovering)
the trigger opens the panel as an on-demand overlay; clicking an item dispatches `@command` carrying
that item's `command` value and the panel closes automatically (set `hide-on-click: false` to keep
it open).

Differences: [Select](select.md) is a **selector** (selection is echoed in the main widget), whereas
Dropdown is a **command menu** (clicking dispatches an action with no echo). [ContextMenu](context_menu.md)
binds to right-click (`@contextmenu`) and anchors at the cursor; Dropdown binds to a button and
anchors below it.

## Code examples

### Basic usage

```qml
Dropdown {
    label: "Action menu"
    name: "file_menu"
    DropdownItem { label: "New"; command: "new" }
    DropdownItem { label: "Open"; command: "open" }
    DropdownItem { label: "Save"; command: "save" }
    @command: "on_dropdown_command"
}
```

```rust
#[callback]
async fn on_dropdown_command(&mut self, event: &Event) {
    let cmd = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[demo] Dropdown command: {}", cmd);
}
```

### Split-button mode

With `split: true` the trigger is split into a left **main button area** and a right arrow area: the
main button dispatches `@click` (without opening the menu), the arrow opens it.

```qml
Dropdown {
    label: "Submit"
    split: true
    @click: "on_main_click"
    DropdownItem { label: "Submit now"; command: "submit" }
    DropdownItem { label: "Save draft"; command: "draft" }
    @command: "on_dropdown_command"
}
```

### Hover trigger

`trigger: "hover"` opens on hover (150ms debounce) and closes 150ms after the pointer leaves both
the trigger and the panel. Moving inside the panel does not close it accidentally; moving **outside
the panel rectangle** immediately clears the highlighted row so it does not stick to the last item.

```qml
Dropdown {
    label: "More actions"
    trigger: "hover"
    DropdownItem { label: "Edit"; command: "edit" }
    DropdownItem { label: "Delete"; command: "delete"; disabled: true }
    DropdownItem { separator: true }
    DropdownItem { label: "Details"; command: "detail" }
    @command: "on_dropdown_command"
}
```

### Disabled state

Whole widget: `disabled: true` greys the trigger and blocks click / hover opening.

Per item: `DropdownItem { disabled: true }` greys that item, removes hover highlight and suppresses
`@command`.

### Long lists: height limit and scrolling

The panel shows at most **8 rows** (`Dropdown::MAX_DROPDOWN_ROWS`, separators count as their own row);
beyond that it is height-limited and scrolls internally:

- with the cursor over the open panel, the **wheel scrolls only the panel**, not the list / page
  behind it;
- a scrollbar on the right hints at remaining content;
- drawing and hit testing read the same scroll offset, so any visible row is clickable;
- reopening always returns to the top (scroll position is not remembered).

```qml
Dropdown {
    label: "Country / region"
    name: "dd_long"
    width: 160px
    height: 36px
    DropdownItem { label: "China"; command: "cn" }
    DropdownItem { label: "Japan"; command: "jp" }
    # ... with a dozen items the panel still occupies only 8 rows; wheel for the rest
    @command: "on_dropdown_command"
}
```

### Placement

`placement` controls the panel's direction relative to the trigger:

| Value | Meaning |
|-------|---------|
| `bottom` (default) | directly below |
| `bottom-start` | below, left-aligned |
| `bottom-end` | below, right-aligned |
| `top` | directly above |
| `top-start` | above, left-aligned |
| `top-end` | above, right-aligned |

**Viewport detection**: when the panel would overflow the window, the framework handles it — if the
preferred vertical side does not fit it flips to the other side of the trigger, and if neither fits
it is clamped into the visible area; horizontally, right-edge overflow shifts it left and left-edge
overflow shifts it right, with a 4px margin on each side (`Dropdown::VIEWPORT_MARGIN`). The window
size is injected automatically by the registry on the mouse chain, no declaration needed.

## Dropdown attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `name` | Component name for name-based show / hide / toggle | string | — | empty |
| `label` | Trigger button text | string | — | empty |
| `show-trigger` | Draw the built-in trigger. `false` keeps the menu host, panel and command events while hiding its background, border, text and arrow | boolean | `true` |
| `icon` | Trigger glyph (emoji / unicode symbol) | string | — | none |
| `trigger` | Trigger mode | string | `click` / `hover` | `click` |
| `placement` | Panel placement | string | `bottom` / `bottom-start` / `bottom-end` / `top` / `top-start` / `top-end` | `bottom` |
| `size` | Size preset | string | `large` / `default` / `small` | `default` |
| `split` | Split-button mode (main button + arrow) | boolean | true / false | false |
| `hide-on-click` | Whether clicking an item auto-closes the panel | boolean | true / false | true |
| `disabled` | Whole widget disabled | boolean | true / false | false |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## `DropdownItem` children

`DropdownItem` (alias `Dropdown-Item`) is a **data item**, not a real widget (like MenuBar items,
self-drawn by the overlay):

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `label` / `text` | Text label | string | empty |
| `command` | Command identifier carried by `@command`'s `event.value` | string | empty (falls back to `label`) |
| `icon` | Icon glyph | string | none |
| `enabled` / `disabled` | Whether usable (`false` greys out, no hover highlight, no dispatch) | boolean | true |
| `separator` | Whether this node is a separator: **draws only a horizontal line**, produces no clickable item (even with `label`, no empty clickable row and no empty `command`) | boolean | false |
| `divided` | Element-Plus compatible: insert a separator **before this item**, which remains a normal clickable item | boolean | false |

## Events

| Event | When | Callback argument |
|-------|------|-------------------|
| `@command` | Clicking an enabled menu item | `event.value` = that item's `command` value |
| `@click` | Clicking the main button area in split mode (`split: true`) | no value |
| `@visible-change` | Panel opens or closes | `event.value` = `"true"` / `"false"` |

::: warning
- With `hide-on-click: true` (default) the panel closes immediately after an item click; set it to
  `false` to keep it open and click several items.
- Disabled items do not dispatch `@command` and do not highlight on hover.
- In split mode the main button dispatches `@click` (no menu), the arrow opens the menu.
- With more than 8 items (including separators) the panel is height-limited and wheel over the panel
  does not affect content behind it.
- `separator: true` and `divided: true` differ: the former node **is** a separator; the latter adds a
  separator before the item.
:::

## Runtime methods (imperative API)

After downcasting the widget from `WidgetRegistry` to `Dropdown`:

| Method | Description |
|--------|-------------|
| `set_items(Vec<ContextMenuItem>)` | Replace all menu items |
| `add_item(ContextMenuItem)` | Append an item (`ContextMenuItem::leaf("New")` creates a leaf; its `shortcut` field doubles as `command` in phase one) |
| `add_separator()` | Append a separator |
| `item_count() -> usize` | Item count (including separators) |
| `show()` / `hide()` / `toggle()` | Open / close / toggle the panel (opening returns to the top of the list) |
| `is_expanded() -> bool` | Query current expanded state |
| `scroll_panel_by(delta) -> bool` | Scroll inside the panel (`delta > 0` scrolls forward); returns whether a move happened |
| `panel_scroll_max() -> f32` | Maximum scroll offset (`0` when content does not exceed 8 rows) |

## Global API (`global_api`)

| Method | Description |
|--------|-------------|
| `show_dropdown(name)` | Open the dropdown panel by `name` |
| `hide_dropdown(name)` | Close it by `name` |
| `toggle_dropdown(name)` | Toggle it by `name` |

::: tip Prefer declarative
For normal "show with state" behaviour bind `is_expanded: {{field}}` and let the framework sync it
during binding replay. Name-based imperative APIs target temporary triggers that cannot be
expressed with a model field.
:::

## Inside ScrollView

A Dropdown may be embedded in a [ScrollView](scrollview.md), behaving like
[Select inside ScrollView](select.md):

- clicking the trigger opens the overlay normally (the panel uses **screen coordinates** and does
  not scroll with content);
- **scrolling closes the panel and unregisters its overlay** (same as Select / DatePicker /
  Cascader / TreeSelect / Pagination page-size dropdown): the overlay is anchored in screen
  coordinates, so if it stayed open the panel would hang in place detached from its trigger and
  clicks on scrolled-away rows would still dispatch `@command`. This host-side close does **not**
  dispatch `@visible-change`;
- `@command` / `@visible-change` from the embedded widget are bubbled up by ScrollView, carrying the
  **template id** (the `id` of the `Dropdown` owning that `DropdownItem` in DSL), not the runtime
  component instance id.

## Related components

- [Select](select.md)
- [ContextMenu](context_menu.md)
- [SpeedDial](speed_dial.md)
- [MenuBar](menu_bar.md)
- [Button](button.md)

## Command data and demo

Menu items use the dedicated `ContextMenuItem::command` field; `shortcut` remains a shortcut hint. Missing commands fall back to the item label. Rust callers can use `ContextMenuItem::leaf("Save").with_command("save")`.

The component gallery demo lives in `dropdown_content.ui`. A Dropdown directly inside an unscrolled main `TabPage` registers and removes its overlay and dispatches `@command` without a ScrollView wrapper. Scrolled main panes and split panes retain Tab's existing coordinate restrictions.
