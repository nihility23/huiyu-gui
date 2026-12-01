# UI automation and in-process event injection

## Overview

huiyu-gui exposes public entry points for injecting already-wired event callbacks by component, for
post-login automated queries, unattended regression, headless tests and similar scenarios that need
to drive UI business chains. Injection and real mouse input ultimately share
`WidgetFactory::dispatch_event`, so handler routing, callback throttling, binding replay, data
write-back and repaint all use the same callback system. It **does not simulate the mechanical
process of mouse input**.

- Public facade: `huiyu_gui::core::common::global_api` (or
  `huiyu_gui_core::common::global_api` when depending directly on core).
- Addressing keys: the string `id:` declared in `.ui`, or the corresponding numeric `widget_id`
  within the same view.
- Routing key: `(widget_id, EventType)`; only hits when that widget actually registered a callback
  for the event.
- Typical use: trigger `@click` in-process without bringing the window to front or taking over the
  user's mouse.

> "Background / unattended" means not depending on a foreground window or the system input queue;
> it does **not** mean arbitrary worker threads may touch the UI directly. Call from the
> application's UI async context; cross-thread work should post back to the UI message / task system
> first.

---

## 1. Why not fake mouse messages with PostMessage

Windows-side A/B testing distinguished two system input paths:

| Method | Observed result | Automation boundary |
|--------|-----------------|---------------------|
| `PostMessageW(WM_MOUSEMOVE / WM_LBUTTONDOWN / WM_LBUTTONUP)` | did not trigger the framework's `@click` | the messages never entered the platform input path the framework actually consumes, so they cannot be a click-regression basis |
| `SendInput` | triggers a real click | requires the target window to be foreground, moves and takes over the user's mouse; unsuitable for parallel / unattended regression |

In-process injection therefore solves "**how to reliably drive an already-wired business
callback**", not "how to fake a complete OS mouse input". To verify coordinate hit testing, window
foregrounding, real pointer trajectories or system-level input, still use real input tools and
separate evidence — this entry point cannot replace them.

## 2. Public API

| Entry point | Signature | Purpose |
|-------------|-----------|---------|
| `widget_id_by_dsl_id` | `pub fn widget_id_by_dsl_id(view_id: ViewId, id: &str) -> Option<u64>` | translate a DSL string `id:` into the numeric id used for event routing within the specified view; `None` if not found |
| `trigger_widget_event` | `pub async fn trigger_widget_event(view_id: ViewId, widget_id: u64, event_type: EventType) -> bool` | construct a payload-free event by numeric id and dispatch it |
| `trigger_widget_event_by_id` | `pub async fn trigger_widget_event_by_id(view_id: ViewId, id: &str, event_type: EventType) -> bool` | address by DSL `id:` and dispatch; the preferred form for regression scripts |

`EventType` is re-exported by `global_api`, so no separate type import is needed. Both injection
entry points only look in the caller-specified `view_id`; they never steal a same-named id from
another Include instance in a different view.

### 2.1 Inject `@click` by DSL id

Declare a stable id on the target widget in `.ui` and wire the callback normally:

```qml
Button {
    id: "query_btn"
    text: "Query"
    @click: "on_query"
}
```

Drive it from the application:

```rust
use huiyu_gui::core::common::global_api;

let accepted = global_api::trigger_widget_event_by_id(
    view_id,
    "query_btn",
    global_api::EventType::Click,
)
.await;

if !accepted {
    tracing::warn!("Click for query_btn missed: check view_id, id and @click wiring");
}
```

This call does not first query coordinates, nor check whether the mouse lies inside the button's
rectangle; it directly pushes `Event::new(EventType::Click, widget_id)` into callback dispatch.

### 2.2 Reusing a numeric id

When injecting several event types at the same widget, translate once:

```rust
use huiyu_gui::core::common::global_api;
use huiyu_gui::core::event::EventType;

if let Some(widget_id) = global_api::widget_id_by_dsl_id(view_id, "query_btn") {
    let accepted = global_api::trigger_widget_event(
        view_id,
        widget_id,
        EventType::Click,
    )
    .await;
    tracing::debug!(accepted, "in-process Click dispatch result");
}
```

A numeric id is reusable only within the **same view and before the component is rebuilt**. After
view navigation, hot reload, partial refresh or whole-tree rebuild the old id may be stale; query by
DSL id again or call `trigger_widget_event_by_id` directly. Never cache ids across views or
lifecycles.

