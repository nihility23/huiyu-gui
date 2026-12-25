# Steps

## Overview

Steps shows progress through a multi-step flow as a horizontal row of nodes, each a numbered circle
with a label below. State is derived from the current step: **completed** (green), **current**
(blue), **upcoming** (grey), plus an explicitly **error** (red) state. Connector lines between
completed steps are green.

::: tip Usage
Steps supports both **DSL declaration** (`Steps` tag with `Step` children in `.ui`) and manual
construction via **Rust API**.
:::

### DSL declaration

```qml
Steps {
    width: 600px height: 80px
    current: 1                 # current step index (0-based)
    Step { label: "Fill in info" }
    Step { label: "Confirm order" }
    Step { label: "Pay" }
    Step { label: "Done" }
}
```

## Code examples

### Build a step bar

```rust
let mut steps = Steps::new(40.0, 30.0, 600.0, 90.0);
steps.add_step("Fill in info");
steps.add_step("Confirm order");
steps.add_step("Pay");
steps.add_step("Done");
```

### Icons and navigation

```rust
steps.add_step_with_icon("Upload", '📤');
steps.next_step();
steps.prev_step();
steps.go_to_step(2);
```

### Mark a step as errored

```rust
steps.set_step_error(1);
```

## Steps Attributes (DSL)

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `current` | Current step index (0-based) | number | 0 |
| `width` / `height` | Size | — | width ≥ 200 / height 80 |

### Step (child node)

| Attribute | Description | Type |
|-----------|-------------|------|
| `label` | Step label text | string |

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

## See also

- [Progress](progress.md)
- [Breadcrumb](breadcrumb.md)
