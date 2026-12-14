# Dialog

## Overview

A Dialog opens a modal window while keeping the current view, commonly used for confirmations, alerts, or form entry. Dialog is an Overlay-type floating layer, placed under `Window` (not inside a ScrollView), and does not shift with scrolling.

## Code Demo

### Basic Usage

Hidden by default at declaration (`visible: false`); a button callback triggers display.

```qml
Window {
    # ... page content
    Dialog {
        x: 300
        y: 200
        width: 360
        height: 240
        title: "Dialog Title"
        content: "This is a modal dialog with all components demo."
        modal: true
        visible: false
    }
}
```

```rust
#[callback]
async fn show_dialog(&mut self) {
    huiyu_gui_core::common::global_api::show_dialog_by_ui_name(&self.ui_name);
}
```

::: tip Note
`show_dialog_by_ui_name` locates a Dialog declared in the current view's `.ui` file. If the view declares multiple Dialogs, control which one pops up via runtime updates of the `visible` attribute (`set_widget_attr(widget_id, "visible", "true")`).
:::

## Open / Close by Name

After writing `name:` on a `Dialog`, the **by-name** toggle APIs precisely control a specific dialog (unlike `*_by_ui_name`, which ignores names and hits only the first Dialog). This matches the by-name contract of `Popup` / `FloatLayout` / `SpeedDial`:

```qml
Dialog {
    name: "user_editor"
    title: "新增用户"
    # ...
}
```

```rust
// Open: register the Overlay and show the matching Dialog
huiyu_gui_core::common::global_api::show_dialog_by_name("user_editor");
// Close: unregister the Overlay and hide
huiyu_gui_core::common::global_api::hide_dialog_by_name("user_editor");
// Toggle: hide if currently visible, otherwise show
huiyu_gui_core::common::global_api::toggle_dialog_by_name("user_editor");
```

| Global API | Effect |
|----------|------|
| `show_dialog_by_name(name)` | Opens the Dialog matching `name` |
| `hide_dialog_by_name(name)` | Closes the Dialog matching `name` |
| `toggle_dialog_by_name(name)` | Toggles the visibility of the Dialog matching `name` |

Underlying chain: `WidgetRegistry::find_dialog_id_by_name(name)` compares `Dialog.name` one by one to find the widget id, then delegates to `show_dialog` / `hide_dialog` / `toggle_dialog` (the last reads `is_visible` to decide direction). Gate tests: `create_widget_reads_dialog_name`, `find_dialog_by_name_show_hide_toggle` (widget_trait.rs).

## Pop Position (position / offset-x / offset-y)

Overlay placement is computed by the **layout engine's single authority**, the overlay branch of `huiyu-gui-ui/src/tree/locate.rs` (`compute_floating_pos`);
`Dialog` / `Popup` / `SpeedDial` / `ContextMenu` / `FloatLayout` etc. share one vocabulary and one formula; components no longer keep their own copies.

### Defaults: No x/y Means Centered (Drawer Excepted)

Independent dialogs / popups other than `Drawer` (`Dialog`, `Popup`, `FileDialog`, `MessageBox`,
`ProgressDialog`, `AnimalDialog`, `FloatLayout`) with **neither `position` nor `x`/`y` declared** default to popping up centered at `center` within **this view's content area**. Business code no longer hand-computes `x: (window width - popup width) / 2`:

```qml
Dialog {
    width: 40%
    height: 46%
    title: "新增用户"
    # no x/y, no position ⇒ auto-centered
}
```

`SpeedDial`'s default tier is `bottom-right` (a typical FAB anchor); `ContextMenu` hugs the cursor,
and dropdowns / pickers / `Tooltip` hug their trigger controls, each using its own anchor coordinates. `Drawer` is the sole centering exception:
it docks by `placement` (left / right / top / bottom, default right) and fills that axis,
**not reading** `position` / `x` / `y`.

The four dedicated dialogs (`FileDialog` / `MessageBox` / `ProgressDialog` / `AnimalDialog`) and
`FloatLayout`'s Overlay drawing uniformly read coordinates computed by the layout layer, so explicit `x`/`y`, `position`,
and `offset-x`/`offset-y` all work for them too; without coordinates, the layout layer centers them.

