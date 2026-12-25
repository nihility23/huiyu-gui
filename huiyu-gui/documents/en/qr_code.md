# QR code

## Overview

QrCode encodes text into a QR code and draws it in the widget area. It supports error-correction
level, a quiet zone and foreground / background colours, and can be declared directly in `.ui`.

## Code examples

### Basic usage

```qml
QrCode {
    width: 160px
    height: 160px
    data: "https://example.com"
}
```

### Custom error-correction level and colours

```qml
QrCode {
    width: 200px
    height: 200px
    data: {{qr_text}}          # {{}} binding; field changes re-encode automatically
    level: "H"                 # L / M / Q / H
    quiet-zone: 4              # blank modules around the code
    color: #1a1a1a             # foreground (dot) colour
    background-color: #ffffff  # background colour
}
```

## QrCode Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `data` | Content to encode (falls back to `value` / `text`) | string | — | `""` |
| `level` | Error-correction level (alias `ec-level`) | string | L / M / Q / H | `M` |
| `quiet-zone` | Blank modules on all sides (aliases `margin` / `quiet_zone`) | number | — | `4` |
| `color` | Foreground (dot) colour (alias `foreground-color`) | string | colour value | black `#000000` |
| `background-color` | Background colour | string | colour value | white `#ffffff` |

> `data` is set **last** during construction so encoding uses the final `level` and colours.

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
| `Case / When / Else` | Component-form conditional branches, desugared into hidden at parse time | expression | — |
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

## QrCode Events

QrCode dispatches no DSL events; content updates go through `{{}}` bindings or runtime
`set_widget_attr(widget_id, "data", "...")`, which trigger re-encoding and redraw.

::: warning Notes
- Content length must match the chosen error-correction level; if encoding fails (or `data` is
  empty), only the background is drawn.
- The code is scaled proportionally to `min(width, height)` and centred, keeping the `quiet-zone`
  blank margin for scannability.
- Use high-contrast `color` / `background-color` combinations to keep the code scannable.
:::

## See also

- [Barcode](barcode.md)
- [Image](image.md)
