# MenuBar

## Overview

`MenuBar` is a horizontal menu bar at the top of the UI, composed of **top-level menus**, each with
an optional **drop-down submenu**. Submenu items support normal items, checkboxes, radio items and
separators, and can display shortcut hints. Clicking a top-level menu opens its submenu; clicking a
submenu item returns its index.

::: tip
`MenuBar` supports both **DSL declaration** (`MenuBar` with `Menu` / `MenuItem` children in `.ui`)
and manual construction through the **Rust API**.
:::

### DSL declaration (.ui)

```qml
MenuBar {
    width: 800px
    theme: light               # light blends into a light top bar; default is dark
    Menu {
        label: "File"
        MenuItem { label: "New"  shortcut: "Ctrl+N" @click: "on_new" }
        MenuItem { label: "Open" shortcut: "Ctrl+O" @click: "on_open" }
    }
}
```

> A submenu item's `@click` handler name is registered with the `MenuItem` and dispatched on
> click. Advanced types (separator / checkbox / radio) still require the Rust API.

## Code examples

### Constructing a menu bar

```rust
let mut bar = MenuBar::new(0.0, 0.0, 800.0);

let file_menu = MenuItem::new("File").with_submenu(vec![
    MenuItem::new("New").with_shortcut("Ctrl+N"),
    MenuItem::set_separator(),
    MenuItem::new("Open").with_shortcut("Ctrl+O"),
    MenuItem::new("Exit"),
]);
let view_menu = MenuItem::new("View").with_submenu(vec![
    MenuItem::new("Toolbar").set_checkbox(),
    MenuItem::new("Status bar").set_checkbox(),
]);

bar.add_menu(file_menu);
bar.add_menu(view_menu);
```

### Handling clicks

```rust
if let Some((menu_index, item_index)) = bar.handle_click(mx, my) {
    match item_index {
        Some(i) => { /* item i of menus[menu_index] was selected */ }
        None => { /* top-level menu menu_index was opened / toggled */ }
    }
}
```

## MenuBar attributes (DSL)

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `theme` | Theme (`light` blends into a light background) | string | dark |
| `width` | Menu bar width (falls back to 200 when omitted) | number (px) | — |

### `Menu` / `MenuItem` children

| Attribute | Description | Applies to |
|-----------|-------------|------------|
| `label` | Menu / item text | Menu / MenuItem |
| `shortcut` | Shortcut hint text | Menu / MenuItem |
| `@click` | Item click handler name | MenuItem |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions. Events are listed
> in the `Events` section of each component document and in
> [ReadMe-en §6.1](../../../ReadMe-en.md).

## MenuBar API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(x, y, width)` | Create a menu bar with fixed height 30 | `MenuBar` |
| `add_menu(menu)` | Append a top-level menu | — |
| `open_menu_at_index(index)` | Open a specific top-level menu | — |
| `close_menu()` | Close the currently open submenu | — |
| `handle_click(mx, my)` | Handle a click, returning `(top-level index, optional item index)` | `Option<(usize, Option<usize>)>` |
| `get_menus()` / `get_menu_count()` | Get menu items / count | `&[MenuItem]` / `usize` |
| `render(render)` | Draw the bar and any open submenu | — |

## MenuItem API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(label)` | Create a normal item (`enabled` defaults to `true`) | `MenuItem` |
| `with_shortcut(shortcut)` | Set shortcut text (chainable) | `Self` |
| `with_submenu(items)` | Set submenu items (chainable) | `Self` |
| `set_checkbox()` | Mark as a checkbox item (chainable) | `Self` |
| `set_radio()` | Mark as a radio item (chainable) | `Self` |
| `set_separator()` | Create a separator item (static) | `MenuItem` |

### `MenuItem` fields

| Field | Description | Type |
|-------|-------------|------|
| `label` | Display text | `String` |
| `item_type` | Item type | `MenuItemType` |
| `enabled` | Whether enabled (disabled is grey) | `bool` |
| `checked` | Checked state (checkbox / radio) | `bool` |
| `shortcut` | Shortcut text | `Option<String>` |
| `submenu` | Submenu items | `Option<Vec<MenuItem>>` |

`MenuItemType`: `Normal` / `Checkbox` / `Radio` / `Separator`.

::: warning
- Top-level menu width is estimated as `label character count * 10 + 20`; submenu panels are fixed
  at 150 wide with 25px item height.
- Separator items are not clickable and have no text.
- Checkbox / radio `checked` state must be toggled by business code and then redrawn.
:::

## Related components

- [Tree](tree.md)
- [ToolBar](tool_bar.md)
- [Dropdown](dropdown.md)
- [ContextMenu](context_menu.md)
