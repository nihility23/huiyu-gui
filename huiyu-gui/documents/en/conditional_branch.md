# Conditional branch components: `Case` / `When` / `Else`

## Overview

In `.ui`, use a `Case` container with `When` / `Else` branch components to express a **mutually
exclusive conditional branch**: the **first** `When` whose condition evaluates true is built normally,
while all other branches' entire subtrees are **not built, take no space, render nothing and respond
to no events**:

```qml
HLayout {
    Case {
        When { condition: {{mode == 0}} Label { text: "Mode A" } }
        When { condition: {{mode == 1}} Label { text: "Mode B" } }
        Else { Label { text: "Other modes" } }
    }
}
```

This is **component-form syntax** for "compute a `hidden` flag for each branch", not a second
visibility mechanism. At parse time (`parse_layout`) the framework **desugars** `Case` / `When` /
`Else` structural nodes: it strips them, writes `hidden: {{expression}}` onto each branch's child
nodes, and splices those children back in place (`huiyu_gui_ui::tree::case_when::fold_case_when`).
Hit semantics are entirely delegated to the existing runtime `hidden` channel (layout binding →
`eval_binding_expr` → relayout → `is_hidden_component` cascade). Therefore locate / build / render /
events / interaction need **zero changes**, `layout_results` stay aligned, and **no second evaluator**
is written — the single evaluation exit of [Binding expressions](binding_expression.md) is reused.

- Desugaring & diagnostics: `huiyu-gui-ui/src/tree/case_when.rs` (`fold_case_when`, `expand_case`).
- Row-scope baking: `huiyu-gui-core/src/component/widget/repeater.rs` (`bake_hidden_expression`).
- Evaluator exit: `huiyu-gui-ui/src/tree/interp.rs` (`eval`, `ast_of`, `fields_of`, `field_names`).
- Runnable demo: example app `ac/conditional_branch` (five sections, source in
  `huiyu-gui-example/src/view/conditional_branch.rs` + `assets/ui/ac/conditional_branch.ui`).

---

## 1. Component syntax

| Component | Attribute | Semantics |
|---|---|---|
| `Case` | none | Conditional container; occupies no layout slot; consumes `When` / `Else` branches in order |
| `When` | `condition: {{expression}}` / `condition: {{field}}` / `condition: true` / `condition: false` | One conditional branch; may contain multiple children or a whole subtree |
| `Else` | none | Fallback branch; at most one, must be last |

The old `if:` / `else-if:` / `else:` attribute keys have been **removed**; all conditions are written
with `Case` / `When` / `Else` components. Condition expressions use the exact same syntax, function
whitelist, type coercion and failure semantics as `{{}}` bindings (see
[binding_expression.md](binding_expression.md) §2–§4, §9).

## 2. Branch rules

1. **Order matters, first match wins**: `Case` checks `When.condition` in declaration order; the
   first true branch shows, all following `When` and `Else` branches hide.
2. **`Else` must be last**: a `When` after `Else` ⇒ forced hidden + diagnostic; a second `Else` ⇒
   only the first takes effect, later ones are forced hidden + diagnostic.
3. **No match with `Else`** ⇒ fall through to `Else`; **no match without `Else`** ⇒ all branches
   hidden (normal semantics, not an error fallback).
4. **Arbitrary branch content**: a `When` / `Else` may contain multiple siblings, nested containers
   or another `Case`; desugaring adds `hidden` to each direct child of the branch, hiding the whole
   subtree.

## 3. Desugaring (parse-time text synthesis, no runtime prediction)

Desugaring runs immediately after `parse_layout` builds the tree (shared by `#[view]`, parse cache,
dynamic fragments and designer), so `locate` sees the flat, ordinary component tree from the start
and `layout_results` align by position. Branch `k` gets:

```
When k (own condition Ck): hidden = (C0) || (C1) || … || (C_{k-1}) || !(Ck)
Else (no own condition):   hidden = (C0) || (C1) || … || (C_{n-1})
```

