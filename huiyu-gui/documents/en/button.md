# Button

## Overview

The Button is the most common action widget, used to trigger a command or action. Supports custom text, colours, border/radius, and hover-state styles.

## Code examples

### Basic usage

`text` defines the button label, `@click` binds the click callback.

```qml
Button {
    text: "Button"
    width: 100px
    height: 36px
    @click: "on_button_click"
}
```

```rust
#[callback]
async fn on_button_click(&mut self) {
    info!("[zoo] Button clicked!");
}
```

### Button types (type)

`type` aligns with Element UI's semantic colours: `default` / `primary` / `success` / `info` / `warning` / `danger`:

| type | Primary colour | Meaning |
|------|------|------|
| `default` | — | White background / `#dcdfe6` border / `#606266` text, hover turns light blue |
| `primary` | `#409EFF` | Primary action |
| `success` | `#67C23A` | Success / done |
| `info` | `#909399` | Info / neutral |
| `warning` | `#E6A23C` | Warning |
| `danger` | `#F56C6C` | Danger / delete |

Omitting `type` (or writing an unrecognized value) **disables type colouring entirely** — the button follows the theme fully (pixel-level zero regression for existing `.ui` files). Explicit `background-color` / `color` / `border-color` and `:hover` / `:clicked` / `:pressed` / `:active` pseudo-class colours **always win** over type derivation.

```qml
Button { text: "Default" type: "default" width: 96px height: 40px }
Button { text: "Primary" type: "primary" width: 96px height: 40px }
Button { text: "Success" type: "success" width: 96px height: 40px }
Button { text: "Info"    type: "info"    width: 96px height: 40px }
Button { text: "Warning" type: "warning" width: 96px height: 40px }
Button { text: "Danger"  type: "danger"  width: 96px height: 40px }
```

