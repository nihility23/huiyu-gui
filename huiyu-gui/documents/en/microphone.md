# Microphone

## Overview

The Microphone is a **platform-forked backend facade for audio input**: the capture side writes mono/multi-channel 16-bit PCM into shared state while computing **block-level RMS level and peak**; the UI side feeds levels into a [Progress](progress.md) meter, reads the PCM for its own processing, or writes it to disk as WAV. For live-streaming there are three capture-side capabilities: **soft mute / software gain** (mute without closing the device), **push-style PCM sink** (block-stream consumption, no dropped blocks), and **monotonic timestamps** (A/V alignment). Consumers are fully platform-agnostic; the four platforms differ only in "who writes the PCM":

| Platform | Backend | Capture method |
|------|------|----------|
| Desktop (Windows=WASAPI / macOS=CoreAudio / Linux=ALSA) | core built-in `cpal` input stream | Dedicated capture thread (callback only computes levels + posts PCM) |
| Android | core built-in `cpal` (AAudio) | Same; the stream passes `RECORD_AUDIO` runtime permission first |
| iOS | core built-in `cpal` (RemoteIO AudioUnit) | Same; the shell must switch `AVAudioSession` to `PlayAndRecord` |
| Web | `huiyu-gui-platform-web` injects `MicrophoneOps` | `getUserMedia` → `AudioContext` + `ScriptProcessor` audio callback |

::: warning Microphone is not a DSL component
The `Microphone` tag is not parsed by `create_widget` — it is a **pure static API facade** (manages multiple capture channels by `id`), called imperatively from Rust callbacks. The DSL side only needs ordinary `Label` / `Progress` widgets bound via `{{field}}`.
:::

Non-desktop capabilities (including Web-form hosts on Android/iOS) are injected by the platform crate at startup via `platform::set_microphone_ops`; the native built-in backend is gated by core's `sys-microphone` feature (**off by default**, enabled together via the `audio` facade — see "Feature switches" below). With neither present, `open` returns `false` and `error` explains why.

::: warning Feature switch (off by default)
The `cpal` capture backend is gated by core's `sys-microphone` feature; the facade side enables it uniformly via `audio` (which also opens the playback backend `sys-audio`). Without it, `cpal` stays out of the dependency graph, `Microphone::supported()` depends only on the platform capability slot (always true on Web, `false` elsewhere when un-injected), and `list_devices()` returns an empty list.

```toml
huiyu-gui = { version = "0.1", features = ["audio"] }
```
:::

## Code examples

The DSL side uses ordinary widgets for level and status (no special tags needed):

```qml
VLayout {
    Progress { width: match_parent height: 22px value: {{level_percent}} min: 0 max: 100 show-percentage: true }
    Label { text: {{level_text}} font-size: 13px color: #606266 width: match_parent height: 24px }
    HLayout {
        Button { text: "Open mic" @click: "open_microphone" }
        Button { text: "Start recording" @click: "start_record" }
        Button { text: "Stop recording" @click: "stop_record" }
    }
    # 30fps per-frame driver: poll shared state, then push back to the two widgets via bindings
    FrameAnimation { running: true @triggered: "on_frame_tick" }
}
```

Rust callbacks control it imperatively (via the `global_api` facade, forwarding to the core static facade `Microphone`):

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn open_microphone(&mut self) {
    // ⚠ **Asynchronous acceptance**: returning true only means "the request was sent" — authorization / stream opening is still in progress.
    // The UI message loop is single-threaded and sequential; any long wait in a callback freezes the whole loop, so never wait synchronously.
    if !global_api::microphone_open("mic0", 0, 48_000) {
        // false only means "this platform cannot even send the request" (no backend / Web non-secure context); nothing more will be reported
        self.status = global_api::microphone_error("mic0").unwrap_or_else(|| "open failed".to_string());
        return;
    }
    self.status = "Open requested (first time shows the permission prompt); the level meter will move once ready".to_string();
}

#[callback]
async fn on_frame_tick(&mut self) {
    if !global_api::microphone_is_open("mic0") {
        return;
    }
    // Normalized 0.0~1.0 (1.0 = 0 dBFS full scale); level_db is dBFS (negative)
    let level = global_api::microphone_level("mic0");
    let peak = global_api::microphone_peak("mic0");
    let db = global_api::microphone_level_db("mic0");
    self.level_percent = level * 100.0;              // bound to Progress.value
    self.level_text = format!("RMS {level:.3} ({db:.1} dBFS) · peak {peak:.3}");
}

