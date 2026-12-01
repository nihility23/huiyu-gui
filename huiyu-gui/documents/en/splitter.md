# Splitter

## Overview

The Splitter is a **multi-panel container holding child widgets**: it provides one or more draggable divider bars that split the area into N parts, and dragging a bar changes the sizes of adjacent panels in real time. Panels can contain arbitrary child widgets (List/TextArea/Button/Input etc.); internal interactions (clicks, typing, checking, sliding) and `{{}}` data bindings all work, and child events bubble through the container. Horizontal (left/right split, vertical bar) and vertical (top/bottom split, horizontal bar) directions are supported, with clamped drag ranges, per-panel px minimum sizes, **double-click a bar to reset to default ratios**, and an optional `collapsible` mode adding **panel collapse buttons** on every bar (IDEA tool-window style: click to collapse, click again to restore). Hovering a bar switches the window cursor to `col-resize`/`row-resize` (`pointer` over collapse buttons). Dragging uses full-frame redraw, so panel backgrounds naturally cover the bar's old position without trails. Declare it with the `Splitter` tag in `.ui` files.

## Code examples

### Left/right split (implicit two panels: the first two children take each side)

```qml
Splitter {
    width: 600px
    height: 400px
    direction: horizontal
    ratio: 0.3
    bar-thickness: 4
    min-ratio: 0.1
    max-ratio: 0.9

    List {
        width: match_parent
        height: match_parent
        data: {{items}}
        @select: "on_item_select"
    }

    TextArea {
        width: match_parent
        height: match_parent
        text: {{content}}
        @input: "on_content_input"
    }
}
```

### Explicit panel tags (each panel can hold several children, stacked vertically)

```qml
Splitter {
    width: match_parent
    height: 400px
    ratio: {{split_ratio}}

    SplitterPanel {
        Label { text: "Contents" height: 24px }
        Tree { width: match_parent; height: match_parent data: {{tree}} }
    }

    SplitterPanel {
        Input { placeholder: "Search" height: 32px }
        TextArea { width: match_parent; height: match_parent text: {{body}} }
    }
}
```

Children inside a panel stack vertically: children with `height: Npx` take their fixed height first, the rest share the remaining height by `weight` (default 1); width fills the panel. Dragging a bar re-lays out children with the panel rectangle in real time.

### Multi-panel split (S2: N `SplitterPanel`s = N−1 bars, per-panel px minimums)

A declarative child sequence composes any panel count, **no nesting required**: each additional `SplitterPanel` adds one bar. Each bar drags independently; adjacent bars never cross; `min-width` (horizontal axis) is that panel's px hard floor, combined with ratio constraints taking the stricter one; double-click any bar to reset to the default ratios.

```qml
Splitter {
    width: match_parent
    height: 420px
    direction: horizontal

    SplitterPanel { min-width: 120px
        Tree { width: match_parent; height: match_parent data: {{tree}} }
    }
    SplitterPanel { min-width: 160px
        List { width: match_parent; height: match_parent data: {{items}} }
    }
    SplitterPanel {
        TextArea { width: match_parent; height: match_parent text: {{body}} }
    }
}
```

> Without `SplitterPanel` tags, **each direct child gets its own panel** (two children = the classic left/right split; layout containers `VLayout`/`HLayout`/`Box` are expanded with their children merged into the same panel). Bars exist only when panel count ≥ 2; initial boundaries are even splits (2.5→[0.5], 3→[1/3, 2/3]); if `ratio` is declared, the first bar takes that value.

### Nesting (S4: one widget does one direction; mixed layouts via nesting)

A `Splitter` carries **only one direction** (no "horizontal and vertical at once" mode): L / T / grid shapes are expressed by **nesting** — put another `Splitter` inside a panel, any depth. The inner widget's geometry is driven by the outer `relayout` **cascade**: once the outer ratio changes, the inner splitter redistributes its panels within the new rectangle and its children re-flow, never stuck on the host placeholder rectangle.

