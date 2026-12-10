# Application: App and Window Management

## Overview

`Application` is huiyu-gui's **application singleton**, responsible for app-level control such as the event loop, window collection, theme, navigation, redraw, and notifications.
It hosts the `tokio` runtime + `winit` event loop: `exec()` builds the `EventLoop`, starts the async UI message loop, and registers notification / loading timers.

- Definition: `pub struct Application` in [`huiyu-gui-core/src/app/app.rs`](../../../huiyu-gui-core/src/app/app.rs)
- Import: `use huiyu_gui_core::app::app::Application;` with the public facade `use huiyu_gui_core::common::global_api;`
- Singleton: `Application::new()` creates it on first call; external code obtains the singleton via `global_api::get_instance()` (`Application::get_instance` has been demoted to `pub(crate)` for internal core use only). Instance methods live on `&self` / `&mut self`, i.e. `global_api::get_instance().xxx()`; static methods (window queries, notifications) are also invoked through the `global_api` facade.

```rust
let app = Application::new();
app.set_start_view("ac/launcher");
app.run();   // blocks until all windows close
```

---

## 1. Singleton and Lifecycle

| Method | Signature | Description |
|------|------|------|
| `new` | `pub fn new() -> &'static mut Self` | Creates or obtains the app singleton (`Once` guarantees single initialization). |
| `get_instance` | `pub(crate) fn get_instance() -> &'static mut Self` | Gets the initialized singleton (must be called after `new()`). Externally use `global_api::get_instance()` (same signature). |
| `exec` | `pub fn exec(&'static mut self)` | Starts the event loop and **blocks** until all windows close. Internally builds the `EventLoop`, starts the UI message loop and timers. |
| `run` | `pub fn run(&'static mut self)` | Semantic entry point; internally calls `exec()`. |

## 2. Configuration (must be called before `run()`)

| Method | Signature | Description |
|------|------|------|
| `set_start_view` | `pub fn set_start_view(&mut self, ui_name: &str)` | Sets the startup view (`.ui` name; extension may be omitted). |
| `start_guarded` | `pub fn start_guarded(&mut self, main_ui: &str, guard_ui: &str)` | Bootstrap with a guard modal: main view builds first, `guard_ui` auto-floats as a modal overlay. See §2.3. |
| `set_theme` | `pub fn set_theme(&mut self, theme: Theme)` | Sets the global theme instance. |
| `set_theme_type` | `pub fn set_theme_type(&mut self, theme_type: ThemeType)` | Sets the theme by preset type. |

### 2.1 Two Name Axes of a View: `view_name` and `ui_name`

Every runtime view (`ViewInfo`) carries two names; **only one axis is addressable**:

| Axis | Content | Purpose |
|----|------|------|
| `ui_name` | The source `.ui` path, **without the `.ui` suffix** (e.g. `ui/login`) | The sole addressing key: `navigate_to_view`, the persistent-layer retain lists (`retain_persistent_on` / `exclude_persistent_on` and their `*_on_window` variants), and by-name overlay / form APIs |
| `view_name` | Display name: `Window` roots take `title`; non-`Window` roots take the `.ui` name | Logs / debugging / title display; **not** used for by-name addressing |

The startup window's content view must also register its `ui_name` by `.ui` path. Previously, all platforms wrote the **window title** into both axes when creating windows, so the startup page was the only screen where "a correctly written list had no effect" — apps had to stuff the title string into the list as a workaround (e.g. `exclude_persistent_on(&["ui/login", "心电信息管理系统"])`). Now `WindowDefinition` carries the source `.ui` name (produced by `locate_multi_window` and stamped by each platform's `load_ui`, because "which file it came from" is not DSL content), and window creation uniformly reads it via `WindowDefinition::view_ui_name()`:

```rust
// Startup page login.ui (root is Window, title: "心电信息管理系统") — only the `.ui` name is needed now
WidgetFactory::exclude_persistent_on(&["ui/login"]);
```

| Usage | Before | After |
|------|----------|----------|
| List contains `"ui/login"` | Startup page **not matched** (title was registered) | Matched |
| List contains the title `"心电信息管理系统"` | Matched | **Not matched** (title is no longer the addressing key) |
| Change `title` in the `.ui` | The list silently breaks | No effect |
| Call sites without a source `.ui` name | — | `view_ui_name()` falls back to `title`; behavior identical to before (zero regression) |

Boundary notes:

- The `.ui` name is the registration name of the `#[view("x.ui")]` macro (the macro already strips the `.ui` suffix); **the framework does not normalize suffixes** — an extra `.ui` in the list simply fails to match.
- In one `.ui` with multiple `Window` roots (yielding several window definitions at once), every definition is stamped with the same source name ⇒ their startup views share that `ui_name`; use separate `.ui` files to distinguish them.
- Views created by in-place navigation (`navigate_to_view_in_place`) were always registered by `.ui` name, consistent with this section; the change only fixed the startup path deviation.

> For persistent-layer (Rail) gating semantics see [WidgetFactory: Views and Component Factory](widget_factory.md); the gating chain is
> `WidgetFactory::view_ui_name(view_id)` → `is_persistent_retained_for_view(window, view_id)`.
> Regression tests: `tree::locate::tests::window_definition_ui_name_prefers_source_over_title` in `huiyu-gui-ui` (producer side: stamping/fallback),
> `ui::persistent_layer::tests::startup_view_gate_addresses_content_by_source_ui_name` in `huiyu-gui-core` (consumer side: list matches the startup page by `.ui` path).

