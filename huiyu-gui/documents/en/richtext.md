# RichEditor

## Overview

The RichEditor targets styled multi-line text input. On top of the `TextArea` editing engine (flat text + character-index cursor/selection, soft wrap, click hit-testing, keyboard, scrolling, IME) it layers a **style model** and draws its own **multi-row grouped toolbar** inside the widget (wangEditor-style; icons are hand-drawn vector shapes using rect/line/triangle/circle/text primitives, no font emoji). It supports:

- Character styles: **bold / italic / underline / strikethrough / text colour / highlight / font size / font family**;
- Paragraph layout: **left / center / right / justify**, **unordered (bullet) / ordered (numbered) lists**, **heading levels (Heading 1–4, paragraph-level font-size multiplier + bold)**;
- Inline **links** (Ctrl+K opens an in-widget mini input row to enter the URL);
- **Inline images** (image button → dispatches `@image` → the View opens the OS native file picker → inserted back at the cursor);
- **Inline tables** (table button → dropdown grid to pick rows/columns → inserts an editable table with independently editable cells);
- **Undo / redo** (snapshot history stack; Ctrl+Z / Ctrl+Y, or toolbar ↶ / ↷ buttons).

> **Code / quote** in the toolbar are **visual placeholders** (clickable with hover/icons, but not fully implemented yet). **Body / font size / font / table** are wired to dropdown menus and fully functional.

> Bold / italic use real glyphs (the renderer shapes by `Weight` / `Style`; missing italic glyphs are synthesized automatically); underline / strikethrough are thin rectangles hand-drawn by the widget along each character run's baseline.

## Code examples

### Basic usage

```qml
RichEditor {
    name: "editor"          # lets WidgetFactory imperative APIs hit it by name
    width: match_parent
    height: 0
    weight: 1
    rows: 12
    font-size: 15px
    placeholder: "Start typing, select text, then use the buttons above to style it…"
    @image: "on_pick_image"
    @change: "on_content_change"
}
```

### Initial content and appearance

```qml
RichEditor {
    name: "intro"
    width: 480px
    height: 240px
    value: "First paragraph\nSecond paragraph\nThird"   # \n means a line break
    line-height: 24px
    readonly: false
    background-color: #ffffff
    color: #1f2329
    border-width: 1px
    border-color: #dcdfe6
    border-radius: 6px
}
```

## RichEditor Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| name / id | Component name for `global_api::richtext_*` lookup by name | string | — | empty |
| placeholder | Hint shown when content is empty | string | — | — |
| value | Initial plain text (`\n` for line breaks) | string | — | empty |
| rows | Visible row count (height computed from line height; can be overridden by layout with `height: 0 + weight`) | number | — | — |
| font-size | Body font size | number (px) | — | 14 |
| line-height | Line height | number (px) | — | widget default |
| readonly | Read-only | boolean | true / false | false |
| background-color | Background colour | color | colour value | #ffffff |
| color | Body foreground colour | color | colour value | dark grey |
| border-width | Border width | number (px) | — | — |
| border-color | Border colour | color | colour value | — |
| border-radius | Corner radius | number (px) | — | — |
| scroll-easing | Smooth scrolling (easing) toggle: wheel/touch per-notch input tweens toward the target | string | `on` / `off` | `on` |
| scroll-inertia | Inertia (fling) toggle: after continuous scrolling, coasts with exponential decay | string | `on` / `off` | `on` |

> `RichEditor` is the DSL tag; the alias `RichText` is also accepted (`"RichEditor" | "RichText"` inside `create_widget`).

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

## Toolbar interactions

The toolbar is drawn at the top of the widget as a **two-row grouped** grid (hand-drawn vector icons), left to right by group:

**Row 1**

| Button | Action |
|------|------|
| Body ▾ / Size ▾ / Font ▾ | Dropdown menus: **Body** switches paragraph heading level (Body / Heading 1–4, size multiplier + bold; applies to every paragraph in the selection); **Size** sets a run-level font size on the selection (or pending-input style); **Font** sets the font family likewise. The current value is highlighted in the menu |
| **B** | Toggle **bold** on the selection (without a selection it toggles the "pending-input style", applied to subsequent typing) |
| **I** / **U** / **S** | Toggle **italic** / **underline** / **strikethrough** |
| A (text colour) | Opens the **text colour** palette: click a swatch to apply to the selection; the first swatch is "clear"; without a selection it applies to the pending-input style |
| A (highlight) | Opens the **background highlight** palette, same behaviour |
| Bullet / Numbered | Toggle **unordered / ordered list** on the cursor's paragraph |

