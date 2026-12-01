# DatePicker

## Overview

DatePicker combines an input box and a popup calendar panel: clicking the input opens the panel,
where you can change month and pick a date; the input then shows `YYYY-MM-DD` and the panel closes.
With `range: true` it becomes a **start/end range picker**: two month calendars appear side by side
(like Element/Ant Design `daterange`). Pick the start on the left and the end on the right (crossing
months or either side is allowed); endpoints are highlighted in the primary colour and days in
between use a light band. After the end is chosen the panel closes and the input shows
`YYYY-MM-DD ~ YYYY-MM-DD`. It implements `Widget` and can be declared with the `DatePicker` tag.

## Code examples

### Basic usage

```qml
DatePicker { width: 180px height: 32px }
```

### Set an initial date

Giving `year`, `month` and `day` together makes the input show that date initially.

```qml
DatePicker { width: 180px height: 32px year: 2026 month: 9 day: 29 }
```

### Range selection (two calendars side by side)

`range: true` switches to range mode: two calendars open side by side (left = start month, right =
the next month), **each with its own month buttons**. The **first click** on either calendar sets
the start (panel stays open, the range previews on hover); the **second click** on a date not before
the start sets the end, closes the panel and dispatches `@change`. A second click earlier than the
start is treated as choosing a new start.

```qml
DatePicker {
    width: 260px height: 36px
    range: true
    @change: "on_date_range_change"
}
```

```rust
#[callback]
async fn on_date_range_change(&mut self, ev: &Event) {
    // ev.value() looks like "2026-09-01 ~ 2026-09-15"
    info!("[zoo] range: {:?}", ev.value());
}
```

### Clear the selected date

With `clearable: true` (off by default), **hovering the input** turns the 📅 icon into a `×`:
clicking it clears the value, restores the placeholder and dispatches an `@change` with an
**empty `value`**. No `×` appears while the panel is open or when there is no value.

In range mode one clear removes both endpoints; it also works when only the start was picked.

```qml
DatePicker { width: 180px height: 32px year: 2026 month: 9 day: 29 clearable: true @change: "on_date_change" }
```

```rust
#[callback]
async fn on_date_change(&mut self, ev: &Event) {
    // selected: Some("2026-09-29"); cleared: Some("")
    info!("[zoo] date: {:?}", ev.value());
}
```

## DatePicker Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `year` | Initial year (also decides the displayed month) | number | — | current year |
| `month` | Initial month | number | 1 ~ 12 | current month |
| `day` | Initially selected day; input shows `YYYY-MM-DD` (ignored in range mode) | number | 1 ~ 31 | none |
| `range` | Start/end range mode | boolean | true / false | false |
| `clearable` | Allow clearing (📅 becomes `×` on hover) | boolean | true / false | false |
| `placeholder` | Input placeholder text | string | — | "Select date" / "Select date range" |
| `icon` | Path to the right-side icon image; when set it replaces the built-in 📅; shares the slot with `×` (which wins) | string | — | none |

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

## DatePicker API

| Method | Description | Returns |
|--------|-------------|---------|
| `get_selected_date()` | Current date string (range: `start ~ end`) | `Option<String>` |
| `has_value()` | Whether there is a clearable value (range: either endpoint) | `bool` |
| `clear()` | Clear value and display text (**does not** change the browsed year/month, no `@change`) | — |
| `is_clear_button_clicked(mx, my)` | Whether the click hit `×` (**ignores hover**, for touch use) | `bool` |
| `handle_click(mx, my, source_id)` | Handle a click, returning the overlay action (`Open`/`Close`/`KeepExpanded`/`Clear`/`Ignored`) | `DatePickerClickAction` |
| `handle_mouse_move(mx, my)` | Update hover state of input / cell / month buttons | `(bool, bool)` |

## DatePicker Events

| Event | Description | Callback |
|-------|-------------|----------|
| `@change` | Fired when the panel closes after selecting a date or completing a range, or when `×` clears with `clearable` | `&Event`, `value` is a date string: `YYYY-MM-DD` (single), `YYYY-MM-DD ~ YYYY-MM-DD` (range), **empty string when cleared** |

> In range mode, choosing only the start (no end) does not dispatch `@change`; both clicks are
> required, then one dispatch.
>
> Inside a ScrollView content area, the closing `@change` and the empty value from `clearable`
> bubble with **the picker's own widget id**, same as at top level (clearing uses the separate
> `DatePickerClickAction::Clear` path, not Close's "only if has value" rule).

::: warning Notes
- With no date selected the input shows a `year/month` placeholder in placeholder colour with a 📅
  icon on the right; with `clearable` and a value, hovering replaces it with `×` (same slot, never
  both).
- Hit testing **ignores hover** (same as Input's `clearable`), otherwise touch devices (no
  `mouse_move`) could never clear.
- Clearing resets `selected_day` / range endpoints; it does not change the browsed month.
:::

## See also

- [Calendar](calendar.md)
- [Input](input.md)
