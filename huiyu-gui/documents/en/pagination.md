# Pagination

## Overview

The Pagination widget presents large datasets page by page with paging controls. It is a horizontal arrangement of functional blocks:

- **Total count**: `N items` text
- **First / last page** buttons
- **Previous / next page** buttons (`<` / `>`)
- **Page cards**: `1, 2, …, N` ellipsis-style page cards (**always shown, cannot be turned off**; count controlled by `pager-count`)
- **Page size**: `10 / page`, `20 / page` … inline select
- **Jumper**: `Go to [input] Go`, enter a page number and press Enter or click Go

> Every block except the **page cards** can be shown/hidden independently via `show-*` attributes.

## Code examples

### Basic usage

Shows total count, first/last, page size select and jumper (default combination):

```qml
Pagination {
    total: 95
    page-size: 10
    current: 1
    width: match_parent
    height: 40px
    @change: "on_page_change"
    @sizechange: "on_page_size_change"
}
```

```rust
#[callback]
async fn on_page_change(&mut self, event: &Event) {
    // page changed: value is the current page number (1-based)
    let page = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
    info!("[Pagination] current page = {}", page);
}

#[callback]
async fn on_page_size_change(&mut self, event: &Event) {
    // page size changed: value is the new page size
    let size = event.value.as_ref().and_then(|v| v.as_f64()).unwrap_or(0.0) as usize;
    info!("[Pagination] page size = {}", size);
}
```

### Multi-page ellipsis

When total pages exceed `pager-count` (default 7), it collapses to "first + ellipsis + current-page neighbourhood + ellipsis + last":

```qml
Pagination {
    total: 500
    page-size: 10
    current: 5
    width: match_parent
    height: 40px
}
```

### Custom page-card slots

`pager-count` decides **how many slots the page area shows at most**: one slot = one page card or one ellipsis, first and last page each take one. Default `7`, i.e. the seven-slot shape `1 … 49 50 51 … 100`.

When total pages ≤ slots, everything lays flat with no ellipsis; beyond that the slots are always fully occupied, switching among three shapes by the current page's position:

| Current page position | Shape (100 pages, `pager-count: 7`) | Ellipsis |
|---|---|---|
| Left: `current ≤ slots − 2` | `1 2 3 4 5 … 100` | tail only |
| Centred | `1 … 49 50 51 … 100` | both sides |
| Right: `current ≥ total pages − slots + 3` | `1 … 96 97 98 99 100` | head only |

Same data, only `pager-count` changes — card count varies while the current page's position stays:

| pager-count | 100 pages, current page 50 |
|---|---|
| 5 (most compact) | `1 … 50 … 100` |
| 7 (default) | `1 … 49 50 51 … 100` |
| 9 | `1 … 48 49 50 51 52 … 100` |
| 11 | `1 … 47 48 49 50 51 52 53 … 100` |

```qml
// 100 pages, centred, 9 slots
Pagination {
    total: 1000
    page-size: 10
    current: 50
    pager-count: 9
    width: match_parent
    height: 40px
    @change: "on_page_change"
}
```

```qml
// Most compact 5 slots: 1 … current … last
Pagination {
    total: 1000
    page-size: 10
    current: 50
    pager-count: 5
    width: match_parent
    height: 40px
}
```

```qml
// Fewer pages than slots → no ellipsis: 80 items / 10 per page = 8 pages, all laid flat
Pagination {
    total: 80
    page-size: 10
    current: 3
    pager-count: 9
    width: match_parent
    height: 40px
}
```

Also switchable at runtime (same parsing entry as DSL attributes, repaints immediately after write):

```rust
// change the pager to 11 slots; id is the DSL id attribute or the compile-time widget id
registry.set_widget_attr(pg_id, "pager-count", "11");
```

::: tip pager-count values
- Effective range `[5, 21]`: below 5 can't fit first, last and two ellipses; above 21 overflows a normal row width.
- Even values round up to odd (`8` → `9`): ellipses pad symmetrically; even counts leave a half-slot extra.
- When the widget width can't fit the configured slots, it auto-shrinks by 2 (floor 5), never drawing cards past the widget's right edge.
- It only affects display density of the page area — `total` / `page-size` / `current` and `@change` semantics are untouched; switching `page-size` keeps the slot count, only the page distribution changes.
:::

> Example project: the "All components → Pagination" page has side-by-side `pager-count: 9` and `pager-count: 5` rows with `total: 1000 / current: 50`, see `assets/ui/ac/pagination.ui`.

### Show previous / next page

`show-prev` / `show-next` are off by default; enable explicitly:

```qml
Pagination {
    total: 300
    page-size: 20
    current: 8
    show-prev: true
    show-next: true
    page-size-options: "10,20,50,100"
    width: match_parent
    height: 40px
}
```

### Compact mode (page cards only)

Turn off total count, first/last, jumper and page size, keeping only page cards:

```qml
Pagination {
    total: 80
    page-size: 10
    current: 3
    show-total: false
    show-first: false
    show-last: false
    show-jumper: false
    show-size-changer: false
    width: match_parent
    height: 40px
}
```