```qml
Splitter {                        # outer: left/right
    width: match_parent
    height: 360px
    direction: horizontal
    SplitterPanel {
        Splitter {                # middle: top/bottom
            direction: vertical
            SplitterPanel {
                Label { text: "Area A" width: match_parent height: 26px padding: 8px }
            }
            SplitterPanel {
                Splitter {        # inner: left/right
                    direction: horizontal
                    SplitterPanel { Label { text: "Area B" width: match_parent height: 26px padding: 8px } }
                    SplitterPanel { Label { text: "Area C" width: match_parent height: 26px padding: 8px } }
                }
            }
        }
    }
    SplitterPanel {
        Label { text: "Area D" width: match_parent height: 26px padding: 8px }
    }
}
```

Three layers, three bars, **each dragging its own**:

- Dragging the outer vertical bar → only the boundary between "Areas A/B/C" and "Area D" changes; inner boundaries stay, just re-filling the new width;
- Dragging the middle horizontal bar → only "Area A" vs "Areas B/C"; dragging the inner vertical bar → only "Area B" vs "Area C";
- **Double-clicking** any bar → resets only **that layer's** bar (each layer holds its own `default_boundaries`).

Events also belong per layer: dragging/releasing an inner bar bubbles `@input` / `@change` under the **inner Splitter's component id** (not the outer id), re-raised layer by layer via the outer child chain's `take_pending_events` — no extra app wiring for nesting. Hover highlight also drills down: pressing on an inner bar highlights that inner bar.

> Runnable demo: the example app's "Split & columns" page (`ac/divider`), bottom "S4 three-layer nesting" section.

### Top/bottom split

```qml
Splitter {
    width: 600px
    height: 400px
    direction: vertical
    ratio: 0.5
}
```

### Panel collapse (`collapsible` adds collapse/restore buttons on every bar)

```qml
Splitter {
    width: match_parent
    height: 420px
    direction: horizontal
    collapsible: true           # two arrow buttons per bar, collapsing the panels on either side

    SplitterPanel { min-width: 200px
        Tree { width: match_parent; height: match_parent data: {{tree}} }
    }
    SplitterPanel {
        TextArea { width: match_parent; height: match_parent text: {{body}} }
    }
}
```

- **Button placement**: two points along the bar (1/4 and 3/4), for "collapse the start-side panel" and "collapse the end-side panel"; arrows point toward the side being collapsed. Hit region matches drawing, and is judged **before the bar itself** — clicking an arrow never starts a drag.
- **Collapse travel**: presses the panel down to **its own** `min-width`/`min-height` (if undeclared, flush to the container edge with zero width), **not** blocked by `min-ratio`/`max-ratio` (that pair only constrains drag travel).
- **Restore**: clicking the same button again returns to the pre-collapse ratio snapshot; without a snapshot it falls back to the bar's default boundary. Collapsing from the other button keeps the earlier snapshot, so the original position is never lost.
- **Relations with other interactions**: **dragging away** an already collapsed bar = deliberate expand (collapse flag cleared automatically); **double-clicking** that bar to reset also clears collapse state and snapshots.
- Nesting/embedding work too: an inner Splitter's collapse buttons are consumed by the inner widget, `@change` bubbles under the **inner component id**.

## Splitter Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| direction | Split direction | string | horizontal (left/right) / vertical (top/bottom) | horizontal |
| ratio | Divider position ratio (0~1) | number | — | 0.5 |
| bar-thickness | Bar thickness (px) | number | — | 4 |
| min-ratio | Minimum ratio of the left/top side | number | — | 0.1 |
| max-ratio | Maximum ratio of the right/bottom side (cap of the left/top side) | number | — | 0.9 |
| background-color | Panel background override; theme `surface_color` when unset | color/gradient | — | theme-derived |
| bar-color | Bar colour override; theme `border_color` when unset | color | — | theme-derived |
| collapsible | Whether each bar gets panel collapse buttons | bool | true / false | false |

