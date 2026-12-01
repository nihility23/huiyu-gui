# TreeSelect

## Overview

TreeSelect is a **selector + tree** composite: it looks like an input with a placeholder; clicking
it opens a checkable tree panel below, where checked leaf nodes become the selected value (several
joined by `,` and shown in the input). Its data structure is identical to [Tree](tree.md) and
[Cascader](cascader.md), so one model field can be reused across all three.

## Code examples

```qml
Form {
    TreeSelect {
        width: 300px height: 36px
        placeholder: "Select department"
        data: {{dept_tree}}
        @change: "on_tree_select_change"
    }
}
```

```rust
// Tree node model: same shape as Tree / Cascader (#[key] id + name + children)
#[derive(SerializationField, Debug, Clone)]
pub struct AcTreeData {
    #[key]
    pub id: u64,
    pub name: String,
    pub children: Vec<AcTreeData>,
}

// @change callback: event.value = checked leaf values joined by ","
#[callback]
async fn on_tree_select_change(&mut self, event: &Event) {
    self.selected = event.value.clone().unwrap_or_default();
}
```

## TreeSelect Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `placeholder` | Placeholder when nothing selected | string | — | "Select" |
| `value` | Initial selection: leaf values joined by `,`; deferred until data arrives | string | — | empty |
| `data` | Tree data binding (`{{field}}` two-way) with nodes `#[key] id + name + children` | binding | — | — |
| `border-radius` | Input corner radius | number (px) | — | 4 |
| `width` / `height` | Selector size | number (px) | — | — |

A node's `value` is its model `id` field (the `#[key]`-marked field), used both for display and
`@change`.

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

## TreeSelect Events

| Event | When | Value |
|-------|------|-------|
| `@change` | Leaf selection changes | Checked leaf values joined by `,` |

## See also

- [Tree](tree.md)
- [Cascader](cascader.md)
- [Select](select.md)
