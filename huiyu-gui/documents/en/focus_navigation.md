# Keyboard focus navigation

## Overview

The framework provides **centralised keyboard focus traversal**: `Tab` / `Shift-Tab` move forward
and backward along a focus chain, `Enter` / `Space` activate the focused widget, and when an
overlay (Dialog / Drawer / FloatLayout) opens, focus is **confined** to its scope and **returned**
to the previous widget when it closes. No per-widget key logic is needed and no new tags are added —
any widget matching the focusable whitelist participates automatically.

- Whitelist (single source): `huiyu-gui-core/src/component/widget/focus_util.rs`
  (`is_focusable_tag` and friends, pure tag logic with no dependencies).
- Chain collection / advance / modal stack / focus ring:
  `huiyu-gui-core/src/component/widget/widget_trait.rs` (`collect_focus_chain`,
  `WidgetRegistry::handle_key_event`, `render_focus_ring`, `sync_modal_frames`).
- Source-tree snapshot: `WidgetRegistry::set_focus_source` (written by `WidgetFactory` after each
  top-level build, holding the folded `Vec<Component>` for the view).
- Debug / headless-test facade: `global_api::focus_next()`, `focus_prev()`, `focused_widget_id()`.
- Runnable demo: example app `ac/focus_accessibility` (source in
  `huiyu-gui-example/src/view/focus_accessibility.rs` and
  `assets/ui/ac/focus_accessibility.ui`).

---

## 1. Focusable widgets (fixed list, no guessing)

The `is_focusable_tag` whitelist lists **only widgets with real keyboard semantics**. Only these
enter the Tab focus chain:

`Button`, `Input`, `TextArea`, `RichEditor`, `Code`, `Select`, `DatePicker`, `ColorPicker`,
`Cascader`, `TreeSelect`, `CheckBox`, `Switch`, `Radio`, `Slider`, `Link`, `List`, `Tree`, `Table`,
`Tab`.

- Tags without a corresponding widget in the repo, such as `TimePicker`, are **not listed** (they
  build no widget, so there is nothing to focus).
- Per-widget **opt-out**: any focusable widget with `focusable: false` leaves the traversal.

## 2. Building the chain (`collect_focus_chain`)

A pre-order traversal of the view's **source component tree** collects widget ids. A widget enters
the chain only when all conditions hold:

1. `is_focusable_tag(tag)` matches the whitelist;
2. not `hidden` (using `locate::is_hidden_component`; a match skips the **whole subtree**);
3. `visible != false`, `enabled != false`, `disabled != false`;
4. no explicit `focusable: false`;
5. the id has been built in the main registry (`is_built`) — overlay-internal widgets are not in
   the main table and are handled by §5.

**Ordering**: widgets with `tab-index > 0` are placed first in ascending order; the rest
(`<= 0` / unset) keep stable tree order in a second group. `tab-index` is an integer attribute
(`AttrKind::Number`); writing it on a widget overrides its tree-order position.

The chain is **recomputed on every key press** (`current_focus_chain`), so local rebuilds are
reflected automatically.

## 3. Tab / Shift-Tab traversal

`WidgetRegistry::handle_key_event` intercepts at the top:

- `key == "Tab"` and the focused widget is **not** a legal text editor consuming Tab indentation
  (`Code` / `TextArea` / `RichEditor`) ⇒ **consume** Tab: `advance_focus(chain, current,
  forward = !shift)` advances, sets the new `focused_id`, raises the new widget's own focus state
  (if any), marks both old and new widgets dirty and redraws the full frame to refresh the focus
  ring. Returns `@blur` / `@change` events from the previously focused widget (the Tab key itself
  is not dispatched as business input).
- When focus is on `Code` / `TextArea` / `RichEditor`, Tab **passes through** for indentation
  (`eats_tab_for_indent_tag`), with zero regression.
- Single-line `Input` treats Tab as "move to the next focusable widget" and is not exempt.
- Empty chain, or a current id that left the chain (destroyed / filtered): `advance_focus` wraps to
  the head when moving forward and the tail when moving backward.

A mouse click on a focusable widget also moves the central focus pointer to that widget
(`focus_id_hit_in_chain` picks the smallest hit area), so a subsequent Tab continues from there.

## 4. Keyboard activation (Enter / Space)

- **Enter** (`handle_key_event`): if the focused widget matches `enter_activates_tag`
  (`Button` / `Link`) and implements `Clickable`, synthesise a `@click`. Enter on `Select` /
  `Table` / `Tab`, etc. remains with each widget's existing logic (not in this list, to avoid
  regression).
- **Space** (`handle_char_input`): if the focused widget matches `space_activates_tag`
  (`Button` / `Link` / `CheckBox` / `Switch` / `Radio`) and is clickable, synthesise `@click`.
  Spaces in text widgets remain typing input and are never included.

> Boundary (honest note): full keyboard semantics of rich widgets (Table cell movement, Tree
> expansion, Tab switching, etc.) remain in each widget's existing `handle_key`. This milestone
> only covers "cross-widget traversal + basic activation"; it does not take over generic
> arrow-key grid navigation.

## 5. Visible focus style (theme-coloured focus ring)

