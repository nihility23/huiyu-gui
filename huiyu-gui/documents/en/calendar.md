# Calendar

## Overview

Calendar shows a month grid (6 rows × 7 columns), with interactions for switching months via the
header arrows, selecting a date by clicking, highlighting today and hover highlighting. It is a
visible widget implementing `Widget` and can be declared with the `Calendar` tag in `.ui`. With
`clearable: true` a `×` button appears on the right of the header to clear the selection.

## Code examples

### Basic usage

```qml
Calendar {
    width: 320px
    height: 300px
    year: 2026
    month: 9
    selected-day: 29
}
```

### Start on Monday

`first-day-of-week: 1` starts the week columns on Monday (default `0` = Sunday).

```qml
Calendar { width: 320px height: 300px first-day-of-week: 1 }
```

### Allow clearing the selection

With `clearable: true` (off by default), a `×` appears to the right of the header whenever a date
is selected. Clicking it clears the selection and dispatches an `@change` with an **empty `value`**;
with no selection the button is absent.

```qml
Calendar {
    width: 320px height: 300px
    year: 2026 month: 9 selected-day: 29
    clearable: true
    @change: "on_date_clear"
}
```

```rust
#[callback]
async fn on_date_clear(&mut self, ev: &Event) {
    // selected: Some("2026-9-29"); cleared: Some("")
    info!("[calendar] date: {:?}", ev.value());
}
```

## Calendar Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `year` | Displayed year | number | — | current year |
| `month` | Displayed month | number | 1 ~ 12 | current month |
| `selected-day` | Initially selected day | number | 1 ~ 31 | none |
| `first-day-of-week` | First day of week | number | 0 (Sun) / 1 (Mon) | 0 |
| `clearable` | Allow clearing (shows `×` in header) | boolean | true / false | false |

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

## Calendar API

Besides DSL attributes, the calendar can be manipulated at runtime:

| Method | Description | Returns |
|--------|-------------|---------|
| `prev_month()` / `next_month()` | Switch month (clears selection) | — |
| `select_day(day)` | Select a day in the current month (out of range ignored) | — |
| `clear()` | Clear selection (**does not** change month and does not emit `@change`) | — |
| `get_selected_date()` | Current selected date | `Option<(year, month, day)>` |
| `handle_click(mx, my)` | Handle click: arrows switch month, `×` clears (both return `None`); selecting a date returns it | `Option<(i32, u32, u32)>` |
| `handle_mouse_move(mx, my)` | Update hovered cell | — |
| `is_clear_button_clicked(mx, my)` | Whether the click hit `×` (only when `clearable` and a date is selected) | `bool` |

## Calendar Events

| Event | Description | Callback |
|-------|-------------|----------|
| `@change` | Fired when a date is selected (value `year-month-day`); also when `×` clears with `clearable`, value **empty string** | `&Event`, `value` is the date string or `""` |

> When inside a ScrollView / Tab page, events bubble to the host but are still dispatched with
> **the calendar's own widget id**, same as at top level.

::: warning Notes
- The grid is fixed at 42 cells (6×7); days outside the month are filled from adjacent months in
  grey and cannot be selected.
- The header has one click zone on each side for previous/next month; changing month resets the
  selection. This is **not** treated as user clearing and does not emit an empty `@change`.
- `×` sits permanently to the left of the "next month" arrow (no hover required): Calendar is
  already an expanded large panel with no widget-level hover, and requiring hover would leave
  touch users unable to click it.
- Cell height is computed as `(height - header 28 - weekday row 22) / 6`; height ≥ 240px and
  width ≥ 280px are recommended.
- Leap-year February has 29 days; day counts adapt to the month automatically.
:::

## See also

- [DatePicker](date_picker.md)
- [TimePicker](timer.md)
