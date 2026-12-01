# Universal attributes (all components)

> **Language:** [中文版](universal_attributes.md) · **English (this file)**
>
> This is the authoritative English reference for universal attributes, including the attributes
> added in later rounds and their settled usage. Every section ships a short `.ui` snippet.
> The source of truth is `UNIVERSAL_ATTRS` in
> [`huiyu-gui-core/src/catalog.rs`](../../huiyu-gui-core/src/catalog.rs) (48 entries).
>
> **Layout attributes moved to their own page** → [layout.md](layout.md) (Chinese): sizes, spacing,
> alignment, main-axis distribution, wrapping, in-flow offsets and overlay placement.
>
> Universal attributes **can be written on any component**. They are consumed centrally by the
> layout engine / style parser / build-time directives, not by per-component factory arms. If a
> component declares an attribute of the same name (e.g. `Button.text`, `List.color`), the
> **component-specific semantics win**. Every registered attribute must have a real consumer —
> a value that nobody reads is "accepted but completely ineffective" (catalog gate ⑭).
>
> Event attributes (`@...`) are not part of this table. The full legal event set is in
> [ReadMe-en §6.1](../../ReadMe-en.md).

## New attributes at a glance

| Attribute / syntax | Scope | Key point | Details |
|--------------------|-------|-----------|---------|
| `letter-spacing` | universal | Currently consumed by `Label`; render width and `wrap_content` agree | [Text](#text) |
| `src` = `.svg` | `Image` / `Icon` | SVG rasterised directly (resvg); `Button.icon` / `Input.prefix-icon` too | [Image & Icon](#image--icon-specific-attributes) |
| `tint` | `Image` / `Icon` | One source image, any colour, per-pixel alpha preserved; bindable | [Image & Icon](#image--icon-specific-attributes) |
| `rotate` | `Image` / `Icon` | Static rotation (degrees), CPU raster; visual only, layout box and hit area unchanged | [Image & Icon](#image--icon-specific-attributes) |
| `fit` | `Image` / `Icon` | Fit mode; `Icon` defaults to `contain` | [Image & Icon](#image--icon-specific-attributes) |
| `box-shadow` | containers + `Image` / `Icon` | May be written directly on `Image`; larger blur = coarser steps, keep ≤ 18px | [Colours & background](#colours-and-background) |
| `:hover { ... }` | pseudo-class | Input requires **quoted** colour literals; Button accepts both forms | [The hover pseudo-class](#the-hover-pseudo-class) |
| `x` / `y` (in-flow) | layout | Relative offset from the computed slot, does not advance the flow | [layout.md](layout.md) |
| `h-align` / `v-align` / `justify-content` | layout | The two axes read different attributes: vertical centring in `VLayout` needs `justify-content` | [layout.md](layout.md) |
| `if` / `else-if` / `else` | universal | Conditional rendering, folded into per-branch `hidden` at build time | [Visibility & state](#visibility-and-state) |
| `border-style` | **removed** | Dead registration with zero consumers — do not use | — |

---

## Identity and build-time directives

| Attribute | Description | Type | Consumer |
|-----------|-------------|------|----------|
| `id` | DSL identifier for imperative lookup (`global_api::with_widget_by_id`, etc.) | string | registry |
| `name` | Component name (hierarchy / automation lookup) | string | registry |
| `if` / `else-if` / `else` | Mutually exclusive sibling branches; the first match is built, the rest are not instantiated | expression | `transform_conditional_branches` → `hidden` |
| `action` | Declarative action reference key (value = action id) | string | `widget_factory::apply_actions_rec` |
| `stop-propagation` | Bubble blocking: `true` / `all` or an event-name list | boolean / string | build-time registry |
| `layer-dock` / `layer-strip` | Persistent-layer handles, value = target layer `ui_name` | string | registry, not forwarded |

```text
Icon  { if: {{locked}} src: "assets/image/icons/lock.svg" tint: #9A9AA6 width: 16px height: 16px }
Label { else-if: {{streak >= 7}} text: "7-day streak" width: wrap_content height: 20px }
Label { else: text: {{today_tip}} width: wrap_content height: 20px }
```

## Visibility and state

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `visible` | Visibility (instance retained, drawing toggled only) | boolean | true |
| `hidden` | Not rendered, no layout space, no widget built, no interaction; **cascades** to the subtree. See [container.md](container.md) | boolean | false |
| `enabled` / `disabled` | Whether interaction is enabled (inverses) | boolean | true / false |
| `opacity` | Render opacity: ≤1 fraction, `0..255` byte, or `"50%"`. **Multiplies down the parent chain**; `0` still occupies space and stays clickable | number / string | 1 |

```text
VLayout { opacity: 0.5 width: match_parent height: wrap_content
    Label { text: "Faded" opacity: 0.5 width: wrap_content height: 24px } }

# Hover changes: use VisualState + VisualStateTransition, not :hover { opacity }
Button { text: {{btn_text}} width: 120px height: 40px
         VisualState { name: "dim" when: {{finished}} opacity: 0.35 }
         VisualStateTransition { property: "opacity" duration: 400 easing: "ease-in-out" } }
```

## Colours and background

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `background` / `background-color` | Background colour / gradient (**quote gradient values**) | string | theme |
| `color` | Foreground / text colour (gradients accepted too) | string | theme |
| `box-shadow` | Stacked rounded rectangles approximating a Gaussian; `px` optional, `#rrggbb` / `rgba(...)` accepted. Registered on containers and on `Image` / `Icon` | string | none |

Gradient syntax: `linear-gradient(dir, colorA [pos], colorB [pos], …)`. Directions:
`to right/left/bottom/top`, corners (`to bottom right`, either word order), or `Ndeg`
(`0deg` = up, clockwise). Quote the whole value in `.ui` — the lexer splits on `,` / `;` and
does not understand parentheses.

Colour formats: ordinary colour attributes accept `#rrggbb`, `#rrggbbaa`, named colours and
`transparent`; there is no `rgba()` function there (use 8-digit hex). The `box-shadow` colour
segment uses its own parser and does accept `rgba(...)`.

```text
Label { text: "English" color: #ffffff
        background-color: "linear-gradient(135deg, #5B8FF9, #8B7BE8)"
        width: 160px height: 48px border-radius: 12px }

VLayout { width: 420px height: wrap_content background-color: #ffffff border-radius: 22px
          box-shadow: 0px 6px 18px #5a2c051f }
```

**Two hard constraints**

1. A **gradient ancestor breaks `Label` background inheritance**: the inherited background falls
   back to theme white, so white text sits on a white patch. Writing `transparent` changes
   nothing — any gradient ancestor breaks the chain. Use a solid colour for the header, put the
   gradient directly on the text widget, or give children a solid background matching the first
   gradient stop.

```text
# ✅ solid header, child Label inherits the colour
VLayout { background-color: #FF7A29 border-radius: 22px padding: 22px
          Label { text: "Brand" color: #ffffff width: match_parent h-align: center } }

# ❌ gradient header ⇒ every Label paints its own white patch
VLayout { background-color: "linear-gradient(135deg, #FF9A4D, #FF7A29)"
          Label { text: "Brand" color: #ffffff } }
```

2. `box-shadow` blur and step width are linearly related: layers =
   `round(blur / 2)` clamped to **2..6** (`blur ≤ 0.5` → 1 hard-edge layer), spacing between
   layers = `blur / layers`. `blur: 40px` gives 6 × 6.7px steps (visible rings);
   `18px` gives 6 × 3px (imperceptible). For a softer glow lower the alpha and raise the offset,
   or stack two small-blur shadows instead of one large blur.

```text
VLayout { box-shadow: 0px 16px 40px #3d3d7a33 }   # ❌ visible steps
VLayout { box-shadow: 0px 4px 10px #5a2c0514 }    # ✅ inner: shape
VLayout { box-shadow: 0px 10px 16px #5a2c0510 }   # ✅ outer: soft glow
```

## Text

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `font-size` / `font-family` / `font-weight` | Size / family / weight (thin / light / normal / medium / bold) | number / string | theme |
| `line-height` | Line height in **pixels**; omitted = `font-size + 4` | number | — |
| `letter-spacing` | Pixel letter spacing. Currently consumed by `Label`: per-character advance and `wrap_content` width agree, so centring/right alignment stay correct. Other components register it but do not change glyphs | number (px) | 0 |
| `elide` | Ellipsis direction: start / middle / end / none (Label / Text / Button / Tab / Table / List) | string | none |
| `max-lines` | Maximum lines; `0` = unlimited, `>0` adds `…` per `elide` on the last line | number | 0 |

```text
Label { text: "Weekly report" font-size: 22px font-weight: bold line-height: 30px
        width: match_parent height: 30px color: #303133 }

Label { text: "Weekly report" letter-spacing: 2px font-size: 18px align: center
        width: wrap_content height: 26px color: #303133 }

Label { text: {{teacher_comment}} multiline: true line-height: 22px
        width: 200px height: 44px elide: end max-lines: 2 }
```

> `align` / `gravity` is the `h-align + v-align` shorthand (cross axis and content alignment).
> **Main-axis** centring requires `justify-content` — see [layout.md](layout.md).

## Borders

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `border` | Border shorthand (width + style + colour), e.g. `"1px solid #888888"` | string | — |
| `border-width` | Border width | number (px) | — |
| `border-color` | Border colour, solid or gradient (quote gradients) | string | — |
| `border-radius` | Corner radius; a single value applies to all four corners | number (px) | 0 |

```text
VLayout { width: 200px height: 80px border: "1px solid #e8e2d8"
          border-color: #FF7A29 border-radius: 12px padding: 12px }
```

## Focus and accessibility

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `focusable` | Opt in / out of the Tab focus chain (consumer: `collect_focus_walk`) | boolean | per component |
| `tab-index` | Focus order overriding tree order | number | ≥ 0 |
| `accessible-name` / `accessible-role` | Accessibility name / role (consumer: `build_a11y_nodes`) | string | — |
| `accessible-hidden` | Hide from the accessibility tree | boolean | false |

```text
Button { text: "Submit" focusable: true tab-index: 1 accessible-name: "Submit answer" }
```

## Image & Icon specific attributes

> These are **not** in `UNIVERSAL_ATTRS`: they are registered on `Image` / `Icon`
> (`pair("Image", …)` / `pair("Icon", …)` in `catalog.rs`). `Icon` builds an `Image` instance,
> defaults to `fit: contain`, and shares the decode / tint / scale cache.

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `src` | Image path: bitmaps and **`.svg`** (detected by suffix or file header; SVG is upscaled to a longest edge ≥ 96px before rasterising). `Button.icon` / `Input.prefix-icon` use the same loader | string | — |
| `fit` | Fit mode: `contain` / `cover` / `fill`, etc. See [image.md](image.md); `Icon` defaults to `contain` | string | per component |
| `tint` | Recolour: replaces RGB while preserving per-pixel alpha; `none` / empty clears it; bindable via `{{field}}` | colour | none |
| `rotate` | Static rotation in degrees (`15` or `15deg`); CPU raster, nearest neighbour, **visual only** — layout box and hit area are unchanged | number / string | 0 |
| `box-shadow` | Same syntax as above; may be written directly on `Image` / `Icon` without a wrapper container | string | none |

```text
Image { src: "assets/image/icons/star.png" tint: #FF7A29 width: 24px height: 24px fit: contain }
Image { src: "assets/image/icons/star.png" tint: {{star_color}} width: 24px height: 24px }

Icon { src: "assets/image/icons/book.svg" tint: {{theme_color}} width: 46px height: 46px
       background-color: #FFE4CC border-radius: 12px box-shadow: 0px 4px 10px #1f293733
       rotate: 15 }
```

> `rotate` is visual only — use `width` / `height` to scale, and `PropertyAnimation` /
> `BehaviorAnimation` for dynamic rotation.

## The hover pseudo-class

`:hover` is a pseudo-class block, not a member of the attribute table:

- **Input (including InputNumber)** matches `AttrValue::String` only. A bare `#hex` is tokenised as
  `AttrValue::Color` and **silently dropped**. Only `background-color` and `border-color` are
  registered in its hover arm.
- **Button and friends** use `pseudo_color()` and accept **both** `Color` and `String`, with a wider
  hover attribute set.

```text
# ✅ Input: quote colour literals inside the pseudo-class
Input { placeholder: "student" text: {{username}} height: 40px
        border-width: 1px border-color: #e8e2d8 border-radius: 10px
        :hover { border-color: "#FFB37A" } }

# ❌ unquoted ⇒ tokenised as Color ⇒ silently ignored by Input
Input { border-color: #e8e2d8 :hover { border-color: #FFB37A } }

Button { text: "Login" background-color: #FF7A29 :hover { background-color: #ff8b4d } }
```

## Layout attributes (moved out)

`width/height`, `x/y`, `margin/padding`, `space/gap/line-spacing`, `weight`,
`align/gravity/h-align/v-align`, `justify-content`, `flex-wrap`, `position`,
`offset-x/offset-y` and `draggable/drop-target` are documented in **[layout.md](layout.md)** (Chinese).

> The old "Layout additions" section listed `padding-*`, `flex-wrap`, `line-spacing` and
> `box-shadow`: the first three are now in [layout.md](layout.md), `box-shadow` is in
> [Colours and background](#colours-and-background). The only difference between these and
> `UNIVERSAL_ATTRS` is **where they are registered** — both are available on every component.

## Common events (`@` prefix)

Events are not attributes. Syntax: `@event: "callback"` (or a binding expression). Common ones:
`@click`, `@input`, `@change`, `@confirm`, `@mouseenter`, `@mouseleave`, `@mousedown`, `@mouseup`,
`@keydown`, `@keyup`, `@focus`, `@blur`, `@dragstart`, `@drop`. The full legal event set is in
[ReadMe-en §6.1](../../ReadMe-en.md); recommended events per component are at the end of each
component page (`XXX Events`).