`render_focus_ring` runs at the end of `render_overlays` and draws a 2px rounded stroke around the
`focused_id` widget's rectangle using `theme.focus_ring_color` (**theme colour, not hardcoded**).
The generic ring is drawn only for widgets **without their own focus state**
(`needs_generic_focus_ring`); `Input` / `TextArea` / `RichEditor` / `Code` / `Select` set their own
`is_focused` and draw their own focus border in `render`, so they **skip** the generic ring (no
double frames). Focus changes mark both old and new widgets dirty and trigger a full-frame redraw.

## 6. Modal focus scope (K2: confinement + return)

When an overlay (`Dialog` / `Drawer` / `FloatLayout`) opens, focus should be "locked inside" and
return to the opener when it closes.

- **Modal stack** `modal_stack: Vec<ModalFrame>`: each frame records
  `{ source_id, opener_focus, scope_ids }`. The stack naturally supports **nesting** (two Dialogs
  push and pop independently).
- **Push / pop** is reconciled by `sync_modal_frames` from each host's current `is_visible`: a newly
  visible host is pushed (`opener_focus` records the previous `focused_id`); a closed host is
  popped top-down via `pop_modal_and_restore`, which **returns** focus
  (`focused_id = opener_focus`, raising that widget's focus state and marking it dirty if it is
  still built).
- **Confinement**: when the stack is non-empty, `effective_focus_chain` cycles only through the
  top frame's `scope_ids` subsequence, so Tab cannot escape. When all top-scope widgets are
  overlay-internal (not in the main registry), the scope falls back to raw `scope_ids` order to
  keep cycling inside the domain.
- **Overlay-internal widgets**: Dialog / Drawer / FloatLayout content children are not in the main
  registry. Their focusable ids enter `scope_ids` through the new host hook
  `Widget::focusable_inner_ids() -> Vec<u64>` (empty by default; the three hosts recursively walk
  their `content_children` and return whitelist matches).
- **Esc** relation: the existing `Escape → dialog.hide()` chain is **unchanged**; return logic is
  attached after hide and naturally pops / restores on the next key-entry `sync_modal_frames`
  reconciliation.

## 7. Attribute registration and gates

- `focusable` (`AttrKind::Bool`) and `tab-index` (`AttrKind::Number`) are in
  `catalog::UNIVERSAL_ATTRS`; their consumers are in `collect_focus_walk` (reading their literals),
  satisfying gate 14 `every_universal_attr_has_a_consumption_point`.

## 8. Known boundaries and non-goals

- Criterion 5 (keyboard reachability regression = scripted key sequences + headless assertions)
  no longer depends on a standalone `test_driver` facade: it was **decided as explicitly not doing**
  on 2026-11-20 (the decision and impact are archived in `docs/roadmap/RoadmapFinished.md` under
  "Network and ecosystem (explicit non-goals)"). Two replacement paths:
  1. **Headless regression**: reuse existing focus unit tests (`focus_chain_tests` / `focus_modal_tests`
     / `a11y_tests` table-driven and scripted-key-sequence cases) and the example page tests that
     assert the focus chain / Tab order / accessibility projection of the real `.ui`; `global_api`
     provides accessibility query (`query_accessibility_tree`) and event injection
     (`trigger_widget_event(_by_id)`); `focus_next` / `focus_prev` / `focused_widget_id` require a
     live current window, and headless tests drive the same `WidgetRegistry` methods (helpers live
     only in `#[cfg(test)]` or example test modules, no new public API).
  2. **Real key scripts**: use OS-level input injection tools (Windows `SendInput` / macOS `CGEvent`
     / automation scripts; the historical `scripts/hy_gui_probe.ps1` `pkey enter` readings, not
     present in the repo, remain a desktop evidence reference). No in-framework driver facade.
- **Explicitly not done**: real-device screen-reader evidence (Windows development machine,
  VoiceOver / Narrator unavailable locally, and UIA / AX / ATK native bridges explicitly out of scope).
- No focus animation, no generic arrow-key grid navigation (Table / Tree keep their local
  behaviour), and no visual focus editing.

## 9. Implementation locations

- Whitelist: `huiyu-gui-core/src/component/widget/focus_util.rs`.
- Chain collection / advance / interception / focus ring / modal stack:
  `huiyu-gui-core/src/component/widget/widget_trait.rs`.
- Source-tree snapshot write: `WidgetRegistry::set_focus_source` (called by
  `widget_factory::register_view_with_box` after the top-level build).
- Facade: `huiyu-gui-core/src/common/global_api.rs` (`focus_next`, `focus_prev`,
  `focused_widget_id`).
- Standing tests: `focus_chain_tests` in `widget_trait.rs` (mixed-container walk, tab-index,
  filter table, hidden subtree truncation, `advance_focus` wrap / dropped id, text widget
  pass-through, scripted Tab / Shift-Tab / Enter sequences), `focus_modal_tests` (modal stack LIFO,
  `sync_modal_frames`, confinement and restore, `focusable_inner_ids` hook, scripted focus moves
  inside nested modals), `a11y_tests` (accessibility projection and `query_accessibility_tree`),
  and example `focus_accessibility.rs` tests (Tab chain order and accessibility projection of the
  real `.ui`).

---

## See also

- [Declarative actions](action.md) (Buttons activated by `Enter` / `Space` often bind an Action)
- [Accessibility](accessibility.md) (accessibility projection of the same source tree)
- [Dialog](dialog.md), [Drawer](drawer.md), [FloatLayout](float_layout.md) (modal focus-scope hosts)
