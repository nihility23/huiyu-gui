# Border

## Overview

Borders draw lines around a widget. Combined with corner radii they build common visuals such as
cards and input fields. Most widgets support borders through the universal attributes.

## Code examples

### `border` shorthand

`border` takes three values: `width style colour` (same as the CSS shorthand, no quotes needed).

```qml
Label {
    text: "Card"
    width: 200px
    height: 80px
    border: 1px solid #50505a
    border-radius: 8px
    background-color: #323237
}
```

### Individual attributes

You can also control width and colour separately with `border-width` / `border-color`, and corners
with `border-radius`.

```qml
Button {
    text: "Rounded"
    border-width: 2px
    border-color: #4c8bf5
    border-radius: 6px
}
```

## Universal border attributes

| Attribute | Description | Type | Values | Default |
| `border` | Border shorthand | — | `width style colour` (e.g. `1px solid #888888`) | — |
| `border-width` | Border width | number (px) | — | — |
| `border-color` | Border colour | string | colour value (see [Colour](color.md)) | — |
| `border-radius` | Corner radius | number (px) | — | 0 |

::: tip Notes
- The only line style currently supported is `solid`. Divider additionally offers `dashed` /
  `dotted`, see [Divider](divider.md).
- Colours accept `#rrggbb`, `#rrggbbaa` and English colour names — see [Colour](color.md).
- `border-color` also accepts a CSS-style **linear gradient** `linear-gradient(...)`. In `.ui`
  the whole value **must be double-quoted**, e.g.
  `border-color: "linear-gradient(to right, #30cfd0, #330867)"`. Syntax, directions and colour
  stops are documented in [Colour](color.md).
- `border-radius` works on Button / Label / Input / Image and layout containers alike.
:::

## See also

- [Colour](color.md)
- [Divider](divider.md)
- [Container](container.md)
