# Drag and drop

## Overview

The framework ships an **in-app drag-and-drop (DnD) subsystem**: event family, coordinator,
registry bus and row-level drop protocol all live in `huiyu-gui-core`; components only need one
attribute to participate. Semantics follow common IntelliJ IDEA operations (dragging tabs to split,
reordering List / Table rows).

- **Start**: press and move more than `4px` on an item of a component declaring `draggable` (below
  the threshold remains an ordinary click / selection).
- **Cancel**: pressing Escape or moving out of the window during a drag finishes as `@dragend`,
  with no data change and no `@drop`.
- **Visuals**: a ghost of the dragged item follows the cursor; row-level drops draw an insertion
  line; approaching the top/bottom (left/right) edge of a scrollable container auto-scrolls it.

> For the architecture and extension contract (four layers, the full hook family, invariants and
> the four steps to wire a new component), see root ReadMe §6.11.9 "DnD foundation".

## Capability attributes (DSL)

| Attribute | Effect | Type | Default |
|-----------|--------|------|---------|
| `draggable` | items of this component can be dragged (also registers it as a drag source) | bool | false |
| `drop-target` | this component can receive drops (drop target for cross-component DnD) | bool | false |
| `layer-dock` | treat this component as a **persistent-layer edge handle** (value is the layer's ui name) | string | — |
| `layer-strip` | treat this component as a **persistent-layer thickness handle** (value is the layer's ui name) | string | — |

Both booleans are wired in **two places** (static literals and runtime `{{field}}` bindings behave
the same) and are registry-level capability bits, not forwarded to components. `layer-dock` /
`layer-strip` follow the same dual path (see "Docking handles" below).

For same-source components such as **Tab / List / Tree / Table**, where dragged items can be dropped
back into the same component, only `draggable: true` is needed: the component declares itself the
**default drop target**, so no `drop-target` and no `@drop` handler are required.

::: tip Children inside containers work too
`draggable` / `drop-target` can be written on **internal children** of `ScrollView`, `Tab`,
`Splitter`, `Dialog`, `Drawer`, `FloatLayout` and `Badge`: the factory recursively registers
capability bits along `children` (`WidgetFactory::register_dnd_caps_tree`), and drag hit testing
addresses by component id (`WidgetRegistry::dnd_widget`), so the widget need not be a top-level
draggable. A `List` row or a ScrollView drop target inside a `TabPage` / scroll container is fully
equivalent to a top-level one.
:::

## Thumbnail following the cursor

Once a drag crosses the threshold, the dragged item appears as a **thumbnail** offset 12px to the
bottom-right of the cursor and moves with it; when it would not fit against the right/bottom edge it
flips to the top-left of the cursor and never leaves the window. Row-level targets additionally draw
an insertion line. **The framework provides this image as a fallback — components do not have to
implement any preview code**:

| Source shape | Thumbnail content |
|--------------|-------------------|
| Row-level source (items of List / Tree / Table / Tab) | the **real pixels of that row**, read back at drag start and blitted with the cursor |
| Non-row source (`draggable` Image / Box / custom component, persistent-layer handle, designer canvas control) | the **real pixels of the whole source rect** |
| Whenever pixel read-back is unavailable | falls back to a synthetic card: translucent body + primary-colour left strip + row text |

- **What you see is what you drag**: the snapshot comes from the frame currently on screen, so half
  rows clipped by a `ScrollView`, rounded corners, icons and selection backgrounds all follow the
  cursor verbatim. The card form only approximates them.
- **When a snapshot is used**: the default desktop backend (`tiny-skia`, CPU rasteriser) supports
  zero-copy read-only read-back, so it normally gets a real snapshot. GPU direct-output backends
  (`wgpu` / Web) keep no CPU-side pixel map, and a synchronous read-back for one thumbnail is not
  worth it ⇒ they fall back to the card form. Headless cases (unit tests, no renderer) do the same.
- **Cost**: the image lives on the Overlay layer, so each frame only snapshots and restores the
  background inside the thumbnail rect (not a whole-frame redraw) — about as expensive as a small
  floating panel. On release/cancel the layer is unregistered and the picture is restored through the
  existing "overlay removed" path.
- **Never steals input**: the thumbnail layer is fully transparent to hit testing. The cursor always
  sits on top of the image itself; were it to participate in Overlay interception, this drag's
  `mousedrag` stream would stop immediately and both the drop highlight and `@drop` would break.

## Event family

| DSL | Dispatched to | Carried fields |
|-----|---------------|----------------|
| `@dragstart` | drag **source** component | `item_index` = source item index, `item_data` = source item display text |
| `@dragover` | hit **drop target** component | `item_index` = insertion position (row-level drops only) |
| `@drop` | hit **drop target** component | `item_index` = insertion position, `source_index` = original index of dragged item, `item_data_any` = full source item data |
| `@dragend` | drag **source** component | finish when no drop target was hit or the drag was cancelled (mutually exclusive with `@drop`) |

::: tip `item_index` vs `source_index`
In drag events `item_index` always means the **drop insertion position**; `source_index` is the
**original index of the dragged item**. After reordering indices shift, so application code uses
the "insertion position before removal" formula:
`to = if insert > from { insert - 1 } else { insert }` (the framework's automatic reorder uses this
too; out-of-range or `to == from` means no reorder).
:::

## Framework automatic handling (zero DSL interaction)

During a drag, when the component actually handling the drop is the **same** as the drag source, the
bus first asks that component whether to handle it in place; the result is applied to the view
directly. `@drop` still dispatches so applications can listen or add extra actions.

- **Tab**: dragging within the main tab bar reorders pages; dragging to the four edges of the
  content area (each 25%, left/right = vertical split, top/bottom = horizontal split) splits the
  page into a secondary pane; dropping in the centre or with only one page in the main bar does
  nothing. Pages on the **secondary mini tab bar** also start drags: dropping back on that bar
  reorders the secondary pane, dragging back to the main bar merges the page. See
  [Tab](tab.md).
- **List**: whole-row reorder. **Table**: whole-row reorder (row area); **dragging a column header
  changes column order within the scrollable group** (locked columns do not participate);
  **dragging a row onto a header groups by that column** (collapsible row insertion; dragging onto
  the same header again ungroups).
  **Tree**: root-level reorder and **moving nested nodes across parents** (drop zones Before /
  Into / After with cycle prevention, phase one). Root-level sources do not enter the Into zone by
  default (the root list maps one-to-one to a `Vec<T>` model); with `drop-into: true`, a root source
  dropped in the middle of a row also becomes a child of that node. See each component document.
- **Cross-component drops** (source ≠ target, e.g. dragging a List row to another `drop-target`)
  are not handled automatically; drop semantics are entirely up to the application's `@drop`
  callback because the framework does not know how the target should consume the data.

### Model write-back

After a same-source reorder, the framework writes the same move back to the view model:
`WidgetFactory::reorder_view_bound_items` finds the `data: {{field}}` field name by component id,
calls the view's `reorder_field_items(field, from, to)`, and refreshes the row-data cache used by
resize (otherwise the next window size change / whole-tree rebuild would pull the order back).

::: warning Write-back boundaries
- The `#[view]` macro generates a write-back arm only for **`Vec<T>` fields**: single-value fields
  and Select's `options` field get no write-back, so the framework only changes the in-view order
  and the next data sync overwrites it.
- Component-declared "do not handle" conditions take priority: Table sorting active or Tree
  filtering active leaves data unchanged and only dispatches `@drop`.
- **Structural changes (`DndAuto::Restructured`) do not write back to the model**: Tab split / merge
  into secondary panes, Table column reorder and column grouping, and Tree nested cross-parent moves
  (including root Into when `drop-into` is enabled) only change internal component structure and
  redraw. They do **not** enter `reorder_view_bound_items`' row-model write-back queue; to persist
  them, synchronise your application model in `@drop` using `source_index` (drag source),
  `item_index` (drop position) and `item_data_any` (full source data).
:::

## Text-selection drag (TextArea / RichEditor / Input / Code)

Text widgets treat "currently selected text" as a draggable item: declaring both
`draggable: true` and `drop-target: true` on `TextArea` / `RichEditor` / `Input` / `Code` gives
IDE-like text dragging with no `@drop` code:

- **Same-source move**: select text then drag to another place **within the same box** and release
  ⇒ the text moves to the drop caret (original selection removed, insertion position offset-corrected).
- **Cross-widget copy**: select text then drag to **another** widget declaring `drop-target` ⇒
  **copy-insert at its caret** (source unchanged).
- **Hand-off rule**: dragging starts only when the press lands in an **existing non-empty
  selection**; presses outside keep native "drag to extend selection". The two drag behaviours
  hand off automatically and never fight. The decision is wired into both the top-level press path
  and host content clicks (children inside a `ScrollView` go through `handle_content_click`), so
  text boxes injected into scroll containers support selection drag too.
- **Read-only protection**: a `readonly` box neither gives up text nor accepts copied insertions.
- **`@input` after landing**: once a text drag changes content, the bus emits `@input` with the
  widget's current full text right after `@drop` (hook `Widget::dnd_text_snapshot`; non-text widgets
  do not participate). Key-by-key typing and drag-editing therefore use **the same** model write-back
  chain — no separate `@drop` write-back code is needed.

::: warning Caret inversion does not require a render context
Text coordinate ↔ caret index conversion needs live glyph width measurement, while the drag bus hook
provides only `(x, y)`. All four widgets cache pixel layout at **render time** (`TextArea` caches
per-visual-line prefix widths in `cached_layout`, `RichEditor` caches per-boundary screen
coordinates `dnd_positions` from `build_layout`, `Input` caches single-line per-character prefix
widths `dnd_char_x`, and `Code` caches three scalars
`dnd_geom = (char_w, content_x, line_height)`), then invert drop points and selection bounding boxes
at interaction time without a `render` context. Drag hit testing therefore requires at least one
rendered frame.
:::

::: tip Coordinate conventions for multiline widgets
`Input` is single-line (column only); `Code` is two-dimensional `(line, column)` and same-source
moves need three-branch offset corrections (same-line selection / cross-line last line / drop point
below the selection). Their read-only protection is identical to `TextArea` / `RichEditor`.
:::

- See [Textarea](textarea.md), [Richtext](richtext.md), [Input](input.md) and [Code](code.md).

## OS cross-application file drop (desktop)

Dragging files from Explorer into the window and releasing over a component declaring
`drop-target: true` dispatches `@drop`:

| Field | Content |
|-------|---------|
| `item_data` | absolute paths of all files, joined by newlines |
| `item_data_any` | `Vec<String>` snapshot (recommended: downcast to this) |
| `value` | drop coordinates `"x,y"` |

The platform side buffers and merges a batch of winit `DroppedFile` events, so dropping multiple
files at once yields only one `@drop`. winit's `Drop` emits paths with **no batch-end marker**, so
upon receiving paths the platform immediately calls `request_redraw` and uses a guaranteed upcoming
window event as the batch terminator (otherwise the whole batch would hang until the next drop);
the drop point is not taken from cached mouse position (no `CursorMoved` during drag / drop) but read
live when the first path of the batch arrives. If no `drop-target` component is under the cursor,
the whole batch is discarded.

::: tip Scope
- **Inbound only**: phase one implements drop targets; dragging content out to the OS (clipboard
  writing / dragging files out) is not done due to large platform differences.
- **Desktop only** has OS drop wired up; Web / Android do not dispatch this event yet.
:::

## Cross-component drop pattern

Cross-component drops (source ≠ target) are never handled automatically; drop semantics are entirely
up to the application's `@drop`. The standard three-line pattern is:
**source** `draggable: true` → **target** `drop-target: true` + `@drop: "callback"` → in the callback
downcast `event.item_data_any` **back to the source item's original struct** (under the A3 row-level
protocol the source component hands over a full data clone). If that fails, fall back to indexing
the model with `event.source_index`. If neither is available (for example an OS file dropped exactly
on an in-app target), ignore silently and keep the original click path unchanged.