**Row 2**

| Button | Action |
|------|------|
| Left / Center / Right / Justify | Set the **alignment** of the cursor's paragraph (justify currently renders approximately as left-aligned) |
| Link | Enters link-entry mode (in-widget mini input row); Enter commits, Esc cancels |
| Image | Dispatches the `@image` event; the View opens the native file picker |
| Table ▾ | Expands an 8×8 rows×columns grid dropdown; hover previews, click inserts an **editable table** of that size (on its own line) |
| Code </> / Quote | **Visual placeholders** (clickable, not functional yet) |
| ↶ / ↷ | **Undo / redo** (shown in a light disabled state when no matching history exists) |

Style buttons that apply to the current selection show a highlighted background; small colour bars under the text/highlight colour buttons show the currently active colour. Toolbar hit-testing works even before `is_focused`, i.e. **clicking the toolbar before selecting text** also works.

### Keyboard shortcuts

| Shortcut | Action |
|--------|------|
| Ctrl+B / Ctrl+I / Ctrl+U | Bold / italic / underline |
| Ctrl+K | Enter link-entry mode |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+A | Select all |
| Ctrl+C / Ctrl+X / Ctrl+V | Copy / cut / paste (system clipboard) |
| Arrow keys / Home / End / Shift+Arrows | Cursor movement and selection extension |
| Enter / Backspace / Delete | New line / backspace / delete (Enter in a list paragraph inherits the paragraph type) |

### Table cell editing

After inserting a table, the first cell automatically enters editing mode (`table_focus`); cell input is independent of the main text cursor flow:

| Action | Effect |
|--------|------|
| Type characters / Backspace | Edit the focused cell's text |
| Tab / Shift+Tab | Cycle focus between cells (end ↔ first) |
| ↑ / ↓ / ← / → | Move focus in the cell matrix |
| Esc | Exit cell editing, restore the document cursor |
| Click a cell | Hit and focus it directly (clicking outside the table clears cell focus) |

## RichEditor Events

`RichEditor` actually dispatches these 6 events (per source `WidgetRegistry`):

| Event | When | Callback |
|--------|----------|----------|
| @focus | Content area clicked and focus gained, when previously **not** focused | no value |
| @blur | Focus lost | no value |
| @input | Every text change (typing, newline, delete, IME commit, etc.) | `event.value` = current **plain text** |
| @change | On **blur**, only if content changed since focus (Element semantics) | `event.value` = current **plain text** |
| @select | Drag selection ends | `event.value` = selected text |
| @image | Toolbar image button clicked | `event.value` = widget `name` (lets the View locate the target editor) |

```qml
RichEditor {
    name: "editor"
    @focus:  "on_re_focus"
    @blur:   "on_re_blur"
    @input:  "on_re_input"
    @change: "on_re_change"
    @select: "on_re_select"
    @image:  "on_pick_image"
}
```

::: tip @input vs @change (same split as Element)
- `@input`: fires on every text change and carries the **plain text with styles stripped**.
- `@change`: fires only on **blur**, and only when the content changed since focus.
:::

## Imperative API (`global_api` facade)

Capabilities such as inline image insertion require the View to rewrite editor content. `global_api` offers helpers that hit a `RichEditor` by `name`:

| Method | Description |
|------|------|
| `global_api::richtext_insert_image(name, path) -> bool` | Inline-inserts an image at the cursor of the editor matching `name`; returns `true` on hit and insert, auto marks dirty and repaints |
| `global_api::richtext_get_plain(name) -> Option<String>` | Read-only fetch of the current plain text (e.g. for word count), does not mark dirty; `None` if not found |
| `global_api::richtext_hit_by_name(name, f) -> bool` | Applies an arbitrary imperative rewrite via a `|rich| { … }` closure to the matched editor, then marks dirty and repaints |

## Full example (image picking)

```rust
#[callback]
async fn on_pick_image(&mut self, event: &huiyu_gui_core::event::Event) {
    use huiyu_gui_core::common::global_api::{self, FileDialogMode};

    // @image's event.value carries the editor name
    let editor = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("editor").to_string();
    if let Some(path) = global_api::open_native(
        &FileDialogMode::Open, "Pick an image",
        &[("Images", &["png", "jpg", "jpeg", "bmp", "gif"][..])][..],
    ).await {
        global_api::richtext_insert_image(&editor, &path);
    }
    huiyu_gui_core::common::global_api::get_instance().request_redraw();
}
```

