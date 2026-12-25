# Input

## Overview

The Input widget captures content via mouse or keyboard — the most basic form-field wrapper. Supports placeholder hints, prefix/suffix icons, one-click clear, password mode and more.

## Code examples

### Basic usage

```qml
Input {
    width: 200px
    height: 36px
    font-size: 14px
    placeholder: "Input placeholder"
    @change: "on_input_change"
}
```

```rust
#[callback]
async fn on_input_change(&mut self, event: &Event) {
    let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Input changed: {}", text);
}
```

### Prefix / suffix icons

`prefix-icon` / `suffix-icon` accept image resource paths (URL values).

```qml
Input {
    width: 240px
    height: 36px
    placeholder: "Search"
    prefix-icon: "assets/image/b.png"
    prefix-icon-width: 16px
    prefix-icon-height: 16px
}
```

### Clear and password input

```qml
Input {
    width: 240px
    placeholder: "Password"
    password: true            # password mode: content masked with dots
    show-password-icon: true  # shows an "eye" toggle on the right, switching between plain/dots
    clearable: true           # hover shows a one-click clear button when there is content
    maxlength: 20
}
```

Password mode is controlled by three decoupled attributes:

- `password`: whether it is a password field (content masked with dots by default).
- `show-password`: **whether to present as plain text** (`true` = show plainly, `false` = dot mask); it is also the **initial value** of the actual toggle state after the user clicks the eye button.
- `show-password-icon`: **whether to show the "eye" toggle button on the right**. Without it there is no button and the password state is statically decided by `show-password`.

```qml
# Present as plain text directly, no toggle button
Input { placeholder: "Password" password: true show-password: true }
```

### Custom eye icons

When `show-password-icon: true` shows the toggle button, the plain-state and masked-state icons can be customized separately with glyphs (text / emoji); unset, they fall back to the built-in programmatic eye (masked state includes a slash).

```qml
Input {
    placeholder: "Password"
    password: true
    show-password-icon: true
    password-hidden-icon: "👁"   # icon shown in masked state (currently hidden)
    password-visible-icon: "🙈"  # icon shown in plain state (currently visible)
}
```

### Readonly and disabled

```qml
Input { value: "Readonly content"  readonly: true }
Input { value: "Disabled content"   disabled: true }
```

### Controlled value binding (two-way data)

`value` can bind a model field directly (`{{text}}`): after every event dispatch the framework replays bindings, brushing the latest value back into the input; suited to search boxes, form echoes, etc.

```qml
Input {
    value: {{keyword}}
    clearable: true
    @input: "on_search"
}
```

```rust
#[callback]
async fn on_search(&mut self, event: &Event) {
    // fetch the current text in real time (@input fires on every keystroke)
    self.keyword = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("").to_string();
}
```

### Three framework guarantees on binding write-back (automatic, no app-side snapshots)

Controlled binding runs in two directions: **model → box** (every callback round replays `{{}}`, ending in `Input::set_attr`) and **box → model** (`sync_bindings_to_view` on the keystroke path). Both take the view lock in **yield mode** — render frames use `try_lock` and skip a frame while a callback is in flight rather than block the picture — so each direction has one edge that needs closing, and the framework now closes both:

**① A yielded write-back is always replayed**
Previously, if the box → model step yielded to a held lock, the stance was "the next keystroke will make up for it". But when the user **finishes typing and stops**, the model stays stale forever, and the next model → box replay then overwrites the box with that stale value. Now the full snapshot taken before yielding is filed in a per-view pending table and **unconditionally replayed once** the moment the next callback actually owns the view lock — and it runs *before* the callback body, so `@input` sees the text the user already typed. A successful write-back voids the entry, and `unregister`ing the view reclaims it. Pages with no input edits are untouched: the steady path costs one atomic read.

**② A box being edited under focus is not overwritten by replay**
`Input` keeps an internal `editing` latch, true only when the box is **focused** and its content was **typed / deleted / cleared since the last accepted push**. Binding replay skips the `value` overwrite for a "focused and dirty" box, and the caret is not thrown to the end either. The latch resets when the box **regains focus** or a push is accepted. Blurring does **not** clear it — the latch also carries the "the text in the box belongs to the user" meaning used by the third guarantee below. Applications no longer need a per-input "last synced value" snapshot. This guard is permanently enabled (the old `HYGUI_INPUT_EDIT_GUARD` environment variable has been removed; only the in-process bypass remains).

