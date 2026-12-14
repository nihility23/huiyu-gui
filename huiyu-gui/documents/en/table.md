# Table

## Overview

The Table displays multiple rows of similarly structured data, supporting sorting, comparison, and other operations. Columns are declared by `Column` child nodes; row data is bound to Rust model fields.

## Code Demo

### Basic Table

```qml
Table {
    width: match_parent
    height: 240px
    data: {{table_data}}      # binds Vec<ZooTableData>
    Column { field: "name"  title: "Name" width: 150 }
    Column { field: "age"   title: "Age"  width: 80 }
    Column { field: "city"  title: "City" width: 200 }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTableData {
    pub name: String,
    pub age: u32,
    pub city: String,
}
```

### Editable Cells

After setting `editable: true` on a `Column`, double-clicking a cell in that column enters edit mode.

```qml
Column { field: "city" title: "City" width: 200 editable: true }
```

To make every column of the table editable, set `editable: true` on `Table` directly (equivalent to adding `editable: true` to each column).

```qml
Table {
    data: {{table_data}}
    editable: true
    Column { field: "name" title: "Name" width: 150 }
    Column { field: "age" title: "Age" width: 90 }
}
```

### Custom Row Template

For complex row layouts, use the `TableRowLayout` child template (inner components read the current row via `$field`).

```qml
Table {
    data: {{table_data}}
    Column { field: "name" title: "Name" width: 150 }
    TableRowLayout {
        HLayout {
            height: 40px
            Label { text: $name }
            Button { text: "Edit" @click: "on_row_edit" }
        }
    }
}
```

### Dropdown Editing

`editable: true` combined with `options` makes that column edit via a dropdown enum.

```qml
Table {
    data: {{staff_data}}
    :clicked { background-color: #ecf5ff; }
    Column { field: "name"  title: "姓名" width: 120 editable: true }
    Column { field: "state" title: "状态" width: 100 editable: true options: "在职,离职,休假" }
}
```

### Cell Merging (span-method)

To merge cells (row `rowspan` / column `colspan`), use `span-method` naming a **registered synchronous pure function**; its semantics match Element UI's `:span-method`: per cell it returns `[rowspan, colspan]`, and `[0, 0]` means the cell is covered by the anchor above/left.

Reference the registered name in `.ui`:

```qml
Table {
    data: {{table_data}}
    span-method: "arraySpanMethod"
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

Define and register the function Rust-side (args carried indirectly via `SpanArgs` with `{ row, column, rowIndex, columnIndex }`, plus `rows` for all rows and a `value_of(row, field)` closure for grouping by adjacent values):

```rust
use huiyu_gui_core::component::widget::table::{register_table_span_method, SpanArgs};

/// Horizontal merge (colspan): even rows merge the "name" column into the "age" column; covered columns return (0,0)
fn array_span_method(args: &SpanArgs) -> (usize, usize) {
    if args.row_index % 2 == 0 {
        if args.col_index == 0 { return (1, 2); }   // rowspan=1, colspan=2
        else if args.col_index == 1 { return (0, 0); }
    }
    (1, 1)
}

/// Vertical merge (rowspan): merge adjacent equal-valued cells in the "city" column (same as Element UI objectSpanMethod)
fn city_span_method(args: &SpanArgs) -> (usize, usize) {
    if args.col_index != 2 { return (1, 1); }
    let cur = (args.value_of)(args.row_index, "city");
    // Same as the previous row → covered by the anchor above
    if args.row_index > 0 && (args.value_of)(args.row_index - 1, "city") == cur {
        return (0, 0);
    }
    // Count consecutive equal rows downward as the rowspan
    let mut span = 1;
    let mut i = args.row_index + 1;
    while i < args.rows.len() && (args.value_of)(i, "city") == cur { span += 1; i += 1; }
    (span, 1)
}

// Register once in the view's on_create (or app configure):
register_table_span_method("arraySpanMethod", array_span_method);
```

::: tip
- Return the span only at the **anchor cell**; covered cells return `(0, 0)` (even if omitted, the implementation auto-detects coverage from the anchor's span).
- Merging applies only to the default column-rendering mode (when not using a `TableRowLayout` row template).
- `value_of` reads the cell's current displayed value (including in-table edit overrides), so double-clicking a cell to equal a neighbor merges immediately.
- Merged cross-row/cross-column cells **also support double-click inline editing**: the editor fills the whole merged area; clicking a covered area folds into its anchor cell before editing.
:::

### Border and Line Families

Table lines total **six families**, each with independent switch / color / width, freely combinable:

| Family | Which lines | Switch | Color | Width | Default when unset in DSL |
|----|------------|------|------|------|-------------------|
| Outer frame | The four surrounding edges | `border` | `border-color` | `border-width` | Off (enabling color or width turns it on; also on when focused) |
| Body row lines | Between adjacent data rows, and the last row's bottom edge | `row-line` | `row-line-color` | `row-line-width` | Switch defaults on, but needs "draw intent" to actually paint |
| Body column lines | Each data column's right edge + the fill segment below the last row | `column-line` | `column-line-color` | `column-line-width` | Off |
| Header row lines | Header bottom line, multi-level header inter-layer lines, merged header cell bottom edges | `header-row-line` | `header-row-line-color` | `header-row-line-width` | Inherits body row lines |
| Header column lines | Vertical lines at each header layer's cells' right edges (incl. merged cells) | `header-column-line` | `header-column-line-color` | `header-column-line-width` | Inherits body column lines |
| Fixed-band boundary lines | One at the left band's right edge / right band's left edge, spanning header and body | `fixed-column-line` | `fixed-column-line-color` | `fixed-column-line-width` | Off (does not inherit the table-level border intent; honors only its own switch) |

**Draw intent**: with no attributes written, none of the six families paint (old behavior, zero regression); intent is lit two ways:

- **Table level**: writing `border-color` / `border-width`, or `border: true`, or the table gaining focus → the first five families turn on per their default switches (outer frame + body horizontal lines + header lines; body column lines still default off). **Exception for fixed-band boundaries**: they honor only their own `fixed-column-line: true`, never lit by table-level intent.
- **Family level**: explicitly writing that family's switch (e.g. `column-line: true`), or configuring its color/width → **only that family** paints, without needing `border-color` (fixed-band boundaries still need the explicit switch, below).

When the two header families are individually configured (switch/color/width any one), they judge by their own switches; when never touched, switch and intent **inherit the body's same-family wholesale** — otherwise writing only `column-line: true` would break the vertical lines between header and body.

Color fallback chain: family-specific color → (header families first inherit the body's same-family color) → table-level `border-color` → theme `border_color`; width fallback chain: family-specific width → (header families inherit body width first) → 1.

```qml
Table {
    data: {{wide_data}}
    border: false                                   # turns off only the outer frame; inner lines unaffected
    row-line: true    row-line-color: #e4e7ed
    column-line: true column-line-color: #e4e7ed  column-line-width: 2px
    header-row-line: true  header-row-line-color: #c0c4cc  header-row-line-width: 2px
    header-column-line: false                      # no vertical lines in the header (different look from body)
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

Common combos:

| Need | Form |
|------|------|
| Full frame + full grid | `border-color: #dcdfe6` + `column-line: true` |
| Horizontal lines only, no frame or vertical lines | `border: false` + `row-line: true` |
| Vertical lines only (header through body) | `border: false` + `column-line: true` |
| Header vertical lines, body none | `border-color: #dcdfe6` + `column-line: false` + `header-column-line: true` |
| A **fixed** boundary between locked columns and the scroll area (not moving with horizontal scroll) | `fixed-column-line: true` (one at each band edge, spanning header and body) |
| Light frame, dark inner lines (impossible under the old contract) | `border-color: #ebeef5` + `row-line-color: #dcdfe6` + `column-line-color: #dcdfe6` |
| No lines at all | Write nothing (or `border: false` without naming any family) |

### Fixed-Band Boundary Lines (fixed-column-line)

Ordinary column lines (`column-line`) paint at **each column's right edge**, following its column; when scrollable columns scroll horizontally their lines translate too, so "the line between locked columns and the scroll area" runs away with scrolling and does not read as a fixed boundary. `fixed-column-line` exists for exactly this:

- Paints one vertical line at the **left band's right edge** (gutter + total left-locked width) and the **right band's left edge** (table right edge − total right-locked width), positioned from fixed geometry, **excluding horizontal scroll offset** — unmoved during horizontal scroll; spans the full height of header + body.
- The side without locked columns paints nothing; with both sides locked, both lines paint.
- **Off by default**; paint only with `fixed-column-line: true` (configuring color/width does not auto-enable; the explicit switch is required); color/width inherit `column-line-color` → `border-color` → theme color, width inherits `column-line-width` → 1.

```qml
Table {
    data: {{wide_data}}
    fixed-column-line: true
    fixed-column-line-color: #dcdfe6
    Column { field: "name"   title: "姓名" width: 120 fixed: "left" }
    Column { field: "email"  title: "邮箱" width: 220 }
    Column { field: "status" title: "状态" width: 100 fixed: "right" }
}
```

::: tip
- `border` also accepts the shorthand `border: 1px solid #ccc` (same as [Tree](tree.md)): it backfills both values only when `border-width` / `border-color` singles were **not explicitly written**, and counts as wanting the outer frame.
- Turning off a family only stops painting lines; **geometry like row heights / column widths is unaffected**; the body still lays out by `row-height`.
- When data does not fill the screen, body column lines still fill down to the table bottom (including the blank segment below the last row), never breaking midway.
:::

### Zebra Striping (stripe)

`stripe: true` enables alternating row shading: 0-based odd-index rows (visually the 2nd/4th/… rows) paint the stripe color; `stripe-bg-color` customizes it.

```qml
Table {
    data: {{wide_data}}
    stripe: true
    stripe-bg-color: #f7f9fc     # omitted = auto-tiered by theme
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

Draw priority: **selected row > hovered row > row style (row-style) > zebra stripe > table-level `background-color`**.

### Per-Row Custom Style (row-style)

To color background/text per row content, use `row-style` naming a **registered callback** (called per row, returning that row's override style or `None` to keep defaults).

Reference the registered name in `.ui`:

```qml
Table {
    data: {{wide_data}}
    row-style: "acRowStyle"
    stripe: true
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "status" title: "状态" width: 140 }
}
```

Define and register Rust-side (`RowStyleArgs` carries the row and its index; `TableRowStyle` holds only background and text colors):

```rust
use huiyu_gui_core::component::widget::table::{
    register_table_row_style, RowStyleArgs, TableRowStyle,
};