### Space Yielded by the Persistent Nav Rail Is Handled by the Framework

When the view carries a persistent layer (`layer-dock` / `layer-strip`, e.g. a 50px top nav bar), the content area is already inset:
`WidgetFactory::build_view_content_with_persistent_inset` first runs layout over the inset available area `(aw, ah)`,
then applies a pure translation `(dx, dy)` to the whole layout tree. Therefore:

- **The centering base is the inset content area**; dialogs naturally avoid the nav bar, and compensation like `+50` **need not be hand-written**;
- Conversely, explicit `x`/`y` in the DSL are **pre-inset** coordinates, and the framework still adds `(dx, dy)` on top.
  A hand-written "center against the whole window" like `y: 423.5 - height / 2` will sit 50px too low in views with a persistent layer —
  which is exactly why you should use `position: center` (or omit coordinates entirely).

### position Vocabulary

Case and underscore insensitive (`BOTTOM_RIGHT`, `center_left` both fine); bare identifiers and quoted forms are equivalent.

| Value | Meaning | Formula (pw/ph = content area size, w/h = overlay size) |
|------|------|------|
| `center` | Centered on both axes (default for all independent overlays except Drawer) | x = 0.5·(pw−w), y = 0.5·(ph−h) |
| `top` / `top-center` | Flush top + horizontal center | x = 0.5·(pw−w), y = 0 |
| `bottom` / `bottom-center` | Flush bottom + horizontal center | x = 0.5·(pw−w), y = ph−h |
| `left` / `center-left` | Flush left + vertical center | x = 0, y = 0.5·(ph−h) |
| `right` / `center-right` | Flush right + vertical center | x = pw−w, y = 0.5·(ph−h) |
| `top-left` / `top-right` | Flush top + left / right | Fractions 0 / 1 respectively |
| `bottom-left` / `bottom-right` | Flush bottom + left / right (SpeedDial default) | Fractions 0 / 1 respectively |
| `custom` (alias `manual`) | **I place it myself**: skips the nine-grid entirely, reads `x`/`y` (0 if unset) | x = DSL x, y = DSL y |

Results are uniformly clamped non-negative with `.max(0.0)` (an overlay larger than the content area hugs the top-left; no negative coordinates).

::: warning Priority
**A declared `position` (non-custom) overrides explicit `x`/`y`**. For precise placement use `position: custom` + `x`/`y`,
or simply omit `position` and write only `x`/`y` (implicit custom; the two are equivalent).
Older versions treated `custom` as unrecognized, causing "coordinates written but centered anyway"; now fixed.
:::

