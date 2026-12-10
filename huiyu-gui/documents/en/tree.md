# Tree

## Overview

The Tree component presents information in a clear hierarchical structure with expand/collapse and optional checkbox selection. Node data is bound from a Rust model field (a recursive `children` struct). Checkboxes can be shown or hidden; expanded and selected states support declared initial values in DSL (default expand / default select / default check).

## Examples

### Basic usage

```qml
Tree {
    width: match_parent
    height: 220px
    row-height: 28px
    indent-width: 20px
    data: {{tree_data}}          # bind tree node Vec
    @click: "click_tree_item"
}
```

```rust
#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]
pub struct ZooTreeData {
    #[key] pub id: u64,          // #[key] marks the unique node key
    pub name: String,
    pub children: Vec<ZooTreeData>,
}

#[callback]
async fn click_tree_item(&mut self, key: Value, item_value: value::ItemValue<ZooTreeData>) {
    info!("key={:?} value={:?}", key, item_value.as_struct());
}
```

### With checkboxes

`checkable: true` shows checkboxes (writing `false` or omitting it removes the whole column; clicking the row head only selects, never checks). `show-checkbox` is an equivalent alias, matching the Element Plus convention:

```qml
Tree {
    width: match_parent
    height: 220px
    checkable: true
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

### Default expand / default select / default check

Initial states are also DSL attributes, applied **once when data first arrives**:

| Attribute | Purpose | Value | Default |
|------|------|------|--------|
| default-expand-all | Expand the whole tree | boolean | false |
| default-expand-level | Expand to level N (root = level 1; `2` = reveal children) | number | 0 (all collapsed) |
| default-expanded | Nodes to expand, index paths comma-separated | string, e.g. `"0,1/0"` | — |
| default-selected | Default selected node: matches by `#[key]` first, then as an index path | string | — |
| default-checked | Default checked node keys, comma-separated (requires `checkable`) | string | — |

Priority: `default-expand-all` is highest; otherwise `default-expanded` and `default-expand-level` can combine.

```qml
Tree {
    id: "org_tree"
    width: match_parent
    height: 240px
    checkable: true              // with checkboxes
    default-expand-level: 2      // expand root level, reveal level 2
    default-selected: "3"        // select the node with #[key] = 3
    default-checked: "11,12"     // pre-check #[key] = 11 and 12
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

```qml
# 1) Expand everything
Tree { default-expand-all: true data: {{tree_data}} }

# 2) Expand only specific branches (index path: root -> child -> grandchild, 0-based)
Tree { default-expanded: "0,1/0" data: {{tree_data}} }

# 3) Without checkboxes: check-related attributes are inert, expand/select still work
Tree { checkable: false default-expand-level: 2 default-selected: "3" data: {{tree_data}} }
```

::: tip Conventions for default values
- **Applied once**: they take effect when data first arrives; later pushes of the same `data` from the app side (`sync_view_data` re-pushes every time) do not revert the expand/selection states the user manually changed. Refilling data after `clear_data()` re-applies them.
- **Selecting also expands**: when `default-selected` hits a node, its ancestor chain is expanded automatically so the selection is never hidden off-screen.
- **Check propagation matches manual clicks**: `default-checked` goes through the same finalize path as clicking a checkbox (a fully-checked parent promotes to checked; a partially-checked parent becomes indeterminate).
- **Key source**: the `#[key]` field (i.e. `TreeItemData::key()`); on duplicate keys the first match in pre-order wins.
- **Path syntax**: `default-expanded` paths use `/` for levels and `,` for entries, and the whole value must be double-quoted (otherwise the DSL treats commas as attribute separators).
:::

### Custom node template

Declare the node row layout through a `TreeItemLayout` child; reference the current node with `$field` inside the template.

```qml
Tree {
    data: {{tree_data}}
    TreeItemLayout {
        HLayout {
            height: 28px
            Label { text: $name }
        }
    }
}
```

