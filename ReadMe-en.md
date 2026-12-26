[简体中文](ReadMe.md) | **English**

<div align="center">

![Huiyu GUI — Cross-platform native self-drawn GUI framework](docs/assets/cover.png)

**27-second interactive demo: theme switching · component catalog · live Slider / CheckBox / Tab / Table / pagination interaction**

![Huiyu GUI 27-second interactive demo](docs/assets/demo.gif)

[▶ Download HD demo video (MP4)](docs/assets/demo.mp4)

# Huiyu GUI

**Pure Rust · Cross-platform · Self-drawn declarative GUI framework**

One `.ui` declaration + Rust view model, compiled to **Desktop / Web / Android / iOS**

[![Rust 2024](https://img.shields.io/badge/Rust-2024-dea584?logo=rust)](https://www.rust-lang.org/)
[![crates.io](https://img.shields.io/crates/v/huiyu-gui.svg)](https://crates.io/crates/huiyu-gui)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue)](LICENSE-APACHE.txt)
[![Platforms](https://img.shields.io/badge/Platforms-Desktop%20%7C%20Web%20%7C%20Android%20%7C%20iOS-6d28d9)](#rendering-and-platform-matrix)

</div>

---

## What is this

Huiyu GUI separates **UI structure** from **business logic**: interfaces are described in QML-flavoured `.ui` text files by component hierarchy and embedded into the binary at compile time; logic lives in Rust `struct` view models, bound to the UI through three macros — `#[view]` / `#[view_impl]` / `#[callback]`. Composition replaces inheritance, and rendering, layout, and the event loop are all self-contained with no system widget library.

The core rendering stack is **pure Rust, self-drawn**: **tiny-skia** rasterization + **cosmic-text** shaping by default, with dirty-rectangle incremental rendering and a persistent canvas. When more GPU power is needed, switch to **wgpu GPU direct output** and optionally layer 3D scenes on top. The core introduces no C/FFI bindings — one codebase delivers to four platforms.

## Why Huiyu GUI

| Highlight | Description |
|-----------|-------------|
| **One codebase, four native targets** | `app_main!` generates Desktop / Web(WASM) / Android / iOS entry points; each platform owns its windowing, event loop and presentation layer, with platform capabilities injected through capability slots — no platform branching in business code |
| **Pure Rust native self-drawing** | tiny-skia + cosmic-text + resvg form a complete self-drawn stack; no system widget wrappers, no C runtime; identical visuals across all four targets, lighter packaging and cross-compilation |
| **CPU / GPU dual path** | Default CPU software rendering (dirty-rect incremental + row-band parallel rasterization + persistent canvas); `wgpu` feature switches to GPU direct output; Web defaults to WebGPU with tiny-skia fallback; `vello-cpu` is also available |
| **Declarative DSL + type-safe logic** | `{{field}}` / `{{expression}}` bindings, `$field` / `$index` template variables, async `@click` callbacks; `Include` inlines at compile time; custom components via both DSL templates and Rust factories |
| **Batteries included** | 79 built-in DSL tags, 19 chart types, `Style` blocks and tokens, theme skinning, i18n, state machines and implicit animations; heavy capabilities (camera / microphone / audio / video / USB / WebView) behind opt-in features |

## Rendering and platform matrix

| Platform | Rasterization | Presentation | Notes |
|----------|---------------|--------------|-------|
| Desktop (Windows / macOS / Linux) | tiny-skia CPU (default, row-band parallel) / `WgpuRender` GPU (opt-in) / `vello-cpu` | softbuffer / wgpu swapchain | Incremental dirty rects + persistent canvas, zero regressions by default |
| Web (wasm32) | wgpu / WebGPU (default) / tiny-skia (soft fallback) | Canvas | Single canvas; multiple windows open in new tabs |
| Android | tiny-skia CPU | `AndroidSurface` zero-copy direct write | NativeActivity entry point |
| iOS | tiny-skia CPU | `MetalSurface` (CAMetalLayer) | Code and packaging pipeline ready; not fully verified on device |

## Theme skinning

Built-in `Style` rules + `var(--token)` runtime semantic palette: one palette drives both the named `Theme` and the style tokens, so switching skins **never rebuilds the widget tree** — input, scroll and pagination state are all preserved. Run `cargo run -p huiyu-gui-example` and switch between the three built-in skins from the theme bar:

![Three Huiyu GUI skins side by side: Default Blue / Eye-care Green / Elegant Purple](docs/assets/skins-compare.png)

**Default Blue · `#409EFF`**

![Huiyu GUI example launcher in Default Blue skin](docs/assets/skin-blue.png)

**Eye-care Green · `#18A058`**

![Huiyu GUI example launcher in Eye-care Green skin](docs/assets/skin-green.png)

**Elegant Purple · `#7C5CE0`**

![Huiyu GUI example launcher in Elegant Purple skin](docs/assets/skin-purple.png)

## Example launcher

The launcher itself is a data-driven showcase: 30 example entries are presented as a brand header, theme bar, and a six-column rounded card grid — no hand-stacked card declarations.

- **GridLayout + Repeater**: `GridLayout { columns: 6 }` hosts `Repeater { model: {{cards}} }`; one delegate template expands into 30 cards (glyph badge / title / description / "Enter →") arranged in 6 columns × 5 rows.
- **One callback, reverse lookup**: every card button uses `@click: "goto_card"` and resolves its target via `global_api::repeater_item_field(event.widget_id, "target")`.
- **Data-driven theme bar**: `Repeater { model: {{themes}} }` expands the three skin buttons, marking the active one with `✓` and switching skins via the `skin` field.
- **Semantic skinning**: cards / text / borders / buttons use `Style` semantic classes and `var(--page)` tokens, so theme changes never rebuild the widget tree.

See [`huiyu-gui-example/assets/ui/ac/launcher.ui`](huiyu-gui-example/assets/ui/ac/launcher.ui) and [`huiyu-gui-example/src/view/launcher.rs`](huiyu-gui-example/src/view/launcher.rs).

## Quick start in 30 seconds

**1）Add the facade crate:**

```toml
[dependencies]
huiyu-gui = "0.1"
```

**2）Application entry (`src/lib.rs`, identical on all four platforms):**

```rust
pub mod view;   // contains #[view("zoo.ui")] view module

huiyu_gui::app_main! {
    start_view = "zoo",   // matches the view name in #[view("zoo.ui")]
}
```

Desktop `src/main.rs` is a single line; Web / Android / iOS entry points are generated by the macro:

```rust
huiyu_gui::app_main_bin!(my_app);
```

**3）View model (`src/view/zoo.rs`):**

```rust
#[view("zoo.ui")]
pub struct ZooModel {
    pub title: String,          // bound by {{title}}
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    async fn on_create(&mut self) { self.title = "Hello Huiyu GUI".into(); }

    #[callback]                 // referenced by @click in the UI
    async fn on_click(&mut self) { /* business logic */ }
}
```

**4）UI declaration (`assets/zoo.ui`):**

```qml
Window {
    title: "Example"
    width: 480
    height: 320
    VLayout {
        width: match_parent
        height: match_parent
        space: 12px
        padding: 24px
        Label  { text: {{title}} font-size: 20px }
        Button { text: "Click me" @click: "on_click" }
    }
}
```

**5）Run the bundled example:**

```powershell
cargo run -p huiyu-gui-example
```

## Optional capabilities (Cargo features)

| Feature | Description |
|---------|-------------|
| `wgpu` | Desktop GPU direct output (`WgpuRender` + `GpuPresent`) |
| `3d` | Layer `Scene3D` PBR scenes on GPU output (Desktop) |
| `tiny-skia` / `vello-cpu` | CPU raster backends; `tiny-skia` also serves as Web's soft fallback |
| `hy-par-raster` | Row-band parallel rasterization (on by default on Desktop; A/B via `HYGUI_PAR_RASTER=0`) |
| `camera` / `audio` / `video` | Camera capture and recording, audio playback/microphone, H.264/VP9/MJPEG decoding |
| `webview` / `preview` | System WebView embedding and PDF/Word/Excel/Markdown document preview (Desktop) |

Disabled features are not compiled; their components still parse and lay out, degrading to placeholders.

## Workspace layout

Applications only depend on the facade crate `huiyu-gui`; the framework is split by responsibility:

| Crate | Responsibility |
|-------|----------------|
| `huiyu-gui` | Facade crate, unified exports and `app_main!` |
| `huiyu-gui-core` / `huiyu-gui-ui` | Core runtime (app / window / widgets / events) and DSL parsing, layout solving, widget factory |
| `huiyu-gui-macros` | Proc macros `#[view]` / `#[view_impl]` / `#[callback]` / `app_main!` |
| `huiyu-gui-graphics` | `Render` / `PresentSurface` graphics abstractions |
| `huiyu-gui-render-tiny-skia` / `-wgpu` / `-vello-cpu` | CPU / GPU / vello-CPU raster backends |
| `huiyu-gui-platform-desktop` / `-web` / `-android` / `-ios` | Windowing, event loops and platform capability integration for four targets |
| `huiyu-gui-common` / `huiyu-gui-build` | Shared primitives and packaging tools |
| `huiyu-gui-example` / `huiyu-gui-designer` | Live example suite and visual designer |

## Documentation and examples

- [English handbook (condensed)](huiyu-gui/documents/en/handbook.md) — component index, `.ui` syntax, data binding, events, layout, custom components, packaging
- [English documentation index](huiyu-gui/documents/en/index.md) · [English component doc index](huiyu-gui/documents/en/SUMMARY.md)
- [Complete Chinese handbook](huiyu-gui/documents/zh/handbook.md)
- [Runtime switches (environment variables)](huiyu-gui/documents/zh/environment_variables.md) · [Styles and themes](huiyu-gui/documents/zh/style.md)
- [Surface / Camera / GPU guide](huiyu-gui/documents/en/surface.md)
- [Example source](huiyu-gui-example/src/view/) · [Example `.ui` assets](huiyu-gui-example/assets/)

## License

**Apache-2.0** — see [LICENSE-APACHE.txt](LICENSE-APACHE.txt).

## Caveats

### Html / WebView fails to display, or the window freezes when entering the Html page

**Cause**: On Windows desktop, Html is rendered by the system WebView2, which uses a multi-process architecture. If the host process tree prevents Chromium from launching its `renderer` child process (common with Git Bash, restricted sandbox terminals, or EDR / DLP / WDAC blocking), the WebView2 browser process starts but no page loads; wry's wait for its initialization callback blocks the UI thread, resulting in a blank area or a frozen window. This is usually a launch-environment / security-policy restriction, not a framework bug or a missing WebView2 installation.

**How to fix (try in order)**:

1. **Use an allowed launch chain (most common fix)**: launch from an **IDE Run configuration / PowerShell / cmd**, not from Git Bash or a sandboxed terminal.
   ```powershell
   cargo run -p huiyu-gui-example
   ```
   or run the built executable: `.\target\debug\huiyu-gui-example.exe`.
2. **Verify the WebView2 Runtime is installed**: preinstalled on most Win10/11 systems; otherwise install Microsoft Edge WebView2 Runtime (Evergreen) from Microsoft.
3. **Allow WebView2 child processes**: if still blank, allow `msedgewebview2.exe` and its child processes (renderer, gpu-process, utility/network, crashpad-handler) in your security/sandbox policy, and **do not inject DLLs** into them. Preserve default ACLs and the LowIL label on the WebView2 Runtime folder, and default ACLs on the app user data folder (`<exe>.exe.WebView2`) so LowIL / AppContainer processes can read/execute the runtime and write to that folder.
4. **Do not run as SYSTEM / Windows Service**: WebView2 does not support Session 0; run as a standard user in an interactive logged-in session.
5. **Verify the `webview` Cargo feature is enabled**: without it, Html degrades to a placeholder color block as expected.

**How to verify**: in Task Manager, check whether an `msedgewebview2.exe` child process with `--type=renderer` appears under `huiyu-gui-example.exe`; if so, web pages render normally. Also check Event Viewer (Application / System logs) for WDAC, AppLocker, Controlled Folder Access, or DLP blocks, and crash dumps under `<exe>.exe.WebView2\EBWebView\Crashpad\reports\`.

**Fallback protection**: a built-in **10-second creation watchdog** aborts the wait, restores UI responsiveness, and reports "网页加载失败：WebView 创建超时或系统 WebView 不可用" (page load failed: WebView creation timed out or system WebView unavailable); the component will not retry until the page is re-entered. If you see this message, follow steps 1–4 above.

**Web (wasm) note**: Html degrades to an `<iframe>`; sites with a CSP `frame-ancestors` policy (e.g. Baidu) refuse embedding and appear blank. Use an embeddable URL to verify.
