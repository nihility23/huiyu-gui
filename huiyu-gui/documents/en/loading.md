# Loading

## Overview

Loading is a placeholder indicator shown while block content is being fetched, so users do not
think the page is unresponsive.

## Code examples

### Basic usage

```qml
Loading {
    width: 60px
    height: 50px
    size: medium
    show-text: false
}
```

### With text

```qml
Loading {
    width: 120px
    height: 60px
    size: large
    text: "Loading..."
    show-text: true
    color: #4c8bf5
}
```

### Background colour

```qml
Loading {
    width: 80px
    height: 80px
    size: large
    show-text: false
    background-color: #e8f3ff
}
```

`background-color` accepts a solid colour or a `linear-gradient` gradient (quote gradient
values). When omitted or set to `transparent`, the Loading draws no background of its own — it
visually shows the parent's background (the previous frame's rotating arc is erased with the
inherited parent colour), so placing it in a dark container does not paint a light theme block:

```qml
VLayout {
    width: 200px
    height: 100px
    background-color: #303133
    Loading { width: 60px height: 60px size: medium show-text: false }
}
```

## Loading Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `size` | Indicator size | string | small / medium / large | medium |
| `text` | Loading text | string | — | — |
| `show-text` | Whether to show the loading text | boolean | true / false | — |
| `color` | Indicator colour | string | colour value | theme |
| `background-color` | Background colour | string | colour value / linear-gradient (quote it) / transparent | shows parent background |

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
| `if / else-if / else` | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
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

- [Progress](progress.md)
- [Notification](notification.md)
