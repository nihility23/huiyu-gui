# Link

## Overview

Link is a text-style hyperlink action that guides users to navigate or trigger something. Lighter
than a button and suited to inline text flow. It supports semantic types, underline toggle,
disabled state and automatic hover colour shift.

## Code examples

### Basic usage

`text` defines the link text; `@click` binds the click callback.

```qml
Link { text: "Learn more" width: 90px height: 32px @click: "on_link_click" }
```

```rust
#[callback]
async fn on_link_click(&mut self) { info!("[link] clicked"); }
```

### Semantic types

`type` selects the theme colour; on hover it shifts towards a brighter tone (`default` turns
primary blue on hover).

```qml
Link { text: "Default" type: "default" }
Link { text: "Primary" type: "primary" }
Link { text: "Success" type: "success" }
Link { text: "Info"    type: "info" }
Link { text: "Danger"  type: "danger" }
Link { text: "Warning" type: "warning" }
```

### Underline and disabled

`underline: false` hides the underline; `disabled: true` greys it out and makes it unclickable.

```qml
Link { text: "No underline" underline: false type: "primary" }
Link { text: "Disabled" disabled: true }
```

### Icon and custom colour

`icon` draws a glyph before the text; `color` overrides the text colour (higher priority than
`type`).

```qml
Link { text: "Edit" icon: "✎" type: "primary" }
Link { text: "Custom colour" color: "#ff5500" }
```

### External links (href / target)

With `href` set, clicking **automatically** opens the address using platform semantics — no
business callback needed (`@click` is still dispatched and can be layered):

| Platform | Behaviour |
|----------|-----------|
| Desktop | Opens `href` in the system **default browser** (`target` is ignored) |
| Web | Branches on `target`: empty / `_self` → navigate current page; `_blank` / named → `window.open` in a new tab (falls back to same-page if popup blocked) |
| Android / iOS | Not supported yet (safe no-op) |

```qml
Link { text: "Open site in a new tab" href: "https://gitee.com" target: "_blank" type: "primary" }
Link { text: "Open site in this tab"  href: "https://gitee.com" target: "_self" }
```

> Implementation: navigation goes through the core platform capability slot `BrowserOps` — Web
> injects a web-sys implementation, desktop uses a built-in fallback (explorer / open / xdg-open),
> mobile injects nothing and has no fallback.

## Link Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `text` | Link text | string | — | — |
| `type` | Semantic theme colour | string | default / primary / success / info / danger / warning | default |
| `underline` | Show underline | boolean | true / false | true |
| `disabled` | Disabled (grey, unclickable) | boolean | true / false | false |
| `icon` | Icon glyph before the text | string | — | — |
| `href` | Target address; when set, clicks open it automatically | string | — | — |
| `target` | Navigation mode like HTML `target` (with `href`): `_blank` new tab (Web only), empty / `_self` current page; desktop uses the default browser, mobile ignores it | string | _blank / _self / named | — |
| `color` | Explicit text colour, overrides `type` | string | colour value | — |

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

## Link Events

| Event | When | Callback |
|-------|------|----------|
| `@click` | Link clicked | `&Event` |

## See also

- [Button](button.md)
- [Text](label.md)
