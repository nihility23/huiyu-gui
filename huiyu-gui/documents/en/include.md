# Include

## Overview

`Include` is a DSL tag that **inlines the contents of another `.ui` file** into the current one, for
reusing common UI fragments (headers, footers, button groups, form skeletons, etc.). It produces no
component node — after expansion its content behaves as if written in place.

Expansion is **plain text substitution**, performed at compile time when the `#[view]` macro bakes
`ui_str`. Hot reload (`reload_ui`) expands again after reading from disk, so changes to included
common files are picked up by hot reload too.

## Code examples

### Basic usage (keyed form)

```qml
Container {
    width: match_parent
    height: match_parent

    # src / file / path are equivalent keys
    Include { src: "common/header.ui" }
}
```

### Shorthand (key omitted)

```qml
HLayout {
    width: match_parent
    Include { "common/toolbar.ui" }
}
```

### Recursive inclusion

An included file can itself include others:

```qml
# common/header.ui
VLayout {
    Include { src: "common/logo.ui" }
    Label { text: "Header title" font-size: 20px }
}
```

### Slots: parameterized placeholders

Any `key: value` besides `src` replaces `{{key}}` inside the included file's text:

```qml
# common/setting_tab_bar.ui
HLayout {
    width: match_parent
    Button { text: "Basic" active-value: "basic" active-group: "settab" @click: "tab_basic" }
    Button { text: "Critical" active-value: "{{active}}" active-group: "settab" @click: "tab_critical" }
}
```

```qml
# Each settings page supplies its own active tab value
Include { src: "common/setting_tab_bar.ui" active: "critical" }
```

Values may be quoted strings, bare literals (including `#409EFF` colors), `{{view_field}}` runtime
bindings, or `{ ... }` subtree content slots. Arguments may be separated by whitespace or commas,
and `#` line comments are allowed.

### Slots: content insertion

Insert a subtree at `{{slot}}` / `{{content}}` in the template — handy for a shared page shell:

```qml
# common/setting_shell.ui
VLayout {
    width: match_parent
    Include { src: "setting_tab_bar.ui" active: "{{active}}" }
    {{content}}
}
```

```qml
# Named content slot (brace-balanced scanning; nested braces and strings are safe)
Include {
    src: "common/setting_shell.ui"
    active: "critical"
    content: {
        Label { text: "Critical values" }
        Button { text: "Add" @click: "add_critical" }
    }
}

# Anonymous slot shorthand: template writes {{slot}}
Include { src: "common/setting_shell.ui" active: "critical" } {
    Label { text: "Critical values" }
}
```

### Conditional slots: select an attribute fragment

Templates may use `{{if key == "value"}}...{{else}}...{{end}}` to choose a text branch based on an
argument (`!=` is also supported, `{{else}}` is optional, nesting is supported). An unmatched
condition without `{{else}}` yields an empty string — handy for turning an entire attribute on/off:

```qml
# common/setting_tab_bar.ui
HLayout { width: wrap_content height: match_parent space: 8px v-align: center
    Button { text: "Log"
        {{if active == "log"}}font-weight: bold color: #409EFF active: true{{else}}color: #606266{{end}}
        {{if lock == "yes"}}hidden: {{sub_tabs_locked}}{{end}}
        background-color: transparent border-width: 0 border-radius: 6px width: wrap_content
        height: 32px v-align: center active-group: "settab" active-value: "log"
        :hover { color: #303133 background-color: transparent }
        :active { color: #303133 background-color: #f0f2f5 }
        @click: "tab_log"
    }
    # ...remaining 6 buttons follow the same pattern
}
```

```qml
# Each settings page replaces the entire tab bar with one line
Include { src: "common/setting_tab_bar.ui" active: "log" }
# user_manage.ui additionally enables permission hiding (bound only on non-current buttons)
Include { src: "common/setting_tab_bar.ui" active: "user" lock: "yes" }
```

> Conditions are evaluated **before** text inlining. Unmatched `{{view_field}}` inside the chosen
> branch stays for host View runtime binding; an absent condition key never matches (with no
> `{{else}}`, the whole block disappears cleanly).

## Include attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `src` | Included file path (`file` / `path` are aliases) | string | relative path string | — |
| any other key | slot name, replaces `{{key}}` in the template | string / literal / `{{binding}}` / `{ subtree }` | — | unmatched `{{key}}` stays for View runtime binding |

> The key may be omitted: `Include { "path.ui" }`.

## Path resolution

- Paths are resolved **relative to the directory of the current `.ui` file** (like C `#include`).
  For example, `Include { src: "common/header.ui" }` inside `assets/course/course_home.ui` reads
  `assets/course/common/header.ui`; to read `assets/common/header.ui`, write
  `Include { src: "../common/header.ui" }`.
- `..` and `.` relative segments are supported.

## Constraints and errors

- **Cycles** are detected and reported (`compile_error!` at build time).
- A recursion depth limit of `32` guards against runaway includes.
- A **missing** included file is also a compile-time error.
- `Include` bodies are now brace-balanced (skipping strings, backtick templates and `#` comments),
  so `{ ... }` content slots may contain arbitrary nested subtrees; the legacy
  `Include { src: "..." }` form is fully compatible.
- Slot substitution is **single-pass**: unmatched `{{key}}` stays for host View runtime binding, and
  `{{field}}` inside an argument is not re-substituted (so runtime bindings pass through). Slots are
  **not inherited** across nested includes — pass them explicitly.
- `Include` tags inside a content slot are resolved relative to the **host** file's directory, so
  relative paths do not drift; dependency tracking still covers the main file and every included file.

