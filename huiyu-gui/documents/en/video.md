# Video

## Overview

`Video` plays video frames. It is **pure Rust with no C dependencies**: H.264 decoding uses
[`rust_h264`](https://crates.io/crates/rust_h264), MP4 demuxing is a hand-written pure-Rust parser,
and audio output uses [`rodio`](https://crates.io/crates/rodio) (internally symphonia / cpal, also
pure Rust). With the `oximedia` feature enabled, the royalty-free path uses
[`OxiMedia`](https://crates.io/crates/oximedia-codec) (clean-room pure Rust,
`#![forbid(unsafe_code)]`) for demuxing and decoding.

The component **contains no control bar** (no play / pause / progress UI); it only renders the
picture area. Playback is controlled through `set_attr` (or DSL attributes), while progress and
completion are exposed through `@time` / `@ended` callbacks for upper-layer orchestration.

::: warning Feature switch (off by default)
Decoding and demuxing (`rusty_h264` / `rusty_vp9` / `rusty_jpeg` plus three demuxers) are gated by
core's `video` feature, **off by default** — pure-UI apps need not pull in decoders. Without it the
component and layout still work but no frames are decoded: after `src` loads, the picture area shows
"video decoding not enabled (build without feature `video`)", and progress / ended callbacks are
silent.

```toml
huiyu-gui = { version = "0.1", features = ["video"] }
# Add "audio" for sound
huiyu-gui = { version = "0.1", features = ["video", "audio"] }
```

Web (wasm32) plays the browser's native `<video>` and is **not affected by this switch** (there is
no Rust decode thread there).
:::

Two inputs are supported:

- **MP4 (H.264/AVC, possibly with AAC audio)**: reads real PTS and keyframe tables, plays audio and
  video in sync, and supports seek.
- **Raw H.264 stream** (`.h264` / `.264` / `.avc`, Annex-B): no container and no audio track, played
  at a fixed frame rate (`fps`).

With `oximedia` enabled, an additional royalty-free input is available (desktop Rust decode path
only; Web webm is decoded by the browser and does not depend on the feature):

- **Matroska/WebM** (`.mkv` / `.webm`, VP9 video): patent-free decoding, phase one has picture only
  with no audio track and seek by full re-decode from the start.

### Web (wasm32) platform

Browsers cannot run Rust decode threads, so on Web the platform backend overlays a native `<video>`
element; decoding, rendering and audio are handled by the browser. Sources are mounted in three
ways based on type:

| `src` form | Mounting | Notes |
|------------|----------|-------|
| local / embedded resource path | `Blob → objectURL` | same resource chain as desktop (`picked://` dynamic table → host page prefetch table → embedded table) |
| remote `http(s)://` container | URL pass-through | browser fetches the stream; target must allow CORS; an https page cannot fetch http (mixed content) |
| remote `.m3u8` | hls.js (vendored in host page) | browsers without MSE fall back to native HLS (Safari / iOS) |
| remote `.flv` | mpegts.js (vendored in host page) | browsers cannot decode FLV directly; a `#live` URL fragment (e.g. `live.flv#live`) switches to live mode (buffering off) |

HLS / FLV support files are written by `huiyu-gui-build` to the Web artefact's
`assets/js/vendor/` (`hls.light.min.js`, `mpegts.js` and the adapter `hyvideo.js`; they are not
Cargo dependencies and are not referenced by native builds). If the host page has not loaded these
files, HLS degrades to native playback and FLV reports an error without creating an overlay; a
failed source swap clears the current overlay and waits for the next assignment.

## Code examples

### Basic usage (autoplay, loop)

```qml
Video {
    width: 640px
    height: 360px
    src: "assets/video/oceans.mp4"
    autoplay: true
    loop: true
    fit: contain
    background-color: #000000
}
```

### Imperative control (Rust / callbacks)

Drive the playback state machine by setting attributes (effective after `src` changes):

```rust
video.set_attr("play", "");     // play / resume
video.set_attr("pause", "");    // pause
video.set_attr("stop", "");     // stop and reset to 0
video.set_attr("seek", "30");   // seek to 30 seconds
video.set_attr("volume", "0.5"); // volume 0.0..1.0
video.set_attr("loop", "true"); // loop
```

### Listening to progress and completion

```qml
Video {
    src: "assets/video/oceans.mp4"
    autoplay: true
    @time: "on_video_time"      # periodic during playback, event value = current seconds (f64)
    @ended: "on_video_ended"    # fired at end of playback
}
```

