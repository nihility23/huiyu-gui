# Visual states and implicit animations

## Overview

A "visual state" is declared once on a container; at runtime it automatically switches that
container's **own** properties as model fields change and declaratively **tweens** numeric / colour
properties. Adding an "implicit animation" means any ordinary write to that container's properties
(callback or binding) automatically carries the transition — no per-assignment animation code.

Three **non-visual structural tags** (following the [`Action`](action.md) precedent: removed at
build time, folded into `WidgetRegistry`):

```qml
VLayout {
    id: "card"
    width: 300px
    height: 80px
    background-color: #409EFF

    // 1. Named state: active while when is true; overrides are applied to the host (card) itself
    VisualState {
        name: "expanded"
        when: "{{expanded}}"
        height: 240px
        background-color: #67C23A
    }
    VisualState {
        name: "collapsed"
        when: "{{!expanded}}"
        height: 80px
    }

    // 2. State transition: tween height / background colour for 250ms between collapsed and expanded
    VisualStateTransition {
        from: "collapsed"
        to: "expanded"
        property: "height"
        duration: 250
        easing: "ease-in-out"
    }
    VisualStateTransition {
        property: "background-color"   # from/to default "*" = tween on any transition
        duration: 250
    }

    // 3. Implicit animation: any tweenable property written via set_widget_attr transitions (here: bg only)
    ImplicitAnimation {
        property: "background-color"
        duration: 200
        easing: "ease-out"
    }
}
```

- Data model: `huiyu-gui-core/src/app/state.rs` (`VisualStateDef`, `StateTransitionDef`,
  `ImplicitAnimDef`, `CollectedStates`).
- Build-time removal: `huiyu-gui-core/src/ui/widget_factory.rs` (`collect_state_declarations`,
  removed **in lockstep with `layout_results`**).
- Runtime re-evaluation: `huiyu-gui-core/src/component/widget/widget_trait.rs` (`reconcile_states`,
  `set_widget_attr` interception, `tick_loading_widgets` tween driving).
- Tween value model: `huiyu-gui-core/src/component/widget/property_animation.rs` (`TweenValue`,
  `parse_tween_value`, sharing `EasingCurve`).
- Single wiring point: `register_view_with_box` (removal **before** `build_widgets_recursive`,
  then `set_state_declarations`).
- Runnable demo: component sample library (`ac/all_components`) → "State machine / implicit
  animation" category.

> **Scope rule: host only.** Override blocks change only the properties of the container / view root
> that declares them; named descendant `target:` overlays are not supported. All three tags must be
> **direct children** of the host; placed at top level / directly under `Window` (no host to attach
> to), they are warned about and discarded.

---

## 1. `VisualState` syntax

| Attribute | Required | Semantics |
|-----------|----------|-----------|
| `name` | Yes | State name; referenced by `VisualStateTransition.from` / `.to` |
| `when` | No | Activation condition: `{{expression}}`, bare field name or boolean literal. Missing or failed evaluation ⇒ state inactive (base state) |
| any other attribute | No | **Override block** `(property = target value)`: applied to the host itself on entering this state. Values may be literals or contain `{{}}` (resolved at runtime through the single evaluator) |

- **Priority = declaration order**: with several states on one host, `reconcile_states` takes the
  **first whose `when` is true**; if all are false ⇒ base state.
- **`when` uses the same evaluator** (`WidgetFactory::eval_binding_expr` →
  `interp::render_template`); no second evaluator is introduced. Truthiness: empty string / `"false"`
  is false; numeric-convertible values use `!= 0`; other non-empty strings are true.
- Nodes are **removed from the component tree** in `collect_state_declarations`; no widget is built
  and they enter neither focus nor accessibility trees.

## 2. `VisualStateTransition` syntax

Declares that transitioning **from `from` state to `to` state** for `property` tweens that property
instead of assigning immediately.

| Attribute | Required | Semantics | Default |
|-----------|----------|-----------|---------|
| `from` | No | Source state name; `"*"` matches any source (including base) | `"*"` |
| `to` | No | Target state name; `"*"` matches any target | `"*"` |
| `property` | No | Target property; empty string matches **all** overridden properties in that transition | `""` (all) |
| `duration` | No | Tween duration in milliseconds | `300` |
| `easing` | No | Easing curve (same aliases as [PropertyAnimation](property_animation.md)) | `ease-in-out` |

The base state (all `when` false) participates in `from` / `to` matching as the **empty string**:
`from: "*"` or explicit `from: ""` matches "starting from base".

## 3. `ImplicitAnimation` syntax

An App.js `behavior`-style declaration: when the **host itself** writes a property through
`set_widget_attr`, a tween starts automatically with no per-write transition code.

| Attribute | Required | Semantics | Default |
|-----------|----------|-----------|---------|
| `property` | No | Target property; empty string matches **any** tweenable property written via `set_widget_attr` on the host | `""` (any) |
| `duration` | No | Tween duration in milliseconds | `200` |
| `easing` | No | Easing curve | `ease-in-out` |

> The interception point is the main `set_widget_attr` path: a match starts a tween and **does not
> write immediately**; unchanged values / non-tweenable properties / no declaration fall through to
> an immediate write. Binding replay and `set_widget_attr` in callbacks therefore naturally get
> implicit transitions.

## 4. Tween coverage (honest boundary)

