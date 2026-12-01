# Loader

## Overview

`Loader` is a **runtime** intermediary container that instantiates a subtree on demand: it draws
nothing itself, but when the load condition holds it reads a standalone `.ui` fragment, parses it
and attaches it as its children; when the condition fails it tears the subtree down again.

```qml
Loader {
    source: "ui/part/header.ui"     # fragment path (also {{pagePath}} to switch source)
    active: {{show_header}}         # load switch (default true)
    as: "header"                    # name handle (lookup/docs only, not a scope or pool)
    on-loaded: "on_header_loaded"   # completion callback (reuses #[callback])
    on-unloaded: "on_header_unloaded"
}
```

Before loading, the fragment builds **no widgets, contributes no render content, and requests no
resources**; Loader itself still **occupies space** per its declared size — it is a placeholder
waiting to load, not a missing piece.

## Division of labour with Include / Repeater / conditional branches

| Capability | Timing | Removable | Decided by | Typical use |
|------------|--------|-----------|------------|-------------|
| `Include` | **Parse-time** text inlining (expanded by `#[view]`) | No | Written in DSL, always present | Shared header/footer across pages |
| `Loader` | **Runtime** load / unload, may be async | Yes | `active` + `source` | Whether this page needs a piece of UI now |
| `Repeater` | Runtime expansion by **data item count** | With data changes | Bound `Vec` field length | N homogeneous list rows |
| `if` / `else if` | Build-time folded into `hidden` | With condition | Condition expression | Mutually exclusive fixed blocks |

> `Loader` and conditional branches share the same evaluation path (`interp::eval`) but are
> orthogonal: branches only hide among already-built siblings, while Loader builds the subtree on
> demand (it does not exist otherwise).

## Code examples

### Load on demand

```qml
VLayout {
    Label { text: "Persistent title" }
    Loader {
        id: "detail_loader"
        source: "ui/part/detail.ui"
        active: {{show_detail}}
        on-loaded: "on_detail_loaded"
        width: match_parent height: 200px
    }
}
```

`show_detail` true ⇒ read `ui/part/detail.ui` → parse → attach as children → reflow/rebuild; false
⇒ clear children and remove those widgets from registries and bindings.

### Switch source

```qml
Loader {
    source: {{tab == 1 ? "ui/part/tab_a.ui" : "ui/part/tab_b.ui"}}
    active: true
    as: "tab_body"
}
```

`source` supports `{{}}` binding: literal path, plain field (`source: {{pagePath}}`), or an
expression. Writing `source: "{{pagePath}}"` is also treated as a binding — quoting must not
silently disable it.

### The fragment file

A fragment is an ordinary `.ui`, going through the **same** parse chain as the host (themes, custom
component expansion, `Include` inlining, binding registration):

```qml
# ui/part/detail.ui
VLayout {
    width: match_parent
    Label { text: {{detail_title}} font-size: 18px }
    Button { text: "Submit" @click: "submit_detail" }
}
```

- A fragment with a single `Window` root contributes its **children** (a page fragment, not a new
  window — attaching the `Window` would add an extra root container); a bare `Label`, `VLayout` or
  multiple roots are accepted as-is.

## Loader Attributes

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `source` | Fragment path (supports `{{}}` binding) | string | — |
| `active` | Load switch | boolean | true |
| `as` | Name handle for lookup / documentation | string | — |
| `on-loaded` | Callback name after load (`#[callback]`) | string | — |
| `on-unloaded` | Callback name after unload | string | — |

## See also

- [Include](include.md)
- [Repeater](repeater.md)
- [Conditional branches](conditional_branch.md)
