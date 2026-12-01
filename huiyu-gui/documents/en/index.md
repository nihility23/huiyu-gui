# Huiyu GUI

> A cross-platform GUI framework written in **Rust**, with a **QML-style declarative `.ui` DSL**.
> One UI declaration plus a Rust view model compiles to **desktop / Web (WASM) / Android / iOS**.

---

## What it is

Huiyu GUI keeps structure and logic separate:

- **UI** is described in `.ui` text files as nested components (QML style), embedded at compile time by `#[view("xxx.ui")]`.
- **Logic** lives in Rust structs (view models), linked through `#[view]` / `#[view_impl]` / `#[callback]`.
- **Data and events** are connected by bindings: `{{field}}` / `{{expression}}` for models, `$field` / `$index` in list templates, `@click` / `@change` for callbacks.
- **Architecture** favours composition over inheritance. Rendering is based on tiny-skia (CPU software rendering, zero regressions by default), with optional **wgpu GPU output** on desktop/Web. The core follows a strict **zero C/FFI** rule.

The framework ships **50+ DSL components**, a layout engine, animation models, theming, i18n, settings persistence, and camera / microphone / network / USB / rich text / chart / 3D capabilities.

---

## Highlights

| Area | Capability |
|------|------------|
| Declarative UI | QML-style `.ui` DSL, nested components, compile-time resource embedding |
| View models | `#[view]` structs, `#[callback]` async handlers, five lifecycle hooks |
| Data binding | `{{field}}`, `{{expression}}` (arithmetic / comparison / ternary / function allowlist / template interpolation), `if/else-if/else` |
| Layout | `HLayout` / `VLayout` / `BoxLayout` / `GridLayout`, `weight` distribution, `justify` / `gravity` alignment, `flex-wrap`, `FloatLayout` |
| Animation | Property / behavior / path / frame animation, **visual states and implicit animation** |
| Rendering | CPU software rendering (dirty-rect incremental, persistent canvas); GPU output (`wgpu` / `3d` feature-gated); resolution cap |
| Cross-platform | One entry macro `app_main!` for desktop / Web / Android / iOS; platform capability slots |
| Application level | i18n, settings persistence, command-line arguments and single instance, accessibility query API, global shortcuts |
| Hardware / media | Camera capture and recording, microphone, network status, USB, audio / video, embedded WebView |

---

## Supported platforms

| Platform | Raster | Presentation | Notes |
|----------|--------|--------------|-------|
| Desktop (Win/mac/Linux) | tiny-skia CPU (default) / `WgpuRender` GPU (opt-in) | softbuffer / wgpu swapchain | Zero regressions by default, dirty-rect local commit |
| Web (wasm32) | wgpu default (WebGPU) / tiny-skia fallback | canvas | Single canvas, extra windows open new tabs |
| Android | tiny-skia CPU | `AndroidSurface` zero-copy direct write | Single window (`Window` root replaced in place) |
| iOS | tiny-skia CPU | `MetalSurface` (CAMetalLayer) | Code and packaging ready; full on-device validation pending |

---

## Workspace structure

The framework is split by responsibility; applications depend only on the facade crate `huiyu-gui`:

| Crate | Responsibility |
|-------|----------------|
| `huiyu-gui` | Facade crate, unified exports and `app_main!` |
| `huiyu-gui-core` | Core runtime: app / window / widgets / events / operations |
| `huiyu-gui-ui` | Widget factory, layout solver (`locate.rs`), DSL parse output |
| `huiyu-gui-macros` | Procedural macros `#[view]` / `#[view_impl]` / `#[callback]` / `app_main!` |
| `huiyu-gui-graphics` | Graphics abstractions: `Render` / `PresentSurface` |
| `huiyu-gui-render-tiny-skia` / `-wgpu` / `-vello-cpu` | Three raster backends (CPU / GPU / vello CPU) |
| `huiyu-gui-platform-desktop` / `-web` / `-android` / `-ios` | Window creation, event loops and platform capabilities |
| `huiyu-gui-common` | Shared errors, utilities, resources, i18n and settings primitives |
| `huiyu-gui-designer` | Visual designer (workbench / canvas / project management) |
| `huiyu-gui-example` | Runnable examples (launcher `ac/launcher` → component gallery `ac/all_components`) |
| `huiyu-gui-build` | Packaging tools (Android / Web pipelines) |

---

## Quick start

**1) Application entry (`src/lib.rs`, shared across platforms):**

```rust
pub mod view;   // view module containing #[view("zoo.ui")]

huiyu_gui::app_main! {
    start_view = "zoo",   // matches the #[view("zoo.ui")] view name
}
```

**2) View model (`src/view/zoo.rs`):**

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

**3) UI declaration (`assets/zoo.ui`):**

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
        Label { text: {{title}} font-size: 20px }
        Button { text: "Click me" @click: "on_click" }
    }
}
```

**4) Run (desktop):**

```powershell
cargo run -p huiyu-gui-example
```

> For entry expansion rules, GPU feature assembly and platform packaging, see the main manual
> [ReadMe-en.md §3 Quick start](../../../ReadMe-en.md) and [§10 Packaging](../../../ReadMe-en.md).

---

## Documentation map

- **Full component index and descriptions** → [Table of Contents](SUMMARY.md)
- [Application entry](application.md) · [Widget factory](widget_factory.md) · [Universal attributes](universal_attributes.md)
- [Layout attributes](layout.md) · [Container](container.md) · [Expression bindings](binding_expression.md) · [Conditional branches](conditional_branch.md)
- [Internationalisation](i18n.md) · [Settings](settings.md) · [Custom components](custom_component.md)
- [UI automation](ui_automation.md) · [Accessibility](accessibility.md) · [Permissions](permissions.md)

> Sources of truth: DSL widget construction in `huiyu-gui-core/src/component/widget/widget_trait.rs`
> (`create_widget`), events in `huiyu-gui-core/src/event/event.rs` (`EventType`). All attributes,
> defaults and events were checked against source. Runnable examples live in `huiyu-gui-example/`
> (launcher `ac/launcher` → component gallery `ac/all_components`).

---

## Licence

**Apache-2.0** (declared in the workspace root `Cargo.toml` under `workspace.package.license`).
