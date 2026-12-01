# GridView

## Overview

The GridView is a **model-driven 2D cell flow**: data comes from Rust model field bindings, cell appearance is defined by the `GridItemLayout` child template, cells wrap by column count and advance row by row, and vertical scrolling is built in when content exceeds the height.

How it differs from its two neighbours:

| Widget | What it is | When to use |
|------|--------|------------|
| [List](list.md) | Model-driven + virtualized **1D row flow** | Each entry takes a full row (messages, orders, contacts) |
| **GridView** | Model-driven + virtualized **2D cell flow** | Card walls, icon grids, albums, product tiles |
| [GridLayout](container.md) | **Static container** (children hard-coded in the DSL) | Fixed rows/columns such as form grids and tool panels — no model, no scrolling |

The GridView shares **the same data interface and the same virtualization base** (`visible_cell_range`) with List: `data:` / `model:` syntax, `$field` interpolation and event payloads are all identical — swapping a List for a GridView requires no Rust changes. The only difference is the "1D row flow → 2D cell flow" folding.

## Code examples

### Fixed column count

```qml
GridView {
    width: match_parent
    height: 240px
    columns: 4
    cell-height: 76px
    cell-gap: 8px
    data: {{grid_data}}               // bind Vec<AcListItem>
    @click: "click_grid_item"
    GridItemLayout {
        VLayout {
            height: 76px width: match_parent space: 4px padding: 8px
            Label { text: $index font-size: 12px color: #909399 }
            Label { text: $name weight: 1 font-size: 15px color: #303133 }
        }
    }
}
```

```rust
#[callback]
async fn click_grid_item(&mut self, index: usize, item_value: value::ItemValue<AcListItem>) {
    info!("cell {} = {:?}", index, item_value.as_struct());
}
```

### Adaptive column count (fewer columns on narrow screens)

Omit `columns` and set `min-cell-width` instead: wider container → more columns, narrower → fewer. **The column count is derived from width** — window resize / split dragging requires no app-side code.

```qml
GridView {
    width: match_parent height: 200px
    min-cell-width: 160px            // minimum cell width 160px; overflow reduces the column count
    cell-height: 64px
    item-count: 200                  // works without data too: static mode
}
```