**③ Delivery and write-back each have a boundary**

- **A refused push is not delivery.** Min replay skips re-pushing unchanged fields via a per-field value stamp, and that stamp means "this value was *actually accepted* by the widget". Guard ② rejects pushes — if a rejected push were still stamped as delivered, a later model change back to the same value would be skipped entirely and the box would stay stale **forever** (the field symptom: in one callback the `{{status}}` label refreshes while the `{{meeting_id}}` input keeps the old text). Now a push refused by the guard **does not count as delivery**: its stamp is dropped and the next replay retries.
- **An untouched box never writes back.** `sync_bindings_to_view` runs before every keystroke / key release / click dispatch. If *every* `Input` handed over its full text unconditionally, a stale box the user never clicked could write the old value back over the model — cancelling the value that had just been delivered. So only boxes whose `editing` latch is set (the user really edited them) take part in write-back; the text in an untouched box is just the model's echo and carries no new information.

```rust
// read-only query of the current edit state (no dirty flag, no forced repaint)
let editing = global_api::peek_widget_by_id::<Input, _, _>("nick", |i| i.is_editing());
```

Three escape hatches — hitting any one restores the plain overwrite (behaviour identical to before the change, verbatim):

- outside the `{{}}` replay scope — an explicit app-side `set_widget_attr(id, "value", ..)` always forces the text in;
- the box is unfocused, or nothing changed since it gained focus;
- in-process bypass `WidgetFactory::set_input_edit_guard(false)` (the old `HYGUI_INPUT_EDIT_GUARD=0` environment variable has been removed).

::: warning Known trade-off
Normalising in the `@input` callback and writing the result back to the model (stripping illegal characters, case folding, truncating over-length input) will **not** land in the box while it keeps focus; it takes effect on blur or at the next accepted push. For immediate echo, call `set_widget_attr` explicitly inside the callback (outside the replay scope, so it always writes). `TextArea`'s `text` follows the same rule — see [Textarea](textarea.md).
:::

## Input Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| placeholder | Placeholder hint text | string | — | — |
| value | Initial input content | string | — | — |
| font-size | Text size | number (px) | — | 14 |
| prefix-icon | Prefix icon (image path) | url | — | — |
| prefix-icon-width / prefix-icon-height | Prefix icon size | number (px) | — | — |
| suffix-icon | Suffix icon (image path) | url | — | — |
| suffix-icon-width / suffix-icon-height | Suffix icon size | number (px) | — | — |
| clearable | Whether the one-click clear button shows | boolean | true / false | false |
| readonly | Read-only | boolean | true / false | false |
| disabled | Disabled | boolean | true / false | false |
| password | Password mode (content masked with dots) | boolean | true / false | false |
| show-password | Present as plain text (initial state; toggled by the eye button) | boolean | true / false | false |
| show-password-icon | Whether to show the right-side "eye" toggle button | boolean | true / false | false |
| password-hidden-icon | Custom masked-state icon glyph (text/emoji); built-in eye when unset | string | — | — |
| password-visible-icon | Custom plain-state icon glyph (text/emoji); built-in eye when unset | string | — | — |
| maxlength / minlength | Content length limits | number | — | — |
| background-color | Input background colour | string | colour value | theme |
| color | Text colour | string | colour value | theme |
| placeholder-font-color | Placeholder text colour | string | colour value | theme |
| placeholder-font-size | Placeholder font size | number (px) | — | same as font-size |
| border-width | Border width | number (px) | — | — |
| border-color | Border colour | string | colour value | — |
| border-radius | Corner radius | number (px) | — | — |
| :hover block | Hover-state styles (background-color / border-color) | — | colour values | theme |

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `id` | DSL identifier for imperative lookup | string | — |
| `name` | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | Minimum size | number (px) | 0 |
| `max-width / max-height` | Maximum size | number (px) | — |
| `margin` | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | Visibility (instance retained) | boolean | true |
| `hidden` | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `Case / When / Else` | Component-form conditional branches, desugared into hidden at parse time | expression | — |
| `background / background-color` | Background colour / gradient (quote gradient values) | string | theme |
| `color` | Foreground / text colour | string | theme |
| `font-size` | Font size | number (px) | theme |
| `font-family` | Font family | string | theme |
| `font-weight` | Font weight | string | normal |
| `line-height` | Line height | number | — |
| `border` | Border shorthand: width + style + colour | string | — |
| `border-width` | Border width | number (px) | — |
| `border-color` | Border colour (quote gradient values) | string | — |
| `border-radius` | Corner radius | number (px) | 0 |
| `box-shadow` | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | Whether draggable | boolean | false |
| `drop-target` | Whether acts as a drop target | boolean | false |
| `elide` | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | Whether in Tab focus chain | boolean | per component |
| `tab-index` | Focus order overriding tree order | number | — |
| `accessible-name` | Accessibility name | string | — |
| `accessible-role` | Accessibility role | string | — |
| `accessible-hidden` | Hide from accessibility tree | boolean | false |
| `action` | Declarative action reference key (action id) | string | — |
| `stop-propagation` | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | Per-side padding, overrides padding shorthand | number (px) | 0 |

