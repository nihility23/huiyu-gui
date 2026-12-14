# Custom components

> New tags can enter the DSL without adding a case to the core factory's `match` arm. The two
> channels mirror QML's two approaches to custom components. APIs are defined by
> `huiyu-gui-core/src/ui/component_registry.rs`, `huiyu-gui-core/src/ui/custom_widget.rs` and
> `huiyu-gui-core/src/catalog.rs`. Complete example:
> `huiyu-gui-example/assets/ui/ac/custom_component.ui` plus
> `huiyu-gui-example/src/view/custom_component.rs` (Launcher → "Custom component" card).

## Overview

| | Channel A · declarative DSL | Channel B · source-implemented |
|---|---|---|
| Mirrors | QML "write a MyThing.qml" | QML "register a QML_ELEMENT from C++" |
| Definition | top-level `Component { name: "X" ... }` block in `.ui` | Rust `impl Widget + CustomWidget` plus a factory function |
| Mechanism | extracted / registered at parse time → **expanded before layout** into a built-in subtree clone | factory `create_widget_inner`'s `_` branch hits the registry |
| render / layout / events | all handled by **built-in components inside the template**, zero new code | widget's own `render` / `set_attr`, fully hand-written |
| same-name priority | built-in > **A template** > B factory | see "Conflict rules" |

## Channel A: DSL `Component { }` templates

### Definition and usage

```dsl
# Top-level definition block: extracted / registered at parse time, not laid out itself
# (definition and use may be in any order and in the same file)
Component {
    name: "ScoreCard"     # registration name = tag at use site (required; if it matches a built-in tag/alias the whole block is ignored with a warning)
    title: "Total"        # everything below is "formal parameter + default value" (declaring means default)
    score: 0
    accent: #409EFF

    VLayout {             # body = an ordinary built-in component subtree
        width: match_parent
        height: wrap_content
        space: 6px
        padding: 14px
        Label { text: {{title}} font-size: 15px color: #1f2329 }
        Label { text: {{score}} font-size: 26px color: {{accent}} }
        Button { text: "Hover" :hover { background-color: {{accent}} } }   # params are replaced in pseudo-class blocks too
    }
}

# Use site: write it as a tag; attributes are actual arguments
ScoreCard { width: 240px title: "Dynamic score" score: {{score}} accent: #E6A23C }
ScoreCard { width: 240px }                     # all defaults
```

### Declaring parameters

- **Declaration**: at the definition block's top level, every attribute except the `name` meta key
  is "parameter name + default value" (D4: declaring means default). Kebab-case is recommended
  (for example `max-score`). Defaults support all literal forms: string, number (with unit), colour
  and boolean.
- **Passing**: assigning the same key at the use site is the actual argument, in two forms — a
  literal (deterministic replacement) or `{{view_field}}` (runtime binding; only **whole-value
  interpolation** passes through, and that slot inside the template continues to be driven by the
  View).
- **Consumption**: write `{{param_name}}` anywhere in the body — ordinary attributes, pseudo-class
  blocks (`:hover` / `:clicked` / `:pressed` / `:active`) and backtick template strings (token-wise
  text replacement; when the argument is a runtime binding the slot is preserved).
- **Two-level lookup**: `{{x}}` first checks the parameter table — a hit means literal replacement at
  expansion time; a miss is preserved and falls back to a host View field at runtime. Both slot
  kinds can mix in one attribute:

```dsl
Component {
    name: "StatBox"  label: "Total"  accent: #409EFF
    Label { text: `{{label}}: {{score}}` color: {{accent}} }   # label=parameter, score=host View field
}
```

### Callback (`@event`) declaration

The fully declarative channel has no QML `signal` (named events with payloads emitted outward):
callbacks are uniformly "handler name string → host View `#[callback]` method", with event names
limited to the valid `EventType::from_str` set (`click` / `change` / `input` / `focus` / `blur` /
`keydown` / ...). Three wiring styles can be combined:

1. **Wired inside the template body** (internal behaviour, invisible outside): write
   `@event: "handler"` on a built-in element in the definition body. After expansion the attribute
   lands on an internal node with a freshly assigned id; binding collection registers it in the
   context of the **View containing the use site**, so every View using the component must have that
   `#[callback]` method. Multiple instances of one template all route to the same handler name and
   the callback cannot distinguish instances (internal ids are not exposed).
