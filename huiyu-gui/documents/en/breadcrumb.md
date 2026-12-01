# Breadcrumb

## Overview

Breadcrumb shows the current page's position in a hierarchy and provides quick navigation back up.
It consists of a series of navigation items (`BreadcrumbItem`) and separators between them; the
last item uses plain text colour (current position), the rest use link colour (blue).

::: tip Usage
Breadcrumb supports both **DSL declaration** (`.ui` with `Breadcrumb` tag and `BreadcrumbItem`
children) and **manual creation via Rust API**.
:::

### DSL declaration (.ui)

```qml
Breadcrumb {
    width: 400px
    separator: "/"
    BreadcrumbItem { label: "Home" href: "/" }
    BreadcrumbItem { label: "Users" href: "/user" }
    BreadcrumbItem { label: "Detail" }    # last item has no href (current position)
}
```

## Code examples

### Construct and add items

```rust
let mut bc = Breadcrumb::new(20.0, 40.0);
bc.add_item("Home", Some("/"));
bc.add_item("Users", Some("/user"));
bc.add_item("Detail", None);          // last item usually has no link
```

### Add several items at once (no links)

```rust
let mut bc = Breadcrumb::new(20.0, 40.0);
bc.add_items(vec!["Home", "Orders", "Order detail"]);
```

### Custom separator

```rust
bc.set_separator("/");
```

### Handle clicks

`handle_click` returns the index of the hit item, which you can use for routing.

```rust
if let Some(index) = bc.handle_click(mx, my) {
    let items = bc.get_items();
    if let Some(Some(href)) = items.get(index).map(|it| it.href.as_ref()) {
        // navigate to href
    }
}
```

### Render

```rust
bc.render(&mut *render);
```

## Breadcrumb Attributes (DSL)

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `separator` | Separator between items | string | `"›"` |
| `width` / `height` | Size | — | width ≥ 200 / height 30 |

### BreadcrumbItem (child node)

| Attribute | Description | Type |
|-----------|-------------|------|
| `label` | Item text | string |
| `href` | Associated link (optional; usually omitted for the last item) | string |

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

## Breadcrumb API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(x, y)` | Create a breadcrumb at `(x, y)`, separator defaults to `"›"` | `Breadcrumb` |
| `add_item(label, href)` | Append an item; `href` is `Option<&str>` | — |
| `add_items(items)` | Append several plain-text items (no links) | — |
| `set_separator(separator)` | Set the separator text | — |
| `handle_click(mx, my)` | Return the hit item's index, else `None` | `Option<usize>` |
| `get_items()` | Get references to all items | `&[BreadcrumbItem]` |
| `get_item_count()` | Number of items | `usize` |
| `clear()` | Remove all items | — |
| `render(render)` | Draw the breadcrumb | — |

## BreadcrumbItem

| Field | Description | Type |
|-------|-------------|------|
| `label` | Display text | `String` |
| `href` | Associated link (optional) | `Option<String>` |

::: warning Notes
- The last item is drawn in light grey (current position), other items in blue link text, and the
  separator in grey.
- Hit testing is based on estimated text width; item height is fixed at about 20px. For precise
  layout, combine with container positioning.
:::

## See also

- [Tab](tab.md)
- [Menu bar](menu_bar.md)
