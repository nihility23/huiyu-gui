# ContextMenu

## Overview

ContextMenu is an **overlay menu widget**: rendered through an overlay, it supports **cascading to
any depth** (nested children inside a menu item form a sub-branch, expanded on hover). Menus are
declared once at the `Window` root and registered permanently; any widget's `@contextmenu` event
(carrying window coordinates) opens the menu by name from the callback.

Like [MenuBar](menu_bar.md) it belongs to the "data items + self-drawn" family: `ContextMenuItem`
is a data item, not a real widget, and the menu overlay draws everything.

## Code examples

```qml
Window {
    # Trigger area: any widget's @contextmenu carries "x,y" window coordinates
    Box {
        id: "ctx_area"
        width: match_parent
        height: 300px
        background-color: #f5f7fa
        @contextmenu: "on_ctx_show_menu"
        Label { text: "Right-click here" }
    }

    # Menu declared at the Window root (overlay, outside the content flow)
    ContextMenu {
        name: "ctx_menu"
        close-on-click-outside: true

        ContextMenuItem { label: "Copy" icon: "⧉" shortcut: "Ctrl+C" }
        ContextMenuItem { label: "Save as" }
        ContextMenuItem {
            label: "Export"
            icon: "↧"
            ContextMenuItem { label: "Export as PDF" }
            ContextMenuItem { label: "Export as Excel" }
        }
        ContextMenuSeparator {}
        ContextMenuItem { label: "Delete" disabled: true }

        # @select is declared at menu level (not per item): any leaf click hits the same callback
        @select: "on_ctx_menu_select"
    }
}
```

```rust
// Callback parses @contextmenu's event.value ("x,y" window coordinates) and opens by name
#[callback]
async fn on_ctx_show_menu(&mut self, event: &Event) {
    if let Some(v) = &event.value {
        let (x, y) = v.split_once(',').map(|(a, b)| (a, b)).unwrap_or(("0", "0"));
        // Demonstrate dynamic rewriting: append a temporary item before opening
        global_api::with_context_menu_by_name("ctx_menu", |menu| {
            menu.items.push(ContextMenuItem::leaf(format!("Dynamic item {}", menu.items.len())));
        });
        global_api::show_context_menu("ctx_menu", x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0));
    }
}

// Leaf clicks hit the menu-level @select callback: event.value = selected label,
// event.item_index = root-level index; dispatch actions by label inside the callback
#[callback]
async fn on_ctx_menu_select(&mut self, event: &Event) {
    self.status = format!("Selected {}", event.value.as_deref().unwrap_or(""));
}
```

## ContextMenu Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `name` | Menu name, for show / hide by name | string | — | empty |
| `close-on-click-outside` | Close when clicking outside | boolean | true / false | — |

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

## ContextMenuItem

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `label` / `text` | Item text | string | empty |
| `icon` | Left-side icon glyph | string | none |
| `shortcut` / `accelerator` / `key` | Right-side shortcut hint (display only, does not trigger) | string | none |
| `enabled` / `disabled` | Whether enabled (false greys out, no hover/click, branch does not expand) | boolean | true |
| `color` | Text colour | color | theme text colour |
| `background-color` / `bg` | Item background (gradients supported) | color | none |
| `font-size` | Font size | number (px) | 13 |
| `font-family` | Font family | string | theme font |
| `font-weight` / `bold` | Bold (`bold` / `true` / `700`) | boolean | false |

The `@select` event may be declared at **ContextMenu level** (all leaves share one callback), or
**per item**: write `@select: "handler"` (equivalently `command: "handler"`) on a `ContextMenuItem`;
clicking that leaf dispatches straight to that handler, while items without it fall back to the
menu-level `@select`. Per-item handlers are dispatched via the event's `child_handler`, so the view
must implement a `#[callback]` of that name.

**Cascading branches**: nesting a `ContextMenuItem` inside another creates a sub-branch. When a
parent has an empty label and children, the children are promoted to peer items.

## ContextMenu Events

| Event | When | Callback |
|-------|------|----------|
| `@select` | Click a **leaf item** (declared on the menu, closes the whole menu) | `event.value` = selected label, `event.item_index` = root index; the menu's callback name resolves to a `#[callback]` |

Clicking a branch item only expands the submenu (no dispatch); separators do not respond; clicking
outside to close does not dispatch.

## Popup and runtime API (global_api)

| Function | Description |
|----------|-------------|
| `show_context_menu(name, x, y) -> bool` | Open the named menu at window coordinates (x, y); false if not found |
| `with_context_menu_by_name(name, f) -> bool` | Mutably borrow the menu to rewrite `items` (auto dirty + redraw) |
| `set_context_menu_items(name, items) -> bool` | Replace all menu items |

## See also

- [Menu bar](menu_bar.md)
- [Popup](popup.md)
