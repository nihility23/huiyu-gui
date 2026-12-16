# Expression binding `{{expr}}`

## Overview

`{{}}` in `.ui` attribute values is no longer limited to a whole field name — it accepts **expressions**:

```qml
Label { text: {{ok ? "Status OK" : "Status abnormal"}} }
VLayout { width: {{panel * ratio}} }          # arithmetic-driven layout
Label { text: `{{total}} items · {{total - used}} left` }   # template mixing
VLayout { hidden: {{count == 0}} }             # comparison-driven visibility
```

The evaluator is a **one-way pure function** (expression → value): no side effects, no assignment, no dependency tracking. The implementation lives in
[`huiyu-gui-ui/src/tree/interp.rs`](../../../huiyu-gui-ui/src/tree/interp.rs) (sub-lexer + recursive-descent
parsing + evaluation + `render_template`), with **zero new dependencies** (no pest/nom: the grammar is closed; a library's benefits don't outweigh wasm size and four-platform consistency costs).

- Sole dispatch outlet: `WidgetFactory::eval_binding_expr` (`huiyu-gui-core/src/ui/widget_factory.rs`).
- Runnable demo: example app `ac/binding_expression` (four channels + grammar domains visible item by item; source at
  `huiyu-gui-example/src/view/binding_expression.rs`).
- Repo-level overview of grammar and finalization semantics: root `ReadMe.md` §5.2, §6.12.4.

---

## 1. Three binding forms, one evaluation outlet

| DSL form | Lexical product | Binding-table expr column | Evaluation & failure semantics |
|---|---|---|---|
| `text: {{name}}` (**pure field name**) | `AttrValue::Interpolation` | `name` | Direct `get_field("name")`; missing field ⇒ **empty string**, **no diagnostic** (byte-identical to history) |
| `text: {{ok ? "a" : "b"}}` (**expression**) | `AttrValue::Expression` | `{{ok ? "a" : "b"}}` (wrapped back in braces when registered) | Parse + evaluate; any failure ⇒ deduped diagnostic + **attribute keeps its original value** |
| `` text: `{{total}} items · {{total - used}} left` `` (**template**) | `AttrValue::Template` | the whole backtick original | `render_template` evaluates token by token, static text preserved verbatim |

Three criteria:

- **No `}` character may appear inside an expression** (the `{{` match rule is `\{\{[^{}]*\}\}`); the grammar boundary is fixed in phase 1.
- The main lexer swallows `{{...}}` **as whole original text**; internal operators never reach the main lexer ⇒ operators like `* / ( ) ,` can no longer trigger the historical `Unexpected character in UI file` panic arm.
- `{{}}` **inside double/single-quoted string literals** is plain text, not recognized as a token; an unpaired `{{` outputs a literal `{`, never out of bounds.

### 1.1 Quotes are semantics: double quotes = literal

The same `{{field}}` switches channels by quote style — **there is no third option**:

| Form | Lexical product | Result |
|---|---|---|
| `text: {{name}}` | `AttrValue::Interpolation` | registers a binding, refreshes with the field |
| `` text: `{{n}} items` `` | `AttrValue::Template` | registers a template, substitutes token by token |
| `text: "{{name}}"` | `AttrValue::String` | **literal**: not registered, not substituted, drawn verbatim |

Hard constraint (pages must obey): **attributes whose copy changes must use backtick templates or bare `{{}}`; double quotes are only for genuinely static literals.**

Before the rework, the third form was **fully silent** — `warn_lex_once` only covered "unrecognized characters"; `{{` inside double quotes is legal string content, neither erroring nor warning, just painting `{{summary}}` onto the UI, easily misread as "this field didn't bind". After the rework,
`tokenizer::warn_quoted_interp` emits a **process-level deduped** `warn` when parsing attributes (`huiyu-gui-ui/src/tree/tokenizer.rs`):

