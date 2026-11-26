# Universal attributes (all components)

> **Language:** [中文版](universal_attributes.md) · **English (this file)**
>
> This is the authoritative English reference for universal attributes. The source of truth is
> `UNIVERSAL_ATTRS` in [`huiyu-gui-core/src/catalog.rs`](../../huiyu-gui-core/src/catalog.rs) (48
> entries); the "Layout additions" section lists further attributes consumed generically by the
> layout engine but not registered in that constant.
>
> Universal attributes **can be written on any component**. They are consumed centrally by the
> layout engine / style parser / build-time directives, not by per-component factory arms. If a
> component declares an attribute of the same name (e.g. `Button.text`, `List.color`), the
> **component-specific semantics win**. Every registered attribute must have a real consumer —
> a value that nobody reads is "accepted but completely ineffective" (catalog gate ⑭).
>
> Event attributes (`@...`) are not part of this table. The full legal event set is in
> [ReadMe-en §6.1](../../ReadMe-en.md).

## Size, position and spacing

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `id` | DSL string identifier for imperative lookup (`global_api::with_widget_by_id`, etc.) | string | — | — |
| `name` | Component name (hierarchy / automation lookup) | string | — | — |
| `x` / `y` | Absolute coordinates (box / absolute layouts; overlays may override via `position`) | number (px) | — | 0 |
| `width` / `height` | Size: `px`, `50%`, `match_parent` or `wrap_content` (see [§4.1](../../ReadMe-en.md)) | number / string | see description | — |
| `weight` | Relative share of leftover layout space; mutually exclusive with `justify-content` | number | > 0 | — |
| `min-width` / `min-height` | Minimum size | number (px) | — | 0 |
| `max-width` / `max-height` | Maximum size | number (px) | — | — |
| `margin` | Outer margin | number (px) | 1–4 value shorthand | 0 |
| `padding` | Inner padding (containers; inert if any `padding-*` side is declared) | number (px) | 1–4 value shorthand | 0 |
| `space` | Gap between adjacent children in layout containers (line gap: `line-spacing`) | number (px) | — | 0 |
| `gap` | Synonym of `space` (consumed by some containers / flowing content) | number (px) | — | 0 |

## Visibility, state and build-time directives

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `visible` | Visibility (instance retained, drawing toggled only) | boolean | true / false | true |
| `hidden` | Universal visibility bit: not rendered, no layout space, no widget built, no interaction, and **cascades** to the whole subtree; difference from `visible` see [container.md](container.md) | boolean | true / false | false |
| `enabled` | Whether interaction is enabled | boolean | true / false | true |
| `disabled` | Inverse of `enabled` | boolean | true / false | false |
| `opacity` | Render opacity: ≤1 fraction, `0..255` byte, or `"50%"`. **Cascades** to the subtree; host-internal children apply independently. `0` still occupies space and stays clickable. See [container.md](container.md) | number / string | `0..1` / `0..255` / `"50%"` | 1 |
| `if` / `else-if` / `else` | Sugar for mutually exclusive sibling visibility, folded into per-branch `hidden` expressions at build time; no factory arm is built | expression | boolean expression | — |

## Colours, fonts and borders

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `background` / `background-color` | Background colour / gradient (quote gradient values) | string | `#rrggbb` / `#rrggbbaa` / colour keyword / `"linear-gradient(...)"` | theme |
| `color` | Foreground / text colour | string | colour / gradient | theme |
| `font-size` | Font size | number (px) | — | theme |
| `font-family` | Font family | string | — | theme |
| `font-weight` | Font weight | string | thin / light / normal / medium / bold | normal |
| `line-height` | Line height | number | — | — |
| `border` | Border shorthand (width + style + colour) | string | `"1px solid #888888"` | — |
| `border-width` | Border width | number (px) | — | — |
| `border-color` | Border colour, solid or gradient (quote gradient values) | string | colour / gradient | — |
| `border-radius` | Corner radius | number (px) | — | 0 |
| `box-shadow` | Shadow (stacked rounded rectangles; `px` optional on numbers, `#rrggbb` / `rgba(...)` colours) | string | `"x y [blur] [spread] [colour]"` | none |