2. **Callback parameter** (recommended, mirrors QML `onClicked` assignment): make the handler name a
   parameter — declare `onTap: ""`, write `Button { @click: {{onTap}} }` in the body, and at the use
   site `MyThing { onTap: "score_up" }`. `@`-prefixed attributes participate in parameter
   replacement like ordinary attributes. Instances that do not pass it get the default empty string,
   which matches no `#[callback]` method and naturally acts as an optional callback.
3. **Use-site component-level wiring**: write `@click: "handler"` directly on the tag — `@event`
   is a non-parameter attribute and is **passed through and inserted back on the instance root**,
   equivalent to writing it on that root element: an interactive root (such as Button) makes the
   whole component clickable; a layout container root follows its own event semantics.

```dsl
Component {
    name: "ScoreCard"
    title: "Total"  score: 0  onTap: ""          # onTap = callback parameter, optional by default
    VLayout {
        Label { text: {{title}} }
        Button { text: "View" @click: {{onTap}} }   # parameter slot receives a handler name
    }
}
ScoreCard { title: "A" onTap: "open_detail" }       # instance 1 → View's open_detail
ScoreCard { title: "B" }                            # instance 2 → unwired, clicking "View" has no effect
```

Value write-back does not go through callbacks — runtime data flow is handled by `{{}}` bindings
(View field → parameter argument pass-through); imperative access uses the use-site `id` plus
`with_widget_by_id` (the external contract is the `id` written at the use site, not template-internal
ids).

### Expansion semantics (`expand_custom_components`, must run before `locate()`)

- **Clone and inline**: the use site is replaced by a clone of the definition body with parameters
  `{{slot}}` replaced in place by arguments — the product is an ordinary built-in subtree, so
  layout / events / bindings / incremental render / `update_region` partial rebuild all recognise it
  with **zero changes**.
- **Two-level parameter lookup**: a whole-attribute `{{k}}` hitting the parameter table is replaced
  literally; a miss is preserved for runtime View field binding.
- **Runtime binding pass-through**: when the argument itself is `{{field}}` (for example
  `score: {{score}}`), it passes back as an Interpolation and the template's slot continues to be
  driven by the View. The ±10 buttons in the demo work through this.
  Boundary: pass-through holds only for **whole-value interpolation**; slots inside backtick mixed
  strings (`` `Total {{score}} points` ``) with a runtime binding argument stay as `{{score}}` and
  are looked up at runtime **by slot name** — keep slot names equal to View field names.
- **Pass-through attributes**: non-parameter attributes at the use site (`id` / `width` / `height` /
  `@click`, etc.) are inserted back on the instance root, so instances inherit the size and events
  written there; keys matching parameters are consumed as parameters.
- **Multi-root bodies**: when the definition body has ≥ 2 top-level children, a `VLayout` wrapper is
  added automatically (default `match_parent`, overridable via pass-through); an empty body makes
  the use site drop the node with a warning.
- **Nested composition**: templates may use other custom tags (including indirect self-reference),
  expanded recursively with a 64-level depth guard (warning and stop beyond it).
- **ID reassignment**: each instantiation assigns **fresh process-wide ids** to the entire instance
  subtree (`Component::assign_new_ids`), so two expansions' id sets are disjoint. The external
  contract is the **use-site `id`** (passed through to the instance root); template-internal ids are
  not exposed.

### Explicit Rust registration (phase-two entry for cross-file reuse, API already present)

```rust
use huiyu_gui::core::ui::component_registry::{register_component_def, ComponentDef};
register_component_def(ComponentDef {
    name: "ScoreCard".into(),
    template: /* parsed Component */,
    params: /* parameter default table */,
});
```

## Channel B: Rust source components + factory registration

### Minimal implementation (mandatory surface = seven `Widget` methods; example `GaugeWidget`)