#[callback]
async fn start_record(&mut self) {
    // Native: a dedicated disk-writing thread saves while receiving; Web: accumulate in memory, stop_record packs a Blob download (path is the filename only)
    global_api::microphone_start_record("mic0", "out.wav");
}
```

A complete example lives in `huiyu-gui-example/assets/ui/ac/microphone.ui` + `view/microphone.rs` (launcher "Microphone capture" page: device enumeration / open-close / device switching / real-time three-level meters (raw RMS, peak, output level) / soft mute & gain / push-sink counters / permission state / WAV recording).

## Microphone API (`global_api` facade functions, multi-channel management by `id`)

| Function | Description |
|------|------|
| `microphone_open(id, index, sample_rate) -> bool` | **Asynchronously accepts** opening input device `index`: `true` only means the request was sent; `sample_rate` `0` = system default; repeated calls on the same id close the old then open the new (forwards to `open_with`) |
| `microphone_open_with(id, &MicrophoneOptions) -> bool` | Open with full parameters (channels / Web constraints / buffer frames), see "Open parameters & device switching" |
| `microphone_switch_device(id, index) -> bool` | Switch device (B2): keeps muted/gain/sink; an invalid index returns `false` **immediately** and writes `error` |
| `microphone_permission() -> PermissionState` | Permission pre-query (B3): `Unknown` / `Prompt` / `Granted` / `Denied`, see "Permission pre-query" |
| `microphone_close(id) -> bool` | Close and request capture-thread reclamation (returns immediately, doesn't join, avoiding UI event-loop freeze); an in-progress recording ends with it |
| `microphone_is_open(id) -> bool` | Whether this channel is **truly ready** (set once the capture side reports back, not "accepted") |
| `microphone_error(id) -> Option<String>` | Last open/capture failure description (permission denied, device busy, unsupported parameters, etc.) |
| `microphone_supported() -> bool` | Whether the platform has a capture backend (for early "not supported here" messaging) |
| `microphone_list_devices() -> Vec<MicrophoneDevice>` | Enumerate input devices; each item's `index` is the number `microphone_open` needs |
| `microphone_level(id) -> f32` | RMS level of the latest block, normalized `0.0~1.0` (`1.0` = 0 dBFS) |
| `microphone_peak(id) -> f32` | Peak of the latest block, normalized `0.0~1.0` |
| `microphone_level_db(id) -> f32` | Latest block's level in dBFS (`20*log10(level)`, silence floored at `-120`); good for volume scales |
| `microphone_sample_rate(id) -> u32` | Actual effective sample rate (after backend negotiation; `0` when closed) |
| `microphone_channels(id) -> u16` | Actual channel count (`0` when closed) |
| `microphone_seq(id) -> u64` | Block sequence (+1 per received block; `0` = no data yet); the UI uses it to detect new data |
| `microphone_capture(id) -> Option<MicrophoneChunk>` | Fetch the latest full PCM block (`pcm: Arc<Vec<i16>>` interleaved, `sample_rate` / `channels` / `seq` / `timestamp_us`); cloning the `Arc` is cheap (**latest-wins** semantics; for live streaming use the sink) |
| `microphone_set_muted(id, bool)` / `microphone_is_muted(id)` | Soft mute (A1): zeroes only the **outgoing** PCM; the device stays open |
| `microphone_set_gain_db(id, f32)` / `microphone_gain_db(id)` | Software gain (dB, clamped `-60~60`; scaled per block in the capture callback with limiting) |
| `microphone_level_out(id)` / `microphone_peak_out(id)` | Outgoing levels **after** mute/gain (`level` / `peak` remain raw) |
| `microphone_set_sink(id, Option<MicrophoneSink>)` / `microphone_dropped_chunks(id)` | Push-style PCM consumption (A2), see "Push-style PCM sink" |
| `microphone_resample_i16(input, from, to)` / `microphone_encode_wav(pcm, rate, ch)` | PCM utilities (D3), see "PCM utilities" |
| `microphone_read_pcm(id, f) -> Option<R>` | Copy-free read of the latest block: the closure accesses shared PCM directly |
| `microphone_start_record(id, path) -> bool` | Start recording (WAV / 16-bit PCM); returns `false` if already recording or not ready |
| `microphone_stop_record(id) -> Option<String>` | Stop recording and finalize the WAV; returns the save target (native: file path, Web: download filename); `None` if not recording |
| `microphone_is_recording(id) -> bool` | Whether recording is in progress |
| `microphone_recorded_frames(id) -> u64` | Sample frames written so far (= total samples / channels), for recording progress |

## Device enumeration

With multiple input devices (built-in mic + USB interface + Bluetooth headset), let the user pick via `microphone_list_devices()`:

```rust
let devices = global_api::microphone_list_devices();
for d in &devices {
    // MicrophoneDevice { index, name, unique_id, is_default }
    println!("[{}] {}{}", d.index, d.name, if d.is_default { " (default)" } else { "" });
}
```

Enumeration only reads the device list — **no device access, no stream, no permission prompt** — distinct from `microphone_open`'s asynchronous acceptance. Information completeness differs per platform:

| Platform | Timing | Name / identity |
|------|------|-------------|
| Desktop / Android / iOS | Queries cpal on the spot, returns within tens of ms | Device name; `unique_id` degrades to the device name (cpal has no cross-platform unique id) |
| Web | `enumerateDevices` is a Promise, can't be waited on synchronously | **Returns the cache immediately and refreshes in the background**: the first call is usually empty |

The `index` in enumeration results is the number for `open` / `open_with`; `switch_device` also validates the index against the same list first.

::: warning Call it twice on Web
Browsers withhold `label` (names are always empty) before user authorization, and `deviceId` may be a temporary value; enumeration is also asynchronous. So on Web the correct usage is: **run `microphone_open` through one authorization round first**, then call `microphone_list_devices()` to get the full list with real names.
:::

## Open parameters & device switching (B1 / B2)

`microphone_open_with` takes `MicrophoneOptions` (all fields optional; `None` = backend defaults):

| Field | Type | Description |
|------|------|------|
| `index` | `Option<usize>` | Device index: `None` = **system default input device**; `Some(i)` = the `index` from `microphone_list_devices` |
| `sample_rate` | `Option<u32>` | Desired sample rate (`None` or `0` = system default) |
| `channels` | `Option<u16>` | Desired channel count (`None` = mono preferred; native negotiates in `pick_config`) |
| `echo_cancel` / `noise_suppress` / `auto_gain` | `Option<bool>` | **Web only** (three `getUserMedia` constraints); no-op on native desktop/mobile |
| `buffer_frames` | `Option<u32>` | Native = `BufferSize::Fixed`; Web = `ScriptProcessor` block size (clamped 256~16384, aligned to 256) |

```rust
use huiyu_gui::core::common::global_api::{self, MicrophoneOptions};

