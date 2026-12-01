# Network interfaces and network status

## Overview

`Network` is a **platform-forked network-interface enumeration facade**: it reads the local
interface table once (name / friendly name / index / up / loopback / point-to-point / addresses /
gateway / DNS / DHCP / MTU / MAC) and derives conclusions such as "is online", "connection type",
"metered network", "data saver" and "preferred local IP". It is a pure query component: it holds **no
handle, needs no close, and changes no network configuration**.

| Platform | Backend | Data source |
|----------|---------|-------------|
| Desktop (Windows / macOS / Linux) | built-in `if-addrs` in core | Windows `GetAdaptersAddresses`, Unix-like `getifaddrs`; details in the table below |
| Android / iOS | built-in `if-addrs` in core | same Unix-like path; detail fields always `None` |
| Web | `huiyu-gui-platform-web` injects `NetworkOps` | browser sandbox **does not expose NICs**: one virtual interface plus `navigator.onLine`, `navigator.connection.type` and `connection.saveData` |

::: warning Network, like Microphone and Camera, is not a DSL component
The `Network` tag is not parsed by `create_widget` — it is a **pure static API facade** called
imperatively from Rust callbacks. The DSL only needs ordinary `Label`s to display results.
:::

The native built-in backend is gated by core's `sys-network` feature (on by default); Web capability
is injected at startup via `platform::set_network_ops`. With neither, `network_supported()` is
`false` and enumeration returns an empty list.

## Code example

The DSL only needs plain text containers (the demo page is "three summary cards + interface list"):

```qml
VLayout {
    HLayout {
        VLayout {
            Label { text: "Online status" font-size: 12px color: #909399 width: match_parent height: 20px }
            Label { text: {{online_text}} font-size: 22px font-weight: bold color: #1f2329 width: match_parent height: 30px }
        }
        VLayout {
            Label { text: "Connection type" font-size: 12px color: #909399 width: match_parent height: 20px }
            Label { text: {{type_text}} font-size: 22px font-weight: bold color: #1f2329 width: match_parent height: 30px }
        }
    }
    Label { text: {{interfaces_text}} font-size: 13px color: #606266 width: match_parent height: wrap_content multiline: true }
    Button { text: "Re-enumerate" @click: "refresh_network" }
}
```

Rust callback formatting (through the `global_api` facade, forwarding to the core static `Network`
facade):

```rust
use huiyu_gui::core::common::global_api;

#[callback]
async fn refresh_network(&mut self) {
    if !global_api::network_supported() {
        self.online_text = "Unavailable".to_string();
        return;
    }
    // C2: one refresh obtains the full snapshot (interfaces + online + type + metered); the UI does
    // not enumerate each piece separately.
    let snap = global_api::network_refresh();
    self.online_text = if snap.online { "Online" } else { "Offline" }.to_string();
    self.type_text = snap.connection_type.label().to_string();
    self.ip_text = global_api::network_primary_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|| "-".to_string());

    let mut out = String::new();
    for i in snap.interfaces.iter() {
        // NetworkInterfaceInfo fields below; one interface may hold several addresses (IPv4 + IPv6)
        out.push_str(&format!("{} [{}] {}\n", i.name, if i.is_up { "up" } else { "down" },
            i.addresses.iter().map(|a| a.ip.to_string()).collect::<Vec<_>>().join(" · ")));
        // C1 details: show "-" rather than 0 / empty string when unavailable; DHCP is tri-state
        out.push_str(&format!("    Gateway {} · MTU {} · DHCP {} · MAC {}\n",
            i.gateway.map(|g| g.to_string()).unwrap_or_else(|| "-".into()),
            i.mtu.map(|m| m.to_string()).unwrap_or_else(|| "-".into()),
            match i.is_dhcp { Some(true) => "yes", Some(false) => "no", None => "unknown" },
            i.hw_addr.clone().unwrap_or_else(|| "-".into())));
    }
    self.interfaces_text = out.trim_end().to_string();
}
```

Full example: `huiyu-gui-example/assets/ui/ac/network.ui` plus `view/network.rs`.

## Network API (all static queries)