```rust
use huiyu_gui::core::component::widget::widget_trait::{Widget, widget_common_attr};
use huiyu_gui::core::ui::custom_widget::{CustomWidget, CustomWidgetFactory};

pub struct GaugeWidget { /* x,y,w,h,value,max,color (dsl_id optional, see below) */ }

impl Widget for GaugeWidget {
    fn render(&self, render: &mut dyn Render) { /* self-draw: Rectangle/Text + DrawAttr */ }
    fn set_position(&mut self, x: f32, y: f32) { /*..*/ }
    fn set_size(&mut self, width: f32, height: f32) { /*..*/ }
    fn get_position(&self) -> (f32, f32) { /*..*/ }
    fn get_size(&self) -> (f32, f32) { /*..*/ }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    // Optional overrides:
    fn set_attr(&mut self, name: &str, value: &str) {
        // runtime {{}} binding replay entry: the framework pushes a string value by attribute name
        match name {
            "value" => self.value = parse(value),
            _ => widget_common_attr(self, name, value),   // common width/height geometry fallback
        }
    }
    fn dsl_id(&self) -> &str { &self.dsl }               // optional: only for self-description / legacy paths; id lookup does not depend on it
    fn set_dsl_id(&mut self, id: &str) { self.dsl = id.into(); }
}

impl CustomWidget for GaugeWidget {}   // marker trait: no required methods, layered on Widget
```

### Factory and registration (at application `configure()`, before the startup page is parsed)

```rust
fn gauge_factory(c: &Component, layout: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
    // Read "static attribute" initial values (B3 helper, returns Option, None when absent):
    let mut g = GaugeWidget::default();
    // Geometry must be applied by the factory from layout (the framework shell does not do it):
    // otherwise the widget sits at (0,0) with zero size and is invisible in a real window.
    g.set_position(layout.x, layout.y);
    g.set_size(layout.width, layout.height);
    g.value = get_attr_float(c, "value").unwrap_or(0.0);
    g.max   = get_attr_float(c, "max").unwrap_or(100.0);
    if let Some(col) = get_attr_color(c, "color") { g.bar_color = col; }
    Some(Box::new(g))            // returning None = skip this instance (debug log, node skipped)
}

describe_custom_widget("Gauge", &["value", "max", "color"]);   // attribute metadata → designer catalog (optional, recommended)
register_custom_widget("Gauge", gauge_factory);                // register; same-name override returns true and warns
```

- Factory signature `fn(&Component, &LayoutResult, f32) -> Option<Box<dyn CustomWidget>>`; through
  trait upcasting it enters the `WidgetPtr` pipeline in the same shape as built-in components.
- **Geometry is not free**: `create_widget` only handles `hidden` and `set_dsl_id`; it does **not**
  call `set_position` / `set_size`. Built-in arms consume `layout` in their own constructors, and
  channel-B factories must do the same (pinned by a headless gate).
- **Shell semantics apply for free** (unified in `create_widget`, before / after the `_` branch):
  `hidden: true` skips the whole subtree; the use-site `id` is written back through `set_dsl_id`.
  Id lookup in the main registry is handled by the build-time
  `WidgetRegistry::register_dsl_id` index (any tag with `id:` can be hit); host-internal widgets
  (ScrollView content / Tab pages / Splitter panels / Dialog, Drawer, FloatLayout content) are
  handled by the host's own template `id:` details (`Widget::inner_dsl_entries`). Therefore
  `dsl_id` / `set_dsl_id` are **optional** overrides: **where the component lives and whether those
  methods are implemented do not affect id lookup** — they only serve `dsl_id()` self-description
  and legacy path compatibility.
- Attribute helper set: `get_attr_string` / `get_attr_float` / `get_attr_bool` / `get_attr_color` /
  `get_attr_color_style` / `get_attr_url` (re-exported by `core::ui::custom_widget`).
- **Callbacks and pseudo-classes (B4①/B4③, delivered)**: after a component overrides the
  `is_interactive()` capability bit and the three generic hooks `on_mouse_press` /
  `on_mouse_release` / `on_mouse_hover`, its own `@click: "handler"` written in `.ui` is dispatched
  by the registry with this component's id back to the View callback (dispatch on press, always
  consumes and returns `true`; inside a ScrollView the container forwards the hit). Pseudo-class
  colours for `:hover` / `:pressed` are read by the factory via
  `get_pseudo_color(component, "hover", "background-color")`; the framework provides no generic
  fallback and returns `None` when undeclared. See the `GaugeWidget` example (example gates 11-13).

### Per-frame self-drawn animation: `wants_tick` + `tick`

The only legitimate channel for a channel-B component to get a ~30fps beat (without changing any
core `match` arm or starting its own timer):