Illegal values (e.g. misspelled `cenetr`) **warn once** and fall back to `center` — the fallback behavior matches old versions verbatim, plus one diagnostic; the log directly shows the legal vocabulary. **The dedup key is the DSL literal of `position`** (excluding component id / view name):
the same illegal word reports **once per process**, across views, whole-tree rebuilds, and window resizes;
a different illegal word reports again. (Note: the window-level modal's "cannot open window" warning uses a different table, deduplicated by `ui_name`, see [Application §3.1](application.md).)

### offset-x / offset-y: Fine-Tuning After Placement

Both offsets are added uniformly **after** any placement path (nine-grid / default centering / custom) computes coordinates,
translating only the origin without changing size; undeclared ⇒ 0 ⇒ pixel-identical to omitted. Same contract as [Badge](badge.md)'s same-named attributes.

```qml
Dialog {
    width: 420
    height: 300
    position: center
    offset-y: -20      # raise 20px above centering (visual center of gravity sits higher)
}

Dialog {
    position: top
    offset-y: 8        # keep 8px of breathing room below the top edge
}

Dialog {
    position: custom
    x: 100
    y: 200
    offset-x: 5        # ⇒ actually (105, 200)
}
```

### Size and Percentages

`width` / `height` support percentages (`width: 40%` resolved against the content area width) and px/dp/pt;
**the default when undeclared is 200×150**, so a dialog with "position but no size" is a small box — declare sizes too.

Gate tests (`huiyu-gui-ui` · `tree::locate`): `floating_percent_size_and_center_position`,
`floating_position_vocabulary_single_axis_and_custom`, `floating_offset_shifts_origin_only`.

> On-device walkthrough (Windows desktop · 200% DPI): `scripts/verify_floating_position.ps1` (historical script, not present in the repo) + demo page `ac/floating_position`,
> **28/28 green**: eight overlays (single-axis words / custom / offset / illegal word / SpeedDial default) match the formulas above pixel-by-pixel at both
> 1080×720 and 967×604 content areas (position tolerance 1.5px / size 0.5px); custom keeps coordinates fixed at both tiers, offset moves only the origin,
> the illegal word warns exactly once throughout, and placement holds after `hide()`. **Not yet measured**: the visual stacking of the persistent nav layer's +50 inset with DSL explicit coordinates
> (the demo page has no rail). Readings see [RoadmapFinished: On-Device E2E Walkthrough Readings](../../roadmap/RoadmapFinished.md).

## Two Levels of Modality: In-Page Dialog vs Top-Level Window

`Dialog { modal: true }` blocks interaction **within this view** (mask + hit interception); since the referenced change there is another level:
**window-level modality**, which opens a `Window`-root view and blocks the **originating window**'s input. Neither replaces the other; choose by "should the box be an independent window":

| Dimension | In-page `Dialog { modal: true }` | Top-level `Window { modal: true }` / `open_modal_view` |
|------|------|------|
| Carrier | Current view's Overlay overlay, no new window | Independent top-level window (real window on desktop/iOS, new browser tab on Web) |
| Interception scope | Underlying components of this view (mask area) | Mouse/keyboard/wheel/IME of the **entire parent window**; other independent windows unaffected |
| Platform availability | Consistent on all four platforms (holds on Android / Web too) | Multi-window platforms only; Android single window / Web new tab / in-place navigation ⇒ warns once and ignores |
| Size and coordinates | Declare your own `width`/`height`/`position`, affected by the content area and persistent-layer inset | It is a window; size set by `Window`'s `width`/`height`, **no hand-computed centering** |
| Result delivery | `@confirm` / `@cancel` / `@close` + `@click` (`event.value` = action name) | Parent view's `on_modal_result`: `event.text()` = result string, `event.item_data` = child view `ui_name` |
| Multi-page reuse | Each host page must inline one (or an `Include` fragment + shared callbacks) | One `.ui` reused globally; whichever page initiates gets blocked |

Selection guidance: **confirmations/alerts/short forms use the in-page `Dialog`** (consistent across platforms, no platform degradation);
**complex editors shared across pages, or boxes needing independent window size/taskbar icons, use window-level modality**.
For the full window-level modal contract (`owner` naming the parent view, `open_modal_view_from`, `close_modal_view_with_result`,
interception boundaries and warnings) see [Application §3.1 Window-Level Modal](application.md).

## Dialog Attributes

| Attribute | Description | Type | Options | Default |
|------|------|------|--------|--------|
| x / y | Dialog absolute coordinates (**pre-inset** coordinates, see "Pop Position"); writing them implies custom, unless a non-custom `position` is also written | number (px) | — | If unset, placement follows `position` |
| width / height | Dialog size, percentages supported | number (px / %) | — | 200 / 150 |
| position | Placement tier (see the "Pop Position" vocabulary) | string | center / top / bottom / left / right / custom / nine-grid combinations | Dialog default center (when x/y unset) |
| offset-x / offset-y | Origin fine-tuning after placement; translates only, does not resize | number (px) | — | 0 |
| name | Component name identifier (for by-name show/hide, see "Open / Close by Name") | string | — | "" |
| title | Title bar text | string | — | — |
| content | Content text | string | — | — |
| modal | Whether modal (blocks interaction **within this view**; to block the whole parent window use window-level modality, above) | boolean | true / false | true |
| visible | Whether visible | boolean | true / false | false |
| show-buttons | Whether to show built-in OK/Cancel buttons; with `false` the content area fills the panel (fully custom) | boolean | true / false | true |
| closable | Whether to show and enable the top-right × close button; `false` hides it (mask / built-in button closing unaffected) | boolean | true / false | true |
| mask-closable | Whether clicking the mask (outside the dialog) closes it; with `false` only × / built-in buttons can close. The close check is same-source with the picture: a click landing **inside the drawn** panel never counts as a mask click (see "Close Path Locking" below) | boolean | true / false | true |
| confirm-text | Built-in "OK" button text (see "Built-in Buttons" below) | string | — | 确定 |
| cancel-text | Built-in "Cancel" button text | string | — | 取消 |
| button-width | Built-in button width, both buttons equal; auto-shrinks when the panel is too narrow | number (px) | ≥ 40 | 70 |
| button-font-size | Built-in button font size (text centering within the slot uses this) | number (px) | ≥ 6 | 14 |
| confirm-color | "OK" background, solid or `linear-gradient(...)` | color | — | theme `primary_color` |
| cancel-color | "Cancel" background, solid or `linear-gradient(...)` | color | — | theme `button_bg_normal` |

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

## Dialog Events

On close, `Dialog` **simultaneously** dispatches a generic `@click` (carrying the result string) and a semantic event `@confirm` / `@cancel` / `@close` (see `WidgetRegistry` in source):

| Event | Trigger | Callback args |
|--------|----------|----------|
| @confirm | Closed via the **OK** button | no value |
| @cancel | Closed via the **Cancel** button | no value |
| @close | Closed via the **close (×) button** or by clicking the modal mask | no value |
| @click | **Additionally** dispatched by any close action above | `event.value` = `"confirm"` / `"cancel"` / `"close"` |

```qml
Dialog {
    title: "提示"
    content: "确认删除？"
    visible: {{show}}
    @confirm: "on_dialog_confirm"
    @cancel:  "on_dialog_cancel"
    @close:   "on_dialog_close"
}
```

```rust
// Semantic events: fire on confirm / cancel / close respectively, no value inspection needed
#[callback]
async fn on_dialog_confirm(&mut self) {
    info!("用户点击确认");
    // ... run confirm logic and close the dialog
}

#[callback]
async fn on_dialog_cancel(&mut self) {
    info!("用户点击取消");
}

#[callback]
async fn on_dialog_close(&mut self) {
    info!("用户关闭弹窗");
}
```

::: tip
- The three `@confirm` / `@cancel` / `@close` are mutually exclusive; one close fires exactly one of them. They dispatch **simultaneously** with `@click`; choose as needed (one callback via `@click` + `value`, or three semantic callbacks). `@close`'s `value` is the close source (`"x"` / `"mask"` / `"escape"` / `"program"`, see "Close Path Locking" above).
- When using two-way binding on `visible`, set the bound `show` field to `false` in the callback to sync the model.
- The `visible: {{…}}` binding is the **real contract**: when true, the framework auto-registers the Overlay; when false, it unregisters (since 2026-11-24, `set_widget_attr`'s visible interception arm generalizes to all overlay hosts — Dialog/Drawer/FloatLayout/SpeedDial/Popup/Dropdown/ContextMenu share the behavior). Whole-tree rebuilds (resize/maximize/hot reload) do not lose an open dialog: the framework snapshots each overlay host's runtime visibility and coordinates before rebuilding and re-registers them uniformly afterwards.
:::

## Close Path Locking (closable / mask-closable)

Dialog has three user close paths: the top-right ×, the built-in OK/Cancel buttons, and clicking the mask (outside; both modal and non-modal close on outside click). Two switches lock "×" and "mask click" respectively, enabling force-confirm dialogs:

```qml
Dialog {
    title: "操作确认"
    closable: false       # hide and disable the top-right × (when disabled, the × area yields to title-bar dragging)
    mask-closable: false  # mask clicks no longer close (the click is swallowed, dialog stays open)
    show-buttons: true    # the only remaining close path is OK/Cancel
    @confirm: "on_force_confirm"
}
```

- `closable: false` only hides ×: built-in buttons and mask clicks can still close; combined with `show-buttons: false` + `mask-closable: false` you get a dialog **closable only by the program** (visibility via the `visible` binding / `set_widget_attr`).
- `mask-closable: false` does not affect × or built-in buttons: outside-click closing for both modal and non-modal is governed solely by it (the name aligns with Drawer's `close-on-click-modal`; `modal` itself is a rendering semantic and is not a close switch).
- **The close check is same-source with the picture**: the mask criterion triggers only when the click lands outside **both** the drawn-side panel rect (the Overlay frame snapshot) **and** the live geometry — when panel geometry forks from the picture due to `set_position`/`set_size`, "clicked inside the drawn panel" is no longer misjudged as a mask click that vanishes the whole dialog (better not to close than to wrongly close; a wrong close loses half a form). When a genuine mask close happens, the framework logs a `warn!` (with the click coordinates and both panel rects), so "the dialog disappeared by itself" reports can be reconciled directly.
- **The close source is diagnosable**: `@close`'s `value` is the close source — `"x"` (top-right ×) / `"mask"` (mask click) / `"escape"` (Esc key) / `"program"` (program-side `hide()` or the `visible` binding set false). Business code can branch by source in `@close`, e.g. a mask close first pops "unsaved changes" instead of silently discarding input. `@click`'s value remains the result string (`"confirm"` / `"cancel"` / `"close"`), unaffected.
- Gate tests: `default_close_paths_work`, `closable_false_blocks_close_button_click`, `mask_closable_false_blocks_outside_click_but_x_still_closes`, `mask_click_inside_drawn_panel_never_closes_after_geometry_fork`, `close_reason_reflects_the_actual_close_path`, `mask_outside_still_closes_without_a_registered_overlay_frame`, `set_position_repositions_content_children` (dialog.rs).

## Placement and Overrides of the Built-in OK / Cancel Buttons

With `show-buttons: true`, those two buttons are **frame-drawn window decorations**, not `Button` children: they are painted inside
the Overlay draw closure of `create_overlay_entry`, so they occupy no DSL child slot and cannot carry `@click`
(clicks are translated by Dialog's hit testing into `confirm` / `cancel` actions, see "Dialog Events" above).

### Placement: slot geometry + measure-and-center

Both buttons share the same width and height, laid horizontally from the panel's right edge leftward (`right margin 10 / button gap 10 / bottom margin 15`),
vertically inside the panel's bottom button strip; when the panel is too narrow the buttons **auto-shrink** instead of spilling off the left edge:

```
fit width   = (panel width − 10 − 10) / 2
actual bw   = clamp(button-width, 40, fit)      # default 70
cancel left = x + panel width − bw − 10
confirm left = cancel left − bw − 10
button top by = y + panel height − 30 − 15
```

Text origin used to be the literal `box_x + 10` (both "确定" buttons leaned left). Now it is **centered by measured width**:

```
text_x = box_x + (bw − render.get_text_width(text, font size)) / 2
```

At the defaults (`bw = 70`, font size 14), "确定" is about 28px wide ⇒ origin `+21`, 11px right of the old value,
so it truly sits in the button's middle. Vertical centering analogously takes `box_y + (30 − font size) / 2` (default ⇒ `+8`,
1px below the old literal `+7`; that 1px is this batch's only visible change).

**Measurement failure falls back to the old formula** (`box_x + 10`): non-finite measurements, `≤ 0` (headless / stub renderer,
font backend not ready), or **exceeding the button width** (long text does not fit) all take the fallback — better the old look
than text pressed past the right edge. `button-font-size` / `button-width` both participate in centering; changing the font size never breaks centering.

### Declarative Overrides

```qml
Dialog {
    title: "删除确认"
    width: 420
    height: 260
    show-buttons: true
    confirm-text: "删除"        # default "确定"
    cancel-text: "关闭"         # default "取消"
    button-width: 96px          # both equal, default 70
    button-font-size: 15px      # default 14
    confirm-color: #f56c6c      # default theme primary_color
    cancel-color: "linear-gradient(180deg, #fafafa 0%, #ebeef5 100%)"
    @confirm: "on_delete"
}
```

Colors go through [Button](button.md)'s same `linear-gradient(...)` resolution (`gradient_util::resolve_paint`);
illegal strings fall back to theme colors; the undeclared button still takes the theme (`confirm` → `primary_color`, `cancel` → `button_bg_normal`),
never skewed by the other button's custom value.

> **Height and gaps have no knobs**: button height 30 and the bottom margin 15 are both anchored to Dialog's fixed 50px button strip;
> opening a standalone `button-height` would fight that strip (either pressing into the content area or floating). If you need that,
> turn off the built-in buttons per the existing contract and draw your own bottom bar: `show-buttons: false` + your own `Button` in the content children.

::: warning When Values Take Effect (Overlay frames are build-time snapshots)
- These six values are **captured by value** into the Overlay draw closure in `create_overlay_entry`; re-capture happens only at
  ① `show_dialog` / `show_dialog_by_name` (each show) ② whole-tree rebuild while the Dialog was visible
  (resize, `update_region`, `navigate_to_view`).
- So a **runtime** `set_widget_attr(id, "confirm-text", …)` on these fields shows pixels only at the **next show**;
  to change the look immediately, run one re-capture via `hide_dialog_by_name` + `show_dialog_by_name`.
- Hit areas are unaffected: `handle_mouse_click` reads component fields live each time, so there is no "invisible but clickable",
  nor "new hot area with old pixels". This is noted in code comments to prevent later maintainers from treating them as live attributes.
:::

Gate tests: dialog.rs's `default_button_slots_match_the_legacy_literals_bitwise` (default slots bit-equal to the pre-change literals), `hit_area_follows_the_declared_button_width`, `text_start_is_centered_by_measurement`,
`text_falls_back_to_legacy_pad_when_measurement_is_unusable`, `text_is_vertically_centered_in_the_slot`,
`narrow_panel_shrinks_the_buttons_instead_of_spilling_left`, `set_attr_routes_the_button_channel_without_shadowing_geometry`;
widget_trait.rs's `factory_leg_reads_the_dialog_button_channel` (factory arm),
`example_dialog_page_configures_builtin_buttons_through_the_factory` (the demo page's fifth sync point).

## Custom Content (Forms Inside a Dialog)

Beyond plain-text `content`, `Dialog` supports declaring **child components** in the DSL as an interactive content area (e.g. an embedded form). Children are laid out and held by the Dialog internally, rendered within the Overlay layer on the panel.

Event dispatch no longer uses the old "downcast-by-type forwarding" whitelist: during one dispatch, Dialog's content children are **temporarily promoted into the main table**
(the overlay host's content-children scope, called **HostScope** in code), and then run the **exact same** dispatch chain as top-level components —
click / release / drag / move / wheel / key / char / IME / clipboard paste all covered, so **all built-in components** can genuinely light up inside a dialog
(including those that pop their own overlay panels, like `Select` / `DatePicker`, see below). After dispatch, the main table is restored verbatim,
and the children's dirty state converts to a panel Overlay redraw.

### Usage

Declare one container inside `Dialog { }` (a single child container is used directly; multiple children stack implicitly vertically), and put interactive children inside:

```qml
Dialog {
    title: "新增用户"
    width: 40%
    height: 46%
    modal: true
    visible: {{dlg_visible}}
    show-buttons: true
    @confirm: "on_dialog_confirm"
    @cancel:  "on_dialog_cancel"
    VLayout {
        width: match_parent
        height: match_parent
        space: 10px
        padding: 4px
        Label    { text: "姓名：" }
        Input    { placeholder: "请输入姓名" text: {{dlg_name}} }
        Select   { placeholder: "角色" data: {{role_options}} value: {{dlg_role}} }
        DatePicker { value: {{dlg_date}} }
        CheckBox { text: "启用" checked: {{dlg_enabled}} }
        Button   { text: "内部提交" @click: "on_dlg_inner_submit" }
    }
}
```

```rust
// Content children's {{}} two-way bindings write back to the model; the inner Button's @click reaches this callback via event-value bubbling
#[callback]
async fn on_dlg_inner_submit(&mut self) {
    info!("提交 name={:?} enabled={}", self.dlg_name, self.dlg_enabled);
}
```

### Supported Content Children

**All components** — the old whitelist (only `Input`/`TextArea`/`Button`/`CheckBox`/`Switch`/`Radio`/`Slider`) is retired:

- Form-type: `Input`, `TextArea`, `Button`, `CheckBox`, `Switch`, `Radio`, `Slider`, `Select`, `DatePicker`, `ColorPicker`, `Cascader`, `TreeSelect`, `Upload`, `Link`, `FormItem`
- Data / navigation-type: `List`, `Table`, `Tree`, `Tab`, `Repeater`, `Pagination`, `Steps`, `Breadcrumb`, `MenuBar`, `ToolBar`, `Carousel`, `Collapse`, `Calendar`
- Display-type: `Label`, `Image`, `Divider`, `Badge`, `QrCode`, `Barcode`, `Progress`, `Code`, `RichEditor`, `Canvas`, `Surface`, `Html`, `Video`, `Audio`
- Container-type: `VLayout`, `HLayout`, `Box` (reusing vertical/horizontal stacking); containers that hold their own content — `ScrollView`, `Splitter`, `Mask`, `MouseArea` — are created whole as **leaf items**, with their inner children following the container's own existing chain (two layers of capability stack without interference)

### Events and Data Binding

| Content child | Event | Dispatch method |
|----------|------|----------|
| Button | `@click` | Same semantics as top-level buttons: dispatched **with the child's `component.id`** on press |
| CheckBox / Switch / Radio / Slider / Select / DatePicker / … | `@change` | Callback registered by the child's `component.id` (via the generic chain, no longer host bubbling) |
| Input / TextArea | `@input` | Callback registered by the child's `component.id` |
| `{{}}` bindings | text / checked etc. | Same as components in the main registry: model→view writes down via `set_widget_attr`; view→model writes back via input bindings |

Components whose children pop their own overlay panels (`Select` dropdown, `DatePicker` calendar, `ColorPicker` palette, `Cascader` cascade,
`TreeSelect` tree picker, `Pagination` page-size menu…) **pop up and collapse normally** inside the panel: when expanded, that panel is itself an Overlay
stacked above the dialog; the next click landing on the panel does **not** enter the scope (the panel rect lies outside the child rect) and is handled by the existing
"Overlay hit → source component" chain — fully isomorphic to items inside a `ScrollView`. Closing the dialog (`hide_dialog`,
✕, mask, `Esc`) or setting `visible: {{field}}` binding to false directly also reclaims any overlay left by its children — no orphans.

::: warning Known Limitations
- Content children's `draggable` / `drop-target` do not work: those two sets are registered **at tree build time** against the main registry (`set_draggable`);
  children do not enter the main table ⇒ the drag bus cannot see them. The limitation only shows as "cannot drag-select / cannot drag in or out"; other interactions are unaffected.
- When focus is not on a dialog child, `@keydown` / `@keyup` still belong to the top-level item (scope resolves the host via the focus pointer).
- Content children do not enter the main `WidgetRegistry` (the temporary table swap survives only within a single dispatch), so orchestrations that rely on global traversal
  (like form validation `register_form_item`) silently do not apply to them; address them via `id:` as in the next section.
- After a window resize triggers a whole-tree rebuild, content children's runtime interaction state (focus, transient input, etc.) resets.
:::

Gate tests (`widget_trait::host_scope_content_tests`): `dialog_child_button_click_goes_through_generic_chain`,
`drawer_child_select_opens_panel_commits_and_releases`, `wheel_inside_drawer_scrolls_only_child_list`,
`typing_goes_into_drawer_child_input`, `hide_drawer_purges_child_dropdown`, `binding_style_close_is_self_healed_on_next_press`.

## Addressing Content Children by id

Dialog content children do not enter the main registry, but **as long as they declare `id:`, they are reachable by `global_api::with_widget_by_id`** —
at build time, content children record the template's `id:` into `Widget::inner_dsl_entries` details (children need not override `Widget::dsl_id`), with nested containers covered recursively layer by layer. Content is not in the dirty-rect system; a hit triggers a full-frame redraw; after `build_content_children` rebuilds, old `id`s become invalid immediately.

## Modal Focus Scope

When a Dialog opens, keyboard focus is **confined** within its scope: `Tab`/`Shift-Tab` cycles only among focusable items inside the dialog and cannot escape;
on close (including `Esc`) focus is **returned** to the item focused before opening. Nested dialogs push/pop per layer via the modal stack. Content children (outside the main registry) contribute focusable ids via the `Widget::focusable_inner_ids` hook. See [Keyboard Focus Navigation focus_navigation](focus_navigation.md).

## Related Components

- [Unified layout contract: padding-* / space / hidden / weight](container.md#unified-layout-contract-of-self-drawn-containers)
- [Popup](popup.md)
- [Notification](notification.md)
- [Button](button.md)
- [List — List / GridView release-commit in overlays, see the same-named section in list.md](list.md)
