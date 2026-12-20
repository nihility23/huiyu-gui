# Declarative actions

## Overview

A reusable action (text + shortcut + handler) is **declared once** in a view and referenced by the
same id from `Button`, `MenuItem` and `ToolBar`. All three fold into the **same `@click` handler and
the same global shortcut**.

```qml
VLayout {
    // 1. Declare: a non-visual action, removed at build time and folded into a process-level registry
    Action {
        id: "save"
        text: "Save"
        shortcut: "Ctrl+S"
        on-trigger: "on_save"
    }

    // 2. Three references to the same id => same handler + same shortcut
    Button { action: "save" }                       // text falls back to "Save"; @click uses on_save

    MenuBar {
        Menu { label: "File"
            MenuItem { action: "save" }             // text "Save", trailing hint Ctrl+S, click uses on_save
        }
    }

    ToolBar {
        ToolButton { action: "save" }               // label "Save", click uses on_save
    }
}
```

- Definition structure: `huiyu-gui-core/src/app/action.rs` (`ActionDef`, process-level
  `ACTION_REGISTRY`, `normalize_shortcut`).
- Combo key type: the `Shortcut` / `ShortcutKey` enums in
  `huiyu-gui-core/src/event/keyboard.rs` (the only runtime representation).
- Build-time folding: `huiyu-gui-core/src/ui/widget_factory.rs` (`collect_action_definitions` for
  removal and `apply_action_bindings` for the three consumers).
- Single wiring point: `register_view_with_box` (after conditional / StackLayout folding, before
  widget creation).
- Runnable demo: section 3 of the example app's `ac/focus_accessibility`.

---

## 1. `Action` tag syntax

`Action` is a **structural / meta tag** (following the `Menu` / `MenuItem` precedent). It builds no
widget and is not in `ATTRS`. Attributes:

| Attribute | Required | Semantics |
|-----------|----------|-----------|
| `id` | Yes | Action id, referenced by `action: "<id>"` |
| `text` | No | Action text; falls back to `id`. Used as the default text of referencing widgets |
| `shortcut` | No | Raw shortcut text such as `"Ctrl+S"`; folded into a global shortcut and menu trailing hint |
| `on-trigger` | No | Trigger handler name, the folded `@click` target for all three consumers |

`Action` nodes are **removed from the component tree** in `collect_action_definitions`; afterwards
they are not built as widgets, do not enter the focus chain, and do not enter the accessibility
tree.

## 2. Folding flow (build time, single registration)

At the top of `register_view_with_box`, in order:

1. `collect_action_definitions(&mut components, ui_name)` recursively removes all `Action` nodes
   and parses them into `Vec<ActionDef>` (a pure structural pass, registry untouched).
2. For each `action::register_action(def)`:
   - **Duplicate id ⇒ `warn` diagnostic and keep the first** (no panic, no overwrite);
     `register_action` returns `true` only for new ids.
   - On success, with a `shortcut` and a handler, `shortcut.parse::<Shortcut>()` (or
     `normalize_shortcut(shortcut)`) parses the text into a **typed combo key** and
     `register_global_shortcut(combo, handler)` reuses the existing global shortcut channel
     (synthetic widget id + `callback_handlers[(id, GlobalKeyDown)]`). At runtime
     `dispatch_global_key` matches by enum equality and dispatches to the handler.
3. `apply_action_bindings(&mut components)` rewrites consuming widgets in place (§3).

> Parsing goes through `Shortcut::parse` / `normalize_shortcut` and yields a `Shortcut` enum.
> Its `Display` strictly matches the runtime canonical code produced by `app.rs::combo_key`:
> modifiers in the fixed order `Ctrl+` / `Shift+` / `Alt+`, base letter keys lowercase, named and
> function keys capitalised (`Enter`, `F4`, `ArrowLeft`). Strings live only at the DSL and
> `Event.value` boundaries; registry dedup and hit-testing use enum `PartialEq`, never string
> concatenation.
> Modifier aliases: `ctrl` / `control` / `cmd` / `command` / `meta` / `super` / `win` → Ctrl;
> `alt` / `option` / `opt` → Alt.

