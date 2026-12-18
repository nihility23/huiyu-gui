# Colour

## Overview

Huiyu GUI uses a unified **Theme** system for default colours and fonts across all widgets. Three
presets ship with the framework: Light, Gray and DarkGray (default). When a widget does not set a
colour explicitly, the value comes from the current theme.

## Colour literal formats

`.ui` colour attributes accept the following forms:

| Form | Description | Example |
|------|-------------|---------|
| `#rrggbb` | Hexadecimal RGB | `#4c8bf5` |
| `#rrggbbaa` | Hexadecimal RGBA (with alpha) | `#4c8bf580` |
| Colour keyword | Built-in English colour name | `red` / `green` / `blue` / `white` / `black` / `yellow` / `cyan` / `magenta` / `orange` / `purple` / `pink` / `gray` / `lightgray` / `darkgray` / `brown` / `transparent` |

```qml
Button { background-color: #4c8bf5 }
Label  { color: white }
Divider{ color: #66667080 }
```

## Gradients (linear-gradient)

`background-color` and `border-color` accept CSS-style **linear gradients** `linear-gradient(...)`.
The gradient is natively drawn by the render backend over the shape's bounding box, for both fill
and stroke.

> ⚠️ In `.ui` DSL the gradient value **must be wrapped in double quotes** — the lexer treats `,` and
> `;` as separators and does not understand parentheses. Quoting makes the whole string one
> attribute value.

### Syntax

```
linear-gradient(<direction>, <stop1> [<pos1>%], <stop2> [<pos2>%], ...)
```

| Part | Description | Values |
|------|-------------|--------|
| Direction | Gradient direction | 8 keywords: `to right` / `to left` / `to top` / `to bottom` / `to top left` / `to top right` / `to bottom left` / `to bottom right`; or an angle `Ndeg` (e.g. `45deg`, `90deg`) |
| Colour stop | Colour plus optional position | Colour as above (`#rrggbb` / `#rrggbbaa` / named), optionally followed by `position%` (e.g. `#30cfd0 20%`); **at least 2 stops**; omitted positions are distributed evenly |

```qml
Button { background-color: "linear-gradient(to right, #30cfd0, #330867)" }
Label  { background-color: "linear-gradient(45deg, #a1c4fd, #c2e9fb)" }
Input  { border-color: "linear-gradient(to bottom, #6496fa, #ec6fed)" border-width: 2 }
```

::: tip Scope
- Gradients currently apply only to `background-color` and `border-color`.
- Text colour `color` **does not** accept gradients (glyphs are rasterised as a single colour; a
  mask-fill path would be needed). Writing `linear-gradient(...)` in `color` is no longer silent:
  parsing emits one unified degradation warning suggesting a solid colour. Use gradients only in
  `background-color` / `border-color`.
:::

## Core theme palette (default DarkGray theme)

| Semantic | Theme field | Value |
|----------|-------------|-------|
| Primary | `primary_color` | `#6496fa` |
| Text on primary | `on_primary_color` | `#ffffff` |
| Surface (cards / inputs / dropdowns) | `surface_color` | `#323237` |
| Text on surface | `on_surface_color` | `#dcdcdc` |
| Window / page background | `background_color` | `#26262a` |
| Text on background | `on_background_color` | `#dcdcdc` |
| Default border | `border_color` | `#50505a` |
| Focused border | `border_focused_color` | `#6496fa` |

## Switching themes (Rust)

```rust
use huiyu_gui_core::theme::{set_theme_by_type, ThemeType};

// Set the global theme at application startup
set_theme_by_type(ThemeType::Light);
```

You can also pass a custom theme instance via `set_theme(Theme { ... })` to override any field.

## Component semantic colours (excerpt)

| Widget | Concern | Theme fields |
|--------|---------|--------------|
| Button | normal / hover / pressed / disabled background | `button_bg_normal` / `button_bg_hover` / `button_bg_pressed` / `button_bg_disabled` |
| Input | placeholder / cursor / selection highlight | `input_placeholder_color` / `input_cursor_color` / `input_selection_color` |
| Select | dropdown background / option hover | `select_dropdown_bg` / `select_option_bg_hover` |
| List | item hover / selected / scrollbar | `list_item_bg_hover` / `list_item_bg_selected` / `list_scrollbar_color` |
| CheckBox | checked background / check mark | `checkbox_checked_bg` / `checkbox_check_mark_color` |
| Radio | selected dot | `radio_selected_dot` |

## See also

- [Border](border.md)
- [Button](button.md)
