# Conditional branch directives: `if` / `else-if` / `else`

## Overview

Annotating **consecutive sibling widgets** in `.ui` with `if` / `else-if` / `else` creates a
**mutually exclusive conditional branch**: the **first** branch evaluating true is built normally,
while all other branches' entire subtrees are **not built, take no space, render nothing and respond
to no events**:

```qml
HLayout {
    Label { if: {{mode == 0}}      text: "Mode A" }
    Label { else-if: {{mode == 1}} text: "Mode B" }
    Label { else: true             text: "Other modes" }
}
```

This is **syntax sugar** for "compute a `hidden` flag for each sibling branch", not a second
visibility mechanism. At view registration the framework **folds** a condition chain into each
branch's `hidden: {{expression}}` (`WidgetFactory::transform_conditional_branches`). Hit semantics
are entirely delegated to the existing runtime `hidden` channel (layout binding →
`eval_binding_expr` → relayout → `is_hidden_component` cascade). Therefore locate / build / render /
events / interaction need **zero changes**, and **no second evaluator** is written — the single
evaluation exit of [Binding expressions](binding_expression.md) is reused.

- Folding implementation: `huiyu-gui-core/src/ui/widget_factory.rs`
  (`transform_conditional_branches` and private helpers).
- Row-scope baking: `huiyu-gui-core/src/component/widget/repeater.rs` (`bake_hidden_expression`).
- Evaluator exit: `huiyu-gui-ui/src/tree/interp.rs` (`eval`, `ast_of`, `fields_of`, `field_names`).
- Runnable demo: example app `ac/conditional_branch` (five sections, source in
  `huiyu-gui-example/src/view/conditional_branch.rs` and
  `assets/ui/ac/conditional_branch.ui`).

---

## 1. Directive syntax

| Directive | Value form | Semantics |
|-----------|------------|-----------|
| `if` | `if: {{expression}}` / `if: {{field}}` / `if: true` / `if: false` | chain head with its own condition |
| `else-if` | `else-if: {{expression}}` | additional condition; must follow the chain's `if` |
| `else` | `else: true` | fallback branch; **the value is a placeholder and ignored** (write `true` so `name: value` syntax is used without lexical ambiguity) |

- Condition expression grammar, function whitelist, type convergence and failure policy are
  **exactly the same** as `{{}}` bindings (see [binding_expression.md](binding_expression.md)
  §2–§4 and §9); the `if:` panel records values as `AttrKind::Bool`.
- `else` has no condition of its own; when folded, its visibility is equivalent to "all earlier
  branches missed".

## 2. Grouping rules (how a chain is cut)

Within the same parent `children` list, **consecutive** siblings carrying
`if` / `else-if` / `else` form one chain; inserting a sibling without a directive **breaks the
chain** (before and after become independent chains). Rules:

1. **Chain must start with `if`**: if the first directive-bearing widget in a run is `else-if` /
   `else` (no leading `if`) ⇒ `warn` diagnostic and **render it as an ordinary widget** (not
   silently hidden, so a missing block is diagnosable).
2. **At most one `else`, and it must be last**: an `if` / `else-if` after `else` ⇒ forced permanent
   hide + diagnostic; a second `else` ⇒ only the first takes effect, others permanently hidden +
   diagnostic.
3. **First hit locks**: the first true branch is kept; every later branch is `hidden=true` (no
   evaluation after `else`).
4. **All misses with `else`** ⇒ use `else`; **all misses without `else`** ⇒ every branch in the
   chain is hidden (normal semantics, not a failure fallback).

## 3. Folding mechanism (build-time text synthesis, no runtime pre-judgement)

Folding happens at the **top** of `register_view_with_box` (the only wiring point, before
`build_widgets_recursive` registers bindings and `ViewInfo::new` stores the source tree). For branch
`k` the folded `hidden` expression is:

```text
branch k (if / else-if, own condition Ck): hidden = (C0) || (C1) || ... || (C_{k-1}) || !(Ck)
else (no own condition):                   hidden = (C0) || (C1) || ... || (C_{n-1})
```

