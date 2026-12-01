# Drawer

## Overview

The Drawer is a panel sliding out from a window edge (left / right / top / bottom), commonly used for filter panels, detail panels, navigation menus and other interactions that temporarily occupy one side. Drawer belongs to the Overlay family together with Dialog: place it under the page root (or `Window`), not inside a ScrollView — it doesn't shift with scroll offsets and doesn't participate in main layout.

The panel is composed of a **fullscreen semi-transparent mask + edge-attached panel + title bar (with ✕ close button) + custom content area**; `placement` decides the edge axis: left / right drawers span the full window height (width via `width`, default 30%), top / bottom drawers span the full window width (height via `height`, default 30%).

## Code examples

### Basic usage

Hidden by default when declared (`visible: false`); shown from a button callback.

```qml
Window {
    # ... page content
    Drawer {
        placement: right
        width: 30%
        title: "Profile"
        visible: false
        close-on-click-modal: true
        @close: "on_drawer_close"
    }
}
```

```rust
#[callback]
async fn open_drawer(&mut self) {
    huiyu_gui::core::common::global_api::show_drawer_by_ui_name(&self.ui_name);
}

#[callback]
async fn close_drawer(&mut self) {
    huiyu_gui::core::common::global_api::hide_drawer_by_ui_name(&self.ui_name);
}
```

A complete example lives in the component gallery's "Drawer" page: page fragment `huiyu-gui-example/assets/ui/ac/drawer.ui`; the drawer itself is declared at the shell root of
`huiyu-gui-example/assets/ui/ac/all_components.ui`, callbacks in `huiyu-gui-example/src/view/all_components.rs`.
(The Drawer body must sit at the shell root / page root — not inside slots like `content_slot` that rebuild partially.)

## Drawer Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| placement | Slide-out direction (edge axis) | string | `left` / `right` / `top` / `bottom` | `right` |
| width | Panel width for left / right drawers (% base = window width) | number (px/%) | — | 30% |
| height | Panel height for top / bottom drawers (% base = window height) | number (px/%) | — | 30% |
| title | Title bar text | string | — | — |
| content | Content text (plain text when no custom children) | string | — | — |
| visible | Visibility | boolean | true / false | false |
| close-on-click-modal | Whether clicking the mask (outside the panel) closes the drawer | boolean | true / false | true |
| closable | Whether the top-right ✕ close button shows and works; `false` hides it (mask close unaffected) | boolean | true / false | true |
| background-color | Panel background colour (gradients supported) | color | — | theme `dialog_bg_color` |
| border-color / border-width | Panel border colour / width | string / number | — | theme border |

