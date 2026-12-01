# PathLayout

## Overview

PathLayout is a **container widget**: you declare a path (SVG path or a preset shape) and its direct
children are **sampled by arc length** along the path — each child's **centre** lands on the sample
point (rather than the usual top-left alignment). Ideal for arc-shaped menus, ring scales, curved
timelines and other unconventional layouts.

Path parsing shares the geometry module (arc-length parameterised sampling) with
[PathAnimation](path_animation.md).

## Code examples

```qml
VLayout {
    # Five buttons evenly spaced on a semicircle
    PathLayout {
        width: 620px height: 240px
        path: "M 40,200 A 260,260 0 0 1 560,200"
        distribute: "uniform"
        offset: 0

        Button { text: "Home"  width: 72px height: 32px }
        Button { text: "Data"  width: 72px height: 32px }
        Button { text: "Report" width: 72px height: 32px }
        Button { text: "Settings" width: 72px height: 32px }
        Button { text: "Help"  width: 72px height: 32px }
    }

    # Straight-line preset with fixed spacing (spacing mode)
    PathLayout {
        width: match_parent height: 60px
        path-preset: "line(20,30,580,30)"
        distribute: "spacing"
        spacing: 90

        Label { text: "①" font-size: 20px }
        Label { text: "②" font-size: 20px }
        Label { text: "③" font-size: 20px }
    }
}
```

## PathLayout Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `path` | SVG path string (`M/L/C/Q/A/Z` etc.); coordinates are **local to the container's top-left** | string | — | — |
| `path-preset` | Preset shape (ignored when `path` is set) | string | `line(x1,y1,x2,y2)` / `arc(cx,cy,r,startDeg,endDeg)` / `ellipse(cx,cy,rx,ry,startDeg,endDeg)` | — |
| `distribute` | Distribution mode | string | `uniform` (even by count) / `spacing` (fixed gap) | uniform |
| `spacing` | Gap between adjacent sample points in `spacing` mode (px); ≤0 falls back to `total arc / child count` | number (px) | — | 0 |
| `offset` | Starting offset along the path (px) | number | — | 0 |
| `rotate-along` | Whether children rotate to follow the tangent | boolean | true / false | false |

When both path attributes are missing (or the preset string is invalid), it falls back to the
horizontal segment `M 0,0 L 100,0`.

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

- [Path animation](path_animation.md)
- [Container](container.md)