### 2.2 Page-Declared Persistent-Layer Switch: Two → Three → Four → Data-Driven Gating Layers

§2.1 pinned down "what to write in the list so it matches", but not "who writes the list". Once registered, the persistent layer **overlays every window and every screen by default**; turning it off has exactly four gates, corresponding to the four short-circuit layers inside `ui::persistent_layer::is_retained_for(window, content_ui_name)` (the first matching layer wins):

| Layer | Entry | Scope | When to use |
|----|------|--------|--------|
| ⓪ Runtime per-page visibility | `global_api::set_persistent_visible(window, view_id, visible).await`; the same layer has a second writer, the DSL binding `rail-visible: {{expression}}` (see below) | Single runtime window × single content screen | **The only "call and it takes effect immediately" gate**: collapse/expand the rail imperatively in a callback, with content inset re-layout + full redraw (clearing ghost pixels) done on the spot; read the current value via `global_api::is_persistent_retained_for_view` |
| ① Window-level | `WidgetFactory::set_persistent_retained_for_window(window, bool)`, `retain/exclude_persistent_on_window` | Single runtime window | Whole popup / preview windows without the rail (requires holding a window_id); **registration-based**, effective on the next navigation / resize |
| ② Screen-level DSL | The content `.ui` root declares `persistent-layer: none` (alias `dialog: true`) | Every window where this `.ui` serves as content | **Static-first choice**: dialog pages self-declare "no top bar", no window_id needed |
| ③ Process-level list | `WidgetFactory::retain_persistent_on` / `exclude_persistent_on` | All windows in the process | Batch control of many pages; **exact match on the `.ui` name without suffix**, missing entries fail silently |

```rust
// "Collapse / expand side navigation" button: effective immediately in the callback,
// no navigation or resize needed.
#[callback]
async fn nav_toggle_rail(&mut self, _event: &Event) {
    let w = huiyu_gui_core::common::global_api::get_current_window_id();
    let shown = huiyu_gui_core::common::global_api::is_persistent_retained_for_view(w, self.view_id);
    huiyu_gui_core::common::global_api::set_persistent_visible(w, self.view_id, !shown).await;
}
```

Layer ⓪ overrides are registered **by the content screen's `ui_name`** and persist per window: navigating back to the page keeps the collapsed state; hand control back to layers ①②③ via `persistent_layer::clear_runtime_visible`. When a window is destroyed, the framework reclaims the override automatically with the window (`destroy_window`).
The hidden state means exactly the same as "no rail on this window": empty anchor set ⇒ content reclaims the full window, the rail stops consuming mouse events, interception-style hit tests no longer swallow clicks — all three gating entries short-circuit together.

Layer ⓪ has **two writers** sharing the same "re-layout + full redraw" landing path; they differ only in where the value comes from:

| Writer | Value source | When to use |
|---|---|---|
| `set_persistent_visible` | Business-supplied argument | **Imperative** intent such as collapse/expand buttons |
| DSL binding `rail-visible: {{expression}}` | Current value of a model field | **Data-driven** criteria such as "show the rail only when data exists" |

The binding side needs no business code: the inset re-layout on every navigation / resize and the end of every callback round each re-evaluate once; an override is registered and applied only on a **value flip**. Same-value evaluations are idempotent and never trigger a redundant whole-tree rebuild. For syntax, `Vec` row-count bypass, truth tiers, and the "evaluation failure freezes the gate" boundary, see
[Container: Persistent-Layer Visibility Binding](container.md) (gate tests: `ui::widget_factory::rail_visible_tests`,
`ui::persistent_layer::tests::rail_visible_binding_declaration_roundtrip_reclaims_runtime_override`).
When both coexist, **the last writer wins**; a binding whose value did not flip never steals control (it will not push back a manually collapsed state).

```rust
// Before (only the app-assembly-time list was available; one missed page silently gained a top bar)
WidgetFactory::exclude_persistent_on(&["ui/apply_case", "ui/history_case"]);
// Now: delete those lines; instead, in `ui/apply_case.ui` / `ui/history_case.ui`, declare on the `Window` root:
//     persistent-layer: none
```

Implementation deviation register: the original plan required "the framework writing `WINDOW_RETENTION` for the window at creation time", but there are 7 window-creation entries across the four platforms, all requiring a window_id (Web does not even have a real window_id). After verifying **all gating sites converge on `is_retained_for`**, the design became a new layer keyed by the content `.ui` name — the DSL declaration table `DSL_RETENTION`:

