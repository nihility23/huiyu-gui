# Carousel

## Overview

Carousel cycles through several content items like a slideshow, with left/right arrows, bottom
indicator dots, a page number and autoplay. It implements `Widget` and can be declared with the
`Carousel` tag in `.ui`; each page is a `CarouselItem`, holding either **plain text** or an **image**
(with `image` / `src`, which fills the carousel area and overlays the text as a title).

## Code examples

### Basic carousel

```qml
Carousel {
    width: 400px height: 240px
    CarouselItem { content: "First slide" }
    CarouselItem { content: "Second slide" }
    CarouselItem { content: "Third slide" }
}
```

### Autoplay

`autoplay: true` enables automatic cycling; `interval` is the dwell time per page in milliseconds
(default 3000).

```qml
Carousel {
    width: 400px height: 240px
    autoplay: true interval: 2000
    CarouselItem { text: "Banner A" }
    CarouselItem { text: "Banner B" }
}
```

### Image carousel

Giving a `CarouselItem` an `image` (or `src`) makes it an image slide: the image fills the area with
**Cover** fit (scale proportionally, crop overflow), `text` overlays the bottom-left as a title,
and the page number is at the bottom-right. Path resolution matches the `Image` widget.

```qml
Carousel {
    width: 420px height: 220px
    autoplay: true interval: 2000
    CarouselItem { text: "Landscape A" image: "assets/image/a.jpg" }
    CarouselItem { text: "Icon B" image: "assets/image/b.png" }
}
```

## Carousel Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `autoplay` | Automatic cycling | boolean | true / false | false |
| `interval` | Autoplay interval (ms) | number | — | 3000 |

### CarouselItem Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `content` | Page text (alias of `text`) | string | — | `""` |
| `text` | Same as `content`; overlay title for image slides | string | — | `""` |
| `image` | Image path; when set the page becomes an image slide (Cover fill) | string | — | none |
| `src` | Same as `image` | string | — | none |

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

## Carousel Events

| Event | When | Value |
|-------|------|-------|
| `@change` | Current page changes | New page index |

## See also

- [Tab](tab.md)
- [Image](image.md)