Two wired examples (both in `huiyu-gui-designer`):

| ID | Scenario | Source → target | Callback action |
|----|----------|-----------------|-----------------|
| **C1** | palette drag into canvas | control-library `List` in `pages/designer.ui` → `preview_slot` (`ScrollView`) | `on_palette_drop` downcasts `PaletteItem` to get the tag → `canvas.add_node(template_text(tag))` rebuilds the preview |
| **C2** | project-tree file dragged onto tab bar to open | `project_tree` (`Tree`) in `main.ui` → `editor_tabs` (`Tab`) | `on_project_drop` downcasts `ProjectNode` (`id` is the absolute path) → opens the file in a new tab, directories only echo |

::: warning Same-source drag and cross-component drop can coexist
`List { draggable: true @click: "add_design_node" }` still means "click once to add a node"; a press
that never crosses the drag threshold is not treated as a drag, so no debouncing logic is needed on
the click path.
:::

::: tip C2 delivered: drop onto the four edges of the editor area = split open (2026-10-31)
This form requires the drop target `Tab` to own a content area. After the designer's editor area was
containerised, `editor_tabs` is no longer a zero-height tab strip, and `drag_split_intent` really
hits the four split edges. **Accompanying framework fix**: split state previously did not survive a
whole-tree rebuild (`data_pages_snapshot` / `restore_data_pages` only round-tripped pages +
selected, and `set_pages_from_data` cleared `split_pages`); a `TabSplitState` now travels with the
snapshot and `move_tab_to_split` is replayed by secondary-pane title on reinjection (see [Tab](tab.md)).
:::