Size defaults also adjust with `type`: without `border-radius`, default 4px radius; without `border-width`, default 1px stroke (matching Element's look); without `type`, the historical defaults remain (square corners / 2px).

### Plain buttons

`plain: true` with `type` yields the plain style "light background + primary text + light border" (background = Element light-9, e.g. primary → `#ecf5ff`); hover / press inverts to solid primary.

```qml
Button { text: "Plain default" type: "default" plain: true width: 96px height: 40px }
Button { text: "Plain primary" type: "primary" plain: true width: 96px height: 40px }
Button { text: "Plain danger"  type: "danger"  plain: true width: 96px height: 40px }
```

### Round and circle

- `round: true`: capsule button; radius takes half the short side (ignoring `border-radius`);
- `circle: true`: same, and with equal width/height it becomes a perfect circle — most common for icon-only buttons.

```qml
Button { text: "Primary" type: "primary" round: true width: 96px height: 40px }

Button {
    type: "primary"
    plain: true
    circle: true
    width: 40px
    height: 40px
    icon: "assets/image/tool-fill.png"
    icon-width: 20px
    icon-height: 20px
}
```

### Custom colours

Customize appearance with `background-color`, `color` and other universal style attributes; declare hover-state styles inside a `:hover { ... }` block.

```qml
Button {
    text: "Primary"
    width: 100px
    height: 36px
    background-color: #4c8bf5
    color: #ffffff
    border-radius: 6px
    border: 1px solid #4c8bf5
    :hover {
        background-color: #6ba1ff
        border-color: #6ba1ff
    }
    @click: "on_submit"
}
```

> **Pseudo-class background default**: when a `:hover` / `:active` block **omits `background-color`**, the background defaults to `transparent` (no longer falling back to the theme's `button_bg_hover`), avoiding hover/selection painting the theme's white over your custom background — no need to hand-write `background-color: transparent`. Explicit backgrounds are unaffected; with **no `:active` block at all** a different fallback applies — see "Selected state (:active pseudo-class)" below.

### Selected state (:active pseudo-class)

The `:active` block, symmetric to `:hover`, declares the "current item selected" style (used with `active: true` / `active-group`, see "Exclusive selection groups" below):

```qml
Button {
    text: "Month"
    width: 60px height: 32px
    background-color: #ffffff color: #606266 border-width: 1px border-color: #dcdfe6
    :active { background-color: #409EFF; color: #ffffff; border-color: #409EFF; }
    active-group: "dlperiod" active-value: "month"
}
```

The `:active` block supports `background-color` / `border-color` / `color`, plus the selection indicator bar `active-bar-color` / `active-bar-width`.
**`border-width` is not supported** (border thickness has a single normal-state value; writing it in a pseudo-class block is ignored).

The same "selected state" resolves in three tiers by DSL form, mutually exclusive and visually distinguishable:

| DSL form | Background drawn when selected | Text colour when selected |
|------|------|------|
| `:active { background-color: X }` | X (expected behaviour) | the `color` inside `:active`, else the normal-state `color` |
| `:active { }` empty block, or block with only `color` | `transparent` ⇒ **draws nothing itself**, exposing the ancestor background (no residue in incremental frames either — see "`transparent` background and incremental redraw") | the `color` inside `:active` |
| No `:active` block at all | **Theme `primary`** (accent) | **Theme `on-primary`** |

In the third tier, background and text colour are **linked**: since the framework fills the background with primary, the text takes the contrast colour on primary. Before the rework, the two tiers fell back independently (background = theme normal grey, text = the white written for a blue background), producing a nearly unreadable "light grey background + white text", with no error raised. Therefore:

- Declaring `active: true` / `active-group` without any `:active` block emits a build-time **`warn!`**
  (once per button location, not spammed by tree rebuilds), noting the selected state will take the theme fallback and recommending explicit declaration;
- Writing an `:active` block (even only `color`) suppresses the warning; `type` buttons don't participate (they carry a full colour set);
- The selected border colour shares the background fallback (primary), avoiding a grey rim around the blue block.

### Toggled state (:clicked pseudo-class)

The `:clicked` block, symmetric to `:hover`, declares the "locked selected state after clicking" — toolbar highlights, toggle buttons, etc. After clicking, the button keeps the `:clicked` colours; clicking again (`toggle_clicked`) restores the normal state.

```qml
Button {
    text: "Ruler"
    width: 72px
    height: 30px
    background-color: #ffffff
    color: #303133
    border: 0
    border-radius: 6px
    :hover    { background-color: #ecf5ff; }
    :clicked  { background-color: #409eff; color: #ffffff; border-color: #409eff; }
    @click: "tool_ruler"
}
```

The `:clicked` block supports `background-color` / `border-color` / `color`, same semantics as `:hover`.

### Pressed state (:pressed pseudo-class)

The `:pressed` block declares the immediate style "while the mouse is held down". It applies only while held and restores immediately on release (no locking) — good for click feedback (darken on press).

```qml
Button {
    text: "Submit"
    width: 96px
    height: 32px
    background-color: #409eff
    color: #ffffff
    border-width: 0
    border-radius: 6px
    :hover   { background-color: #66b1ff; }
    :pressed { background-color: #337ecc; }   // darker while held, restored on release
    @click: "on_submit"
}
```

`:pressed` also supports `background-color` / `border-color` / `color` (gradients included), same semantics as `:hover`. State priority: disabled > pressed(:pressed) > locked-selected(:clicked) > hover(:hover) > normal. Without a `:pressed` declaration, pressing falls back to the theme's `button_bg_pressed` / `button_border_pressed`.

### Disabled state

Disable via DSL `disabled: true`, or at runtime via `set_enabled(false)`. Disabled buttons ignore clicks, hover and press (no `@click`, never entering `:hover` / `:pressed`), with colours faded per `type`:

- Solid buttons: primary lightened 50% toward white (e.g. `primary` → `#9FCEFF`) + white text;
- `plain` buttons: keep the very light background, border lightened one more step, text takes the lightened primary;
- Without `type`, theme disabled colours apply.

```qml
Button { text: "Disabled" type: "primary" disabled: true width: 96px height: 40px }
Button { text: "Disabled plain" type: "primary" plain: true disabled: true width: 96px height: 40px }
Button { text: "Disabled success" type: "success" round: true disabled: true width: 96px height: 40px }
```

```rust
// Runtime interaction switch
button.set_enabled(false);
// Or via attributes (same path as DSL; supports `disabled: {{expr}}` binding)
reg.set_widget_attr(widget_id, "disabled", "true");
// Runtime text / colour changes (triggers incremental redraw)
reg.set_widget_attr(widget_id, "text", "Submitted");
reg.set_widget_attr(widget_id, "background-color", "#4caf7d");
```

### Icon-only / icon + text

`icon` sets an icon resource path (same conventions as `Image`'s `src`, e.g. `"assets/image/tool-fill.png"`).
- **Omitting `text`** → icon-only mode, icon centred in the button;
- **Providing `text` too** → icon placed left of the text, icon+text centred as a unit.

`icon-width` / `icon-height` control the icon's drawn size (logical px, default 18×18). Icons are decoded and cached once at build time, not per-frame.

### Content alignment (centred by default)

That "centred" behaviour above is the default and can be overridden: `h-align` handles the horizontal axis, `v-align` the vertical one, both defaulting to `center`, and what gets aligned is **icon + text as a unit** (not just the text).

```qml
Button { text: "Left" h-align: "left" width: 160px height: 40px }
Button { text: "Bottom right" h-align: "right" v-align: "bottom" width: 160px height: 40px }
Button { text: "Centred" width: 160px height: 40px }        // omitting both axes = center
Button { text: "Centred unit" gravity: "center" width: 160px height: 40px }   // gravity/align shorthand is equivalent
```

> `gravity` (synonym `align`) is a two-axis shorthand: `left` / `right` only change the horizontal axis, `top` / `bottom` only the vertical one, `center` recentres both; the undeclared axis keeps its `center` default and isn't dragged along.
> Static form and runtime `{{}}` binding read the same vocabulary (the single entry points `effective_h_align` / `effective_v_align` in `huiyu-gui-ui`), so `h-align: {{state.align}}` behaves exactly like `h-align: left`.

Gaps use `padding-left` / `padding-right` / `padding-top` / `padding-bottom`, paired one-to-one with the two axes; the CSS-style `padding` shorthand (1-4 values) works too, with per-side declarations winning over the shorthand. The effective edge takes `max(border width, value)`: a padding smaller than the border is swallowed on purpose (content must never sit on the stroke).

```qml
Button { text: "Menu item" icon: "assets/image/edit.png" width: match_parent height: 32px
    h-align: left  padding-left: 10px }        // icon+text hug the left, 10px gap
Button { text: "Bottom right" h-align: right v-align: bottom padding-right: 8px padding-bottom: 6px }
```

> ⚠ One layout-side boundary: `FrameLayout` / `GridLayout` / `StackLayout` / `BoxLayout` already fold the **child's own** padding into the coordinate when placing children (`VLayout` / `HLayout` do not). So the same `Button { padding-left: 10px }` inside those four gets a box shifted by 10 plus content inset by 10, i.e. 20 in total. That is the pre-existing behaviour of those parents, not of Button; for exact gaps, put the padding on the wrapping container instead.

```qml
// Icon-only button
Button {
    width: 40px
    height: 40px
    icon: "assets/image/tool-fill.png"
    icon-width: 20px
    icon-height: 20px
    background-color: #409EFF
    border-width: 0
    border-radius: 6px
    @click: "on_tool"
}

// Icon + text
Button {
    text: "Edit"
    width: 120px
    height: 40px
    icon: "assets/image/edit-bold2-fill.png"
    background-color: #67c23a
    color: #ffffff
    border-width: 0
    border-radius: 6px
    @click: "on_edit"
}
```

### Gradient background and border

Beyond solid colours, `background-color` / `border-color` support CSS-style linear gradients `linear-gradient(...)`.

> ⚠ **Gradient values must be fully double-quoted**: the DSL lexer treats `,` and `;` as attribute separators and doesn't recognize brackets; an unquoted `linear-gradient(...)` fails to parse. Quoted, the whole string passes as one value, parsed by Button at runtime.

- Direction: 8 keyword directions (`to right` / `to left` / `to bottom` / `to top` / `to bottom right` etc.) or CSS angles (e.g. `135deg`; `0deg` points straight up, growing clockwise); default `to bottom` when omitted.
- Stops: at least 2, supporting `#rrggbb` / `#rrggbbaa` / named colours; each stop may carry a position percentage (e.g. `#ff0000 30%`), evenly distributed when omitted.
- Corners: gradients are natively drawn by the backend against the rounded-rect bounding box, matching solid-colour corner behaviour; without corners the border gradient strokes once, avoiding fragmented per-segment gradients.

```qml
Button {
    text: "Horizontal gradient"
    width: 140px
    height: 44px
    background-color: "linear-gradient(to right, #409eff, #667eea)"
    color: #ffffff
    border-width: 0
    border-radius: 8px
    @click: "on_submit"
}

Button {
    text: "Angular gradient"
    width: 140px
    height: 44px
    background-color: "linear-gradient(135deg, #30cfd0 0%, #330867 100%)"
    color: #ffffff
    border-width: 0
    border-radius: 22px
}

// Border gradient: transparent background + gradient stroke (single stroke for square corners)
Button {
    text: "Gradient border"
    width: 140px
    height: 44px
    background-color: #ffffff
    color: #303133
    border-width: 2
    border-radius: 0
    border-color: "linear-gradient(to right, #f56c6c, #409eff)"
}
```

> Implementation: gradients resolve via the shared `crate::ui::gradient_util::resolve_paint` into `ColorStyle::Gradient`, natively drawn by the `huiyu-gui-render-tiny-skia` backend against the shape's bounding box (both fill and stroke), no per-pixel bitmap. The `:hover` / `:clicked` / `:pressed` blocks' `background-color` / `border-color` accept gradient strings too.

## Button Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| text | Button label (omitted with icon = icon-only button) | string | — | — |
| type | Semantic type (aligned with Element UI): `default` / `primary` / `success` / `info` / `warning` / `danger`; omitted = no type colouring | string | see table above | — |
| plain | Plain (light) style: light background + primary text, hover inverts to solid; requires `type` | boolean | true / false | false |
| round | Capsule radius: radius takes half the short side (ignores `border-radius`) | boolean | true / false | false |
| circle | Circle: same as `round`; with equal width/height it's a perfect circle | boolean | true / false | false |
| disabled | Disable interaction (no `@click`, no hover/press response), colours faded per `type` | boolean | true / false | false |
| icon | Icon resource path | string(url) | e.g. `"assets/image/tool-fill.png"` | — |
| icon-width | Icon drawn width | number (px) | — | 18 |
| icon-height | Icon drawn height | number (px) | — | 18 |
| font-size | Text size | number (px) | — | 14 |
| h-align | Horizontal alignment of the **content (icon + text as one unit)**; the `left` default in the universal table describes container cross-axis only and does not apply to this widget's text | string | left / center / right | center |
| v-align | Vertical alignment of the **content (icon + text as one unit)** | string | top / center / bottom | center |
| padding-left / padding-right | Horizontal content inset: the gap when hugging left/right, symmetrically narrowing the usable width when centred; the actual edge takes `max(border width, value)` | number (px) | — | 0 |
| padding-top / padding-bottom | Vertical content inset, same rules | number (px) | — | 0 |
| elide | Ellipsis direction when text overflows (same source as Label, single line) | string | start / middle / end / none | none |
| max-lines | Max text lines (`0`=unlimited; `>0` truncates to one line, last line ellipsized per elide) | number | ≥ 0 | 0 |
| id | DSL string identifier for facades like `global_api::with_widget_by_id::<Button, _>` | string | — | — |
| width / height | Button size | number (px) | — | — |
| background-color | Background, solid or gradient (**quote gradient values**) | string | colour / `"linear-gradient(...)"` | theme |
| color | Text colour | string | colour value | theme |
| border | Border (width / style / colour) | string | `"1px solid #888888"` | — |
| border-width | Border width | number (px) | — | — |
| border-color | Border colour, solid or gradient (**quote gradient values**) | string | colour / `"linear-gradient(...)"` | — |
| border-radius | Corner radius | number (px) | — | 0 |
| visible | Visibility | boolean | true / false | true |
| active | Whether the first frame is selected (**initial value only**; at runtime rewritten by group radio or framework highlight; `is_active` is `#[bind(skip)]`, not `{{}}` bindable) | boolean | true / false | false |
| active-group | Exclusive group name: clicking auto-selects within the group (others cleared, clicked set). Not limited to rails — **content-page sub-tab bars apply too** | string | — | — |
| active-value | This button's value in the group: selection and highlight / rebuild restore use it to find the current item (without it the item doesn't join rebuild restore) | string | — | — |
| :hover block | Hover style block, supports `background-color` / `border-color` / `color`; omitted background defaults to `transparent` (no theme `button_bg_hover` fallback) | — | colour / gradient | background transparent, rest theme |
| :active block | Current-item selected/activated style block (persistent nav rails and content-page tab bars), supports `background-color` / `border-color` / `color` plus `active-bar-color` / `active-bar-width`; omitted background defaults to `transparent` | — | colour / gradient | background transparent, rest theme |
| :clicked block | Locked-selected style block after clicking; same three attributes | — | colour values | same as normal |
| :pressed block | While-held style block; same three attributes (gradients included), restored on release | — | colour / gradient | theme pressed colour |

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

## Button Events

| Event | Description | Callback |
|--------|------|----------|
| @click | Fires on button click | may take no args, or `&Event` (with `widget_id`) |

## Runtime methods (imperative)

Beyond declarative attributes, `Button` offers imperative interfaces (downcast after fetching `Box<dyn Widget>` from the `WidgetRegistry`, or via `set_widget_attr`):

| Method | Description |
|------|------|
| `set_enabled(bool)` / `is_enabled()` | Enable / disable interaction; disabled dispatches no `@click`, ignores hover |
| `toggle_clicked()` | Manually toggle the `:clicked` locked-selected state (with external state management) |
| `set_font_size(f32)` | Adjust font size at runtime |
| `set_widget_attr(id, "text", ..)` | Change text dynamically |
| `set_widget_attr(id, "background-color"/"color", ..)` | Change colours dynamically |

## Addressing by id (imperative)

`Button` supports the DSL `id:` string identifier: at build time the framework registers a `dsl_id → widget_id` index in `WidgetRegistry` by the `id` attribute (O(1) hit in the main table); for buttons inside hosts (`ScrollView` content / `Tab` pages / `Splitter` panels / `Dialog`, `Drawer`, `FloatLayout` content areas), hits resolve via the host's template `id:` details (`Widget::inner_dsl_entries`) with recursive drill-down inside the container. So the generic facade `global_api::with_widget_by_id::<Button, _>` hits the instance directly, without needing the internal `widget_id`.

```ui
Button {
    id: "btn_save"
    text: "Save"
    @click: "on_save"
}
```

```rust
use huiyu_gui_core::component::widget::button::Button;

// On hit the callback runs and the button auto-marks dirty for repaint; false means no hit (id typo, or the widget died with its view).
let ok = global_api::with_widget_by_id::<Button, _>("btn_save", |b| {
    b.label = "Saved".to_string();
});

// When multiple views Include the same .ui, use the view-scoped variant to avoid same-named ids hitting a non-focused view.
global_api::with_widget_by_id_in_view::<Button, _>(view_id, "btn_save", |b| {
    b.set_enabled(false);
});
```

Key points:

- Buttons without `id:` are unaffected: no index entry, `dsl_id()` is an empty string, and facades return `false` on empty ids without mis-hits.
- A hit only marks the button dirty (`mark_dirty`) for incremental rendering; no `request_data_sync` needed. Inside `ScrollView` content it still marks dirty rects; inside `Tab` pages / `Splitter` panels / `Dialog`, `Drawer`, `FloatLayout` content areas it switches to full-frame redraw (`mark_dirty_full`).
- `Button`'s `id: String` field is only the self-description and compatibility path for `Widget::dsl_id()`: main-table hits use the build-time index, and hits for host-inner widgets (`ScrollView` content / `Tab` pages / `Splitter` panels etc.) go through the host's template `id:` details (`Widget::inner_dsl_entries`) — **no longer dependent on the component field**; removing the field doesn't affect by-id hits anywhere.
- `id` is not a bindable attribute (`#[bind(skip)]`); it doesn't join `{{}}` replay and isn't rewritten by attribute bindings.
- Duplicate `id`s resolve to the **first registered** in the index, so keep `id`s unique within a view.

## Exclusive selection groups and selected state (active-group)

Buttons in the same `active-group` commit a radio selection on click: the others' `is_active` clears, the clicked one sets and marks dirty (`WidgetRegistry::apply_active_radio`). The mechanism serves both the persistent nav rail's current-page highlight and **content-page sub-tab bars** (doesn't have to be a rail).

```ui
HLayout {
    width: match_parent height: 32px
    Button { text: "Workload"  active: true active-group: "stattab" active-value: "workload" @click: "on_tab" }
    Button { text: "Critical"  active-group: "stattab" active-value: "critical" @click: "on_tab" }
    Button { text: "Revenue"   active-group: "stattab" active-value: "income"   @click: "on_tab" }
}
```

Behaviour and boundaries:

- **The selected state lives only in the widget instance**: `is_active` is `#[bind(skip)]`, not `{{}}` bound, so "write the current page into the model and bind" cannot sustain the highlight; `active: true` only seeds the first frame.
- **Survives full tree rebuilds**: resize / hot reload, and callbacks changing rebuild-path attributes after a selection (typically the `hidden:` used for content switching) all trigger `build_widgets_for_view_sync`. Before rebuild the restore list snapshots the current item by `(active-group, active-value)` and restores after (`get_all_active_selections` / `restore_active_selections`), same source as scroll offsets and Select selection state.
- **Restore carries a membership guard**: if hot reload changed `active-value` text and the new tree can't find the key, the whole group stays put with DSL initial values (a bare `set_active_by_key` would clear the whole group — worse than falling back).
- **Highlight priority**: rendering side **disabled > active > pressed > clicked > hover > normal**; active sits above hover, so hovering never un-highlights the current item.
- **Fallback without an `:active` block**: selected state takes theme `primary` background + `on-primary` text (background and text linked), with a build-time `warn!` recommending explicit declaration — see [Selected state (:active pseudo-class)](#selected-state-active-pseudo-class).
- Only `Button` consumes `:active {}` and group semantics; `List` / `Tree`'s "selected row" uses `:clicked`, not this mechanism.

## `transparent` background and incremental redraw

Incremental frames (only dirty widgets repainted, last-frame pixels reused) **don't clear backgrounds for widgets**. So a button that "writes no pixels onto its own rectangle this frame" leaves last frame's background in place — typical scene: in an `active-group` tab bar, clicking the second item can't erase the first item's **highlight background**, looking like both tabs selected (state correct, pixels stale).

A background resolving to "don't draw" has two origins, both handled:

```ui
HLayout {
    background-color: #ffffff height: 32px
    // Origin 1: normal state explicitly transparent, selected state has its own highlight → after deselect the highlight should vanish
    Button { text: "Workload" background-color: transparent :active { background-color: #e8f1ff } active-group: "stattab" active-value: "workload" }
    // Origin 2: pseudo-class block exists but no background → factory injects transparent by default (see "Custom colours")
    Button { text: "Critical" background-color: #409eff :active { color: #ffffff } active-group: "stattab" active-value: "critical" }
}
```

Now, whenever the frame's background resolves to "don't draw", rendering instead fills its own rectangle with the **inherited background computed along the parent chain at build time**, wiping last frame's residue (origin 1 wipes the old highlight, origin 2 wipes the old normal colour):

- Wipe colour = the nearest **opaque solid** ancestor (here `#ffffff`; transparent containers in between keep piercing upward); with no solid ancestor at all, the theme background is used. **Business code no longer needs to hand-write the normal background as the parent bar's colour**.
- In full frames (whole-screen repaint / first frame after `clear`) that rectangle is already the ancestor's background, so filling the same colour changes **nothing pixel-wise** — both render paths are now consistent.
- Two deliberately kept exceptions:
  - When the ancestor chain is interrupted by a **gradient or image**, no solid fill (better to keep old behaviour than carve a solid block out of an image/gradient);
  - **Semi-transparent** backgrounds (`0 < alpha < 255`) don't participate — they genuinely composite with layers below; a solid fill would turn glass into a slab.

The inherited background is injected by the factory at tree build (`inherited_bg` field, `#[bind(skip)]`, no DSL entry), sharing the same semantics as [Label text background](label.md) and [Checkbox erase](checkbox.md).

## Keyboard / accessibility / actions

- **Focus**: `Button` is in the focusable whitelist, reachable via `Tab`/`Shift-Tab`; it has no built-in focus style, so the registry draws the generic focus ring;
  when focused, `Enter` / `Space` synthesize a `@click` (keyboard activation). Per-widget `focusable: false` exits traversal; `tab-index` adjusts order.
- **Actions**: `action: "<id>"` references an `Action`; text defaults to `ActionDef.text` and `@click` uses its handler (menus/toolbars referencing the same id ⇒ same handler + same shortcut). See [Declarative actions](action.md).
- **Accessibility**: default `role=button`, `name` falls back to `text`; override with `accessible-name`/`accessible-role`, or exit the accessibility tree entirely with `accessible-hidden: true`. See [Accessibility](accessibility.md).

## See also

- [Switch](switch.md)
- [Checkbox](checkbox.md)
- [Dialog](dialog.md)
