# Camera capture

## Overview

Camera capture is a **platform-forked facade**: the capture side grabs frames and writes RGBA8888
data into shared state; the UI side blits frames onto a DSL [Surface](surface.md) to produce a
**live preview**. Frame consumption is completely platform-independent — only "who writes the
frame" differs:

| Platform | Backend | Capture method |
|----------|---------|----------------|
| Desktop (Windows = MSMF, macOS = AVFoundation, Linux = V4L2) | built-in `nokhwa` in core | dedicated capture thread |
| Web | `huiyu-gui-platform-web` injects `CameraOps` | `getUserMedia` stream + offscreen `<canvas>` pixel reads |
| Android | `huiyu-gui-platform-android` injects `CameraOps` | NDK `ACameraManager` + `AImageReader` (`libcamera2ndk`) |
| iOS | `huiyu-gui-platform-ios` injects `CameraOps` | `AVCaptureSession` + `AVCaptureVideoDataOutput` callback frames |

::: warning Camera is not a DSL component
The `Camera` tag is not parsed by `create_widget`. It is a **pure static API facade** (managing
multiple cameras by `id`) called imperatively from Rust callbacks. The DSL only declares the
`Surface` that receives the picture.
:::

Non-desktop backends are injected at startup via `platform::set_camera_ops`. Without injection
(for example a custom host), `open` returns `false` and `error` reports "camera capture is not
supported on this platform".

::: warning Feature switch (off by default)
The desktop built-in backend (`nokhwa`) is gated by core's `camera` feature and is **off by
default** (the `huiyu-gui` facade is also off by default). Without it, `nokhwa` is not in the
dependency graph, `Camera::supported()` depends only on whether a platform capability slot is
injected (false on desktop without injection), and `open` returns `false` with a reason in `error`.
Enable it explicitly for preview / recording:

```toml
huiyu-gui = { version = "0.1", features = ["camera"] }
# Android also needs the NDK Camera2 backend (off by default; some ROMs lack libcamera2ndk.so and crash):
huiyu-gui = { version = "0.1", features = ["android", "camera", "android-camera"] }
```

Recording (H.264 + MP4 output) comes with `camera` (backed by `sys-camera-record`); preview-only
use needs no extra switch.
:::

## Runtime opt-out (app-managed capture)

The `camera` feature is a **compile-time** switch and is too coarse: turning it off also loses
preview presentation, frame capture and recording. If the app merely wants to **own the camera at
runtime** (for example capturing directly with nokhwa / AVFoundation, where a second framework open
would report "device busy" or even steal it), use the runtime gate `camera_set_enabled(false)`:

```rust
// At startup: disable the framework's built-in capture. Returns the previous state for paired restore.
let prev = global_api::camera_set_enabled(false);
// ... app-managed capture ...
// Hand control back to the framework:
global_api::camera_set_enabled(prev);
```

What the gate does while disabled (**it only blocks "open device"**, capture and rendering stay decoupled):

| Capability | While disabled |
|-----------|----------------|
| `camera_open` | returns `false` immediately and **registers no instance** (no later report); the reason is readable from `camera_error(id)` (includes the logical id and device index) |
| `camera_supported` | turns `false` too — pages show "capture is app-managed" instead of falsely reporting a device fault |
| `camera_list_devices` | unchanged (device listing only, no stream) |
| `camera_close` | unchanged (still call it to reclaim instances opened before disabling) |
| Frame presentation / `camera_capture` | unchanged: instances opened and surfaced before disabling keep delivering frames (call `camera_close` to stop capture) |

::: warning Disabling does not reclaim open instances
The runtime gate only blocks new `camera_open` calls and **never touches already-open instances**
(so a callback cannot silently kill a live preview). Call `camera_close(id)` explicitly to release
the device.
:::

## Code example

DSL declares the receiving surface:

```qml
VLayout {
    Surface { id: "cam_surface" width: 640px height: 480px background-color: #1a1a1a }
    HLayout {
        Button { text: "Open camera" @click: "open_camera" }
        Button { text: "Capture" @click: "capture_frame" }
        Button { text: "Close" @click: "close_camera" }
    }
}
```

