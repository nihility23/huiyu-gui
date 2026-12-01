# Collapse

## Overview

Collapse organises parallel content by folding/unfolding panels to save space. It supports two
modes: `accordion` (only one panel open at a time) and `multiple` (several open at once).

## Code examples

### Accordion mode

```qml
Collapse {
    width: match_parent
    mode: accordion              # only one panel open at a time
    CollapseItem {
        title: "Panel 1 - Introduction"
        content: "This is the content of panel 1."
        expanded: true
    }
    CollapseItem { title: "Panel 2 - Features" content: "Features of panel 2." }
    CollapseItem { title: "Panel 3 - Disabled" content: "This panel cannot be toggled." disabled: true }
}
```

### Multiple mode

```qml
Collapse {
    width: match_parent
    mode: multiple               # several panels may be open (default)
    CollapseItem { title: "Panel 1" content: "First panel." expanded: true }
    CollapseItem { title: "Panel 2" content: "Second panel." expanded: true }
    CollapseItem { title: "Panel 3" content: "Third panel." }
}
```

### Switch mode at runtime

`mode` supports `{{}}` binding to a model field and takes effect immediately; switching to
accordion mode keeps only the first expanded panel.

```qml
Collapse {
    width: match_parent
    mode: {{collapse_mode}}      # model field: "accordion" / "multiple"
    CollapseItem { title: "Panel 1" content: "Content 1." }
    CollapseItem { title: "Panel 2" content: "Content 2." }
}
```

## Collapse Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `mode` | Expansion mode | string | accordion / multiple | multiple |
| `header-height` | Panel header height | number (px) | — | 40 |
| `content-line-height` | Expanded content line height | number (px) | — | 22 |
| `content-padding` | Vertical padding of expanded content | number (px) | — | 16 |
| `background-color` | Overall background (outside panels) | string | colour value | rgb(38,38,46) |
| `header-color` | Panel header background | string | colour value | rgb(55,55,65) |
| `header-text-color` | Panel header text colour | string | colour value | rgb(220,220,230) |
| `header-hover-color` | Panel header hover background | string | colour value | rgb(65,65,78) |
| `header-hover-text-color` | Panel header hover text colour | string | colour value | rgb(240,240,250) |
| `header-disabled-color` | Disabled header background | string | colour value | rgb(45,45,52) |
| `header-disabled-text-color` | Disabled header text (arrow uses it too) | string | colour value | rgb(100,100,110) |
| `content-color` | Expanded content background | string | colour value | rgb(42,42,50) |
| `text-color` | Expanded content text colour | string | colour value | rgb(180,180,195) |
| `border-color` | Separator and outer border colour | string | colour value | rgb(70,70,82) |
| `arrow-color` | Expansion arrow colour | string | colour value | theme text colour |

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

## CollapseItem Attributes (child node)

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `title` | Panel title | string | — | — |
| `content` | Panel content (text; falls back to `text`) | string | — | — |
| `expanded` | Initially expanded | boolean | true / false | false |
| `disabled` | Disabled (cannot expand/collapse) | boolean | true / false | false |

## Collapse Events

| Event | When | Callback |
|-------|------|----------|
| `@click` | Panel header clicked | `event.value.as_f64()` = clicked panel index; `event.widget_id` = widget id |
| `@change` | Panel expanded/collapsed by clicking its header | `event.value.as_f64()` = toggled panel index; `event.widget_id` = widget id |

::: warning Note
Both `@click` and `@change` fire on **every header click** (regardless of expand/collapse
direction); the callback identifies the panel by index. `@click` means "was clicked", `@change`
means "expansion state changed" — use either one.
:::

## See also

- [Tree](tree.md)
- [Dialog](dialog.md)
