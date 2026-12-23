# Tab

## Overview

The Tab widget provides a row of tabs at the top; clicking a tab switches the content page below. Each TabPage can carry a **content template** (its children are that page's content). Tab **forwards** mouse, keyboard, IME and other interactions to interactive widgets inside the current page (Input / TextArea / Slider / Splitter / Select / Button etc.), and caches content to avoid rebuilding every frame.

## Naming: Tab / TabControl / TabPage / TabItem

`Tab` and `TabControl` have **no functional difference** — they are two spellings of the same widget: the source routes them through the **same match branch**, both constructing the same Rust struct `tab::TabControl`. `TabPage` and `TabItem` are likewise two spellings of the "tab page" child node.

| Name | Role | Relation |
|------|------|------|
| `Tab` | DSL tag (**recommended primary**) | Fully equivalent to `TabControl` |
| `TabControl` | DSL tag (alias) / Rust struct name | Fully equivalent to `Tab`; also the internal type's name |
| `TabPage` | Page child tag (**recommended primary**) | Fully equivalent to `TabItem` |
| `TabItem` | Page child tag (alias) | Fully equivalent to `TabPage` |

- Constructor mapping: in `create_widget`, `"Tab" | "TabControl" => TabControl::new(...)`; `"TabPage" | "TabItem"` parse to the same page.
- Attributes, events, rendering and interaction forwarding are **identical** — pick either; this manual uniformly uses `Tab` / `TabPage`.
- The only difference is "why two names": `Tab` is the shorthand primary; `TabControl` keeps the Rust struct name (Qt `QTabWidget` style) as a compatibility alias.

## Code examples

### Basic usage

```qml
Tab {
    width: 400px
    height: 300px
    tab-height: 36

    TabPage {
        title: "Basic"
        Label { text: "This is the basic page" }
    }
    TabPage {
        title: "Advanced"
        Input { placeholder: "Type here" }
    }
    TabPage {
        title: "About"
        Label { text: "Version 1.0" }
    }
}
```

### Styled tabs

```qml
Tab {
    width: 420px
    height: 320px
    background-color: #1e1e23
    border-color: #409EFF
    border-width: 1px
    border-radius: 6px
    TabPage { title: "A" }
    TabPage { title: "B" }
}
```

### Closable / addable (card style)

The tab bar defaults to **browser-tab style**: unselected tabs are fully-closed rounded pill cards (same background as the bar, stroke only); the **selected tab has rounded top corners and an open bottom**, joining the content panel below in the same solid colour (`primary` stroke/text), visually continuous with the content. Colours adapt to the theme.
`closable` shows a **×** delete button on each tab's right; `addable` shows a **+** append button at the end — both are **optional switches, off by default**.

```qml
Tab {
    width: 460px
    height: 300px
    closable: true      // each tab shows a × close button
    addable: true       // a + append button at the end
    @close: "on_tab_close"   // clicking ×: removes that page internally, then callbacks (item_index=removed index, item_data=original title)
    @add: "on_tab_add"       // clicking +: appends "Tab N" internally, selects it, then callbacks (item_index=new index, item_data=new title)
    @change: "on_tab_change" // switching tabs (item_index=new selected index, item_data=title)
    TabPage { title: "Tab 1" Label { text: "Page 1" } }
    TabPage { title: "Tab 2" Label { text: "Page 2" } }
    TabPage { title: "Tab 3" Label { text: "Page 3" } }
}
```

> Clicking × **actually removes** the corresponding page (selected index auto-shrinks); clicking + **actually appends** a default-titled page; both then dispatch `@close` / `@add` respectively for app-side data sync.

### Borderless underline style (tab-style: "line")

Setting `tab-style` to `"line"` (alias `"underline"`) switches to the **borderless underline style**: tabs are plain text, **no card borders or frame**; the selected item's text takes the primary colour with a primary **underline bar** at its bottom, and a separator line runs along the tab bar's bottom. Fits the minimal inline tabs of screenshots.

```qml
Tab {
    width: 460px
    height: 260px
    tab-height: 40
    tab-style: "line"   // borderless underline style (default "card" = rounded card style)
    TabPage { title: "Tab-0" Label { text: "Page 0" } }
    TabPage { title: "Tab-1" Label { text: "Page 1" } }
    TabPage { title: "Tab-2" Label { text: "Page 2" } }
}
```

> String attribute values need quotes (`tab-style: "line"`). The underline style also supports `closable` / `addable` (rendered as plain-text × / +); without a frame, `border-*` attributes don't apply to the tab bar in this style.

## Tab strip overflow horizontal scrolling

When the total tab card width (estimated from title character counts, plus a × region per card when `closable`) exceeds the `Tab` width, the strip enters overflow mode automatically, no switch needed:

- **Overlaid horizontal scrollbar**: a 4px thin scrollbar overlays the strip's bottom edge (no layout height), track base `theme.on_surface_color` semi-transparent, thumb `theme.list_scrollbar_color`; the thumb is draggable and clicking the track jumps to that position.
- **`+` pinned to the right edge**: with `addable`, once overflowing the `+` no longer sits at the content's end (it would scroll out of view) but pins to the strip's right edge, not scrolling with tabs — same semantics as Table's locked columns; the tab viewport yields the button's width, so scrolled-out cards never slide under it. When not overflowing, `+` still follows the last tab.
- **Wheel ownership**: with the cursor inside the tab strip (height `tab-height`) and overflowing, the wheel is **exclusively owned by the strip** for horizontal pushing (scroll down = move right, trackpad horizontal deltas take priority), never piercing even at boundaries; with the cursor over content, the wheel returns to the outer `ScrollView`.
- **Auto scroll into view**: selecting a tab, `add_page` / clicking `+` aligns an off-viewport card to the left/right edge with minimal scrolling; after deleting a tab, scroll offset reclaims to the new scrollable range, avoiding trailing blank.

## Tab bar placement (tab-position)

`tab-position` decides where the tab bar sits relative to content; value needs quotes, default `"top"`:

| Value | Layout | Main axis (tab arrangement / overflow scroll direction) |
|------|------|------|
| `"top"` | Tab bar above, content below (default) | Horizontal (horizontal overflow scrolling) |
| `"bottom"` | Tab bar below, content above | Horizontal (horizontal overflow scrolling, mirrored vertically) |
| `"left"` | Tab bar left, content right | Vertical (vertical stacking; overflow switches to vertical scroll) |
| `"right"` | Tab bar right, content left | Vertical (vertical stacking; overflow switches to vertical scroll) |

- With `"left"` / `"right"`, the tab bar is **vertical**: `tab-height` then means the bar's **width** (cross-axis thickness); tab items stack vertically at their intrinsic heights; when the items' total height overflows, the scrollbar overlays along the divider side.
- Content/strip rectangles, hit coordinate conversion, the overflow scrollbar and `+` pinning all switch automatically with `tab-position`; all four placements combine with both `card` / `line` styles.

## Named content templates TabTemplate + type keys + data-driven dynamic pages

When many tab pages share the **same content structure with different data**, named templates avoid per-page duplication:

- **`TabTemplate` (named content template pool)**: declare `TabTemplate { name: "key" …content… }` under `Tab`; its content subtree joins the template pool. Keys may be `name` / `type` / `key`.
- **`type` key reference**: `TabPage { title: "Order A" type: "detail" }` carries no inline content, referencing the same-named pool template by `type`; content resolves **lazily** at build/render (declaration order of templates and pages is irrelevant).
- **first-child wrapping fix**: when a `TabPage` (or `TabTemplate`) declares **multiple** children directly, they are auto-wrapped into a `VLayout` container rendered as a whole; the old implementation took only the first child and dropped the rest. A single child is still used directly (zero regression).

```qml
Tab {
    width: 460px
    height: 200px
    TabTemplate { name: "detail" VLayout { space: 8px Label { text: "Detail title" } Label { text: "Detail content" } } }
    TabPage { title: "Order A" type: "detail" }   // reference the named template
    TabPage { title: "Order B" type: "detail" }
    TabPage { title: "Multi-child" Label { text: "Line 1" } Label { text: "Line 2" } }  // multi-child auto-wrapped
}
```

- **Data-driven dynamic pages** (imperative API): `set_pages_from_data(Vec<TabDynamicPage>)` rebuilds tab pages in bulk from a data list — each item takes a pool template by `type_key` and instantiates its `{{field}}` placeholders with `vars` as that page's content. See the API section below.

```rust,ignore
tab.register_template("detail", detail_tpl);
tab.set_pages_from_data(vec![
    TabDynamicPage { title: "Order A".into(), type_key: "detail".into(),
        vars: [("name".to_string(), "Zhang San".to_string())].into_iter().collect() },
]);
```

## Business keys, hidden bindings and view inlining

A group of independent setting pages can be hosted by a single `Tab` using `value` + `active-value` + `hidden` + `src`:

```qml
Tab {
    width: match_parent
    height: match_parent
    tab-style: "line"
    tab-height: 44
    tab-bg-color: "#ffffff"
    tab-text-color: "#606266"
    tab-text-active-color: "#409EFF"
    tab-font-size: 14
    tab-active-font-weight: "bold"
    tab-item-spacing: 8
    active-value: "sys"

    TabPage { title: "Users" value: "user" src: "ui/user_manage" }
    TabPage { title: "Critical" value: "critical" hidden: {{sub_tabs_locked}} src: "ui/critical_maintain" }
    TabPage { title: "System" value: "sys" src: "ui/settings" }
}
```

- **`active-value`**: selects the initial page by `TabPage.value`; `select_page_by_value("critical")` switches by key at runtime, stable across page reordering.
- **`hidden`**: `TabPage`'s own `hidden` is now collected into `layout_bindings` (`{{field}}` / `{{expr}}`). Hidden pages render no tab, occupy no hit slot, cannot be selected, and the selected index clamps to the nearest visible page.
- **`src` (`view` alias)**: shares the compile-time `Include` expander — the target `.ui` is recursively expanded and inlined as the page's content subtree, with the `src` attribute removed. `include_bytes!` dependency tracking and hot reload apply automatically. Inlined `@click` / `{{field}}` bindings belong to the **host View** (same semantics as `Include`), i.e. one View hosts multiple TabPages rather than instantiating separate View objects.
- **Navigation fragment**: `nav("ui/setting_shell#critical")` strips `#critical` and selects the matching `TabPage.value` after the target view is built; the top-level rail highlight still follows the base name `ui/setting_shell`.

## Tab Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| tab-height | Tab bar height (px); with `tab-position` `left`/`right`, its **width** | number | — | 36 |
| tab-width | Tab strip **main-axis length** (px/`%` converted to fixed pixels at frame build from Tab's own main-axis size, **does not scale with the window**; only when unset does it live-follow the widget's main-axis size) | number / string | — | unset (uses widget main-axis size) |
| tab-item-width | **Uniform tab width**: every tab's main-axis width takes this value; combined with `elide` gives "narrow tabs with ellipsis" | number (px) | ≥ 40 | unset (estimated from title) |
| tab-padding | Tab inner padding: tab width = title text width + 2×value, floor 40 | number (px) | — | unset (estimated from title) |
| tab-overflow | Overflow form: `scroll` shows `<` `>` arrows at both ends; `ellipsis` shows no arrows, tabs share the viewport equally with titles auto-`…`-truncated (horizontal `top`/`bottom` only; vertical falls back to `scroll`) | string | `"scroll"` / `"ellipsis"` | `"scroll"` |
| tab-font-size | Tab title font size (affects both width estimation and drawing) | number | — | 13 |
| tab-active-font-weight | Font weight of the selected tab title (`"bold"` for bold) | string | `"bold"` / `"normal"` | `"normal"` |
| tab-item-spacing | Gap between adjacent tabs (layout and hit testing) | number (px) | ≥ 0 | 4 |
| tab-active-bg-color | Selected tab background colour (optional, for inline tab highlight) | string | colour value | none |
| tab-active-pressed-bg-color | Selected tab pressed colour (overrides `tab-active-bg-color`) | string | colour value | none |
| active-value | Initial selected business key (matches `TabPage.value`) | string | — | unset |
| tab-style | Tab bar style (value needs quotes) | string | `"card"` (rounded cards) / `"line"` (borderless underline, alias `"underline"`) | `"card"` |
| tab-position | Tab bar placement (value needs quotes) | string | `"top"` / `"bottom"` / `"left"` / `"right"` | `"top"` |
| closable | Show a × delete button per tab | bool | true / false | false |
| addable | Show a + append button at the end | bool | true / false | false |
| switchable | Whether clicking may switch pages (`false`: clicking main/split bar tabs never switches; only programmatic switching works) | bool | true / false | true |
| background-color | Content area background (gradient allowed, quote values) | string | colour value | none |
| border-width | Border width (px) | number | — | none |
| border-color | Border colour (gradient allowed, quote values) | string | colour value | none |
| border-radius | Content area corner radius (px) | number | — | 0 |
| draggable | Enable tab-header dragging (in-strip reordering + content-edge splitting, framework-managed) | bool | true / false | false |
| elide | Ellipsis direction for **tab titles** when too wide (single line, same source as Label) | string | start / middle / end / none | none |
| max-lines | Max tab title lines (`0`=unlimited; titles are single-line; `>0` truncates, last line ellipsized per elide) | number | ≥ 0 | 0 |

### TabPage Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| title | Tab title (`text` / `label` aliases) | string | — | `""` |
| width | This tab's fixed width (per-tab semantics, floor 40); unset falls to Tab-level policy (`tab-item-width` / `tab-padding` / title estimation) | number (px) | ≥ 40 | unset |
| type | Key referencing a `TabTemplate` named content template (`template` / `key` aliases); effective when there are no inline children | string | — | unset |
| value | Business key of this page (`active-value` alias also accepted), used by `active-value` and `select_page_by_value` | string | — | unset |
| src | Inline another view's `.ui` content as this page's content (`view` alias; `ui/xxx` or `xxx.ui` accepted), expanded at compile time | string | relative path | — |
| hidden | Hide this page: no tab rendered, no hit slot; supports `{{field}}` / `{{expr}}` model bindings; selection clamps to the nearest visible page | bool | true / false | false |
| disabled | Disable this page: tab greyed, no hover highlight, click doesn't switch (`select_page` programmatic switching unaffected) | bool | true / false | false |

A page's **children** serve as its content template (multiple children auto-wrapped into a `VLayout` rendered as a whole); without children, a `type` key references the named template as content, otherwise the page shows only a title placeholder.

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

## Tab API

| Method | Description | Returns |
|------|------|------|
| `add_page(title)` | Append a title-only page | `usize` (index) |
| `add_page_with_template(title, template)` | Append a page with a content template | `usize` |
| `select_page(index)` | Select the given page | — |
| `get_page_count()` | Page count | `usize` |
| `get_selected_title()` | Currently selected title | `Option<String>` |
| `handle_mouse_pressed(mx, my)` | Strip click: hit body to select / × delete / + append / drag overflow thumb | `TabStripAction` (`Selected`/`Closed`/`Added`/`StripThumb`/`Ignored`) |
| `strip_scroll_by(delta)` | Push the strip by an offset (positive = right); returns whether it changed, after clamping | `bool` |
| `strip_can_hscroll()` | Whether the strip has overflowed into horizontal scrolling | `bool` |
| `set_item_template(template)` | Set a custom tab-item template (`TabItemLayout`), recomputing page widths | — |
| `register_template(name, template)` | Register a `TabTemplate` in the named pool (for `type` keys / data instantiation) | — |
| `add_page_with_type(title, type_key)` | Append a page referencing a named template (`type` key), content resolved lazily at build | `usize` |
| `set_pages_from_data(items)` | Bulk rebuild pages from `Vec<TabDynamicPage>` (template by `type_key`, `{{field}}` instantiated by `vars`), clearing existing pages and selection/scroll state | — |
| `detach_page(index)` | **Move out** main-bar page `index` and return its `TabDynamicPage` data (selected index auto-clamped, scroll offset reclaimed) — lets the app "detach into an independent window" by data | `Option<TabDynamicPage>` |
| `drag_detach_intent(x, y)` | Whether landing point `(x,y)` is **outside the content area** (= detach intent), complementary to `drag_split_intent` | `bool` |
| `data_pages_snapshot()` | Snapshot current data pages + selection + **split state** (`TabSplitState`), for archiving before tree rebuilds | `Option<(Vec<TabDynamicPage>, usize, TabSplitState)>` |
| `restore_data_pages(items, selected, split)` | Restore data pages + selection + split state: after `set_pages_from_data`, replays `move_tab_to_split` by split-bar titles and restores `split_selected`/`split_ratio` | — |

## Tab Events

Tab dispatches these DSL events via strip interaction (`@change` / `@close` / `@add` callback names registered on the `Tab` node):

| Event | When | Payload |
|------|----------|----------|
| `@change` | Clicking a tab body switches the selected page | `item_index`=new selected index, `item_data`=title |
| `@close` | With `closable`, clicking a tab's × | `item_index`=removed index, `item_data`=original title |
| `@add` | With `addable`, clicking + (end of content when not overflowing; pinned to the strip's right edge when overflowing) | `item_index`=new page index, `item_data`=new title |

::: warning Notes
- Tab intrinsic width is estimated from title text **script-aware**: full-width (CJK / kana / Hangul / full-width punctuation) ≈ 1.0em, half-width ≈ 0.55em; at font size 13 a CJK char ≈ 13px, a letter ≈ 7px; tab width = 20 + text width (floor 28). With `closable`, each tab reserves ×-region width on the right; laid left to right. Three declared width channels exist: `tab-item-width` (uniform strip-wide), `tab-padding` (text width + 2×pad) and per-tab `width` on `TabPage`; once declared, estimation no longer applies.
- Overflowing tabs default to `<` `>` scroll arrows at both ends (22px each) + overflow scrolling; with `tab-overflow: "ellipsis"` no arrows appear and tabs compress equally into the strip with auto tail-ellipsis (vertical strips don't apply).
- Only the strip area (height `tab-height`) responds to switch/close/add clicks; page-inner widget interactions are forwarded by Tab. The strip's bottom 4px is the overflow scrollbar hit band (with 1px top tolerance), higher priority than tab cards.
- Clicking × really deletes the page, clicking + really appends one (default title "Tab N"); apps sync their own data models via `@close`/`@add`.
- Content-page widgets are cached and reused; switching pages doesn't rebuild, avoiding lost input focus/state.
:::

::: tip Calendar `@change` inside pages
`Calendar` in TabPage content shares top-level semantics: clicking a cell selects and dispatches `year-month-day`; with `clearable` on, clicking the header `×` dispatches an **empty string** — both enter `Tab.pending_events` under **the calendar's own component id** and bubble up. Previously this branch swallowed clicks without dispatching anything, so page-calendar `@change` was broken. See [Calendar](calendar.md).
:::

## Locked switching (switchable / disabled)

Two granularities control "can the user switch pages", both **unaffected by programmatic switching** (`select_page` / `select_split_page`) — controlled-switch semantics:

```xml
<Tab tab-style: "line" switchable: "false">
    <TabPage title: "Home" />
    <TabPage title: "Reports (not available)" disabled: "true" />
</Tab>
```

- `switchable="false"` (Tab level): clicking **any** tab body on the main/split bar doesn't switch (returns `Ignored`);
  ×/＋/overflow arrows unaffected.
- `disabled="true"` (written on `TabPage`/`TabItem`): only that tab greys out, no hover highlight, click doesn't switch;
  other pages switch normally; that page's × still closes it.
- Imperative API: `set_page_disabled(index, true)` / `is_page_disabled(index)` mutate/query at runtime
  (apps must mark dirty to repaint after changes); combined with `@change` this builds an "unsaved work blocks leaving" guard — once locked, clicks no longer fire `@change`, and the guard logic only needs its own check before a programmatic `select_page`, no re-locking.
- Paths locks don't cover: drag reordering and splitting are governed by the `draggable` switch (off by default); `detach_page` is a programmatic API, unaffected by any lock.
- Gates: `switchable_false_blocks_strip_click` / `disabled_page_blocks_select_others_ok`.

## Tab drag reordering and splitting (framework-managed)

One line `draggable: true` on `Tab` (no `drop-target`, no `@drop` write-back code) yields IDEA-style tab dragging:
Tab declares itself the **same-source default drop target**, and during drags the bus hands placement directly to Tab.

| Drag | Release result | Base method |
|------|----------|----------|
| Drag left/right within the main strip (up/down when vertical) | Insertion line follows the cursor; release reorders pages; selection follows the dragged page | `reorder_page(index, insert)` |
| Drag to the content area's four edges (left/right = vertical split, top/bottom = horizontal split) | That edge highlights a preview; release splits the page into the **split bar** (with its own mini tab strip on top) | `drag_split_intent` + `move_tab_to_split` |
| Drag to the content area's centre (Center) / main bar down to one page | No intervention; `@drop` dispatches normally to the app | — |
| Drag left/right within the **split bar's mini strip** | Insertion line follows the cursor; release reorders split pages | `reorder_split_page` |
| Drag a split page back onto **any main-strip tab** | The page **merges back** to the main bar's end and is selected (IDEA "detach recall" feel) | `merge_split_back` |
| Click the × to that page's right on the split bar's mini strip | The page **merges back** to the main bar's end and is selected (independent of `closable`) | `merge_split_back` |

A draggable divider sits between the two split panes (dragging changes `split_ratio`, both panes re-flow and rebuild); `unsplit_all()` merges all split pages back in one click.

::: warning Notes
- During drags, landing points within the whole Tab rectangle belong to Tab (`owns_drag_drop_zone`): prevents List/Table in page content from stealing the insertion line while tabs are dragged. When the cursor leaves this Tab's rectangle (e.g. dragged toward another widget), it's no longer same-source and the whole split/reorder machinery stays out.
- Auto-management only changes **Tab-internal structure** (pages moving between strip/split bar); it doesn't write back the model of `data`/`set_pages_from_data`; if the page set is data-driven by the app, sync your model in `@drop`. **Split page dragged back to the main bar** is a structural change (`Restructured`), repaint-only, never queued into row-model write-backs.
- Drag threshold 4px: pressing a tab but moving less than 4px still counts as a normal click (page switching isn't lost).
- Drag sources come from the main strip **and the split bar's mini strip** (`hit_drag_item` checks the split strip first, then the main strip): dragging a split page's title = split reorder / drag back to merge; the × region (merge handle) isn't a drag source, reserved for the click path.
:::

## Detach into an independent window and split-state persistence

### Detach into an independent window (B1)

The framework only provides **geometry and data primitives**; opening a real system top-level window is app-side wiring (since "which host opens the new window" is application-domain knowledge):

- `detach_page(index)` moves a main-bar page out and returns its `TabDynamicPage` (title / `type_key` / `vars`) for the app to rebuild that page's content in a new window; the selected index auto-clamps.
- `drag_detach_intent(x, y)` decides whether the landing point is **outside the content area** (complementary to `drag_split_intent`'s four-edge hit).

> **Trigger semantics (key constraint)**: framework DnD is **intra-window** (OS drag-drop is initially outbound-only), so release points dragged outside the OS window
> **never post back to Tab `@drop`** — the "drag out of the window" gesture cannot reliably trigger detach. Designers therefore use the **tab context-menu "Detach into independent window"**
> as the reliable entry (IDEA's Move Tab to New Window): `detach_page` fetches the data → carries the document path via `nav_context` →
> `navigate_to_view("ui/detached_editor")`; that view's root is a `Window`, and on desktop multi-window the framework opens a **real system top-level window** for it via `CreateWindowForView`
> (same mechanism as the F5 independent-window preview). `drag_detach_intent` remains for landing zones that can still post back.

### Split state survives full tree rebuilds (C2 framework fix)

Data-driven Tabs (`set_pages_from_data`) snapshot via `get_all_data_tab_pages` → restore via `restore_data_tab_pages` on full tree rebuilds.
Early on, `data_pages_snapshot`/`restore_data_pages` only round-tripped `(pages, selected)`, while `set_pages_from_data` **clears `split_pages`** —
so an established split was flattened back into the main bar by rebuilds triggered via `open_file→switch_mode`/resize/maximize. Now `TabSplitState`
(`titles` / `vertical` / `selected` / `ratio`) travels with the snapshot; `restore_data_pages` replays the split after `set_pages_from_data` by split-bar titles
via `page_index_of_title` + `move_tab_to_split`, so split state stably survives rebuilds (gate `split_state_survives_tree_rebuild_roundtrip`).

## Addressing page children by id

Each page's content (including `TabTemplate` named-template pages and `data`-driven dynamic pages) doesn't enter the main registry, but **as long as `id:` is written, `global_api::with_widget_by_id` can hit it** — page building records the template's `id:` into `Widget::inner_dsl_entries` and hands it out (children need not override `Widget::dsl_id`); nested containers are covered recursively.
Page widgets are outside the dirty-rect system; hits trigger a full-frame redraw.

## Page children and model bindings

Page content doesn't enter the main registry, but **all three binding tiers are wired** — older docs said only "not in the main registry, addressable by id", which could be misread as "just a different addressing scheme"; the real misreading to guard against is "page-inner `{{}}` follows the model automatically". The full semantics, by attribute category, in three channels:

| Form | Registry | Path |
|---|---|---|
| Non-layout attributes (`text` / `color` / `src` …) with `{{field}}`, `{{expression}}`, `` `template` `` | `attr_bindings` | Restore outlet `WidgetRegistry::set_widget_attr`: after a main-table miss, drills into Tab via the host's `set_inner_widget_attr`; page widgets are outside the dirty-rect system ⇒ on hit **full-frame redraw** |
| Collection data sources `data:` / `options:` / `model:` | `options_bindings` | `set_list_data_any` → `set_list_data_in_tab_control` drills into every page (Tab / ScrollView / Splitter outlets all covered) |
| Layout attributes: `width` `height` `x` `y` `weight` `min_*` `max_*` `padding*` `margin*` `space` `gap` **`hidden`** (including condition-branch-folded `hidden: expression`) | `layout_bindings` | Evaluate → bake back into the DSL component tree → `locate` → **full tree rebuild** (same path as main-tree widgets, so page widgets' size/visibility changes re-flow together) |

Two hard constraints:

1. **Only `TabPage`'s own `hidden` takes model bindings**: `hidden: {{field}}` / `{{expr}}` is collected into `layout_bindings`, evaluated and baked back to a literal for the Tab builder (hide tab, skip hit testing, clamp selection); `title` / `type` / `value` remain literal and register no binding table. Imperative control is also available via `set_page_hidden(index, hidden)`.
2. **Page-inner `{{field}}` and `set_pages_from_data`'s `vars` instantiation are two semantics**: the latter bakes `{{…}}` into literals at `instantiate_template`; templates on that path no longer participate in model restore. Don't mix both expectations on one template.

Also note: when the same named template (`TabTemplate` + `type` key) is reused by multiple pages, each page's instances **share the same `id:`s** ⇒ binding restore writes to all instances at once. For per-page independent data use `data`-driven pages, or give each page's children different `id:`s.

Gates (`widget_factory.rs`'s `inner_layout_binding_tests`): `tab_page_layout_attrs_go_to_layout_table` (layout table collects, attribute table doesn't, field reverse-lookup unpolluted), `tab_page_conditional_hidden_expression_is_collected` (condition-branch expression `hidden`), `dialog_inner_layout_attrs_share_the_same_channel` (overlays and Tab pages share one channel, no per-host forks), `main_tree_layout_binding_is_unchanged` (main tree zero regression), `tab_page_inner_widget_receives_scalar_binding` (E2E: binding-replayed values really land on page widgets), `tab_page_layout_binding_substitutes_into_dsl_tree` (E2E downstream: the layout table bakes back into the component tree via the production `eval_binding_expr` + `substitute_layout_attrs`; `hidden` is truly read by the truncation check, sizes bake into concrete numbers).

## id lifecycle and invalidation

Page-inner ids follow "**switching pages never invalidates; removing/replacing data does**" (gates
`with_widget_by_id_follows_active_tab_page` / `with_widget_by_id_forgets_page_children_after_page_detached`):

- **Switching pages (`select_page`) never invalidates**: all pages (including split) are built; switching only changes the selected index and doesn't clear page caches —
  a switched-away page's ids **remain addressable**. When the same `id:` appears in multiple pages, hit priority follows
  `page_search_order` (main bar's current page → split bar's current page → remaining pages), i.e. "whichever page is active, its instance is hit".
- **Invalidated after page removal (`detach_page`)**: `detach_page` (the "detach into an independent window" entry) drops the page object with its details, immediately invalidating all that page's ids; other pages unaffected.
- **Invalidated after wholesale data-page replacement (`set_pages_from_data`)**: data-driven pages are wholesale replaced on tree-rebuild restore; old page objects drop and old ids no longer hit (unless the new data happens to carry widgets with the same ids).
- **Invalidated after changing placement (`set_tab_position`)**: page widgets and detail caches clear, then rebuild per the new placement; old ids unhittable until rebuild.
- **Full tree rebuild**: page widgets rebuild from templates; ids still hit, but point at new instances (old instances' runtime state isn't kept).

## Keyboard / accessibility

- **Focus**: `Tab` is in the focusable whitelist, reachable via `Tab`/`Shift-Tab`, with the registry drawing the generic focus ring; per-widget `focusable: false` exits traversal.
  Rich tab-switching semantics like `Enter`/arrow keys remain Tab's own existing `handle_key` (not taken over this milestone, zero regression).
- **Accessibility**: the three attributes `accessible-name`/`accessible-role`/`accessible-hidden` can be written (tags not in the default role table default to `generic`).
  See [Keyboard focus navigation](focus_navigation.md) · [Accessibility](accessibility.md).

## See also

- [Unified container layout semantics: padding-* / space / hidden / weight](container.md)
- [Container](container.md)
- [ScrollView](scrollview.md)
- [Input](input.md)
