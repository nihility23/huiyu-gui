# BehaviorAnimation

## Overview

BehaviorAnimation declaratively drives a **target widget's** attribute (height / width / position / opacity) in real time from a **source widget's** sampled quantity (scroll offset / value / position), via "range mapping + easing curve".

It is a **non-visual widget**: it renders nothing (empty `render()`), and its `x/y/width/height` have no visual meaning. Unlike PropertyAnimation's "time-driven" model, BehaviorAnimation is **polled every frame** — at frame sync it reads the source widget's current value → maps → applies to the target (marking dirty only when the mapped result differs from last time by more than 0.01, avoiding pointless full repaints).

Typical scenario: `ScrollView`'s vertical scroll offset drives a top bar's height collapse (`scroll-y 0..200 → header height 120..48`).

Mapping formula:

```
t = clamp((source_val - s0) / (s1 - s0), 0, 1)
target_val = t0 + curve(t) * (t1 - t0)
```

where `source-range = [s0, s1]`, `target-range = [t0, t1]`, and `curve` is the easing curve (default `linear`). Source values outside `[s0,s1]` clamp to the endpoints; `target-range` may be reversed (e.g. `120..48`: source grows, target shrinks).

## Position and effective scope (important)

BehaviorAnimation resolves `source` and `target` by **binding name (the widget's `id`)**, and the framework has **two coexisting drive engines**, each seeing only the binding names within its own scope. So **where you place a BehaviorAnimation decides which widgets it can drive** — the core rule of its "effective scope".

| Engine | Trigger | source/target resolution range | Prerequisite |
|------|--------|------------------------|----------|
| Top-level registry | `tick_loading_widgets` (widget_trait.rs) | `get_widget_id_by_binding` + top-level `widgets` | source, target and the BehaviorAnimation are **all top-level widgets** |
| Inside ScrollView | `tick_animations` (scrollview.rs) | this container's `anim_targets` (binding→widget) + `cached_widget_map` | source, target and the BehaviorAnimation are **all in the same ScrollView's content subtree** |

**Iron rule: the driver (BehaviorAnimation), source widget and target widget must be in the same engine scope.**

- All three at **top level** (the window's direct widget tree, inside no ScrollView content) → top-level engine.
- All three inside **the same `ScrollView`'s content subtree** → that ScrollView's internal engine.
- **Cross-engine is invalid**: a top-level BehaviorAnimation **cannot drive** a target inside a ScrollView (and vice versa),
  because the top-level engine resolves by `{{field}}` binding names and ScrollView inner children don't enter the top-level registry — the two engines can't see each other.

### The internal engine resolves across nested ScrollViews ("pierce-through")

In the internal engine, resolving `source` / `target` by binding name (`id`) **recursively pierces nested `ScrollViews` in the content**:
as long as the driver sits in some `ScrollView`'s content subtree, its source/target may be widgets at **any depth** within that subtree —
including **siblings' descendants**, even widgets **wrapped by an inner `ScrollView`** (`read_source_by_binding` / `apply_target_by_binding`).

- **Resolution order**: check this container's `anim_targets` first (including nested ScrollViews registered as leaves); on miss, recurse into each nested `ScrollView` and keep searching by name within its own scope.
- **Application**: if the target is inside an inner ScrollView, the write-back/re-layout happens in the **inner scope** (inner writes back its own template attributes, invalidates its own layout, overrides its own `anim_rects`); the host then marks that inner ScrollView dirty + repaints the whole container, letting the result surface to drawing.

> On the component gallery page (which injects `.ui` fragments into the `content_slot` ScrollView), a BehaviorAnimation fragment's source/target/driver all sit inside that ScrollView's content subtree, so the **internal engine** actually drives it; linkage within the fragment — even driving widgets **inside a further-nested ScrollView** within the fragment — all works. When writing, still ensure all three are in the internal engine (or all top-level).

### How target attributes "take effect"

The internal engine applies different `target-property`s differently (the top-level engine uniformly goes through `set_size`/`set_position`):

- **`height` / `width`**: writes the animated size **back into the content template's corresponding attribute** and invalidates the internal layout cache to recompute
  (`prepare_layout`) ⇒ **siblings below in the same container re-flow to fill the gap** (when the top bar collapses, the list below moves up, no blank left).
- **`x` / `y` / `opacity`**: no re-layout semantics; only overrides the target's own render rectangle via `anim_rects`,
  **changing only the target itself, no sibling re-flow**.

## Code examples

### Scroll-collapsing top bar

`main_scroll`'s (ScrollView) vertical scroll offset drives `header`'s (top bar Label) height from 120px linearly down to 48px. All three are children of the same root `VLayout` (same scope); in the gallery page the whole thing is injected into `content_slot` (a ScrollView) and driven by the internal engine.

```qml
VLayout {
    width: match_parent
    height: match_parent
    space: 0

    Label {
        id: "header"
        text: "Top bar (collapses as you scroll below)"
        height: 120px
        width: match_parent
        background-color: #409EFF
    }

    ScrollView {
        id: "main_scroll"
        width: match_parent
        height: 0
        weight: 1
        # ... long scrollable content ...
    }

    # Non-visual driver: same container as header and main_scroll (same scope)
    BehaviorAnimation {
        source: "main_scroll"
        source-property: "scroll-y"
        source-range: "0..200"
        target: "header"
        target-property: "height"
        target-range: "120..48"
        curve: "linear"
    }
}
```

### Slider value drives width

`Slider`'s `value` drives a widget's `width` (source/target/driver must share a scope):

```qml
BehaviorAnimation {
    source: "my_slider"
    source-property: "value"
    source-range: "0..100"
    target: "panel"
    target-property: "width"
    target-range: "120..400"
    curve: "ease-out"
}
```

### Scroll progress bar (scroll-y → width)

A `Box`/`Label`'s width reflects the `ScrollView`'s scroll progress in real time: source is the vertical scroll offset, target the progress bar's width.
`main_scroll`'s content is ≈1000px tall in a ≈400px viewport, so the scrollable range is ≈`0..600`; the bar's max width is 300px.

```qml
VLayout {
    width: match_parent
    height: match_parent
    space: 0

    # Progress bar: width driven by scroll offset
    Label { id: "bar"; width: 0; height: 4px; background-color: #409EFF }

    ScrollView {
        id: "main_scroll"
        width: match_parent
        height: 0
        weight: 1
        # ... long content ...
    }

    BehaviorAnimation {
        source: "main_scroll"
        source-property: "scroll-y"
        source-range: "0..600"
        target: "bar"
        target-property: "width"
        target-range: "0..300"
        curve: "linear"
    }
}
```

### Reverse collapse + easing (reversed target-range + curve)

Writing `target-range` as `"120..48"` means "source grows → target shrinks" collapse direction; switching to `curve: "ease-in-out"` softens the collapse at both ends (fast middle, slow ends). Easing only changes the mapping curve's shape, never the endpoint values.

```qml
BehaviorAnimation {
    source: "main_scroll"
    source-property: "scroll-y"
    source-range: "0..200"
    target: "header"
    target-property: "height"
    target-range: "120..48"   # reversed: more scrolling, shorter top bar
    curve: "ease-in-out"
}
```

### Horizontal scroll linked to horizontal displacement (scroll-x → x)

A horizontally scrolling container drives an element's **parallax horizontal displacement**. Note: `x` / `y` target attributes are **absolute-coordinate semantics**
(consistent with PropertyAnimation); `target-range` must be the element's absolute coordinate range within the container, not a relative offset.

```qml
BehaviorAnimation {
    source: "h_scroll"
    source-property: "scroll-x"
    source-range: "0..400"
    target: "deco"
    target-property: "x"
    # Absolute coordinates: deco translates from x=200 to x=40 (reverse parallax)
    target-range: "200..40"
    curve: "linear"
}
```

### One source driving multiple targets (multiple BehaviorAnimations)

One `source` can carry **multiple** BehaviorAnimations simultaneously, each driving a different target attribute (collapsing the top bar while shrinking the title's font box).

```qml
# Linkage 1: top bar height collapse
BehaviorAnimation {
    source: "main_scroll"
    source-property: "scroll-y"
    source-range: "0..200"
    target: "header"
    target-property: "height"
    target-range: "120..48"
}

# Linkage 2: same source, another target attribute
BehaviorAnimation {
    source: "main_scroll"
    source-property: "scroll-y"
    source-range: "0..200"
    target: "title"
    target-property: "width"
    target-range: "320..180"
}
```

### Slider value drives panel height (value → height)

`Slider`'s `value` as the sampled quantity drives a panel's height (source/target/driver must share a scope):

```qml
HLayout {
    width: match_parent
    height: match_parent
    space: 12px

    Slider { id: "sld"; min: 0; max: 100; value: 30; width: 40px; height: match_parent }

    Label { id: "panel"; text: "Height follows the slider"; width: 200px; height: 60px; background-color: #f0f9eb }

    BehaviorAnimation {
        source: "sld"
        source-property: "value"
        source-range: "0..100"
        target: "panel"
        target-property: "height"
        target-range: "40..200"
        curve: "ease-out"
    }
}
```

> In all examples above, `source` / `target` / `BehaviorAnimation` are in the same container (same scope).
> If the whole fragment is injected into `content_slot` (a ScrollView), the internal engine drives it; `height`/`width`
> targets trigger sibling re-flow below in the same container, `x`/`y` targets only change the widget's own rect.

## BehaviorAnimation Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| source | The driving source widget's `id` (binding name) | string | — | none |
| source-property | The quantity sampled from the source | string | scroll-y / scroll-x / value / x / y | scroll-y |
| source-range | Mapping input range | string | `"a..b"` or `"a,b"` | 0..1 |
| target | The driven widget's `id` (binding name) | string | — | none |
| target-property | Attribute written into the target | string | x / y / width / height / opacity | height |
| target-range | Mapping output range (may reverse, e.g. `120..48`) | string | `"a..b"` or `"a,b"` | 0..1 |
| curve | Easing curve | string | linear / ease-in / ease-out / ease-in-out / out-bounce / in-out-cubic | linear |

### source-property semantics

| Value | Sampled content | Common sources |
|------|----------|-----------|
| scroll-y | Vertical scroll offset (`scroll_offset`) | ScrollView |
| scroll-x | Horizontal scroll offset (`scroll_offset_x`) | ScrollView |
| value | Widget's current value | Slider / Progress |
| x / y | Widget's own position | any (falls back to geometry position) |

> When the sampled quantity doesn't match the source type there's a fallback: e.g. `scroll-y` on a non-ScrollView falls back to reading its `y` position.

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

## Notes

::: warning Notes
- **Scopes must match**: `source`, `target` and the BehaviorAnimation must all be top-level, or all inside **the same**
  ScrollView's content subtree; crossing scopes silently does nothing (each engine resolves binding names within its own scope and ignores misses).
- **`source` / `target` are `id` string references**, not widget_ids; the corresponding widgets must explicitly declare `id: "xxx"`.
- **`source-range` / `target-range` are strings** (`"0..200"` or `"0,200"`), not numeric literals;
  parse failures (e.g. `"abc"`) keep the default range `0..1`.
- With `target-property` `height`/`width` inside a ScrollView, **sibling re-flow** triggers; `x`/`y`/`opacity`
  only change the target's own rectangle, no re-flow.
- `opacity` as a target property **is implemented**: the mapped value enters the render layer's opacity scope (`ALPHA_OWN` single source of truth), fading the target together with its subtree; the conversion scale matches DSL static declaration and PropertyAnimation exactly.
  See [Container's opacity](container.md).
- Polled every frame, repaint only on change: an unchanged source value adds no repaint overhead.
- Non-visual widget: its position in a layout doesn't affect appearance, but **does affect its scope** (top-level / which ScrollView), which in turn decides the set of drivable widgets.
:::

## See also

- [Visual state](visual_state.md) (**three distinctions**: BehaviorAnimation = per-frame polling, a **source widget's** sampled quantity drives a **target widget** (cross-widget); visual_state = the host switches its own attributes by **named state jumps** + implicit animation auto-transition)
- [PropertyAnimation](property_animation.md)
- [FrameAnimation](frame_animation.md)
- [ScrollView](scrollview.md)
