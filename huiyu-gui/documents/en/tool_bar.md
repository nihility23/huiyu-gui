# ToolBar

## Overview

`ToolBar` is a horizontal row of equal-width icon / text buttons for shortcut actions. Each button
has a unique `id`, supports icon or text display, hover highlighting and disabled greying, and a
click returns the button's `id`.

::: tip
`ToolBar` supports both **DSL declaration** (`ToolBar` plus `ToolButton` children in `.ui`) and
manual construction through the **Rust API**.
:::

### DSL declaration (.ui)

```qml
ToolBar {
    width: 400px
    height: 36px
    ToolButton { label: "New" @click: "on_new" }
    ToolButton { label: "Save" icon: "\u{1F4BE}" @click: "on_save" }
}
```

> `icon` uses only the first character as the glyph. Button `id`s are assigned automatically by
> the DSL in appearance order starting at 0; `@click` names the corresponding handler.

## Code examples

### Constructing a toolbar

```rust
let mut bar = ToolBar::new(0.0, 40.0, 400.0, 36.0);
bar.add_button("New", 1);
bar.add_button_with_icon("Save", '💾', 2);
bar.add_button_with_icon("Print", '🖨', 3);
```

### Handling clicks and hover

```rust
if let Some(id) = bar.handle_click(mx, my) {
    match id {
        1 => { /* new */ }
        2 => { /* save */ }
        _ => {}
    }
}
bar.handle_hover(mx, my);   // update hover state
```

### Disabling a button

```rust
if let Some(btn) = bar.buttons.iter_mut().find(|b| b.id == 3) {
    btn.set_enabled(false);
}
```

## ToolBar attributes (DSL)

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `width` / `height` | Size | — | width at least 200 / height 40 |

### `ToolButton` child

| Attribute | Description | Type |
|-----------|-------------|------|
| `label` | Text label | string |
| `icon` | Icon character (first character only) | string |
| `@click` | Click handler name | string |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions. Events are listed
> in the `Events` section of each component document and in
> [ReadMe-en §6.1](../../../ReadMe-en.md).

## ToolBar API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(x, y, width, height)` | Create a toolbar (button width 40, gap 5) | `ToolBar` |
| `add_button(label, id)` | Append a text button | — |
| `add_button_with_icon(label, icon, id)` | Append a button with an icon | — |
| `handle_click(mx, my)` | Return the hit button's `id`, otherwise `None` | `Option<usize>` |
| `handle_hover(mx, my)` | Update every button's hover state | — |
| `render(render)` | Draw the toolbar | — |

## ToolBarButton API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(label, id)` | Create a button (enabled by default) | `ToolBarButton` |
| `with_icon(icon)` | Set the icon character (chainable) | `Self` |
| `set_enabled(enabled)` | Enable / disable | — |

### `ToolBarButton` fields

| Field | Description | Type |
|-------|-------------|------|
| `label` | Text label | `String` |
| `icon` | Icon character (shown in preference to text when present) | `Option<char>` |
| `id` | Unique button id (returned on click) | `usize` |
| `is_enabled` | Whether enabled (disabled is greyed) | `bool` |
| `is_hovered` / `is_pressed` | Hover / pressed state | `bool` |

::: warning
- When `icon` is present the icon character is shown; otherwise `label` text is shown.
- When hovered and enabled, the button background highlights and gets a blue border; when
  disabled, text is grey and hover highlighting is ignored.
:::

## Related components

- [Button](button.md)
- [MenuBar](menu_bar.md)
