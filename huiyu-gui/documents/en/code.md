# Code editor

## Overview

`Code` is a **monospace** source presentation / editing widget: per-token language colouring, a
line-number gutter on the left, current-line highlighting and a built-in vertical scrollbar when
content overflows. Source: `huiyu-gui-core/src/component/widget/code.rs`; DSL factory arm:
`create_widget("Code")` in `widget_trait.rs`.

```qml
Code {
    width: 520px height: 110px
    language: rust                 # see "Supported languages" below
    # Strings may span lines, but cannot contain double quotes (no \" escaping)
    text: "fn main() {
    let name = compute(2, 3);
    print(name);
}"
    font-size: 14px tab-size: 4 show-line-numbers: true readonly: false
    @input: "on_code_input"
}
```

The designer (`huiyu-gui-designer`) uses a `Code` as its editing area; see the example app's
`ac/code_editor` page for a runnable demo.

## Supported languages (only four)

`language` (alias `lang`) is resolved by `CodeLang::from_str`; **anything unrecognised falls back to
`plain`** (no highlighting):

| Value | Language | Line comment prefix | Aliases |
|-------|----------|---------------------|---------|
| `rust` | Rust | `//` | `rs` |
| `ui` | Huiyu `.ui` DSL | `#` | `huiyu`, `dsl` |
| `toml` | TOML | `#` | `cargo` |
| anything else | Plain (no highlighting) | — | — |

::: warning No python / javascript / go
`language: python` does not error but silently degrades to `plain` (no colouring). The language
table is a framework decision; adding a language requires extending `CodeLang` and `tokenize`,
not a DSL-side setting.
:::

## Attributes (DSL)

This is the complete set actually read by the factory arm (matching the `Code` entry in
`catalog.rs`):

| Attribute | Description | Default |
|-----------|-------------|---------|
| `text` / `value` / `code` | Full source text (synonyms, any one works) | empty |
| `language` / `lang` | Language key from the table above | `plain` |
| `font-size` | Font size in px | 14 |
| `line-height` | Line height in px; when `<=0`, computed as `font-size * 1.5` | automatic |
| `tab-size` | Spaces inserted for Tab (minimum 1) | 4 |
| `show-line-numbers` | Whether to show the line-number gutter | true |
| `readonly` / `read-only` | Read-only | **true** |
| `font-family` | Font family (**must be monospace**, see below) | `Consolas` |
| `background-color` | Editor background | `#1e1e23` |
| `color` | Normal text foreground | `#d2d6de` |
| `keyword-color` / `type-color` / `func-color` / `string-color` / `number-color` / `comment-color` | Colours for six token classes | VSCode dark palette |

Runtime `set_attr` (binding pushes / `set_widget_attr`) additionally accepts:

| Attribute | Description |
|-----------|-------------|
| `path` / `file` / `source-file` | Pass a file path; the framework infers the language from the **extension** (`CodeLang::from_path`), so the app need not maintain a mapping table. |

::: warning These cannot currently be set from DSL
`property-color` (property tokens), `punct-color` (punctuation), `current-line-color` (current-line
background), `selection-color` (selection background), `scrollbar-color`, and the line-number
gutter foreground / background are all `pub` fields of `Code`, but **neither the factory arm nor
`set_attr` reads them** — writing them in `.ui` is silently ignored. To change them, construct the
widget in Rust and assign the fields directly (or add both paths in a later enhancement).
:::

## Events

| DSL | When | `value` |
|-----|------|---------|
| `@input` | After every insert / delete, every editing key, and after a **text-selection drag lands** | **full text** |
| `@select` | After press-drag extends a selection and release leaves it non-empty | selected text |
| `@focus` | Click to focus (**only when `readonly: false`**; read-only boxes neither take focus nor emit this) | — |
| `@blur` | Editable widget loses focus (text is not cleared, no extra `@change`) | — |

::: warning `Code` has no `@keydown` / `@keyup`
Named key dispatch is handled centrally by the registry's `dispatch_key_event`, whose list contains
only `Input` / `TextArea` / `RichEditor` (plus ScrollView's inner forwarding), **not `Code`** —
writing `@keydown` will not fire. Code keypresses only appear as edit results (`@input`). To observe
raw keys, use `@globalkeydown` / `@globalkeyup` on a root container.
:::

::: warning Editing use requires an `@input` callback
`Code` is **not** in the framework's widget→model reverse-write list (`get_input_bindings` covers
only `Input` / `TextArea` / `CheckBox` / `Switch` and their host-inner counterparts). Thus
`text: {{field}}` is model→view only: edits in the view **do not write back to the model**. An
`@input: "on_xxx"` callback must assign `event.text()` back to the field — this is exactly what the
designer does (`on_code_input` writes back `current_code_text`). Omitting it gives "you can type,
but the next binding replay overwrites the content".
:::

