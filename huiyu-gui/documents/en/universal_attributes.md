# Universal attributes (applicable to every component)

> This page is the **authoritative list** of framework-wide attributes. It also collects every
> attribute added in previous rounds and the settled usage rules; each entry has a copy-ready
> `.ui` snippet.
> Source definition: `UNIVERSAL_ATTRS` (49 entries) in
> [`huiyu-gui-core/src/catalog.rs`](../../../huiyu-gui-core/src/catalog.rs).
>
> **Layout attributes now have their own page** → [layout.md](layout.md) (sizes, spacing,
> alignment, main-axis distribution, wrapping, in-flow offsets and overlay placement).
> Universal attributes **can be written on any component**; the layout engine, style parser and
> build-time directives consume them uniformly. If a component also declares an attribute of the
> same name (for example `Button.text` or `List.color`), **the component-specific rule wins**.
> A value that is registered but never read is silently ignored — no error, no effect
> (catalog gate ⑭).
>
> Event attributes (`@...`) are outside the attribute table. The complete legal event set is in
> [ReadMe-en §6.1](../../../ReadMe-en.md).

## Quick reference: attributes added in previous rounds

| Attribute / syntax | Scope | Key point | Details |
|--------------------|-------|-----------|---------|
| `letter-spacing` | universal whitelist | Character spacing; currently consumed by `Label`; rendered width and `wrap_content` stay in sync | [Text](#text) |
| `src` with `.svg` | `Image` / `Icon` | Direct SVG rendering via resvg; also supported by `Button.icon` and `Input.prefix-icon` | [Image and icon attributes](#image-and-icon-specific-attributes) |
| `tint` | `Image` / `Icon` | Recolour one source image, preserving per-pixel alpha; bindable | [Image and icon attributes](#image-and-icon-specific-attributes) |
| `rotate` | `Image` / `Icon` | Static rotation in degrees; CPU rasterisation; visual only — layout box and hit area are unchanged | [Image and icon attributes](#image-and-icon-specific-attributes) |
| `fit` | `Image` / `Icon` | Fill mode; `Icon` defaults to `contain` | [Image and icon attributes](#image-and-icon-specific-attributes) |
| `box-shadow` | container family + `Image` / `Icon` | Shadows can now be written directly on `Image`; larger blur produces coarser steps, keep it ≤ 18px | [Colours and backgrounds](#colours-and-backgrounds) |
| `:hover { ... }` | pseudo-class, not an attribute | Input colour values **must be quoted**; Button accepts either form | [Hover pseudo-class](#hover-pseudo-class-colour-parsing-differs-by-component) |
| `x` / `y` (in-flow) | layout | Offset from the computed slot; not the same as overlay absolute coordinates | [layout.md §5](layout.md#5-in-flow-xy-offset-from-the-computed-slot) |
| `h-align` / `v-align` / `justify-content` | layout | The two axes read different attributes; vertical centring in `VLayout` requires `justify-content` | [layout.md §3](layout.md#3-the-two-axes-read-different-attributes) |
| `if` / `else-if` / `else` | universal whitelist | Conditional rendering; folded into `hidden` on each branch at build time | [Visibility and state](#visibility-and-state) |
| `border-style` | **removed** | Dead registration with zero consumers; writing it has no effect — do not use it | See the note below |

> `border-style` has been removed from `UNIVERSAL_ATTRS` and the attribute panel;
> `linear-gradient` must be quoted as a whole; and a gradient ancestor breaks `Label`'s
> inherited background colour. All three rules are expanded in the sections below.

---

## Identity and build-time directives

| Attribute | Description | Type | Consumer |
|-----------|-------------|------|----------|
| `id` | DSL string identifier for imperative lookup such as `global_api::with_widget_by_id` | string | registry |
| `name` | Component name (hierarchy / automation lookup) | string | registry |
| `if` / `else-if` / `else` | Syntax sugar for mutually exclusive visibility across consecutive siblings: the first match is built normally, the other subtrees are not built at all | expression | `transform_conditional_branches` folds into `hidden` |
| `action` | Declarative action reference key (value is an action id) | string | `widget_factory::apply_actions_rec` |
| `stop-propagation` | Bubble blocking: `true` / `all` or a list of event names | boolean / string | folded into the registry during build |
| `layer-dock` / `layer-strip` | Persistent-layer handle / strip handle; value is the target layer `ui_name` | string | registry, not forwarded to the component |

```text
Icon  { if: {{locked}} src: "assets/image/icons/lock.svg" tint: #9A9AA6 width: 16px height: 16px }
Label { else-if: {{streak >= 7}} text: "7-day streak" width: wrap_content height: 20px color: #FF7A29 }
Label { else: text: {{today_tip}} width: wrap_content height: 20px color: #9A9AA6 }
```

## Visibility and state

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `visible` | Whether the widget is visible; the instance is kept and only display is toggled | boolean | true |
| `hidden` | Not rendered, no layout slot, no widget built, no interaction; **cascades** to the whole subtree. See [container.md](container.md) for the difference from `visible` | boolean | false |
| `enabled` / `disabled` | Whether interaction is enabled (mutually inverse) | boolean | true / false |
| `opacity` | Render-layer opacity: `≤1` as a fraction, `0..255` as a byte, `"50%"` as a percentage; **multiplied along the parent chain**, while host-internal children are independent; `0` still occupies space and remains clickable | number / string | 1 |

```text
# Cascades: parent 0.5 x child 0.5 => fainter; if the parent is unset, child 0.5 equals a direct 0.5
VLayout { opacity: 0.5 width: match_parent height: wrap_content
    Label { text: "Even fainter" opacity: 0.5 width: wrap_content height: 24px } }

# Hover changes cannot use :hover { opacity } (registration boundary) — use a VisualState override + Transition
Button { text: {{btn_text}} width: 120px height: 40px
         VisualState { name: "dim" when: {{finished}} opacity: 0.35 }
         VisualStateTransition { property: "opacity" duration: 400 easing: "ease-in-out" }
         @click: "start_lesson" }

# opacity: 0 only means invisible; it still occupies space and remains clickable. Use hidden: true to remove it
```

## Colours and backgrounds

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `background` / `background-color` | Background colour or gradient (**gradients must be quoted as a whole**) | string | `#rrggbb` / `#rrggbbaa` / colour keyword / `"linear-gradient(...)"` | theme colour |
| `color` | Foreground / text colour (also accepts a gradient string) | string | colour value / gradient | theme colour |
| `box-shadow` | Shadow approximated by stacked rounded rectangles; `px` is optional, colour accepts `#rrggbb` / `rgba(...)`; registered for the container family and `Image` / `Icon` | string | `"x y [blur] [spread] [colour]"` | no shadow |

**Gradient syntax**: `linear-gradient(dir, colorA [pos], colorB [pos], …)`. Direction supports
`to right/left/bottom/top`, the four corners (`to bottom right`, word order interchangeable) and
`Ndeg` (`0deg` points up, clockwise), defaulting to `to bottom`; stops may carry a `0.0~1.0`
position and at least two stops are required.

**Colour formats**: ordinary colour attributes accept `#rrggbb`, `#rrggbbaa`, English colour names
and `transparent`. There is no `rgba()` function — use 8-digit hex for an alpha channel. The
colour segment of `box-shadow` uses the shadow parser instead and accepts `rgba(...)`.

```text
# Gradient values must be quoted as a whole: the lexer splits on , and ; and does not understand parentheses
Label { text: "English" color: #ffffff
        background-color: "linear-gradient(135deg, #5B8FF9, #8B7BE8)"
        width: 160px height: 48px border-radius: 12px }

# Card shadow: blur <= 18px (6 layers x 3px steps are imperceptible) plus low alpha
VLayout { width: 420px height: wrap_content background-color: #ffffff border-radius: 22px
          box-shadow: 0px 6px 18px #5a2c051f }
```

### Two hard constraints

1. **A gradient ancestor breaks `Label` inheritance of the background colour.** When an ancestor
   is a gradient, the inherited background colour seeded into `Label` at build time falls back to
   **theme white**, so white text lands on white. Writing `transparent` does not help — any
   gradient anywhere in the ancestor chain breaks inheritance.
   Fixes: use a **solid colour** for the coloured header (hierarchy via text colour tiers and
   `Icon { tint }`); if a gradient is unavoidable, put the gradient string **directly on the text
   widget itself**; give children inside a gradient container a solid background (same as the
   first gradient stop), never `transparent`.

```text
# OK: solid header, child Labels inherit the colour
VLayout { background-color: #FF7A29 border-radius: 22px padding: 22px
          Label { text: "Huiyu Learning" color: #ffffff width: match_parent h-align: center } }

# Bad: gradient header => every Label paints its own white background, so white text sits on white
VLayout { background-color: "linear-gradient(135deg, #FF9A4D, #FF7A29)"
          Label { text: "Huiyu Learning" color: #ffffff } }
```

2. **`box-shadow` blur is linearly related to step thickness.** Soft rendering has no blur
   primitive; concentric rounded rectangles are filled layer by layer. Layers = 1 when
   `blur <= 0.5`, otherwise `round(blur/2)` clamped to **2..6**; the gap between adjacent layers is
   `blur / layers`. With `blur: 40px` the 6-layer cap gives 6.7px per layer and visible rings;
   `18px` gives 6 layers x 3px, which is imperceptible.
   For a softer glow, **lower alpha and increase offset** instead of raising blur; two stacked
   small-blur layers (outer layer with lower alpha) are smoother than one large-blur layer.

```text
# Bad: blur 40px gives obvious steps, like a thick ring
VLayout { box-shadow: 0px 16px 40px #3d3d7a33 }

# OK: two small-blur layers cover a wider range without steps
VLayout { box-shadow: 0px 4px 10px #5a2c0514 }   # inner layer defines the shape
VLayout { box-shadow: 0px 10px 16px #5a2c0510 }  # outer layer softens (wrap in a matching rounded container)
```

## Text

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `font-size` / `font-family` / `font-weight` | Font size / family / weight (thin / light / normal / medium / bold) | number / string | theme value |
| `line-height` | Line height in **pixels**; omitted = `font-size + 4` | number | — |
| `letter-spacing` | Character spacing in pixels; currently consumed by `Label`: per-character advance and `wrap_content` width both include it, so centring / right alignment stay accurate; registered on other components but does not change glyphs | number (px) | 0 |
| `elide` | Ellipsis direction when text overflows: start / middle / end / none (consumed by Label / Text / Button / Tab / Table / List) | string | none |
| `max-lines` | Maximum number of lines; `0` = unlimited; when `>0` the last line gets `…` according to `elide` | number | 0 |

```text
# font-weight / line-height work across components; line-height is a pixel value
Label { text: "Weekly study report" font-size: 22px font-weight: bold line-height: 30px
        width: match_parent height: 30px color: #303133 }

# letter-spacing affects the real painted width, so centring stays accurate
Label { text: "Weekly study report" letter-spacing: 2px font-size: 18px align: center
        width: wrap_content height: 26px color: #303133 }

# Multi-line long text with line spacing; ellipsis on overflow
Label { text: {{teacher_comment}} multiline: true line-height: 22px
        width: 200px height: 44px elide: end max-lines: 2 color: #67c23a }
```

> `align` / `gravity` are compound shorthands for `h-align + v-align` (cross axis and content
> alignment only). Centring a container on its **main axis** requires `justify-content`; see
> [layout.md §3](layout.md#3-the-two-axes-read-different-attributes).

## Borders

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `border` | Border shorthand (width + style + colour), for example `"1px solid #888888"` | string | — |
| `border-width` | Border width | number (px) | — |
| `border-color` | Border colour, solid or gradient (gradients must be quoted) | string | — |
| `border-radius` | Corner radius; a single value applies to all four corners at build time, independent per-corner values are not exposed | number (px) | 0 |

```text
VLayout { width: 200px height: 80px border: "1px solid #e8e2d8"
          border-color: #FF7A29 border-radius: 12px padding: 12px }
```

## Focus and accessibility

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `focusable` | Opt in / out of the Tab focus chain per widget (consumer: `collect_focus_walk`) | boolean | component-dependent |
| `tab-index` | Focus order overriding tree order (same consumer) | number | ≥ 0 |
| `accessible-name` / `accessible-role` | Accessibility name / role (consumer: `build_a11y_nodes`) | string | — |
| `accessible-hidden` | Hide from the accessibility tree | boolean | false |

```text
Button { text: "Submit" focusable: true tab-index: 1 accessible-name: "Submit answer" @click: "submit" }
```

## Image and icon specific attributes

> These are not in `UNIVERSAL_ATTRS`; they are registered specifically on `Image` / `Icon`
> (see `pair("Image", …)` / `pair("Icon", …)` in `catalog.rs`).
> `Icon` is a standalone component that builds an `Image` instance and **defaults to
> `fit: contain`**, sharing the decode / recolour / scale cache with `Image`.

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `src` | Image path; accepts bitmaps such as PNG / JPG and **`.svg`** (detected by suffix or file header; SVG is scaled up to at least 96px on the long edge before rasterisation); `Button.icon` / `Input.prefix-icon` use the same entry | string | — |
| `fit` | Fill mode: `contain` / `cover` / `fill`, etc.; see [image.md](image.md); `Icon` defaults to `contain` | string | component-dependent |
| `tint` | Recolour: replace RGB while preserving per-pixel alpha; `none` or an empty string removes the tint; bindable to `{{field}}` so it changes with state | color | none |
| `rotate` | Static rotation in degrees (`15` or `15deg` both work); CPU rasterisation with nearest-neighbour sampling; **does not change the layout box or hit area**; invalid values keep the previous angle | number / string | 0 |
| `box-shadow` | Shadow, with the same syntax as above; can be written directly on `Image` / `Icon` without wrapping in a rounded container | string | no shadow |

```text
# One source image plus tint for three states, without changing src
Image { src: "assets/image/icons/star.png" tint: #FF7A29 width: 24px height: 24px fit: contain }
Image { src: "assets/image/icons/star.png" tint: {{star_color}} width: 24px height: 24px fit: contain }

# Direct SVG, shadow and rotation (a multicolour SVG keeps its original colours when tint is omitted)
Icon { src: "assets/image/icons/book.svg" tint: {{theme_color}} width: 46px height: 46px
       background-color: #FFE4CC border-radius: 12px box-shadow: 0px 4px 10px #1f293733
       rotate: 15 }

# Single-colour icon slot: Icon defaults to fit: contain
Icon { src: "assets/image/icons/star.svg" tint: #ffffff width: 20px height: 20px }
```

> `rotate` changes appearance only; use `width` / `height` for scaling and `PropertyAnimation` /
> `BehaviorAnimation` for animated rotation.
> If a circular or irregular icon needs a shadow that follows its outline, wrapping it in a
> rounded container is still an option (a visual trade-off, not a broken attribute).

## Hover pseudo-class: colour parsing differs by component

`:hover` is a pseudo-class block, not a member of the attribute table. The same colour syntax has
different consequences on different components:

- **Input (including InputNumber)** matches only `AttrValue::String`; a bare `#hex` is tokenised as
  `Color` and **silently dropped**. Only `background-color` and `border-color` are registered in
  the pseudo-class; `color`, `font-size`, etc. have no effect.
- **Button and similar components** go through `pseudo_color()` and accept **both** `Color` and
  `String`, with a wider attribute set. Projects normally leave colours unquoted to stay
  consistent with static declarations.

```text
# OK for Input: colour values inside the pseudo-class must be quoted
Input { placeholder: "student" text: {{username}} height: 40px
        border-width: 1px border-color: #e8e2d8 border-radius: 10px
        :hover { border-color: "#FFB37A" } }

# Bad: unquoted => tokenised as Color and silently ignored by Input
Input { border-color: #e8e2d8 :hover { border-color: #FFB37A } }

# Button: both forms work
Button { text: "Sign in" background-color: #FF7A29 border-width: 0
         :hover { background-color: #ff8b4d } @click: "do_login" }
```

## Layout attributes (split out)

The semantics, two-axis rules and examples for `width/height`, `x/y`, `margin/padding`,
`space/gap/line-spacing`, `weight`, `align/gravity/h-align/v-align`, `justify-content`,
`flex-wrap`, `position`, `offset-x/offset-y` and `draggable/drop-target` are collected in
**[layout.md](layout.md)**.

> In the old document, the "Layout supplement" section covered `padding-*`, `flex-wrap`,
> `line-spacing` and `box-shadow`: the first three are in [layout.md](layout.md), while
> `box-shadow` is in [Colours and backgrounds](#colours-and-backgrounds) on this page.
> The only difference is **where they are registered** (generic channel vs. tag-specific table);
> both forms are available on every component.

## Enum attributes: unified parsing and canonical vocabularies

Attributes with a closed value set (`direction`, `fit`, `text-direction`, `elide`, `h-align`,
`v-align`, etc.) go through the framework's unified "string → semantic enum" parsing layer,
implemented in `huiyu-gui-ui/src/tree/attr_enum.rs`:

- **One lexical read path**: `AttrValue::keyword()` decides which lexical variants are read as a
  keyword string (`String/Color/Url/Interpolation/Expression/Template`). Core's `get_attr_string`
  and the layout layer's `get_attr_as_string` both reuse it instead of each keeping its own match.
- **One semantic parse**: the `KeywordEnum` trait plus `parse_enum::<E>()` / `get_attr_enum::<E>()`
  unify "normalise (trim / lowercase / `_`↔`-`) → alias folding → parse", with **dedup warning +
  fallback to default** on unknown values, emitted through the shared degrade outlet
  (`degrade_warn`, `attr-value` domain) instead of failing silently.
- **One canonical vocabulary**: `attr_enum::enum_values(name)` (forwarded by the catalog facade
  `catalog::enum_values`) supplies the closed vocabulary; the designer property panel's dropdown
  options and runtime validation share it.

Canonical values and accepted aliases:

| Attribute | Canonical values (dropdown options) | Accepted aliases |
| --- | --- | --- |
| `direction` / `orientation` | `vertical` / `horizontal` | `v` / `h` |
| `fit` | `contain` / `cover` / `fill` / `fit-width` / `fit-height` / `scale-down` / `none` | camelCase such as `FitWidth` |
| `text-direction` | `ltr` / `rtl` | `left-to-right` / `right-to-left` |
| `elide` | `start` / `middle` / `end` | — |
| `h-align` | `left` / `center` / `right` | — |
| `v-align` | `top` / `center` / `bottom` | — |

> **Typos now warn**: `direction: diagonal` emits one `attr-value` degrade warning on first
> occurrence, then falls back to the component default (container direction falls back by tag:
> `Layout/VLayout` vertical, `HLayout` horizontal). Open-ended attributes with the same name but
> different meanings (`type`/`mode`/`size`, etc.) are **not** included — their vocabularies belong
> to each widget and catalog does not invent them.

## Common events (`@` prefix)

Events are not part of the attribute table. The syntax is `@event-name: "callback-name"` (or a
binding expression). Common entries: `@click`, `@input`, `@change`, `@confirm`, `@mouseenter`,
`@mouseleave`, `@mousedown`, `@mouseup`, `@keydown`, `@keyup`, `@focus`, `@blur`, `@dragstart`,
`@drop`. The complete legal event set is in [ReadMe-en §6.1](../../../ReadMe-en.md); the
recommended event table for each component is at the end of its document in the `XXX Events`
section.