## Input Events

`Input` actually dispatches these 10 events (per the source `WidgetRegistry` emission logic):

| Event | When | Callback |
|--------|----------|----------|
| @click | Every click on the input **body**, including repeated clicks while already focused. Dedicated step/clear/password-toggle sub-areas do not fire it | no value; `event.widget_id` is the component id |
| @focus | Click focuses the input and it was **not** focused before | no value; `event.widget_id` is the component id |
| @blur | Input loses focus (clicking elsewhere, intercepted by an overlay, etc.) | no value |
| @keydown | While focused, **any key press** fires (independent of text change; one keystroke fires once) | `event.value` = key name with modifier prefix (e.g. `"a"`/`"Enter"`/`"Ctrl+c"`/`"Shift+ArrowUp"`) |
| @keyup | While focused, **any key release** fires | `event.value` = key name (same encoding scheme as @keydown) |
| @input | Every text change (typed characters, backspace/delete/arrows/Home/End editing keys, IME commit) | `event.value` = current text |
| @change | On **blur**, only if content changed since focus (Element semantics) | `event.value` = current text |
| @confirm | **Enter key** pressed while focused (single-line submit; no newline inserted, text unchanged) | `event.value` = current text |
| @clear | The `clearable` button clears the content | no value (text already cleared) |
| @select | Mouse drag-selects text inside the input and releases, forming a selection | `event.value` = selected text |

```qml
Input {
    placeholder: "Type here"
    clearable: true
    @click: "on_input_click"
    @focus: "on_input_focus"
    @blur:  "on_input_blur"
    @keydown: "on_input_keydown"
    @keyup: "on_input_keyup"
    @input: "on_input_input"
    @change: "on_input_change"
    @confirm: "on_input_confirm"
    @clear: "on_input_clear"
    @select: "on_input_select"
}
```

```rust
// Events with value (@input / @change)
#[callback]
async fn on_input_change(&mut self, event: &Event) {
    let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Input value = {}", text);
}

// Key events (@keydown / @keyup): value is the key name, with modifier prefixes
#[callback]
async fn on_input_keydown(&mut self, event: &Event) {
    let key = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Input keydown = {}", key);
    // Shortcut matching: match combo names directly (prefix order fixed Ctrl+Shift+Alt+, letters lowercased)
    match key {
        "Ctrl+a" => info!("[zoo] select-all shortcut"),
        "Ctrl+Shift+k" => info!("[zoo] three-part combo"),
        "Escape" => info!("[zoo] close"),
        _ => {}
    }
}

// Events without value (@click / @focus / @blur / @clear) may omit the parameter
#[callback]
async fn on_input_focus(&mut self) {
    info!("[zoo] Input focused");
}
```

::: tip @input / @change / @confirm split (same as Element)
- `@input`: fires on every text change — good for real-time linkage (search suggestions).
- `@change`: fires once only on **blur**, and only if content changed since focus — good for submit/validate. The framework snapshots the text at focus and compares on blur to decide dispatch; focusing then blurring without edits does not fire `@change`.
- `@confirm`: fires on Enter (whether or not text changed) — good for "press Enter to submit" in search boxes/forms; it doesn't blur, so it won't trigger `@change`.
:::