::: tip Tags supported by the row template (self-drawn, not real components)
Node rows are drawn by the Tree **itself**: only three kinds of tags are recognized; anything else is not drawn. Only the attributes listed below take effect on these three tags —
they are not forwarded to real [Label](label.md) / [Button](button.md) / [Image](image.md) components.

| Tag | Effective attributes | Notes |
|------|----------|------|
| `Label` / `Text` | `text` `font-size` `color` `background-color` (equivalent to `background`) `h-align` | `text` falls back to `$name`; default font size 14; background fills the **whole cell** (no radius, no padding); text is vertically centered |
| `Button` | `text` `font-size` `color` `hover-color` `background-color` `hover-background-color` `h-align` `@click` | Solid rectangle + text (no radius, no border); `h-align` defaults to `center`; `@click` routes to the view callback of the same name and carries `item_index` / `item_data` (see [Events](#tree-events)) |
| `Image` | `src` `width` `height` | Since ****: `src` supports per-row interpolation with `{{field}}` / `$field`, scaled proportionally (Contain) and centered in the declared width/height slot; nothing is drawn when `width`/`height` is missing, the computed size is non-positive, the path is empty, or the source image is 0×0 (a failed load for the same path is negatively cached — no per-row disk/decode retries) |

```qml
Tree {
    data: {{tree_data}}
    TreeItemLayout {
        HLayout {
            height: 28px
            Image { src: "{{badge}}" width: 16px height: 16px }   // per-row badge field
            Label { text: $name }
            Button { text: "Detail" @click: "on_tree_detail" }
        }
    }
}
```

- Tags beyond the three kinds (`Input` / `Checkbox` / nested `VLayout` …) are **not parsed recursively**: `HLayout` (equivalent to `BoxLayout`) only sees its direct children;
  horizontal arrangement, `v-align` and hit widths are given by that `HLayout` (child width / share follows the [unified container rules](container.md#unified-layout-rules-for-self-drawn-containers) for `width` / `weight`).
- `@click` hit-testing walks the template child rectangles (`get_clicked_child`), **not limited to `Button`** — any tag with `@click` is clickable.
- When the data carries a **non-empty `icon` field**, the framework already draws a 16px node icon at the content start and shifts the template right;
  writing `Image { src: "{{icon}}" }` inside the template then renders **two identical icons**, so use a different field name in the template (e.g. `badge` above).
- This follows the same self-drawn convention as [Table](table.md) in-column custom child templates (`Label` / `Button` / `Image` inside `Column`)
  (the same value and interpolation exits): `src` / `text` resolve per row from the current row data, so identical markup looks the same in both places.
:::

::: tip Vertical alignment inside node rows (v-align)
`v-align` on the template `HLayout` applies to the whole row of children: children shorter than the row (e.g. a 26px `Button` in a 36px row) are centered vertically, with hit area and drawing in sync. A child's own `v-align` overrides the template declaration; when neither is written the child sticks to the row top (legacy behavior).
:::

### Searchable filtering

`searchable: true` enables filtering; hit nodes and their ancestor chains stay visible, misses are hidden. Pair with `id` so `global_api::with_tree_by_id` can locate the tree.

The keyword has **two** entry points with identical semantics (both land in [`set_search_keyword`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-core/src/component/widget/tree.rs)):

| Approach | Usage | When to use |
|------|------|--------|
| DSL binding (recommended) | `Tree { filter-text: {{search_kw}} }` | Keyword comes from host state/model fields; `{{}}` replay refreshes automatically |
| Imperative | `with_tree_by_id(id, \|t\| t.set_search_keyword(kw))` | Keyword comes from callback-local computation, or other properties change at the same time |

`filter-text` shares List's `filter-text` shape (`search-keyword` is an equivalent alias): any **non-empty** keyword implicitly turns on `searchable` ⇒ forgetting `searchable: true` never manifests as "searching does nothing".

```qml
Input { placeholder: "Search…" @input: "on_tree_search" @clear: "on_tree_search_clear" }
Tree {
    id: "ac_tree"
    searchable: true
    checkable: true
    filter-text: {{keyword}}          // or the transactional form below
    data: {{tree_data}}
    @click: "click_tree_item"
}
```

```rust
#[callback]
async fn on_tree_search(&mut self, event: &Event) {
    let kw = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    huiyu_gui_core::common::global_api::with_tree_by_id("ac_tree", |tree| {
        tree.set_search_keyword(kw);
    });
}
```

::: warning Input's `@clear` does not dispatch `@input`
Clicking the × on the right of the search box only dispatches `@clear`, **not** an extra `@input`. If you only listen to `@input`, clearing leaves the state as "keyword still set, rows still filtered". Wire both paths:

```rust
#[callback]
async fn on_tree_search_clear(&mut self, _event: &Event) {
    huiyu_gui_core::common::global_api::with_tree_by_id("ac_tree", |tree| {
        tree.set_search_keyword("");
    });
}
```

Or switch to the `filter-text: {{keyword}}` binding — clearing replays as an empty string, semantics stay consistent without an extra `@clear` handler.
:::

#### Match-criteria switch: `search-match-key`

Default `true` = legacy criteria: `display_value`, `#[key]` (primary key) and every field declared in `search-fields` all participate in substring matching.

Turning `#[key]` off requires a switch because **the primary key is usually part of the displayed/searched content**, but there are two counter-cases:

- Snowflake/auto-increment numeric keys (`1003829`): searching `100` drags in many unrelated rows;
- Keys with business-irrelevant prefixes (`org_0001`): searching `org` hits the whole tree, making filtering useless.

`search-match-key: false` removes `key()` from the match set; everything else is unchanged:

```qml
Tree {
    id: "ac_tree"
    searchable: true
    search-match-key: false      // only display_value + search-fields; primary key excluded
    search-fields: "org_code,pinyin"
    data: {{tree_data}}
}
```

When undeclared it is byte-for-byte the pre-change behavior (golden tests `search_match_key_off_excludes_key_from_hits` / `search_match_key_default_keeps_key_hits` pin both directions). The same-name attribute and `set_search_match_key(bool)` are mutable at runtime; changes rebuild the filter set and redraw immediately.

#### Extending the match surface: `search-fields`

By default only two per-row values are searched: `display_value` (row main display) and `#[key]` (primary key) ⇒ when the business wants to search by side fields like `org_code` / employee id / pinyin initials, the legacy behavior simply finds nothing.

`search-fields: "org_code,pinyin"` pulls `TreeItemData::get_value(field)` into the match set — the comma string is split, trimmed, empties skipped, and each declared field contributes one string per row to case-insensitive substring matching. **Empty list is the default ⇒ byte-for-byte the pre-change behavior** (only `display_value + key`); without the switch there is no new behavior.

```qml
Tree {
    id: "ac_tree"
    searchable: true
    search-fields: "org_code,pinyin"   // bring side fields into search hits
    data: {{tree_data}}
}
```

Golden test `search_fields_match_hits_declared_field` (`tree.rs`): with the same keyword, declared fields ⇒ rows hit only via `org_code` stay visible; undeclared ⇒ no hit at all (zero-regression comparison).

### Default replay switch: `reapply-defaults`

Default values (`default-expand-*` / `default-selected` / `default-checked`) are applied **once when data first arrives**; repeated pushes of the same data via `sync_view_data` do not re-expand branches the user collapsed (golden test `defaults_apply_once_and_survive_data_refresh`). `reapply-defaults: true` removes that constraint ⇒ every `set_data` replays:

| Value | Default | Behavior |
|------|------|------|
| `reapply-defaults: false` | ✅ | Defaults applied once; later refreshes do not override user interaction |
| `reapply-defaults: true` |  | Every `set_data` replays `default-expand-*` / `default-selected` / `default-checked` |

Typical case: the backend pushes a new list with "expand to level 2" defaults and the business wants the UI to land on the new defaults rather than preserving the user's old collapsed state; enabling it accepts that replay wipes manual changes. Golden tests: `reapply_defaults_off_keeps_once_semantics` (default keeps existing behavior) and `reapply_defaults_true_reapplies_on_data_refresh` (switch on ⇒ a second `set_data` re-expands).

## Tree Attributes

| Attribute | Description | Type | Accepted values | Default |
|------|------|------|--------|--------|
| data | Tree node data (recursive `children` field; `#[key]` marks the unique key) | — | — | — |
| id | String identifier for imperative lookup via `global_api::with_tree_by_id` | string | — | — |
| checkable | Whether nodes show checkboxes (`show-checkbox` is an equivalent alias) | boolean | true / false | false |
| drop-into | Whether **root-level** nodes may also be dropped inside another node (re-parenting); see [Drag reorder & nested moves](#root-level-drag--flat-reorder) | boolean | true / false | false |
| default-expand-all | Expand all nodes when data first arrives (takes priority over the other two expand attributes) | boolean | true / false | false |
| default-expand-level | Default expand to level N (root = level 1) | number | integer ≥ 0; `0` / `1` = collapsed | 0 |
| default-expanded | Default expanded node index paths | string | e.g. `"0,1/0"` (`/` levels, `,` entries) | — |
| default-selected | Default selected node (by `#[key]` first, then as index path) | string | `#[key]` value or `"0/1"` | — |
| default-checked | Default checked node keys (requires `checkable`) | string | comma-separated `#[key]` values | — |
| searchable | Whether searchable filtering is on (a non-empty `filter-text` turns it on automatically) | boolean | true / false | false |
| filter-text | Search keyword (`search-keyword` is an equivalent alias); supports `{{}}` bindings | string | any text | — |
| search-match-key | Whether `#[key]` participates in matching (turning it off avoids auto-increment id / business-prefix pollution) | boolean | true / false | true |
| search-fields | Extra field names participating in search (comma string); empty ⇒ display_value + key only | string | e.g. `"org_code,pinyin"` | — |
| reapply-defaults | Default replay switch (defaults apply once); on ⇒ every `set_data` replays default-* | boolean | true / false | false |
| row-height | Node row height | number (px) | — | — |
| indent-width | Per-level indent width | number (px) | — | — |
| background-color | Background colour | string | colour value | — |
| border-width | Border width | number (px) | — | — |
| border-color | Border colour | string | colour value | — |
| border-radius | Corner radius | number (px) | — | — |
| border | `border: 1px solid #x` shorthand (only when border-width/color are not explicitly written) | string | — | — |
| scroll-easing | Scroll easing toggle: wheel/touch per-step input is tweened to target | string | `on` / `off` | `on` |
| scroll-inertia | Inertia (fling) toggle: after continuous scrolling, glide by exponential decay on release | string | `on` / `off` | `on` |
| :hover block | Node hover background (background-color) | — | colour value | theme colour |
| :clicked block | Selected (locked) row background (background-color) | — | colour value | theme colour |

### Universal attributes (all components)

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

## Tree Events

| Event | Trigger | Callback parameters |
|--------|----------|----------|
| @click | A node row is clicked | `event.item_index` = visible row number; `event.item_data` = the node's `#[key]` value; `event.item_data_any` downcasts to the node data struct |
| @click of components inside the node template | An interactive child with a handler is clicked | An extra @click is dispatched with `event.value` = child handler name, plus the same `item_index` / `item_data` |

::: warning Note
Collapsing a node via the expand/collapse arrow **does not dispatch** events (it only changes visible rows and triggers a redraw); `@click` fires only when an actual node row is clicked.
:::

## Runtime methods (imperative)

Prefer `global_api::with_tree_by_id(id, |tree| ..)` to reach the tree; dirty-flag redraw is automatic:

| Method | Description |
|------|------|
| `set_data(Vec<T>)` / `set_data_any` / `clear_data()` | Replace / clear tree data at runtime (refilling after `clear_data` re-applies defaults) |
| `set_search_keyword(&str)` / `search_keyword()` | Set / read the filter keyword (a non-empty keyword turns on `searchable`) |
| `set_search_match_key(bool)` | Toggle whether `#[key]` participates in matching and rebuild the filter set immediately |
| `visible_row_count()` | **Visible row count** after filtering + collapsing (same reading as the scrollbar content height; use it for paging / empty states) |
| `expand_all()` / `collapse_all()` | Expand / collapse everything |
| `expand_node(path)` / `collapse_node(path)` | Expand / collapse a single node by path |
| `find_path_by_key(key)` | Find a node's index path by `#[key]` (shared by default-value resolution and external locating) |
| `set_checkable(bool)` | Toggle checkbox visibility (applies pending default checks when turned on) |
| `set_default_expand_all(bool)` / `set_default_expand_level(n)` / `set_default_expanded(spec)` | Change default expand and replay immediately |
| `set_default_selected(spec)` / `set_default_checked(spec)` | Change default selection / checks and replay immediately |
| `set_checked(path, bool)` / `set_checked_synced(path, bool)` | Set check state (the latter syncs descendants/ancestors) |
| `get_checked_keys()` | Read the `#[key]` of all checked nodes |
| `get_selected_key()` / `get_selected_path()` / `get_selected_display_value()` | Read the current selection |
| `set_selection_mode(mode)` | Single / multiple / no selection |

Default-value attributes can also be pushed at runtime (applied immediately, parsed by the same path as DSL attributes):

```rust
huiyu_gui_core::common::global_api::with_tree_by_id("org_tree", |tree| {
    tree.set_checkable(false);            // hide checkboxes
    tree.set_default_expand_all(true);    // expand the whole tree
    tree.set_default_selected("3");       // select #[key] = 3
    tree.set_default_checked("11,12");    // pre-check (requires checkable)
});
```

Equivalent form (`set_attr` goes through the `Widget` trait, same entry as `{{}}` bindings): `tree.set_attr("default-selected", "3")`.

## Scroll easing and inertia

Tree's built-in vertical scrolling (mouse wheel / touch-drag synthesized wheel deltas on Android) is wired by default to the same scroll animation state machine as [ScrollView](scrollview.md) (FOLLOW chasing + fling inertia):

| Interaction | Behavior | Toggle |
|------|------|----------|
| Wheel steps / touch drag | Deltas feed the animation target first, then chase into place along an exponential smoothing curve | `scroll-easing` |
| Release after continuous scrolling | Samples end velocity for an inertial glide that decays exponentially to a stop (no bounce at edges) | `scroll-inertia` |
| Dragging the right-side scrollbar thumb | 1:1 direct placement; running animations are cancelled and swallowed (prevents 2× stacking) | — |

`scroll-easing: "off"` with `scroll-inertia: "off"` restores the legacy "instant placement" behavior (each step lands immediately, no tweening). A Tree nested in a ScrollView shares the host `scroll-speed` multiplier, driven per-frame by the host.

## Aligning a custom header row with content columns

When building the header row outside the `Tree` (HLayout + Label), aligning column headers with the first data column used to require the business to derive the baseline itself (`x + 20 + if checkable { 20 } else { 0 }`). It is now available from [`Tree::content_start_x()`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-core/src/component/widget/tree.rs) (headerless, `&self`):

```rust
let header_left = tree_guard.content_start_x();
```

The return value shares the same source as the hit-side [`Tree::get_clicked_child`] depth-0 baseline (golden test `tree_content_start_x_matches_hit_baseline`):

| Precondition | `content_start_x()` |
|------|----------------------|
| Not checkable | `self.x + 20.0` (arrow column 20px) |
| `checkable: true` | `self.x + 40.0` (arrow 20 + checkbox 20) |

::: tip The 22px in-row icon is not in this getter
A node icon from the data (`TreeItemData::get_value("icon")` non-empty) shifts template content right by 22px; the template `Label` itself has an additional `x+10` inset. Both belong to the data/template layer ⇒ project them onto column headers yourself; `content_start_x` only provides the baseline that depends on neither data nor template.
:::

## Virtual visible range

The Tree's visible rows are already a **depth-first flattened one-dimensional sequence** (collapsed nodes and their subtrees, and nodes removed by [filtering](#searchable-filtering), never enter the sequence), so "scroll offset → which rows to render" is exactly the same shape as [List](list.md#virtual-visible-range) ⇒ both share the repository's single virtualization formula (`visible_range` in `huiyu-gui-core/src/component/virtual_view.rs`); the Tree side has **no** second depth-based clipping rule.

| Input | Tree-side value | Notes |
|------|-------------|------|
| Total rows | `visible_count()` (counted **once per frame**) | The same reading doubles as the scrollbar content height; no recursive recount inside scrollbar drawing |
| Row step | No template = `row-height`; with template = template `height` | `set_item_layout_template` already syncs template height into `row_height` |
| Viewport height / offset | Component `height` / `scroll_offset` | Shares the **same** `visible_count()` reading with the scroll animation and scrollable limit (Tree has no row spacing; row step = row height) |
| Buffer | 1 row above and below | Covers the half-visible top row's arrow/checkbox and inertia overshoot; out-of-range parts are clipped away pixel-by-pixel |

The range brings two subtree "skips" (deep scrolling saves **traversal**, not just drawing):

- **The entire subtree above the range is skipped in one step**: the step size is the subtree's visible row count, and the row position is multiplied in one shot
  (`rows × row step`, same shape as the hit side's `y + row × row step − offset`, no more per-row float accumulation);
- **Termination once past the range end**: row numbers increase monotonically in depth-first order; everything after this row (siblings and ancestors' siblings included) lies below the viewport, so the whole level returns.

Visible effects for consumers (registered as-is):

- **Hover row numbers and drawn rows share one source**: before the change, every ancestor with "row above the viewport but descendants still inside" was undercounted once, so scrolling deep into a subtree lagged row numbers ⇒ hover highlight misaligned with row content and the `row_index` in `@click` was wrong too. Golden test
  `skipped_subtrees_keep_the_flattened_row_order` pins row-by-row equality (drawn row sequence must equal the hit side's flattened sequence).
- `row-height` of 0 or non-finite ⇒ empty range, **no row is drawn at all**, instead of stacking all rows on the same y (the legacy code did).
- The rows actually drawn per frame are on the order of "visible rows + buffer", independent of total node count
  (golden test `deep_scroll_walks_only_the_visible_rows`: 5000 leaves scrolled to offset 50 000 draw only 6 rows).
- Filtered state also goes through the range: the matched rows are flattened and clipped as usual (golden test `filtered_tree_paints_only_the_matching_flattened_rows`).

### Structural read-out: `virtual_stats()`

Shares the same return struct `virtual_view::VirtualStats` as [List's same-named exit](list.md#structural-read-out-virtual_stats), answering "with 5000 leaves fully expanded, how many rows did this frame actually walk" = `walked`
(`total` takes `visible_count()`, the **view row count** excluding collapsed subtrees and filtered-out nodes).

| Field | Tree-side value |
|------|-------------|
| `total` / `walked` / `first` | `visible_count()` / `visible_row_range().len()` / `.start` |
| `offset` / `max_offset` | `scroll_offset` / `get_max_scroll_offset()` |
| `extent` | `content_height_of(visible_count())` |

::: warning This is a **probe**, not per-frame state
The `total` path recursively counts visible nodes (linear cost). The render hot path uses the `visible_count` already counted this frame, so `virtual_stats()` belongs in scroll-end, telemetry sampling, debug echo scenarios — **do not store its return value in a field refreshed every frame**, or the traversal cost D3 saved would be added back through another door.
:::

Golden test `virtual_stats_mirror_the_single_visible_range_formula` (`tree.rs`): paired with the same-named golden test in `list.rs`, asserting the read-outs are field-by-field isomorphic with the base range; live consumer example: the 5000-leaf section of `ui/ac/m93_perf_probe`.

## Drag reorder & nested moves (framework auto-managed)

The Tree also declares itself a **same-source default drop target**: a single `draggable: true` line (no `drop-target`, no `@drop` needed) enables dragging nodes: an insertion indicator follows the cursor and edges auto-scroll when approaching the top/bottom. Depending on the drag source level and the drop position there are two semantics (whether root-level sources may enter "into" is governed by `drop-into`):

### Root-level drag = flat reorder

Dragging a **root node** (path length 1) between two root rows = row-insert reorder of the root list (same feel as List):

- Children move with the parent as a whole; expand/collapse and check states travel with them (stored on the nodes themselves); the selected path shifts with the top-level index, and the hovered row is cleared (the old row number no longer maps to the same row).
- On release the framework writes the same move back to the `Vec<T>` root field bound by `data: {{field}}` (write-back preconditions as in [List row drag reorder](list.md)).
- **By default only top/bottom edges are recognized**: the `Vec<T>` root field maps one-to-one to the root level; in-place re-parenting would not flow back into the model, so a root-level source dropped mid-row still reorders. To let root-level sources also "drop into", declare `drop-into: true`:

```text
Tree { draggable: true drop-into: true data: {{tree_data}} }
```

Once enabled, root-level sources also go through the three-zone dispatch: only the **middle 1/3 (Into)** switches to a nested move (`Restructured`, no model write-back); top/bottom edges remain reorder (`Reordered`, write-back). While hovering, the row shows a full-row primary-colour tint + thin top/bottom borders hinting "release to drop in", and the insertion line is not drawn (the line means "insert before this row", the opposite of Into). Illegal targets (e.g. dropping into its own subtree) fall back to reorder.

> The classic gap is "a child dragged out to root level cannot be dragged back into a parent": without `drop-into`, the dragged-out row has become a root-level source, so dragging toward any parent only reorders siblings. With `drop-into` it can be dragged back (still valid after the parent is emptied; the criterion is the switch, not whether the target has children).

### Nested nodes = cross-parent move

Dragging a **non-root node** (path length ≥ 2), the parent-child relationship is decided by which **third** of the target row the release point lands in:

| Drop zone | Semantics | Result |
|----------|------|------|
| Top 1/3 of row | `Before` | Insert **before** the target node (sibling under the same parent) |
| Middle 1/3 | `Into` | Append to the **end of the target's children**, auto-expanding that parent |
| Bottom 1/3 | `After` | Insert **after** the target node (sibling under the same parent) |

- **Cycle prevention**: a parent may not be dropped into its own subtree (rejected when the target prefix equals the source path); `Before`/`After` may not land on itself.
  When validation fails the framework does not intervene and only fires `@drop` as usual.
- **Same-parent path correction**: after the source is removed, the level of the target path passing through the same parent list is automatically decremented by 1 (only the affected level), so same-parent Before/After and cross-parent Into both land correctly.
- **No model write-back**: nested moves only mutate the Tree's internal `roots` structure and redraw (`Restructured`); they **do not enter** the row model write-back queue;
  to persist, apply the app-side tree model in `@drop` using `source_index` (source visible row) / `item_index` (drop row) / `item_data_any` (full node data).

::: warning Two cases the framework does not manage
- **No management while filtering is active**: hit row numbers and path caches are addressed in current order; reordering would invalidate the caches, so data is left untouched.
- **Illegal targets are not managed**: when a nested move target lies inside the source subtree (would form a cycle) or is the source's own before/after, the framework does not intervene and only fires `@drop` to the app side.
:::

## Related components

- [Unified container layout rules: padding-* / space / hidden / weight](container.md#unified-layout-rules-for-self-drawn-containers)
- [List](list.md)
- [Collapse](collapse.md)
- [Checkbox](checkbox.md)

## Row proxy

Tree keeps full DFS source order separate from expanded/filtered display order through RowProxy. Expansion, filtering, moves and rebinding invalidate its cache. Events retain node-path semantics; the tree model still uses full snapshots.