## GridView Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| data | Data collection (binds `Vec<T>`; T needs `#[derive(FieldAccessor)]`) | — | — | — |
| item-count / count | Static cell count (draws empty cells without data, same as List) | number | — | — |
| columns | Explicit column count. When set, it wins and `min-cell-width` is ignored | number | ≥ 1 | unset = auto |
| min-cell-width | Auto mode minimum cell width: `columns = floor((available width + gap) / (min-cell-width + gap))` | number (px) | — | unset = 1 column |
| cell-width | Cell width. Unset = available width divided evenly by column count (never exceeds widget width) | number (px) | — | even split |
| cell-height | Cell height. When the `GridItemLayout` template declares `height`, the template wins | number (px) | — | 90px |
| cell-gap | Cell gap (same for both axes): extra spacing between adjacent cells; no gap after the last row/column | number (px) | — | 0 |
| background-color | Container background (falls back to list background; also the colour showing through `cell-gap` seams) | string | colour / gradient | theme |
| cell-background-color | Cell background (hover/selected colours take priority, see below) | string | colour / gradient | theme |
| border | Outer frame master switch; also accepts `1px solid #ccc` shorthand; `false` turns off only the frame | bool / shorthand | `true` / `false` | theme border |
| border-width | Border width | number (px) | — | 1px |
| border-color | Border colour | string | colour / gradient | theme |
| border-radius | Corner radius (applies to frame and each cell, clamped to half the cell's short side) | number (px) | — | 0 |
| id | Component string id | string | — | — |

::: tip Size semantics
- **Row pitch** = cell height + `cell-gap`; drawing / hit-testing / scroll ranges all advance by it (not by cell height alone).
- **Total content height** = row count × row pitch − `cell-gap`; no blank after the last row — scrollbar length and scroll limit share the same formula.
- Negative `cell-gap` is ignored (it would overlap cells and break hit-testing).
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

## GridItemLayout (child node)

| Description |
|------|
| Cell delegate template container. The factory takes its **first child node** as the cell template and instantiates it per data item; inside the template use `$field` for the current item's fields and `$index` for the index. Writing `GridItemLayout { Label { … } }` directly (no outer layout) also works — then the template is that `Label`. |

Supported template shapes:

- `Label` / `Text`: a single text line inside the cell, supporting `$field` / `{{field}}` / `$index`, `font-size`, `color` (gradient allowed), `h-align` (defaults to **center**). **No overflow ellipsis** — this widget has no `elide`; text wider than the cell is clipped outside it. To truncate, shorten the copy or widen `min-cell-width`;
- `Image`: `$field` in `src` is interpolated before loading; images scale proportionally and centred within the cell box, bitmaps cached by path (ten thousand cells sharing one image decode it once);
- **One level of** `VLayout` / `HLayout` / `BoxLayout` / `GridLayout` / `FrameLayout`: the two mainstream shapes — image above text, or image left of text.
  Main-axis distribution reuses the **same** `layout_util` semantics as the List row template (`space` / `padding-*` / `justify-content` / `weight`);
  cross-axis uses `layout_util::v_shift` / `h_shift`.

::: warning Template height decides the row pitch
If `GridItemLayout` itself or its first child declares `height` ⇒ that value takes **priority over** `cell-height` as the row pitch.
When the two disagree, the symptom is "gaps between cells bigger/smaller than expected". Write it in exactly one place (recommended on the template — edit the template to change the row height).
:::

## GridView Events

| Event | When | Callback |
|--------|----------|----------|
| @click | A cell is hit on release (cell level) | `event.item_index` = **source data index**; `event.item_data` = the cell's `display_value`; `event.item_data_any` downcasts to the bound data struct |
| @select / @change / @scroll / @drop | Same family of data-widget event names as List / Tree / Table (registered in catalog), **not dispatched in this first version** | — |

## Virtual visible range

Each frame walks only **the cells that need drawing**: the cell loop bounds come from the repo-wide single virtualization formula
(`visible_cell_range` in `huiyu-gui-core/src/component/virtual_view.rs`), not the total cell count.

| Input | GridView value | Note |
|------|-----------------|------|
| Total cell count | `effective_cell_count()` | Same source as `data.len()` / `item-count` |
| Column count | `column_count()` | **Always ≥ 1**: returning 0 makes the base yield an empty range ("not a single cell drawn") — the hardest bug shape |
| Row pitch | `row_pitch()` = cell height + `cell-gap` | The same ruler used for drawing / hit-testing |
| Viewport height | Widget `height` | Scrollbar thumb length and scroll limit share `content_extent()` |
| Scroll offset | `scroll_offset` | The range shifts with it |
| Buffer | 1 row above and below | Covers the half-row at the viewport top; extra cells fall outside the clip and are pixel-invisible |

The base **clamps range boundaries to whole rows** (`start`/`end` multiplied by column count then truncated to total cells): a half-exposed row paints the whole row, otherwise the grid's right edge loses a column. With 10,000 cells / 200px viewport / 80px row pitch, each frame walks about 6 rows × columns of cells.

::: warning Do not write a second clipping logic
App-side code (and any future widget) must **not** add private viewport checks beyond `if row >= start && row < end { … }` —
"scrollbar moved but cells didn't", "clicked this cell but the previous one highlighted" all come from drawing and hit-testing using different math.
:::

### Structural readout `virtual_stats()`

Shares the same return struct `virtual_view::VirtualStats` as [List](list.md) / [Tree](tree.md); here `total` is the **cell count** (not logical rows):

| Field | GridView value |
|------|-----------------|
| `total` / `walked` / `first` | `effective_cell_count()` / `visible_cells().len()` / `.start` |
| `offset` / `max_offset` | `scroll_offset` / `get_max_scroll_offset()` |
| `extent` | `content_height()` (logical rows × `row_pitch()`, no trailing gap) |

`walked` naturally includes the column count, so it is "cells actually instantiated this frame" — more trustworthy than a self-estimate `ceil(height / row_pitch) × columns`, which misses the base's **whole-row clamping** step (a half-exposed row paints the whole row). Read-only, no state changes.

Gold test `virtual_stats_mirror_the_single_visible_range_formula`: field-by-field identical to `visible_cells()`;
see the 2000-item fixed-column segment in example `ui/ac/m93_perf_probe`.

## Index semantics (important)

| Outlet | Reports | Note |
|------|--------|------|
| `event.item_index` (@click) | **Source data index** | The callback uses it to index the model's `Vec` |
| `event.item_value` / `item_data_any` | The **data record** for that cell | Same source as above |
| `get_selected_index()` | **Source data index** | Matches List's D5 semantics; stable when a sort/filter proxy is added later |
| `$index` in the template | **View cell number** | "Which cell on screen" |
| Hover highlight | **View cell number** | Projection of the mouse position |

The first version has no sort/filter proxy, so **source index == view cell number** (the distinction exists so semantics don't change when a proxy is added).

## Interaction and scrolling

| Interaction | Behaviour |
|------|------|
| Mouse wheel / touch swipe | Whole grid scrolls vertically, immediate positioning (see trade-offs below) |
| Dragging the right scrollbar | 1:1 direct positioning; synthetic wheel deltas are swallowed while dragging (prevents 2× speed stacking) |
| Pressing a cell | Only records "pending commit"; selection and @click dispatch happen on the **MouseClickEvent after release** ⇒ press-drag-scroll never accidentally selects a cell |
| Clicking a cell gap | Counts as an extension of the previous cell (never a dead click); positions beyond the column count don't hit (right-side blank of an unfilled last row is not a cell) |
| Hover | Per-cell highlight; background priority **selected > hover > `cell-background-color` > theme** |

## Known trade-offs and gaps (honestly registered)

The first version deliberately does only "compiles, scrolls, clicks, virtualizes". The following are **not implemented**, not "supported":

- **`height: wrap_content` does not grow with content**: the layout layer has no `wrap_content` estimation branch for this widget; you get the default height (50px). **Write an explicit pixel height** — this widget is "fixed-height viewport + internal scrolling", same as List.
- **No progressive / inertia animation**: wheel deltas position immediately. List's `scroll-easing` / `scroll-inertia` `ScrollAnim` pump has no branch for GridView (enabling it would touch three animation drive points in the registry); not done in v1.
- **No sort/filter proxy**: D5's `sort-by` / `filter-by` currently exist only on List; this widget has no such attributes
  (the catalog's `GridView` attribute table is registered from actual factory consumption points — not registered = not there).
- **No row drag reordering** (`draggable`) and no OS file drop-in (`drop-target`).
- **No empty-state text**: empty `data` ⇒ 0 cells drawn (background + frame stay, no thumb), no `empty-text` / `demo-when-empty`.
- **No keyboard or accessibility**: not in the focusable whitelist (`focus_util::is_focusable_tag`) — that whitelist lists only widgets with real keyboard semantics, and this widget has no arrow-key / Enter selection semantics yet; also no `accessible-role` default. For keyboard access use List.
- **Embedded support covers ScrollView only**: GridView inside a ScrollView content area has press / hover / wheel / release-commit / reset wired; but **not** inside Tab pages or Splitter panels, and no host forwarding for dragging the grid's own scrollbar
  (same as embedded List — scrollbar dragging works only at top level).
- **No imperative by-id facade**: List has `global_api::with_list_by_id`; there is no `with_grid_by_id` yet.
  For imperative data changes use the `data:` binding (recommended) or `with_widget_by_id::<GridView, _>`.
- **Runtime-state self-description not wired**: a grid fed only via `with_widget_by_id` with no `data:` binding in the DSL will be empty after a full tree rebuild (resize / DPI / hot reload). **Using `data:` binding avoids this entirely**
  (the rebuild path re-pushes from the model).

Gate tests (`grid_view::tests`):

| Test | Pinned fact |
|------|------------|
| `column_count_never_zero_and_prefers_explicit` | Explicit `columns` wins; auto derivation correct; invalid width degrades to 1 column, not 0 |
| `ten_thousand_cells_only_walk_the_visible_range` | 10,000 cells walk only on-screen rows; rects reaching draw instructions stay constant-order |
| `virtual_stats_mirror_the_single_visible_range_formula` | Public readout matches the base range field-by-field (2000 items / 4 columns / deep-scroll segment) |
| `scrolled_to_bottom_paints_the_last_cell_row` | Scrolled to bottom, the range end is exactly the last row (no missing tail, no extra blank screen) |
| `hit_test_resolves_row_and_column` | Row/column back-calculation is the inverse of draw rects |
| `empty_or_degenerate_geometry_draws_no_cells_and_no_thumb` | Empty data / zero height / zero pitch draws neither cells nor thumb |
| `click_commits_source_index_and_scrollbar_press_selects_nothing` | Commit happens press→release with source index; pressing the scrollbar selects nothing |
| `dsl_grid_attrs_reach_fields` | DSL attributes reach fields through the factory arm (end-to-end) |
| `delegate_cells_render_interpolated_text` | Delegate templates render interpolated results, not literal `$name` |
| `host_registers_grid_in_mouse_paths` | The registry hover whitelist and ScrollView interaction whitelist both include this widget (missing one = silent failure) |
| `factory_skips_delegate_template_tag` | `GridItemLayout` is in **all five** factory template-skip arms (missing one builds the template as a real widget / draws ghost blocks) |

## See also

- [List](list.md) (1D row flow + sort/filter proxy + row dragging)
- [Table](table.md)
- [GridLayout container](container.md)
- [ScrollView](scrollview.md)
