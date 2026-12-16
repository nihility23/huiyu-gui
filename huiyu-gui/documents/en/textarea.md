# Textarea

## Overview

`TextArea` is for multi-line text input. Its height can be computed from `rows`; it supports a
placeholder, read-only mode and automatic wrapping.

## Code examples

### Basic usage

```qml
TextArea {
    width: 300px
    rows: 3
    font-size: 14px
    placeholder: "TextArea placeholder"
    @change: "on_textarea_change"
}
```

### Initial content and line height

```qml
TextArea {
    width: 300px
    height: 120px
    value: "Line 1\nLine 2"
    line-height: 22px
    wrap: true            # wrap long lines automatically (on by default)
    readonly: true
}
```

## TextArea attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `placeholder` | Placeholder text | string | — | — |
| `value` | Initial content | string | — | — |
| `rows` | Visible row count (height computed from line height when set) | number | — | — |
| `line-height` | Line height | number (px) | — | — |
| `wrap` | Whether to wrap long lines | boolean | true / false | true |
| `readonly` | Whether read-only | boolean | true / false | false |
| `font-size` | Text size | number (px) | — | 14 |
| `border-width` | Border width | number (px) | — | — |
| `border-color` | Border colour | string | colour value | — |
| `border-radius` | Corner radius | number (px) | — | — |
| `scroll-easing` | Progressive scroll easing: wheel / touch step-in tweens catch up | string | `on` / `off` | `on` |
| `scroll-inertia` | Fling inertia: after continuous scrolling, glide with exponential decay | string | `on` / `off` | `on` |
| `scroll-on-set` | View behaviour after programmatic text changes (`set_text` / bound `value: {{field}}`): `keep` leaves the view in place, `end` scrolls to bottom, `caret` scrolls to the caret | string | `caret` / `keep` / `end` | `keep` |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions. Events are listed
> in the `Events` section below and in [ReadMe-en §6.1](../../../ReadMe-en.md).

## TextArea events

`TextArea` actually dispatches four events (see `WidgetRegistry`):

| Event | When | Callback argument |
|-------|------|-------------------|
| `@focus` | Click focuses the text area and it was not already focused | no value |
| `@blur` | Focus is lost | no value |
| `@input` | Every text change (typing, Enter newline, Backspace / Delete / arrow keys, IME commit) | `event.value` = current text |
| `@change` | **On focus loss**, only if content changed since focus was gained (Element semantics) | `event.value` = current text |

```qml
TextArea {
    placeholder: "Message..."
    @focus:  "on_ta_focus"
    @blur:   "on_ta_blur"
    @input:  "on_ta_input"
    @change: "on_ta_change"
}
```

::: tip `@input` vs `@change` (same as Element)
- `@input` fires on every text change, including Enter newlines.
- `@change` fires once only on **blur** when content differs from the snapshot taken at focus time.
:::

::: warning
- Unlike single-line `Input`, `TextArea`'s **Enter inserts a newline** (no submit event) and it does
  **not** dispatch `@clear` / `@select`.
:::

::: tip Selection and deletion
- `Ctrl+A`, `Shift+arrow` or drag selects text; `Backspace` / `Delete` then remove the **whole
  selection** first (even if the caret is at a text boundary).
- An empty selection (start == end) is not a selection and deletes a single character normally.
:::

## Runtime methods

| Method | Description |
|--------|-------------|
| `set_text(&str)` | Set content at runtime (literal `\n` in DSL is restored to a real newline). **Moves the caret to the end**, but the view follows the caret only when this box is focused unless `scroll-on-set` is configured; an unfocused programmatic edit leaves the view in place |
| `scroll_to_end()` | Public "scroll to bottom" entry without a `render` context: clamps `scroll_y` to the new max scroll on the next frame, so growing content (e.g. appended lines) reaches the bottom exactly |
| `scroll_to_cursor()` | Public "scroll to caret" entry without a `render` context: follows the caret using cached soft-wrapped visual lines (also works for mid-text inserts / selection jumps); falls back to logical lines when the cache is not ready |
| `select_all()` | Select all (caret moves to end of text) |
| `insert_char(c)` / `backspace()` / `delete()` | Text editing; a non-empty selection is deleted first, then boundary guards apply |
| `is_editing()` | Whether the box is "focused and being edited" (read-only; fetched via `global_api::peek_widget_by_id::<TextArea, _, _>`, see the tip below) |
| `is_readonly` | Read-only: blocks keyboard input and produces no `@input` / `@change` |