### View-level convenience commands (WidgetFactory)

Without holding a `Video` reference, you can command **all** videos in the current view (penetrating
the main registry and slot ScrollView caches):

```rust
// Load and play a path (internally set_attr("src") then set_attr("play"))
global_api::video_load_and_play("assets/video/oceans.mp4");
// playback control: "play" / "pause" / "stop"
global_api::video_command("pause");
```

## Video attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `src` | Video path (Web also supports remote URLs: mp4 / webm pass-through, `.m3u8` / `.flv` via player libraries) | string | — | — |
| `autoplay` | Auto-play after load | bool | true / false | false |
| `loop` | Loop at end | bool | true / false | false |
| `volume` | Volume | number | 0.0..1.0 | 1.0 |
| `fps` | Raw-stream frame rate (used for timing only without a container) | number | — | 25 |
| `fit` | Picture fit mode | string | contain / cover / fill / none | contain |
| `stream` | Request the GPU stream layer for high-frequency frames (bypass): wgpu backend only; falls back to CPU double-buffer with a warning if attachment fails | bool | true / false | false |
| `background-color` | Background when there is no picture / letterboxing | string | colour value | #000000 |

::: tip Video's responsibility boundary (M104/M105)
The framework only **composites decoded RGBA frames onto the screen** — it ships no decoder and opens no RTMP/WebRTC/SRT session; codecs and streaming protocols belong to the app. For high-frequency frames set `stream: "true"` to use the GPU stream layer (bypasses the UI raster path, frame rate no longer capped by the 33 ms tick); without it, or on unsupported backends, the CPU double-buffer path is used. Premultiplication: decoded frames pass through non-premultiplied; the renderer handles conversion before layer submission per surface.md rules.
:::

**App-side streaming example** (dummy/file frames onto a Surface stream layer; SDK thread, frame handoff and repaint boundaries):

```rust
// 1) App-side SDK thread decodes → RGBA frames (the framework never touches decoding)
// 2) Hand frames to the Video stream layer; the producer thread may hold the handle
//    long-term and call push_frame without the widget lock
let handle = global_api::surface_stream_handle("video_surface");
if let Some(h) = handle {
    // Inside the decode callback (off the UI thread): h.push_frame(&rgba, w, h);
    // The framework presents independently via stream_has_pending — no manual repaint per frame.
}
// 3) Boundary: latest-frame-wins, frames are consumed and dropped (skipping is allowed);
//    resize is converted to the layer rect by the framework, so the SDK only pushes frames
//    at the decode cadence, never owning a device or touching the GPU.
```

See [Surface · GPU stream layer](surface.md#gpu-流层通道高频帧旁路).

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## Video events

| Event | When | Event value |
|-------|------|-------------|
| `@time` | Periodically during playback (animation tick) | current position in seconds (f64) |
| `@ended` | Playback reaches the end | ending position in seconds (f64) |

## Notes

- With no audio device or a decoding failure, video still plays **muted** (picture follows wall-clock
  timing).
- Decoding runs on a dedicated worker thread; the UI thread only draws the latest frame and is
  never blocked.
- MP4 demuxing currently covers common non-fragmented files (faststart or not); fragmented MP4
  (fmp4) and encrypted tracks are out of scope.
- The `oximedia` feature (default off) is an optional royalty-free path; phase one supports VP9
  only (AV1 / MJPEG await upstream maturity). Use the existing path above for H.264 / AAC; the two
  paths are independent. With it off, loading `.mkv` / `.webm` reports that the feature is needed
  (native only; Web webm uses browser decoding and is unaffected).
- Additional Web limits: `autoplay` with sound may be blocked by browser policy (needs a user
  gesture; symptom is a black first frame); `@time` / `@ended` are not yet reported (same gap as
  Html `@evalresult`); page switches / overlay closes destroy hls.js / mpegts.js instances and
  release object URLs, so no background streaming or sound continues, and swapping `src` on the
  same handle releases the old source first. Only **remote** `.m3u8` / `.flv` go to player
  libraries; local `.flv` / `.m3u8` are handed to `<video>` as a Blob, which browsers cannot decode
  (these remote formats rely on the browser-side player libraries; on the native target only `.flv`
  is supported by the Rust decoders, `.m3u8` is not). Web only accepts browser-decodable containers
  (mp4 / webm / ogg / mov); raw H.264
  (`.h264` / `.264` / `.avc`) local files are unsupported.

## Related components

- [Audio](audio.md)
- [Image](image.md)
