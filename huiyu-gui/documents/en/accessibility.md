# Accessibility (data plane only)

## Overview

`A11yNode` is a node of the **accessibility tree** — a **read-only snapshot** projecting a view's
source component tree (each node carries `role` / `name` / `enabled` / `visible` / `children`). It is
**data only — no native platform bridge** (UIA / macOS AX / ATK are explicitly out of scope), so it
does **not drive a screen reader**; it feeds headless test assertions and future bridge layers.

**Build chain (at a glance)**:

```
source-tree snapshot focus_source
  └─ build_a11y_nodes (pre-order, projects the accessible-* attrs)  # widget_trait.rs
       └─ Vec<A11yNode> (node struct)                              # a11y.rs
            └─ global_api::query_accessibility_tree(view_id)       # public facade
                 └─ consumers: headless tests / ac/focus_accessibility demo
```

How to write the three attributes and the projection rules are in §1–§4; file locations in §7.

---

## 1. Three attributes

| Attribute | Value | Semantics |
|-----------|-------|-----------|
| `accessible-role` | text | Overrides the node role; defaults to the tag mapping in §2 |
| `accessible-name` | text | Accessible name; falls back to `text` / `label` / `title` (§3) |
| `accessible-hidden` | boolean | `true` ⇒ **the node and its whole subtree** are excluded from the accessibility tree |

All three are in `catalog::UNIVERSAL_ATTRS`; `guess_kind` maps `accessible-hidden` to `Bool` and
`accessible-role` / `accessible-name` to `Text`. All consumers are in
`widget_trait::build_a11y_nodes` (which reads their literals), satisfying catalog gate 14.

```qml
VLayout {
    Button { text: "Submit" }                          // role=button, name falls back to text "Submit"
    Input  { accessible-name: "Email address" }        // role=textbox, name="Email address"
    Image  { accessible-role: "img"; accessible-name: "Company logo" }
    Divider { accessible-hidden: true }                // decorative: node and its subtree excluded
}
```

## 2. Roles

`accessible-role` takes priority; if omitted, the tag default applies (`default_a11y_role`):

| Tag | Default role |
|-----|--------------|
| `Button` | `button` |
| `Input` / `TextArea` | `textbox` |
| `Label` | `text` |
| `CheckBox` | `checkbox` |
| `List` | `list` |
| `Table` | `table` |
| `Tree` | `tree` |
| All others | `generic` |

> Role semantics are deliberately **decoupled** from the focusable whitelist in
> [Keyboard focus navigation](focus_navigation.md): a role describes semantics, not focusability.
> Anything not listed above is `generic` — no "guess a role for every widget" generalisation.

## 3. Names

`accessible-name` takes priority; if omitted, the first present value in the order `text` →
`label` → `title` is used; if none exist, the name is `None`.

## 4. State bits and traversal (`build_a11y_nodes`)

A **pre-order traversal** of the source component tree, node by node:

- `accessible-hidden == true` ⇒ **skip the node and its subtree** (criterion 4);
- `enabled` = `enabled` (default `true`) and not `disabled` (default `false`) — **disabled widgets
  still appear in the tree**, only carrying the state bit;
- `visible` = not `is_hidden_component` (framework `hidden`) and `visible != false` — **hidden
  widgets still appear in the tree**, carrying the state bit;
- `hidden_from_a11y` is **always `false`** (nodes matching `accessible-hidden` were already removed
  by the first rule; the field is retained to align with accessibility API semantics for future
  bridge layers);
- `children` are built recursively, preserving the source tree's pre-order structure.

Node structure:

```rust
pub struct A11yNode {
    pub role: String,
    pub name: Option<String>,
    pub enabled: bool,
    pub visible: bool,
    pub hidden_from_a11y: bool,
    pub children: Vec<A11yNode>,
}
```

## 5. Query facade

```rust
global_api::query_accessibility_tree(view_id: ViewId) -> Vec<A11yNode>
```

It computes the result on demand from the view registry's source-tree snapshot
(`WidgetRegistry::focus_source`, the folded `Vec<Component>`). This is a **pure structural
projection**; every call reflects the latest tree. An unregistered view returns an empty `Vec`.

> Note: the tree is traversed from the **source component tree**; it does not introduce `Widget`
> trait introspection and does not change the render / hit-test main path of any widget (an honest
> deviation from the roadmap). `Action` structural nodes are removed earlier at build time and
> naturally do not appear.

## 6. Known boundaries and explicit non-goals

- **No native platform accessibility bridge (UIA / macOS AX / ATK)**: this milestone produces a
  **read-only data snapshot** of the accessibility tree for headless test assertions and future
  bridge layers; it does **not drive a screen reader**.
- Real-device VoiceOver / Narrator evidence is `[~]`: the development machine is Windows, so no
  local evidence can be collected; recorded honestly rather than claimed as verified.
- Out of scope: live announcements of focus events to screen readers, `live region` and
  relationship ids (`labelled-by`, `described-by`), and a full ARIA state mapping (`expanded`,
  `selected`, `checked`, etc.) — beyond the minimal accessibility set.

## 7. Implementation locations

- Node structure: `huiyu-gui-core/src/component/widget/a11y.rs`.
- Traversal: `huiyu-gui-core/src/component/widget/widget_trait.rs` (`build_a11y_nodes`,
  `default_a11y_role`, `a11y_attr_text`, `WidgetRegistry::query_accessibility_tree`).
- Facade: `huiyu-gui-core/src/common/global_api.rs`.
- Catalog: `huiyu-gui-core/src/catalog.rs` (`UNIVERSAL_ATTRS` + `guess_kind`).
- Standing tests: `a11y_tests` in `widget_trait.rs` (structure, default role mapping, role
  override, name fallback priority, `accessible-hidden` removing a node with its subtree, and
  disabled / hidden widgets staying in the tree with state bits).

---

## See also

- [Keyboard focus navigation](focus_navigation.md) (keyboard reachability of the same source tree)
- [Declarative actions](action.md) (`Action` is non-visual and does not enter the accessibility
  tree)
- [Label](label.md), [Button](button.md), [Table](table.md) (role / name semantics per widget)
