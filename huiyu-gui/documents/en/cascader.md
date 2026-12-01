# Cascader

## Overview

Clicking the input opens a multi-column cascading panel (an overlay). Each column shows one level
of options: clicking an item with `children` expands the next column; clicking a leaf confirms the
selection and closes the panel. The input shows a path such as "province / city / district". When a
leaf is selected and the panel closes, `@change` is dispatched with the values of all levels joined
by `/`.

## Basic usage

```xml
<Cascader width="240px" height="36px" placeholder="Select a region" options="{{cascade_data}}" @change="on_cascader_change"/>
```

Initial selected path:

```xml
<Cascader value="1/11/113" width="240px" height="36px" options="{{cascade_data}}"/>
```

## Attributes

| Attribute | Type | Default | Description |
|-----------|------|---------|-------------|
| `options` | data binding `{{field}}` | empty | Cascading data (`Vec<T>`, with `children` providing recursion; see below) |
| `placeholder` | String | `Select` | Placeholder shown before a selection is made |
| `value` | String | — | Initial selected path, values joined by `/`; matches node **value (the key field) or label**. If bound data arrives after the attribute, the value is held and applied when data is ready |
| `width` / `height` | Length | — | Input size (about 240x36 is recommended) |

## Data binding (recursive `children`)

The data shape mirrors Tree binding: a `#[key]` field is the node value, `name` / `label` / `title`
is the display text, and `children: Vec<Self>` carries nested levels:

```rust
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct AcCascadeData {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<AcCascadeData>,
}
```

The view field `pub cascade_data: Vec<AcCascadeData>` is bound via `options: {{cascade_data}}`.
Sync chain: `sync_view_data` → `get_field_as_any_vec` → `set_cascader_data` (after the List match
fails and before the Tree attempt), internally converting recursively through
`TreeItemData::display_value/key/children()` into `CascaderNode { label, value, children }`.
Branch depths may differ: the panel column count is the **maximum depth of the whole tree**; the
last item of a shallow branch is treated as a leaf and selecting it is final.

> Changing `cascade_data` from a timer tick or background thread at runtime does **not** push it
> back automatically (`sync_view_data` runs on view registration, click dispatch,
> `update_region` and the tail of low-frequency callback tasks; scroll / pointer high-frequency
> events are excluded). Call `global_api::request_data_sync(view_id)` explicitly once, see
> [WidgetFactory · data binding sync](widget_factory.md).

## Events

| Event | When | value |
|-------|------|-------|
| `@change` | Clicking a **leaf**, confirming the selection and closing the panel | Node values of all levels (the `#[key]` field, e.g. `id`) joined by `/`, for example `1/11/113` |

Clicking outside to close, or clicking the input again to close, does not dispatch an event because
the selected value does not change.

## Panel layout (overlay, screen coordinates)

- Column width 140px, row height 32px, padding 6px. Overall size is fixed by the **data shape**:
  width = maximum tree depth x column width; height = maximum child-list row count of the whole
  tree (capped at 12) x row height.
- Each column: hovered row light grey `rgb(245,246,248)`, current item light blue
  `rgb(230,244,255)` with blue text `rgb(22,119,255)`; a `>` arrow is drawn on the right of
  non-leaf items; a 1px vertical divider separates columns; the panel has a white background and
  a 6px corner radius.
- Input: grey placeholder / selected path text (ellipsis on overflow) plus a `⌄` arrow on the
  right; border highlights on hover and while expanded.

## Interaction notes

- Clicking the input toggles the panel. While expanded, clicking a non-leaf item truncates later
  columns and expands the next one (only the overlay is redrawn, not re-registered).
- Clicking outside the panel closes it and keeps the original selection. Inside a ScrollView,
  scrolling closes it.
- ScrollView wiring: `is_interactive_tag` includes `Cascader`; click / hover are forwarded through
  the content dispatch path; `scroll_offset` is written by the container for screen/content
  coordinate conversion; the overlay is registered through `InnerSelectOverlayReq` bubbling.

## Implementation notes

- Component: `huiyu-gui-core/src/component/widget/cascader.rs` (`CascaderNode`, `CascVisual`,
  `CascaderClickAction`).
- Panel size is derived from the data shape and selection does not change bounds while expanded,
  so the overlay is **registered once and never re-registered**; column data, selection and hover
  state are shared with `render_fn` through `Arc<Mutex<CascVisual>>`, and changes only need
  `overlay_dirty`.
- Registry `set_cascader_data` / `set_cascader_nodes` / `get_all_cascader_data` penetrate caches
  at the top level, inside TabControl and inside ScrollView; after resize rebuild, a
  `(nodes, confirmed)` snapshot is reinjected.
- Click handling returns `CascaderClickAction::{Ignored, Keep, Open, Close}`; the caller
  (registry / ScrollView) registers or unregisters the overlay and dispatches `@change`.

## Related components

- [Select](select.md)
- [TreeSelect](tree_select.md)
- [Tree](tree.md)