- There is a single reporting point — [`parse_cache::parse_layout_cached`](../../../huiyu-gui-core/src/ui/parse_cache.rs) is the only place in the repo holding both the "source `ui_name`" and the "parsed DSL tree" (all four platforms' `load_ui`, `navigate_to_view`, and hot reload go through it), and **both the parse branch and the cache-hit branch report**; hence zero per-platform changes.
- Semantic difference: the declaration follows the **page**, not the **window** — the same dialog `.ui` behaves identically no matter how many times `navigate_to_view` opens a new window. For per-window fine control, use layer ① (which overrides the DSL).
- "Newly created top-level windows do not overlay by default": **not implemented**. That would flip the default from "always overlay" to "never overlay", forcing every page to opt back in and instantly changing existing projects and the rail demos in the showcase center. This change only adds one more specific off-gate; the default behavior is bit-for-bit unchanged.
- Parse tri-state (`WindowConfig::persistent_layer: Option<bool>`): `None` = undeclared ⇒ exactly the same as before; existing `.ui` files hit the new layer without changing a line (zero-regression guard). Illegal values are deduplicated with a `warn` and treated as undeclared.

> For DSL syntax, the value vocabulary, and full boundaries see [Container: Window Persistent-Layer Switch](container.md).
> Regression tests: `tree::locate::tests::window_config_parses_persistent_layer_switch` in `huiyu-gui-ui` (parse side),
> `ui::persistent_layer::tests::dsl_persistent_layer_switch_beats_process_list` in `huiyu-gui-core` (priority and reporting chain).

### 2.3 Bootstrap with a Guard Modal: `start_guarded`

Login-free meeting lobbies, first-run terms of service, license pop-ups — scenarios where "the user must confirm once before reaching the main UI". Previously the two options were unsatisfying: swap the main view out with `set_start_view` for the guard page then `navigate_to_view` into the main view (the main window's lifecycle then hangs off the guard page, and ✕-closing the guard leaves nothing to return to); or manually call `open_modal_view` from `on_render` (first frame flickers, depends on the current window already being registered). advice.md §5.1 collapses this common pairing into a **facade API**:

```rust
// Bootstrap as "main view + guard layer": main view builds first, guard_ui auto-floats as a modal.
app.start_guarded("ui/meeting/room", "ui/meeting/lobby");
app.run();
```

**Semantics**:
- `main_ui` is the startup view (equivalent to `set_start_view`); the framework creates / registers / renders it through the normal flow;
- `guard_ui` is the guard view; **its DSL root must declare `Window { modal: true }`** — that path hits the highest-priority branch in `decide_modal` (see the §3.1 table), otherwise it degrades to a plain navigation;
- The main view **must implement `on_modal_result`** (see the parent-view callback example in §3.1): `event.text()` is the result string carried back from `guard_ui`; business decides `navigate_to_view` to swap screens / do nothing and stay on the main view / cancel with `Application::close_current_window()`;
- If `guard_ui` ✕ closes and returns an empty string `""`, that means cancel; the framework does not guess intent — the decision lives in the business `on_modal_result`.

**When it fires** (each platform backend's `resumed()` tail calls `Application::fire_bootstrap_modal_if_pending` once): the main window has completed `windows.insert(window_id, win)`, and both `get_current_window_id` / `get_current_view_id` resolve to the main view. At that moment the framework issues `open_modal_view_from(guard, main_window_id, main_view_id)`. `Option::take()` ensures the modal **fires exactly once per process** — navigating back to the main view later will not re-pop the guard.

**Boundaries**:
- Android single-window / Web new-tab pages have no "parent window" to intercept; the modal degrades to a plain navigation with a deduplicated `warn` (identical to `open_modal_view`, see the §3.1 platform notes);
- If `main_ui` fails to build, `pending_bootstrap_modal` stays registered until the next pump (any subsequent `NavigateToView` will attempt to pop it) — startup is never blocked, and there are no side effects;
- `start_guarded` is mutually exclusive with `set_start_view` — the method internally sets the start view; calling `set_start_view` again overrides the start view but keeps the pending guard.

Regression tests: `app::app::start_guarded_tests` in `huiyu-gui-core` (4 tests covering field registration / one-shot firing / no-op when nothing is pending).

**On-device demo pages** (advice §5.1 · bootstrap-modal end-to-end):
- Main view `huiyu-gui-example/src/view/m107_bootstrap_guarded.rs` + `assets/ui/ac/m107_bootstrap_main.ui` (Window root):
  `on_modal_result` buckets `event.text()` into three counters (`accepted` / `rejected` / empty string → cancel/✕),
  each bound as `#[default = "0"] i32` (also demonstrating §5.2);
  the "retrigger guard" button calls `global_api::open_modal_view` to prove the modal chain is still
  reusable after `pending_take` has fired once.
- Guard child window `huiyu-gui-example/src/view/m107_bootstrap_guard.rs` + `assets/ui/ac/m107_bootstrap_guard.ui`
  (Window `modal: true` + `persistent-layer: none` root): three exits + a self-counter button proving
  interception only blocks the parent window (never the child).
- Launch: `cargo run -p huiyu-gui-example -- --hy-start-view=ui/ac/m107_bootstrap_main` —
  configure detects the argv override and calls `Application::start_guarded(main, guard)`;
  the main window lands, `fire_bootstrap_modal_if_pending` auto-pops the guard (no `on_create` open_modal_view needed).
- Tests: 4 in `view::m107_bootstrap_guarded::tests::*` + 2 in `view::m107_bootstrap_guard::tests::*`
  (covering three-bucket dispatch, status readout, `#[default]` + `on_init` end-to-end expansion, DSL three exits).

## 3. Navigation

| Method | Signature | Description |
|------|------|------|
| `navigate_to_view` | `pub fn navigate_to_view(&self, ui_name: &str)` | **Regular navigation entry**: auto-dispatched by the **target view's root tag** — `Window` root → **create a new top-level window**; non-`Window` root (e.g. `VLayout`) → replace content in place within the current (focused) window. **Android exception**: a single-window platform, always in-place replacement (see platform differences below). |
| `navigate_to_view_in_place` | `pub fn navigate_to_view_in_place(&self, ui_name: &str)` | **Explicit exemption** from the rule above: **always replaces content in the current window**, even when the target root is `Window` (the `Window` acts as a transparent container). Use only when reusing the same window is truly required. |
| `navigate_to_view_in_window` | `pub fn navigate_to_view_in_window(&self, ui_name: &str, window_id: u64)` | **Pinned-window variant** of `navigate_to_view_in_place`: switch pages in place in the window named by `window_id`; `window_id == 0` degrades to "currently active window" focus resolution (same semantics as `_in_place`). For scenarios where the originating window is known and the same batch of operations will also destroy several auxiliary windows — window teardown unregistering happens on the winit main thread, out of sync with the UI message queue, so focus resolution may switch the new view onto a window that is about to be destroyed. |
| `open_modal_view` | `pub fn open_modal_view(ui_name: &str)` (`global_api`) | **Modal** new window: while the child window is alive, the parent window's input is blocked; on close it throws `on_modal_result` back to the parent view. See §3.1 below. |

> Platform differences: "create a new top-level window" is interpreted by each platform. Desktop/iOS use real system windows;
> **Web opens a new browser tab** (one tab = one top-level window): core first asks whether the [`WindowOps`](../../../huiyu-gui-core/src/platform.rs) capability slot can take over;
> `huiyu-gui-platform-web` implements it as `window.open("<current page>?view=<ui_name>", "_blank")`, and the new tab reads the `?view=` parameter at startup to override the compile-time `start_view`, rendering the target view from the first frame. Cost: the new tab is a **brand-new instance** that does not share the current page's model state; if the browser blocks the popup, it degrades to navigating the current page (clicks are never silently dropped). Appending another `<canvas>` inside the page is **not** "another window" (it would overlap the viewport-filling original canvas), so Web does not use the `CreateWindowForView` path.
>
> **Android has only one window**: the Activity provides a single NativeWindow, and winit's Android backend does not support a second `create_window`. `platform::supports_multi_window()` returns `false` on Android, so `navigate_to_view` also does **in-place replacement** for `Window`-root views — whether the root is `Window` makes no difference on Android; it only guarantees the target screen appears in place of the current one (`Window` acts as a transparent container, rendering only its inner body).
>
> Semantic convention: a `Window` root represents an independent top-level window (a tab on Web), so `navigate_to_view("xxx")` jumping to a `Window`-root screen **opens a new window** (Android exception: in-place replacement);
> for in-window page flipping, make the child page's root a layout tag such as `VLayout`/`HLayout`.
> Opening a new window only adds a window; it never closes the originating window. In-place replacement leaves/unregisters the old view.
>
> Conventional exception: returning "home" from within the same app (e.g. the "back to home" on the component overview page) is a **return within the current window** and must use `navigate_to_view_in_place` — the home pages (`ac/launcher`, `exam/exam_home`, etc.) have `Window` roots, so `navigate_to_view` would spawn a new window on every return. Conversely, standalone `Window`-root demo pages need no back button; closing their own window returns to the originating window.

```rust
global_api::get_instance().navigate_to_view("ac/camera");            // Window root → new window (Web: new tab; Android: in-place)
global_api::get_instance().navigate_to_view("ac/all_components");     // VLayout root → replace in current window
global_api::get_instance().navigate_to_view_in_place("ac/launcher"); // force reuse of current window
global_api::get_instance().navigate_to_view_in_window("ui/login", owner); // pin a window for in-place switch (0 = active window)
```

### 3.1 Window-Level Modal (`modal` / `owner` / `on_modal_result`)

In the past, "modal" belonged only to **in-page overlay dialogs** (`Dialog` / `MessageBox` / `ProgressDialog`): writing `modal: true` on a `Window` root was a no-op, and the new-window entry had no owner / parent-window argument, so "open a window that blocks the originating window" required inlining every form as an in-page `Dialog`. Top-level windows now have **window-level modality**.

| Entry | Form | Description |
|------|------|------|
| DSL declaration | Target `.ui` root `Window { modal: true }` | Takes effect via plain `navigate_to_view`; the parent window is the window active **at the moment navigation is initiated** |
| DSL named parent view | `Window { modal: true, owner: "ui/xxx" }` | Looks up the window currently hosting that view by `ui_name` as the parent; no live view matches ⇒ warn and fall back to the originating window |
| API (current window as parent) | `global_api::open_modal_view(ui_name)` | Equivalent to the DSL declaration; when both exist, **the API wins** |
| API (explicit parent window) | `global_api::open_modal_view_from(ui_name, owner_window_id, owner_view_id)` | For cases where the initiator is not in the parent window's context (background task callbacks / global shortcuts / shared callbacks) |
| Child reports result and closes | `global_api::close_modal_view_with_result(value) -> bool` | Call from a child-window callback; returns `false` = the caller is not a modal child, and it will **not** accidentally close a normal window |
| Close without a result | `Application::close_current_window()` or the title-bar ✕ | The parent view still receives the result callback, with an empty result string |
| Diagnostics | `global_api::modal_active_count()` | Number of currently alive modal ownership records |

```qml
# ui/user_editor.ui — the target view's root must be a Window
Window {
    width: 520
    height: 360
    title: "新增用户"
    modal: true
    # owner: "ui/user_list"   # optional: name the parent view; omitted = the originating window
    persistent-layer: none    # popup windows usually skip the persistent nav rail (see §2.2)
    # ... form + OK/Cancel buttons
}
```

```rust
// Parent view: open
#[callback]
async fn on_add_user(&mut self) {
    huiyu_gui_core::common::global_api::open_modal_view("ui/user_editor");
}

// Parent view: receive the result (handler name is fixed as on_modal_result)
#[callback]
async fn on_modal_result(&mut self, event: &huiyu_gui_core::event::Event) {
    let child = event.item_data.clone().unwrap_or_default(); // child view ui_name, e.g. "ui/user_editor"
    let value = event.text();                                // result string; "" when closed via ✕
    if !value.is_empty() {
        // refresh list / persist by value…
    }
    let _ = (child, value);
}

// Child view: "OK" button
#[callback]
async fn on_ok(&mut self) {
    huiyu_gui_core::common::global_api::close_modal_view_with_result("saved:42");
}
```

Result event payload contract (fixed; business code never needs to address widgets by id):

| Field | Value |
|------|-----|
| `event_type` | `Close` |
| `event.text()` / `event.value` | The child window's self-reported result string; `""` when closed directly via ✕ |
| `event.item_data` | Child view `ui_name` (when several dialogs share one parent view, this identifies which one returned) |
| `event.widget_id` | Synthetic id `0x0000_F000_0000_0001` (overlaps neither real component ids nor the global-shortcut synthetic id band) |

Contracts and boundaries (fixed here so each project does not have to rediscover them):

- **Only the parent window is blocked**. Other independent top-level windows are unaffected — this is "window-level modal", not "app-level modal". The parent window keeps rendering and is **not grayed out**; what is swallowed is mouse / keyboard / wheel / drag / hover / IME input.
- **Interception happens in the framework input chain** (the two funnels: `handle_inner_event` and the IME entry), not as a system-level `EnableWindow(parent, FALSE)` or GTK modal hint. The OS will still hand focus to the parent window, and the parent window title bar's minimize / close buttons are **outside** the interception scope.
- **Only holds for genuinely new windows**. When the target root is not `Window`, when using `navigate_to_view_in_place`, on Android (single window, `platform::supports_multi_window()` false), or on Web (the platform takes over as a new browser tab; the two pages share no memory), there is **no parent window to block** ⇒ the modal declaration is ignored with a **single deduplicated warning by `ui_name`**, and everything else is unchanged word for word. To "block the underlying operations" in these scenarios, use the in-page [`Dialog { modal: true }`](dialog.md).
- **Never permanently locks out the parent window**: once the child view disappears from the registry (window closed / navigation unregistered), the ownership is lazily removed at the next input check; `close_modal_view_with_result` also **resolves the window first and writes the result second** — if the window cannot be resolved, the whole operation is abandoned, leaving no "result written but window never closed" dead end.
- Result delivery uses **direct dispatch by handler name**, not the `(widget_id, event_type)` routing table — the latter is cleared when a view is fully rebuilt (resize / hot reload), and one parent-window resize during the modal period would silently drop the result. The execution segment is still the same callback chain as a real click, so both `#[callback]` member methods and the shared implementation behind [`register_global_callback`](include.md) work; when the parent view lacks the handler name, only a debug line is logged, no error.
- **Ownership is established after the open call returns** (verified on device 2026-11-17): when `navigate_to_view` / `open_modal_view` returns, the new window has not finished view registration; ownership is registered a few milliseconds later ⇒ **reading `modal_active_count()` immediately in the open callback yields `0`** — this does not mean "the modal did not take effect". Read the real value one beat later (the demo page `ac/modal_window` rearms a one-shot `Timer` after opening to refresh the reading), or judge by the behavior "parent window clicks get no response".

> Gate tests (`huiyu-gui-core`): `window::modal::tests::input_block_hits_owner_window_only`,
> `modal_decl_and_api_intent_both_link`, `result_payload_carries_value_and_child_name`,
> `synthetic_id_avoids_shortcut_band`, `link_lifecycle_set_result_then_take`,
> `window::window::tests::window_modal_decl_reads_root_only`.
>
> On-device end-to-end walkthrough (Windows desktop · 200% DPI): `scripts/verify_window_modal.ps1` + demo pages
> `ac/modal_window` (parent) / `ac/modal_child`, `ac/modal_child_wait`, `ac/modal_plain` (children),
> **31/31 green**; readings and coverage gaps see
> [RoadmapFinished: On-Device Walkthrough Readings](../../roadmap/RoadmapFinished.md).

### 3.2 Immediate Wake-Up for Dynamically Created Windows

`navigate_to_view` (new window) / `open_modal_view` follow a **queue + main-thread drain** two-step: upon receiving `UiMessage::CreateWindowForView`, the UI pump only pushes the `view_id` into `pending_create_windows`; actual window creation is drained in the backend's `about_to_wait` (a `winit::window::Window` must be created on the creation thread).

::: warning Old behavior: child window stuck until the next unrelated OS event
Under `ControlFlow::Wait`, the event loop sleeps after processing the current round of events. If the pump thread does not wake it after enqueuing, `about_to_wait` is never invoked ⇒ the new window only appears on **the next unrelated mouse/keyboard/timer event**.
On-device measurement 2026-11-17: a modal child window stalled for **28.8s** until an unrelated click created it — perceived as "clicked the message button, nothing happened, then it suddenly popped up much later", and hard to attribute to the window-creation path.
:::

Now, immediately after enqueuing, a **`UserEvent::PendingCreateWindows`** (a no-op wake variant) is sent via `event_loop_proxy`:

| Item | Contract |
|----|------|
| The wake itself | Its only purpose is to wake the event loop from `Wait` sleep, which then drains via `about_to_wait` |
| Platform arms | Desktop / Android / iOS / Web are all **no-ops** (draining remains `about_to_wait`'s job; no window is created inside the arms) |
| Without a proxy | Silently skipped (headless unit tests / startup phases before `event_loop_proxy` is assembled) |
| Variant definition | Defined unconditionally (type-consistent across targets), same convention as `ImePoll` / `RepublishWindow` |

Same-day on-device re-measurement after the fix: with **zero extra input**, the child window appeared by itself in **12ms** (the probe only waited for the window and sent no clicks/keys). This cannot be covered by headless unit tests (it requires a real event loop's sleep/wake semantics); the gate is an on-device zero-input polling reading.

Prior art for this kind of wake-up: Android soft keyboard's `UserEvent::ImePoll` (without it, "the first tap on an input box shows no keyboard"),
mac Metal's `UserEvent::RepublishWindow` (while holding the lock, a synchronous `request_redraw` would deadlock ABBA-style).

## 4. Redraw

| Method | Signature | Description |
|------|------|------|
| `request_redraw` | `pub fn request_redraw(&self)` | Requests a **full** redraw of the current (first) window (`clear` the whole frame, rebuild all components, then `present`). |
| `request_redraw_dirty` | `pub fn request_redraw_dirty(&self)` | Requests an **incremental (dirty-rect)** redraw: no pixmap clear; only components marked `mark_dirty` are repainted and committed locally by dirty rects. |
| `request_redraw_for_view` | `pub fn request_redraw_for_view(view_id: ViewId)` (`global_api`) | Requests a full redraw of **the window hosting the given view**. Use it in multi-window scenarios to target the redraw precisely (`Application`'s same-named method is `pub(crate)`). |
| `request_redraw_dirty_for_view` | `pub fn request_redraw_dirty_for_view(view_id: ViewId)` (`global_api`) | Same as above, incremental by dirty rects. |
| `request_view_update` | `pub fn request_view_update(view_id: ViewId) -> bool` (`global_api`) | Explicitly asks the target view to **run one round of `View::on_update`**. Internally, in a fixed order, it "first opens the dirty-render early-exit gate, then posts one dirty render" (the symptom of hand-assembling this wrong is "the data changed but the screen doesn't update", so the framework owns it). Returns whether the view is registered — **not** a guarantee that `on_update` actually ran (it may yield a frame if the view lock is unavailable). For the contract and the cross-view model-write trio, see [WidgetFactory: Cross-View Read/Write and Explicit Refresh](widget_factory.md). |

Contract highlights:
- **Full vs incremental**: full clears and rebuilds the entire frame with no dirty state required; incremental reuses the previous frame and repaints only dirty components.
- Transparent-background components (e.g. Label) will overprint into garbage under incremental redraw; use full redraw for such scenes.
- Before using `request_redraw` (full) to refresh a canvas, first reset it with `clear_damage_rects` (or `global_api::clear_canvas_damage_rects`), otherwise white gaps remain outside the dirty sub-rects after the full-frame clear.

### 4.1 Render Resolution Cap (`render-scale`)

On high-DPI screens (Retina 2×), the software rasterizer draws in physical pixels — 4× the logical pixel count. `render-scale` shrinks the **rendering surface** proportionally and the render layer upsamples it with nearest-neighbor to fill the **presentation surface** (always at OS physical size); raster and copy cost drop by `r²`, at the price of softer edges and text.

| Entry | Signature | Description |
|------|------|------|
| `.ui` root `Window` attribute | `render-scale: 0.5` (or `50%`) | The window's startup tier; valid range `(0, 4]`; out-of-range only warns and falls back to `1.0`. **`.ui` files are embedded at compile time by the `#[view]` macro — changing the tier requires a rebuild to take effect**. |
| `set_current_window_render_scale` | `pub fn set_current_window_render_scale(scale: f32)` (`global_api`) | Runtime adjustment for the currently active window; rebuilds the rendering surface and redraws immediately. |
| `set_window_render_scale` | `pub fn set_window_render_scale(window_id: u64, scale: f32)` (`global_api`) | Runtime adjustment for a specific window. |

Contract highlights:
- `1.0` is bit-for-bit identical to the old behavior (zero regression); `0.5` measured on a 2160×1440 Retina: first-frame present 126ms → 50ms (about 2.5×).
- Window `Resized` / cross-screen `ScaleFactorChanged` recompute the surface; the tier persists for the window's lifetime and is never knocked back to physical resolution.
- Text shaping and glyph cache costs are independent of render surface resolution; their share rises at lower tiers (see Roadmap's T0 phase table).
- Touch/mouse coordinates are unaffected: hit testing and layout still use logical coordinates; only the raster surface is capped.

## 5. Partial Updates (Slots)

| Method | Signature | Description |
|------|------|------|
| `update_region` | `pub fn update_region(&self, slot: &str, content: &str)` | Replaces the subtree of the `id == slot` node in the current view with `content` (a UI fragment string); only that region is rebuilt and repainted. |
| `update_region_from_view` | `pub fn update_region_from_view(&self, slot: &str, ui_name: &str)` | Same, but the fragment comes from a registered view `ui_name` — write each region as a `.ui` file and reference it by name. |

> The `slot` target node should be a component that draws its own background + content (recommended: `ScrollView`); its viewport rect is fixed by the parent layout, so new content cleanly overwrites old content within the same rectangle regardless of height.

## 6. Window Queries (Static Methods)

| Method | Signature | Description |
|------|------|------|
| `get_windows` | `pub fn get_windows() -> WindowMap` | Gets a clone of the window map. |
| `get_current_window_id` | `pub fn get_current_window_id() -> Option<u64>` | **Currently active window** ID: prefers the keyboard-focused window; falls back to the first window in the table when no focused window exists (use it in multi-window setups to target redraws / imperative APIs at the window the user is interacting with). |
| `get_current_view_id` | `pub fn get_current_view_id() -> Option<ViewId>` (`global_api`) | The **view ID** bound to the current window. Combine with `with_*_by_id_in_view` / `update_canvases_in_view` to scope operations to the current view (`Application`'s same-named method is `pub(crate)`). |
| `get_current_view_size` | `pub fn get_current_view_size() -> Option<(f32, f32)>` (`global_api`) | The **logical size** of the view bound to the current window; returns `None` while the write lock is held (non-blocking). Used for resize-redraw detection of fixed-size canvases. |
| `get_window_id_by_view_id` | `pub fn get_window_id_by_view_id(view_id: ViewId) -> Option<u64>` (`global_api`) | Looks up a window ID by view ID. |
| `get_all_window_ids` | `pub fn get_all_window_ids() -> Vec<u64>` (`global_api`) | All window IDs. |
| `get_focused_window_id` | `pub fn get_focused_window_id() -> Option<u64>` | The window ID currently holding keyboard focus. |

## 7. Notifications

| Method | Signature | Description |
|------|------|------|
| `notification` | `pub fn notification(title: &str, message: &str, message_type: MessageType, duration_ms: u64)` (`global_api`) | Pops an auto-dismissing notification on the current window's overlay layer. `message_type`: `Info` / `Warning` / `Error` / `Success`; `duration_ms` is the auto-close delay (commonly 3000). |
| `notification_with_position` | `pub fn notification_with_position(title: &str, message: &str, message_type: MessageType, duration_ms: u64, position: NotificationPosition)` (`global_api`) | Same as above with an explicit six-way position. `NotificationPosition`: `TopRight` / `BottomRight` / `TopLeft` / `BottomLeft` / `TopCenter` / `BottomCenter` (enum in `component::widget::notification`). |

```rust
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::component::widget::common::MessageType;
use huiyu_gui_core::component::widget::notification::NotificationPosition;

global_api::notification("提示", "操作成功", MessageType::Success, 2500);
global_api::notification_with_position(
    "提示", "右下角弹出", MessageType::Info, 3000, NotificationPosition::BottomRight,
);
```

## 8. Events and Message Channels

| Method | Signature | Description |
|------|------|------|
| `get_ui_sender` | `pub fn get_ui_sender() -> Option<UiSender>` | Gets a clone of the UI message sender (internal methods use it to post `UiMessage`s). |
| `send_user_event` | `pub fn send_user_event(&self, user_event: UserEvent)` | Posts a user-defined event to the winit event loop. |

## 9. Command-Line argv and Single Instance (`app_main!` Desktop Entry)

The `desktop_main()` generated by `app_main!` does two things before `Application::new()` (both desktop-only; Web/Android/iOS entries do not call them ⇒ not applicable):

1. **argv pre-parse**: `argv::pre_parse(std::env::args())` sorts the command line into framework-reserved slots (`--hy-*`) and an app-readable table, read via `global_api::app_args()` / `framework_args()`;
2. **Single-instance acquisition**: `single_instance::acquire_or_forward(app_id)` — if the lock cannot be acquired, this is a secondary instance: it forwards its own argv to the first instance and `std::process::exit(0)` (no new window); if acquired, the accept thread starts after `run()` assembles the `event_loop_proxy`.

> For the full contract (argv tokenization rules, single-instance mechanism, per-platform availability/degradation/N-A, deviation register), see [Command-Line Arguments and Single Instance app-args](app-args.md).

## 10. Build-Time Contract of `app_main!`: `cfg(hygui_embedded_assets)` Must Be Registered by the App Crate

The macro body uses `#[cfg(hygui_embedded_assets)]` in the Web/Android/iOS entries and at the `include!` site (the flag is set by the app crate's own `build.rs`, which scans `assets/` and generates `$OUT_DIR/hygui_assets.rs`). `app_main!` is a `#[macro_export]` macro, so **the expanded code belongs to the app crate**, and rustc's `check-cfg` registration does not inherit across crates — registering it in the framework's Cargo.toml does nothing. When the app crate has not registered it, every `cargo build` / IDE build emits:

```text
warning: unexpected `cfg` condition name: `hygui_embedded_assets`
```

The consequence is more than one line of noise: business code cannot use `#![deny(warnings)]` as a CI gate and must silence it with a blanket `allow(unexpected_cfgs)`, which would also mask genuinely miswritten cfgs in the future.

Three legitimate fixes (pick one; all scoped to the **app crate**):

| Scenario | How |
|------|------|
| New crates from the `cargo hygui` scaffold / `init` | Nothing to do: the template `build.rs`'s `main()` unconditionally emits `cargo::rustc-check-cfg=cfg(hygui_embedded_assets)` (registration and setting are separated: without assets the cfg is not set, but the name is still expected) |
| In-repo crate (may declare a build-dependency) with its own custom `build.rs` | Add one line to `main()`: `huiyu_gui_build::register_embedded_asset_cfg();` (same source as `embed_windows_dpi_manifest()`; the designer uses this) |
| Standalone custom `build.rs` without depending on the tool / prefer not to touch the script | In `build.rs`, directly `println!("cargo::rustc-check-cfg=cfg(hygui_embedded_assets)");`, or add to the crate's `Cargo.toml`: `[lints.rust]` + `unexpected_cfgs = { level = "warn", check-cfg = ['cfg(hygui_embedded_assets)'] }` |

Tool-side behavior: `cargo hygui <action>` fills in `build.rs`/`app.manifest` every run, but **only fills what is missing, never overwrites existing files** (custom scripts belong to the user).
Therefore, when it detects that neither the existing `build.rs` nor `Cargo.toml` has registered the cfg, it prints actionable guidance for the three fixes above; detection is line-based — "the `rustc-check-cfg` line containing that cfg name" or "a call to `register_embedded_asset_cfg`" — mentions in comments do not count.

> **Why not use a cargo feature instead**: measured (rustc 1.98 in this toolchain), an undeclared feature **value** also triggers `unexpected_cfgs`, so switching mechanisms does not remove the warning; and features require hand-written app-side switches, losing `build.rs`'s automatic judgment of "do assets exist / is the embed target set". Hence the cfg mechanism + registration contract is kept.

> **Another common consequence: the crate has no `build.rs` at all**. Then the warning only appears in builds carrying that lint, but the real problem is bigger —
> Web/Android builds **embed no assets**, so images/fonts are unavailable at runtime. Adding the template `build.rs` (run `cargo hygui init` once) fixes it;
> desktop targets are unaffected (they still use the runtime `FsAssetProvider`).

---

## 11. Panic Boundary of the UI Message Pump

The pumps on all four platforms (desktop / Android / iOS / Web) share one shape: `recv().await → Application::handle_ui_message(..).await`, running on a dedicated `huiyu-ui-loop` thread driven by `rt.block_on`. Therefore **any** panic kills the `block_on` along with it: the thread is gone but **the process does not exit** — the window survives, the title bar still drags, other threads keep running, but the screen never repaints or responds to clicks again. Worse, the panic poisons whatever `std::sync::Mutex` was held at the time (widget registry / `Window`), so the log fills with `PoisonError` noise from unrelated `unwrap()`s, drowning the real culprit.

`handle_ui_message` is now the **single** panic boundary on this chain (the implementation splits dispatch into `handle_ui_message_inner`; the entry signature is unchanged, backends need no changes):

| Stage | Behavior |
|------|------|
| Catch | A single poll is wrapped in `catch_unwind` (core does not depend on `futures`; the combinator is implemented in place); a panicked future is dropped immediately and never polled again |
| Full stack | The framework-installed panic hook captures `Backtrace::force_capture()` **at the scene** (chained to preserve the original hook); capturing at the catch point would only reveal "who caught it"; the default hook prints a stack only when `RUST_BACKTRACE` is set, and bug reporters usually have it off |
| Continue | One `tracing::error` (location + payload + stack), then the pump processes the next message |
| Terminal degradation | **Consecutive** panics reaching 5 (`PUMP_PANIC_SHUTDOWN`) mean the locks are unrecoverable: it tears down all windows via `UserEvent::DestroyWindow` and exits (idempotent, effective once) instead of leaving a frozen, untouchable UI |

::: tip Why close windows after the threshold instead of continuing
After a single caught panic the UI is usually still fine (that one interaction is lost); **consecutive** panics have essentially one cause: the data locks are poisoned and every message crashes at the same spot. Continuing just floods the log, and a "frozen-but-not-crashed" screen is the worst outcome for both users and debugging — better to exit and let the full stack in the log do the locating.
:::

Business-side contract: **do not treat this boundary as a license to leave panics unfixed**. Degradation only guarantees "the scene is visible and the UI won't freeze"; it does not guarantee post-state consistency for the interaction that was caught. Empty-state / out-of-range panics inside components must be handled by the components themselves
(e.g. [Pagination: Empty Data and Out-of-Range Pages](pagination.md#空数据与越界页码m52h12)).

## Related Components

- [Container](container.md)
- [WidgetFactory](widget_factory.md)
- [Notification](notification.md)
- [Command-Line Arguments and Single Instance app-args](app-args.md)
- [Internationalization i18n](i18n.md)
- [Settings Persistence settings](settings.md)

> For view lifecycle, event dispatch flowcharts and other framework-level notes, see the repo-root `ReadMe.md` (§3.7 / §6.6); that file is not part of this site's chapters.

## Non-Window start pages and per-window rails

Use --hy-start-view=ui/ac/loader. A nonempty layout root is wrapped in a default Window with a warning, preserving the original model and ui_name. Empty trees still fail explicitly.

Each retained window owns independent rail ViewIds, geometry and highlight state. Destroying one window unregisters only its instances. Runtime dragging changes the current window; new windows inherit spec defaults. The rail_overlay_demo example opens a second rail window. Diagnostic None collections include all instances, while runtime rendering filters by owner window.