::: tip Binding replay won't wipe what you're typing
`text: {{…}}` replay follows exactly the single-line `Input` rule: while this box is **focused** and its content **changed since the last accepted push**, replay skips the `text` overwrite and leaves the caret alone; **regaining focus** or an accepted push releases the latch (blur does not). A box → model write-back that yielded to the renderer is replayed on the next callback round; only a push that was not refused counts as delivery (a refused one is retried next round). Full semantics and the three escape hatches (the guard is permanently enabled; the old `HYGUI_INPUT_EDIT_GUARD` environment variable has been removed, an in-process bypass remains): [Input](input.md), "Three framework guarantees on binding write-back".

Read-only query of the current edit state (no dirty flag, no forced repaint):

```rust
let editing = global_api::peek_widget_by_id::<TextArea, _, _>("msg", |t| t.is_editing());
```
:::

::: tip Two ways to scroll to the bottom
- **Declarative**: set `scroll-on-set: "end"` so every `set_text` / binding replay scrolls to the
  bottom without a callback.
- **Imperative**: in a `#[callback]`, call
  `global_api::with_widget_by_id::<TextArea, _>("id", |ta| ta.scroll_to_end())` (the box needs an
  `id:`). `Code`, `RichEditor` and `Input` provide the same `scroll_to_end` / `scroll_to_cursor`
  methods (`Input` scrolls horizontally). "Scroll to caret" takes precedence in their semantics;
  `scroll-on-set` is a DSL switch only on `TextArea`.
:::

## Scroll easing and inertia

TextArea's built-in vertical scrolling (mouse wheel / Android touch drag synthesising wheel deltas)
uses the same scroll animation state machine as [ScrollView](scrollview.md) by default (FOLLOW catch-up
plus fling inertia):

| Interaction | Behaviour | Switch |
|-------------|-----------|--------|
| wheel step / touch drag | delta first feeds an animation target, then an exponential smoothing curve catches up | `scroll-easing` |
| release after continuous scrolling | sample final velocity and glide with exponential decay (no bounce at edges) | `scroll-inertia` |
| dragging the right scrollbar thumb | 1:1 direct positioning; cancels and discards scroll animation to avoid double speed | — |

With both `scroll-easing: "off"` and `scroll-inertia: "off"`, behaviour reverts to the old "instant
positioning" (one step per wheel notch, no tweens). Scroll bounds are clamped by measured content
height: when content does not overflow, the wheel is not consumed and outer page scrolling takes
over; nested inside a ScrollView, the host's `scroll-speed` multiplier is shared and the host drives
the scroll animation frame by frame.

## Text-selection drag (handled by the framework)

Declare both `draggable: true` and `drop-target: true` on a `TextArea` for IDE-like selection drag
with zero `@drop` code:

- Select text and drag it **within the same box** to move it in place; drag it to **another** text
  box to copy and insert at that caret (source unchanged).
- Dragging starts only when the press lands in an **existing non-empty selection**; presses outside
  it keep the native "drag to extend selection" behaviour. The hand-off is wired into both the
  top-level press path and host content clicks (widgets inside a `ScrollView`), so text areas inside
  scroll containers work too.
- A `readonly` box neither gives up text nor accepts copied insertions.

The drag bus hook provides only `(x, y)` and no `render`, so `TextArea` caches per-visual-line prefix
pixel widths at **render time** and uses them at interaction time to invert the drop point and
selection bounding box (drag hit testing therefore requires at least one rendered frame). See
[Drag and drop](drag_drop.md).

## Related components

- [Code](code.md)
- [Input](input.md)
- [Label](label.md)
