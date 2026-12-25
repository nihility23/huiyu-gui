# Badge

## Overview

Badge wraps arbitrary content (icon, text, button, etc.) and displays a marker (number / text /
dot) on its **corner** (top-right by default), commonly used for message counts and unread
indicators. The implementation follows Element UI: the marker centre aligns with the content's
top-right corner, overflowing half a marker size up and right. Marker content, text/border colours,
corner and offset are all customisable.

Badge is a **container**: its child is created and rendered inside Badge (not in the global widget
registry), guaranteeing the layer order "content first, marker second".

## Code examples

### Basic usage

`value` is the marker content; a `Label` inside is the marked content.

```qml
Badge {
    width: 60px
    height: 36px
    value: "3"
    background-color: #1e1e23
    Label {
        text: "Inbox"
        width: match_parent
        height: match_parent
        h-align: center
        v-align: center
    }
}
```

### Maximum overflow

`max` is **optional**: when unset, numeric `value` is shown as-is (no automatic `99+` truncation).
Only when `max` is set and `value` is numeric and greater than `max` does it show `{max}+`
(below: value=128 > max=99 → `99+`).

```qml
Badge { value: "128" max: 99 Label { text: "Messages" } }
```

### Dot marker

`is-dot: true` shows an 8px solid dot and ignores `value`, for "presence only" scenarios.

```qml
Badge { is-dot: true Label { text: "Todo" } }
```

### Theme type

`type` sets the marker background: `primary` / `success` / `warning` / `error` / `info`
(default `error`, red). `error` shares the legacy alias `danger`; values are case-insensitive.

```qml
Badge { value: "5" type: success Label { text: "Done" } }
```

### Custom marker content

`value` can be any text (number / `"New"` / `"8 items"`) and `prefix` / `suffix` add decoration
on either side (`max` truncation applies only to the numeric `value` in the middle).

```qml
Badge { value: "8" prefix: "Total " suffix: " items" type: primary Label { text: "Records" } }
```

### Corner and offset

`corner` selects the anchor corner: `top-right` (default) / `top-left` / `bottom-right` /
`bottom-left`; `offset-x` / `offset-y` add pixel offsets on top (positive = right / down).

```qml
Badge { value: "1" corner: bottom-left offset-x: 4px Label { text: "Todo" } }
```

### Hide marker and zero value

`hidden: true` hides only the marker; the wrapped content still shows. `show-zero: true` hides the
marker when `value` is `0` (default `false` → `0` is still displayed). In either case the child
widget is unaffected.

```qml
Badge { value: "99" hidden: true Label { text: "Inbox" } }
Badge { value: "0" show-zero: true Label { text: "Inbox" } }
```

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

## Badge Events

Badge itself does not respond to clicks or dispatch events. Interaction events from the wrapped
child (e.g. a `Button`) are forwarded by Badge and dispatched under the **child's own id**.

::: warning Notes
- Marker visibility: `hidden` true → hidden; `is-dot` true → dot; `value` + `prefix` + `suffix` all
  empty → hidden; `show-zero` true and numeric `value` is 0 → hidden (default `show-zero` false
  still shows `0`).
- `max` is optional; when unset numbers are not truncated. When set, overflow applies only to
  `value` parseable as an integer; non-numeric values (e.g. `"New"`) are shown as-is with
  `prefix` / `suffix` still attached.
- `corner` defaults to `top-right`; other corners re-anchor the marker, with `offset-x` /
  `offset-y` applied on top.
- Attributes dynamically updatable via `{{}}`: `value`, `max`, `is-dot`, `hidden`, `show-zero`,
  `type`, `color`, `prefix`, `suffix`, `corner`, `offset-x`, `offset-y`, `text-color`,
  `border-color`, `border-width`, `font-size`.
- The marker overflows the child's rectangle (by about half a marker size up/right by default).
  Dirty-region clipping is automatically extended to the marker bounds so it is never cut off,
  including after container scrolling.
- Inside a ScrollView, the wrapped content and marker scroll **together**; the container only
  translates Badge itself, and Badge applies the same displacement to its internal child at render
  time, so text does not stay pinned.
:::

## Addressing the inner child by id

Badge's content child is built inside Badge and **not** in the main registry, but a written `id:`
can still be found by `global_api::with_widget_by_id` / `with_widget_by_id_in_view` /
`peek_widget_by_id`. Badge records the template's `id:` into `Widget::inner_dsl_entries` at build
time.

## See also

- [Image](image.md)
- [Button](button.md)