Rust callbacks control it imperatively through the `global_api` facade, which forwards to the core
static `Camera` facade:

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn open_camera(&mut self) {
    // Note: asynchronous acceptance. true only means "request sent"; the device is usually still
    // authorising / opening a stream. The UI message loop is single-threaded and sequential, so a
    // blocking wait here would freeze it.
    if !global_api::camera_open("cam0", 0, 1280, 720, 30) {
        // false only means "this platform cannot even send the request" (no backend / Web insecure
        // context); there will be no later report.
        self.status = global_api::camera_error("cam0").unwrap_or_else(|| "open failed".to_string());
        return;
    }
    // Binding may happen immediately: bind does not require readiness. Once ready, LoadingTick
    // automatically puts the frame on screen.
    global_api::camera_bind_surface("cam0", "cam_surface");
    self.status = "Open requested (first use shows a system permission prompt); preview appears when ready".to_string();
}

#[callback]
async fn capture_frame(&mut self) {
    // Copy-free read of the latest frame: CameraFrame { rgba: Arc<Vec<u8>> (RGBA8888,
    // non-premultiplied), width, height }
    let info = global_api::camera_read("cam0", |frame| {
        format!("{}x{}", frame.width, frame.height)
    });
    self.status = format!("Captured {:?} frame", info);
}