In words: hide yourself when "an earlier decided branch hit" or "your own condition is false".
This pass is **pure text synthesis** and does not pre-judge truth — which is why view registration
needs no initial model value; hit decisions are evaluated live at runtime through the existing
`hidden` channel.

After folding, `vi.components` no longer contains `if/else-if/else`; every site that clones the tree
for locate, resize relayout or `update_region` sees the folded tree. The `hidden` expression is
re-resolved live as model fields change, so this pass needs **no** repetition elsewhere.

> Combined with an explicit `hidden` ⇒ the conditional directive **wins** (overwrites `hidden`) and
> warns once; delete the redundant one.

## 4. Reactivity: how field changes trigger recomputation

The folded `hidden: {{expression}}` has attribute name `hidden`, which is a **layout attribute**
(`is_layout_attr`), so registration naturally adds it to that widget's `layout_bindings` entry. It
therefore goes through the existing **layout dirty-field gate** (`apply_layout_bindings_gated`'s
`bound_fields_dirty`). When a referenced view field changes, the gate lets
`apply_layout_bindings` through ⇒ re-resolve `hidden` ⇒ rebuild the whole tree (reusing the resize
pipeline, preserving scroll / focus / Tab / Tree expansion state) ⇒ the winning branch flips. If
the value did not change, the dedup cache `applied_layout` short-circuits and no rebuild happens.
**No third binding table is added.**

## 5. Scope model

| Scenario | What conditions can see | Support |
|----------|-------------------------|---------|
| **View fields** | `pub` fields of the `#[view]` struct (same as `{{}}`) | Phase 1 |
| **Repeater row template** | current row fields + `index` (view fields as fallback) | Phase 1 |
| **List / Tree / Table virtualised rows** | built internally per data item, not expanded in the component tree | Phase 2 (not delivered) |

**Repeater row scope**: Repeater bakes `{{field}}` / `{{index}}` of injected widgets into literals per
row (`bake_component`). After chain folding, the delegated template carries
`hidden: {{expression}}`; `bake_attr_value` calls `bake_hidden_expression` for an `Expression` whose
key is `"hidden"`:

- use `interp::ast_of` + `fields_of` to collect referenced fields;
- when **all** fields can be resolved by the current row's `item.get_value` or `index`, evaluate per
  row with `interp::eval` and bake `AttrValue::String("true"/"false")`; it is no longer a binding
  and is consumed directly by `is_hidden_component`;
- if any field cannot be resolved (for example a view field), keep the `Expression` unchanged and
  let the view-level layout binding handle it (same as an `Interpolation` miss).

`gather_fields_node` counts row fields referenced by an `Expression` with key `"hidden"` in the
**change signature** using `interp::field_names`; otherwise a flipped row field would let the
`already_built` fast path skip re-baking and leave visibility stale. Evaluation uses the same
`interp::eval` as view-level code; only the token resolver changes to "per-row `resolve_token`".
**Baking requires full resolvability** — baking with only some fields resolved would treat missing
view fields as empty values inside the row scope and produce wrong visibility.

## 6. Failure policy (never panic, never make a whole block disappear)

| Scenario | Behaviour |
|----------|-----------|
| orphan `else-if` / `else` (no leading `if`) | `warn` + render as an ordinary widget (not hidden) |
| `if` / `else-if` after `else` | `warn` + that branch is permanently hidden |
| duplicate `else` | `warn` + only the first takes effect |
| condition value not recognisable as an expression | `warn` + treated as always false |
| evaluation failure (syntax error / unknown field / division by zero) | `warn_diag_once` (deduplicated) + that `hidden` attribute **keeps its previous value** (decision A: attribute-level freeze); never panic, never hide the whole page |

### 6.1 Build-time diagnostics must name the offending `.ui` snippet (`advice §4.2`)