This pass **never predicts truth** — model values are not needed at parse time; hit decisions are
evaluated at runtime through the existing `hidden` channel. If a branch child already has `hidden`,
the conditions are combined as `(existing) || (branch)` rather than overwritten.

## 4. Reactivity

Desugared `hidden: {{expression}}` is a layout attribute (`is_layout_attr`), so it is registered in
`layout_bindings` and goes through the existing layout dirty-field gate. When a referenced view field
changes, `apply_layout_bindings` re-evaluates `hidden` and rebuilds the tree; unchanged values are
short-circuited by the dedupe cache. No third binding table is added.

## 5. Scope model

| Scenario | What conditions can see | Status |
|---|---|---|
| View fields | `pub` fields of the `#[view]` struct (same as `{{}}`) | ✅ Phase 1 |
| Repeater row template | Current row fields + `index` (+ view fields fallback) | ✅ Phase 1 |
| List / Tree / Table virtualized rows | Built internally by the widget, not expanded in the component tree | ⏳ Phase 2 |

For Repeater, `bake_hidden_expression` evaluates a desugared `hidden` expression against the current
row only when **all** referenced fields resolve from `item` / `index`; otherwise the `Expression` is
kept for view-level bindings. `gather_fields_node` counts those fields in the change signature.

## 6. Failure semantics

| Scenario | Behaviour |
|---|---|
| Dangling `When` / `Else` (outside `Case`) | `warn` + transparently pass children through (not hidden) |
| Non-`When`/`Else` child inside `Case` | `warn` + pass through as unconditional content |
| `When` after `Else` | `warn` + that branch forced permanently hidden |
| Duplicate `Else` | `warn` + only first takes effect |
| `When` missing `condition` or unrecognized value | `warn` + treated as always false |
| Runtime evaluation failure (syntax / unknown field / division by zero) | deduped `warn_diag_once` + that `hidden` attribute **keeps its previous value** (decision A), never panics or hides the whole page |

Diagnostics include a readable label `Tag(id: "...")` (falling back to the tag name) instead of the
parse-time numeric `Component::id`. `Else` ordering errors escalate to a build-time panic when
`HYGUI_STRICT_DSL=1` (or `WidgetFactory::set_strict_dsl(true)` / `case_when::set_strict_dsl(true)`).

## 7. Known boundaries

- `hidden` on a `Badge` root has widget-specific semantics (`is_hidden_component` always returns
  false), so branch content rooted at `Badge` is not visibility-cascaded.
- List / Tree / Table virtualized rows are Phase 2.
- `{{if ...}}` inside `Include` template text is a separate **compile-time text placeholder**,
  orthogonal to these runtime conditional branch components.

## 8. Catalog and designer

`Case` / `When` / `Else` are registered in `RESERVED_TAGS` with `STRUCTURAL_ATTRS` (`When` exposes
`condition`); they have no factory arm and no universal attribute keys. The designer's lossless CST
round-trips their tags and attribute keys verbatim.

## 9. Implementation

- Desugaring & diagnostics: `huiyu-gui-ui/src/tree/case_when.rs`.
- Parse hook: `huiyu-gui-ui/src/tree/tokenizer.rs::parse_layout_unchecked`.
- Row-scope baking: `huiyu-gui-core/src/component/widget/repeater.rs`.
- Evaluator: `huiyu-gui-ui/src/tree/interp.rs`.
- Catalog: `huiyu-gui-core/src/catalog.rs`.
- Tests: `case_when.rs` (11 desugaring tests) + `widget_factory.rs::case_when_integration_tests`
  + `repeater.rs` Phase 1 row tests + `huiyu-gui-example` view assertion + designer lossless roundtrip.

---

## See also

- [Binding expressions](binding_expression.md)
- [Container](container.md) (`hidden` layout consumption and cascade)
- [Repeater](repeater.md) (row-scope `{{field}}` / `{{index}}` baking)
- Root `ReadMe.md`: §5.2 Binding expressions, §5.2.1 Conditional branch components
- Demo: `huiyu-gui-example`'s `ac/conditional_branch`
