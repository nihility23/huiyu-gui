# Progress

## Overview

Progress shows the completion ratio of an operation, with linear direction, status colours and an
indeterminate animation.

## Code examples

### Basic usage

```qml
Progress { width: 200px height: 20px value: 60 min: 0 max: 100 show-percentage: true }
```

### Status types

`status` selects the colour semantics.

```qml
Progress { value: 100 status: success }
Progress { value: 70  status: warning }
Progress { value: 40  status: error }
```

### Indeterminate progress

When the total is unknown, enable `indeterminate` for a looping animation.

```qml
Progress { width: 200px indeterminate: true }
```

### Vertical orientation and custom colours

```qml
Progress {
    width: 20px height: 160px
    orientation: vertical
    value: 45
    fill-color: #4c8bf5
    track-color: #33333a
    bar-thickness: 12
}
```

## Progress Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `value` | Current value | number | — | 0 |
| `min` | Minimum value | number | — | 0 |
| `max` | Maximum value | number | — | 100 |
| `status` | Status colour semantics | string | default / success / warning / error | default |
| `show-percentage` | Show the percentage text | boolean | true / false | false |
| `indeterminate` | Indeterminate looping animation | boolean | true / false | false |
| `orientation` | Direction | string | horizontal / vertical | horizontal |
| `fill-color` | Filled bar colour | string | colour value | primary |
| `track-color` | Track (background) colour | string | colour value | theme |
| `bar-thickness` | Bar thickness | number (px) | — | — |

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

- [Loading](loading.md)
- [Slider](slider.md)