## Pagination Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| total | Total item count | number | — | 100 |
| page-size | Items per page | number (>0) | — | 10 |
| current | Current page (1-based) | number | auto-clamped to `[1, total pages]` | 1 |
| pager-count | Max slots in the page area (incl. first/last and ellipses) | number | effective value: odd within `[5, 21]` | 7 |
| page-size-options | Page size options (comma-separated) | string | e.g. `"10,20,50,100"` | `"10,20,50,100"` |
| show-total | Show total count | boolean | true / false | true |
| show-first | Show first-page button | boolean | true / false | true |
| show-last | Show last-page button | boolean | true / false | true |
| show-prev | Show previous-page button | boolean | true / false | false |
| show-next | Show next-page button | boolean | true / false | false |
| show-jumper | Show jumper input | boolean | true / false | true |
| show-size-changer | Show page size select | boolean | true / false | true |
| background-color | Pagination's own area background (fills the widget rect to clear incremental-repaint residue; use `#ffffff` to blend into a white card). Also a universal attribute. | string | colour value (`#rgb` / `#rrggbb` / `#rrggbbaa` / `rgb()` …), omitted = theme background | theme |
| h-align | Horizontal alignment of the pager **inside** the widget. `right` packs the whole pager against the widget's right edge, leaving slack on the left (the parent layout's `h-align` only positions the widget rect). | string | `left` / `right`; anything else falls back to left | left |

::: tip Layout and ellipsis
- Blocks lay left-to-right as "total → first → prev → **page cards** → next → last → page size → jumper", vertically centred.
- The page area occupies `pager-count` slots (default 7): total pages ≤ slots shows everything; otherwise first/last are always shown with ellipses padding, card count never drifts with the current page.
- Current page left → tail ellipsis only; right → head ellipsis only; centred → both, with a middle run of "slots − 4" consecutive pages centred on the current page.
- Clicking an ellipsis jumps 5 pages forward / backward.
- Total pages = `ceil(total / page-size)`, at least 1; switching page size auto-clamps the current page into range.
:::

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

## Pagination Events

| Event | When | Callback |
|--------|----------|----------|
| @change | Clicking a page card / first / last / prev / next / ellipsis / jumper submit changes the **current page** | `event.value.as_f64()` = current page; `event.widget_id` |
| @sizechange | Clicking a page-size option changes the **page size** | `event.value.as_f64()` = new page size; `event.widget_id` |

::: tip Jumper interaction
- Clicking the jumper input focuses it; it accepts digits only (up to 5).
- **Enter** or clicking **Go** commits: parses the page number, clamps it into range, dispatches `@change` when the page changed, then blurs and clears.
- **Esc** cancels input and blurs without changing the page.
:::

## Runtime methods (imperative)

Update dynamically via the widget registry's `set_widget_attr(id, name, value)`; attribute names match the table above:

| Attribute | Description |
|--------|------|
| `"total"` / `"page-size"` / `"current"` | Update total / page size / current page (auto-clamped) |
| `"pager-count"` | Page-area slot count (odd within `[5, 21]`, out-of-range auto-corrected) |
| `"page-size-options"` | Comma-separated page size options |
| `"show-total"` / `"show-first"` / `"show-last"` / `"show-prev"` / `"show-next"` / `"show-jumper"` / `"show-size-changer"` | Block visibility (`true`/`false`/`1`/`0`) |
| `"background-color"` | Own area background (colour string; invalid values are ignored) |

## Empty data and out-of-range pages

`total == 0` (filter with no results, unread list emptied, backend returned empty) and `page_size == 0` both degrade to **1 page**,
with the current page always clamped to `[1, total pages]`:

```qml
Pagination {
    total: {{rows_len}}      // feed the model's `Vec::len()` directly; no extra clamp field for the pager
    page-size: {{page_size}}
    current: {{page}}
    show-total: true          // empty result still shows "0 items"; page cards show the single page "1"
}
```

::: warning Why this must not panic
`total` / `page-size` / `current` all flow through `set_attr`, which is exactly the `{{}}` binding restore entry ⇒ writing 0 into `total`
means **it crashes without any click or touch**. The old `page_count()` only handled the `page_size == 0` branch;
with `total == 0` it returned 0, so `clamp_current`'s `1.clamp(1, 0)` panicked on the spot (`min > max`).
The consequence wasn't a crash but **a frozen UI thread and `PoisonError`-polluted locks like `view_ref`**: the process survived, the window could still be dragged,
but the screen stopped repainting and responding to any click — such "non-crashing freezes" are harder to diagnose than outright exits.
Now `page_count()` and `clamp_current()` each carry a guard (the latter additionally `.max(1)`, protecting future total semantics).
:::

Business-side semantics: the pager's `total` **only computes page count**; the real count is presented by the `show-total` text, so in the empty state the two may disagree (the framework won't clamp the count to 1 just to "look like a single page"). The `*_count.max(1)` guards and dedicated `pager_total` clamp fields business code once added to dodge the panic can all be reverted to real values.