## Alignment, distribution and drag & drop

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `align` / `gravity` | Two-axis shorthand for `h-align` + `v-align` (synonyms); per-axis fallback "child explicit > child shorthand > container explicit > container shorthand > left/top". Composite values work bare or quoted (`left\|bottom` = `"left\|bottom"`) | string | left / right / top / bottom / center / center_horizontal / center_vertical / composites | undeclared |
| `h-align` / `v-align` | Cross-axis placement and content alignment (also consumed by the nine self-drawn containers; exclusions see [container.md](container.md)); **no** `start` / `end` / `stretch` ladder | string | h: left / center / right; v: top / center / bottom | h: left, v: top |
| `justify-content` | **Main-axis** leftover-space distribution; mutually exclusive with `weight`; degenerates when the container is `wrap_content` or a child is `match_parent` | string | start / end / center / space-between / space-around / space-evenly | start |
| `flex-wrap` | Wrap when the main axis overflows; falls back to a single line when omitted / <2 children / unbounded main axis / a child has weight or match_parent | boolean | true / false | false |
| `line-spacing` | Gap between rows (columns in `VLayout`); falls back to `space` / `gap` | number (px) | — | fallback space/gap |
| `draggable` | Whether dragging is allowed | boolean | true / false | false |
| `drop-target` | Whether the widget acts as a drop target | boolean | true / false | false |

## Text overflow

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `elide` | Ellipsis direction when text overflows (consumed by Label / Text / Button / Tab / Table / List) | string | start / middle / end / none | none |
| `max-lines` | Maximum line count, `0` = unlimited; with `>0` the last line gets `…` per `elide` | number | ≥ 0 | 0 |

## Focus, accessibility and build-time directives

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `focusable` | Opt in / out of the Tab focus chain (consumer: `collect_focus_walk`) | boolean | true / false | per component |
| `tab-index` | Focus order overriding tree order (consumer: `collect_focus_walk`) | number | ≥ 0 | — |
| `accessible-name` | Accessibility name (consumer: `build_a11y_nodes`) | string | — | — |
| `accessible-role` | Accessibility role | string | — | — |
| `accessible-hidden` | Hide from the accessibility tree | boolean | true / false | false |
| `action` | Declarative action reference key (consumer: `widget_factory::apply_actions_rec`, value = action id) | string | — | — |
| `stop-propagation` | Bubble blocking (folded into the registry at build time; `true` / `all` or an event-name list) | boolean / string | true / all / event names | — |
| `layer-dock` | Persistent-layer handle: target layer `ui_name`, consumed by the registry, not forwarded to the component | string | layer name | — |
| `layer-strip` | Persistent-layer strip handle (same as above) | string | layer name | — |

## Layout additions (consumed generically but not in `UNIVERSAL_ATTRS`)

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `padding-left` / `padding-top` / `padding-right` / `padding-bottom` | Per-side padding, overrides the `padding` shorthand (see [container.md](container.md)) | number (px) | 0 |
| `flex-wrap` | See above (registered separately in some tag attribute tables; identical semantics) | boolean | false |
| `line-spacing` | See above (registered separately in some tag attribute tables; identical semantics) | number (px) | fallback space/gap |
| `box-shadow` | See above (registered separately in some tag attribute tables; identical semantics) | string | none |

> The only difference between these additions and `UNIVERSAL_ATTRS` is **where they are registered**:
> the former come from per-tag attribute tables + the layout engine, the latter from the generic
> channel. Both are available on every component.

## Common events (`@` prefix)

Events are not attributes. Syntax: `@event: "callback"` (or a binding expression). Common ones:
`@click`, `@input`, `@change`, `@confirm`, `@mouseenter`, `@mouseleave`, `@mousedown`, `@mouseup`,
`@keydown`, `@keyup`, `@focus`, `@blur`, `@dragstart`, `@drop`. The full legal event set is in
[ReadMe-en §6.1](../../ReadMe-en.md); recommended events per component are at the end of each
component page (`XXX Events`).