## 3. Return value: accepted, not completed

The `bool` from both `trigger_*` entry points means "**whether it hit and was accepted by the
callback dispatch chain**":

- `false`: the view does not exist, the DSL id is currently not found, or the widget has no callback
  registered for that event type; no business handler runs.
- `true`: a handler was found and handed to the callback scheduling chain; it does **not** mean the
  handler finished, the business request succeeded, the target window opened, or the next frame was
  drawn.

When the platform runtime provides `TaskOps`, callbacks enter a **per-view FIFO, single-in-flight**
scheduling queue and `trigger_*().await` may return after enqueueing. Events in the same view run in
arrival order; there is no serialisation barrier between views. Headless core tests without
`TaskOps` run the dispatch entry in place with `await`, so do not extrapolate that test timing into
a real application completion guarantee.

Therefore automation scripts must not disguise "accepted" as "completed" with a fixed `sleep`.
Later steps should wait for and verify business-observable conditions such as target handler logs,
model fields, API responses, target view registration or render results; API failures and stale UI
must be evidenced separately.

## 4. What injection does not do

In-process injection covers only the callback dispatch segment and explicitly **does not**:

1. perform coordinate, visibility, window-foreground or real mouse-movement hit testing;
2. automatically continue bubbling up the ancestor chain;
3. first switch component interaction state: `Button` does not go through `pressed`, `CheckBox` /
   `Switch` do not toggle their checked state;
4. populate `event.value`, `old_value`, `item_index`, `item_data` or `item_data_any`;
5. prove that the real mouse path, focus path, keyboard path or system input path works.

So "injected `@click` succeeded" proves the handler and its downstream business chain were driven,
but does **not** alone prove the button is clickable on screen, layout coordinates are correct or
component visual state is correct. Those dimensions still need screenshots, geometry queries or real
input regression.

## 5. When the event needs a payload

`trigger_widget_event*` are convenience entries with an empty payload. When a callback depends on a
selected value or item index, construct an `Event` explicitly and go through the same public
`WidgetFactory::dispatch_event`:

```rust
use huiyu_gui::core::event::{Event, EventType};
use huiyu_gui::core::ui::WidgetFactory;

let event = Event::new(EventType::Change, widget_id)
    .with_value("doctor07")
    .with_item_index(2);
let accepted = WidgetFactory::dispatch_event(view_id, event).await;
```

The payload must be supplied truthfully by the test or business caller; the framework will not
infer "which item the user clicked" from an empty payload. This entry point likewise only dispatches
callbacks, does not add coordinate hit testing, bubbling or component state switching, and its return
value still means "accepted".

## 6. Coordinating with geometry and render evidence

In-process injection and geometry / render evidence answer different questions and should be
combined:

- For Table cell positions use `global_api::table_cell_rect`, `table_column_widths`,
  `table_row_y`; for custom cell drawing look for `Table::render_cell_child called` and for default
  text cells `Table::render_cell_text called`, see
  [Table · cell geometry queries and render logs](table.md).
- For ordinary static widgets, check render logs such as `Label::render called` /
  `Button::render called` for position and actual text.
- With multiple windows / views, align the injection target using the log prefix
  `view=<id> window=<id>` so a same-named id in another view or another window's picture is not
  mistaken for evidence.

Full acceptance should record at least: (1) whether injection was accepted; (2) whether the handler /
API completed; (3) whether the model and render reached the expected state; (4) if real operability
is required, add real input and screenshot evidence.

## 7. Standing regression test

Focus gate:

```powershell
cargo test -p huiyu-gui-core trigger_event_by_dsl_id_injects_without_the_input_queue -- --nocapture
```

The test covers:

- both public facades (DSL id and numeric id) enter the same dispatch chain;
- wired `Click` / `Change` hit the corresponding handlers;
- a missing id, missing view, or a widget without that event wired returns "missed" and calls no
  callback;
- the whole flow does not depend on the system input queue.

It does not claim to cover real mouse hit testing, bubbling, component `pressed` / checked state,
custom event payloads or completion timing after platform async enqueueing — those are precisely the
boundaries retained above.

---

## See also

- [WidgetFactory](widget_factory.md)
- [Table](table.md)
- [Binding expressions](binding_expression.md)
- [Background tasks](background_task.md)