- Warn-only, **never changing literal semantics** (routing double-quoted interpolation would overturn existing pages' static-text semantics — risk far outweighs benefit);
- Dedup key = "attribute name + truncated content" ⇒ different attributes/contents are independent; the same form reports once;
- **Two legitimate forms still hit this warning and can be ignored**: ① **row templates** of `Table` / `List` / `Tree` / `Repeater`
  (placeholders like `{{icon}}`, "item `{{index}}`" are expanded by the widget's own `resolve_template*` per row data —
  see [table](table.md), [list](list.md), [repeater](repeater.md)); ② **explanatory text** intentionally showing braces
  (e.g. the demo page's `options: {{cascade_data}}` caption);
- Gate tests: `quoted_interpolation_keeps_literal_but_warns_once` (semantics unchanged + dedup),
  `proper_binding_forms_do_not_trigger_quoted_interp_warning` (the two correct channels don't false-positive).

## 2. Grammar domain (fixed in phase 1, no open list)

| Category | Support |
|---|---|
| Literals | numbers (f64, `123` / `1.5`; **no** exponents or unit suffixes), single/double-quoted strings, `true` / `false` |
| Identifiers | view `pub` field names, lexical class `[A-Za-z_][A-Za-z0-9_]*` |
| Unary | `-` (negation, numeric only), `!` (logical not, via truthiness) |
| Binary | `+ - * / %`, comparisons `< <= > >= == !=`, logic `&& \|\|` (**short-circuit**) |
| Ternary | `condition ? true-branch : false-branch`, nestable; nestable within brackets (`a ? b : (c ? d : e)`) |
| Brackets | `( )` grouping |
| Functions | whitelist calls (see §4) |

Precedence is the conventional order: `\|\|` < `&&` < comparison < `+ -` < `* / %` < unary < ternary.

Two easy traps:

- `-` is always interpreted as **subtraction** (`{{w-20}}` is subtraction, not the pre-rework "treat whole as field name ⇒ silent empty").
- `,` inside an expression is an **argument separator**, not inheriting the main lexer's skip table that treats `, ;` as attribute separators.

## 3. Type convergence: field values always carried as text

The field value `{{}}` receives **is** the string from `View::get_field` (the macro generates `to_string()` for non-`String` fields); numeric conversion only happens on demand when an operator needs it, via `trim().parse::<f64>()`. Therefore:

| Field | Text | Can do arithmetic |
|---|---|---|
| `panel: i32 = 560` | `"560"` | ✅ |
| `ratio: f64 = 0.6` | `"0.6"` | ✅ |
| `ok: bool = true` | `"true"` | ❌ numeric parse fails, but ✅ works as ternary/logical condition |
| `width_text: String = "220px"` | `"220px"` | ❌ diagnostic "operator `*` needs numeric operands" |

> **Use numeric types (`i32` / `f64`) for arithmetic operand fields**; don't stuff unit-suffixed sizes into `String`.

Other convergence rules:

- `+`: if **both sides convert to numbers** ⇒ numeric addition; otherwise **degrades to text concatenation** (`{{"used " + used}}` ⇒ `"used 6"`-style).
- `- * / %` and `< <= > >=`: both sides **must** be numeric, otherwise diagnostic.
- `==` / `!=`: numeric first, otherwise **text comparison** (`{{name == "abc"}}`, `{{flag == "true"}}` both work).
- Truthiness: boolean original ⇒ numeric `!= 0` ⇒ text `true` / `false` (other non-empty text is true) ⇒ everything else true.
  The same criterion is reused by outlets that **consume binding results as booleans** (`interp::truth_of_text`'s
  `rail-visible`) — the "numeric 0 is false" tier is not optional there: a row-count text `"0"` is non-empty, and pure-text truthiness would mean "an empty table still shows the persistent layer".
- Results dispatch as text; numeric text has no `.0` tail (`336.0` ⇒ `"336"`), so layout attributes get plain numbers.
- **Never dispatches NaN / inf**: division by zero, modulo by zero, overflow ⇒ diagnostic (NaN entering layout computation pollutes the whole page — same lesson as Slider's "never use NaN as sentinel").

## 4. Function whitelist (fixed table; unknown names ⇒ diagnostic)

`min max abs clamp round floor ceil sgn len upper lower trim fmt tr tr_fmt`

| Function | Arity | Semantics |
|---|---|---|
| `min` / `max` | ≥ 1 (variadic) | minimum / maximum |
| `abs` / `round` / `floor` / `ceil` | 1 | conventional rounding and absolute value |
| `sgn` | 1 | sign; **`sgn(0) = 0`** (IEEE `signum` returns ±1 for ±0, counter-intuitive ⇒ explicitly normalized to 0) |
| `clamp` | 3 | `clamp(v, lo, hi)`; `lo > hi` ⇒ diagnostic |
| `len` | 1 | **counted in characters** (`chars().count()`, CJK counts as 1); `len("") = 0` |
| `upper` / `lower` / `trim` | 1 | text casing and whitespace trimming |
| `fmt` | 2 | `fmt(v, decimals)` ⇒ fixed-decimal text; digits must be in `0..=20` |
| `tr` | 1 | `tr(source)` ⇒ looks up the translation table by current locale; on miss **falls back to the source string itself** (Qt-style "source string is the key", see [i18n](i18n.md)) |
| `tr_fmt` | ≥ 2 (variadic) | `tr_fmt(source, a, b…)` ⇒ translates the key first, then fills the translation's `{0}`/`{1}`… placeholders with the arguments in order |

- Wrong arity and unknown function names both diagnose (the diagnostic text includes the full whitelist).
- **No dynamic registration**. `fmt` doesn't support brace-placeholder template forms in phase 1 (two faces of the same constraint "no `}` inside expressions").
- ⚠ `tr_fmt`'s `{0}`/`{1}` placeholders **live in language-pack translations**, never inside `{{…}}` expressions (the sub-lexer forbids `}` inside tokens):
  the DSL side only writes the **key**, e.g. `{{tr_fmt("{0} items selected", count)}}` — placeholders belong to the catalog (see [i18n](i18n.md)).

## 5. Two dispatch channels: layout attributes vs ordinary attributes

Which channel a `{{}}` expression's value takes is decided by the **attribute name** (`WidgetFactory::is_layout_attr`):

| Channel | Attribute names | Path |
|---|---|---|
| **Layout channel** `layout_bindings` | `width` `height` `x` `y` `weight` `min_width` `min_height` `max_width` `max_height` `padding` `padding_left/right/top/bottom` `margin` `margin_left/right/top/bottom` `space` `gap` **`hidden`** | Evaluate ⇒ `parse_layout_value` ⇒ write back into the component attribute tree ⇒ re-run locate ⇒ reuse resize's full-tree rebuild pipeline (**preserving** scroll positions / focus / Tab / Tree expand state) |
| **Attribute channel** `attr_bindings` | everything else | Evaluate ⇒ `set_widget_attr` (with `attr_value_memo` same-value short-circuit) |

`parse_layout_value`'s recognition: `match_parent` / `wrap_content` / unit-suffixed numbers (`px` `hx` `dp` `pt`
`xh`) / `weight` normalized to integer weights; **bare numbers are consumed as px** (same parsing path as writing `240px`, no second system invented); unrecognized values stay strings, handed back to locate's content-size fallback.

> ⚠ **For runtime visibility, write `hidden`**. `hidden` is in the layout attribute table — on hit the whole subtree **builds no widgets and takes no space**;
> `visible` is **not** in that table; at runtime only `FloatLayout` / `SpeedDial` / `Scene3D` hosts consume it
> ⇒ writing `visible: {{count > 0}}` on an ordinary `Label` / `Button` has no visible effect (historical legacy, unified later).

> 💡 **Sibling-exclusive visibility also has `if` / `else-if` / `else` sugar**: it folds a condition chain into each branch's
> `hidden: {{expression}}`, reusing the layout channel above with fully shared hit semantics (no second evaluator written).
> See [Conditional branch](conditional_branch.md).

## 6. Scopes: `{{}}` and `$field` never mix (fixed in phase 1)

| Syntax | Scope | Where |
|---|---|---|
| `{{expr}}` | **view fields** (`pub` fields of the `#[view]` struct) | any widget attribute |
| `$field` / `$index` | current **row data item** | row templates of List / Tree / Table / Repeater |

- Writing `$` / `@` prefixes inside expressions **doesn't evaluate**: `{{len($items)}}` ⇒ diagnostic "unknown field `$items` (expressions only see view fields; `$field` row-template scope doesn't participate)". Neither direction bridges scopes in phase 1.
- Conclusion: **to compute per-row values inside a row, compute in Rust and put it in a field** (or use whole-page field binding). This boundary avoids the `$`/`{{}}` mixing pitfall recorded in designer docs, not an excuse for missing capability.

## 7. Container-inner widgets also work (four registration points)

There are four binding registration points, and `AttrValue::Expression` is accepted at **all four** (missing one = silently no binding inside that container class):

1. `build_widgets_recursive` (main recursion, most widgets);
2. `register_scrollview_inner_bindings` (`ScrollView` content is created internally, not in the main table);
3. `register_dialog_inner_bindings` (`Dialog` / `Drawer` / `FloatLayout` / `Splitter` / `TabPage` content areas);
4. `register_badge_inner_bindings` (`Badge` inner widget).

The example `ac/binding_expression` pins a live nail at **each of three inner spots**: the bottom ScrollView area (inner `Label`'s `text` and `color` both expression-driven), the top inner-widget channel strip (`Badge`'s inner `Label` ternary `text` / `color`), and the page-end `Dialog`'s backtick template (three expression tokens mixed, drilled through via host `set_inner_widget_attr`).

**Channel differences among the three inner spots** (easy to trip on when writing pages, hence fixed here):

| Registration point | `{{}}` on layout attributes (`width` / `hidden` / …) | Note |
|---|---|---|
| `register_scrollview_inner_bindings` | Routed into `layout_bindings` | Same semantics as main recursion; condition-branch-folded `hidden` inside a ScrollView is still consumed by locate |
| `register_dialog_inner_bindings` | **Not registered** (no such channel) | The host lays out its content children itself ⇒ inner `width: {{…}}` has no effect; for dynamic layout put it outside or use a ScrollView |
| `register_badge_inner_bindings` | No routing; registered as ordinary attributes in `attr_bindings` | Badge's `hidden` has its own semantics (hides only the badge marker); no layout-binding need |

The three registration results are pinned by persistent headless gates: `badge_inner_expression_binding_is_collected`,
`dialog_inner_expression_binding_is_collected` (`inner_container_binding_tests` in `huiyu-gui-core`);
the ScrollView spot is covered by existing `tab_inner_binding_tests`-pattern cases plus the demo page's `contains` assertions.

## 8. Data-source bindings don't accept expressions

`options:` / `data:` / `model` want a **field name** (`sync_view_data` looks up the row set by it), while phase-1 expressions only produce scalar text ⇒ these three **don't register** expressions but emit a **targeted diagnostic** instead of silently dropping:

```
`data` needs a data-source field name; phase-1 expressions only produce scalar text and can't serve as a row set
```

For condition-filtered row sets, prepare a field in Rust first, then `data: {{filtered}}`.

## 9. Diagnostics and failure semantics (never panic)

| Scenario | Behaviour |
|---|---|
| Pure field name missing (`{{noSuch}}`) | **empty string** (historical), no diagnostic |
| Syntax error (`{{a +}}`) / malformed parse-time forms | fault-tolerant arm diagnoses, **no panic**, doesn't block whole-page parsing |
| Unknown field / unknown function / wrong arity | diagnostic + that attribute **keeps its original value** |
| Division by zero / modulo by zero / non-finite result | diagnostic + keep original value, **never dispatch NaN** |
| `clamp` lower bound > upper bound | diagnostic + keep original value |
| A token fails inside a template | **the whole string keeps its original value** (attribute-level freeze, see below); only the **first** diagnostic is returned |
| Same expression, same offset, failing repeatedly | process-level **dedup**, one `warn` (binding replay runs every callback round; without dedup it would flood) |

> ⚠ **The one exception where "pure field missing" counts as failure**: the `Window` root's
> `rail-visible: {{expression}}` consumes the result not to display but to fold into a boolean ⇒ empty string = "hidden". With the empty-string semantics, a typo'd field name would escalate from "doesn't show" to "a nav bar inexplicably vanishes", so that outlet treats any reference that is **neither readable as a scalar field nor in the collection-field list** as failure: keep last round's visibility + deduped warning. Semantics in
> [Container · persistent-layer visibility binding](container.md).

Template diagnostic offsets are **converted back to whole-string coordinates** for editor/log locating; `offset` is a byte offset.

**Degradation granularity = attribute-level freeze** (phase-1 decision): the interpreter's `render_template` only **synthesizes** — failed tokens become empty strings in the returned text and report diagnostics; the **dispatch** side (`WidgetFactory::eval_binding_expr`) freezes the whole attribute to its original value as soon as any diagnostic appears, **never dispatching half-old text with holes**. Rather whole-string-old than showing the user a fragment — holed text reads directly as wrong data. Safety over the appearance of "other tokens still refreshing". The persistent gate pinning this granularity is
`template_eval_failure_freezes_the_whole_attribute` (criterion 5 only compares the two functions' **final values** and can't distinguish granularity).

Failure always "keeps the original value" rather than writing empty strings/0 into layout — this capability's sole failure-fallback principle, and why existing pages (attribute untouched on field-name typos) behave unchanged.

## 10. How values reach the screen: field-level minimal restore

After model fields change, callback finalization runs three stages (full tier table in
[widget_factory.md · §8](widget_factory.md); repo-level notes in `ReadMe.md` §6.12.4):

| Stage | Entry | Minimization criterion |
|---|---|---|
| ① Scalar binding replay | `apply_attr_bindings_min` | by **field-value snapshot**, pushes only fields that "actually changed"; unchanged fields' bindings skipped entirely |
| ② Layout re-flow | `apply_layout_bindings_gated` | reuses ①'s "did any layout-bound field change" as a front gate; no change ⇒ not even a DSL tree clone |
| ③ Row data restore | `sync_view_data` / `sync_view_data_for` | folded into Skip / Only / Full tiers by event tier + view **dirty set** |

Key points and boundaries:

- The first round has no snapshot ⇒ everything pushes once, so **minimal and full replay have strictly equal first-frame end states** (criterion 5's main gate).
  In the snapshot, "key absent" = never observed ⇒ must push; "key present with `None`" = the view lacks the field ⇒ also a valid observation.
- **Known semantic difference**: after external code directly `set_widget_attr`s over a bound attribute, if the bound field itself doesn't change again, the next callback round **won't** "correct it back" to the model value. What's saved is exactly that pure-waste dispatch; to force correction use
  `request_data_sync` / `update_region`, or let the page undergo a resize / hot-reload full tree rebuild — full replay remains only at these entries (the four `apply_attr_bindings` calls at view registration, window registration, `UpdateRegion`, `SyncViewData`, plus inline per-item replay inside full tree rebuilds).
- **Replay stands aside for a text box being edited under focus**: all three dispatch channels (the full `apply_attr_bindings`, the callback-finalising `apply_attr_bindings_min`, and the attribute restore after a full tree rebuild) share one `AttrReplayScope`;
  inside it `Input` / `TextArea` skip the `value` / `text` overwrite for a box that is **focused and was typed into since the last accepted push** (the caret is not thrown to the end either), so a stale model value can't wipe what the user just typed. Outside the scope everything still overwrites as before — an explicit app-side `set_widget_attr` remains the escape hatch for forced normalisation; the guard is permanently enabled (the old `HYGUI_INPUT_EDIT_GUARD` environment variable has been removed).
  In the reverse direction, a keystroke write-back (box → model) that yielded to the renderer is filed in a per-view pending table and **replayed unconditionally once** when the next callback owns the view lock, instead of waiting for another keystroke. App-facing semantics: [Input](input.md), "Three framework guarantees on binding write-back".
- `mark_dirty` (paired with ③) is a **restore throttle / gap-filler, not a reactive property system**: under-marking only means "no restore this round", over-marking only "one extra restore" — neither is a consistency contract, not equivalent to QML property-change notifications.
  Macro views already **auto-mark** collection fields dirty with the `(len, first-row key)` fingerprint (assignment = dirty),
  so this method degrades to optional: explicit dirty always unions with auto dirty, and only explicit marking can open the "no dirty fields ⇒ skip whole round" tier (auto dirty **never** produces skips).
- ③'s throttle entry is **lazy opt-in** + **fingerprint auto-promotion**: unless a macro view once called `mark_dirty` on a **collection field** (`Vec<T>` bound field), `dirty_fields()` only accepts the auto dirty set. I.e. just doing `self.rows = …` without registering still **keeps the screen in sync** (early versions silently stalled on the old row set here); the auto set upgrades to per-set restore only if **every data-bound field in the view is fingerprint-decidable** — any field outside the list (e.g. non-`Vec` data-channel fields) falls back to `None` ⇒ full, correctness over throttling.
- After high-frequency events (`Scroll` / `Wheel` / `MouseMove` / `MouseDrag` / `Input`) row data restore is **skipped** (decided; untouched this phase); but ①② run for all events.
- `await`ing these services in a callback = re-posting a message, **effective next frame**, no self-deadlock (`apply_attr_bindings_min` is the fourth entry requiring degradation).
- Readouts: with `HYGUI_PERF=1`, `perf|callback` splits `attr=` / `layout=` / `sync=` and
  `replay_calls=` / `replay_skipped=`; `HYGUI_SYNC_STRICT=1` reverts ③ to "low-frequency always full" (regression baseline).
- Comparison switches (for forensics; change cost, not end values): `HYGUI_REPLAY_STRICT=1` reverts ①② to the pre-rework **full** profile (paired with ③'s `HYGUI_SYNC_STRICT`); cross-running both profiles on the same exe quantifies the savings; the **strict equality of first-frame and per-round end states** across profiles is pinned by gate `strict_replay_stage_matches_min_replay_end_state`.

## 11. Phase-1 non-goals

`a.b` nested paths, `arr[0]` indexing, method calls, `parent.*` / by-id references, `if` / `for` statement blocks,
assignment-style two-way binding syntax, embedding JS / Rhai script engines, reactive property systems with property-change notifications,
unifying `$field` and `{{}}` scopes, designer-side expression highlight / completion / type checking.

> **Two items on this list are partially covered by the conditional-branch directive** (see [conditional_branch.md](conditional_branch.md)):
> ① "unify `$field` and `{{}}` scopes" — inside **Repeater row templates**, `if` / `else-if` / `else` can now evaluate visibility by **current row fields**
> (Phase 1), but List / Tree / Table's **virtualized rows** remain Phase 2, not bridged;
> ② "`if` / `for` statement blocks" — the sibling-exclusive `if` / `else-if` / `else` **visibility sugar** has shipped (folded into `hidden`),
> but **runtime block-level load/unload** (QML `Loader` semantics) is still not done.

> Expressions keep the three principles "one-way, pure function, view-fields-only"; later capabilities (`when:`, `Loader`
> conditional loading, virtualized conditionals) **must reuse the same evaluation outlet** — no second evaluator.
> The conditional-branch directive is exactly that iron rule's落地 sample: it reuses `eval_binding_expr` → `interp::eval`, adding no evaluator.

## 12. Designer side

- The lossless CST captures `{{...}}` as whole original text under `TokKind::Interp` (no inner tokenization), so
  `parse → serialize` round-trips expressions containing operators / quotes / commas / `%` byte-for-byte.
  Gate `d3_full_flow_roundtrip_is_lossless`'s sample list already includes `binding_expression.ui` and
  `conditional_branch.ui` (the latter's `if:` / `else-if:` / `else:` attribute keys round-trip byte-for-byte like `min-width`).
- The property panel renders expressions as ordinary text boxes under `AttrKind::Interp`; no new control shapes needed.

---

## See also

- [Conditional branch](conditional_branch.md) (`if` / `else-if` / `else` sibling-exclusive visibility folded into `hidden`)
- [Widget factory](widget_factory.md) (binding sync facade and finalization tier table)
- [Container](container.md) (`hidden`'s layout consumption semantics)
- Root `ReadMe.md`: §5.2 expression binding, §6.12.4 render yielding and re-posting
- Example: `huiyu-gui-example`'s `ac/binding_expression`