> `direction`/`ratio`/`bar-thickness`/`min-ratio`/`max-ratio`/`background-color`/`bar-color`/`collapsible` all support `{{field}}` bindings,
> programmatically writable from the View (e.g. reset ratios, switch theme colours). A `ratio` binding write is auto-clamped to `[min-ratio, max-ratio]`;
> when `min-ratio`/`max-ratio` changes conflict with the current interval, the `min ≤ max` invariant is kept and the current ratio re-clamped.

The `SplitterPanel` child tag accepts `min-width` (horizontal main axis) and `min-height` (vertical main axis) as the panel's px hard floor, combined with ratio constraints taking the stricter one. Values for **both** directions are kept: switching direction at runtime via `set_attr("direction", ...)` automatically takes the other one (`min-width ↔ min-height`), no rebuild needed.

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

## Splitter API

| Method | Description | Returns |
|------|------|------|
| `set_direction(dir)` | Set direction (`SplitDirection`) | — |
| `set_split_ratio(ratio)` | Set the first bar's ratio (auto-clamped to `[min_ratio, max_ratio]`) | — |
| `set_boundaries(&[f32])` | Batch-restore all bar ratios (S2, clamped per bar) | — |
| `collapse_rect(i, side)` | Rect of a collapse button on bar `i` (hit region = draw region) | `(f32, f32, f32, f32)` |
| `collapsed_side(i)` | Current collapse side of bar `i` (`None` = not collapsed) | `Option<CollapseSide>` |
| `toggle_collapse(i, side)` | Programmatically collapse/expand one side of that bar (also queues a pending `@change`) | `bool` (whether geometry changed) |
| `first_panel_rect()` | Left/top panel rect `(x, y, w, h)` (same as `panel_rect(0)`) | `(f32, f32, f32, f32)` |
| `second_panel_rect()` | Right/bottom panel rect `(x, y, w, h)` (same as `panel_rect(1)`) | `(f32, f32, f32, f32)` |
| `panel_rect(j)` | Rect of panel `j` (S2, 0 ≤ j < panel count) | `(f32, f32, f32, f32)` |

## Splitter Events

| Event | When | Payload (value) |
|------|----------|----------------|
| `@input` | Ratio changes **while dragging** a bar (Element semantics: no dispatch when value unchanged) | current ratio `f32` |
| `@change` | On **release** of a bar (one commit at drag end) | final ratio `f32` |
| `@change` | Committed immediately on **clicking a collapse button** (no `@input`, no drag involved) | ratio `f32` after collapse (or restore) |

```qml
Splitter {
    width: match_parent
    height: 400px
    direction: horizontal
    ratio: {{split_ratio}}   // data binding: View fields can write back programmatically
    @input: "on_split_input"  // real-time callback during drag
    @change: "on_split_change" // committed-value callback on release
}
```

> **Pressing no longer dispatches `@change`**: drag semantics are unified as "real-time `@input` while dragging + committed `@change` on release",
> aligned with Slider's `@input`/`@change` split (Slider keeps a press-positioning `@change`; Splitter commits on release).
> Splitters embedded in ScrollView share the same semantics (`@input` bubbles via content drag, `@change` bubbles on release).