## Expansion timing

| Scenario | Entry point | Description |
|----------|-------------|-------------|
| Compile-time baking | `huiyu-gui-macros::read_ui_file` | `#[view]` reads `.ui`, expands includes, writes `ui_str`; callback handler collection also uses the expanded content |
| Runtime hot reload | generated `reload_ui` via `huiyu_gui_core::ui::expand_ui_includes` | reads from disk and expands again, so hot reload does not lose `Include` |

Core expansion function: `expand_includes` in
[`huiyu-gui-ui/src/tree/include.rs`](../../../huiyu-gui-ui/src/tree/include.rs).

## Typical use: inlining the default first screen of an `update_region` slot

When a container is the shell view for an `update_region` slot and its inline default content is
only a **sparse placeholder**, swapping in the real page asynchronously from `on_render` causes an
empty first frame followed by a jump. Include the real first screen directly into the slot: it is
expanded **at compile time**, so the first frame is complete:

```qml
ScrollView { id: "content_slot" width: 0 height: match_parent weight: 1
    Include { src: "overview.ui" }   # same directory: just the file name
}
```

> Coordination note: because the default page is already inlined at compile time, `on_render`
> **should not** also call `update_region` asynchronously for the same page (that rebuilds it and
> flickers). Cargo does not automatically rebuild after `.ui` changes; run `cargo clean -p <crate>`
> to force re-baking. Full background: root `ReadMe.md` §4.4 "Include tag" and §2.3 "Self-drawn
> component redraw contract".

## Fragment logic: shared callbacks

`Include` only performs **text inlining**, not logic transfer. A `@click: "mc_close"` written in a
fragment `.ui` is registered into the **host view's** callback routing table (handler collection
uses the expanded content), and dispatch ends at the single executable body generated by the host's
`#[view_impl]` macro. If the host does not implement a `#[callback]` with that name, the event is
"sent but nobody receives it" — historically without even a log, so N hosts each copied an
identical forwarding shell, defeating the "maintain the fragment in one place" goal.

The framework therefore opens a **cross-view shared callback** channel: fragment logic lives
outside hosts, is registered once by handler name, and the framework falls back to it when the host
does not implement that name.

```rust
use huiyu_gui::core::event::Event;
use huiyu_gui::core::ui::view::View;
use huiyu_gui::core::event::callback::SharedCallback;
use huiyu_gui::core::common::global_api;

/// Implementation of `@click: "mc_close"` in fragment `common/message_center.ui` (host-independent).
struct McClose;

#[huiyu_gui::core::async_trait::async_trait]
impl SharedCallback for McClose {
    async fn handle(&self, _view: &mut dyn View, _event: &Event) {
        message_center::close().await;
    }
}

// Register once during configure / assembly; nine host pages no longer need to copy mc_close shells
global_api::register_global_callback("mc_close", std::sync::Arc::new(McClose));

// A one-line closure that needs no await can use the function form
global_api::register_global_callback_fn("mc_toggle", |view, _event| {
    view.set_field("mc_open", "false");
});
```

Dispatch rules (three-level fallback, implemented in `WidgetFactory::invoke_callback`):

1. **The host implements a same-named `#[callback]`** ⇒ the host wins; the shared implementation
   does not hijack it. Detection uses the macro-generated `CallbackHandler::handles_callback`
   (non-annotated views fall back to default `false`).
2. Host misses, shared table has the name ⇒ the shared implementation receives **the host view
   itself plus the original event**.
3. Neither has it ⇒ the macro's original fallback arm runs and emits a `warn!` deduplicated by
   `(view_id, handler name)` with `(widget_id, EventType)`, the view's registered route count and the
   shared table count.

> Note: this differs from `register_global_shortcut`, which only feeds `combo → handler name` into
> each view's routing table and still resolves to a **host method** at the end. This channel
> replaces that endpoint (the name need not correspond to any host method).
>
> Note: prefix fragment-owned handler names (`mc.` / `common.`). The table is **process-wide and
> matched literally**: a name colliding with a method the host "should have implemented but forgot"
> will be silently taken over by the shared implementation, masking a real bug.
>
> Note: a shared implementation receives only `&mut dyn View`, **not the concrete host type**. Use
> `View`'s generic accessors (`set_field` / `get_field` / `get_field_any`) for host state; if host-specific
> behaviour is needed, leave that name to a host `#[callback]` (rule 1 wins naturally).
>
> Note: no warning is emitted when the routing table simply lacks `(widget_id, event_type)`:
> `dispatch_event` returning `false` means "this widget has no callback for that event" and the
> caller **continues bubbling** (an unbound child click goes to the parent) — normal semantics. A
> `warn!` there would be flooded by per-frame hover / move events.

## TabPage src: inline a view as a tab page

The `Include` expander also serves `src` (`view` alias) on `Tab` / `TabItem`:

```qml
Tab {
    active-value: "sys"
    TabPage { title: "Users" value: "user" src: "ui/user_manage" }
    TabPage { title: "System" value: "sys" src: "ui/settings" }
}
```

The target `.ui` is recursively expanded and inlined as the page's content subtree, with `src` removed. Paths accept `ui/xxx`, `xxx.ui` and relative paths; dependency tracking, cycle detection and hot reload follow `Include`. See [Tab](tab.md#business-keys-hidden-bindings-and-view-inlining).

## Related components

- [Label](label.md)
- [Container](container.md)
- [ScrollView](scrollview.md)

> The `.ui` file syntax (including `Include`) is specified by the root `ReadMe.md`.
