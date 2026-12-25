# List

## Overview

The List renders a data set with a templated approach. Data is bound to a Rust model field, and item layout is defined by the `ListItemLayout` child template; inside the template, `$field` references the current item's field and `$index` references the row number.

## Code Demo

### Basic Usage

```qml
List {
    width: match_parent
    height: 260px
    item-height: 40px
    data: {{data}}               # binds Vec<ZooData>
    ListItemLayout {
        HLayout {
            height: 40px
            space: 8px
            Label { text: $index }
            Label { text: $name weight: 1 }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooData {
    pub id: u64,
    pub name: String,
}

#[callback]
async fn click_list_item(&mut self, index: usize, item_value: value::ItemValue<ZooData>) {
    info!("item {} = {:?}", index, item_value.as_struct());
}
```

### Static Item Count

Without bound data, use `item-count` to declare the number of items, with the template rendering placeholder content.

```qml
List {
    width: match_parent
    height: 200px
    item-count: 10
    ListItemLayout {
        Label { text: "Item" }
    }
}
```

## List Attributes

| Attribute | Description | Type | Options | Default |
|------|------|------|--------|--------|
| data | Data collection (binds `Vec<T>`; T requires `#[derive(FieldAccessor)]`) | — | — | — |
| item-count / count | Static item count | number | — | — |
| item-height | Fixed height per item | number (px) | — | — |
| row-gap | Row gap: extra vertical space between adjacent rows (row height itself unchanged, nothing after the last row) | number (px) | — | 0 |
| background-color | Background color | string | colors | — |
| border | Outer-frame master switch; may also be the shorthand `1px solid #ccc` (giving width and color together); `false` turns off only the outer frame, not row lines | bool / shorthand | `true` / `false` | — |
| border-width | Border width | number (px) | — | 1px |
| border-color | Border color | string | colors | theme color |
| border-radius | Corner radius | number (px) | — | 0 |
| row-line | Row divider switch (horizontal line at each row's bottom edge); writing either `row-line-color` / `row-line-width` also enables it | bool | `true` / `false` | `false` |
| row-line-width | Row divider width | number (px) | — | 1px |
| row-line-color | Row divider color (gradients supported); falls back to `border-color` → theme border color when unset | string | colors / gradients | theme color |
| scroll-easing | Smooth-scroll (easing) curve switch: wheel/touch step inputs tween to catch up | string | `on` / `off` | `on` |
| scroll-inertia | Inertia (fling) switch: after continuous scrolling and release, glides with exponential decay of the final velocity | string | `on` / `off` | `on` |
| :hover block | Item hover background (background-color) | — | colors | theme color |
| :clicked block | Item selected (locked) background (background-color) | — | colors | — |
| elide | Ellipsis direction for **in-row Label text** exceeding the row width (single line, same source as Label) | string | start / middle / end / none | none |
| max-lines | Maximum lines for in-row Label text (`0`=unlimited; row labels are single-line; `>0` truncates and adds `…` per elide) | number | ≥ 0 | 0 |
| empty-text | A single hint line drawn in the center of the content area when data is empty (blank-only treated as unset) | string | — | unset = nothing drawn |
| demo-when-empty | Whether to fall back to a 5-row template **preview** when data is empty (for docs / design-time layout inspection, see below) | bool | `true` / `false` | `false` |
| sort-by | Sort field name (compares that item's `$field` value; falls back to `display_value()` when unset or unavailable). Empty = no sorting | string | field name | unset |
| sort-order | Sort direction, effective only when `sort-by` is written | string | `asc` / `desc` | `asc` |
| filter-by | Filter-match field name. Empty = compares `display_value()` | string | field name | unset |
| filter-text | Filter keyword (case-insensitive "contains"). Empty = no filtering (returns to full data, not a blank screen) | string | — | unset |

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

## Row Dividers and Border

Row dividers are **not drawn by default** (preserving the existing list look); all three forms enable them:

```qml
// 1) Enable lines only; color/width default (fallback border-color → theme border color)
List { row-line: true ... }

// 2) Configure color or width only: either one means "draw this line family"
List { row-line-color: #ebeef5 ... }

// 3) Full styling
List { row-line: true row-line-width: 1px row-line-color: #ebeef5 ... }
```

Lines are drawn flush to each row's bottom edge, scroll with content, and are clipped to the List bounds; `row-line: false` wins (even with color/width configured).

The outer frame and row lines are independent:

```qml
// Row lines without an outer frame
List { border: false row-line: true row-line-color: #ebeef5 ... }

// Outer frame fully given by the shorthand
List { border: 1px solid #dcdfe6 border-radius: 8px ... }
```

## Row Gap (row-gap)

```qml
List { item-height: 44px row-gap: 6px row-line: true row-line-color: #ebeef5 ... }
```

`row-gap` only widens **the gaps between rows**, not the rows themselves:

| Item | Contract |
|------|------|
| Row height / row background / row content / row divider | Still `item-height` (or the row template's `height`); unaffected by the gap |
| Row step | Row height + `row-gap`; rendering and hit/hover/drag-insertion-line all advance by it |
| Total content height | Item count × step − `row-gap`; no blank after the last row |
| Gap appearance | Shows the List background (`background-color`, or the list background when unset). Normal rows' background shares the same source by default, so **at rest you only see "larger row spacing"**; to see divider bands, add `row-line` lines, or make row backgrounds differ (`:hover` / `:clicked` highlights only cover the row height, so gaps become visible on hover/selection) |
| Clicking a gap | Counts as an extension of the previous row; never unclickable |

Negative values are ignored (they would make rows overprint each other and break hit reverse-mapping). Without `row-gap`, behavior is identical to the old version.

## Empty Data (empty-text / demo-when-empty)

**Empty data draws 0 rows by default**, consistent with Table / Tree's empty-state contract:

```qml
// Empty result shows one centered hint (placeholder color, font size 14)
List { data: {{rows}} empty-text: "暂无未读消息" item-height: 44px }
```

The pre-change contract was "no data + row template present ⇒ unconditionally fall back to drawing 5 rows", and the row template's field interpolation is skipped entirely when `data` is empty ⇒ those 5 rows painted **the template literals themselves** — in practice, 5 rows of "`$info　$time`" with row lines and hover highlights, looking like garbage or leftover dev code, and users would take them as real messages.

| Form | Empty-data behavior |
|------|----------------|
| Nothing written | 0 rows: base + outer frame unchanged (the frame never disappears due to empty data), no text drawn, no scrollbar |
| `empty-text: "…"` | 0 rows + one hint line in the center of the content area; `empty-text` participates only when row count is 0; with data, not a single pixel is drawn |
| `demo-when-empty: true` | Draws a 5-row template preview (for docs / design-time layout inspection); row height, hit testing, hover, and drawing on the same contract |

::: warning `demo-when-empty` paints template source onto the screen
Those 5 rows have no data to interpolate; what you see is the raw markers like `$info` / `{{name}}`. It is an **explicit** dev-preview
switch; do not write it on real data-driven pages. To leave content for empty data, use `empty-text` (or push one placeholder row of business data yourself,
but then pagination and selection will count that row as a real item).
:::

Gate tests (`list.rs`): `empty_data_draws_no_rows_and_never_leaks_template_source`,
`demo_when_empty_restores_preview_rows_only_when_asked`,
`empty_text_draws_one_centered_hint_only_for_empty_data`, `dsl_empty_state_attrs_reach_fields`.

## ListItemLayout (Child Node)

| Description |
|------|
| The list item template container. Its first child is the item layout template, instantiated per `data` entry; inside the template use `$field_name` for the current item's field and `$index` for the row number. |

::: tip Vertical Alignment Within Items (v-align)
`v-align` on the template's `HLayout` applies to the whole row of children: children shorter than the row height (e.g. a 28px `Button` in a 40px row) center within the row,
with hit area synced to drawing (the button's lower edge is clickable; the row's top whitespace is not). A child's own `v-align` overrides the template declaration; when neither is written, the old behavior holds —
"leaves flush top, nested layouts centered in the row".

```qml
ListItemLayout {
    HLayout { height: 40px width: match_parent padding-left: 8px v-align: center
        Label { text: $name weight: 1 height: match_parent v-align: center }
        Button { text: "查看" width: 60px height: 28px @click: "click_list_item" }
    }
}
```
:::

## List Events

| Event | Trigger | Callback args |
|--------|----------|----------|
| @click | Clicking an item (item-level) | `event.item_index` = item index; `event.item_data` = that item's display_value; `event.item_data_any` downcastable to the bound data struct |
| Template component's @click | When an interactive component with a handler inside an item is clicked | An extra @click is dispatched, `event.value` = the child component's handler name, carrying the same `item_index` / `item_data` |

::: tip
In callbacks, get the index via `event.item_index` and the clicked item's full data via `event.item_data_any` downcast; if the click lands on a child component with a handler inside the item template, an extra @click with `event.value` = handler name is dispatched.
:::

::: warning @click Fires Every Time; No Dedup of "Re-Selecting the Same Item"
Every hit on an item **unconditionally** updates `selected_index` and dispatches an `@click`, even when clicking the already-selected item (unlike **Tab** /
**RadioGroup** — those only fire `@change` when `selected_index != old_index`, i.e. the selection actually **changed**).

Using List as a **category / navigation sidebar** (clicking switches right-side content) means repeated clicks on the same category trigger multiple callbacks; if the callback also does `update_region` whole-tree rebuild,
rapid clicking queues multiple rebuild messages and repeatedly rebuilds the same subtree (once observed as "switching to the self-drawn surface page rebuilt the waveform blank", see [Canvas/Surface Redraw Contract](canvas.md)).

**Recommended app-layer dedup** (without changing framework semantics): record the current page index in the view model and `return` early in the switch callback when "the index did not change".
See `huiyu-gui-example`'s `ac/all_components`: `apply_category(index)` starts with `if index == self.current_page { return; }`.
:::

## Data Source Swaps and Selection State

Selection, hover, and "pending release click" are all recorded by **row index**, valid only for the current batch of data. When `data` is re-pushed (category switch, filtered search, add/remove items):

| Case | Row-level state handling |
|------|--------------|
| Row count changed | Selection and hover cleared together — the same index now points to another item; keeping it would "cross-wire" onto the same-numbered row of the new data |
| Row count unchanged (in-place refresh) | Selection and hover retained, bounds-guarded only; release still commits the click as usual |
| Content became shorter, scroll offset out of bounds | Offset auto-clamped to the new scrollable max, avoiding exposed blank and globally shifted hit rows |

If you still need to stay on a specific item after a data swap, re-specify via the imperative channel after the data push, rather than relying on stale index leftovers:

```rust
global_api::with_list_by_id("ac_category_list", |list| list.set_selected_index(index));
```

## Scroll Easing and Inertia

List's built-in vertical scrolling (mouse wheel / Android touch-drag-synthesized wheel deltas) plugs into the same scroll-animation state machine as
[ScrollView](scrollview.md) (FOLLOW catch-up + fling inertia) by default:

| Interaction | Behavior | Controlled by |
|------|------|----------|
| Wheel steps / touch drag | Deltas first merge into the animation target, then catch up along an exponential smoothing curve | `scroll-easing` |
| Release after continuous scrolling | Samples the final velocity for an inertial glide, decaying exponentially to a natural stop (no bounce at edges) | `scroll-inertia` |
| Dragging the right scrollbar thumb | 1:1 direct placement; scroll animation is cancelled and swallowed during drag (prevents 2× stacking) | — |

With both `scroll-easing: "off"` and `scroll-inertia: "off"`, the old "instant placement" behavior returns (each step lands immediately, no tweening). A List nested in a ScrollView shares the host's `scroll-speed` multiplier, with the host driving its scroll animation frame by frame.

## Virtual Visible Range

Each frame, List walks only **the rows that should be drawn**: the row loop's upper bound comes from the repo's single virtualization formula
(`visible_range` in `huiyu-gui-core/src/component/virtual_view.rs`), not the data item count. Before, it was a
`for i in 0..count` full loop + per-row `continue` skip ⇒ ten thousand rows still ran ten thousand iterations; now rows outside the range are **never visited**, saving the traversal itself (including per-row text measurement and template positioning).

| Input | List-side value | Notes |
|------|-------------|------|
| Total rows | `effective_row_count()` | Includes the [demo-when-empty](#empty-data-empty-text--demo-when-empty) fallback preview rows, same contract as drawing/hit testing |
| Row step | `item-height` (or row template `height`) + `row-gap` | **Not the row height** — passing only the row height makes lists with `row-gap` miss one row at the last visible slot, see [Row Gap](#row-gap-row-gap) |
| Viewport height | Component `height` | Scrollbar thumb length and scrollable max share the same `content_extent()`, so the three never fork |
| Scroll offset | `scroll_offset` | What the [easing / inertia](#scroll-easing-and-inertia) animation advances each frame; the range translates with it |
| Buffer | 1 row top and bottom | Covers the half row at the viewport top and inertia overshoot; extra rows fall outside the clip region, pixel-invisible |

::: warning Do Not Write a Second Clipping Rule
Application code (and future components) must **not** write private viewport criteria like `if y < top || y > bottom { continue; }` —
"the scrollbar moved but rows did not" and "clicking this row highlights the previous row" all stem from drawing and hit testing computing separately. When you need the range,
use the same outlet (row range / row-top y / hit row number are mutually inverse, pinned by golden tests).
:::

Other behavioral differences (registered honestly):

- `item-height: 0` (or illegal) ⇒ the range is empty, **no rows drawn at all**, rather than overprinting all rows at one position;
- The range may **include** one or two more rows than the old criterion (buffer rows), visually unchanged;
- With 10,000 rows / 400 viewport / 50 row step, each frame walks about 10 rows (standing golden test
  `ten_thousand_rows_only_walk_the_visible_range` pins both "range row count" and "rows actually reaching draw commands");
- Zero regression pinned by `visible_range_covers_every_row_the_old_clip_drew`: rows the old criterion would draw are always inside the new range.

### The Structural Reading Outlet `virtual_stats()`

"How many rows did this frame actually walk" also needs to be readable **outside the component** (performance comparison pages, telemetry, business-side
"N items total · M rows rendered this frame" echo). Estimating via `height / item-height` means copying the formula a second time — it would not track
`row-gap`, the buffers, or the [D5 proxy tier](#sort-and-filter-proxy), and would eventually fork from drawing. Hence the three (`List` / [Tree](tree.md) / [GridView](grid_view.md)) share **one read-only echo outlet**:

```rust
let s = global_api::with_widget_by_id::<List, _>("ac_list", |l| l.virtual_stats());
```

Returns `virtual_view::VirtualStats` (six fields, all **assembled** from the existing outlets in the table above, zero new formulas):

| Field | Meaning | Contract source |
|------|------|----------|
| `total` | View row count (≤ source count after the proxy takes effect; **not** the data count) | `effective_row_count()` |
| `walked` | Rows actually walked this frame | `visible_row_range().len()` |
| `first` | Index of the range's first row | `visible_row_range().start` |
| `offset` / `max_offset` | Current / scrollable-max offset | `scroll_offset` / `get_max_scroll_offset()` |
| `extent` | Total content height | `content_height()` |

Plus `walk_ratio()` (= `walked / total`; returns `0.0` instead of NaN when `total == 0`). **Read-only, mutates no state**;
`pub` on `List` rather than `pub(crate)` because its very reason to exist is to hand the range to external auditors.

Golden test `virtual_stats_mirror_the_single_visible_range_formula`: it asserts **same-source-ness** (readings equal `visible_row_range()` field by field) rather than specific values —
values may legitimately change with buffer adjustments; same-source-ness may not. Consumer-side demo: `ui/ac/m93_perf_probe` in `huiyu-gui-example` (100 vs 10,000 rows side by side).

## Sort and Filter Proxy

The most common way to "sort by name / search a list" is sorting the `Vec` in a callback and pushing it back to the model. That path costs twice:
it **mutates the business data's own order** (other screens receive the sorted table), and every sort clones the whole table. Instead, List builds a `view → source` mapping table **inside the component**, without moving a single row of data:

```qml
List {
    data: {{rows}} item-height: 40px
    sort-by: "name" sort-order: "desc"      // display sorted by the name field, descending
    filter-by: "name" filter-text: {{keyword}}   // keyword from the search box, bindable
    ListItemLayout { Label { text: $name } }
}
```

| Contract | Description |
|------|------|
| The data itself | **Never reordered**. `rows` keeps its original order in the model; the proxy is just an index table (`RowProxy`) |
| Order of application | **Sort first, then filter** — filtering is "picking what to view from the sorted view"; reversed, searching would shuffle the order again |
| Comparison tier | Field values that fully parse as numbers compare numerically, otherwise as text; **the numeric tier always sorts before the text tier** (mixed columns never interleave) |
| Turning it off | Empty `sort-by` = cancel sorting, empty `filter-text` = cancel filtering; both return to full original order (not an empty list) |
| Nothing written | The mapping lands in the `identity` tier and **allocates no** `Vec` ⇒ existing lists run not one extra line of code |
| Interaction with virtualization | Filtered row count, total content height, and scrollable max are all computed by **view row count** via [D2's same outlet](#virtual-visible-range) ⇒ "filtered to 3 rows yet a screen of blank can still be dragged out" cannot happen |

### Index Contract (Important)

Once the proxy is active, "which row" and "which data item" are no longer equal; the four outlets have clear ownership:

| Outlet | Reports | Reason |
|------|--------|------|
| `event.item_index` (@click) | **Source data index** | Callbacks use it to index the model's `Vec`; reporting the row number would point at the wrong item after reordering |
| `event.item_data` / `item_data_any` | The **data item** for that row | Same source as above |
| `selected_index` (incl. `set_selected_index`) | **Source data index** | Selection follows the data: after sorting, the highlight stays on the same item rather than jumping to another row |
| `$index` in the row template | **View row number** | It states "which screen row"; reporting the source index would paint jumping numbers like 1, 3, 7 |
| Hover highlight | View row number, and **invalidated immediately on reorder / filter** | Hover is a projection of the mouse position; without clearing, "after sorting, the old row still holds the hover color" appears |

The imperative channel works too (`field` takes the field name, empty string cancels):

```rust
global_api::with_list_by_id("ac_list", |l| l.set_sort("name", "desc"));
global_api::with_list_by_id("ac_list", |l| l.set_filter("name", "ali"));
```

The authoritative read for "how many rows remain in the view" is `List::effective_row_count()` (equals `item_count` when unfiltered; identity tier costs nothing):
business code should use it for "N items / M hits" echoes, **not** re-implement the contains match — two criteria will eventually fork.

Live demo: the "Lists & Trees" category page in the example app (the tail segment of `huiyu-gui-example/assets/ui/ac/list_tree.ui`):
`sort-by` / `sort-order` / `filter-by` on the DSL, the search box's `@input` delivering keywords via `set_filter`,
two buttons toggling `sort-order`, and a status line echoing "source count unchanged · N view rows · first row is…" — sorting and filtering never touch the bound `Vec`.

::: warning Three Known Trade-offs (contracts, not defects)
- **Row drag-reorder does not work while the proxy is active**: `draggable`'s reorder write-back requires a one-to-one "view position == source position" mapping,
  which the proxy exists precisely to negate. In this state `reorder_row` early-returns (data and mapping untouched); to drag, clear `sort-by` / `filter-text` first.
- **`Tree` does not take this proxy**: tree row order is "pre-order traversal of expansion state", which combined with sort/filter order cannot define a stable parent-child relation
  (where do children attach when the parent is filtered out). Tree search uses its own existing filtering path, see [Tree](tree.md).
- Filtering is a **contains match** (case-insensitive), no tokenization, no regex; for more complex criteria, pre-filter business-side before pushing `data`.
:::

Gate tests (`list::tests`): `proxy_stays_identity_until_asked_and_releases_the_table`,
`sort_by_maps_view_rows_without_touching_the_data`, `filter_narrows_rows_and_scroll_geometry_together`,
`sort_then_filter_keeps_sorted_order_inside_the_filtered_set`,
`click_reports_source_index_and_selection_follows_the_data_not_the_row`, `render_paints_rows_in_the_proxied_order`.

## Row Drag Reorder (Automatically Handled by the Framework)

List declares itself as a **same-source default drop target**, so a single DSL line `draggable: true` (no need for `drop-target`, nor `@drop` write-back code) yields the complete row-drag reorder experience:

| Phase | Behavior |
|------|------|
| Drag start | Press on a row and move beyond the 4px threshold → dispatches `@dragstart`, a ghost image of the row's content follows the cursor |
| Dragging | The insertion line follows the cursor (crossing a row boundary swaps the insertion slot); auto-scrolls near the container's top/bottom edges; dispatches `@dragover` along the way (`item_index`=insertion slot) |
| Release | The component reorders internally by the insertion slot and redraws immediately; selection / hover highlights move with the dragged row |
| Write-back | The framework writes the same move back to the model field bound to `data`; the model remains the authoritative source (the dragged order survives window-resize whole-tree rebuilds) |

`@drop` still dispatches (`source_index`=dragged row's original index, `item_index`=insertion slot, `item_data_any`=that row's full data);
the app side may keep listening for extra actions. Dropping back into the row's own adjacent slot counts as "no reorder": data untouched, no model write-back, but `@drop` still fires.

::: warning Prerequisite for Model Write-Back
The `field` in `data: {{field}}` must be a `Vec<T>` field of the view struct — the `#[view]` macro generates the write-back arm only for `Vec<T>`
(scalar fields and Select's options fields get no write-back; the framework only reorders within the view, and the next data sync drags the order back).
:::

Cross-component drag-and-drop (dragging List rows to other `drop-target` components) is not auto-handled; landing semantics remain fully owned by the app-side `@drop` callback.

## Keyboard / Accessibility

- **Focus**: `List` is in the focusable whitelist, reachable via `Tab`/`Shift-Tab`, with the registry drawing the generic focus ring; per-item `focusable: false` opts out.
  Arrow keys/Enter row selection remains List's own existing logic.
- **Accessibility**: default `role=list`; item-level semantics not expanded (beyond the accessibility minimal set). `accessible-name`/`accessible-role`/`accessible-hidden` can be written.
  See [Keyboard Focus Navigation](focus_navigation.md) · [Accessibility](accessibility.md).

## Imperative Row Sets Survive Whole-Tree Rebuilds

Rows pushed via `with_widget_by_id::<List, _>(id, |l| l.set_data(rows))` (or `set_data_boxed`) live only in the component instance:
the DSL has no `data:` binding and the model holds no such collection. After a whole-tree rebuild (resize / DPI / hot reload, and **the second build after dynamic window creation and in-place navigation following `on_create`**), the new instance's `data` is empty ⇒ **the whole list goes blank** (only the `empty-text` hint remains).

List now moves this row set via the runtime-state handover hook, with the same contract as [Table](table.md#imperative-row-sets-survive-whole-tree-rebuilds):

- **Only the row set moves, not selection / hover / pending click**: they are stored by row index, and the previous section's "row count change invalidates" is the existing contract — moving them would cross-wire the highlight onto other rows (re-injection goes through `set_data_boxed`, which naturally clears these states when the row count changes).
- **Claim criterion**: `data` has no `{{}}` binding and is non-empty; bound lists belong to the model, and the rebuild path re-reads them from `view_ref`.
- **Re-injection guard**: re-fill only when the new instance still has no rows (this hook runs after data RE-SYNC and binding replay; model rows win).

Gate tests (`list::tests`): `imperative_rows_survive_rebuild`, `bound_rows_are_left_to_the_model`,
`empty_list_hands_over_nothing`.

## Row Clicks Commit Inside Overlay Hosts Too

List's row click is a **release-commit** semantic (same source as touch-scroll non-mistouch): pressing only writes `pending_press` (`handle_mouse_pressed` in `list.rs`),
and what actually lands the selection and dispatches `@click` is the commit pump where `app.rs` calls `WidgetRegistry::commit_pending_list_clicks` in a separate
`MouseClickEvent` after release. The old implementation only traversed `self.widgets` top level + one ScrollView layer ⇒ **a List inside Dialog / Drawer / Tab content children rendered but clicking did nothing**
(no selection landed, no `@click` dispatched, no error either); the same shape existed on the `GridView` side.

The fix completes this: both pumps, `commit_pending_list_clicks` and `reset_all_list_pending`, now **descend via the `Widget::host_content_children` hook** — any top-level item implementing the hook gets this pass. The criterion and collection re-injection penetrating overlays, child `@click` looked up by id, and overlay reclaim belong to the same family:
**once registration is complete, outlets must not recognize only the main table**. A new overlay host only needs to override `host_content_children` and this pump takes effect automatically, no core changes needed.

Coverage list and exceptions:

| Host | Covered? | Notes |
|---|---|---|
| Dialog | ✅ | `dialog.rs` overrides `host_content_children` |
| Drawer | ✅ | `drawer.rs` overrides `host_content_children` |
| Tab | ✅ | `tab.rs` overrides; when a page is in a scrolled state (`pane_scroll != 0`), the host reports an empty table by self-description and the pump falls back to the old chain |
| Nested in ScrollView | ✅ | Via the existing `ScrollView::commit_pending_list_clicks` inner channel |
| **FloatLayout** | ❌ | **Does not override `host_content_children`** ⇒ not applicable this round; hooking the hook later grants benefits automatically |

Dirty conversion shares the `end_host_scope` contract: child ids are not in the real main table, so adding them to `dirty_widgets` paints nothing
(harmless but idle); the commit pump instead sets `overlay_dirty = true`, redrawing the host's Overlay layer as a whole, landing the selection/hover colors that frame. `GridView` shares this pump with `List` and is completed together.

> **tip**: if FloatLayout must host a candidate list with per-row commits, use Dialog or Drawer instead (both wired into this pump),
> or add a `host_content_children` override to FloatLayout per the protocol; purely read-only display can keep using FloatLayout.

Gate tests (`widget_trait::host_scope_content_tests`):
`dialog_child_list_click_commits_on_release`, `drawer_child_gridview_click_commits_on_release`,
`reset_all_list_pending_clears_host_children_stale_pending`,
`pump_traverses_host_hook_not_hardcoded_widget_type` (the last one pins the contract "the pump follows the hook only, never hardcoded widget types";
custom probe widgets benefit immediately ⇒ future new hosts auto-connect by overriding the hook only).

## Related Components

- [Unified layout contract: padding-* / space / hidden / weight](container.md#unified-layout-contract-of-self-drawn-containers)
- [Table](table.md)
- [Tree](tree.md)
- [ScrollView](scrollview.md)

## Model row access

Fixed-height List bindings without sort/filter copy visible payloads first and fetch offscreen rows on demand. Unrelated dirty fields do not fetch data. Lightweight handles remain O(n); sort/filter and variable-height measurement retain full snapshots. An uncached offscreen read can temporarily be unavailable while the model lock is busy.
