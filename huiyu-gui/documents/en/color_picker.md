# ColorPicker

## Overview

Clicking the swatch opens a colour panel (an overlay). The panel contains an SV saturation/value
area, a hue slider, an alpha slider, a preview swatch and a numeric row that cycles through
HEX / HSB / RGB formats. When the panel closes or a slider drag ends, `@change` is dispatched if
the colour changed (value = hex string).

## Basic usage

```xml
<ColorPicker value="#1677FF" width="32px" height="28px" @change="on_color_change"/>
```

## Attributes

| Attribute | Type | Default | Description |
|-----------|------|---------|-------------|
| `value` / `color` | String | `#1677FF` | Initial colour; accepts `#RGB` / `#RRGGBB` / `#RRGGBBAA` |
| `show-alpha` | Boolean | `true` | Show the alpha slider and percentage box; `false` makes the panel shorter with no alpha row |
| `format` | String | `hex` | Initial numeric format: `hex` / `hsb` / `rgb` |
| `width` / `height` | Length | — | Swatch button size (about 32×28 recommended) |

Dynamic `set_attr` names (also replayed by `{{}}` bindings): `value`, `color`, `show-alpha` /
`showAlpha`, `format`.

## Panel layout (overlay, screen coordinates)

- **SV area** (240×150): horizontal saturation 0→1, vertical value 1→0, hue taken from the current `h`; white ring cursor
- **Hue slider** (204×12): rainbow gradient, cursor position maps to `h ∈ [0,360)`
- **Alpha slider** (204×12, when `show-alpha`): checkerboard background + gradient from transparent to opaque current colour
- **Preview swatch**: 28px wide to the right of the sliders, live rgba (checkerboard behind semi-transparent colours)
- **Numeric row**: format button (click cycles HEX/HSB/RGB) + editable value box + alpha percentage box

Clicking a numeric box enters edit mode (the active box gets a primary-colour border). Type a HEX value,
an RGB channel (0–255), an HSB hue (0–360) / saturation / brightness percentage, or alpha (0–100%);
`←`/`→` move the caret, `Backspace` deletes, `Enter` parses and writes back (emitting `@change`), and
`Esc` cancels. Press-and-drag colour selection still works — both paths coexist.

## Events

| Event | When | value |
|-------|------|-------|
| `@change` | Colour changed when the panel closes (click the swatch again / click outside / scroll away), or when a slider drag ends with a changed colour | Hex string, e.g. `#1677FF`; `#RRGGBBAA` when alpha < 1 |

Internally a committed-value diff is used: no duplicate dispatch when the value equals the last
dispatched one.

## Interaction notes

- Click the swatch to open the panel; while open, clicks on the swatch and inside the panel are
  taken over by the overlay.
- Pressing the SV / hue / alpha area starts a drag; dragging continues outside the panel (the
  registry routes drags to the active ColorPicker at the top of `handle_mouse_move` /
  `handle_mouse_drag`).
- Mouse release or panel close ends the drag and commits `@change`.
- Inside a ScrollView: scrolling closes the panel (the overlay is anchored to screen coordinates
  and does not scroll with content). Click / hover are wired through the ScrollView content path;
  `scroll_offset` is written by the container for screen↔content conversion.

## Implementation notes

- Widget: `huiyu-gui-core/src/component/widget/color_picker.rs`
- Panel gradients do not use `ColorStyle::Gradient` (gradients are not implemented in the tiny-skia
  backend). Instead RGBA bitmaps are generated in code and stretched through `Render::draw_image`:
  SV area 240×150 pixel by pixel, hue strip 120×1, alpha strip 2×1; the checkerboard is drawn as
  6px rectangles.
- Internal colour model is HSV + alpha; `set_attr` and the initial value parse hex, `@change`
  emits hex.
- Overlay redraw optimisation: panel state (`h/s/v/a/format`) is shared with `render_fn` through
  `Arc<Mutex<CpVisual>>`; dragging or changing format only needs `overlay_dirty` to repaint the
  overlay layer, without re-registering entries.

## See also

- [Colour](color.md)
- [Slider](slider.md)
