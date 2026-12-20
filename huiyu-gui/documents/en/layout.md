# Layout attributes

> This page was split out of [Universal attributes](universal_attributes.md). It covers attributes
> consumed by the **layout engine**: sizes, spacing, alignment, main-axis distribution, wrapping,
> offsets and overlay placement. [container.md](container.md) describes **container kinds and their
> own attributes** — read the two together. Every rule below ships a copy-ready `.ui` snippet.
>
> Sources of truth: `huiyu-gui-ui/src/tree/locate.rs` (layout solver) and
> `huiyu-gui-core/src/catalog.rs` (attribute registration). Non-layout attributes (colour, font,
> visibility, focus, events) remain in [universal_attributes.md](universal_attributes.md).

## Quick reference

| Attribute | Purpose | Main scope | Default |
|-----------|---------|------------|---------|
| `width` / `height` | Size: `px`, `50%`, `match_parent`, `wrap_content` | all | — |
| `min-width` / `min-height`, `max-width` / `max-height` | Size bounds | all | 0 / — |
| `x` / `y` | In-flow children: **offset from computed slot**; overlay `position: custom`: **absolute coordinates** | in-flow / overlay | 0 |
| `margin` / `margin-left/top/right/bottom` | Outer margin (1–4 value shorthand) and per-side margins | all | 0 |
| `padding`, `padding-left/top/right/bottom` | Inner padding; a per-side value disables the shorthand | containers | 0 |
| `space` / `gap` | Gap between adjacent children (line gap: `line-spacing`) | layout containers | 0 |
| `direction` | Flow direction: `vertical`/`v` ↔ `horizontal`/`h` (case-insensitive, `_`↔`-`) | `Layout` (also overrides V/HLayout) | vertical |
| `line-spacing` | Row (column in `VLayout`) gap; falls back to `space` / `gap` | layout containers | fallback |
| `weight` | Relative share of leftover space; mutually exclusive with main-axis `justify-content` | `HLayout` / `VLayout` children | — |
| `h-align` / `v-align` | **Cross-axis** placement and content alignment | layout / self-drawn containers | left / top |
| `align` / `gravity` | Shorthand for `h-align` + `v-align` | all | undeclared |
| `justify-content` | **Main-axis** leftover-space distribution | `HLayout` / `VLayout` | start |
| `flex-wrap` | Wrap when the main axis overflows | `HLayout` / `VLayout` | false |
| `position` | Overlay placement: `top/left/right/bottom/center/custom` | overlay components | center |
| `offset-x` / `offset-y` | Overlay origin translation (may be negative, size unchanged) | Badge / overlays | 0 |
| `draggable` / `drop-target` | Drag source / drop target | all | false |

---

## 0. Layout: one container, two directions

`Layout` is the general form of a sequential-flow container: one tag whose `direction` decides
which way children run along the main axis — **defaults to `vertical`** (equivalent to `VLayout`),
and `horizontal` behaves like `HLayout`. `VLayout` / `HLayout` keep working unchanged; they also
accept an explicit `direction` override (attribute wins when present, tag otherwise).

```ui
Layout { width: match_parent height: wrap_content direction: horizontal space: 8px
    Label { text: "left" }
    Label { text: "right" }
}
```

The **single authority** for direction is `flow_is_vertical(component)` in
`huiyu-gui-ui/src/tree/locate.rs`: the `direction` attribute wins (value set
`vertical`/`v` ⇒ vertical, `horizontal`/`h` ⇒ horizontal, case-insensitive with `_`/`-` folded),
and a missing or unrecognised value falls back to the tag (`VLayout` / `Layout` vertical,
`HLayout` horizontal). Every "main-axis accumulation / cross-axis alignment / wrapping /
`wrap_content` estimate" decision in the engine goes through it — **do not reintroduce scattered
`tag == "VLayout"` checks**, or the box estimate and the placement loop diverge. The underlying
widget's `LayoutType` reads the same attribute, so both layers agree.

### Switching direction at runtime

Direction is a **layout attribute**: read only at build time, so mutating a widget field has no
effect. Both entry points take the same path — write back to the Component tree → relayout with
insets → full-tree rebuild — and the next frame uses the new direction:

```rust
// ① Imperative: switch by DSL id (async; internally uses apply_layout_attr)
global_api::set_layout_direction("main_layout", "horizontal").await;

// ② Data binding: follow data automatically (direction is in the is_layout_attr channel)
// Layout { direction: {{is_landscape ? "horizontal" : "vertical"}} ... }
```