::: tip @keydown / @keyup vs @input
- `@keydown`/`@keyup`: raw keyboard events, fired for **any** key press/release (function keys use fixed names `Enter`/`ArrowUp`/`Escape`…, printable keys use the character itself), independent of text change. Good for shortcuts, `Escape` custom close, key interception.
- **Combo encoding**: with Ctrl/Shift/Alt held, value is prefixed in fixed order `Ctrl+Shift+Alt+key` (e.g. `"Ctrl+c"`, `"Shift+ArrowLeft"`, `"Ctrl+Alt+Delete"`); letters lowercase, no prefix when no modifiers (compatible with old behaviour). @keyup carries the modifier snapshot at release, encoded the same way.
- `@input`: fires only when text **actually changes** — good for real-time linkage (search suggestions).
- One keystroke's order: `@keydown` → (if text changed) `@input` → `@keyup`. For character input only, `@input` fits better; to catch keys that don't change text (arrows, Esc, modifier combos) use `@keydown`.
:::

::: warning Notes
- Enter (@confirm) fires only when **not readonly, not disabled** and focused; `readonly`/`disabled` inputs intercept the keyboard, never producing `@confirm`.
- `@keydown`/`@keyup` fire whenever the widget is focused and **not disabled** (`readonly` still fires — they're raw key events, unaffected by readonly interception).
- `@click` / `@focus` / `@blur` / `@clear` carry no `value`.
:::

::: tip disabled / readonly behaviour
- `disabled: true`: no click response, **does not** fire `@click` / `@focus`.
- `readonly: true`: clicking still focuses and fires `@click` / `@focus`, but keyboard input is intercepted, never producing `@input` / `@change`.
:::

## Runtime methods (imperative)

| Method / property | Description |
|------|------|
| `set_text(&str)` | Set content at runtime (also via `set_widget_attr(id, "value", ..)`) |
| `select_all()` | Select all current text |
| `insert_char(c)` / `backspace()` / `delete()` | Text editing; with a non-empty selection, deletes the selection first |
| `is_editing()` | Whether the box is "focused and being edited" (read-only; see "Three framework guarantees on binding write-back" above) |
| `is_readonly` / `is_disabled` | Readonly still focuses and fires `@click` but intercepts input; disabled ignores clicks and never fires `@click` / `@focus` |

## Text-selection dragging (framework-managed)

Declare both `draggable: true` and `drop-target: true` on an `Input` and selected text becomes a draggable item with zero `@drop` code:

```qml
Input { value: "Select some text and drag it" draggable: true drop-target: true width: 320px }
Input { placeholder: "Drag the selected text here → copy-insert" draggable: true drop-target: true width: 320px }
```

- **Drop elsewhere in the same box** = move in place (delete the original selection → correct the landing point by the offset); **drop into another text box** = copy-insert at the landing cursor (source unchanged).
- **Yield rule**: a drag starts only when the press lands inside an **existing non-empty selection**; presses outside still use native "drag to extend selection" — the two drag modes yield to each other automatically.
  This check is woven into both top-level press and host content click (children inside a `ScrollView`).
- **Readonly protection**: a `readonly` box is neither moved nor accepts copy-insert; shares the same bus hooks as `TextArea` / `RichEditor` / `Code`, semantics identical verbatim.
- After a move/copy lands, the framework **re-dispatches `@input`** (payload is the post-drag full text), the same chain as per-keystroke input. That event is the **sole entry** for model sync: `Input` / `TextArea` rely on it to push changes back to view fields (the release-time `sync_bindings_to_view` then completes the "model→view" correction from the widget's current text); `Code` is **not** in `get_input_bindings`' reverse write-back list and can only be written back through this `@input` callback.

Coordinate back-calculation uses per-character prefix widths cached **at render time** (a 1D version of `TextArea.cached_layout`), so drag hit-testing needs at least one rendered frame. Full mechanism: [Drag & drop](drag_drop.md); runnable demo at the bottom of the example app's `ac/input` page.

## See also

- [Textarea](textarea.md)
- [Code](code.md)
- [Select](select.md)
- [Radio](radio.md)