/// "离职" rows tinted red, "休假" rows orange, others return None (keep zebra / default)
fn ac_row_style(args: &RowStyleArgs) -> Option<TableRowStyle> {
    match args.row.get_value("status").as_deref() {
        Some("离职") => Some(TableRowStyle::new(Some("#fef0f0"), Some("#c45656"))),
        Some("休假") => Some(TableRowStyle::new(Some("#fdf6ec"), Some("#b88230"))),
        _ => None,
    }
}

// Register once in the view's on_create (or app configure):
register_table_row_style("acRowStyle", ac_row_style);
```

::: tip
- The callback is called per **visible row index** and recomputed every frame while scrolling; no manual dirty-marking needed.
- Only background and text colors are supported; selected/hovered states still win with interaction colors (selected rows force the theme foreground).
- Coexists with `span-method` merges: merged areas take the anchor row's style.
- Just want a few rows colored without writing a callback? See the next section [Per-Row Direct Colors](#per-row-direct-colors-row-bg-color--row-text-color).
:::

### Per-Row Direct Colors (row-bg-color / row-text-color)

Color a "specific row"'s background and text without registering a callback — write row selectors directly in the DSL:

```qml
Table {
    data: {{wide_data}}
    stripe: true
    row-bg-color:   "2=#FFF7E6, u1004=#F0F9EB"   # selector = visible row index or row key()
    row-text-color: "2=#B88230"
    Column { field: "name"   title: "姓名" width: 150 }
    Column { field: "status" title: "状态" width: 140 }
}
```

- The selector may be a **visible row index** (`"2"` = third row; tree/grouped states use the post-expansion slot order) or the row's `key()` (e.g. primary key `u1004`); when both match the same row, **key wins** (after reordering, key follows the data while the index points at a position).
- Entries in the string are separated by `,` `;` or spaces, with `=` or `:` separating selector and color. Values containing commas (`linear-gradient(...)`) get split by item separators — use the `row-style` callback for those.
- Coexists with the `row-style` callback, **merged field by field**: fields the callback provided keep priority (the callback sees the whole table before deciding); fields it did not provide are filled from direct writes; rows the callback misses still color by the direct table.
- Priority unchanged: **selected > hovered > per-row style > zebra stripe > table-level `background-color`**.
- Imperative: `set_row_bg_color("2", Some("#FFF7E6"))` / `set_row_text_color(..)` / `clear_row_colors()`; passing `None` revokes that row.
- After sorting, drag-reorder, and group rebuilds, the direct table still follows the data by key; callback result caches invalidate in sync, so the previous row's old background is never painted onto the new row.

### Column Width Control and Drag-Resize

Column widths come from `Column`'s `width`, with constraints and switches:

| Attribute | Description | Default |
|------|------|--------|
| `width` | Column width | 100 |
| `min-width` | Minimum width during drag/auto-fit | 40 |
| `max-width` | Maximum width during drag/auto-fit (unset = no cap) | — |
| `resizable` | Whether the column allows drag-resize | follows table-level `column-resizable` (default true) |

```qml
Table {
    data: {{wide_data}}
    column-resizable: true        # table-level master switch; false disables dragging on all columns
    Column { field: "name"   title: "姓名（可拖 100~220）" width: 150 min-width: 100 max-width: 220 }
    Column { field: "age"    title: "年龄（不可拖）"       width: 110 min-width: 80  resizable: false }
    Column { field: "email"  title: "邮箱（≥120）"         width: 200 min-width: 120 }
}
```

- The hot zone sits at the **header column's right edge ±3.5px**: hovering turns the cursor into a horizontal double arrow (`ColResize`), press-drag changes the width, clamped to `[min-width, max-width]`.
- Scrollable columns and **left-locked columns** (`fixed: "left"`) can resize; right-locked columns hug the right edge and outward drags get clipped by the container, so they do not participate.
- `min-width` / `max-width` also constrain **column auto-fit**: when total column width is less than table width, proportional stretching still respects the bounds.
- Drag-resize changes only the component's internal column-width state (no write-back to `data:` row models, no `@drop`); to persist widths, read `get_columns()` yourself.
- The header's right-edge hot zone takes priority over "column drag-reorder / row drag-group": hitting it never starts a column drag.

#### `width` Is a Ratio, Not Final Pixels (Column Auto-Fit Rule)

After parsing columns, the framework calls `balance_column_widths(table width)` once, per these rules:

| Condition | Behavior |
|------|------|
| Sum of columns' `width` **< available width** | Scale every column proportionally by `scale = available / declared total`, then clamp each into `[min-width, max-width]` |
| Sum of columns' `width` **≥ available width** | **No stretching at all**; declared values kept, overflow becomes the horizontal scroll range |
| `selectable` enabled | Available width = table width − `checkbox-width` (selection gutter), and the **first column's start shifts right by one gutter** — account for both when hit-testing |

- Surplus width is **amortized to all columns**, **not** dumped onto the last; "the last column auto-fills" does not hold here.
- Only **one round** of amortization: a column clamped by `max-width` does not re-donate its excess to others, possibly leaving blank space on the right (current contract).
- Conclusion: column origins summed from DSL literal `width` **usually do not equal** on-screen positions. For real geometry use the read-only query entries in the next section, or check the `Table[<id>] 列宽自适应:` line in TEXT-level logs (with `scale` and each column's post-stretch actual width).

### Overflow Ellipsis with Hover Full-Text

Default column rendering (without a `TableRowLayout` row template) handles overflow automatically: text wider than `column width − side paddings` truncates with a trailing `…`, and **hovering that cell** shows the full text in an in-table overlay.

```qml
Table {
    data: {{wide_data}}
    Column { field: "email" title: "邮箱（超长，悬停看全文）" width: 200 min-width: 120 }
}
```

Overlay geometry is **measured from content**:

| Dimension | Contract |
|------|------|
| Width | "longest measured line + side paddings", never exceeding table width |
| Height | **line count** after soft wrap at that width × line pitch (12px × 1.2) + vertical paddings |
| Placement | Default below the cell → flips above when it does not fit → still no fit **clamps into the body's visible area** (better to cover this cell than silently not pop) |
| Content | **No second truncation** inside the overlay; only when lines exceed the visible height does `…` honestly report |

::: tip
- Only cells that **really** cannot fit pop the overlay (row cut by `max-lines`, or a segment truncated by width); if text fits, hovering shows nothing.
- The overlay is table-drawn (cells are not components, so [Tooltip](tooltip.md) cannot hit by rect); it follows the hovered cell and vanishes on row change / mouse-out.
- The overlay auto-hides when double-click enters cell editing, avoiding covering the editor.
- Custom cell templates inside a `Column` (`Label`/`Button` etc.) decide their own elision.
:::

### Multi-Line Cells (`max-lines`)

Cell plain text **renders single-line by default**: `\n` in data does not naturally break — only the **first** `\n` segment is painted (with `…` hinting more follows),
the rest unfolding only in the hover overlay. When body content is naturally line-based (e.g. a case's "diagnosis result", one conclusion per line),
declaring `max-lines` enables multi-line:

```qml
Table {
    data: {{case_rows}}
    max-lines: 2               # at most 2 lines; row height auto-raises to fit
    row-height: 30px           # max with max-lines: actual height = max(30, 2×15.6+4) ≈ 35.2
    Column { field: "name"      title: "姓名" width: 120 }
    Column { field: "diagnosis" title: "诊断结果" width: 260 }
}
```

- **Hard breaks only**: segments split by `\n` in data (normalize CRLF business-side), **not** soft-wrapped by column width — soft wrapping would make line counts jump with column width and screen width, dragging row height and "cannot fully see" along.
- **Per-segment truncation**: when one segment itself exceeds column width, only that segment gets `…` (not treating the whole string as one line).
- **Line cap**: segments beyond `max-lines` are cut from the tail, the last line gaining `…` to say "more below"; the hover overlay shows the full text.
- **Row height auto-raises**: `row_height = max(current, max-lines × 13 × 1.2 + 4)`, only upward, never回落; especially convenient when `row-height` is undeclared.
- **Zero regression**: without `max-lines` (or `0`), it is still "one line per cell" — data containing `\n` paints only the first segment with `…`,
  the rest presented by the hover overlay (the render layer's bitmap height already accounts for actual lines; sending the whole string directly would overflow to the next row);
  data without `\n` is word-for-word identical to before; existing `.ui` needs no change.
- **Multi-line cells do not participate in text drag-selection** (selection geometry is still the single-line contract); to copy full text use the hover overlay / implement business-side;
- Runtime same contract: `set_attr("max-lines", "2")` or `Table::set_max_lines(2)`, effective next frame.

::: warning Render-Layer Mine Cleared
Multi-line text must **wrap component-side and send per-line `Shape::Text`**: the render layer's `rasterize_text_bitmap` bitmap height now accounts for actual lines, but when a string containing `\n` is handed to a single `Shape::Text`, line-to-line placement is still decided by font layout and
the component cannot get per-line coordinates — do not expect it to lay out for you.
:::

### Multi-Level Headers

Nesting `Column` inside `Column` creates header groups: outer layers only contribute group titles, and only **leaf columns** (those without `Column` children) bind `field`.

```qml
Table {
    data: {{wide_data}}
    header-height: 34px      # note: this is the **per-layer** height
    Column { title: "基本信息"
        Column { title: "身份"
            Column { field: "name" title: "姓名" width: 130 min-width: 100 }
            Column { field: "age"  title: "年龄" width: 90  min-width: 60 resizable: false }
        }
        Column { field: "dept" title: "部门" width: 180 }
    }
    Column { title: "联系方式"
        Column { field: "phone" title: "电话" width: 200 }
        Column { field: "email" title: "邮箱" width: 260 }
    }
    Column { field: "status" title: "状态" width: 120 }
}
```

- **Total header height = `header-height` × layer count** (the example's three layers → 102px), so `header-height` reads as "per-layer height".
- Adjacent leaf columns with the same prefix and same depth merge horizontally into one group cell; when a chain is shorter than the depth, missing layers are filled **vertically by the leaf cell** (the example's "部门 / 电话 / 邮箱" span the lower two layers; the single-layer "状态" runs the full height top to bottom).
- A merged cell's four edges and inter-layer lines draw by the merged actual boundaries (right edge column line + bottom edge row line); no lines are lost to spanning; with `column-line: true` vertical lines follow the merged cell's right edge to the bottom.
- Only **leaf cells** click to sort (clicking upper group titles does not sort); short-chain columns' leaf cells are clickable from their first spanned layer. Column drag-reorder still works per leaf column.
- Indentation is visual grouping only; row data and `field` binding are identical to single-level headers.

### Multi-Level Tree Data (tree)

When row data carries child rows, `tree: true` turns the table into a tree (the component also auto-enters tree mode when data carries children): the first column draws `▾ / ▸` arrows and depth indentation, flattening recursively by the "expanded set", with row indices being the **post-expansion visible order** (matching Element UI's tree-table).

```qml
Table {
    data: {{tree_table_data}}
    tree: true
    expand-all: true          # expands all by default; without it, only top level shows
    row-height: 34px
    stripe: true
    Column { field: "name"  title: "组织"   width: 220 }
    Column { field: "owner" title: "负责人" width: 160 }
    Column { field: "count" title: "人数"   width: 100 resizable: false }
}
```

The row type only needs an **ordinary derived struct** — declare `children: Vec<Self>` and `TableItemData` is backstopped by `FieldAccessor`'s blanket implementation, whose `children()` reads that field automatically:

```rust
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct OrgRow {
    pub name: String,
    pub owner: String,
    pub count: u32,
    pub children: Vec<OrgRow>,   // empty vec = leaf row
}
```

::: tip
- `children` is the conventional field name; if child rows use another name (like `kids`), or you need to assemble heterogeneous child rows ad hoc, hand-write `TableItemData`, override `children()`, and bind via `Table::set_data_from_items`.
- `key()` remembers expansion state: without `key`/`id` fields it falls back to `display_value()` (defaulting to `name`/`label`/`title`), so **sibling node names must not repeat**, or expansion states will cross-link.
- Under `expand-all: true` users can still manually collapse a node (the first manual toggle materializes an explicit expanded set).
- Collapsing a parent collapses the whole subtree; tree mode does not take over row drag-reorder (hierarchy reorder semantics unclear) and still dispatches `@drop` to the app side.
- Tree + `span-method` merges and tree + `fixed` locked columns can coexist, but the first column's indentation/arrows paint only in default column-rendering mode.
- Imperative: `expand_all_tree_rows()` / `collapse_all_tree_rows()` / `toggle_tree_row(row)` / `set_tree(bool)`.
:::

### Selection Column (Checkboxes)

With `selectable: true`, a **checkbox** column (gutter, not scrolling horizontally) appears fixed at the far left: one checkable box per row and a **select-all** box in the header (an indeterminate dash when partially checked). `checkbox-width` adjusts that column's width.

```qml
Table {
    data: {{table_data}}
    selectable: true
    checkbox-width: 44px
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

- Clicking a row's checkbox toggles it; clicking the header's checkbox toggles select-all / clear.
- Checkbox interaction is pure built-in view behavior and dispatches no `@click` (no conflicts with row selection / sorting / editing).
- Read results via `get_checked_keys()` (returns `Vec<String>` of checked rows' `#[key]`) or `checked_row_indices()` (row indices).
- Coexists with `span-method` and `editable`: the selection gutter counts into column auto-fit and the horizontal scroll range.

### Current Row (selected-row)

"Current row" (highlighted row) and the previous section's "checked" are two independent states. `selected-row: 1` makes the table show row 2 as current from the start;
the selection background comes from `:clicked { background-color }` (falling back to theme `list_item_bg_selected` when unset):

```qml
Table {
    data: {{table_data}}
    selected-row: 1                       # or selected-row: {{current_row}} to follow the model
    :clicked { background-color: #ecf5ff; }
    Column { field: "name" title: "姓名" width: 150 }
    Column { field: "age"  title: "年龄" width: 90 }
}
```

Imperative selection and mouse clicks share **the same render branch**, so programmatically selected rows naturally get the background — no need to paint a selection bar yourself:

```rust
global_api::with_widget_by_id::<Table, _>("ac_table", |t| {
    t.set_selected_row(2);      // out-of-bounds indices ignored (same semantics as List::set_selected_index)
    t.clear_selected_row();     // clear the current row
});
```

- `selected-row: none` (and the empty string) means "no current row", equivalent to unset, but usable to **override** stale values replayed by bindings.
- **Out-of-bounds indices paint no background and do not lose intent**: bindings often arrive before data (at build time `data` is still empty),
  where clamping or clearing would lose the real intent; once the row set lands, the index auto-hits. Imperative entries, whose callers know the row count, conversely ignore out-of-bounds values.
- Selection state is recovered by row `#[key]` after whole-tree rebuilds (resize / DPI change / hot reload), see
  [Imperative Row Sets Survive Whole-Tree Rebuilds](#imperative-row-sets-survive-whole-tree-rebuilds); a `{{}}`-bound `selected-row` belongs to the model and does not participate in recovery.
- To only **scroll** the current row into the viewport, call `scroll_row_into_view(row)`; `set_selected_row` does not change scroll position.

### Horizontal Scrolling and Locked Columns

When total column width exceeds the `Table`'s own width, a horizontal scrollbar **auto-stacks** at the strip's bottom edge (consuming no extra row height), with the header translating in sync; when row height cannot fit all data rows, a vertical scrollbar stacks at the right edge similarly.

```qml
Table {
    width: match_parent
    height: 240px
    data: {{wide_data}}
    // name pinned left, status pinned right; middle columns translate with the scrollbar
    Column { field: "name" title: "姓名" width: 120 fixed: "left" }
    Column { field: "email" title: "邮箱" width: 200 }
    Column { field: "status" title: "状态" width: 100 fixed: "right" }
}
```

::: warning
Write `match_parent` for the `Table` width, not fixed pixels. It already handles column overflow; if additionally wrapped in a `ScrollView` with the table wider than the outer viewport,
you get **both** an outer container scrollbar and a table scrollbar, with part of the table's one clipped by the outer — reading as "the horizontal scrollbar cannot be dragged / does not work".
:::

Scrollbar interaction (identical on both axes):

- **Drag the thumb** translates content; **clicking empty track** jumps the thumb center to the cursor, then continues dragging in relay (the hit band is the whole track; no need to precisely hit the 6px sliver).
- Trackpad **horizontal gestures** (and mouse wheel's horizontal `delta_x`) directly scroll the table horizontally; the vertical wheel still scrolls data rows; the axes do not interfere.
- Color takes theme key `list_scrollbar_color` (shared with List / Tree / Select / Tab).
- The track's horizontal span is the **middle scrollable viewport**: the selection gutter and left/right locked columns do not participate; locked columns always hug the table's left/right edges.
- Scroll positions (both axes) **survive whole-tree rebuilds** (window maximize / resize / hot reload): `(id, vertical offset, horizontal offset)` is collected before rebuild and re-injected clamped by the recomputed `max_scroll_x()` under the new table width (`restore_scroll_offset_x`).
- **Vertical reset to top after paging / filtering / data-source swap**: when `data:` rebinds wholesale, if the new row set's `#[key]` sequence differs, the vertical offset resets to the first row and horizontal clamps by current widths;
  if the key sequence matches (clicks, `UpdateRegion` etc. re-pushing the same rows), scroll position is kept in place, not interrupting what you were reading.
- **Offsets auto-clamp into the new range after table height / row height / header height changes**: raising the body or changing row heights does not push the body into blank;
  call `scroll_to_top()` explicitly when unconditional reset is needed.

::: warning
With `fixed` columns declared, header and data rows render in a "three-band" layout (left locked / scrollable / right locked), and the scrollable band must clip to the middle viewport:
column custom cell child templates (`Image` / `Label` / `Button` inside `Column`) and `span-method` **do not take effect**.
:::

## Height Auto-Fit (`height: wrap_content`)

Table has its own scrolling and by default presents a fixed viewport per the DSL's fixed height. Writing `height` as `wrap_content` makes
the table height **hug content**:

```
Table {
    width: match_parent
    height: wrap_content
    row-height: 44px
    data: {{rows}}
    Column { field: "name" title: "姓名" width: 150 }
}
```

- Table height = header height (`header-height`, default 30) + rows × row height (`row-height`, default 30) + (rows − 1) × row gap (`row-gap`, default 0).
- Row count comes from the **actually back-filled data**: after `data:` binding pushes back, the framework writes and re-measures, **no manual count declaration needed**;
  the table height tracks data add/remove.
- When data is under a page, the table shrinks to the last row's bottom edge — no vertical scrollbar and no bottom blank,
  and the outer `VLayout` / `ScrollView` tightens along. A vertical scrollbar appears only when rows exceed the height.
- For a fixed viewport (paging, huge data) keep writing concrete pixels (e.g. `height: 240px`); fixed height is unaffected by row count.
- With `width: wrap_content`, table width is the sum of `Column` declared widths (falling back to 200 without `Column`);
  since table width also feeds column auto-fit and horizontal scrolling, `match_parent` is still generally recommended.

::: tip Fixed vs Auto-Fit
Auto-fit height suits "small tables shown on one page"; with uncontrolled data volume (hundreds to thousands of rows) use fixed height + scrollbar,
or the whole page gets dragged too tall by the table (outer scrolling takes forever to reach the bottom).
:::

## Table Attributes

| Attribute | Description | Type | Options | Default |
|------|------|------|--------|--------|
| data | Row data (binds `Vec<T>`; T requires `#[derive(FieldAccessor)]`) | — | — | — |
| height | Table height; `wrap_content` hugs "header + rows × row height + (rows − 1) × row gap" (see "Height Auto-Fit") | number (px) / `wrap_content` | — | — |
| row-height | Data row height | number (px) | — | — |
| row-gap | Row gap: extra vertical space between adjacent rows (row height unchanged, nothing after the last row; see "Row Gap") | number (px) | — | 0 |
| header-height | Header **per-layer** height; multi-level headers total = this × layer count | number (px) | — | 30 |
| span-method | Registered name of the cell-merge function (see "Cell Merging"), a string | string | registered names | — |
| background-color | Background color | string | colors | — |
| border | Outer-frame switch: `false` **only turns off** the surrounding ring (row/column lines follow their own configs, unaffected); `true` paints a ring in theme color even without `border-color`/`border-width`; the shorthand `1px solid #ccc` is also supported (backfills singles only when not explicitly written) | boolean / string | true / false / shorthand | — |
| border-width | Outer-frame width. Writing it means "draw lines" (outer frame + the families whose default switches say so); the frame paints after content and shares pixel-aligned boundaries with background/clip areas, so fractional coordinates (proportional layouts, 125%/150% DPI) never clip off 1px | number (px) | — | — |
| border-color | Outer-frame color; also the **common fallback primary color** for all line families (families without their own `*-color` inherit it) | string | colors | — |
| border-radius | Corner radius | number (px) | — | — |
| row-line | **Body** row divider switch (between adjacent data rows and the last row's bottom edge; not the header ones — see `header-row-line`). Explicitly writing this switch constitutes "want this family drawn", no `border-color` needed | boolean | true / false | true (but never paints without draw intent) |
| row-line-color | Body row line color; inherits `border-color` when unset, theme color when both absent | string | colors | inherits `border-color` |
| row-line-width | Body row line width | number (px) | — | 1 |
| column-line | **Body** vertical column line switch (each data column's right edge + the fill segment below the last row). When enabled, the header's same family enables too unless individually configured; vertical lines run from header to table bottom — the blank below the last row also paints when data does not fill the screen, never breaking midway | boolean | true / false | false |
| column-line-color | Body column line color; inherits `border-color` when unset, theme color when both absent | string | colors | inherits `border-color` |
| column-line-width | Body column line width | number (px) | — | 1 |
| fixed-column-line | Fixed-band boundary switch: paints one **fixed** vertical line at the left band's right edge / right band's left edge (spanning header and body), unmoved by horizontal scroll; no line on sides without lock bands. Requires explicit `true` (color/width do not auto-enable) | boolean | true / false | false |
| fixed-column-line-color | Fixed-band boundary color; inherits `column-line-color` → `border-color` → theme color when unset | string | colors | inherits body column line |
| fixed-column-line-width | Fixed-band boundary width; inherits `column-line-width` → 1 when unset | number (px) | — | inherits body column line |
| header-row-line | **Header** row line switch (header bottom line + multi-level inter-layer lines + merged header cell bottom edges); inherits `row-line` when unset; once written, independent from body row lines | boolean | true / false | inherits `row-line` |
| header-row-line-color | Header row line color; inherits `row-line-color` → `border-color` → theme color when unset | string | colors | inherits body row line |
| header-row-line-width | Header row line width; inherits `row-line-width` → 1 when unset | number (px) | — | inherits body row line |
| header-column-line | **Header** column line switch (vertical lines at each header layer's cells' right edges, incl. merged cells); inherits `column-line` when unset | boolean | true / false | inherits `column-line` |
| header-column-line-color | Header column line color; inherits `column-line-color` → `border-color` → theme color when unset | string | colors | inherits body column line |
| header-column-line-width | Header column line width; inherits `column-line-width` → 1 when unset | number (px) | — | inherits body column line |
| hover-bg-color | Row hover background color | string | colors | theme color |
| :clicked block | Selected (locked) row background (`background-color`) | — | colors | theme color |
| selected-row | Current (highlighted) row index; `none` / empty string explicitly clears. Supports `{{expr}}` binding (back-filled at runtime via `Widget::set_attr`); out-of-bounds values paint nothing yet never lose intent, auto-hitting once the row set lands (see "Current Row") | number / string | integer ≥ 0 / `none` | — |
| stripe | Zebra stripe (alternating shading) switch: `true` paints stripe background on 0-based odd-index rows (visually the 2nd/4th/… rows); lower priority than hover/selection, higher than `background-color` | boolean | true / false | false |
| stripe-bg-color | Stripe row background color (supports `linear-gradient(...)`); when unset, auto-picks one dark/one light tier from theme surface colors, visible under both light/dark themes | string | colors | theme-adaptive |
| row-style | Registered name of the per-row style callback (see "Per-Row Custom Style"), returning background/text colors or `None` per row | string | registered names | — |
| row-bg-color | Per-row background color **direct write** (no callback registration): `"2=#FFF7E6, u1004=#F0F9EB"`, selectors are visible row indices or row `key()`; merged field-by-field with the `row-style` callback (callback fields win) | string | selector=color list | — |
| row-text-color | Per-row text color direct write, same semantics as `row-bg-color` | string | selector=color list | — |
| column-resizable | Header column right-edge drag-resize master switch; `false` makes all columns undraggable (per-column `resizable` can still turn off) | boolean | true / false | true |
| tree | Tree-table switch: rows with children flatten recursively by the expanded set; first column draws arrows and indentation | boolean | true / false | false |
| expand-all | Tree table expands all by default (effective when `tree: true`); single nodes can still be collapsed manually | boolean | true / false | false |
| editable | Makes all columns editable | boolean | true / false | false |
| selectable | Shows the far-left checkbox selection column (row checks + header select-all) | boolean | true / false | false |
| checkbox-width | Selection column width (effective when `selectable` is true) | number (px) | — | 40 |
| scroll-easing | Smooth-scroll (easing) curve switch: wheel/touch step inputs tween to catch up (shared by both axes) | string | `on` / `off` | `on` |
| scroll-inertia | Inertia (fling) switch: after continuous scrolling and release, glides with exponential decay of the final velocity (shared by both axes) | string | `on` / `off` | `on` |
| elide | Ellipsis direction for **cell text** exceeding column width (same source as Label; `start`/`middle` use the unified implementation, `end`/unset keep the existing per-char fallback with `…`); applies per line for multi-line cells (`max-lines > 0`) | string | start / middle / end / none | none |
| max-lines | Maximum painted lines per cell: `0` = single-line rendering (legacy contract; `\n` data paints the first segment only, the rest into the overlay); `> 0` = segments by `\n`, at most this many lines, with row height raised to fit (see [Multi-Line Cells](#multi-line-cells-max-lines)) | number | ≥ 0 | 0 |

::: tip Border and Divider Consistency
- The six line families (outer frame / body row / body column / header row / header column / fixed-band boundary) have **independent switches and colors**, but the default look remains the old contract: nothing configured paints nothing; configuring `border-color` yields "a frame ring + grid" — never "lines without a frame" or "light frame with dark inner lines" (fixed-band boundaries need an explicit `fixed-column-line: true`).
- To keep a family from painting, neither name it nor light the table-level intent; once named (switch/color/width any one), it paints alone, no `border-color` required.
- Colors within a family share one brush: `header-*-color` → `*-color` → `border-color` → theme color, falling back level by level; widths likewise (final fallback 1).
- The outer frame paints after content; its four edges are never covered by header backgrounds, row backgrounds, or dividers; edges join end to end with no corner gaps.
- Merged areas (`span-method` and multi-level header merges) draw their four edges by merged actual boundaries: right edges take the column-line family, bottom edges the row-line family — no lines lost to spanning.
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

## Row Gap (row-gap)

```
Table { row-height: 34px row-gap: 8px row-line: true ... }
```

`row-gap` only widens **the gaps between rows**, not the rows themselves:

| Item | Contract |
|------|------|
| Row height / row background / cell content / row divider | Still `row-height`, unaffected by the gap (vertical centering of row content unchanged) |
| Row step | Row height + `row-gap`: rendering, hover/hit, drag insertion line, edge auto-scroll, merged-area heights all advance by it |
| Body total height | Slots × step − `row-gap` (including group band rows), no blank after the last row |
| Scrolling | Scrollable total and scrollbar ratio compute by body total height; `scroll_to_row` / `scroll_row_into_view` only need the row body itself in view |
| Gap appearance | Shows the table background (`background-color`, or surface color when unset). Normal rows' background falls back to the same color, so **by default you only see "larger row spacing"**; configure `stripe` / `row-bg-color` / `row-style` to differ row backgrounds from the table base (row backgrounds only cover row height), and the gaps become instantly visible divider bands |

Negative values are ignored (they would overprint rows and break hit reverse-mapping). Without `row-gap`, behavior is identical to the old version.

## Column Attributes (Child Node)

| Attribute | Description | Type | Options | Default |
|------|------|------|--------|--------|
| field | Data field name (falls back to label when missing) | string | — | — |
| title | Column title (falls back to header when missing) | string | — | — |
| width | Column width | number (px) | — | 100 |
| editable | Whether cells are editable | boolean | true / false | false |
| options | Column-level dropdown enum options (editing selects via dropdown), comma-separated string | string | `"在职,离职,休假"` | — |
| fixed | Locks the column to the table's left/right edge, unmoved by horizontal scrolling (see "Horizontal Scrolling and Locked Columns") | string | `"left"` / `"right"` / unset | — |
| min-width | Column width floor (drag/auto-fit never go below) | number (px) | — | 40 |
| max-width | Column width cap (unset = no cap) | number (px) | — | — |
| resizable | Whether the column allows drag-resize | boolean | true / false | follows table-level `column-resizable` |
| Nested `Column` | `Column` inside `Column` creates header groups (multi-level headers): outer layers contribute group titles only; leaf columns bind `field` | — | — | — |

## Table Events

| Event | Trigger | Callback args |
|--------|----------|----------|
| @click | Clicking a row (row-level) | `event.item_index` = row number; `event.item_data` = that row's `#[key]`; `event.item_data_any` downcastable to the row data struct |
| Row-template component's @click | When an interactive component with a handler inside a row is clicked | An extra @click dispatches, `event.value` = the child component's handler name, carrying the same `item_index` / `item_data` |

::: tip
Row-level @click and in-row component @click share the same event type; distinguish in callbacks via `event.value` (child handler name) and `event.item_index`.
:::

## Runtime Methods (Imperative)

After downcasting to `Table` via `WidgetRegistry`:

| Method | Description |
|------|------|
| `set_data(Vec<T>)` / `set_data_any(..)` / `clear_data()` | Runtime replace / clear row data |
| `add_column(field, title, width)` / `add_column_full(..)` | Dynamically append columns (incl. editable/options) |
| `set_editable(bool)` | Runtime toggle whole-table editability |
| `set_row_height` / `set_header_height` | Adjust row / header height |
| `get_row_count()` / `get_col_count()` / `get_columns()` | Read row/column info |
| `get_selected_key()` / `get_selected_display_value()` | Read the current selected row |
| `set_selected_row(usize)` / `clear_selected_row()` | Set / clear the current (highlighted) row: out-of-bounds ignored, no auto-scroll, no `@click`; shares **the same render branch** as mouse clicks (see "Current Row") |
| `get_checked_keys()` / `checked_row_indices()` | Read checked rows' `#[key]` list / row index list (needs `selectable`) |
| `set_row_style(Some(name)/None)` / `set_columns_resizable(bool)` | Runtime toggle row-style callback / column drag-resize master switch |
| `set_row_bg_color(sel, Some(color)/None)` / `set_row_text_color(..)` / `clear_row_colors()` | Runtime per-row background/text color direct writes (`sel` is a row index or `key()`), clear all per-row overrides |
| Direct assignment to `pub` fields like `show_border` / `show_row_line` / `show_column_line` / `header_row_line` | Runtime change each family's switch, color, width (same channel as the DSL's same-named attributes) |
| `set_tree(bool)` / `expand_all_tree_rows()` / `collapse_all_tree_rows()` / `toggle_tree_row(row)` | Tree mode switch, expand/collapse all, toggle one row's expansion (returns whether it actually toggled) |
| `is_row_checked(idx)` / `toggle_row_checked(idx)` / `toggle_all()` | Query / toggle a row's check, toggle select-all |
| `set_checked_rows(&[usize])` / `set_selectable(bool)` | Imperatively set the checked set / toggle the selection column |
| `scroll_by(delta_y)` / `scroll_x_by(delta_x) -> bool` | Imperative scrolling: advance the vertical/horizontal axis by pixels (clamped to the scrollable range); horizontal returns whether it actually moved |
| `scroll_to_offset(offset_y) -> bool` | Jump vertically to an **absolute pixel offset** (auto-clamped to `[0, max scroll]`; negative numbers cannot mean "to the end") |
| `scroll_to_row(row) -> bool` | Jump vertically so the `row`-th **data row** top-aligns with the visible top (grouped states map data row numbers to slots) |
| `scroll_row_into_view(row) -> bool` | Scrolls only when the target row is **not fully visible**; no-op when fully visible |
| `scroll_to_top() -> bool` / `scroll_to_bottom() -> bool` | Jump to top / glide to bottom (bottom clamped by the scrollable max) |
| `scroll_to_offset_x(offset_x) -> bool` | Jump horizontally to an absolute pixel offset (clamped to `[0, max scroll]`) |
| `scroll_column_into_view(col) -> bool` | Scroll column `col` into the middle scrollable viewport; locked columns and out-of-bounds indices do nothing |

All `scroll_to_*` return values uniformly mean "did this call produce movement or start a catch-up animation" — consistent with the easing-curve semantics:
with `scroll-easing` on, it is per-frame catch-up (not a hard one-frame jump), and repeated requests to the same target do not restart;
already at the target, or no overflow in that direction, returns `false`.

View-side imperative calls by DSL `id`: write `id:` on the Table first, then address by id:

```
Table { id: "ac_scroll_table" height: 220px data: {{rows}} … }

// inside a callback
global_api::with_widget_by_id::<Table, _>("ac_scroll_table", |t| {
    t.scroll_row_into_view(7);
});
```

## Scroll Easing and Inertia

Table's built-in vertical and horizontal scrolling (mouse wheel / Android touch-drag-synthesized wheel deltas) plugs into the same scroll-animation state machine as
[ScrollView](scrollview.md) (FOLLOW catch-up + fling inertia) by default, with both axes sharing one pair of switches:

| Interaction | Behavior | Controlled by |
|------|------|----------|
| Wheel steps / touch drag | Deltas first merge into the animation target, then catch up along an exponential smoothing curve | `scroll-easing` |
| Release after continuous scrolling | Samples the final velocity for an inertial glide, decaying exponentially to a natural stop (no bounce at edges) | `scroll-inertia` |
| Dragging scrollbar thumbs (vertical/horizontal) | 1:1 direct placement; scroll animation cancelled and swallowed during drag (prevents 2× stacking) | — |

With both `scroll-easing: "off"` and `scroll-inertia: "off"`, the old "instant placement" behavior returns (each step lands immediately, no tweening). A Table nested in a ScrollView shares the host's `scroll-speed` multiplier, with the host driving its two-axis scroll animation frame by frame.

## Row Drag Reorder (Automatically Handled by the Framework)

Table likewise declares itself a **same-source default drop target**: a single line `draggable: true` (no `drop-target`, no `@drop` write-back code)
enables dragging any row to reorder — the insertion line appears only in the row area below the header, the ghost image is the dragged row's content, and edges auto-scroll when approached.

On reorder, all index-stored states move with the rows (the same move maps the displacement): selected row, hovered row, the row being edited,
the checked set, cell edit override caches, the last commit record. On release, the framework writes the same move back to the `Vec<T>` model field bound to `data: {{field}}` (write-back prerequisites same as [List row drag reorder](list.md)).

::: warning Two Cases Not Taken Over
- **Sorting active** (a header column was clicked to sort): row order is decided by the sort column, mutually exclusive with drag reorder, so data is untouched and
  `@drop` still dispatches to the app side as usual.
- **Cross-component drag-and-drop** (dragging rows to another `drop-target`): landing semantics belong wholly to the app-side `@drop` callback.
:::

## Header Drag to Reorder Columns (Framework-Handled, First Half)

The same `draggable: true` also wires **column dragging**: pressing and dragging a **header column** = reorder columns (row-area dragging remains row reorder; the two split automatically by the drag-start hit area).

- An insertion **vertical line** follows the cursor, previewing the landing among adjacent scrollable columns; the ghost image is that column's header title.
- Reorder happens only within the **scrollable column group** (`FixedColumn::None`); **left/right locked columns do not participate** — cannot be dragged into or out of the locked areas.
- Column content reads by `field`, so reordering columns **never moves row data**; sorted/selected/editing/hovered columns follow their column positionally.
- Column order changes are structural (`Restructured`) and **do not write back to the row model**; if column definitions are data-driven app-side, sync your column model in `@drop` via
  `source_index` (source column) / `item_index` (landing column).

::: tip No Interference with Row Drag
Only presses in the header band (`y ≤ header bottom`) start a column drag; row-area presses still do row reorder. Single column or same-position releases (no effective displacement) do not intervene.
:::

## Row Dragged onto Header = Group by Column (Framework-Handled)

The same `draggable: true` also wires **grouping**: dragging any **data row** onto the **scrollable group's header band** and releasing = group by that column;
dragging onto **the same column's** header again = ungroup (the target header lights up as preview during hover; locked columns / the gutter do not respond).

- **Bucketing rules**: buckets sort ascending by the grouping column's cell text (same contract as header-click sorting), equal keys keep original row order;
  a full-width **group band row** (`▾/▸ group key (member count)`) precedes each group; clicking the band collapses/expands it.
- **In grouped state**: row drags onto the body no longer reorder (cross-group reorder semantics unclear, delegated to app-side `@drop`); the insertion line hides;
  `span-method` merges do not apply (merge anchor geometry assumes slot = data order, conflicting with band rows); row indices in selection/check/edit/events
  **always report by data row number** (band rows do not participate), so app callbacks need not know grouping exists.
- Grouping is a component-internal structural change (`Restructured`) and **does not write back the bound model**; after data rebind / sorting, grouping persists and
  re-buckets by new data; an out-of-range grouping column (invalidated after the column is removed/reordered) auto-falls back to ungrouped.
- Imperative entries: `set_group_column(Some(i)/None)` and `group_column()` (the same semantic channel as dragging).

::: tip No Interference with Column Drag
Grouping starts from a **row-area press** and lands on the **header band**; column drag is the reverse (header press starts it). When both would start from the header band,
`drag_col_source` (the area hit at press time) splits them, states never cross. Header-band release used to mean "insert at row 0";
now grouping semantics win: hitting a scrollable column groups/ungroups; missing a column (gutter area) still falls back to row reorder.
:::

## Keyboard / Accessibility

- **Focus**: `Table` is in the focusable whitelist, reachable via `Tab`/`Shift-Tab`, with the registry drawing the generic focus ring; per-item `focusable: false` opts out.
  Cell movement/editing arrow keys etc. remain Table's own existing logic (not taken over in this milestone).
- **Accessibility**: default `role=table`; row/cell-level semantics not expanded (beyond the accessibility minimal set). `accessible-name`/`accessible-role`/`accessible-hidden` can be written.
  See [Keyboard Focus Navigation](focus_navigation.md) · [Accessibility](accessibility.md).

## Cell Geometry Queries (External Positioning / Debug Forensics)

Table cells are not components (default column rendering paints directly onto the body), so there are **no** addressable attributes like `x`/`y`/`width`.
For a cell's screen rect by row/column, use three read-only `global_api` entries (the Table needs a DSL `id:`):

| Entry | Returns | Description |
|------|------|------|
| `table_cell_rect(id, row, col)` | `Option<TableCellRect>` | A cell's actual rect; covered cells fall back to their anchor's rect |
| `table_column_widths(id)` | `Option<Vec<f32>>` | Each column's **actually effective** width after stretching (order as DSL, incl. locked columns) |
| `table_row_y(id, row)` | `Option<f32>` | A data row's top-edge screen y (including header band height and vertical scroll offset) |

`TableCellRect` fields: `x` / `y` / `width` / `height`, `column_width` (anchor column width), `row_pitch` (row step = row height + `row-gap`),
`anchor_row` / `anchor_col` / `row_span` / `col_span` (merge info), `covered` (whether this cell is covered by another anchor).

```rust
// in a callback: align an external overlay to row 3, column 2
if let Some(c) = global_api::table_cell_rect("ac_table", 3, 2) {
    overlay.move_to(c.x, c.y + c.height);   // hangs below the cell
}
```

::: tip Contract
- These three entries are **read-only**: no dirty-marking, no forced redraw (unlike `with_widget_by_id`, which marks dirty on hit).
- Values come from the **same outlets** as the render chain (x via locked bands + horizontal scroll, y via header band + row step + vertical scroll, merged-area sizes sharing the merged-cell draw formula),
  so query results are exactly on-screen positions; dedicated unit tests guard this same-source-ness.
- Returning `None` is **not an error** but "currently not visible": row/column indices out of bounds, or in grouped state the row belongs to a collapsed group.
- Row indices are **data row numbers**. In grouped state data row number ≠ visual row order (band rows occupy their own slots, groups re-sort by key),
  geometry already converts by slot, so the app side need not know about grouping.
:::

## Render Logs and View Attribution

When debugging "the picture disagrees with the data", logs must answer "who painted this and where". Table-side TEXT-level logs:

| Log line | Coverage |
|--------|------|
| `Table::render_cell_text called` | Default-rendered text cells (with the **actually painted** post-truncation string and rect) |
| `Table::render_cell_child called` | Custom cell children inside `Column` (with `child_id` and the template's original text) |
| `Table::render_row_template called` | The `TableRowLayout` whole-row template |
| `Table[<id>] 列宽自适应` | Post-stretch actual column widths / `scale` / row height / row step / header height |

All `::render called`-series logs (including [Label](label.md), [Button](button.md)) carry a `view=<id> window=<id>` prefix at line start,
injected uniformly by the render entries (whole-tree redraw, incremental dirty-widget redraw, persistent-layer redraw) — with multiple windows / views alive, it tells which view produced each stroke;
independent draws not wired into render entries show `view=- window=-`. Log level is `debug`; setting the log filter to `info` turns them all off.

For combining in-process `@click` injection with the geometry / render evidence above, see
[UI Automation and In-Process Event Injection](ui_automation.md).

## Imperative Row Sets Survive Whole-Tree Rebuilds

Rows pushed via `global_api::with_widget_by_id::<Table, _>(id, |t| t.set_data(rows))` **live only in the component instance**:
the DSL has no `data:` and the model holds no such collection. Whole-tree rebuilds (resize / DPI change / hot reload, and **the second build after dynamic window creation and in-place navigation following `on_create`**) `clear()` then rebuild per DSL ⇒ the new instance's `data` is empty, **the body goes all white**.

The runtime-state snapshot used to move only "one-click" interaction states (sort / grouping / collapsed groups / tree expansion / checks / selection),
missing exactly this most visible data. Now `TableRuntimeState` gains a `rows` item:

| Item | Contract |
|----|------|
| Claim criterion | `data` has **no `{{}}` binding** and is currently non-empty. Bound tables' data belongs to the model; the rebuild path's RE-SYNC re-reads and pushes it from `view_ref` |
| What moves | Normal tables move the visible rows `data`; **tree tables move the top-level nodes `source_data`** (expansion state moves separately via `tree_expanded` and re-flattens after re-injection; moving flattened visible rows would double-count children as top level) |
| Re-injection timing | After data RE-SYNC and `{{}}` binding replay, and **only when the new instance still has no rows** (second guard: freshly pushed model rows win) |
| Re-injection order | Rows land first (⓪), then sorting (①) / tree expansion (②) / grouping (③), finally checks and the selected index recovered by key (④) — re-injecting into an empty table nullifies everything |

::: warning Collection Binding Registration Lives in Another Table
`{{}}` bindings of `data:` / `options:` / `model:` register in `options_bindings`, **not** `attr_bindings`,
and the snapshot's `bound_attrs` criterion table was built only from the latter ⇒ bound tables were misjudged as "no binding" and claimed old rows,
with re-injection overwriting the fresh data RE-SYNC just re-read. The rebuild entry has added these three attribute names to the per-widget lists (each component recognizes only the names it cares about).
:::

Empty tables do not move (`rows: None`): it saves one re-injection and dirty mark, and makes "business emptied the rows" and "never pushed" both return to the DSL initial value.

Gate tests (`table::tests`): `imperative_rows_survive_rebuild`,
`rows_and_sort_restore_together_into_empty_instance`, `bound_rows_are_left_to_the_model`,
`tree_rows_carry_top_level_nodes_not_flattened`; the existing `sort_checked_and_selected_survive_roundtrip`
assertion "no interaction states ⇒ no payload" has changed to the new contract "rows present ⇒ payload; empty table ⇒ none".

For the pagination bar's similar completion see [Pagination's imperative paging state](pagination.md#imperative-paging-state-survives-full-tree-rebuilds),
and the list at [List's imperative row sets](list.md#imperative-row-sets-survive-whole-tree-rebuilds).

## Text Drag-Selection and Copy

> **Trigger**: user request (2026-11-17 "text in the table should be mouse-selectable and copyable").
> **Decided contract**: selection range = **within a single cell** (no cross-cell rectangular selection, no double-click-select-whole-cell); copy trigger = **`Ctrl+C` only**
> (no "auto-copy on selection", no context menu).

Hold the left button on cell text and drag horizontally to create a highlighted selection; `Ctrl+C` writes the system clipboard. **No DSL switch, no focus needed**
(`Ctrl+c` walks key dispatch across all tables, yielding only in edit state); hovering a selectable text cell shows an I-beam cursor.

| Item | Contract |
|----|------|
| Anchor start | `handle_mouse_pressed` uniformly calls `begin_text_press(mx, my)` at its head: a text-cell hit anchors; landing elsewhere **also clears the old selection** (clicking another table / control means "cancel selection") |
| Selection | Only `(row, col, start boundary, end boundary, text)` recorded; row/col always the anchor's ⇒ cross-row / cross-cell drags **clamp within the starting cell** |
| Highlight | Background `theme.input_selection_color` (same as [Input](input.md) selection), painted **before** text, vertically the text line height extended 2 / 3 px up and down |
| Copy | `Ctrl+c → copy_selected_text() → platform::clipboard_put`, same paradigm as Input / TextArea / Code; **without a selection the key is not consumed** (the table never hijacks other components' copy) |
| Release | The anchor clears, **the selection stays** (Ctrl+C still works after release); pressing elsewhere invalidates |
| Invalidation | Data rebind / sort / group / collapse / reorder / tree expansion (all hooked to `rebuild_row_slots` and rebind resets) — row-number semantics changed, stale highlights would point at wrong rows |
| Cursor | `CursorShape::Text` (I-beam), judged under the same gate as anchoring |

**Areas that never anchor** (each with its own drag semantics that selection must not steal): the header band (sorting, column-width drag hot zones), the selection gutter (checkboxes / group collapse),
horizontal and vertical scrollbar hit bands, group band rows (collapse), template cells with `cell-template` (child `@click`), and outside the table.
**With merges (`span-method`) active, the whole table opts out of drag-selection** — text belongs to anchor cells, and selection by this column's geometry would inevitably misalign.

::: tip Truncated Cells: Dragging Past the Ellipsis Reaches the Hidden Tail
Selection boundaries count by the **painted string** (what is actually drawn, including `…`) so the highlight aligns pixel-perfectly with the picture; extraction maps back to the full text:
default and `elide: end` painted strings are "full-text prefix + `…`", so an end boundary past the ellipsis counts as reaching the text's true end,
copying back the **real tail** rather than `ABCD…`. With `elide: start | middle` the painted string is not a full-text prefix (ellipsis also inserted mid-string),
so only the visible fragment can be taken honestly. The character boundary table is measured per char then proportionally corrected by the whole string's measured width; **hit testing and highlight share one table**,
so dragging in either direction never jitters.
:::

**Single source of geometric truth**: cell text's font size / padding / ellipsis truncation / alignment placement / vertical centering used to be scattered across render branches;
now they converge into `cell_text_geometry_of`, called by both rendering and drag-selection (the old implementation estimated alignment with `len()×font×0.6`, inevitably wrong for CJK).
The selection side's placement x goes via locked bands + horizontal scroll, y via slots + vertical scroll — the same outlets as [`cell_rect`](#cell-geometry-queries-external-positioning--debug-forensics)
⇒ **selection still hugs glyphs after scrolling, grouping, or collapsing**, with no position caching needed.

**Host wiring** (three paths, one behavior): the top-level registry's press / drag fast path / drag slow path / release / key five arms,
plus the outer [ScrollView](scrollview.md)'s inner-table forwarding (`is_inner_scrollbar_dragging` / `handle_content_drag` /
`handle_mouse_release` / `handle_key_event`; drags take **content-space** x); **channel A DSL custom component templates**
(`Component { name: "X"; Table { ... } }`) also land on these two — expansion happens **before** `locate()`,
and the expanded product is an ordinary built-in subtree, so the host still sees the `Table` tag and hits go through the existing Table arm;
tables inside templates are naturally selectable (standing gate `template_nested_table_is_selectable_through_the_host`).
The table exposes no internal fields; the host keeps the drag target via the read-only `is_text_pressing()` — the same convention as scrollbar dragging.

::: warning Two Host Types Currently Unsupported, for Different Reasons
- **Dropdown**: phase one has only "trigger + `ContextMenuItem` list", **no content slot** (the factory accepts only menu-item child tags)
  ⇒ "a table inside a Dropdown" does not hold in this framework; for tables in popups use `Dialog` / `Popup` + ScrollView.
- **Channel B source-code custom components** (`impl CustomWidget`) embedding tables: the framework offers only `on_mouse_press` / `on_mouse_release` /
  `on_mouse_hover` as generic hooks, with **the whole drag chain downcasting to concrete built-in types** and no generic drag arm; the press fallback arm does not register `dragging_widget_id` either ⇒ implementers can call `handle_mouse_pressed` on press to anchor, but the selection cannot follow the drag.
  Completing it requires touching the `Widget` trait surface (a new generic drag hook), beyond this round's decided scope.
:::

::: warning Tables Inside Tab Pages Not Yet Supported
`TabControl`'s content click forwards only List / Tree, **without a Table press arm** ⇒ a Table hung directly on a Tab page cannot anchor
(one inside a ScrollView within the Tab page can). Completing it requires touching Tab's nested dispatch surface; per the decided scope, not extended this round.
:::

Read-only APIs: `get_selected_text()`, `has_text_selection()`, `clear_text_selection()`, `copy_selected_text()`.

Gate tests (`table::text_select_tests`, 11): `drag_across_the_whole_cell_selects_full_text`,
`partial_drag_selects_a_prefix_growing_with_x`, `truncated_cell_still_copies_the_hidden_tail`,
`drag_out_of_the_row_stays_clamped_in_the_anchor_cell`, `header_gutter_template_and_group_band_never_anchor`,
`rebind_and_sort_and_regroup_invalidate_the_selection`, `release_keeps_selection_but_drops_the_press_anchor`,
`copy_consumes_the_key_only_when_a_selection_exists` (**never hijacks the user's clipboard**; asserts the negative only),
`selection_highlight_is_painted_inside_the_text_band` (pixel diff: highlight inside the text band, zero change outside),
`selection_stays_on_the_glyphs_at_200_percent_scale` (**high-DPI stand-in**: the same reconciliation rerun under `set_scale_factor(2.0)` —
zero change outside the physical band [72,108) and this column's x<600, and at 200% a whole-cell drag still takes the full text),
`template_nested_table_is_selectable_through_the_host` (a table inside a channel-A template is selectable via ScrollView host forwarding).
Regression: core **940 passed / 0 failed / 3 ignored** (2026-11-17 local headless reading).
Still unverified on device: the **look** of dragging past column right edges and the horizontal scrollbar band; whether touch long-press-drag can anchor (no touch screen on this machine).

## Related Components

- [Unified layout contract: padding-* / space / hidden / weight](container.md#unified-layout-contract-of-self-drawn-containers)
- [List](list.md)
- [Tree](tree.md)

## Sorting proxy and source indices

Sorting changes RowProxy/display slots while keeping source data order. Selection, checks, edits and callbacks use source indices; template index is the display slot. cell_rect accepts a source index. Merged cells and value_of use display order, while editing maps the anchor back to its source row. SpanArgs.rows remains source order; use value_of for adjacent displayed values.