The **first four rows** above are all build-time folding decisions. They used to report only the
parse-time numeric id — which changes every time the same `.ui` is re-parsed, so the log never
pointed back at the snippet in the source. All four `warn` messages now carry a **readable
identifier** `TagName(id: "...")`: when `id` is missing, or its value is an
`Interpolation` / `Expression` (only named at runtime), the label degrades to the bare tag name —
no half-baked interpolation. `Component::id` is deliberately **not** used; this matches the
container-side overflow warning (see the [Container](container.md) FAQ).

The two rows "branch after `else`" and "duplicate `else`" are forms that can **only be a typo**, so
they go through a single folding-time exit, `WidgetFactory::report_conditional_error`. Folding
behaviour is untouched (still `hidden: true`); only "what is said and how loudly" is centralised:

| Mode | How to enable | Behaviour |
|------|---------------|-----------|
| default | — | `warn` only, the UI still builds (existing pages may already contain a harmless trailing branch; breaking the interface for the sake of a diagnostic is not the framework's call to make unilaterally) |
| strict | environment variable `HYGUI_STRICT_DSL=1` | `warn`, then **panic at build time** with the `[HYGUI_STRICT_DSL]` message prefix, so CI can reject such writing before merge |

In-process switching uses `WidgetFactory::set_strict_dsl(true)` (takes precedence over the
environment variable, same tri-state semantics as `TriKnob` in `huiyu-gui-common`); the standing
unit test asserts the strict-mode behaviour through it, without needing an env.

> The other two rows (orphan `else-if` / `else`, condition not recognisable as an expression) are
> **not** in the strict-mode upgrade: the first is a neutral "render as an ordinary widget"
> fallback, the second shares its source with runtime evaluation failure — neither justifies
> aborting the build. Only their message text gained the readable identifier; behaviour and modes
> are unchanged.

::: warning A "permanently hidden" trailing branch is easy to miss without the log
Neither illegal form makes a whole block vanish; it silently and permanently hides just the
mistyped branch — indistinguishable from "the condition simply did not match". Check for those two
`warn` lines first when triaging, and run new or refactored pages with `HYGUI_STRICT_DSL=1`.
:::

The failure policy is **exactly the same source** as [binding_expression §9 "failure keeps the old
value"](binding_expression.md): the folded condition product travels the same `hidden` attribute
binding channel, so on failure it is that widget's `hidden` value that freezes (last successful
result, or the original `.ui` value if the first frame fails), **not** a forced "treat as false so
another branch flips in". Therefore:

- `&&` short-circuits (`show=false` means `show && (100 / denom >= 0)` never evaluates the division)
  ⇒ normal conditional visibility;
- `show=true` with `denom=0` makes the division fail ⇒ both branches stay at their last `hidden`
  values, so **"the winning branch may remain visible"** (demo section 5 shows exactly this; it is
  expected behaviour under decision A, not a defect);
- the only source of "forced permanent hide" is the structural misordering in this table (branch
  after `else`, duplicate `else`), which is a **build-time folding** decision, unrelated to runtime
  evaluation failure.

> **Policy change (2026-11-20, desktop-side fourth review)**: this section originally said
> "evaluation failure ⇒ that branch is treated as not hit (condition false)", the opposite of the
> implementation (decision A: attribute-level freeze). The decision was to **change the docs to
> match the implementation**, not the reverse — introducing a special "chain-level three-valued"
> rule for conditions would make the same expression produce different results in the `hidden`
> channel and the condition channel, breaking the "single evaluation exit" decision.

## 7. Known boundaries and non-goals

- **No effect on a Badge root**: `is_hidden_component` gives `Badge.hidden` its own semantics (only
  hides the badge, always returns false) ⇒ `v-if` on the Badge root does not work. Recorded as a
  phase-one limitation; Badge semantics are unchanged.
- **List / Tree / Table virtualised rows**: built internally per data item, not expanded in the
  component tree ⇒ per-row condition evaluation would require changing their row builders; tracked
  as **Phase 2** (phase one delivers view fields + Repeater row scope only).
- No **v-show** (show-only, `visible` semantics discussed separately), no namespace prefixes, no
  `if`/`for` **statement blocks** (that is runtime block loading, i.e. `Loader` semantics), no
  assignment / side effects in conditions, and no dependency tracking / reactive property system
  (boundary unchanged).

> **Difference from `Loader`**: this directive is **mutually exclusive sibling branches folded into
> `hidden`** (compile/build-time syntax sugar reusing the runtime visibility channel); Loader is
> **runtime load / unload of a subtree** (with new lifecycle and leak criteria). Both reuse the same
> evaluation exit `eval_binding_expr` but are semantically orthogonal and are not merged.

## 8. Catalog and designer losslessness

- `catalog.rs`'s `UNIVERSAL_ATTRS` registers the three keys `"if"` / `"else-if"` / `"else"`, consumed
  generically by the conditional parsing pass; no factory arm is built and nothing is forwarded to
  components — the same family as `stop-propagation` / `layer-dock`, satisfying gate 14
  `every_universal_attr_has_a_consumption_point` (the pass is the consumer). `guess_kind` maps
  `if` / `else-if` to `AttrKind::Bool`.
- **Zero lexer changes**: `if` / `else-if` / `else` are swallowed as attribute names in `name: value`
  form (the hyphen in `else-if` is the same case as `min-width`). The designer's lossless CST captures
  attribute keys verbatim, so parse → serialize remains diff-free. Gate
  `d3_full_flow_roundtrip_is_lossless` already includes `conditional_branch.ui` in its samples.

## 9. Implementation locations

- Folding pass: `huiyu-gui-core/src/ui/widget_factory.rs` (`transform_conditional_branches`,
  `transform_conditional_siblings`, `resolve_conditional_run`, `build_conditional_hidden`,
  `apply_branch_hidden`, `conditional_of`, `condition_text`).
- Build-time diagnostic exit (`advice §4.2`), same file: `component_label` (readable identifier,
  pure function), `illegal_branch_msg` (wording, pure function), `report_conditional_error`
  (the single warn + strict-mode panic exit), `strict_dsl` / `set_strict_dsl`, and the knob
  `STRICT_DSL_KNOB: TriKnob` (a module-level static so unit tests can reset it).
- Only wiring point: top of `register_view_with_box`, before `build_widgets_recursive` and
  `ViewInfo::new`.
- Row-scope baking: `huiyu-gui-core/src/component/widget/repeater.rs` (the `hidden` expression arm
  of `bake_attr_value`, `bake_hidden_expression`, `gather_fields_node` signature accounting).
- Evaluator: `huiyu-gui-ui/src/tree/interp.rs` (`eval`, `ast_of`, `fields_of`, `field_names`).
- Catalog: `huiyu-gui-core/src/catalog.rs` (`UNIVERSAL_ATTRS` + `guess_kind`).
- Standing tests: transform units in `widget_factory.rs` (grouping / short-circuit / fault
  tolerance / `else` chain / idempotence / row scope) + Phase 1 row-scope tests in `repeater.rs` +
  `conditional_branch_view_is_registered_and_layout_root` in `huiyu-gui-example` +
  `d3_full_flow_roundtrip_is_lossless` in `huiyu-gui-designer` (including `conditional_branch.ui`).
- Diagnostic goldens (`advice §4.2`): `component_label_prefers_the_dsl_string_id` (prefer `id`,
  degrade to the tag name for non-literal values), `illegal_branch_message_names_the_component`
  (the warning points at the exact snippet), `strict_dsl_knob_escapes_illegal_branch_to_panic`
  (default mode does not panic, strict mode does; toggled with `set_strict_dsl` and reset at the
  end of the test).

---

## See also

- [Binding expressions](binding_expression.md) (evaluator exit, grammar, failure policy, `hidden`
  layout channel)
- [Container](container.md) (`hidden` layout consumption and cascade rules)
- [Repeater](repeater.md) (row-scope `{{field}}` / `{{index}}` baking)
- Root `ReadMe.md`: §5.2 Binding expressions, §5.2.1 Conditional branch directives
- Example: `huiyu-gui-example`'s `ac/conditional_branch`
