# Label

## Overview

Label displays static or bound text — the most basic display widget.

## Code examples

### Basic usage

```qml
Label { text: "Hello" font-size: 14px color: #e0e0e0
        width: 120px height: 36px h-align: center v-align: center }
```

### Alignment

`h-align` supports `left` / `center` / `right`; `v-align` supports `top` / `center` / `bottom`.
The defaults are **`left` horizontally, `center` vertically**.

> This in-widget *text* default is deliberately separate from the *layout* axis (where a child
> lands inside its container; see the universal table below). Container alignment decides which
> side of the box the widget sits on, not how its glyphs are laid out. Centring text requires an
> explicit `h-align: center`. The defaults live in one place only — `Label::DEFAULT_H_ALIGN` /
> `DEFAULT_V_ALIGN`, read by both the constructor and the DSL factory arm.

```qml
Label { text: "Default: flush left, vertically centred" }   # h-align: left, v-align: center
Label { text: "Centre" h-align: center v-align: center }
Label { text: "Right"  h-align: right }
Label { text: "Bottom" v-align: bottom }
```

### Multiline text and line height

With `multiline: true` the text wraps by character to the widget width; use `height: wrap_content`
to grow with the line count. `line-height` defaults to `font-size + 4px`.

```qml
Label {
    text: "A longer description that wraps by widget width"
    font-size: 11px line-height: 18px
    width: match_parent height: wrap_content
    multiline: true
}
```

::: tip Multiline text always starts at the top of its box
A multiline block is laid out from the top of its `wrap_content` box (it does not vertically centre
via `v-align`) — even though `v-align` defaults to `center` — keeping the gap to a heading constant.
`v-align` only affects **single-line** Labels.
:::

> `line-height` is used by both rendering and `wrap_content` height estimation from the same source.

### Ellipsis and line limit (elide / max-lines)

With `elide`, overflowing text is truncated with `…`; `max-lines` caps the line count with an
ellipsis on the last line. Both are shared by Label / Button / Tab / Table cells / List rows.

- `elide`: `start` (`…head`) / `middle` (`head…tail`) / `end` (`tail…`, most common); unset or
  `none` = no ellipsis.
- `max-lines`: integer, `0` (default) = unlimited; `>0` = at most this many lines.

```qml
Label { text: "A very long title that will be truncated" elide: end width: 160px }
Label { text: {{long_text}} multiline: true elide: end max-lines: 2
        width: match_parent height: wrap_content }
```

::: tip Same source as layout estimation
`max-lines` affects both rendering and `wrap_content` height estimation, so the box matches the
drawn line count.
:::

### Font fallback chain

`font-family` supports a comma-separated fallback chain: the first family found locally wins; if
none match, the system fallback is used.

```qml
Label { text: "Icon {{icon}} mixed with text" font-family: "Material Icons, Microsoft YaHei, sans-serif" }
```

Emoji / icon glyphs go through cosmic-text's per-codepoint font fallback: every render backend
(tiny-skia / vello-cpu / wgpu) loads platform fallback families at creation (CJK → colour emoji →
symbols/icons, see `font_util::fallback_font_families`; skipped if already present) and wires them
into `common_fallback` via a custom `Fallback`. No bundled emoji/icon binaries.

Custom fonts can be registered during setup (`configure`); after that, `font-family` may reference
the registered name directly (comma fallback chains work; same name replaces case-insensitively;
paths resolve through the asset provider, relative to resource roots or embedded):

```rust
use huiyu_gui_core::common::global_api::register_font;

register_font("MyFont", "assets/fonts/msyh.ttc").expect("font asset should be readable");
// font-family: "MyFont, Microsoft YaHei" now resolves to the registered font
```

`register_font` / `unregister_font` / `registered_fonts` are exposed on both `global_api` and
`Application`; fonts are loaded when a renderer is created, so register before opening windows.

Font assets may also be stored **compressed** (gzip `.gz` / brotli `.br`, pure-Rust decompression,
works on desktop / Web / Android / iOS): keep the logical path unchanged (e.g.
`assets/fonts/msyh.ttc`); loading tries `path` → `path.br` → `path.gz` in order and decompresses
on demand (results are cached process-wide with a 64MB budget; registered font paths and fallback
fonts behave the same):

```bash
# brotli (preferred, usually compresses better)
brotli -q 11 -o assets/fonts/msyh.ttc.br assets/fonts/msyh.ttc
# or gzip
gzip -9 -c assets/fonts/msyh.ttc > assets/fonts/msyh.ttc.gz
```

Web builds (`cargo hygui web`) stage `.br`/`.gz` compressed fonts alongside regular fonts, and
Android embeds them the same way; see `font_storage_variants` / `font_storage_matches` /
`clear_font_decompress_cache` in `font_util`.

## Label Attributes

| Attribute | Description | Type | Default |
|-----------|-------------|------|---------|
| `text` | Display text (supports `{{}}` bindings) | string | — |
| `font-size` | Font size | number (px) | theme |
| `font-family` | Font family (comma-separated fallback chain) | string | theme |
| `font-weight` | Font weight | string | normal |
| `color` | Text colour | string | theme |
| `line-height` | Line height; default = `font-size + 4` | number (px) | auto |
| `letter-spacing` | Pixel letter spacing (rendered width and layout agree) | number (px) | 0 |
| `multiline` | Enable word wrap | boolean | false |
| `elide` | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | Maximum line count, 0 = unlimited | number | 0 |
| `h-align` / `v-align` | Text alignment | string | left / center |
| `background-color` / `border-radius` | Background colour and corner radius for pill labels | string / number | — |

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

## See also

- [Rich text](richtext.md)
- [Universal attributes](universal_attributes.md)
