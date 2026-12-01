# Usb device access

## Overview

`Usb` is a **platform-forked USB device facade**: it enumerates the system device table, opens /
closes devices by handle and performs one-shot reads / writes on bulk / interrupt endpoints. Like
[Camera](camera.md), [Microphone](microphone.md) and [Network](network.md), it is a **non-DSL
component** — no widget instance, no layout or drawing, just a set of static methods.

v1 is a **simple landing**: desktop only. Web / Android / iOS are not wired up.

| Platform | Backend | Notes |
|----------|---------|-------|
| Desktop (Windows / macOS / Linux) | built-in [`nusb`](https://docs.rs/nusb) in core (`sys-usb` feature, on by default) | Windows WinUSB, macOS IOKit, Linux usbfs; all Rust, no C / FFI |
| Web | not wired | WebUSB requires a user gesture to select a device and a HTTPS secure context; `usb_supported()` is always `false` |
| Android | not wired | would need `UsbManager` + JNI + device-authorisation dialog; out of scope for v1 |
| iOS | not wired | no general USB host API; out of scope for v1 |

::: warning Usb is not a DSL component
The `Usb` tag is not parsed by `create_widget` — it is a **pure static API facade** called
imperatively from Rust callbacks. The DSL uses ordinary `Label`s for results (demo page `ac/usb`).
:::

Web / Android / iOS may inject the capability slot `platform::UsbOps` via
`platform::set_usb_ops`; without it `usb_supported()` is `false`, enumeration returns empty and
opening always fails. The slot is reserved for future WebUSB / Android support, not current
availability.

## Code example

The DSL only needs text and a few buttons:

```qml
VLayout {
    Label { text: {{devices_text}} font-size: 13px color: #606266 width: match_parent height: wrap_content multiline: true }
    Button { text: "Re-enumerate" @click: "refresh_usb" }
    Button { text: "Open" @click: "open_selected" }
    Button { text: "Endpoint I/O demo" @click: "loopback_io" }
}
```

Rust callbacks (through the `global_api` facade):

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn refresh_usb(&mut self) {
    if !global_api::usb_supported() {
        self.devices_text = "No USB backend on this platform (v1 is desktop-only)".to_string();
        return;
    }
    // Read-only descriptors: does not open devices or trigger authorisation
    let devices = global_api::usb_list_devices();
    self.devices_text = devices
        .iter()
        .map(|d| {
            format!(
                "{} {} · {} · interfaces {:?} · id {}",
                d.vid_pid(),
                d.product.as_deref().unwrap_or("(no product name)"),
                d.class_label(),
                d.interfaces,
                d.id
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
}

#[callback]
async fn open_selected(&mut self) {
    let Some(device) = global_api::usb_list_devices().into_iter().next() else { return };
    // Single-interface devices use usb_open (claims interface 0); composite devices use
    // usb_open_interface(id, n)
    if !global_api::usb_open(&device.id) {
        self.status = global_api::usb_error(&device.id).unwrap_or_else(|| "unknown reason".to_string());
    }
}

#[callback]
async fn loopback_io(&mut self) {
    let Some(device) = global_api::usb_list_devices().into_iter().next() else { return };
    if !global_api::usb_is_open(&device.id) {
        self.io_text = "Open the device first".to_string();
        return;
    }
    // Read / write on a background thread: read blocks up to timeout_ms, write blocks to completion
    let id = device.id.clone();
    std::thread::spawn(move || {
        let ok = global_api::usb_write(&id, 0x01, b"HUIYU-USB");
        let data = global_api::usb_read(&id, 0x81, 64, 800);
        tracing::info!("write={ok} read={data:?}");
    });
}
```

Full example: `huiyu-gui-example/assets/ui/ac/usb.ui` plus `view/usb.rs`.

## Usb API (facade functions)

| Function | Description |
|----------|-------------|
| `usb_supported() -> bool` | Whether this platform has a USB backend (desktop `sys-usb`, others capability slot) |
| `usb_list_devices() -> Vec<UsbDeviceInfo>` | Enumerate system USB devices (read-only descriptors, no open); empty on failure / no backend |
| `usb_open(id) -> bool` | Open the device and claim **interface 0**; failure reason via `usb_error`; repeated opens are idempotent |
| `usb_open_interface(id, interface) -> bool` | Open and claim a specific interface (composite devices) |
| `usb_close(id) -> bool` | Close the handle and release the interface; repeated close returns `false` |
| `usb_is_open(id) -> bool` | Whether the handle is open |
| `usb_error(id) -> Option<String>` | Most recent failure reason (cleared on successful open / close) |
| `usb_read(id, endpoint, max_len, timeout_ms) -> Option<Vec<u8>>` | One **blocking** read from an IN endpoint: `None` = failure, `Some(empty)` = timeout with no data |
| `usb_write(id, endpoint, data) -> bool` | One **blocking** write to an OUT endpoint (returns when the system confirms completion or errors) |
| `usb_set_hotplug_listener(Option<UsbHotplugListener>) -> bool` | Register / stop hot-plug callbacks (desktop 2s polling; always `false` with no backend) |

## Data structures

`UsbDeviceInfo` (one device):

| Field | Type | Description |
|-------|------|-------------|
| `id` | `String` | opaque facade handle key: `vid:pid:serial` when a serial number exists, otherwise `vid:pid:bus#address` |
| `vendor_id` / `product_id` | `u16` | `idVendor` / `idProduct` |
| `serial_number` | `Option<String>` | serial number (`None` if the descriptor does not provide it or the OS did not cache it) |
| `manufacturer` / `product` | `Option<String>` | manufacturer / product strings (**usually `None` on Windows**, which does not cache them) |
| `bus` | `String` | bus / host controller identifier (bus number on Linux, controller identifier on Windows / macOS) |
| `device_address` | `Option<u8>` | device address on the bus |
| `class_code` / `subclass_code` / `protocol_code` | `u8` | descriptor class / subclass / protocol; `class_code = 0x00` means per-interface declarations |
| `interfaces` | `Vec<u8>` | interface numbers (composite devices can pass one to `usb_open_interface`) |

Also provides `vid_pid()` (short `046d:c52b` string) and `class_label()` (class name such as "HID",
"mass storage" or "vendor-specific").

`UsbHotplugEvent`: `connected: bool` (`true` plugged in / `false` removed) plus
`device: UsbDeviceInfo` (on removal, the last enumerated snapshot).

`UsbHotplugListener = Arc<dyn Fn(&UsbHotplugEvent) + Send + Sync>` runs on the **background polling
thread**.

## Endpoint read / write semantics

- **Endpoint addresses are full addresses**: IN endpoints must have bit 7 set (e.g. `0x81`), OUT
  endpoints must have it clear (e.g. `0x01`); reversed addresses are rejected with a readable error.
- **Transfer type comes from the interface descriptor**: only bulk and interrupt are supported;
  control transfers use the default pipe and isochronous is out of v1 scope (skipped during
  enumeration, and read / write reports "no endpoint on interface").
- **Three `usb_read` results**: `None` = call failure (handle not open / endpoint missing / system
  error); `Some(empty)` = no data by `timeout_ms` (**polling semantics, not an error**);
  `Some(data)` = bytes read.
- **`usb_write` blocks until the system confirms completion** and returns whether everything was
  sent; a bulk endpoint giving no response is device behaviour, not a business meaning of the return
  value.
- Each call temporarily opens the endpoint and creates a transfer buffer, suited to low-frequency
  "command + response". **For high-frequency inbound packets, start your own background read loop**
  and post results back through a sink / atomic flag — do not call `usb_read` per frame.

::: tip Never wait synchronously in the UI message loop
`usb_read` blocks up to `timeout_ms` and `usb_write` blocks to completion. The demo puts I/O on a
background thread and retrieves results through atomic flags in a `FrameAnimation` callback (same
pattern as `ac/network` probing).
:::

## Hot-plug listener

After `usb_set_hotplug_listener(Some(Arc::new(|event| { ... })))`:

- desktop uses the framework's **own polling thread** (one round every 2s, comparing device `id`
  sets), not nusb's hotplug feature;
- devices already plugged in at registration time do **not** count as "just connected" — only later
  changes invoke the callback (baseline snapshot);
- repeated registration replaces the previous listener; passing `None` stops it (up to 500ms lag);
- callbacks run on the background thread, **must not block**, and must not call `Usb::*` again
  (mutual wait with the polling thread).

## Platform prerequisites

Open failures are usually unmet system prerequisites, not framework bugs:

| Platform | Prerequisite |
|----------|--------------|
| Windows | target device (or interface) must be bound to the **WinUSB** driver: firmware supplies WCID / MS OS descriptors, or install manually with Zadig; interfaces claimed by a system class driver (HID / mass storage / serial) **cannot be claimed directly** |
| Linux | `/dev/bus/usb/...` must be writable (udev rule to allow non-root; most distributions are root-only by default) |
| macOS | sandboxed apps need the `com.apple.security.device.usb` entitlement; devices with kernel drivers are inaccessible |

## Platform differences and known trade-offs

- **Desktop only**: WebUSB needs a user-gesture authorisation and cannot enumerate in the
  background, Android needs `UsbManager` JNI plus runtime authorisation, and iOS has no general USB
  host API — none are wired up now; when `usb_supported()` is `false`, pages show an explanation
  rather than pretending support.
- **No driver installation / kernel-driver unbinding / CDC-ACM serial protocol parsing / firmware
  upgrade / automatic reconnect**: these need platform privileges or device protocol knowledge and
  are outside v1.
- **`id` instability**: devices without a serial number may change their
  `vid:pid:bus#address` after unplug / replug; re-enumerate before reopening an old `id`.
- **Windows string descriptors**: the OS does not cache manufacturer / product strings, so
  `manufacturer` / `product` are usually `None`; maintain your own `vid_pid` mapping if names are
  needed.
- **Endpoint addresses are device-specific**: the demo's `0x01` / `0x81` only show the shape;
  real devices must use their interface descriptor (`UsbDeviceInfo::interfaces` gives only interface
  numbers; endpoint tables come from device documentation).
- **macOS configuration fallback**: vendor-class devices may not be auto-configured by the OS;
  `open` actively calls `set_configuration(1)` when there is no active configuration.

## Notes

- **Open is idempotent**: calling `usb_open` again on an already-open `id` returns `true` without
  claiming the interface twice.
- **Failure reasons always go through `usb_error`**: `usb_open` / `usb_read` / `usb_write` return
  only bool / `Option`; concrete text (for example "failed to open device: ... (Windows needs WinUSB
  bound for this device / interface)") is recorded by the facade and cleared on successful open /
  close.
- **Handles and interfaces are process-wide shared state**: after closing an `id`, all views'
  reads / writes on that `id` immediately fail; make sure no background thread is still using it.
- **Enumeration triggers no authorisation**: `usb_list_devices` only reads the system device table
  and shows no permission prompt; real permission / ownership problems surface at `usb_open`.
- **With no backend everything is false**: `usb_supported()` `false` ⇒ `usb_list_devices` returns
  empty, `usb_open` fails, `usb_set_hotplug_listener` returns `false`; nothing panics.

## Related components

- [Camera](camera.md)
- [Microphone](microphone.md)
- [Network](network.md)
- [Label](label.md)
- [Permissions](permissions.md)