| Category | Behaviour | Notes |
|----------|-----------|-------|
| **Numbers** (x/y/width/height and any numeric `set_attr`) | Tweened | linear `from+(to-from)*e`; unit suffixes stripped (`400px` ↔ `200px` interpolates) |
| **Colours** (`*-color` / `background`, `AttrKind::Color`) | Tweened | per-channel RGBA interpolation, formatted back as `#rrggbb` / `#rrggbbaa` |
| **Text content** (`text` and other strings) | Immediate | strings cannot interpolate ⇒ final value is the target; fade-like appearance comes from colour / background transitions |
| **opacity** | Tweened | wired through `AttrKind::Number`; the tick's `"opacity"` leg writes each frame into the render-layer opacity scope (`ALPHA_OWN` single source of truth), same for top-level and host-inner widgets |

Non-tweenable properties (parse failure / type mismatch) always fall back to immediate assignment,
never panic.

## 5. Runtime timing and the high-frequency gate

- **Re-evaluation entry**: inside `invoke_callback`, after callback-tail binding replay
  (`apply_callback_replay`), call `reconcile_states`. In steady state (no state change) zero pushes
  per round; only transitions write.
- **Tween driving**: `tick_loading_widgets` advances `active_tweens` every frame (first frame anchors
  the start, easing interpolates, `set_attr` writes directly + marks dirty + fixes `attr_value_memo`);
  completed tweens are removed. `has_animation_widgets` keeps the `LoadingTick` beat while
  `active_tweens` is non-empty.
- **Zero tweens at high frequency**: inside Scroll / Wheel / MouseMove / MouseDrag / Input callback
  rounds (`in_high_freq_round` = `callback_pump::is_high_frequency`), transitions and implicit
  animations **always assign immediately and start no tween**, avoiding a full `active_tweens` queue
  that would wreck frame rate. One criterion, reusing the existing high-frequency table.

## 6. V5 binding priority (state and `{{}}` competing for one property)

If an override property is **also** declared through a `{{}}` template binding, **the binding wins**:
`reconcile_states` emits one deduplicated warning (`warn_state_conflict_once`) and **skips** the
state override (no effect), avoiding two write paths pulling against each other. Remove the `{{}}`
binding for that property if it should be state-driven.

## 7. Three-way distinction: PropertyAnimation / BehaviorAnimation / visual_state

| Dimension | [PropertyAnimation](property_animation.md) | [BehaviorAnimation](behavior_animation.md) | **visual_state** |
|-----------|--------------------------------------------|--------------------------------------------|------------------|
| Trigger | timeline (`from`→`to`, once / looping) | per-frame polling of a **source widget**, mapping values to a **target widget** | named **state transition** / **write** to a host property |
| Target | another widget via `target: "<id>"` | cross-widget via `source` / `target` | **host only** (declaring container / view root) |
| Carrier | independent non-visual DSL widget (has `@finished`) | independent non-visual DSL widget (range mapping) | no independent visual widget; folded into `WidgetRegistry.active_tweens` |
| Coverage | x/y/w/h/opacity/3D/path | x/y/w/h/opacity | any number (including `opacity`) + colour (text immediate) |

In one sentence: PropertyAnimation is "time-driven one-shot tweening", BehaviorAnimation is "source
widget drives target widget in real time", and visual_state is "**a host switching and transitioning
itself according to named states**". They are complementary and can coexist.

## 8. Catalog and reserved tags

- All three tags are in `catalog::RESERVED_TAGS`: blocked by `is_builtin_tag → is_reserved_tag`, so
  custom components cannot take those names. Not creatable ⇒ no factory arm, not in `ATTRS` (gate 13
  verifies non-creatability).

## 9. Known boundaries and non-goals

- **Host only**: no named descendant `target:` overlays, no multi-state merging, no state inheritance.
- No `onEntry` / `onExit` script hooks; states are not persisted.
- Non-numeric / non-colour tweens (text content itself, image switching, etc.) always assign
  immediately.
- **Resize / hot reload**: declarations live with the view (`clear()` does not clear declaration
  fields), and `active_state` is retained to avoid duplicate pushes. After a full-tree rebuild, if
  the same state is still active, overrides are only re-applied on the next transition or write
  (known trade-off).
- No dependency on the property system / property-change notifications (boundary unchanged).

## 10. Implementation locations

- Data model: `huiyu-gui-core/src/app/state.rs` (`CollectedStates`, `VisualStateDef`,
  `StateTransitionDef`, `ImplicitAnimDef`, `matches`).
- Build-time removal: `huiyu-gui-core/src/ui/widget_factory.rs` (`collect_state_declarations`,
  `collect_states_walk`, `parse_visual_state`, `parse_state_transition`, `parse_implicit_anim`).
- Runtime: `huiyu-gui-core/src/component/widget/widget_trait.rs` (`reconcile_states`,
  `maybe_start_implicit_tween`, `push_tween`, `tween_endpoints`, `current_attr_str`, the V4
  `set_widget_attr` interception, `tick_loading_widgets` tween driving and `has_animation_widgets`
  beat gate).
- Wiring: `huiyu-gui-core/src/ui/widget_factory.rs` (`invoke_callback` takes the view lock plus a
  binding snapshot to call `reconcile_states`).
- Tween values: `huiyu-gui-core/src/component/widget/property_animation.rs` (`TweenValue`,
  `parse_tween_value`).
- Catalog: `huiyu-gui-core/src/catalog.rs` (`RESERVED_TAGS` plus the three tags).

---

## See also

- [PropertyAnimation](property_animation.md) / [BehaviorAnimation](behavior_animation.md) (see §7
  for the three-way distinction)
- [Binding expressions](binding_expression.md) (`when` and dynamic override values use the same
  evaluator)
- [Declarative actions](action.md) (same pattern of non-visual structural tags removed at build
  time)
- [Colour representation](color.md) (colour tween parsing / formatting rules)