A complete runnable example lives in `huiyu-gui-example` at `view/richtext.rs` (the `ac/richtext` demo page, reachable from the launcher's "Rich Text Editor" card).

## Known boundaries

- **Underline / strikethrough** are thin rectangles hand-drawn per character run, not font decoration lines; the baseline is estimated from font size and may shift slightly at extreme sizes.
- **Bold / italic** depend on the font library having the matching weight / italic glyphs: missing weights fall back to the nearest glyph during shaping; since cosmic-text **hard-filters** candidates by `Style`, when the library has no Italic glyph (typically **Web**, which embeds only msyh.ttc with no italic) the renderer automatically uses the Normal glyph and synthesizes italic with a 14° shear at rasterization (same width as upright, only the outline slants).
- **Inline images** render as blocks on their own line, participate in wrapping and scroll height, but do not participate in per-character text cursor hit-testing.
- **Links** are a text-range attribute, rendered in theme link colour + underline; click behaviour needs business-side handling combined with `@select` or custom code.
- **Text / highlight colour** are character-range attributes (`SpanStyle::color` / `bg_color`); highlight paints a full-line-height rectangle beneath the text; colours set via palette without a selection become the "pending-input style" inherited by later typing.
- **Justify** currently renders approximately as left-aligned (no word-gap stretching) and is kept only as a paragraph attribute.
- **Font size / family** are run-level styles (`SpanStyle::font_size` / `font_family`); values set via dropdown without a selection become the "pending-input style"; family measurement goes through the renderer's `get_text_width_font` to keep cursor/selection x accurate, falling back via shaping when the system lacks the font. **On Web there is only one embedded Microsoft YaHei** — SimSun / SimHei / Arial options in the font dropdown silently fall back to it (no error, but the font appears unchanged).
- **Heading levels** are paragraph-level size multiplier + bold; when combined with run-level `font_size`, the run-level size wins.
- **Inline tables** render as blocks on their own line (`TABLE_MARK`), participate in scroll height but not per-character hit-testing; they use a dedicated cell-editing mode (`table_focus`). `Enter` inserts a newline inside a cell and lines are rendered individually. `TableBlock::merge_cells(r,c,rowspan,colspan)` declares a merge region (out-of-range/overlap rejected; covered cells resolve focus to the anchor and their text is folded into it). Columns are laid out from `col_widths` weights; dragging a vertical border (±4px) resizes the two adjacent columns while keeping their combined width and an 8px minimum.
- **Undo / redo** pushes whole-state snapshots (text/styles/paragraphs/images/tables), one step before every content or style change; history depth caps at 256.

## Smooth scrolling and inertia

RichEditor's built-in vertical scrolling (mouse wheel / Android touch-drag synthesized wheel deltas) is wired by default to the same scroll animation state machine as [ScrollView](scrollview.md) (FOLLOW chasing + fling inertia):

| Interaction | Behaviour | Controlled by |
|------|------|----------|
| Wheel notches / touch drag | Deltas feed the animation target, then chase into place along an exponential smoothing curve | `scroll-easing` |
| Release after continuous scrolling | Samples the final velocity and coasts with exponential decay (no bounce at edges) | `scroll-inertia` |
| Dragging the scrollbar thumb | 1:1 direct positioning; the scroll animation is cancelled and synthetic deltas swallowed meanwhile (prevents 2× speed stacking) | — |

With both `scroll-easing: "off"` and `scroll-inertia: "off"` the old "immediate positioning" behaviour returns (each notch lands in one step, no tweening). Scroll bounds are clamped by the render-measured content height: when content doesn't overflow, the wheel is not consumed and left to the outer page scroll (an older implementation clamped only the lower bound, letting the body scroll out of view past the bottom — fixed). Nested inside a ScrollView it shares the host's `scroll-speed` multiplier, driven per-frame by the host.

## Text selection dragging (framework-managed)

Declare both `draggable: true` and `drop-target: true` on a `RichEditor` and selected text becomes draggable: drop **inside the same editor** = **move in place**; drop into **another** text widget declaring `drop-target` = **copy-insert**. A drag only starts when the press lands inside an existing non-empty selection; other presses still extend the selection natively (this yield check is woven into both top-level press and `ScrollView` host content click paths); disabled when `readonly`.

RichEditor line heights vary per row (headings / lists / sizes / images / tables), so unlike `TextArea` a uniform line height cannot back-calculate positions; therefore during **rendering** the widget captures per-character boundary screen coordinates from `build_layout`, and during interaction back-computes the landing cursor and selection bounding box when no `render` exists (drag hit-testing needs at least one rendered frame). Full mechanism: [Drag & drop](drag_drop.md).

## See also

- [Textarea](textarea.md)
- [Input](input.md)