let ok = global_api::microphone_open_with("mic0", &MicrophoneOptions {
    index: None, // system default device; to pick one, use the index from list_devices
    sample_rate: Some(48_000),
    channels: Some(1),
    echo_cancel: Some(true),
    noise_suppress: Some(true),
    auto_gain: Some(false),
    buffer_frames: Some(1024),
});
```

Switch devices with `microphone_switch_device(id, index)`: internally "validate index → close → re-open", **keeping** muted / gain / sink, with the sample rate carried over from the current instance. Difference from the old `open`: an invalid index returns `false` **immediately** and writes `error` (without disturbing the existing capture); the old `open` reports invalid indexes later via `error(id)`. On Web, `deviceId` only stabilizes after one completed authorization.

## Levels and PCM

- **Level semantics**: `level` is the RMS over all samples in the block (channels not separated), `peak` is the max absolute value, both normalized `0.0~1.0`; `level_db = 20*log10(level)`, with silent blocks floored at `-120` instead of `-inf`.
- **Data format**: `MicrophoneChunk.pcm` is `i16` **interleaved** samples (groups of `channels`); the sample rate follows `sample_rate` (may differ from the request — the backend negotiates).
- **Consumption**: high-frequency UI refresh only needs `level` / `peak`; for post-analysis (waveform, ASR, upload) use `read_pcm` for a copy-free block read or `start_record` to save to disk; for live streaming use `set_sink` (block-stream semantics, no overwriting, no dropped blocks).
- **Dual level semantics**: `level` / `peak` are the raw input; `level_out` / `peak_out` are what's actually sent after mute/gain. While muted, the former keeps moving, the latter is 0.
- **Pacing**: core does not throttle; shared state updates on every received block. On the UI side, attach a `FrameAnimation` and throttle yourself (the example reads every 3 frames at 30fps and refreshes the stats text every 1s) — smooth enough without wasted repaints.

## Live-streaming switch: soft mute & software gain (A1)

In live streaming, "mute" **cannot be expressed with `close`**: close releases the device, requiring re-authorization / re-negotiation on reopen with a 200~700ms gap, and repeatedly triggers the system "microphone in use" indicator. The right tool is soft mute:

```rust
global_api::microphone_set_muted("mic0", true);   // device stays open; only outgoing PCM is zeroed
global_api::microphone_set_gain_db("mic0", 6.0);  // software gain +6dB (clamped -60~60)
```

Three semantics (implementation concentrated in `publish_pcm`, identical across all four platforms):

1. **Two level sets**: `level` / `peak` remain the **raw input** (the meter keeps moving while muted so users know the device isn't broken); `level_out` / `peak_out` are the actually sent levels;
2. **Muted segments record zeros instead of being skipped**: `recorded_frames` keeps accumulating so the WAV duration aligns with audio/video;
3. **`muted` vs `close`**: only use `close` when you need the system's mic indicator off — the cost is re-authorization and re-negotiation.

Gain multiplies each block by `10^(dB/20)` in the capture callback and limits to the `i16` range (excess clips = distortion). AEC / NS / AGC only take effect on Web via `MicrophoneOptions`; desktop has no equivalent (cpal provides none, and pure Rust has no webrtc-audio-processing-grade implementation) — this software gain is the only desktop option.

## Push-style PCM sink (A2)

`capture` / `read_pcm` are **latest-wins**: each block replaces the previous one in shared state. The example page reads every 3 frames at 30fps (≈100ms) while a cpal block is ≈10–21ms → out of 5 blocks only 1 gets read. Fine for previews; live streaming needs block-stream semantics — no overwriting — hence push-style consumption:

```rust
use std::sync::Arc;

