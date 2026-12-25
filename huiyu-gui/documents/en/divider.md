# Divider

## Overview

Divider draws a line to separate content. It can be horizontal or vertical and supports solid,
dashed and dotted line styles.

## Code examples

### Horizontal divider

```qml
Divider { width: match_parent height: 20px orientation: horizontal style: solid }
```

### Vertical divider

```qml
HLayout {
    height: 40px
    Label { text: "Left" }
    Divider { width: 20px height: 20px orientation: vertical style: dashed }
    Label { text: "Right" }
}
```

### Divider with text

The text's horizontal midline sits on the line (glyphs straddle it), with an 8px gap on each side.
Use `font-size` for size and `text-color` for colour (independent of the line's `color`).

```qml
Divider {
    width: match_parent height: 32px
    text: "Section Title" style: dotted
    color: #666670 thickness: 1
    font-size: 16px text-color: #409eff
}
```

### Line style, thickness and colour

`style` is `solid` / `dashed` / `dotted`; all three honour `thickness` and `color`. `thickness`
is drawn in whole pixels — values below 1px are drawn as 1px (rounding to 0 would make the line
disappear).

```qml
Divider { width: match_parent height: 12px style: solid  thickness: 1px color: #c0c4cc }
Divider { width: match_parent height: 12px style: solid  thickness: 2px color: #909399 }
Divider { width: match_parent height: 16px style: solid  thickness: 4px color: #409eff }
Divider { width: match_parent height: 12px style: dashed thickness: 2px color: #e6a23c }
Divider { width: match_parent height: 16px style: dotted thickness: 3px color: #67c23a }
```

### Text position: left / centre / right

Text is centred by default (`text-align: center`). With `left` / `right`, `text-offset` is the
distance from the near end (start for left, end for right); it has no effect when centred.

```qml
Divider { width: match_parent text: "Left"   text-align: left   text-offset: 24px }
Divider { width: match_parent text: "Centre" text-align: center }
Divider { width: match_parent text: "Right"  text-align: right  text-offset: 24px }
```

## Divider Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `orientation` | Direction | string | horizontal / vertical | horizontal |
| `style` | Line style | string | solid / dashed / dotted | solid |
| `text` | Divider text | string | — | — |
| `text-align` | Text horizontal position | string | left / center / right | center |
| `text-offset` | Distance from the near end (left=start / right=end; ignored when centered) | number (px) | — | 0 |
| `font-size` | Text size | number (px) | — | 12 |
| `text-color` | Text colour (independent of line `color`) | string | colour value | #a0a0aa |
| `color` | Line colour | string | colour value | #50505a |
| `thickness` | Line width (whole pixels; <1px drawn as 1px) | number (px) | — | 1 |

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

## See also

- [Border](border.md)
- [Container](container.md)