| Function | Description |
|----------|-------------|
| `network_supported() -> bool` | Whether this platform has an enumeration backend (native `sys-network`, Web capability slot injected) |
| `network_list_interfaces() -> Vec<NetworkInterfaceInfo>` | Enumerate **all** interfaces (including loopback) in system order; empty on failure / no backend |
| `network_is_online() -> bool` | Native criterion = an interface that is non-loopback + up + at least one non-link-local address; Web uses `navigator.onLine` |
| `network_connection_type() -> NetworkConnectionType` | `Ethernet` / `Wifi` / `Cellular` / `Unknown` (native heuristic, Web browser report) |
| `network_primary_ip() -> Option<IpAddr>` | Preferred local IP: first global IPv4 on a non-loopback up interface, falling back to its IPv6 address |
| `network_snapshot() -> NetworkSnapshot` | Interfaces + online + type + metered + data saver in one call, with a **2s TTL cache** (N reads in one frame enumerate once) |
| `network_refresh() -> NetworkSnapshot` | Force re-enumeration and rewrite the cache (after hot-plug or for a "refresh" button) |
| `network_metered() -> Option<bool>` | Metered network (`None` = cannot determine; C3) |
| `network_save_data() -> Option<bool>` | Data saver enabled (`None` = cannot determine) |
| `network_tcp_ping(host, port, timeout_ms) -> Option<u32>` | TCP handshake time in ms, `None` on failure / timeout (D1; **run on a background thread**) |
| `network_dns_lookup(host) -> Vec<IpAddr>` | DNS resolution, empty on failure (D1; always empty on wasm) |
| `network_set_change_listener(Option<NetworkChangeListener>) -> bool` | Register / clear a change listener (D2; Web browser events, native 3s polling; last registration wins) |

## Data structures

`NetworkInterfaceInfo` (one NIC):

| Field | Type | Description |
|-------|------|-------------|
| `name` | `String` | system identifier: `en0` / `eth0` / `wlan0` on Unix-like, adapter unique name (GUID-like) on Windows |
| `friendly_name` | `Option<String>` | friendly name (**Windows only**, e.g. "Ethernet", "WLAN"); `None` elsewhere |
| `index` | `Option<u32>` | system interface index (`if_nametoindex` / Windows `IfIndex`) |
| `is_loopback` | `bool` | loopback interface (all addresses `127.0.0.1` / `::1`) |
| `is_up` | `bool` | operational up |
| `is_p2p` | `bool` | point-to-point interface (VPN / tunnel) |
| `addresses` | `Vec<NetworkAddress>` | addresses on this interface (may contain both IPv4 and IPv6) |
| `gateway` | `Option<IpAddr>` | default gateway (`None` if unavailable) |
| `dns` | `Vec<IpAddr>` | DNS servers (empty if unavailable; on Linux system-wide `/etc/resolv.conf`, not guaranteed per-interface) |
| `is_dhcp` | `Option<bool>` | whether addresses came from DHCP (only Windows can determine; otherwise `None`) |
| `mtu` | `Option<u32>` | interface MTU (`None` if unavailable) |
| `hw_addr` | `Option<String>` | hardware / MAC address, e.g. `00-11-22-33-44-55` |

`NetworkAddress` (one address): `ip: IpAddr`, `netmask: Option<IpAddr>` (same family as `ip`, `None`
if unavailable), `prefix_len: Option<u8>` (CIDR prefix such as `24` / `64`).

`NetworkConnectionType`: `Ethernet` / `Wifi` / `Cellular` / `Unknown`, with `as_str()` (stable short
name for UI / logs) and `label()` (display name).

`NetworkSnapshot` (returned by `network_snapshot` / `network_refresh`):

| Field | Type | Description |
|-------|------|-------------|
| `interfaces` | `Vec<NetworkInterfaceInfo>` | all local interfaces including loopback |
| `online` | `bool` | whether online |
| `connection_type` | `NetworkConnectionType` | connection type |
| `metered` | `Option<bool>` | metered network (`None` = cannot determine) |
| `save_data` | `Option<bool>` | data saver mode (`None` = cannot determine) |
| `age_ms` | `u64` | snapshot age in ms: 0 when freshly generated, elapsed time when read from cache |

`NetworkChangeListener = Arc<dyn Fn(&NetworkSnapshot) + Send + Sync>` receives the **new snapshot
after a change**.

## Interface detail data sources

`if-addrs` supplies only addresses and masks; details come from platform-specific supplementary
sources. Unavailable means `None` / empty, never `0` or an empty string standing in:

| Platform | Source | Fields provided |
|----------|--------|-----------------|
| Windows | one PowerShell call to `Get-NetIPConfiguration` / `Get-NetAdapter` / `Get-NetIPInterface` (UTF-8, no window), matched by friendly name (`InterfaceAlias`) | gateway / DNS / MTU / MAC / DHCP |
| Linux | `/proc/net/route` (default gateway), `/sys/class/net/<if>/address` (MAC), `.../mtu`, `/etc/resolv.conf` (system DNS) | gateway / DNS / MTU / MAC (DHCP always `None`) |
| macOS / Android / iOS / Web | none yet | all `None` / empty |

::: tip Why Windows does not use `GetAdaptersAddresses` FFI
Core introduces no `windows` dependency and writes no `unsafe` (pure Rust rule). The PowerShell
approach starts **one** child process per real enumeration (script output is cached for another 2s
inside the module, so asking per-interface details does not multiply into N processes), and failure
returns `None` without affecting the main flow. If child-process overhead becomes an issue, put FFI
in a desktop platform crate (not core) and inject it through the capability slot.
:::