let sink: global_api::MicrophoneSink = Arc::new(|chunk: &global_api::MicrophoneChunk| {
    // encoding/streaming consumes chunk.pcm (i16 interleaved), sample_rate, channels, seq, timestamp_us here
    // ⚠ do not call any Microphone::* here, and do not block for long
    let _ = chunk;
});
global_api::microphone_set_sink("mic0", Some(sink));
// Later read global_api::microphone_dropped_chunks("mic0") to see whether consumption keeps up
global_api::microphone_set_sink("mic0", None); // cancel
```

Four contracts (missing any invites misuse):

1. On native, the callback runs on a **dedicated dispatch thread** (`mic-sink`), not inside the capture callback (so user code can't slow capture); on Web there's no thread to spawn, so the callback is invoked synchronously on the audio callback thread;
2. The callback must not call any `Microphone::*` (the capture/dispatch paths would wait on each other);
3. Slow consumers **drop the oldest** and count it in `dropped_chunks` (queue capacity 32 blocks); never unbounded accumulation;
4. The callback runs **after the shared lock is released** — no user code inside the lock.

Repeated `set_sink` on the same id: the last one wins, the old dispatch thread is closed (not joined).

## Capture timestamps (A3)

`MicrophoneChunk.timestamp_us` is a **monotonic clock with the instance's `open` moment as t0** (not Unix time: system clocks on Web/Android can be changed). [CameraFrame](camera.md) also gained `timestamp_us` under the same convention; for A/V alignment both sides zero at their own start, and the app only needs to align the two t0s.

When multiple devices capture simultaneously, each has its own t0; cross-device alignment needs custom handling of the two origins. Timestamps increase in step with `seq`, usable for dropped-block detection and playback clock control.

## WAV recording

- **Native (desktop / Android / iOS)**: `start_record` first writes a 44-byte placeholder RIFF/PCM16 header and starts a **dedicated disk-writing thread**; the capture callback only `send`s a block of PCM into an unbounded channel, and file writing plus length back-fill on stop all happen on that thread (file IO in the audio callback directly causes pops/dropped frames).
- **Web**: no blockable thread, so PCM accumulates in memory; `stop_record` builds the complete WAV at once and hands it to the platform layer to trigger a download via `<a download>`; `path` then serves only as the **download filename**.
- **Finalization timing**: `stop_record` returns immediately; the native writer thread may need a few more milliseconds to back-fill the `RIFF` / `data` lengths; if you read the file right after, allow some time or poll until the file length stabilizes.
- `close` also ends an in-progress recording (equivalent to `stop_record` first).

## Platform permission requirements

| Platform | Must declare in advance | Runtime behaviour |
|------|------------|------------|
| Desktop | none | Opening fails when the OS privacy setting globally denies it, reported via `error` |
| Web | The page must be in a **secure context** (HTTPS or `localhost`), otherwise `navigator.mediaDevices` is unavailable | Browser shows the permission prompt; after denial `error` reports "microphone permission denied" |
| Android | `AndroidManifest.xml`: `<uses-permission android:name="android.permission.RECORD_AUDIO"/>` (also declare `<uses-feature android:name="android.hardware.microphone" android:required="false"/>`) | Before opening the stream, the capture thread requests runtime permission via the `PermissionOps` capability slot, waiting up to 30s; denial / timeout reports an error |
| iOS | `Info.plist`: `NSMicrophoneUsageDescription` (missing → the system refuses outright and may flag a violation) | The shell sets `AVAudioSession` to `PlayAndRecord` + `DefaultToSpeaker` + `MixWithOthers` and `setActive` at startup (cpal only opens RemoteIO, never configures the session); the system shows the permission prompt at first recording |

::: warning Notes
- `android.permission.RECORD_AUDIO` is requested by core's capture thread (via `platform::PermissionOps`, bridged by `huiyu-gui-platform-android`); `requestPermissions` must run on the main thread, so the bridge posts via `runOnUiThread`, and NativeActivity doesn't post permission results back → only polling `checkSelfPermission` confirms.
- iOS needs no Rust-side request: once `AVAudioSession` is configured, the system prompts automatically at first audio-input access.
- Desktop negotiates "requested sample rate → device-supported formats", picking only among buildable `F32/I16/U16` (WASAPI also lists U8/I24/I32 as supported — don't accept them blindly); on negotiation or stream failure it **automatically retries with system defaults + default buffer**, and only reports via `error` if that fails too; the real rate is what `microphone_sample_rate` reports.
- `index` is the enumeration index (Web follows `enumerate_devices`'s `audioinput` order; `0` = browser default device); `None` uses `default_input_device` on desktop — **don't fold `None` into enumeration index 0** (Windows enumeration order ≠ default device; index 0 may be a virtual card like ToDesk Virtual Audio capturing only a loopback buffer / silence); **the old `open`** doesn't return `false` for an invalid index but reports later via `error(id)`; for immediate-failure semantics use `microphone_switch_device` (it validates first).
- When the platform has no capture capability (no injected backend and `sys-microphone` off), `open` returns `false` without panic; use `microphone_supported()` to degrade gracefully up front.
:::

### Permission pre-query (B3)

`microphone_permission()` returns `PermissionState { Unknown, Prompt, Granted, Denied }`:

| Platform | Determination |
|------|----------|
| Android | `PermissionOps::is_granted(RECORD_AUDIO)`: granted → `Granted`; requested by this process and still ungranted → `Denied`; otherwise `Prompt` |
| Web | The backend caches the `getUserMedia` result: success → `Granted`; `NotAllowed` / `SecurityError` → `Denied`; never tried → `Prompt` |
| Desktop / iOS | No runtime permission concept; returns `Prompt` (the system prompts at first stream) |
| No capture backend | `Unknown` |

The example page uses this to show "Granted / Pending / Denied" in the live-control row and guide to system/browser settings on denial — instead of failing only after the click.

## PCM utilities (D3)

- `microphone_resample_i16(input, from, to)`: linear-interpolation resampling (pure function), fine for voice previews; hand high-quality resampling to dedicated libraries.
- `microphone_encode_wav(pcm, rate, channels)`: packs any 16-bit PCM into a complete WAV (RIFF/PCM16, 44-byte header).
- `MicrophoneChunk::to_f32()` / `to_mono()` / `to_wav()`: normalize to `-1.0~1.0`, average channels to mono, pack a whole block as WAV.
- Typical preprocessing: `to_mono()` then `microphone_resample_i16(_, 48_000, 16_000)` yields the 16kHz mono most encoders expect.

## Live-link boundaries

- The framework provides: `Camera` RGBA frames + `Microphone` PCM blocks + monotonic timestamps + push sink;
- The framework **does not provide**: encoders, muxers, RTMP / RTMPS / WebRTC / SRT stacks. The blocker is the **video encoder** (no mature pure-Rust H.264 encoder; `rusty_h264` decodes only), not capture;
- On audio, `rusty_aac` is already a dependency with AAC-LC encoding (RTMP/FLV's standard audio codec), but the framework only does the capture surface — encoding and muxing stay app-side;
- `AudioHost` can only pick the default output device (monitoring/playback limited); switching iOS `AVAudioSession` between `PlayAndRecord` / `Playback` and Android audio focus + `MODE_IN_COMMUNICATION` are shell-side duties.

## See also

- [Progress](progress.md)
- [FrameAnimation](frame_animation.md)
- [Audio](audio.md)
- [Camera](camera.md)
- [Usb](usb.md)
- [Permissions](permissions.md)
