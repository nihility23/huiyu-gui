# Audio

## Overview

Audio plays audio files. It is **pure Rust with no C dependency**: decoding and playback use
[`rodio`](https://crates.io/crates/rodio) (with symphonia internally, also pure Rust), supporting
mp3 / wav / flac / ogg(vorbis) / mp4(aac) and other common formats.

The widget **renders no UI** (no control bar, invisible); it only handles playback. Control is
triggered through `set_attr` (or DSL attributes), while progress and completion are exposed through
`@time` / `@ended` callbacks.

> The audio output device is managed exclusively by a process-level "audio host thread"
> (`MixerDeviceSink` contains a non-`Send` `cpal::Stream` and cannot live inside a `Widget: Send`).
> Each Audio/Video widget requests its own `Player` handle from the host without interfering.

::: warning Feature flag (off by default)
The audio backend (`rodio` output + `rusty_aac` decoding + `cpal` capture) is gated by the core
`audio` feature, **off by default**. Without it the widget still parses and lays out, but is
**silent**: `AudioHost::new_player()` always errors, all Audio commands are no-ops, and
Microphone falls back to "no built-in backend" (only the platform capability slot).

```toml
huiyu-gui = { version = "0.1", features = ["audio"] }
```

Video's audio track also depends on this flag: enabling only `video` gives picture without sound.
:::

## Code examples

### Basic usage (autoplay, loop)

```qml
Audio {
    src: "assets/bgm.mp3"
    autoplay: true
    loop: true
    volume: 0.8
}
```

### Imperative control (Rust / callbacks)

```rust
audio.set_attr("src", "assets/bgm.mp3"); // load
audio.set_attr("play", "");              // play / resume
audio.set_attr("pause", "");             // pause
audio.set_attr("stop", "");              // stop and reset
audio.set_attr("seek", "12");            // seek to 12 seconds
audio.set_attr("volume", "0.5");         // volume 0.0~1.0
audio.set_attr("loop", "true");          // loop
```

### Listening for progress and completion

```qml
Audio {
    src: "assets/bgm.mp3"
    autoplay: true
    @time: "on_audio_time"      # fires periodically during playback; value = current seconds (f64)
    @ended: "on_audio_ended"    # fires at end of playback
}
```

## Audio Attributes

| Attribute | Description | Type | Values | Default |
|-----------|-------------|------|--------|---------|
| `src` | Audio file path | string | — | — |
| `autoplay` | Play automatically after load | bool | true / false | false |
| `loop` | Loop when playback ends | bool | true / false | false |
| `volume` | Volume | number | 0.0~1.0 | 1.0 |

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
| `if / else-if / else` | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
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

## Audio Events

| Event | When | Value |
|-------|------|-------|
| `@time` | Periodically during playback (animation tick) | Current position in seconds (f64) |
| `@ended` | End of playback (when not looping) | Position at end in seconds (f64) |

## See also

- [Video](video.md)