```rust
// Live example `WaterRippleWidget` (water-ripple progress ball): returning true from tick auto-marks dirty
fn wants_tick(&self) -> bool { self.wave_speed.abs() > f32::EPSILON }
fn tick(&mut self, now_ms: u64) -> bool {
    if self.wave_speed.abs() <= f32::EPSILON { return false; }
    let prev = std::mem::replace(&mut self.last_ms, now_ms);
    if prev == 0 { return true; }                       // first frame only records the baseline
    let dt = now_ms.saturating_sub(prev) as f32 / 1000.0;
    self.phase = (self.phase + dt * self.wave_speed).rem_euclid(std::f32::consts::TAU);
    true                                                 // state changed → dirty → repaint this frame
}
```

Three easy-to-miss semantics: (1) `wants_tick` is asked **only once when the component enters the
registry**, so a static initial value must be non-zero and `tick` itself decides when to short-circuit
(changing speed from 0 back to non-zero at runtime does **not** re-register); (2) `tick` is driven by
the framework's `LoadingTick` (~30fps), with the Web idle-keep-alive flag folded into the same
decision; (3) `now_ms` is a real millisecond timestamp, so compute deltas from time differences and
dropped frames do not distort motion.

## Conflict rules and warnings

- **Built-in tags / aliases cannot be overridden**: an A definition name or B registration name
  matching a catalog built-in primary name or alias is rejected with a warning (built-ins win; for
  reskinning use Theme).
- **A/B same name**: both may register, but pre-layout expansion runs before the factory lookup, so
  the B factory is **unreachable** (warning at registration).
- **Unknown tag**: when neither channel matches, warn once on first use (dedup by name, skip
  `Component` reserved words), suggesting spelling / top-level definition block / factory
  registration checks; the node is skipped, no panic.

## Catalog directory (C1 second source)

Custom components enter designer catalog data without static table registration:

```rust
use huiyu_gui::core::catalog::{entry, custom_entries, total_registered_count};

entry("ScoreCard");        // Some(CatalogEntry { source: DslTemplate, attrs: sorted parameter names })
entry("Gauge");            // Some(CatalogEntry { source: CustomWidget, attrs: describe-declared; empty if undeclared })
custom_entries();          // A ∪ B in full (same name yields only A, sorted by primary name)
total_registered_count();  // built-in static + registry; registered_count() keeps the built-in view
```

## Limits and follow-ups

- Cross-file cascading loading (`X.ui` defines, `Y.ui` uses) is phase two; currently only the **same
  parse unit** is scanned and registered.
- See the boundary above for slotted runtime-binding arguments inside mixed template strings.
- Custom `signal` (QML-style named events with payloads emitted from a template) is **not in this
  phase**; callbacks have only the "handler name string" contract (three wiring styles above), value
  write-back uses `{{}}` bindings and imperative access uses the use-site `id` +
  `with_widget_by_id` (that `id` is registered in the main index and is hittable inside containers
  too, with `T` being the instance type).
- Designer toolbox / property-panel consumption of `custom_entries()` is C2.

## Examples

- Launcher → "Custom component" page (`custom_component.ui`): two `ScoreCard` instances through
  channel A (one with a runtime binding argument, one all defaults) and two `Gauge` instances through
  channel B (one with `value: {{score}}` binding replay, one static self-read) on one screen; ±10
  buttons drive both sides.
- **Channel B second example `WaterRipple`** (water-ripple progress ball), third column of the same
  page: round / square variants, attribute names matching the designer property panel's nine fields
  (`progress` / `shape` / `wave-density` / `background-color` / `water-height` / `border-width` /
  `font-color` / `border-color` / `unfilled-color`, plus `font-size` / `wave-speed` / `wave-phase` /
  `text`). It overrides `tick` for continuous water motion and verifies factory-read initial values
  plus `set_attr` replay of numeric / enum / colour bindings. `Render` only clips rectangles, so the
  water surface inside a circle is built by per-column analytic intersection into fill bands
  (`wave_band_points`).
- Headless gates: `ui::component_registry` in `huiyu-gui-core` (14 tests, including callback
  parameter replacement and use-site `@event` pass-through), `ui::custom_widget` (6 tests,
  including `tick` hooks driven by the registry), `catalog` (3 tests); `view::custom_component` in
  `huiyu-gui-example` (13 tests, including "factory must apply layout geometry" and default colour
  alignment with the reference panel).
- Real-device evidence (`tools/drive.ps1` screenshots; historical script, not present in the repo): the ripple ball is in place, rises / falls
  with `score`, and shape / wave toggle buttons work; after turning waves off, a forced full redraw
  (minimise → restore) leaves the ball area pixel-identical (channel B draws correctly under both
  full and dirty render paths).
