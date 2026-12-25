# Mask

## Overview

Mask is an overlay that dims the content beneath it, optionally with a spotlight cut-out. It can
close on click and is commonly used for onboarding guides and confirmations.

## Code examples

### Semi-transparent dim layer

```qml
BoxLayout {
    width: match_parent height: match_parent
    Label { text: "Content" width: match_parent height: match_parent }
    Mask { visible: {{mask_on}} background-color: #0000008C close-on-click: true }
}
```

### Spotlight cut-out

```qml
Mask { visible: {{guide_on}} background-color: #0000008C
       radius: 12 close-on-click: true
       Label { text: "Start here" color: #ffffff width: 200px height: 40px align: center } }
```

### Show / hide at runtime

```rust
global_api::set_widget_attr(mask_id, "visible", "true");
```

## Mask Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `id` | Mask identifier | string | — | empty |
| `color` / `background-color` | Mask colour incl. alpha (`#RRGGBBAA`) | string | colour value | `#0000008C` (rgba(0,0,0,140)) |
| `radius` | Mask corner radius | number (px) | — | 0 |
| `close-on-click` | Hide itself when clicked | bool | true / false | false |
| `visible` | Whether shown; when false it neither draws nor intercepts clicks | bool | true / false | true |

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

- [Dialog](dialog.md)
- [Popup](popup.md)