## Snapshot cache (C2)

`is_online()` / `connection_type()` / `list_interfaces()` / `primary_ip()` / `metered()` /
`save_data()` all share one 2s TTL snapshot: N calls in the same frame cause **one** system
enumeration (asserted in tests with `__enumeration_count()`). Hot-plug changes may lag by one TTL;
use `network_refresh()` for immediate reflection. The old "enter page + refresh once each" pattern
is unnecessary — reading the snapshot per frame will not saturate system calls.

## Diagnostics and change notification (D1 / D2)

- **TCP probe**: `network_tcp_ping(host, port, timeout_ms)` times `TcpStream::connect_timeout` and
  returns `Option<u32>` (`None` on failure / timeout); `network_dns_lookup(host)` uses
  `ToSocketAddrs`. Both are **blocking** and must run on a background thread (or the blocking
  segment of an async task), never synchronously in the UI loop. The demo posts results back to a
  frame tick through atomic flags.
- **Change listener**: after
  `network_set_change_listener(Some(Arc::new(|snap| { ... })))`:
  - **Web**: `platform-web` attaches `window` `online` / `offline` and `navigator.connection`
    `change` events, forcing a `refresh()` before each callback (turning off Wi-Fi / unplugging
    cable triggers almost immediately);
  - **native**: a background thread forces a refresh every 3s and compares a fingerprint
    (online / type / interface names and addresses), invoking the callback only on change;
  - repeated `set` calls replace the previous listener; `None` cancels. Windows
    `NotifyIpInterfaceChange` is not used (would require windows-rs FFI in core); polling is uniform.
  - never call `Network::*` from inside the callback (deadlock with the listener thread / event
    re-entrancy).

## Platform differences and known trade-offs

- **Web cannot see real NICs**: the sandbox hides the interface list, so the backend returns one
  virtual interface named `"browser"` with empty `addresses`; online status and connection type come
  from browser APIs. Web pages show a "browser view", not the machine's real interface table.
- **Native connection type is heuristic**: interface names are inferred (`wl*` / `wlan*` → Wi-Fi,
  `en*` / `eth*` → Ethernet, `rmnet*` / `ccmni*` → cellular); Windows also checks friendly names
  containing wireless / WLAN / Ethernet terms. **Not guaranteed accurate** — precise detection
  would need platform APIs such as Windows `INetworkListManager` or Android `ConnectivityManager`.
- **Detail-field differences**: MAC / MTU, gateway / DNS are available only on Windows and Linux;
  DHCP only on Windows; macOS / Android / iOS / Web are always `None` (known trade-off).
- **Metered / data saver** currently only lights up on Web (`navigator.connection.type` /
  `saveData`); native returns `None`, strictly distinct from "not metered".
- **No Wi-Fi scanning / connecting / throughput stats / IP or gateway changes**: this component only
  observes, never manages (recorded non-goal).
- **Cost**: one native enumeration is a millisecond-level system call, already protected by the 2s
  TTL cache; reading `snapshot()` per frame triggers a real enumeration only at each TTL boundary.
  `network_refresh()` forces enumeration and suits a "refresh" button, not per-frame use.

## Notes

- **Windows `name` vs `friendly_name`**: `if-addrs` puts the friendly name in `name` and the adapter
  unique name (GUID) in `adapter_name`; this component swaps them so `name` = GUID unique name and
  `friendly_name` = readable name (e.g. "WLAN 3"). Prefer `friendly_name` in UI (the demo does);
  displaying `name` directly gives a GUID string.
- **Windows details verified on real hardware (2026-10)**: `WLAN 3`'s gateway / netmask (`/24` =
  `255.255.255.0`) / DHCP / DNS / MTU / MAC matched `ipconfig /all` item by item (matching uses the
  friendly name `InterfaceAlias`, not the GUID).
- Loopback interfaces also appear (`is_loopback = true`); filter them when selecting "usable
  addresses".
- `is_up` reflects **interface state**, not "can reach the internet"; `network_is_online()` uses the
  non-loopback + up + non-link-local combination and can still be affected by firewalls / routing
  policy.
- Web `navigator.connection` is experimental (unavailable in some browsers); when missing,
  `connection_type()` returns `Unknown` without panicking.
- `tcp_ping` / `dns_lookup` always return `None` / empty on wasm (browsers expose no raw sockets);
  change notification on Web is attached directly to browser events by the platform backend.
- Change-listener callbacks run on the framework background thread on native and on the JS event
  callback thread on Web; in both cases they must **not** call `Network::*` again or block for long.

## Related components

- [Microphone](microphone.md)
- [Camera](camera.md)
- [Label](label.md)
- [Usb](usb.md)
- [Permissions](permissions.md)