## 3. Three-consumer folding (uses each host's existing attribute keys, no new consumers)

For every widget with `action:`, its `attributes` are rewritten in place from the referenced
`ActionDef`:

| Consumer | `@click` | Default text | Shortcut hint |
|----------|----------|--------------|---------------|
| `Button` | ← `handler` | when `text` is absent, `text` ← `ActionDef.text` | — (Button has no trailing hint slot) |
| `ToolButton` | ← `handler` | when `label` is absent, `label` ← `ActionDef.text` | — |
| `MenuItem` / `Menu` | ← `handler` | when both `label` and `text` are absent, `label` ← `ActionDef.text` | when `shortcut` is absent and the Action has one, `shortcut` ← its raw text |

- Referencing the **same id** in three places yields the **same `@click` handler name** (criterion
  3: "same handler").
- The menu's trailing shortcut hint is naturally consistent with the designer gate
  `menu_shortcut_hints_are_all_bound_in_key_handlers` — the registered `global_shortcut` is exactly
  the corresponding key branch.
- **Referencing an unregistered id is silently skipped** (the `action` attribute is neither
  consumed nor rewritten); no panic and no damage to other attributes.

## 4. Catalog and reserved tags

- `Action` is in `catalog::RESERVED_TAGS` (covered by the custom-component naming conflict guard,
  like `Menu`): `is_builtin_tag → is_reserved_tag` blocks custom components from taking the name
  `Action`. `Action` is not in `ATTRS` (not a creatable widget).
- `action` (`AttrKind::Text`, value = action id) is in `UNIVERSAL_ATTRS`; its consumer is
  `widget_factory::apply_actions_rec` (literal read through `attr_text(&c.attributes, "action")`),
  satisfying gate 14.

## 5. Known boundaries and non-goals (honest deviations)

- **`Action` is not a visual widget**: it goes through the `Menu` / `MenuItem` **reserved-tag
  channel**, with **no factory arm and no layout tag**. This is an honest deviation from the
  roadmap's "five places must stay in sync ⇒ factory arm / LayoutType apply" (not applicable).
- **Definitions live for the process lifetime and are not automatically unregistered when a view
  is destroyed**: deleting by name when the same `ui_name` is opened in multiple windows or
  re-navigated could remove shared definitions that are still alive (and orphan views share
  `ui_name`). `unregister_actions_of_view(owner)` is for tests / explicit cleanup only and is not
  wired into the destruction chain. Registered `GLOBAL_SHORTCUTS` also live for the process and are
  not reclaimed here.
- No visual editing of actions, no runtime add/remove API, and no grouping (separators, submenu-level
  shortcut inheritance, etc.) — beyond the minimal accessibility set.

## 6. Implementation locations

- Registry and parsing: `huiyu-gui-core/src/app/action.rs` (`ActionDef`, `ACTION_REGISTRY`,
  `register_action`, `get_action`, `normalize_shortcut`).
- Combo key enums: `huiyu-gui-core/src/event/keyboard.rs` (`Shortcut`, `ShortcutKey`,
  `ShortcutParseError`).
- Folding pass: `huiyu-gui-core/src/ui/widget_factory.rs` (`collect_action_definitions`,
  `collect_actions_rec`, `parse_action_def`, `apply_action_bindings`, `apply_actions_rec`).
- Catalog: `huiyu-gui-core/src/catalog.rs` (`UNIVERSAL_ATTRS` plus `action`, `guess_kind`, and
  `RESERVED_TAGS` plus `Action`).
- Standing tests: normalisation / deduplication / unregistration tests in `action.rs`, and
  `action_k3_tests` in `widget_factory.rs` (parse and removal, text fallback to id, three consumers
  sharing handler + shortcut, silent skip for unregistered ids, collect→apply end to end).

---

## See also

- [Keyboard focus navigation](focus_navigation.md) (`Enter` / `Space` activating action widgets)
- [Button](button.md), [MenuBar](menu_bar.md), [ToolBar](tool_bar.md) (the three consumer hosts)
- [Binding expressions](binding_expression.md) (runtime dispatch of the `on-trigger` handler)