The imperative facade `global_api::set_layout_direction(id, dir)` goes through
`WidgetFactory::apply_layout_attr` (`direction` normalised to `AttrValue::String`, invalid values
rejected); the binding path uses `is_layout_attr` → `parse_layout_value` (string baked back into
the tree). Both share one `locate::flow_is_vertical` decision — there is no split vocabulary where
the imperative call changes direction but the binding reads a stale value.

> Scope: `direction` only affects sequential-flow containers (`Layout` / `VLayout` / `HLayout`).
> `GridLayout` / `BoxLayout` / `FrameLayout` and other stacking or self-arranging containers ignore it.
> `text-direction` (RTL text) and the `direction` of `Slider` / `Splitter` / `Tooltip` are
> per-component semantics on different components and do not interfere.

---

## 1. Sizes and units

`width` / `height` accept pixels, percentages, `match_parent` (fill the container) and
`wrap_content` (content-driven). Numeric values are pixels; bounds use `min-*` / `max-*`.

```text
VLayout { width: 320px height: wrap_content padding: 16px
    Label { text: "Title" width: match_parent height: 24px font-size: 18px }
    Image { src: "assets/image/icons/star.svg" width: 48px height: 48px
            min-width: 32px max-width: 64px fit: contain } }
```

## 2. Spacing: margin / padding / space / line-spacing

- `margin` is the child's gap to the outside; `padding` is the container's inner inset.
- `space` (synonym `gap`) separates adjacent children; `line-spacing` separates **rows** and falls
  back to `space` when omitted.
- `padding` accepts 1–4 shorthand values. If any `padding-*` side is declared, the shorthand stops
  applying.

```text
VLayout { width: match_parent height: wrap_content
          padding: 20px 16px space: 12px line-spacing: 8px
    Label { text: "First row" width: match_parent height: 24px margin-bottom: 4px }
    Label { text: "Second row" width: match_parent height: 24px } }
```

## 3. The two axes read different attributes

The most common pitfall: `v-align` on a `VLayout` **is not** vertical centring — writing it is
silently ignored. `h-align` likewise cannot position a `VLayout` vertically.

| Container | Cross axis | Main axis |
|-----------|------------|-----------|
| `VLayout` | horizontal ← `h-align` | vertical ← **`justify-content`** |
| `HLayout` | vertical ← `v-align` | horizontal ← **`justify-content`** |

`align` / `gravity` is the `h-align + v-align` shorthand: it handles the **cross axis** (and leaf
content alignment) and cannot replace the main-axis `justify-content`.

```text
# ✅ Centred both ways (VLayout root): cross axis h-align + main axis justify-content
VLayout { width: match_parent height: match_parent h-align: center justify-content: center
    VLayout { width: 420px height: wrap_content padding: 22px
              Label { text: "Login" width: match_parent height: 28px } } }

# ❌ v-align is ignored on VLayout — the card stays at the top
VLayout { width: match_parent height: match_parent h-align: center v-align: center
    VLayout { width: 420px height: wrap_content } }

# HLayout is the reverse: cross axis v-align, main axis still justify-content
HLayout { width: match_parent height: 64px v-align: center justify-content: center
          Label { text: "Horizontal centring comes from justify-content" } }
```

**Three boundaries**: a `weight` on the main axis skips `justify-content` entirely; negative
`slack` is clamped to 0; a `wrap_content` container with no spare space degenerates every mode to
`start`.

## 4. Main-axis distribution: weight vs justify-content

`weight` is written on **children** and divides leftover space; `justify-content` is written on the
**container**. Do not expect both to apply — `justify-content` is skipped on a main axis that has
weighted children.

```text
HLayout { width: match_parent height: 56px space: 12px v-align: center
    Image { src: "assets/image/icons/book.svg" tint: #5B8FF9 width: 40px height: 40px }
    Label { text: {{title}} width: 0 weight: 1 height: 24px elide: end }
    Button { text: "Go" width: 84px height: 32px @click: "go_task" } }
```

`justify-content` accepts `start / end / center / space-between / space-around / space-evenly`.
On stack / grid containers it is treated as unrecognised — no error, no effect.

## 5. In-flow x/y: offset from the computed slot