::: warning Notes
- Direction semantics: `horizontal` = left/right layout (vertical bar, draggable horizontally); `vertical` = top/bottom layout (horizontal bar, draggable vertically).
- **Containerized (S1)**: children are held inside the Splitter and **do not enter the main widget registry** (same pattern as Dialog/ScrollView) — their `{{}}` bindings, `@event` callbacks, List/Tree/Table data injection and soft-keyboard/IME routing all drill down through the container; child hover highlight is not forwarded yet (same as Dialog).
- **Multi-panel & multi-bar (S2)**: one Splitter can hold N panels and N−1 bars (N≥2). Declare N `SplitterPanel`s, or implicitly give each direct child its own panel. Each bar drags independently under non-crossing constraints with adjacent bars; per-panel `min-width` (horizontal) / `min-height` (vertical) sets px hard floors; **double-click** any bar to reset its default ratio.
- **Rebuild keeps state**: on full tree rebuild (window resize), **all** bar ratios (the boundary vector) are snapshotted before rebuild and restored after; the snapshot **recursively covers nested layers** (inner Splitters have their own id and order) plus Splitters inside ScrollView / Tab. Scroll positions of ScrollView / List / Tree / Table inside panel children (including nested grandchildren) and Tree expand/selection state are also snapshotted — they aren't in the main registry, but collection and restore drill down layer by layer. Child binding field values are restored by model replay (runtime state of unbound fields like path input is not kept, same as Dialog). **Exception**: the snapshot stores ratios only, **not collapse state** (see next item).
- **Cursor shape**: hovering a bar expresses the cursor by main axis — horizontal layout (vertical bar) = `col-resize`, vertical layout (horizontal bar) = `row-resize`, kept during drag, back to `default` on leave; `pointer` over collapse buttons. The shape is self-declared (`Widget::cursor_shape`), deduplicated by the registry and applied by the window; **containers drill down to children**: nested Splitters, Tab pages and ScrollView content bars all express correctly via the host. When the pointer leaves the host rectangle, child hover states **reset in place** — no stuck highlight or stale cursor.
- Hover brightens the bar; dragging shows the theme colour; three indicator dots sit mid-bar.
- **Rebuild boundary of collapse state**: the collapse side and "pre-collapse snapshot" of `collapsible` exist only on the runtime instance and are **not part of the rebuild snapshot** (which stores boundary ratios only). Therefore after a view rebuild (e.g. resize-triggered full rebuild): geometry stays collapsed, but arrow direction and "one click restores pre-collapse" are lost — clicking the button then falls back to default boundaries (or re-collapses) instead of expanding the original way. To keep collapse state across rebuilds, drive `ratio`/`collapsible` via data bindings from View fields.
- **Nesting/embedding known boundaries**: nesting a Splitter inside a panel is fully supported (relayout cascade, per-layer drag & reset, inner `@input`·`@change` bubbling under inner id, inner collapse buttons raising `@change` under inner id, hover drill-down and cursor expression, ratios and panel-child scroll state in the rebuild snapshot). Splitters inside `Tab` pages and `ScrollView` content also have event bubbling wired: real-time `@input` while dragging, committed `@change` on release, immediate `@change` on collapse, all raised under that Splitter's component id.
- **Themed styling (S5)**: panel background and bar colour are no longer hard-coded — unset, they derive from theme `surface_color` / `border_color` respectively (hover/dots mix the bar colour toward white; dragging shows `primary_color`); override with `background-color` / `bar-color`; `background-color` supports gradients.
- Effective ratio is clamped to `[min_ratio, max_ratio]` (only for the two-panel first bar), always keeping `min_ratio ≤ max_ratio`; multi-panel bars are constrained by adjacent bars and panel `min-width`/`min-height`. **Collapse bypasses these constraints**: collapsing is only limited by that panel's own px floor.
:::

## Addressing panel children by id

Each panel builds its children as independent widgets that don't enter the main registry, but **as long as `id:` is written, `global_api::with_widget_by_id` can hit them** — panels record the template's `id:` into `Widget::inner_dsl_entries` at build time and hand it out (children need not override `Widget::dsl_id`); nested containers (Tab pages / ScrollView content inside panels) are covered recursively. Panel content is outside the dirty-rect system; hits trigger a full-frame redraw.

## id lifecycle and invalidation

Panel child ids follow the rule "**drag/collapse never invalidates; rebuilding children does**" (gate test
`with_widget_by_id_forgets_panel_child_after_splitter_rebuild`):

- **Dragging / collapsing / resize never invalidates**: these change geometry only (ratios, panel sizes), never rebuild children; ids keep hitting.
- **Invalidated after rebuilding children (`build_children`)**: that entry clears `children` / `containers` / `panel_roots` at its start, immediately invalidating all old panel ids; new ids become hittable as children rebuild from the new template. Full tree rebuilds (view navigation, resize-triggered rebuild) also rebuild through `build_children` — the same id still hits then, but points at the new instance (the old instance's runtime state is not kept).

## See also

- [Unified container layout semantics: padding-* / space / hidden / weight](container.md)
- [Container](container.md)
- [ScrollView](scrollview.md)