::: tip Differences from Dialog
- The panel is **edge-positioned** — no `position` nine-grid, no title-bar dragging;
- No built-in "OK / Cancel" buttons; the only close paths are **✕ (disablable) / mask click (disablable) / Esc / programmatic hide**
  (when a child's dropdown panel is open inside the drawer, `Esc` closes that panel first);
- `height` of left / right drawers and `width` of top / bottom drawers are always the full window size; declaring them has no effect.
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

## Drawer Events

Any close path dispatches **both** a generic `@click` (value always `"close"`) and the semantic `@close`:

| Event | When | Callback |
|--------|----------|----------|
| @close | Closed via ✕ button / mask click / Esc / `hide_drawer_by_ui_name` | no value |
| @click | Any of the above close actions **additionally** dispatches it | `event.value` = `"close"` |

```rust
#[callback]
async fn on_drawer_close(&mut self) {
    debug!("drawer closed");
}
```

## Close-path switches (closable / close-on-click-modal)

The two user close paths have independent switches, useful for forced-read / forced-fill sidebars:

```qml
Drawer {
    placement: right
    closable: false             # hides and disables the top-right ✕ (clicks on the ✕ area fall into the panel, no close)
    close-on-click-modal: false # mask clicks no longer close (click swallowed, drawer stays visible)
    @close: "on_drawer_close"
}
```

- With both switches off, the drawer can only be closed programmatically via `hide_drawer_by_ui_name` / a `visible` binding.
- `closable` only controls ✕; mask close is independently controlled by `close-on-click-modal`.
- Gate tests: `default_close_paths_work`, `closable_false_blocks_close_button_click`, `close_on_click_modal_false_blocks_mask_but_x_still_closes` (drawer.rs).

## Custom content (a form inside the drawer)

Like Dialog, `Drawer` supports declaring **child components** in the DSL as the interactive content area. Children are laid out and held inside the Drawer (not in the main registry) and render with the panel in the Overlay layer; `{{}}` two-way bindings write back to the model in real time.

Event dispatch no longer uses the old "downcast-by-type forwarding" whitelist: during one dispatch, the drawer's content children are **temporarily promoted into the main table**
(the overlay-host content-children scope, called **HostScope** in code), and then the **exact same** dispatch chain as top-level widgets runs —
click / release / drag / move / wheel / key / character / IME / clipboard paste are all covered, so **every built-in widget** really lights up inside a drawer
(including ones that pop their own overlay panels like `Select` / `DatePicker`, see below). After dispatch the main table is restored verbatim;
children's dirty state is translated into a panel Overlay repaint; a wheel inside the panel **scrolls only the child**, never dragging the occluded
`ScrollView`/`Table` behind it.

```qml
Drawer {
    placement: right
    width: 30%
    title: "Profile"
    visible: false
    @close: "on_drawer_close"

    VLayout {
        width: match_parent
        height: match_parent
        space: 10px
        padding: 4px
        Label    { text: "Name:" }
        Input    { placeholder: "Enter name" text: {{drawer_name}} }
        Select   { placeholder: "Role" data: {{role_options}} value: {{drawer_role}} }
        DatePicker { value: {{drawer_date}} }
        CheckBox { text: "Receive notifications" checked: {{drawer_enabled}} }
        Button   { text: "Submit inside panel" @click: "on_drawer_submit" }
    }
}
```

```rust
// The content children's {{}} two-way bindings write back to the model; the inner Button's @click is routed by **child id**
// (when the press lands on a content child, event value is empty; the old "value bubbling" fallback
// only applies to clicks on ✕ / mask / panel chrome, which don't swap tables)
#[callback]
async fn on_drawer_submit(&mut self) {
    debug!("submit name={:?} enabled={}", self.drawer_name, self.drawer_enabled);
}
```

### Supported content children

**All widgets** — the whitelist is retired; the semantics match [`dialog.md` "Supported content children"](dialog.md) verbatim:
form widgets (including `Select` / `DatePicker` / `ColorPicker` / `Cascader` / `TreeSelect` / `Upload`), data & navigation widgets
(`List` / `Table` / `Tree` / `Tab` / `Pagination` / `Collapse`…) and display widgets (`Label` / `Image` / `Code` / `Canvas`…)
can all be written directly inside a drawer; `VLayout` / `HLayout` / `Box` still join the drawer's content stacking layout, while self-content containers like `ScrollView` / `Splitter` /
`Mask` / `MouseArea` are created as **leaf widgets** whose inner children follow the container's own existing chain (two capability layers stacked).

When a child pops its own overlay panel (e.g. a `Select` dropdown): the open panel stacks above the drawer, and the click that picks an option **stays out** of the scope
(the panel rect is outside the child rect); the existing "Overlay hit → source widget handles" chain takes over — isomorphic to widgets inside a `ScrollView`.
With a panel open, pressing `Esc` closes the panel first and **does not** pierce through to close the drawer; closing the drawer (✕ / mask / `hide_drawer` / `visible` bound to `false`)
also reclaims any overlays its children left behind — no orphans.

::: warning Known limits
- `draggable` / `drop-target` of children inside a drawer don't work: those sets are registered at **tree-build time** against the main registry, and children don't enter it.
- When focus is not on a drawer child, `@keydown` / `@keyup` still belong to the top-level widget (the scope locates the host by the focus pointer).
- Content children don't enter the main `WidgetRegistry` (the temporary table swap only lives for one dispatch), so orchestration that relies on global traversal (e.g. form validation) silently doesn't apply to them.
- After a window-resize-triggered full tree rebuild, content children's runtime interaction state (focus, temporary input, etc.) resets.
:::

::: tip Implicit tolerance: empty-string bindings at build time don't error
If a content child's `{{}}` attribute binding reads a model field that is still an empty string at **build time** (typically a `String::new()` initial value), the framework passes the empty string through as-is — no parse error, no panic: `total: {{msg_total}}` / `current: {{msg_page}}` are silently treated by `Pagination` as 0 items / 1 page. This is exactly what makes the "build overlay first, fetch data later" sequence work; if empty strings are ever tightened into parse errors, a explicit initial-value contract must be provided for business code (`documents/binding_expression.md`).
:::

Gate tests (`widget_trait::host_scope_content_tests`, `drawer.rs`):
`drawer_child_button_click_goes_through_generic_chain`, `drawer_child_select_opens_panel_commits_and_releases`,
`wheel_inside_drawer_scrolls_only_child_list`, `typing_goes_into_drawer_child_input`,
`hide_drawer_purges_child_dropdown`, `binding_style_close_is_self_healed_on_next_press`.

These only assert "the event was dispatched"; "someone received it" is pinned by the factory-level routing gates
`widget_factory::overlay_child_click_route_tests` (`drawer_child_click_is_routed` /
`tab_page_child_click_is_routed` / `tab_template_child_click_is_routed`): after tree-build registration,
a real dispatch is made with the **child id and empty value**; `DispatchOutcome::Miss` turns the test red.

## Collection and option binding drill-through

Children inside a drawer with **collection / option bindings** like `data: {{rows}}`, `options: {{opts}}`, `nodes: {{tree}}`, `model: {{items}}`
now feed back to the child in real time just like scalar `{{}}` bindings (not possible before the rework, see below).

The pre-rework breakpoint was not on the registration side — `register_dialog_inner_bindings` always collected children's `data:` / `options:` into the binding table — but on the **restore outlets**: each setter hand-wrote a host downcast whitelist, and the lists disagreed.

| Restore outlet | Hosts covered before | Missing |
|--------|------------------|--------|
| `set_list_data_any` / Tree / Table / Cascader / TreeSelect | Tab, ScrollView, Splitter | **Dialog / Drawer / FloatLayout** |
| `set_select_options` | ScrollView, Dialog, Drawer, FloatLayout, Splitter | **Tab** |
| `set_repeater_data` | Top-level main registry only | all containers |

Scalar bindings went through a different outlet (`set_widget_attr` → host `set_inner_widget_attr`, long since drilled through), so the symptom was "**on the same child, `text:` works but `data:` silently fails**" — easily misread as a typo in the field name.

All data / option setters now converge on one **numeric component-id addressing** path:

1. `Widget::inner_widget_by_numeric_id(id)` — a self-declared host hook, defaulting to "find by id in `child_widget_entries()`", so **any container that overrides `child_widget_entries` is automatically covered by collection restore**, no type registration needed (same philosophy as the runtime-state recursion);
2. `TabControl` overrides the hook with its own `find_widget_by_id` — because its `child_widget_entries` yields pages in **page order**, multiple pages from the same template (`TabTemplate` + dynamic pages) share the **same component id**, and a linear search would hit the first, **hidden** page in page order while the visible page stays blank;
3. If neither hits, `WidgetRegistry::find_widget_deep` iterates DFS along `child_widget_entries` as the fallback, covering arbitrary nesting ("a host's host": a `ScrollView` inside a drawer containing a `List`).

On hit, `needs_full_render` is always set: inner children are outside the dirty-rect system, marking dirty rects alone draws nothing.
**Type mismatch is not success** — if the id hits a `Label` while row data is being restored, it returns `false`,
so binding statistics honestly report "not pushed", and no dirty marking happens on the side (otherwise every frame degrades to a full-screen recomposite).

::: warning Semantics correction
An earlier proposal suggested "switch to `inner_dsl_entries()`". That is the channel for **DSL string ids**
(used by `with_widget_by_id("abc")`, see next section); `data:` / `options:` bindings hold
**numeric component ids** at runtime, whose drill-down outlets are `child_widget_entries()` and the new hook above. Don't mix the two.
:::

Gate tests (`widget_trait::inner_data_host_tests`):
`drawer_inner_list_receives_collection_data` (main gap: a `List` inside a drawer receives row data),
`tab_page_select_receives_options` (complementary gap: a page-level `Select` receives options),
`tab_current_page_wins_for_shared_template_id` (multi-page shared template feeds only the visible page),
`nested_host_owned_child_receives_collection_data` (a custom container overriding only `child_widget_entries` is covered),
`dialog_repeater_receives_data_and_type_mismatch_is_false` (`Repeater` gap fix + type mismatch returns false without marking dirty).

## Addressing content children by id

Drawer content children don't enter the main registry, but **as long as `id:` is written, `global_api::with_widget_by_id` can hit them** — content children record the template's `id:` into `Widget::inner_dsl_entries` at build time and hand it out (children need not override `Widget::dsl_id`); nested containers are covered recursively. Hits trigger a full-frame redraw; after content rebuilds, old `id`s become invalid immediately.

## Modal focus scope

While a Drawer is open, keyboard focus is **confined** to its scope: `Tab`/`Shift-Tab` cycles only among focusable widgets inside the drawer and cannot escape; after closing, focus is **returned** to the widget focused before opening (nesting handled layer by layer by the modal stack). Content children's focusable ids join the scope via the `Widget::focusable_inner_ids` hook. See [Keyboard focus navigation](focus_navigation.md).

## See also

- [Unified container layout semantics: padding-* / space / hidden / weight](container.md)
- [Dialog](dialog.md)
- [Popup](popup.md)
- [Button](button.md)
- [List — release-commit for List / GridView inside overlays: same-named section in list.md](list.md)