Writing `x` / `y` on a `VLayout` / `HLayout` child translates that child (and its subtree) from the
computed position. The main-axis cursor does not advance, so siblings stay tightly packed. Useful
for pulling a badge in a few pixels or slightly offsetting decoration.

```text
HLayout { width: match_parent height: 48px space: 8px v-align: center
    Icon { src: "assets/image/icons/star.svg" tint: #FF7A29 width: 20px height: 20px
           x: -4px y: 2px }              # only this icon moves; the Label stays packed
    Label { text: "Favourite" width: wrap_content height: 24px } }
```

> **This is not CSS `position: absolute`.** For arbitrary coordinates use overlay
> `position: custom` (section 7). `Badge` additionally offers in-flow `offset-x` / `offset-y`
> (negative allowed, pulled inward; `corner` selects the anchor).

```text
Badge { width: 44px height: 40px value: "3" type: error offset-x: 8px offset-y: 8px
        Icon { src: "assets/image/icons/gift.svg" tint: #FF7A29
               width: match_parent height: match_parent } }
```

## 6. Stack containers: FrameLayout / StackLayout

Stack containers let children share one region. Placement falls back through: child explicit
`h-align/v-align` > child shorthand `align` > container declaration > left/top.
**No pixel offset** — use keyword alignment or merge the artwork for pixel-level control.

```text
FrameLayout { width: match_parent height: 120px
    Image { src: "assets/image/pet/hero_bg.png" width: match_parent height: match_parent fit: cover }
    Label { text: "Level 3" h-align: center v-align: bottom
            width: match_parent height: 28px color: #ffffff } }
```

`StackLayout` renders only the current page; non-current pages are lazily skipped through
`hidden` (no layout space, no gap).

## 7. Overlay placement: position + x/y + offset

`Popup / Dialog / SpeedDial` and other overlays do not participate in flow. `position` accepts
`top / left / right / bottom / center`; `position: custom` combined with `x/y` gives **screen
absolute coordinates**. `offset-x / offset-y` translate the origin from that placement (negative
allowed, size unchanged). Invalid words warn once and fall back to centre.

```text
# Arbitrary absolute coordinates
Dialog { position: custom x: 60px y: 90px width: 240px height: 140px
    Label { text: "Absolute coordinates" width: match_parent height: wrap_content } }

# Single-axis placement plus an offset
Popup { position: right offset-x: -30px offset-y: 40px
         content: "Top-right, then down-left" }
```

> The authoritative implementation is `huiyu-gui-ui/src/tree/locate.rs`:
> `is_floating_component` allowlist + `compute_floating_pos` + `floating_offset`.
> ContextMenu (cursor anchor), SpeedDial (bottom-right FAB) and Notification (corner toast) are
> **anchored** by design — do not centre them, or hit testing will break.

## 8. Wrapping: flex-wrap

`flex-wrap` wraps when the main axis overflows. It falls back to a single line when omitted, with
fewer than two children, on an unbounded main axis, or when a child has `weight` or `match_parent`.

```text
HLayout { width: 320px height: wrap_content flex-wrap: true space: 8px line-spacing: 6px
    Label { text: "Chinese" width: 88px height: 28px }
    Label { text: "Math" width: 88px height: 28px }
    Label { text: "English" width: 88px height: 28px } }
```

## 9. Pitfall checklist

| Symptom | Cause | Fix |
|---------|-------|-----|
| `v-align: center` does nothing in VLayout | `v-align` only controls the cross axis (horizontal) | Use `justify-content: center` for the main axis |
| `justify-content` still not centred | A child has `weight`, or the `wrap_content` container has no spare space | Remove the weight / give the container a definite size |
| `padding` ignored | A `padding-*` side is declared on the same widget | Keep only one form |
| In-flow `x/y` doesn't push siblings | In-flow offsets never occupy flow space | Use `margin` / `space` instead |
| `x/y` has no effect in a stack container | Stack family has no pixel offset | Use `align` keywords or merge the artwork |
| Overlay runs off as absolute coordinates | `position: custom` only applies to overlays | Use in-flow offsets in ordinary containers |

## See also

- [Universal attributes](universal_attributes.md) — colour, font, visibility, new attributes and `:hover`
- [Container](container.md) — full container attribute sets and the unified self-drawn layout rules
- [Float layout](float_layout.md) — draggable floating tool panels (not static decoration containers)
- [Image](image.md) — image-specific `fit`, SVG, `tint` and `rotate`
