# AnimalDialog

## Overview

`AnimalDialog` is a modal dialog that lets the user pick one item from a predefined animal list. It
follows the Dialog pattern of mask + title bar + button row: each item shows an icon character, a
name and a description on three lines, the selected item is highlighted in translucent blue, and
Cancel / OK buttons sit at the bottom. Confirmation returns the selected index as
`AnimalDialogResult::Ok(index)`.

::: tip DSL support
`AnimalDialog` **is a DSL component**: declare it with the `AnimalDialog` tag in `.ui` (default
size 420 x 360) and list options as `AnimalOption` children (`name`, `icon` uses the first
character, `description`). It is hidden by default and shown with
`global_api::show_animal_dialog_by_ui_name`. It is a demonstration-specific dialog; in business
code use [MessageBox](message_dialog.md) or [Select](select.md) instead.
:::

### DSL usage

```qml
Window {
    # ... page content
    AnimalDialog {
        title: "Choose a pet"
        AnimalOption { name: "Cat"  icon: "🐱" description: "Friendly and independent" }
        AnimalOption { name: "Dog"  icon: "🐶" description: "Loyal companion" }
    }
}
```

```rust
#[callback]
async fn choose_pet(&mut self) {
    huiyu_gui_core::common::global_api::show_animal_dialog_by_ui_name(&self.ui_name);
}
```

## AnimalDialog DSL attributes

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `width` / `height` | Dialog size (falls back to default when ≤ 1) | number (px) | 420 x 360 |
| `title` | Title bar text | string | `"Select Animal"` |

### `AnimalOption` child

| Attribute | Description | Type |
|-----------|-------------|------|
| `name` | Animal name (item ignored when empty) | string |
| `icon` | Icon character (only the first character is used) | string |
| `description` | Description text | string |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions. Events are listed
> in the `Events` section of each component document and in
> [ReadMe-en §6.1](../../../ReadMe-en.md).

## Rust example

```rust
use huiyu_gui_core::component::widget::animal_dialog::{AnimalDialog, AnimalDialogResult};

let mut dlg = AnimalDialog::new(100.0, 100.0, 360.0, 300.0)
    .with_title("Choose a pet");
dlg.add_animal("Cat", '🐱', "Friendly and independent");
dlg.add_animal("Dog", '🐶', "Loyal companion");

dlg.show();                 // show and reset selection state
dlg.select_animal(1);       // select the second item
dlg.confirm();              // result = Some(Ok(1)), then hide

match dlg.result {
    Some(AnimalDialogResult::Ok(idx)) => println!("selected {}", idx),
    Some(AnimalDialogResult::Cancel) => println!("canceled"),
    None => {}
}

dlg.render(render);
```

## `AnimalOption` structure

| Field | Description | Type |
|-------|-------------|------|
| `name` | Animal name | String |
| `icon` | Icon character | char |
| `description` | Description text | String |

`AnimalOption::new(name, icon, description)` creates an instance.

## `AnimalDialogResult` enum

| Variant | Description |
|---------|-------------|
| `Ok(usize)` | Confirmed, carrying the selected index |
| `Cancel` | Cancelled |

## AnimalDialog fields

| Field | Description | Type | Default |
|-------|-------------|------|---------|
| `x` / `y` | Top-left corner | f32 | passed to `new` |
| `width` / `height` | Dialog size | f32 | passed to `new` |
| `is_visible` | Whether visible | bool | `false` |
| `is_modal` | Whether modal (shows a translucent mask) | bool | `true` |
| `title` | Title text | String | `"Select Animal"` |
| `animals` | Selectable animals | `Vec<AnimalOption>` | `[]` |
| `selected_animal` | Current selected index | `Option<usize>` | `None` |
| `result` | Dialog result | `Option<AnimalDialogResult>` | `None` |
| `is_focused` | Whether focused | bool | `false` |

## AnimalDialog API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(x, y, width, height)` | Create the dialog | `AnimalDialog` |
| `with_title(title)` | Set the title (chainable) | `AnimalDialog` |
| `add_animal(name, icon, description)` | Append an option | — |
| `show()` | Show and reset `selected_animal` / `result` | — |
| `hide()` | Hide the dialog | — |
| `select_animal(index)` | Select an index (out-of-range ignored) | — |
| `confirm()` | If an item is selected, set `result = Ok(index)` and hide | — |
| `cancel()` | Set `result = Cancel` and hide | — |
| `render(render)` | Render mask, body, border, title bar, items and buttons | — |

::: warning
- `render` draws content only when `is_visible == true`.
- The modal mask is currently a fixed `800x600` translucent black rectangle (`rgba(0,0,0,180)`),
  not adapted to the actual window size.
- Item height is fixed at `40px`, stacked from 40px below the title bar; the selected background
  is `rgba(100,150,250,80)`.
- `confirm()` writes a result only when an item is selected; otherwise it is a no-op. Button click
  event dispatch must be wired by external interaction logic.
- Colours default to the built-in dark scheme and can be overridden via attributes: `bg-color` (panel), `border-color`, `title-color`, `item-color`, `accent-color` (alternate-row tint). Undeclared attributes keep their built-in defaults.
:::

## Related components

- [Dialog](dialog.md)
- [MessageDialog](message_dialog.md)
- [Select](select.md)