## Detaching a tab into a separate top-level window (2026-10-31)

Splitting a tab into a **real system top-level window** (the IDEA "Move Tab to New Window" action):
the framework supplies only the geometry / data primitives; opening the new window is wired by the
application.

- `Tab::detach_page(index)` removes a page from the main bar and returns its `TabDynamicPage` data;
  `Tab::drag_detach_intent(x, y)` decides whether the drop point is outside the content area.
- The designer wires it to the **tab right-click menu "Detach into separate window"**:
  `detach_page` retrieves data → carries the document path through `nav_context` →
  `navigate_to_view("ui/detached_editor")` (the `Window` root creates a real top-level window under
  desktop multi-window via `CreateWindowForView`, the same origin as the F5 standalone preview).

::: warning Why not a "drag outside the window" gesture
The framework's DnD is **in-window** semantics (OS drop is inbound only in phase one): a release
outside the OS window is **not posted back as a Tab `@drop`**, so "drag outside" cannot reliably
trigger detaching. The right-click menu is therefore the reliable entry point;
`drag_detach_intent` remains for drop zones that can still be posted back. A detached window owns
its own document state, decoupled from the workbench view state (no cross-window two-way sync in
this phase).
:::

## Docking handles (`layer-dock` / `layer-strip`)

Persistent navigation layers (`layer-*` nodes at the `Window` root, such as the designer's left
rail) support handle attributes that delegate "drag the title to change dock side / drag the edge
to change thickness" to the framework, with **zero callback code in the panel view**:

