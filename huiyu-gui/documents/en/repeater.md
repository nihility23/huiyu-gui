# Repeater

## Overview

Repeater is a **non-visual container**: it binds a view `Vec` field, clones a "delegate template"
(its **direct children**) once per data item, bakes `{{field}}` / `{{index}}` into literals and
**injects them into the parent layout container's children**, so each expanded item becomes a real
member of the parent layout, participating natively in layout and event dispatch.

Unlike [List](list.md), which self-draws rows and manages inner children, Repeater truly expands each
item into **sibling nodes in the parent container** — expanded items are ordinary `Label` / `Button`
/ `VLayout`, using the framework's existing layout, hit testing and `@click` mechanisms with no
dedicated row protocol.

## Code examples

```qml
VLayout {                       # Repeater must be inside a layout container
    Label { text: "Total {{count}}" }
    Repeater {
        model: {{items}}        # or data: {{items}}; binds a view Vec field
        VLayout {               # direct child = delegate template, cloned per item
            height: 44px
            Label { text: {{name}} }
            Label { text: "Index {{index}}" }
            Button { text: "Select" @click: "on_pick" }
        }
    }
}
```

```rust
#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]
pub struct RowData { pub name: String }
// The view model holds: pub items: Vec<RowData>
```

## Delegate

All **direct children** of Repeater form the delegate template:

- A single child (e.g. the `VLayout` above) is cloned once per item.
- Multiple children are each cloned separately, injected in "item × template node" order.

Two placeholders are available inside the delegate:

| Placeholder | Meaning | Source |
|-------------|---------|--------|
| `{{field}}` | Current item's field value | `T` in `Vec<T>` (needs `#[derive(FieldAccessor)]`), same semantics as [List's `$field`](list.md) |
| `{{index}}` | Current item index (0-based) | Injected by the framework |

`{{field}}` supports three forms: whole-value binding `text: {{name}}`, backtick template
`` text: `Hi {{name}}` ``, and mixed string `text: "Index {{index}}"`. Each is baked per item.

::: tip Fallback to view binding
If the delegate uses `{{someField}}` but the current item **does not** have that field, Repeater
keeps it as a binding for the view-level `{{someField}}` resolver to handle.
:::

## Repeater Attributes

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `id` | Widget string id | string | — |
| `model` | Data collection, bound to a view `Vec<T>` field | `{{field}}` | — |
| `data` | Alias of `model`; either is recognised | `{{field}}` | — |

::: warning Repeater must live inside a layout container
Expanded items are injected as **siblings of the parent container**. Putting Repeater directly
inside a non-layout leaf leaves them nowhere to lay out (a warning is emitted). Place it in a
`VLayout` / `HLayout` / `Box` / `GridLayout` / `ScrollView`.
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

- [List](list.md)
- [Grid view](grid_view.md)