Gate tests (`pagination::tests`): `total_zero_via_binding_attr_does_not_panic`,
`page_size_zero_also_yields_one_page`, `empty_total_lays_out_as_single_page_with_real_count`.

For the pump-side equivalent guard (panics no longer silently freeze the screen), see [Application](application.md), "Panic boundaries of the UI message pump".

## Page-size panel viewport adaptation

With `show-size-changer: true`, clicking "N / page ▾" opens an options panel that is an **Overlay** (drawn at window level, doesn't scroll with content).
It now picks its side by viewport:

| Case | Panel placement |
|------|----------|
| Fits below the button | Anchored below the button (as before) |
| Not enough below, enough above | **Flips above the button's top edge** (same gap as below-drop, visually symmetric) |
| Neither side fits (very short window) | Clamped to the viewport bottom edge — **covering the button if needed, so options stay visible and clickable** |
| Right-side docking overflows horizontally | Clamped to the viewport right edge, never clipping option text |

Panel height = `options × 28 + 8` (120px for the default 4 options), width = `max(trigger button width, 96)`.

::: warning Why the old version "opened nothing"
The old implementation always anchored the panel **below** the trigger button, ignoring the window's bottom edge and parent container. In the standard "table + pager" layout the pager hugs the client-area bottom ⇒ the panel fell entirely off-screen; the user only saw the button flip to an up-arrow with no options visible — the entry was effectively broken (no acceptable business workaround except turning off `show-size-changer`).

The flip result is computed and pinned **at the moment the Overlay registers** (`size_panel_placed`): the Overlay's draw and hit closures capture the registration-time rectangle; recomputing per `elements()` afterwards would give two rectangles (the trigger button's layout changes with the expanded state) — "visible but unclickable". Collapsing (clicking the button again / picking an option / scrolling / clicking outside) discards the anchor; the next open recomputes.
:::

::: tip Where the viewport comes from
Top-level widgets use the window's logical size (`window_width/height`); widgets inside a `ScrollView` use the canvas logical size (Overlays already draw at window level). When either is 0 (the window hasn't received a resize yet) it's treated as "size unknown", falling back to the legacy anchoring without clamping — avoiding the panel being "clamped" onto the origin covering the whole pager.

A more thorough contract would have the Overlay host supply panel geometry uniformly (currently Select / Cascader / DatePicker / ColorPicker / TreeSelect each compute their own anchor, none flipping) — a cross-component refactor; this round only fixed Pagination.
:::

Gate tests (`pagination::tests`): `size_panel_flips_above_trigger_when_no_room_below`,
`size_panel_clamped_into_viewport_when_both_sides_tight`, `size_panel_clamps_x_into_viewport_right_edge`,
`overlay_entry_pins_flipped_geometry_for_hit_testing`, `unknown_viewport_keeps_legacy_anchor`.

## Imperative paging state survives full tree rebuilds

`total` / `page-size` / `current` are all `#[bind(skip)]`: they neither use the `{{}}` binding macro's automatic channel nor leave any model copy outside the DSL. Values written imperatively (backend `total_size`, your own page state) **live only in the widget instance**, and a full tree rebuild runs `widget_registry.clear()` then rebuilds from DSL ⇒ new instances return to DSL initial values.

Resize isn't the only rebuild trigger: **dynamic window creation** (`navigate_to_view` opening a new window / `open_modal_view`) and in-place navigation also run `build_widgets_for_view_sync` once more after view registration and `on_create`. Hence the classic failure: "paging state filled in `on_create` vanishes the moment the window shows" — the table has rows but the pager is back to page 1 with a wrong total.

Pagination now carries these three across rebuilds via the runtime-state self-description hook:

| Stage | Behaviour |
|------|------|
| Collect (before `clear()`) | `runtime_state_snapshot(bound_attrs)` claims items one by one: an item enters the payload only if it has **no `{{}}` binding** |
| Restore (after data RE-SYNC and binding replay) | Written in `total → page-size → current` order, then `clamp_current()` |
| Event baseline | At restore end `commit_snapshot()`: a rebuild is not user interaction and **must not** let the first post-rebuild click treat the DSL initial value as "before" and dispatch an extra `@change` / `@sizechange` |

::: tip Why per-item checks, not skipping the whole widget
The three items can be partially bound (e.g. `total: {{rows_len}}` while the page number is managed by business). A bound item belongs to the model; claiming it in the snapshot would overwrite the freshly replayed model value with the pre-rebuild old one; unbound items must still be carried over.
:::

The page number is clamped against the **carried-over total**; the `total == 0` empty state also degrades to 1 page (same semantics as above, no panic).

Gate tests (`pagination::tests`): `imperative_paging_state_survives_rebuild`,
`bound_paging_attrs_are_left_to_the_model`, `restored_current_is_clamped_to_restored_total`.

Fixed in the same batch: [Table row sets](table.md) and [List row sets](list.md).

## See also

- [Table](table.md)
- [Select](select.md)