#[callback]
async fn close_camera(&mut self) {
    global_api::camera_close("cam0"); // returns immediately: only sets a stop flag; reclamation is
                                      // handled by the capture side, never blocking the UI
}
```

Full example: `huiyu-gui-example/assets/ui/ac/camera.ui` plus `view/camera.rs`.

## Camera API (facade functions, multi-channel by `id`)

| Function | Description |
|----------|-------------|
| `camera_open(id, index, width, height, fps) -> bool` | **Asynchronously accepts** opening camera `index`: `true` only means the request was sent; final status arrives later. Reusing an id closes the old channel before opening the new one. |
| `camera_close(id) -> bool` | Close and request capture-side teardown (returns immediately, no join, to avoid freezing the UI loop). |
| `camera_is_open(id) -> bool` | Whether the channel is **actually ready** (set when the capture side reports success, not merely accepted). |
| `camera_error(id) -> Option<String>` | Most recent open / capture error (permission denied, device busy, frame stopped, etc.). |
| `camera_bind_surface(id, surface_id) -> bool` | Bind the receiving surface: **readiness is not required**; the capture side pre-downsamples to fit the surface with `contain`. |
| `camera_supported() -> bool` | Whether a usable capture backend exists on this platform (for early "not supported" copy); always `false` while the runtime gate is disabled. |
| `camera_set_enabled(enabled) -> bool` | Runtime enable/disable of **built-in capture** (`advice §1.1`); returns the previous state. Disabling only rejects new `open` calls and leaves enumeration / close / presentation untouched. |
| `camera_is_enabled() -> bool` | Whether built-in capture is currently allowed to open devices. |
| `camera_list_devices() -> Vec<CameraDevice>` | Enumerate cameras; each item's `index` is the value for `camera_open` (see below). |
| `camera_capture(id) -> Option<CameraFrame>` | Snapshot of the latest frame (RGBA8888, non-premultiplied, cloned); **may already be pre-downsampled** to the preview surface size. |
| `camera_capture_full(id) -> Option<CameraFrame>` | Snapshot at the **original capture resolution** (S5): same frame sequence and timestamp as `capture`, only the size differs; only the latest frame is kept, for app-side encoding / streaming. |
| `camera_read(id, f) -> Option<R>` | Copy-free frame read: the closure accesses shared frame data directly. |
| `camera_frame_seq(id) -> Option<u64>` | Monotonic frame sequence number, used by the UI to detect new frames. |

`CameraFrame { rgba: Arc<Vec<u8>>, width, height, timestamp_us, frame_seq }` — `timestamp_us` counts from instance `open`; `frame_seq` aligns the preview and encoding paths. The original and preview frames differ only in size: when a preview surface is bound and smaller than the capture resolution, `capture()` returns the downsampled frame while `capture_full()` stays at the device's original resolution (same frame sequence).

## Device enumeration

For machines with multiple cameras (built-in + USB, phone front / back), call
`camera_list_devices()`:

```rust
let devices = global_api::camera_list_devices();
for d in &devices {
    // CameraDevice { index, name, unique_id }: index can be passed straight to camera_open
    println!("[{}] {} ({})", d.index, d.name, d.unique_id);
}
if let Some(front) = devices.iter().find(|d| d.name.contains("Front")) {
    global_api::camera_open("cam0", front.index, 1280, 720, 30);
}
```

Enumeration is read-only: it does not touch the device, open a stream or trigger a permission
prompt. It is distinct from `camera_open`'s asynchronous acceptance. Information richness differs
by platform:

| Platform | Timing | Name / identifier |
|----------|--------|-------------------|
| Desktop | queried on the spot, returns in tens of milliseconds | friendly name + platform identifier (Windows symlink, etc.) |
| Android | immediate, **no CAMERA runtime permission needed** | NDK gives no friendly name; `name` looks like "Camera 1 (system id 1)" |
| iOS | immediate, **no camera permission needed** | `localizedName` plus "front/back" annotation; `unique_id` is `uniqueID` |
| Web | `enumerateDevices` is a Promise and cannot be awaited synchronously | **returns a cache immediately and refreshes in the background**; the first call is often empty |

::: warning Call twice on Web
Browser device labels are empty until the user grants permission, and `deviceId` may be temporary,
while enumeration is asynchronous. On Web the correct sequence is: **complete one `camera_open`
authorisation first**, then call `camera_list_devices()` to get the full list with real names
(later calls get progressively fresher).
:::

## Render pipeline

Capture side (a dedicated thread on desktop / Android / iOS, `requestAnimationFrame` or timed
callbacks on Web) → `CameraShared` (frame buffer + frame sequence, lock-free reads/writes) →
surface render converts RGBA to a pixmap for display. Pre-downsampling happens on the **capture
side** (target size from `Camera::preview_target`), so the UI thread has zero decode cost.

**Two presentation paths (M105 stream layer)**: by default the CPU double-buffer path is used —
a 33ms tick detects a new frame and marks dirty, then render converts it to a pixmap. If the preview
surface declares `stream: "true"` and attachment succeeds (wgpu backend only), the capture thread
pushes frames straight into the GPU stream layer in `deliver_frame`, presented independently; the
frame rate is no longer capped by the 33ms tick. `Camera` is already wired up — the app needs no
manual frame submission. Failed attachment (unsupported backend / capacity full) warns and falls
back to CPU automatically.

**Premultiplication**: camera frames have alpha 255 (non-premultiplied == premultiplied), so they
can be handed to the stream layer as premultiplied pixels with no full-frame conversion; the CPU
path's ImageData still follows the premultiplication rules in surface.md.

**App-side original frames (SDK streaming / encoding)**: preview and encoding share one capture;
the original frame is split off before downsampling —

```rust
// App-side callback: take the original-resolution frame for SDK encoding, off the UI loop
if let Some(frame) = global_api::camera_capture_full("cam0") {
    encoder.feed(frame.rgba.as_ref(), frame.width, frame.height, frame.frame_seq);
}
let preview_seq = global_api::camera_frame_seq("cam0"); // preview and original share the seq
```

The backend/core contract has four fixed steps: `open` acceptance → `report_opened` /
`report_error` for the final state → continuous `publish(id, rgba, w, h)` → `close` only sets a
stop flag. Device and session resources are reclaimed by the capture side; **core never joins**.

## Platform permissions

| Platform | Declaration required | Runtime behaviour |
|----------|----------------------|-------------------|
| Desktop | none (system privacy settings may deny globally) | open failure reported through `error` |
| Web | page must be in a **secure context** (HTTPS or `localhost`), otherwise `navigator.mediaDevices` is unavailable | browser permission prompt; denial reported as error |
| Android | `AndroidManifest.xml`: `<uses-permission android:name="android.permission.CAMERA"/>` (also declare `<uses-feature ... android:required="false"/>`) | CAMERA is dangerous; capture thread waits for permission before opening the stream; denial asks the user to enable it in system settings |
| iOS | `Info.plist`: `NSCameraUsageDescription` (missing means system denies immediately and may flag misuse) | `requestAccessForMediaType` shows a prompt; denial asks the user to enable it in system settings |

::: warning
- The preview refresh tick is 33ms (about 30fps ceiling), independent of the `fps` capture argument.
- After `close`, the last frame remains on the surface; clear it yourself (rewrite surface content or
  set a background).
- `index` is the system enumeration ordinal (iOS uses it for front/back switching; Web follows
  `enumerate_devices` videoinput order, with 0 meaning browser default). An invalid index does not
  make `open` return `false`; it is reported later through `error(id)`. Use
  `camera_list_devices()` for precise selection.
- If a ready device **stops producing frames** (taken by another app or reclaimed by the OS), the
  capture-side watchdog reports a terminal error within about 10s instead of silently going black.
- When a platform has no camera capability (no backend injected), `open` returns `false` and never
  panics; cross-platform apps can call `camera_supported()` to degrade gracefully.
:::

## Related components

- [Surface](surface.md)
- [Image](image.md)
- [Video](video.md)
- [Canvas](canvas.md)
- [Usb](usb.md)
- [Permissions](permissions.md)