## Interaction

- **Click**: when not read-only, focus and place the caret at the click position `(line, column)`;
  when read-only, do not take focus but still allow wheel browsing.
- **Keys**: `Enter` inserts a newline, `Tab` inserts `tab-size` spaces, `Backspace` / `Delete`,
  arrow keys / `Home` / `End` (line start / end). Any insertion first replaces a non-empty selection.
- **Shortcuts**: `Ctrl+A` select all, `Ctrl+C` copy, `Ctrl+X` cut, `Ctrl+V` paste via
  `platform::clipboard_put/get` (same encoding as `Input`).
- **Mouse drag**: press-drag extends a selection (`@select`); if `draggable` is also declared and
  the press lands in an existing non-empty selection, the drag bus takes over (see below).
- **Wheel**: with the cursor inside, scrolls `scroll_y` (clamped to `[0, content height - box
  height]`); a scrollbar appears at the right edge on overflow.
- **Gutter width** = digit count of total lines x glyph width + font size. Long / multiline content
  is clipped to the content box and never spills onto siblings.

## Text-selection drag

Shares the same bus hooks as `TextArea` / `RichEditor` / `Input`, with identical read-only guarding:
declaring both `draggable: true` and `drop-target: true` gives "drag inside the box = move the
selection, drag to another box = copy and insert" without any `@drop` code.

Coordinate inversion uses three scalars cached at render time
(`dnd_geom = (glyph width, content absolute x, effective line height)` — sufficient under strict
monospace), so drag hit testing requires the `Code` to have rendered **at least one frame**.
Same-source moves apply `(line, column)` three-branch offset corrections (same-line selection /
cross-line last line / drop point below the selection). See [Drag and drop](drag_drop.md).

## Monospace assumption and fonts

Caret column, selection highlight and gutter width all assume `glyph width = measured width of "0"`
and compute `column * char_w`, i.e. **strictly monospace**. If `font-family` names a proportional
font (such as the default Chinese font), Latin text may still roughly align, but Chinese / full-width
characters shift globally (selection and caret appear misaligned). Specify a monospace family
explicitly when mixing scripts.

## Writing code in `.ui` (two hard limits)

1. **No double quotes inside string values**: the DSL lexer swallows `"…"` as one token (internal
   newlines and braces are preserved verbatim) but does **not** support `\"` escaping — an inner
   `"` ends the string and the remainder is parsed as a new attribute. Avoid `"…"` when
   demonstrating Rust / C snippets (use character literals or a different snippet).
2. **`Code::set_text` does not unescape `\n` into newlines** (`TextArea` / `RichEditor` do):
   writing `"line1\nline2"` displays the backslash. For multiline demos use a **real multi-line
   string**:

```qml
Code {
    language: ui readonly: true font-size: 13px background-color: #1e1e23
    text: "Window {
    width: 400px height: 200px
    # Comments are recognised by #, strings by double quotes
    Label { text: hello }
}"
}
```

## Rust API

| Method | Description |
|--------|-------------|
| `set_text(&str)` | Rewrite the full text (and invalidate old selection coordinates) |
| `set_language(CodeLang)` | Switch language and invalidate the whole per-line colouring cache |
| `insert_char(c)` / `insert_str(&str)` / `backspace()` / `delete_forward()` | Editing primitives (replace selection first) |
| `move_cursor(key)` / `handle_key(key)` / `set_cursor_from_click(x, y, render)` | Caret and named keys |
| `has_nonempty_selection()` / `clear_selection()` / `select_all()` / `get_selected_text()` / `delete_selection()` | Selection primitives |
| `content_height()` / `scroll_by(delta)` / `set_focused(bool)` | Scrolling and focus |
| `tokenize(line, lang)` (free function) | Tokenise one line into `(segment, class)` pairs whose concatenation restores the original text |

Colouring is cached **per line text** (`tokens_cached`, fully cleared beyond 8192 lines to prevent
unbounded growth), so scrolling / redrawing identical lines performs no re-tokenisation.

## Related components

- [Input](input.md) (single line)
- [Textarea](textarea.md)
- [Richtext](richtext.md)
- [Drag and drop](drag_drop.md)
