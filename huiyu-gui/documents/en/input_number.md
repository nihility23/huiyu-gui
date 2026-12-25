# InputNumber

## Overview

InputNumber enters integers or floats within `[min, max]`. It builds on `Input` with numeric
constraints: only valid numeric characters are accepted, stepper buttons can increase/decrease the
value, and on blur the input is normalised (clamped to range, formatted by precision; invalid input
cleared).

Two button styles are built in:

- **Both sides (default)**: `[−] [ value ] [+]`, decrease on the left, increase on the right.
- **Stacked on the right**: `[ value ][▲/▼]`, increase on top, decrease below, enabled with
  `controls-position: "right"`.

## Code examples

### Basic usage (buttons on both sides)

```qml
InputNumber {
    width: 180px height: 40px
    value: 1 min: 0 max: 10 step: 1
    @change: "on_number_change"
}
```

```rust
#[callback]
async fn on_number_change(&mut self, event: &Event) {
    let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] InputNumber value = {}", text);
}
```

### Stacked buttons on the right

`controls-position: "right"` stacks the two buttons on the right; a fractional `step` is formatted
automatically (or set `precision` explicitly).

```qml
InputNumber {
    width: 180px height: 40px
    value: 1 min: 0 max: 10
    step: 0.5 precision: 1
    controls-position: "right"
}
```

### Hide steppers (keyboard input only)

```qml
InputNumber { value: 5 min: 0 max: 100 controls: false }
```

## InputNumber Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `value` | Initial value | number | — | — |
| `min` | Minimum allowed | number | — | unbounded |
| `max` | Maximum allowed | number | — | unbounded |
| `step` | Step increment | number | > 0 | 1 |
| `precision` | Decimal places; derived from `step` when unset | number | — | automatic |
| `controls` | Show stepper buttons | boolean | true / false | true |
| `controls-position` | Button layout; `"right"` stacks them on the right, other values place them on both sides | string | — / `"right"` | — |
| `disabled` | Whether disabled | boolean | true / false | false |
| `placeholder` | Placeholder text | string | — | — |
| `width` / `height` | Widget size | number (px) | — | — |
| `font-size` | Text size | number (px) | — | 14 |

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

## InputNumber Events

| Event | When | Value |
|-------|------|-------|
| `@change` | Value changes | New numeric value |

## See also

- [Input](input.md)
- [Slider](slider.md)
