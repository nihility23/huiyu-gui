# SpriteAnimation

## Overview

SpriteAnimation plays frame-based animation either from a sprite sheet sliced into a grid or from a
sequence of individual images.

## Code examples

### Sprite sheet mode

```qml
SpriteAnimation {
    width: 96px height: 96px
    src: "assets/image/sprite.png"
    columns: 4 rows: 4
    fps: 12 loop: true auto-play: true
}
```

### Frame image sequence

```qml
SpriteAnimation {
    width: 96px height: 96px
    frame-paths: "assets/image/f1.png,assets/image/f2.png,assets/image/f3.png"
    fps: 8 loop: true
}
```

## SpriteAnimation Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `src` | Sprite sheet path (grid-slicing mode) | string | image path | none |
| `columns` / `cols` | Horizontal frame count | number | — | 1 |
| `rows` | Vertical frame count | number | — | 1 |
| `total-frames` / `frames` | Total frames (default `columns × rows`) | number | — | columns*rows |
| `frame-paths` | Per-frame image paths (comma separated) | string | — | empty |
| `fps` | Frames per second | number | — | 12 |
| `loop` | Whether to loop | boolean | true / false | true |
| `auto-play` | Start automatically after creation | boolean | true / false | true |
| `flip-horizontal` | Flip horizontally | boolean | true / false | false |
| `flip-vertical` | Flip vertically | boolean | true / false | false |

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

- [Frame animation](frame_animation.md)
- [Property animation](property_animation.md)