| Attribute | Value | Dragging it does | On release |
|-----------|-------|------------------|------------|
| `layer-dock` | the layer's **ui name** | drag to another side of the window and release → layer **re-docks** (Qt Creator title-drag style) | re-anchor + whole-window relayout |
| `layer-strip` | the layer's **ui name** | drag along the docking axis → change strip **thickness** (minimum 24px) | update spec + content area insets accordingly |

```qml
VLayout {
    width: match_parent          # thickness comes from the dock spec, not a hardcoded pixel width
    Label { text: "Dock" layer-dock: "ui/rail" }   # the handle is draggable by itself, no draggable needed
    # ... navigation buttons ...
    Label { text: "Width" layer-strip: "ui/rail" }
}
```

Key points:

- Handles are **draggable by themselves**; no `draggable` is needed, and presses below the drag
  threshold remain ordinary clicks (buttons on the same panel are unaffected).
- The panel's **single source of truth for thickness is the dock spec** (for example
  `Dock::Left(48.0)`) plus drag results, so the `.ui` root should use `match_parent`; with an
  unchanged spec the appearance is identical to the old hardcoded-pixel version.
- **Orientation constraint**: a vertical `VLayout` strip only looks right between `Left ⇄ Right`;
  docking to `Top` / `Bottom` needs a matching horizontal `.ui` (`HLayout` + `height: match_parent`).
  All four dock sides are wired in the framework.
- Only anchoring and thickness change; **no cross-layer snapping / nested docking**.

## Related components

- [Tab](tab.md) — tab reordering and four-edge splitting
- [List](list.md), [Table](table.md), [Tree](tree.md) — row reorder, Table column reorder, Tree nested cross-parent moves
- [Textarea](textarea.md), [Richtext](richtext.md), [Input](input.md), [Code](code.md) — same-source text-selection moves and cross-widget copies
- [Scrollview](scrollview.md), [Container](container.md) — persistent layers and handles (`layer-dock` / `layer-strip`)
- [Splitter](splitter.md) — pointer-following "self-handled drag", decoupled from DnD source-target semantics
- [MouseArea](mouse_area.md) — `@mousedrag` self-drawn dragging (does not go through this subsystem)
