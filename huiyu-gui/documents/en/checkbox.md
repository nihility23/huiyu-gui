# Checkbox

## Overview

CheckBox allows independent checking / unchecking among a group of multi-select widgets.

## Code examples

### Basic usage

`text` defines the label to the right of the box, `checked` sets the initial state and `@change`
listens for changes.

```qml
CheckBox { text: "CheckBox" width: 120px height: 36px checked: true @change: "on_checkbox_change" }
```

```rust
#[callback]
async fn on_checkbox_change(&mut self, event: &Event) {
    // event.value is the current checked state
    info!("[zoo] CheckBox changed");
}
```

### Disabled state

With `disabled: true` the checkbox is non-interactive and drawn grey.

```qml
CheckBox { text: "Disabled" disabled: true }
```

### Size and text style

`size` controls the box size. Text appearance is fully determined by `font-size` / `font-family` /
`font-weight` / `color` and is **independent of `checked`**: checking, unchecking and hovering only
change the box (fill, border, check mark) — never the text weight or colour.

```qml
CheckBox {
    text: "Large Checkbox"
    size: small                # small / medium / mini
    font-size: 16px
    font-weight: bold          # normal / medium / light / thin / bold
    color: #1f2329             # text colour; defaults to theme checkbox text colour
}
```

::: tip Text style is decoupled from checked state
For "more prominent text when selected", declare `font-weight` / `color` explicitly (they always
apply). Do not rely on the checked state changing text weight — the framework has no `:checked`
text style, avoiding text that flips between thin and bold.
:::

## CheckBox Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `text` | Checkbox label | string | — | — |
| `checked` | Whether checked | boolean | true / false | false |
| `disabled` | Whether disabled | boolean | true / false | false |
| `size` | Box size | string | small / medium / mini | medium |
| `font-size` | Text size | number (px) | — | 16 |
| `font-family` | Font family | string | — | theme font |
| `font-weight` | Text weight (independent of checked state) | string | normal / medium / light / thin / bold | normal |
| `color` | Text colour (independent of checked state) | string | colour value | theme checkbox text colour |
| `border-width` | Border width | number (px) | — | — |
| `border-color` | Border colour | string | colour value | — |
| `border-radius` | Corner radius | number (px) | — | 0 |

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

## CheckBox Events

| Event | When | Callback |
|-------|------|----------|
| `@change` | Click changes the checked state | `event.value.as_bool()` = new state; `event.widget_id` |

::: warning Notes
- `@change` fires only when `checked` actually changes; with `disabled: true` clicks do nothing.
- CheckBox has no `@click` / `@focus` / `@blur`; interaction is reported solely through the
  boolean `@change`.
:::

## Runtime methods (imperative)

| Method | Description |
|--------|-------------|
| `set_checked(bool)` | Set checked state at runtime |
| `toggle()` | Toggle (used internally by click handling; dispatches `@change`) |
| `checked` (field) | Read the current state directly |
| `set_widget_attr(id, "text", ..)` | Change text dynamically |
| `set_widget_attr(id, "font-weight", ..)` | Change weight dynamically (`color` / `font-size` / `font-family` likewise) |

## See also

- [Radio](radio.md)
- [Switch](switch.md)
- [Tree](tree.md) (nodes with `checkable`)
