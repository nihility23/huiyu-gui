# Huiyu GUI Component Manual (English, condensed)

> Migrated from the former root `ReadMe-en.md`; for the framework overview and the language switcher, see [English README](../../../ReadMe-en.md) / [中文 README](../../../ReadMe.md).

> Languages: [中文（简介）](../../../ReadMe.md) · [中文（完整手册）](../../../huiyu-gui/documents/zh/handbook.md) · **English (this file)**
>
> This is the **condensed English edition**. The full reference — every attribute, default value and
> event, verified against the source — lives in [`handbook.md`](../../../huiyu-gui/documents/zh/handbook.md) (Chinese) and in the
> per-component docs under [`huiyu-gui/documents/zh/`](../../../huiyu-gui/documents/zh) (Chinese) and
> [`huiyu-gui/documents/en/`](../../../huiyu-gui/documents/en) (English). This file covers
> the framework overview, component index, quick start, `.ui` syntax, data binding, events, layout,
> custom components and packaging; anything not spelled out here is resolved by the links at the end.

## Contents

1. [Introduction](#1-introduction)
2. [Component index](#2-component-index)
3. [Quick start](#3-quick-start)
4. [`.ui` file syntax](#4-ui-file-syntax)
5. [Data binding](#5-data-binding)
6. [Events and callbacks](#6-events-and-callbacks)
7. [Layout system](#7-layout-system)
8. [Custom components](#8-custom-components)
9. [Packaging and distribution](#9-packaging-and-distribution)
10. [Docs and resources](#10-docs-and-resources)

---

## 1. Introduction

Huiyu GUI describes UIs with **QML-flavoured declarative `.ui` files** and keeps data plus business
logic in Rust **view models**. Core traits:

- Interfaces are plain text `.ui` files with nested component blocks (QML-like syntax).
- Logic is a Rust `struct` tied to a `.ui` file by the proc macros `#[view("xxx.ui")]` /
  `#[view_impl]` / `#[callback]`.
- **Data binding**: `{{field}}` model bindings and `{{…}}` expressions (`{{w * 0.6}}`,
  `{{count > 0}}`, `{{ok ? "#2ecc71" : "#e74c3c"}}`), `$field` / `$index` list template variables.
- **Event binding**: `@click` / `@change` … point at Rust async callback methods.
- No inheritance — reuse is by **composition**, including user-defined component templates
  ([§8](#8-custom-components)).
- Rendering is **tiny-skia CPU rasterization** with incremental dirty rectangles over a persistent
  canvas; the desktop presentation layer can opt into a **wgpu GPU swapchain** (`wgpu` feature).
- One entry-point macro, `app_main!`, generates all four platforms: **desktop / Web (WASM) /
  Android / iOS**.

Authoritative sources used throughout this manual:

- DSL tag construction: `huiyu-gui-core/src/component/widget/widget_trait.rs` (`create_widget`)
- Event vocabulary: `huiyu-gui-core/src/event/event.rs` (`EventType` / `EventType::from_str`)
- Component metadata: `huiyu-gui-core/src/catalog.rs` (79 registered built-in tags + consistency gates)

Every tag, attribute, default and event documented here was read out of the source — not copied from
third-party UI toolkit documentation.

---

## 2. Component index

Two kinds of components:

- **DSL components** — written as tags inside a `.ui` file (constructed by `create_widget`'s `match tag`).
- **API-only components** — driven from Rust through imperative facades; they have no `.ui` tag.

> Beyond the built-ins you can add your **own** tags without touching the framework
> (DSL template channel / Rust factory channel), see [§8](#8-custom-components).

### 2.1 DSL components

| Category | Tags | Notes | Doc |
|----------|------|-------|-----|
| Basic | `Button`, `Link`, `Label`, `Image`, `Icon`, `Divider`, `Tooltip`, `Badge`, `MenuBar`, `ToolBar` | `Icon` reuses the Image instance and pipeline with `fit: contain` by default (`src` / `fit` / `tint` / rounded corners / background / border / `box-shadow` / `rotate`); `Badge` wraps a content child; `MenuBar` takes `Menu`/`MenuItem`, `ToolBar` takes `ToolButton` | [button](../../../huiyu-gui/documents/en/button.md), [label](../../../huiyu-gui/documents/en/label.md), [image](../../../huiyu-gui/documents/en/image.md), [badge](../../../huiyu-gui/documents/en/badge.md), [menu_bar](../../../huiyu-gui/documents/en/menu_bar.md) |
| Layout | `Window` (root), `HLayout`, `VLayout`, `BoxLayout`, `GridLayout`, `FrameLayout`, `StackLayout`, `ScrollView`, `PathLayout`, `SwipeLayout`, `Splitter`, `Tab`, `Form` | `FrameLayout` stacks like `BoxLayout`; `StackLayout` stacks and renders only the current page (`current`); `Splitter` + `SplitterPanel` (N panels / N−1 bars), `Tab` + `TabPage`, `Form` + `FormItem` | [container](../../../huiyu-gui/documents/en/container.md), [scrollview](../../../huiyu-gui/documents/en/scrollview.md), [splitter](../../../huiyu-gui/documents/en/splitter.md), [tab](../../../huiyu-gui/documents/en/tab.md) |
| Form | `Input`, `InputNumber`, `TextArea`, `RichEditor`, `Code`, `CheckBox`, `Radio`/`RadioGroup`, `Select`, `ColorPicker`, `Cascader`, `TreeSelect`, `Switch`, `Slider`, `Upload` | `InputNumber` is an alias of `Input`; `RichText` is an alias of `RichEditor`; `Code` is read-only by default | [input](../../../huiyu-gui/documents/en/input.md), [select](../../../huiyu-gui/documents/en/select.md), [upload](../../../huiyu-gui/documents/en/upload.md) |
| Data | `List`, `GridView`, `Table`, `Pagination`, `Tree`, `Repeater`, `Loader`, `Collapse`, `Progress`, `Loading`, `Calendar`, `DatePicker`, `Carousel`, `Chart`, `Canvas`, `Surface`, `Video`, `Audio`, `Html`, `Preview`, `Scene3D`, `MouseArea`, `QrCode`, `Barcode`, `Breadcrumb`, `Steps` | `GridView` is the model-driven virtual grid (`columns` / `min-cell-width` + a `GridItemLayout` delegate) — not the static `GridLayout` container; `Repeater` repeats a child template over the `data` row set (`$field` / `index` row scope, incremental row-set widget build); `Loader` mounts/unmounts a child fragment at runtime (container-style mount, not a layout); `Surface` is the self-drawn surface (command double buffer, distinct from `PresentSurface`); `Chart` supports 19 chart types; `Canvas` is free-form drawing; `Html` needs the facade feature `webview` (off by default; forwarded to the enabled platform backend's `sys-webview`); `Preview` renders `pdf`/`word`/`excel`/`markdown` into page bitmaps and needs the `preview` feature (desktop only); `Scene3D` needs the `3d` feature (pulls in `render-wgpu`; ray picking and entity-level `@click`; skipped as an unknown widget when off) | [table](../../../huiyu-gui/documents/en/table.md), [grid_view](../../../huiyu-gui/documents/en/grid_view.md), [repeater](../../../huiyu-gui/documents/en/repeater.md), [loader](../../../huiyu-gui/documents/en/loader.md), [surface](../../../huiyu-gui/documents/en/surface.md), [chart](../../../huiyu-gui/documents/en/chart.md), [canvas](../../../huiyu-gui/documents/en/canvas.md), [scene3d](../../../huiyu-gui/documents/en/scene3d.md) |
| Overlay | `Mask`, `Dialog`, `Drawer`, `Popup`, `FloatLayout`, `SpeedDial`, `ContextMenu`, `Dropdown`, `Notification`, `FileDialog`, `MessageBox`, `ProgressDialog`, `AnimalDialog` | 10 of them are true floating components (excluded from parent layout); declare them at `Window` root so name-based APIs can hit them; `Dropdown` takes `DropdownItem` children (item `command`, panel visibility via `@command` / `@visible-change`) | [dialog](../../../huiyu-gui/documents/en/dialog.md), [float_layout](../../../huiyu-gui/documents/en/float_layout.md), [context_menu](../../../huiyu-gui/documents/en/context_menu.md), [dropdown](../../../huiyu-gui/documents/en/dropdown.md) |
| Animation | `SpriteAnimation`, `FrameAnimation`, `PropertyAnimation`, `PathAnimation`, `BehaviorAnimation`, `Timer` | Driven by a 33 ms tick inside the tokio UI loop, not by the window thread; `Timer` is non-visual (fixed interval / `cron`), fires `@triggered` with `value` = cumulative fire count | [property_animation](../../../huiyu-gui/documents/en/property_animation.md), [timer](../../../huiyu-gui/documents/en/timer.md) |

Alias normalisation is centralised in `catalog::ALIASES`: `Text` → `Label`, `TextInput` / `InputNumber` →
`Input`, `Textarea` → `TextArea`, `RichText` → `RichEditor`, `QRCode` / `Qrcode` → `QrCode`,
`BarCode` / `BARCODE` → `Barcode`, `SpriteAnim` → `SpriteAnimation`, `PropAnim` →
`PropertyAnimation`, `ProgressBar` → `Progress`, `RadioGroup` → `Radio`, `TabControl` → `Tab`.
Structural sub-tags are consumed in place by the parent container and build no widget of their
own: `TabItem` (`TabPage` alias), `TabItemLayout`, `TabLabelTemplate`, `TabTemplate` /
`PageTemplate` / `TabContentTemplate`, `DropdownItem`, `GridItemLayout`, … (full reserved list:
`catalog::RESERVED_TAGS`).

### 2.2 API-only components (no `.ui` tag)

| Capability | Entry point | Doc |
|------------|-------------|-----|
| Border styling | generic `border` attribute | [border.md](../../../huiyu-gui/documents/en/border.md) |
| Theme colours | `theme` attribute / colour literals / `Theme {}` block | [color.md](../../../huiyu-gui/documents/en/color.md) |
| Camera capture | `global_api::camera_*` (per-platform backends; `open` is async-accepted) + DSL `Surface` to blit frames | [camera.md](../../../huiyu-gui/documents/en/camera.md) |
| Microphone | `global_api::microphone_*` (cpal native / `getUserMedia` on Web; level meter, PCM push, WAV recording) | [microphone.md](../../../huiyu-gui/documents/en/microphone.md) |
| Network interfaces / status | `global_api::network_*` (if-addrs native; browser-view virtual interfaces on Web) | [network.md](../../../huiyu-gui/documents/en/network.md) |
| USB devices | `global_api::usb_*` (desktop only, `nusb`: enumerate, handles, bulk/interrupt I/O, 2 s hot-plug poll) | [usb.md](../../../huiyu-gui/documents/en/usb.md) |
| Runtime permissions | `global_api::permission_*` (Android only; manifest declarations come from `--permissions`) | [permissions.md](../../../huiyu-gui/documents/en/permissions.md) |
| View / widget facade | `WidgetFactory::*` (view registration, binding sync, overlay show/hide, Canvas/Surface/Tree/Video/RichEditor commands) | [widget_factory.md](../../../huiyu-gui/documents/en/widget_factory.md) |
| UI automation / in-process event injection | `global_api::{widget_id_by_dsl_id, trigger_widget_event, trigger_widget_event_by_id}` + `WidgetFactory::dispatch_event` (injects a wired callback by `(widget_id, EventType)`; no coordinate hit-testing, state toggling or bubbling; returns `bool` meaning only whether a callback accepted it) | [ui_automation.md](../../../huiyu-gui/documents/en/ui_automation.md) |
| Internationalisation (i18n) | `tr` / `tr_fmt` expression functions + `global_api::{tr, load_locale, set_locale}` facades (Qt-style "source string is the key" + fallback chain; language switch replays bindings across all views without rebuilding; desktop reads `locales/*.toml`, Web/Android need a baked catalog). Demo page `ac/i18n` | [i18n.md](../../../huiyu-gui/documents/en/i18n.md) |
| Settings persistence | `global_api::settings_*` facades (typed key/value store + atomic `.tmp`→`rename` write + throttling; desktop writes a config file, Web/Android/iOS degrade to non-persistent memory). Demo page `ac/settings` | [settings.md](../../../huiyu-gui/documents/en/settings.md) |
| CLI args & single instance | `argv::pre_parse` (`--hy-*` framework-reserved / everything after `--` passed through) + `global_api::app_args` + a loopback-TCP single-instance lock (secondary instance forwards its argv then exits; primary best-effort shows its window). Desktop-only, not applicable on Web/Android/iOS | [app-args.md](../../../huiyu-gui/documents/en/app-args.md) |
| Text measurement `measure_text` | `global_api::measure_text(text, style, max_width) -> (w, h)` + `MeasureStyle` (reuses the same `content_size_with_context` layout-side estimate exit, no second estimator; for `wrap_content` debugging and self-drawn pre-layout, **not pixel-exact device metrics**); pairs with the generic `elide` / `max-lines`. Demo page: component gallery (all-components `ac/all_components`) → "文本溢出 elide/测量" category | [label.md](../../../huiyu-gui/documents/en/label.md) |
| Keyboard focus navigation | generic `focusable` / `tab-index` + Tab/Shift-Tab focus traversal + `global_api::focus_next()/focus_prev()/focused_widget_id()` facades (hard-coded focusable whitelist, text editors keep Tab for indent, modal focus confinement and restore incl. nesting, `focus_ring_color` follows the theme). Demo page `ac/focus_accessibility` | [focus_navigation.md](../../../huiyu-gui/documents/en/focus_navigation.md) |
| Declarative Action | in-view reserved tag `Action { id / text / shortcut / on-trigger }` + consumer `action: "save"` (Button/MenuItem/ToolButton three references collapse to the **same handler + same shortcut**, shortcuts reuse the existing global table); `Action` goes through the `RESERVED_TAGS` non-widget channel. Demo page `ac/focus_accessibility` | [action.md](../../../huiyu-gui/documents/en/action.md) |
| State machine / declarative transitions / implicit animations | in-view reserved tags `VisualState { name / when / <overrides> }` + `VisualStateTransition { from / to / property / duration / easing }` + `ImplicitAnimation { property / duration / easing }` (the host **self-switches by named state**, **declaratively tweens** numeric/color properties on a transition, and **auto-transitions** host property writes via implicit animations; `when` reuses the single M25 evaluator, V5 binding-wins, zero tweens in high-frequency rounds; the three tags go through the `RESERVED_TAGS` non-widget channel and affect **only the host itself**). Demo page: component gallery (all-components `ac/all_components`) → "状态机/隐式动画" category | [visual_state.md](../../../huiyu-gui/documents/en/visual_state.md) |
| Accessibility query (data plane only) | generic `accessible-name` / `accessible-role` / `accessible-hidden` + `global_api::query_accessibility_tree(view_id) -> Vec<A11yNode>` facade (source-tree traversal projection, `accessible-hidden` subtrees pruned; **no UIA/AX/ATK platform-native bridge**). Demo page `ac/focus_accessibility` | [accessibility.md](../../../huiyu-gui/documents/en/accessibility.md) |

### 2.3 Self-drawn components: repaint contract

`Canvas` and `Surface` are **self-drawn**: content does not update by itself when bound data changes.
When to repaint, which path to take and how to recover after a resize is the host view's job,
inside `on_update`, following a shared contract (Canvas additionally exposes `damage_rects`,
`event-throttle`, `shape_count`). Full contract: [canvas.md](../../../huiyu-gui/documents/en/canvas.md#redraw-and-refresh-patterns)
and [surface.md](../../../huiyu-gui/documents/en/surface.md).

> Two known traps: a one-shot dirty flag can be consumed by a rapid re-`update_region` and leave a
> blank surface forever (self-heal with the read-only probe `WidgetFactory::any_surface_blank()` and
> de-duplicate page-change callbacks at the source); and an `update_region` slot whose inline default
> content is sparse placeholder will flash — inline the real first page with
> `Include { src: "overview.ui" }` instead (compile-time inlining, [§4.4](#44-include-and-component-blocks)).

---

## 3. Quick start

### 3.1 Application entry (`app_main!` covers all four platforms)

The facade macro `app_main!` is expanded in the **lib.rs crate root** and generates the desktop,
Web (WASM), Android and iOS entry points. The start view is a macro parameter; every other
parameter is optional and each parameter line keeps its trailing comma:

```rust
// src/lib.rs
pub mod view;   // modules holding #[view("xxx.ui")] models

fn configure(_app: &mut huiyu_gui_core::app::app::Application) { /* theme + registrations */ }

huiyu_gui::app_main! {
    start_view = "zoo",                    // matches the view name of #[view("zoo.ui")]
    configure = crate::configure,          // optional: assembly hook fn(&mut Application)
    assets = crate::assets::install_embedded_assets,  // optional: embedded assets for Web/Android
    desktop_setup = crate::init_logging,   // optional: desktop-only prelude
}
```

The desktop `main.rs` shell is two lines (Web runs the `#[wasm_bindgen(start)]` entry, Android is
entered through `android_main`, iOS calls `huiyu_ios_main()` from the Xcode shell — all generated
by the macro):

```rust
// src/main.rs
huiyu_gui::app_main_bin!(my_app);   // generates the full fn main() (with cross-platform cfg dispatch)
```

The `my_app` argument is the business lib crate name (its `src/lib.rs` calls `app_main!`,
thus exporting `desktop_main`). On Windows, hiding the console window is handled by the
framework-managed `build.rs` injecting `/SUBSYSTEM:WINDOWS` + `/ENTRY:mainCRTStartup`
(targeted at the bin via `rustc-link-arg-bin=<bin>`, so the cdylib is unaffected). The crate-level
`#![cfg_attr(windows, windows_subsystem = "windows")]` is a Rust syntax hard limit (inner
attributes are not in the item grammar, so macros cannot emit it) and is no longer needed.
If you use a custom `[[bin]] name` (different from the package name), set `HYGUI_BIN_NAME=<bin>`
so build.rs targets it correctly.

### 3.2 View model

```rust
#[view("zoo.ui")]                 // bakes assets/zoo.ui in at compile time; adds ui_name/ui_str/ui_path
pub struct ZooModel {
    pub options: Vec<ZooOption>,  // bindable as {{options}}
    pub data: Vec<ZooData>,       // bindable as {{data}}
    #[state]
    pub drag_anchor: Cell<Option<(f32, f32)>>,  // pure interaction state: no binding arms generated
}

#[huiyu_gui_macros::view_impl]
impl ZooModel {
    async fn on_create(&mut self) { /* fill data once after the view is created */ }

    #[callback]
    async fn on_button_click(&mut self) { /* referenced by @click: "on_button_click" */ }
}
```

### 3.3 The three macros

- `#[view("xxx.ui")]` — links the struct to `assets/xxx.ui`, generates `ui_name` / `ui_str` /
  `ui_path` plus `Default`, and initialises `{{field}}` bindings. A field may carry
  `#[default = "literal"]` to declare its initial value (`FromStr::from_str(lit).unwrap_or_default()`;
  a parse failure falls back to `Default::default()`); when the same impl block defines a synchronous
  `fn on_init(&mut self)` (no params, no return), the generated `new()` calls it once right after
  `Self::default()` to override initial values. Fields marked `#[state]` are pure
  interaction state: they still exist and still take part in `Default`, but every DSL binding arm
  skips them, so their type needs neither `FromStr + Display` nor `Clone + Any` (coordinates,
  `Cell<_>`, handle caches can live on the view model instead of a keyless `thread_local!`).
- `#[view_impl]` — registers the view factory under the view name (without `.ui`) via `ctor`,
  generates `CallbackHandler::handle_callback` dispatch for `#[callback]` methods, and supports the
  lifecycle hooks `on_create` / `on_destroy` / `on_update` / `on_render` / `on_leave`.
- `#[callback]` — marks an async method addressable by `@event` bindings in the UI.

### 3.4 Render backends

Rasterization and presentation are two orthogonal layers (`Render` / `PresentSurface`, defined in
`huiyu-gui-graphics`). The GPU path (`WgpuRender` + `GpuPresent` + `render3d` + `window_parts`)
lives in `huiyu-gui-render-wgpu` behind features:

- Desktop defaults to **tiny-skia CPU + softbuffer presentation** (zero regression);
  `--features wgpu` switches to GPU direct output.
- Web defaults to **wgpu/WebGPU**; adding the facade feature `tiny-skia` on top of `web`
  (`default-features = false, features = ["web", "tiny-skia"]`) falls back to CPU plus
  `WebCanvasSurface` (platform-web's `soft` path wins over wgpu).
- `3d` adds the Scene3D PBR composite on top of GPU output and is **desktop-only** today
  (`glam`/`gltf` are declared for desktop targets).

```powershell
cargo run -p huiyu-gui-example --features 3d
```

Forward the switches from your own app crate:

```toml
[features]
wgpu = ["huiyu-gui/wgpu"]
3d = ["huiyu-gui/3d"]
```

### 3.5 Media capabilities (opt-in, off by default)

Webcam, audio and video decoding are **separate opt-in features** — they pull heavy dependencies
(`nokhwa`, `rodio` + `cpal`, `rusty_h264` / `rusty_vp9` / `rusty_jpeg`), so a pure-UI app need not
carry them:

```toml
[features]
camera = ["huiyu-gui/camera"]   # desktop webcam capture + H.264/MP4 recording
audio  = ["huiyu-gui/audio"]    # playback (rodio) + microphone capture (cpal)
video  = ["huiyu-gui/video"]    # H.264 / VP9 / MJPEG decode + playback engine
preview = ["huiyu-gui/preview"] # Preview component: render pdf/word/excel/markdown into page bitmaps (sub-flags preview-pdf / preview-office / preview-markdown; desktop-only backends)
webview = ["huiyu-gui/webview"] # Html component: system WebView (desktop/iOS wry, Android JNI android.webkit.WebView, Web iframe; off by default, placeholder otherwise)
```

Renderer switches on the same facade: `tiny-skia` (CPU rasteriser, default for the three desktop
platforms; also the Web soft fallback when enabled alongside `web`), `vello-cpu` (third, pure-CPU
rasteriser; when enabled together with tiny-skia, core `create_render` prefers it), `wgpu` (GPU
direct output) and `hy-par-raster` (row-band parallel rasterisation; enabled by default for the
three desktop targets, runtime `HYGUI_PAR_RASTER=0` reverts it for A/B).

With a feature off the component still parses and participates in layout, it just degrades:
`Camera::supported()` reflects only an injected platform backend, `Audio` plays nothing, and `Video`
renders a “decoding not enabled” placeholder. `hls` implies `video`; `android-camera` adds the NDK
Camera2 backend on top of `camera`. `preview` (with sub-flags `preview-pdf` / `preview-office` /
`preview-markdown`) drives the `Preview` document component — its heavy layout/font backends are
only pulled on desktop, so on Web/Android/iOS or with the feature off `Preview` still parses and
lays out but degrades to a placeholder. The in-repo `huiyu-gui-example` and `huiyu-gui-designer` enable
all three, so the demo pages behave as before.

### 3.6 Example application

`huiyu-gui-example/` is a live reference: `assets/ui/ac/*.ui` plus `src/view/*.rs` cover every
component, including the custom-component page (A/B channels side by side, [§8](#8-custom-components)).

---

## 4. `.ui` file syntax

A file is a tree of `Tag { attribute: value … child { … } }` blocks. `;` and `,` are optional
separators, `#` starts a comment, illegal characters panic at parse time. Colours and comments share
the `#` prefix — the tokenizer disambiguates `#rrggbb` as a single colour token.

### 4.1 Sizes and units

| Form | Meaning |
|------|---------|
| `100px` / `100` | fixed pixels (`px` may be omitted; `dp`, `pt`, `hx` are also parsed and converted) |
| `50%` | percentage of the **parent content box** (padding/border/margin already deducted), CSS semantics |
| `match_parent` | fill the parent along that axis (same as `100%`) |
| `wrap_content` | size to content (typical for layout containers) |
| `0` + `weight` | take a share of the remaining space in a layout |

Percentages resolve layer by layer; mixing `%` with `weight` counts the percentage children as
consumed space before weights distribute the rest. If the parent is `wrap_content`, percentage
resolution degrades to an estimate — use a fixed value or `weight` on that axis.

Floating components (`Popup`, `ContextMenu`, `Dialog`, `Drawer`, `FloatLayout`, `FileDialog`,
`MessageBox`, `ProgressDialog`, `AnimalDialog`, `SpeedDial` — the authoritative 10-item list is
`huiyu-gui-ui/src/tree/locate.rs::is_floating_component`) do not participate in parent layout; their
percentages are relative to the **window** and (except `Drawer`) they support `position` nine-slice
placement (`center`, `top-left`, … `bottom-right`), which overrides explicit `x`/`y`. `Drawer`
slides in from `placement: left/right/top/bottom` instead of using the nine-slice positions.

### 4.2 Common attributes

| Attribute | Notes |
|-----------|-------|
| `x` / `y` | absolute coordinates (effective in box/absolute layouts) |
| `width` / `height` | see [§4.1](#41-sizes-and-units) |
| `margin` / `padding` / `space` | outer margin / inner padding (containers) / child gap (layout containers). `padding` takes a 1–4 value shorthand |
| `padding-left` / `padding-top` / `padding-right` / `padding-bottom` | per-side padding; declaring any side makes the `padding` shorthand inert (see [§7.6](#76-unified-layout-semantics-for-self-drawn-containers)) |
| `weight` | relative share inside a layout |
| `background-color` / `background` | `#rgb` / `#rrggbb` / `#rrggbbaa`, keyword, or `url(...)` |
| `color` | foreground / text colour |
| `font-size`, `font-family`, `font-weight`, `line-height` | text styling |
| `border` | shorthand `"1px solid #888888"`; also `border-width` / `border-color` / `border-radius` |
| `h-align` / `v-align` | **cross-axis** placement and content alignment: `left/center/right` horizontally, `top/center/bottom` vertically — there is **no** `start` / `end` / `stretch` ladder, unrecognised words fall back as "axis not declared"; `gravity` / `align` is the two-axis shorthand for these. Scope and non-applicable list: [§7.6](#76-unified-layout-semantics-for-self-drawn-containers) |
| `gravity` / `align` | **two-axis shorthand** for `h-align` + `v-align`: `center` pins both axes, `left` / `right` only the horizontal one, `top` / `bottom` only the vertical one, and composite values are equivalent **bare or quoted** — `left\|bottom` and `"left\|bottom"` both take effect (when written bare there must be **no spaces around `\|`**, use the quoted form to include spaces). Per-axis fallback "explicit child > child shorthand > container declaration > container shorthand > left/top"; the main engine and the nine self-drawn containers share the same exit |
| `justify-content` | **main-axis** distribution of the leftover space: `start` (default) / `end` / `center` / `"space-between"` / `"space-around"` / `"space-evenly"`. Consumed by `HLayout` / `VLayout` and by the flowing content of self-drawn containers; mutually exclusive with `weight`, and degenerates when the container is `wrap_content` or a child is `match_parent` |
| `visible` / `hidden` | `visible: false` keeps the instance and only switches drawing; `hidden: true` is short-circuited once, centrally, in `create_widget` — the node is not built at all, takes no room and cascades down the subtree (see [§7.6](#76-unified-layout-semantics-for-self-drawn-containers)) |
| `draggable` / `drop-target` / `layer-dock` / `layer-strip` | registry-level capability bits, consumed by the widget registry (never forwarded to the component) |

`catalog::UNIVERSAL_ATTRS` is the authoritative list of these generic attributes. Full references:
[Universal attributes (English)](../../../huiyu-gui/documents/en/universal_attributes.md) and
[通用属性（中文权威清单）](../../../huiyu-gui/documents/zh/universal_attributes.md) — 49 entries (plus the
layout-engine's generic attributes). Every component page also embeds the same bilingual
(Chinese + English) quick-reference table at the end of its `Attributes` section.

### 4.3 Colours

All colour attributes go through one implementation, `huiyu-gui-core/src/ui/builder.rs::parse_color`:

| Form | Example | Notes |
|------|---------|-------|
| 3-digit hex | `#abc` | expands to `#aabbcc`, opaque |
| 6-digit hex | `#409EFF` | opaque |
| 8-digit hex | `#00000066` | **alpha in the last byte** (`00` transparent … `ff` opaque); parsed as one token |
| Keywords | `red`, `green`, `blue`, `white`, `black`, `yellow`, `cyan`, `magenta`, `orange`, `purple`, `pink`, `gray`/`grey`, `lightgray`, `darkgray`, `brown`, `transparent` | case-insensitive; `transparent` = `#00000000` |

`transparent` counts as a transparent container for Label background inheritance, i.e. it punches
through to the nearest opaque ancestor instead of painting an empty layer.

### 4.4 `Include` and `Component` blocks

`Include` inlines **another `.ui` file** at that position at **compile time** (no node is produced):

```qml
Container {
    width: match_parent
    height: match_parent
    Include { src: "common/header.ui" }     # src / file / path are equivalent
    HLayout { width: match_parent Include { "common/toolbar.ui" } }   # bare-path shorthand
}
```

Paths resolve relative to the **including file's directory**; recursion is supported; cycles and
missing files are compile-time errors (`compile_error!`), with a depth guard as backstop. Runtime hot
reload (`reload_ui`) re-expands includes after reading from disk.

Top-level `Component { name: "…" … }` blocks are the **DSL component template channel** and
`Theme { … }` blocks declare themes; both are extracted during parsing and removed from the tree,
so neither takes part in layout or construction. See [§8](#8-custom-components).

The parse chain that does this (three call sites, one shared order):
`parse_layout` → `extract_dsl_themes` → `extract_dsl_component_defs` → `expand_custom_components`
(`ui/builder.rs::parse`, `ui/parse_cache.rs::parse_layout_cached`, and the fragment rebuild inside
`ui/widget_factory.rs::update_region`).

---

## 5. Data binding

### 5.1 Model fields: `{{field}}`

Any `pub` field of the view model can bind to a component attribute:

```qml
Select { options: {{options}} }          // Vec<SelectOption>
List   { data: {{data}} }                // Vec<ZooData>
Slider { fill-color: {{slider_fill}} }   // String field
Button { text: `count = {{count}}` }     // back-tick template, {{token}} replaced per field
```

At build time `{{field}}` is recorded in `attr_bindings` (widget id → [(attribute, expression text)])
plus a field → bindings reverse index. At the tail of each callback task the framework runs
`apply_attr_bindings_min`, which evaluates only the bindings whose referenced fields actually changed
(scalars are diffed against a per-field value snapshot) and pushes each through
`WidgetRegistry::set_widget_attr` → `Widget::set_attr`, marking the widget dirty. The full-table
`apply_attr_bindings` stays on the four registration/rebuild entry points (view registration, window
creation, `UpdateRegion`, `SyncViewData`) plus the inline replay of a whole-tree rebuild, so a first
frame and a rebuild still end in exactly the same values as the incremental path. Layout attributes
(`width: {{w}}`, `x`, `y`, …) go through the separate `apply_layout_bindings` channel and trigger a
relayout instead; that channel is gated by the same "did any bound field change" check.

`{{…}}` is not limited to a bare field name — it accepts an expression
(`{{w * 0.6}}`, `{{count > 0}}`, `{{ok ? "#2ecc71" : "#e74c3c"}}`, `{{clamp(n, 0, 100)}}`): arithmetic,
comparison, short-circuiting logic, ternary and a fixed whitelist of 13 functions. Anything unsupported
yields a one-shot diagnostic and leaves the attribute at its previous value — it never panics and never
pushes `NaN`. Failure degrades at **attribute granularity**: when any token inside a back-tick template
fails, the *whole* string keeps its previous value instead of shipping a sentence with a hole in it
(a missing bare field is not a failure — it still renders as an empty string, exactly as before).
Scope is view fields only (`$field` row-template variables do not cross into it).
Full grammar, function table and diagnostics: [`binding_expression.md`](../../../huiyu-gui/documents/en/binding_expression.md) (English) · [`中文版`](../../../huiyu-gui/documents/zh/binding_expression.md).

Debug with tracing: `Registered binding` / `Applied attr binding` debug lines.

### 5.2 List template variables: `$field` / `$index`

Inside `ListItemLayout` / `GridItemLayout` / `TableColumnLayout` / `TreeItemLayout` templates,
`$field` reads the current row's field and `$index` is the row number:

```qml
List {
    width: match_parent
    height: 260px
    data: {{data}}
    ListItemLayout {
        HLayout {
            Label { text: $index }
            Label { text: $name }
            Button { text: "View" @click: "click_list_item" }
        }
    }
}
```

> **Sorted / filtered lists**: `sort-by` / `filter-by` reorder only the *view*, never the
> underlying model. `$index` is therefore the **view row number**, while `@click` (and
> `selected_index`) report the **source index** — use the callback's index to address `data`, not
> `$index`.

### 5.3 Data model macros

```rust
#[derive(SelectOption, Clone)]                 // options need #[label] / #[value]
pub struct ZooOption { #[label] pub label: String, #[value] pub value: String }

#[derive(Clone, Debug, huiyu_gui_macros::FieldAccessor)]   // list/table rows
pub struct ZooData { pub id: u64, pub name: String }

#[derive(Clone, Debug, Default, huiyu_gui_macros::FieldAccessor)]   // tree nodes need #[key]
pub struct ZooTreeData { #[key] pub id: u64, pub name: String, pub children: Vec<ZooTreeData> }
```

`#[derive(FieldAccessor)]` on the element type is a hard requirement whenever a `Vec<T>` field is
bound: the `#[view]` macro generates synchronisation code that depends on it.

---

## 6. Events and callbacks

### 6.1 Recognised event names

The single source of the event vocabulary is `EventType::from_str`
(`huiyu-gui-core/src/event/event.rs`): `click`, `contextmenu`, `mousedown`, `mousedrag`, `mouseup`,
`mousemove`, `mouseenter`/`entered`, `mouseleave`/`exited`, `doubleclick`/`dblclick`, `wheel`,
`dragstart`, `dragover`, `drop`, `dragend`, `focus`, `blur`, `change`, `sizechange`, `input`,
`cursorchange` (Code caret, `line:col`, 0-based), `clear`, `select`, `triggered`, `filter`, `confirm`,
`cancel`, `close`, `add`, `validate`, `time`, `ended`, `scroll`, `image`, `link`, `keydown`, `keyup`,
`globalkeydown`, `globalkeyup`, `load`, `message`, `navigate`, `titlechange`, `evalresult`,
`historystate`, `command` (Dropdown item command), `visiblechange`/`visible-change` (`true`/`false`;
Loader's `on-loaded`/`on-unloaded` also dispatch `VisibleChange` directly by callback name).
`TaskDone` / `TaskCancelled` exist on the enum but register no DSL name — they are posted only
internally by background tasks.

`@xxx` in a `.ui` file must name one of these. Adding an event type means extending the enum plus
`from_str` — no other registration site. Names like `@finished` (PropertyAnimation) or `@hover` are
**not** in this set and are dispatched internally by the owning component.

### 6.2 Binding syntax and callback signatures

```qml
Button { @click: "on_button_click" }
Input  { @change: "on_input_change" }
Slider { @change: "on_slider_change" }
```

```rust
#[callback] async fn on_button_click(&mut self) {}                       // no payload
#[callback] async fn on_input_change(&mut self, _event: &Event) {}       // with event
#[callback] async fn click_list_item(&mut self, index: usize, item: value::ItemValue<ZooData>) {}
#[callback] async fn click_tree_item(&mut self, key: Value, item: value::ItemValue<ZooTreeData>) {}
```

### 6.3 Reading the event payload

```rust
#[callback]
async fn on_slider_change(&mut self, event: &Event) {
    let value = event.value.as_ref().and_then(|v| v.as_f32()).unwrap_or(0.0);
    let widget_id = event.widget_id;
}
```

`Event` carries `event_type`, `widget_id`, `value`, `old_value`, `item_index` (drop/target index),
`source_index` (drag-source index), `item_data` (display text) and `item_data_any` (whole row as a
downcastable struct). `Value` offers `as_f64` / `as_f32` / `as_str`.

### 6.4 Dispatch chain

```
component mouse/keyboard handler pushes an Event
  → WidgetFactory::route_event(view_id, &event)      synchronous: (widget_id, event_type) → handler name
  → WidgetFactory::spawn_callback(view_id, event)    enqueue on that view's FIFO, start a task if idle
  → pump returns to recv() immediately — rendering does not wait for the callback
  ── callback task (same UI thread, concurrent) ──
  → View::handle_callback("on_button_click", &event) (generated by #[view_impl])
  → apply_attr_bindings_min / apply_layout_bindings_gated (only changed fields → widgets, every callback)
  → sync_view_data_for / sync_view_data   (row data → widgets: dirty collection fields only, low-frequency events)
  → a dirty-repaint request is re-posted at the task tail
```

**Threading**: the winit main thread only converts OS events into `UiMessage`s and takes the system
repaint opportunities (`RedrawRequested` …); hit testing, callbacks and painting all run inside the
tokio `handle_ui_message` loop on the dedicated `huiyu-ui-loop` thread, where high-frequency
`MouseMove` / wheel events are coalesced (folded together with the timer ticks and the callback
tail's `RenderDirtyRequest`, so a repaint request never acts as an ordering barrier that would
defeat the coalescing). IME commits, `Html` events and `CloseRequested` are
message-posted as well — no UI logic is `block_on`-ed on the OS thread any more.

**Callbacks never block rendering** (see the Chinese ReadMe §6.12 for the full model):

- Native platforms drive an `Executor` holding two runtimes: a `current_thread` one dedicated to the
  UI loop (so `spawn_ui` tasks provably stay on the UI thread and the `thread_local!` contract is a
  runtime guarantee, not a comment) plus a multithreaded `bridge` for the main thread's `block_on` sites.
- Per view one FIFO with at most one in-flight task: callbacks of the *same* view stay totally ordered
  (no interleaved model mutation), different views run concurrently.
- Render paths `try_lock()` the view instead of awaiting it; a busy view keeps the previous frame
  (`perf|render.skip`, `reason=view_busy`) and the callback tail re-posts a repaint, so no end state is lost.
- Per-frame events (`@scroll`, `@mousemove`, `@mousedrag`, wheel) are deliberately **excluded** from
  the tail's row-data sync: that call re-pushes `data:` bindings (clone all rows, rebuild caches, mark
  the widgets dirty), which on Retina software rendering costs about one extra frame per event — the
  exact shape of the "scrolling got sticky" regression. `{{}}` attribute bindings still run every
  callback, but since M25 only for the fields that actually changed (scalar bindings are auto-diffed
  against a value snapshot; collection fields are re-pushed only when the view marked them dirty via
  `mark_dirty`, and an empty dirty set skips the whole round). Push row data unconditionally with
  `global_api::request_data_sync` when a high-frequency callback really mutates a collection; set
  `HYGUI_SYNC_STRICT=1` to force the pre-M25 full behaviour of stage ③ for comparison, and
  `HYGUI_REPLAY_STRICT=1` to do the same for stages ①② (scalar binding replay + the layout gate).
  Both switches exist for A/B evidence collection — run the **same binary** in two tiers; they never
  change any bound end value, only the cost (pinned by the resident test
  `strict_replay_stage_matches_min_replay_end_state`).
  The M106 Repeater path had an analogous lever, `HYGUI_REPEATER_STRICT`, but it was retired on
  2026-12-20 (env channel removed, now hard-wired off): the device re-sample showed the incremental path
  admitted **0 of 7** rounds while both tiers stayed pixel-identical frame by frame, so the rollback lever
  guarded an optimisation that never actually ran. See
  [RoadmapFinished · M106](../../../huiyu-gui/docs/roadmap/RoadmapFinished.md#m106) for the delivery record and the
  ten gate conditions.
- `await`-ing one of the four view-locking framework services of your own view inside a callback
  (`sync_view_data`, `apply_attr_bindings`, `apply_layout_bindings`, `apply_attr_bindings_min`) is
  auto-downgraded to "post a message, takes effect next frame" instead of self-deadlocking
  (`perf|callback.reentrant`). `platform::request_paste` / `pick_*` / the `global_api` navigation and
  dialog helpers deliberately stay out of that table: they never take the view's async lock, so they
  form no re-entrancy cycle.
- Genuinely CPU-bound callbacks cannot be preempted. Move them off the UI thread with
  `task::run_blocking` (native), or amortise them with `task::chunked(total, per_chunk, work)` —
  the only option on Web, where a synchronous loop freezes the tab by language contract.
- Guardrail: a callback whose wall time exceeds the threshold **and** that never yielded logs an
  ungated `perf|callback.slow` warning (`HYGUI_PERF_SLOW_CB=<us>`, default 16000).
  `HYGUI_PERF=1` turns on the detailed `perf|…` instrumentation log (unavailable on wasm, which has
  no env access). The composite preset `HYGUI_DIAG=perf,trace` opens both this log and the callback
  entry backtrace (`HYGUI_CB_TRACE=1`) in one line; an explicitly set fine-grained variable always
  wins over the preset, so existing configs are unchanged. Numeric thresholds and complex-format
  knobs stay independent (they are parameters, not switches).
  Each `perf|callback` row carries `attr=/layout=/sync=` (the three tail stages,
  strictly additive) plus `replay_calls=/replay_skipped=` delivery counters — all of them read 0 and
  cost nothing with the gate off. `HYGUI_CALLBACK_GATE=<warn|throttle|panic|fail>` picks the
  slow-callback disposition (default `throttle` in debug, `warn` in release; an unrecognised value
  falls back to that default rather than disabling the gate). `fail` is the CI hard gate: a single
  blocking slow callback logs `callback.gate.violation` and exits with code 2
  (`perf::GATE_FAIL_EXIT_CODE`) without waiting for the L2/L3 counters; on wasm it only leaves the
  error receipt (no process exit). Exemptions: `HYGUI_CB_GATE_WARMUP_MS`, `HYGUI_CB_GATE_EXEMPT`,
  and `perf::exempt_once`.

Interactive state (coordinates, radii, drag anchors) belongs in `#[state]` view fields
([§3.3](#33-the-three-macros)), not in keyless `thread_local!` blocks.

**Scroll-frame cost structure** (full breakdown in the Chinese ReadMe section
「滚动帧成本构成与两处冗余写入消除」): a three-phase offline probe on a text-heavy page at
2160×1440 shows a scroll frame is dominated by *pixel writes*, not by computation. Two redundant
full-viewport coats were therefore removed — and only on the full-redraw path: the container's
`clear_rect` when an opaque solid background fill rewrites the same rect anyway, and a child's
same-colour background coat when the parent just coated the area and nothing overlapping has been
painted this frame (permanently enabled; the `HYGUI_CHILD_COAT` environment variable has been removed — the eligibility check runs per frame per widget,
so nothing is remembered across frames and an unmet precondition degrades within one frame).
The `RGBA8 → 0RGB` present swizzle was also made vectorisable. Measured: 7.31 → 3.91 ms serial,
5.71 → 4.14 ms with `hy-par-raster`. Guarded by tests that toggle *only* the switch and compare
buffers pixel-for-pixel, plus a poison-colour test that floods the canvas red before forcing
a full redraw and requires zero red pixels to survive.

### 6.5 Setting attributes at runtime

```rust
let registry = view_registry.lock().await;
if let Some(view_info) = registry.get_by_ui_name("zoo.ui") {
    let widget_registry = view_info.get_widget_registry();
    drop(registry);
    if let Ok(mut reg) = widget_registry.lock() {
        reg.set_widget_attr(widget_id, "icon", "assets/b.png");
        reg.set_widget_attr(widget_id, "fill-color", "#4caf7d");
        reg.set_widget_attr(widget_id, "track-thickness", "8");
    }
}
```

`set_widget_attr` forwards to `Widget::set_attr` **and** marks the widget dirty automatically;
geometry changes may smear because incremental repaint does not clear old pixels — a full repaint or
`mark_dirty_full` is then required.

### 6.6 Pseudo-classes

Style by interaction state with `:hover`, `:clicked`, `:pressed`, `:active` blocks; they are four
separate attribute maps on `Component`, which is why custom component templates can parameterise
them too ([§8.2](#82-channel-a-dsl-component-templates)).

```qml
Button { text: "Hover me" background-color: #909399 :hover { background-color: #409EFF } }
```

---

## 7. Layout system

### 7.1 `Window` (root)

```qml
Window {
    title: "Huiyu GUI Zoo"
    width: 1000px
    height: 800px
    # children: layouts, components, floating overlays
}
```

Floating components must be declared at `Window` root to be reachable by the `*_by_ui_name` /
`*_by_name` APIs. `borderless: true` (alias `frameless`, applied at window creation) pairs with
`Application::close_current_window` / `drag_current_window` for custom title bars.

### 7.2 Layout containers

```qml
HLayout {
    width: match_parent
    height: wrap_content
    space: 8px
    background-color: #26262b
    border: 1px solid #444444
    border-radius: 6px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }     # fills the remaining horizontal space
}
```

`HLayout` left-to-right, `VLayout` top-to-bottom, `BoxLayout` free/box positioning,
`GridLayout` grid. All four take `background(-color)`, `border*`, `space` and `weight`.
Padding is declared per side (`padding-left/top/right/bottom`, which override the `padding`
shorthand) and `hidden: true` children are skipped entirely; the exact contract, shared with the
nine self-drawn containers, is in [§7.6](#76-unified-layout-semantics-for-self-drawn-containers).

### 7.3 `ScrollView`

Direct children are automatically wrapped in a `VLayout` (`space` becomes the vertical gap).
Scrollbars appear at the window edge when content overflows; both axes and nested ScrollViews are
supported (wheel deltas bubble at boundaries).

### 7.4 `Splitter`

N panels with N−1 draggable bars. Panels are explicit `SplitterPanel` children; without them each
direct child becomes one panel. `direction: horizontal|vertical` (note: **not** `orientation`),
`ratio` (bindable), `bar-thickness`, `min-ratio`/`max-ratio`, plus per-panel `min-width`/`min-height`
hard floors (the stricter of the two wins). Double-clicking a bar resets that bar;
`collapsible: true` adds two arrows per bar to collapse either side. Dragging emits `@input`, release
emits `@change`; collapsing emits `@change` immediately. Mixed horizontal/vertical splits are built
by nesting Splitters. Cursor shapes (`col-resize`/`row-resize`/`pointer`) are self-declared via
`Widget::cursor_shape` and aggregated by the registry. Details:
[splitter.md](../../../huiyu-gui/documents/en/splitter.md).

### 7.5 Components with built-in scrollbars

`ScrollView`, `List`, `GridView`, `Tree`, `Table` (vertical + horizontal, with `fixed: "left"/"right"`
columns), `TextArea`, `RichEditor`, `Tab` (content area + tab strip), `Select`, `TreeSelect` handle
overflow themselves — do not wrap them in a `ScrollView`. Scroll offsets, tree expansion state and
splitter ratios are captured and re-injected across full-tree rebuilds (resize / reload / hot reload),
recursively descending into container internals. `GridView` scrolls vertically only and needs an
explicit `height` (there is no `wrap_content` content estimate for it).

### 7.6 Unified layout semantics for self-drawn containers

Nine containers — `Table`, `ScrollView`, `List`, `Tree`, `Tab`, `Dialog`, `Drawer`, `FloatLayout`
and `Splitter` — build and position their own children (they bypass the main layout engine), yet
they read the **same `.ui` declaration**, so they have to produce the same geometry as a top-level
layout container. All nine therefore share one implementation,
`huiyu-gui-core/src/component/widget/layout_util.rs`, whose **six rules** are sourced from the main
engine (`huiyu-gui-ui/src/tree/locate.rs`) — the last two (alignment, distribution) were wired in by


| Rule | Behaviour |
|------|-----------|
| Padding | `padding-left/top/right/bottom` win; the `padding` shorthand (1–4 values, e.g. `padding: 10px 20px`) is consulted **only when all four sides are 0**. Declaring any single side disables the shorthand entirely |
| Spacing | `space` is inserted **between adjacent visible children** only: total gap = `space × (visible children − 1)`, nothing before the first or after the last child |
| Hidden | a `hidden: true` child is **not built, takes no room and no gap**, and the flag cascades — hiding a container skips its whole subtree (`Badge` is exempt and keeps its own semantics) |
| Weight | `weight: N` divides what remains after "available size − sum of fixed sizes − total gap", in proportion to `N / ΣN` |
| Alignment | the **cross axis** places each child through the five-level fallback: explicit child `h-align`/`v-align` > child `gravity` > container `h-align`/`v-align` > container `gravity` > left/top. A vertical flow steers the horizontal landing point, a horizontal flow the vertical one; a child that is not narrower (shorter) than the available size never moves |
| Distribution | the **main axis** consumes the six `justify-content` values and is mutually exclusive with `weight`; when a child is `match_parent` the leftover is already spent there, so nothing is distributed twice. Undeclared or `start` ⇒ `(0, 0)` and every existing position stays bit-identical |

Allocation is identical on both axes:

```text
content   = container size − padding (per axis)
available = content − Σ fixed sizes − total gap
weight child        = available × weight / Σweight
match_parent child  = available / number of match_parent children   (main axis)
```

Only explicitly declared `width` / `height` count as fixed sizes; `weight` and `match_parent`
children never do.

```qml
# The same declaration placed in a Tab page template, in Dialog / Drawer / FloatLayout content,
# in a Splitter panel or in a ScrollView content template yields identical child geometry
# (ScrollView content width is narrower by the 10 px scrollbar column)
VLayout {
    width: match_parent
    height: match_parent
    space: 12px
    padding-left: 16px
    padding-top: 12px
    padding-right: 4px
    padding-bottom: 8px

    Label { text: "Title" width: match_parent height: 24px }      # y = 12
    Label { text: "Second" width: match_parent height: 20px }     # y = 12 + 24 + 12 = 48
    BoxLayout { width: match_parent weight: 1 }                   # takes the remaining height
    Label { text: "Spare" width: match_parent height: 20px hidden: true }   # not built, no room, no gap
}
```

The nine differ only in **which node the attributes are read from**:

| Container | Read at | Notes |
|-----------|---------|-------|
| `Table` | row template `HLayout` | rows flow **horizontally** only, `padding-top/bottom` is ignored; row height comes from `row-height`, overridden by a template `height`; cells shorter than the row are placed on the cross axis with **drawing and hit-testing sharing one formula** |
| `Table` (column template) | inside the cell | fixed 8 px left/right cell padding; the child gap is taken from the **first visible child's** `space` (default 6 px). The column template has **no container node** ⇒ alignment and distribution are **not applicable** here (see the list below) |
| `ScrollView` | content template `VLayout` / `Form` | all four `padding-*`; content width = container width − 10 px scrollbar column; the `VLayout` flavour additionally consumes `gravity` / `h-align` and `justify-content` (`Form` flows only vertically — no cross axis) |
| `ScrollView` | content template `HLayout` / `BoxLayout` | only `padding-left/right`; the height comes from the child itself or its natural height; the `HLayout` flavour consumes `gravity` / `v-align` and `justify-content` (`BoxLayout` stacks — no main axis) |
| `List` / `Tree` | row template `HLayout` | only `padding-left/right`; `Tree` additionally reserves `indent-width × depth` for the indent column; both consume `gravity` / `v-align` and `justify-content`, where the `gravity` shorthand and a per-axis `v-align` are equivalent |
| `Tab` | page template `VLayout` / `HLayout` | a child without an explicit height **fills** the page content area (so there is no cross-axis slack and `gravity` has nothing to move) |
| `Dialog` / `Drawer` / `FloatLayout` | content area | the content area itself carries **no** padding: a single child container expands as-is (its own `space` / `padding-*` / both axes apply), several children fall back to an implicit vertical stack (`space` fixed at 8 px, undeclared height floored at 32 px) whose container-level declarations are read from the **host node** |
| `Splitter` | panel content | as above, but the implicit stack uses `space: 0` and reads its container-level declarations from `SplitterPanel`; panel size is additionally bounded by `min-width` / `min-height` — that allocation itself is **not** placeable |

> Rule of thumb: the attribute takes effect only where it is written on a **container node** —
> `padding-*` / `space` belong on `VLayout`, `HLayout`, `BoxLayout` or `Form`, not on
> `Dialog` / `Splitter` / `Tab` itself.
> The one exception is the **implicit vertical stack** of `Dialog` / `Drawer` / `FloatLayout` /
> `Splitter`: that flow *is* a container, so `gravity` / `justify-content` written on the host node
> (`Dialog { … }`, `SplitterPanel { … }`) take effect immediately — `padding-*` / `space` still need
> an explicit wrapping `VLayout`.

Three spots have **no** cross-axis slack or main axis to distribute, where `gravity` / `h-align` /
`v-align` / `justify-content` are deliberately **not applicable** rather than silently inert:
the `Table` **column** cell template, the `Splitter` **panel allocation itself** (`panel_rect`), and
`GridLayout` / `PathLayout` inside a `ScrollView` content template. `container.md` lists each with
its reason and the equivalent way to express the intent.

Four pitfalls worth knowing up front:

- **A content area with no breathing room**: `Dialog` / `Drawer` / `FloatLayout` / `Splitter` with
  several children use an implicit stack that has no container node to carry `padding`; wrap the
  children in a `VLayout` and declare `padding-*` there.
- **Children collapsing to 32 px**: inside the implicit stack an undeclared `height` falls back to
  32 px (a single child fills the area); declare `height` or use `weight: 1`.
- **`padding` and `padding-*` do not add up**: declaring any side makes the shorthand inert rather
  than merging per side — write only `padding` for four equal sides.
- **`hidden` children cannot be addressed by id**: hidden subtrees are never built, so
  `find_widget_by_id` cannot reach them; use `visible` when the instance must survive.

> Full cross-reference (four-side fallback precedence, per-container breakdown, the non-applicable
> list above with its reasons, where `weight` headroom comes from inside a `ScrollView`, and the
> headless gold tests pinning each container) lives in
> [container.md · Unified layout semantics](../../../huiyu-gui/documents/en/container.md#unified-layout-contract-of-self-drawn-containers).

### 7.7 Animation driving model

Animation advance and repaint happen in the tokio UI loop on a 33 ms tick (~30 fps), not on the winit
thread and not on a separate render thread; video/audio decoding is the only truly independent
background thread (on Web, `<video>` decodes in the browser). Components are recognised for ticking
through two paths: the top-level `anim_widget_ids` set and each ScrollView's cached `anim_children`.

---

## 8. Custom components

Custom component support ships as **two channels** (roadmap M22): an application can add its own
`.ui` tags **without touching a single line of `huiyu-gui-core`**.

| Channel | How | Use it for | Touches core? |
|---------|-----|------------|---------------|
| **A · DSL template** | write `Component { name: "ScoreCard" … }` at the top level of a `.ui`, then use `ScoreCard { … }` like any tag | **composition** of built-in components with parameters and defaults | no |
| **B · Rust source** | `impl Widget` + the marker trait `impl CustomWidget`, registered at assembly time with `register_custom_widget("Gauge", factory)` | **self-drawn** components, or component-specific state/interaction logic | no |
| **C · Built-in** | add a `match tag` arm in `create_widget_inner` + register in `catalog` | extending the framework's own component set (79 tags today) | yes |

Authoritative sources: `huiyu-gui-core/src/ui/component_registry.rs` (A),
`huiyu-gui-core/src/ui/custom_widget.rs` (B), and the shared funnel
`huiyu-gui-core/src/component/widget/widget_trait.rs` (`create_widget` / `create_widget_inner`).
Full detail: [custom_component.md](../../../huiyu-gui/documents/en/custom_component.md) (English) · [中文版](../../../huiyu-gui/documents/zh/custom_component.md).
Live samples: A — [custom_component.ui](../../../huiyu-gui-example/assets/ui/ac/custom_component.ui)
(`ScoreCard` template + two instances); B —
[custom_component.rs](../../../huiyu-gui-example/src/view/custom_component.rs) (`GaugeWidget`), both on the
example app's "custom components" page driven by the same model field.

> If composing existing tags plus a `Canvas`/`Surface` is enough, prefer that: no new tag, no
> registration, just paint in the host view ([§2.3](#23-self-drawn-components-repaint-contract)).

### 8.1 Registration points and name-conflict rules

| Concern | Where |
|---------|-------|
| Channel A extraction + expansion | inside `UiBuilder::parse` (and the cached path `parse_cache.rs`, and the fragment rebuild in `widget_factory.rs`): defs are extracted, removed from the tree, then usages are expanded **before `locate()`** |
| Channel B factory lookup | the `_` arm of `create_widget_inner`: `lookup_custom_widget_factory(tag)` — a hit instantiates through the factory into the same `WidgetPtr` shape as built-in arms; a factory returning `None` logs debug only (registered ≠ unknown) |
| Shared shell behaviour | `create_widget` (not `create_widget_inner`) applies the global `hidden: true` short-circuit and back-fills `id:` through `Widget::set_dsl_id` — **all three channels get these for free**. Addressing by `id` does **not** depend on that back-fill: main-registry widgets are served by the `WidgetRegistry::register_dsl_id` index (registered during `build_widgets_recursive`), and inner widgets under a host are served by the host-owned template `id:` entries (`Widget::inner_dsl_entries`) — any tag that writes `id:` is reachable without overriding `dsl_id`/`set_dsl_id` |
| Name priority | **built-in tag/alias > A template > B factory**. `register_custom_widget` rejects empty names and built-in tags (returns `false` + `warn`, checked via `component_registry::is_builtin_tag`); co-existing with an A template of the same name warns that "B is unreachable"; re-registering the same name overrides + warns and returns `true` |
| Unknown tag diagnostics | neither channel matched → `warn_unknown_tag_once(tag)` (process-wide de-duplication, one warning per tag) plus debug skip and continued rendering; `Component` is a reserved word and never reaches layout |
| Component catalogue | `catalog::entry(tag)` (C1) resolves alias → static built-in table → A template (attrs = parameter table) → B factory (attrs from `describe_custom_widget`), returning `CatalogEntry { source, attrs }`; `custom_entries()` unions A∪B (same name listed once, as A); `total_registered_count()` adds them to the built-in `registered_count()` which intentionally keeps its static meaning |
| Consistency gates | built-in arms are guarded by gates ①–⑤ (`every_factory_tag_is_registered`, `every_catalog_tag_is_constructible`, `every_catalog_attr_is_consumed`, `every_catalog_event_is_valid`, `container_and_databound_tags_exist`) — **adding a `match` arm without updating the catalogue turns the build red**; channels A/B are guarded by ⑥–⑧ (`second_source_*`) |

Public entry points, all reachable through the `huiyu-gui` facade:

```rust
// Channel A: template registry (normally registration is automatic when parsing a .ui)
use huiyu_gui::core::ui::{
    register_component_def, lookup_component_def, is_registered_custom, list_component_defs, ComponentDef,
};
// Channel B: marker trait + factory registry + attribute helpers
use huiyu_gui::core::ui::{
    register_custom_widget, describe_custom_widget, lookup_custom_widget_factory,
    is_registered_custom_widget, list_custom_widgets, custom_widget_attrs, CustomWidget, CustomWidgetFactory,
};
use huiyu_gui::core::ui::custom_widget::{
    get_attr_string, get_attr_float, get_attr_bool, get_attr_color, get_attr_color_style, get_attr_url,
};
```

### 8.2 Channel A: DSL component templates

```qml
// Definition blocks may sit anywhere in the file; order relative to usages does not matter.
Component {
    name: "ScoreCard"        // `name` marks this as a definition and becomes the tag
    title: "Total"           // remaining top-level attributes ARE the parameter
    score: 0                 // declarations, and their values are the defaults
    accent: #409EFF

    VLayout {                // body = built-in components (one root used as-is;
        width: match_parent  // several roots get wrapped in a VLayout automatically)
        height: wrap_content
        padding: 14px
        border: 1px solid #dcdfe6
        border-radius: 10px

        Label  { text: {{title}} font-size: 15px color: #1f2329 }
        Label  { text: {{score}} font-size: 26px color: {{accent}} }
        Button { text: "hover me" :hover { background-color: {{accent}} } }  // pseudo-class maps are substituted too
    }
}

VLayout {
    ScoreCard { width: match_parent height: wrap_content title: "Dynamic" score: {{score}} accent: #E6A23C }
    ScoreCard { width: match_parent height: wrap_content }   // all defaults; ids never collide with instance 1
}
```

Expansion semantics (`component_registry::instantiate`, each line pinned by headless tests):

1. **Definition removal** — `extract_dsl_component_defs` recognises **top-level** `Component` blocks
   only, registers them and drops them from the tree. A built-in name → ignored + `warn`; a nested
   `Component` → neither registered nor removed, plus `warn`.
2. **Parameter synthesis** — declared defaults form the base; the usage site overrides keys that
   **are declared parameters**; keys that are not parameters become **pass-through attributes**
   spliced onto the instance root (so `width`, `height`, backgrounds stay controllable per instance).
3. **Two-level slot substitution** (`substitute_attrs`) — a whole-value `{{slot}}` hitting a parameter
   is replaced literally; **a miss is left as an `Interpolation`** so the runtime view-model binding
   still drives it (that is why `score: {{score}}` in the usage above keeps updating). Inside
   back-tick templates each `{{token}}` is replaced textually, and tokens that are runtime bindings
   or misses keep their `{{…}}` form.
4. **Pseudo-class maps** — `hover` / `clicked` / `pressed` / `active` go through the same
   substitution as the main attribute map.
5. **Multiple roots** — wrapped in `VLayout` with `width`/`height` defaulting to `match_parent`
   (overridable by pass-through attributes); an empty body drops the instance with a `warn`.
6. **Recursion and cycles** — a template using another template expands layer by layer;
   `MAX_EXPAND_DEPTH = 64` breaks reference cycles. Because expansion happens **before `locate()`**
   and produces an ordinary built-in subtree, layout / events / bindings / incremental repaint all
   work unchanged — custom tags inside `ScrollView`, `Tab`, `Badge` or `Dialog` content slots are
   naturally supported.
7. **Fresh ids** — after recursive expansion, the instance subtree calls `assign_new_ids()` backed by
   a process-wide `AtomicU64`; ids from the definition block are never reused, so any two
   instantiations have disjoint id sets.

> **Channel A boundaries today**: inside a mixed back-tick template, a missed slot name participates
> in the runtime field lookup — keep slot names equal to your view-model field names. Cross-file
> template cascading (a template living in its own auto-loaded file) is a **phase-2** item; today a
> definition registers into the **global** registry with the parse unit that carries it and is
> reachable from then on. Channel A cannot self-draw (use B). Publishing component libraries as
> crates, `required property` validation, namespace prefixes and visual editing of the template body
> in the designer are out of scope for this round.

### 8.3 The two-path rule: static initial values and runtime bindings both need wiring

Every attribute has **two independent paths that make it take effect**; wiring only one shows up as "my attribute does
nothing":

| Path | When | Driven by | Component side |
|------|------|-----------|----------------|
| **① Build-time static initial value** | once at instantiation (parse → layout → `create_widget`) | the factory / `match` arm itself | read `component.attributes` with the `get_attr_*` helpers into fields |
| **② Runtime binding replay** | after every `#[callback]` (and on relayout) | `WidgetFactory::apply_attr_bindings` → `WidgetRegistry::set_widget_attr` → `Widget::set_attr(name, value)` | parse the string back into fields in `set_attr` (the framework then marks the widget dirty) |

- Only ① → `value: 66` works but `value: {{score}}` never moves. Only ② → the first frame is empty
  and the value appears on the first interaction. The built-in `Button`'s `disabled` once hit exactly
  this and was fixed by adding an explicit branch in `Widget::set_attr`.
- **The framework does not fall back for you**: the default `Widget::set_attr` only handles
  `width`/`height` (via `widget_common_attr`) and will never write your own attributes — "the
  attribute has no effect" means "check whether the factory reads it" (this rule is in the header
  comment of `ui/custom_widget.rs`).
- Per channel: **A** has no such risk (its attributes belong to built-in components, already wired on
  both sides); **B** reads ① in the factory and implements ② in `set_attr`; **C** reads ① in the
  `match` arm and gets ② from the `set_bound_attr` generated by `#[derive(BindableWidget)]`.
- The drag capability bits `draggable` / `drop-target` / `layer-dock` / `layer-strip` follow the same
  rule but are **intercepted by `WidgetRegistry::set_widget_attr` as registry-level bits and never
  forwarded to the component** — do not handle them inside the component.

### 8.4 Channel B: Rust source components

The example below is the shipped `GaugeWidget` (a horizontal gauge bar), implemented with **only the
required `Widget` surface plus `set_attr` / `dsl_id` overrides** — no internal private infrastructure
is reachable from an application crate, and that is the point:

```rust
use huiyu_gui::core::component::widget::widget_trait::{widget_common_attr, Widget};
use huiyu_gui::core::ui::custom_widget::{
    describe_custom_widget, get_attr_color, get_attr_float, register_custom_widget, CustomWidget,
};
use huiyu_gui::huiyu_gui_graphics::render::Render;
use huiyu_gui::huiyu_gui_ui::tree::locate::LayoutResult;
use huiyu_gui::huiyu_gui_ui::tree::tokenizer::Component;

pub struct GaugeWidget { /* x/y/width/height/value/max/bar_color/dsl */ }

impl Widget for GaugeWidget {
    // —— the only 7 required methods ——
    fn render(&self, render: &mut dyn Render) { /* read state, draw only, never mutate self */ }
    fn set_position(&mut self, x: f32, y: f32) { /* … */ }
    fn set_size(&mut self, width: f32, height: f32) { /* … */ }
    fn get_position(&self) -> (f32, f32) { (0.0, 0.0) /* … */ }
    fn get_size(&self) -> (f32, f32) { (0.0, 0.0) /* … */ }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any { self }

    /// Two-path rule path ②: runtime `{{}}` bindings are replayed here as strings.
    fn set_attr(&mut self, attr_name: &str, value: &str) {
        match attr_name {
            "value" => self.value = parse_number(value),
            "max"   => self.max = parse_number(value),
            "color" => { if let Some(c) = parse_hex_color(value) { self.bar_color = c; } }
            _ => widget_common_attr(self, attr_name, value),   // fall back to generic geometry
        }
    }

    /// Optional override kept for `dsl_id()` self-description and the legacy compare path.
    /// Addressing by `id` does not depend on it — main-registry hits go through the
    /// `WidgetRegistry` `dsl_id` index, and inner widgets under a host (`ScrollView` content /
    /// a `Tab` page / a `Splitter` pane / `Dialog`, `Drawer`, `FloatLayout` content) go through the
    /// host-owned template `id:` entries (`Widget::inner_dsl_entries`); see §8.8.
    fn dsl_id(&self) -> &str { &self.dsl }
    fn set_dsl_id(&mut self, id: &str) { self.dsl = id.to_string(); }
}

impl CustomWidget for GaugeWidget {}   // marker trait, zero required methods

/// Two-path rule path ①: the factory reads the static attributes itself.
///
/// Geometry is the factory's job too: the `create_widget` shell only folds in `hidden` and
/// `set_dsl_id`, it never calls `set_position`/`set_size`. Built-in arms eat `layout` in their
/// constructors; a channel-B factory must do the same or the widget sits at (0,0) with zero size.
fn gauge_factory(component: &Component, layout: &LayoutResult, _dpi: f32) -> Option<Box<dyn CustomWidget>> {
    let mut gauge = GaugeWidget::default();
    gauge.x = layout.x;
    gauge.y = layout.y;
    gauge.width = layout.width;
    gauge.height = layout.height;
    gauge.value = get_attr_float(component, "value").unwrap_or(0.0);
    gauge.max = get_attr_float(component, "max").unwrap_or(100.0);
    if let Some(c) = get_attr_color(component, "color") { gauge.bar_color = c; }
    Some(Box::new(gauge))
}

/// Optional-but-recommended attribute metadata, then registration (once, globally reachable).
pub fn register() {
    describe_custom_widget("Gauge", &["value", "max", "color"]);
    register_custom_widget("Gauge", gauge_factory);
}
```

```rust
// Registration timing: the application assembly hook, before the start view is parsed.
fn configure(_app: &mut huiyu_gui_core::app::app::Application) {
    view::custom_component::register();
}
```

Key points:

- The `Widget` surface (`pub trait Widget: Send`; instances live in the registry as
  `WidgetPtr = Arc<Mutex<Box<dyn Widget>>>`):

| Group | Members | Notes |
|-------|---------|-------|
| **Required (7)** | `render`, `set_position`, `set_size`, `get_position`, `get_size`, `as_any`, `as_any_mut` | everything else has a default implementation |
| Interaction | `is_interactive` (default `false`), `as_clickable` (`None`), `cursor_shape` (`None`) | containers fold an `is_interactive` child into their hit set automatically |
| Addressing | `dsl_id` / `set_dsl_id` (default empty), `inner_dsl_entries` (default empty; meaningful for containers) | `dsl_id`/`set_dsl_id` are **optional** overrides kept for self-description and the legacy path only: main-registry hits go through the `dsl_id` index and inner-widget hits through the host-owned `id:` entries — **neither depends on the component fields** (§8.8) |
| Binding replay | `set_attr(name, value)` (default handles only `width`/`height`) | two-path rule ② |
| **Per-frame driving** | `wants_tick()` (default `false`), `tick(now_ms) -> bool` (default `false`) | override the pair to claim a ~30fps beat, see "animated self-drawing" below |
| Drag & drop | `hit_drag_item`, `drag_item_any`, `drop_index_at`, the `dnd_*` hook family | see the DnD extension guide; new hooks must default to off |
| Other | `set_rotation` / `get_rotation`, `is_scroll_view` | override as needed |

- **Factory signature**: `type CustomWidgetFactory = fn(&Component, &LayoutResult, f32) ->
  Option<Box<dyn CustomWidget>>;` — a bare function pointer, not a closure, which is what lets it
  sit in a global table. `Box<dyn CustomWidget> → Box<dyn Widget>` relies on native trait upcasting;
  the registry takes the read lock, copies the pointer and releases it before calling the factory.
- **Free capabilities**: `hidden: true`, `id:` back-fill, addressing by `id` (main registry via the index, inner widgets via the host-owned entries, both with zero overrides), dirty-rectangle repaint, `{{}}` replay into
  `set_attr`, and visibility through `catalog::entry("Gauge")` all work with no extra wiring (covered
  by headless tests). **Geometry is not one of them**: `set_position`/`set_size` are only called when
  the layout system re-flows, so the factory must apply the first-frame rect from `layout`.
- **Animated self-drawing**: `Widget::wants_tick()` + `Widget::tick(now_ms) -> bool` is the only
  sanctioned way for a channel-B component to get a ~30fps beat (no core `match` arm to touch, no
  private timer). Returning `true` marks the widget dirty so it repaints that frame:

  ```rust
  // shipped example `WaterRippleWidget` (a water-ripple progress ball)
  fn wants_tick(&self) -> bool { self.wave_speed.abs() > f32::EPSILON }
  fn tick(&mut self, now_ms: u64) -> bool {
      if self.wave_speed.abs() <= f32::EPSILON { return false; }
      let prev = std::mem::replace(&mut self.last_ms, now_ms);
      if prev == 0 { return true; }                       // first frame only records the baseline
      let dt = now_ms.saturating_sub(prev) as f32 / 1000.0;
      self.phase = (self.phase + dt * self.wave_speed).rem_euclid(std::f32::consts::TAU);
      true                                                 // state changed → dirty → repaint
  }
  ```

  Three semantics worth the gotcha list: ① `wants_tick` is asked **once when the widget enters the
  registry**, so seed a non-zero speed and let `tick` short-circuit when idle (raising the speed from
  0 at runtime does **not** re-register the widget); ② `tick` is driven by the framework's
  `LoadingTick` (~30fps) and the Web idle-keepalive flag already folds in that predicate; ③ `now_ms`
  is a real millisecond timestamp — advance by elapsed time, so dropped frames do not distort motion.
- **The second shipped example, `WaterRippleWidget`** (`custom_component.rs`, third column of
  `custom_component.ui`): a circular / square water-ripple progress ball whose attribute names match
  the designer property panel (`progress` / `shape` / `wave-density` / `background-color` /
  `water-height` / `border-width` / `font-color` / `border-color` / `unfilled-color`, plus
  `font-size` / `wave-speed` / `wave-phase` / `text`). It exercises factory self-read, `set_attr`
  replay of numeric / enum / colour bindings, and `tick`-driven continuous animation. Note that
  `Render` only clips to rectangles, so the water inside the circle is built as a per-column analytic
  intersection band (`wave_band_points`) and the square variant stays deliberately right-angled.
- **Attribute helpers differ from the private in-core variants** — an application always sees the
  public versions in `ui/builder.rs`:

| Helper | Public version (what you use) | Private in-core version | Practical effect |
|--------|-------------------------------|-------------------------|------------------|
| `get_attr_float` | returns `Number(v, _)`'s `v`, **no unit conversion** | converts `hx`/`dp`/`pt`/`px` (`dp` = ×96/160, `pt` = ×96/72) | `16dp` reads as `16.0`; convert yourself if you need it |
| `get_attr_color` | accepts **`AttrValue::Color` only** | also accepts `AttrValue::String` | `color: #67C23A` works; `color: "red"` (quoted) does **not**; bare `color: red` works |
| `get_attr_string` | `Interpolation` → `"{{name}}"` text; `Template` → raw text containing `{{field}}` | ignores `Interpolation`/`Template` (returns `None`) | a static initial value may arrive as the literal `{{score}}` — test the prefix, or leave it to path ② |

### 8.5 Channel C: adding a built-in component (five steps)

Only when the component should ship **with the framework** (and appear in the index table):

| Step | Where | What |
|------|-------|------|
| ① Component | `huiyu-gui-core/src/component/widget/led.rs` (new) | struct + `impl Widget` (+ optional `impl Clickable`) |
| ② Module | `component/widget/mod.rs` | add `pub mod led;` |
| ③ Tag factory | `create_widget_inner`'s `match tag` | new `"Led" =>` arm reading the static attributes (two-path rule ①) |
| ④ Hit handling | `WidgetRegistry`'s mouse chain | new downcast branch: mutate state → mark dirty → push `Event` |
| ⑤ Catalogue | `huiyu-gui-core/src/catalog.rs` | add `pair("Led", &[…])` to `ATTRS`; extend `ALIASES` / `CONTAINERS` / `DATA_BOUND` / `category()` / `events()` as applicable |

Inside core, `#[derive(BindableWidget)]` can be used directly to satisfy path ②. Making a component
draggable / a drop target is a separate contract — follow the four-step DnD extension guide
(`§6.11.9` of the Chinese manual): prefer zero component changes, because `draggable` /
`drop-target` are registry-level capability bits; only override `dnd_*` / `drag_*` hooks when real
semantics are needed, and any new hook must default to off (`None` / `false` / `Ignored`).

### 8.6 Binding support and `#[derive(BindableWidget)]`

The derive generates `set_bound_attr` so `{{}}` replay fills fields automatically:

| Rule | Description |
|------|-------------|
| Type whitelist | `f32`/`f64`/`bool`/`String`/`Color`/`ColorStyle`, each also as `Option<…>`, and all integer types; other field types are skipped silently |
| Name matching | the field's own name **and** its snake→kebab spelling (`radius_ratio` matches both `radius_ratio` and `radius-ratio`) |
| `#[bind("alias")]` | adds an extra DSL attribute name (e.g. Badge's `badge_type` ↔ `type`) |
| `#[bind(skip)]` | excludes a field from binding |
| Auto-skipped | `x`/`y`/`width`/`height` — geometry is owned by the layout system; `width: {{w}}` is a **layout** binding on the separate `layout_bindings` channel |

> **Application-side caveat**: the generated code writes absolute `::huiyu_gui_core::` paths, so an
> app crate that depends only on the `huiyu-gui` facade must add a direct dependency on
> `huiyu-gui-core` to use the derive — otherwise hand-write `set_attr`, exactly as the shipped
> `GaugeWidget` does (its `parse_number` also tolerates replayed strings like `"37"` and `"37px"`).

> `Vec<T>` data bindings (`data: {{list}}`, `options: {{opts}}`) rely on the dedicated receivers of
> List/Table/Select (`set_list_data_any` …). For a custom component, bind scalar attributes first;
> for a list-shaped component, follow `list.rs`.

### 8.7 Events in custom components

| Channel | Does `@click` work today | How |
|---------|--------------------------|-----|
| **A** | yes | three wirings, combinable (see the "回调声明" section of [documents/en/custom_component.md](../../../huiyu-gui/documents/en/custom_component.md)): ① write `@event: "handler"` on a **built-in component** inside the template body — after expansion the normal dispatch chain applies (the handler must exist on each using view; all instances route to the same handler name); ② **callback parameter** (recommended, QML `onClicked`-like): declare a param like `onTap: ""`, slot it in the body as `@click: {{onTap}}`, pass `onTap: "score_up"` at the usage site (`@`-prefixed attributes participate in parameter substitution — core gate ⑬); ③ write `@click: "handler"` directly on the usage tag — it is passed through to the instance root together with the other non-parameter attributes (core gate ⑭) |
| **B** | ✅ **wired end-to-end** (delivered) | override `is_interactive()` plus the generic hooks `on_mouse_press` / `on_mouse_release` / `on_mouse_hover`; the registry then dispatches `@click` under the component's own id to the declared handler (press consumes and dispatches immediately; hit-testing inside containers is forwarded by the container). Live sample: `GaugeWidget` (example gates ⑪–⑬, also inside a `ScrollView`) |
| **C** | yes (framework-internal) | add the downcast branch in `WidgetRegistry`'s mouse chain and finish with mutate / mark dirty / push event |

Registration of handlers is fully generic: during the main build recursion any attribute whose name
starts with `@` is stored in `callback_handlers` as `(widget_id, EventType) → handler name` — it does
not matter whether the tag is built-in, template or factory-registered. `@globalkeydown` /
`@globalkeyup` additionally register in the global shortcut table.

Pseudo-classes (`:hover`, `:pressed`, `:active`) definitely apply to the built-in components inside a
channel-A template (parameter slots inside pseudo-class tables are substituted as well). For
channel-B components (delivered): the factory self-reads the colors via
`get_pseudo_color(component, "hover", "background-color")` — no generic fallback, undeclared means
`None` — and the state transitions are maintained by the component's own mouse hooks (live sample
`GaugeWidget`).

Repaint contract: state changes go through events/callbacks only (`render` must not mutate); if a
repaint expands the covered area (glow, highlight spread), also set `needs_full_render = true` to
clear stale pixels.

### 8.8 Using custom components from the view, and imperative access

```qml
ScoreCard { width: match_parent height: wrap_content title: "Dynamic" score: {{score}} accent: #E6A23C }
Gauge     { width: match_parent height: 84px value: {{score}} max: 100 color: #67C23A }
Gauge     { width: match_parent height: 84px value: 66         max: 100 color: #F56C6C }
```

```rust
#[view("ui/ac/custom_component.ui")]
pub struct CustomComponentDemo {
    pub score: String,   // drives channel A via pass-through interpolation and channel B via set_attr
}

#[huiyu_gui::huiyu_gui_macros::view_impl]
impl CustomComponentDemo {
    async fn on_create(&mut self) { self.score = "72".to_string(); }
    #[callback] async fn score_up(&mut self) { /* clamp to 0..100 */ }
}
```

Imperative access needs no component code: write `id: "…"` at the usage site and the facades find it — main-registry widgets hit the `dsl_id` index, while inner widgets under a host (`ScrollView` content / a `Tab` page / a `Splitter` pane / `Dialog`, `Drawer`, `FloatLayout` content) are matched through the host-owned template `id:` entries, so **any tag, anywhere, is addressable as soon as it writes `id:`**. Storing a `dsl: String` and overriding `Widget::dsl_id` / `set_dsl_id` is purely optional (the `create_widget` shell back-fills it when `id:` is present) and does not affect reachability; a hit marks the host widget dirty automatically:

```rust
global_api::with_widget_by_id::<GaugeWidget, _>("my_gauge", |g| { /* read/write */ });
global_api::with_widget_by_id_in_view::<GaugeWidget, _>(view_id, "my_gauge", |g| { /* … */ });
```

> **The public contract of a custom component is "the usage-site `id` + `{{}}` bindings + handler-name
> strings".** QML-style `signal` with payloads and method-level outward APIs are not implemented this
> round and are recorded as out of scope in roadmap M22.

### 8.9 Build, verification and open items

- `.ui` files are **baked into the binary at compile time** (`#[view]` emits `include_str!`). If you
  edit a `.ui` and no `.rs` of that package in the same round, cargo will not rebuild: run
  `cargo clean -p <package>` to force re-baking.
- Double-quoted DSL strings support **no escaped quotes** (parsed as `"[^"]*"`); never embed `"` in an
  attribute value.
- Verification order: `cargo build -p huiyu-gui-core` → `cargo test -p huiyu-gui-core` (includes the
  catalogue consistency gates) → add a sample page in `huiyu-gui-example` and check display,
  interaction and binding → unit-test the pure logic (attribute parsing, state machines).
- Existing headless gates: 14 tests for channel A (template hit and instantiation, two-level
  parameter lookup, default fallback, disjoint id sets across two expansions, no infinite recursion
  on self-reference, definition blocks excluded from layout, unknown tag warns, layered composite
  expansion, **callback-parameter substitution into `@event`**, **usage-site `@event` passed through
  to the instance root**, …), 6 for channel B (registration + instantiation, `id:` back-fill, `hidden`
  short-circuit, refusal to shadow a built-in, override semantics with the two channels isolated,
  **the `tick` hook being driven by the registry**), 3 for the catalogue second source, and 13 for
  the example page (factory self-read, `set_attr` replay, phase advance and wrap-around, wave
  vertices staying inside the contour, default palette, **factories applying `layout` geometry**,
  component-declared `@click` / pseudo-classes, pseudo colors self-read by the factory, mouse-hook
  state transitions).
- On-device acceptance (the historical `tools/drive.ps1` screenshot script, not present in the
  current tree): the ripple ball is present, its water level
  follows `score`, and the shape / wave toggles take effect; after switching the wave off, forcing a
  full repaint via minimize → restore leaves the ball's pixels **byte-identical**, i.e. channel-B
  components are drawn on both the full and the incremental render paths.
- **Open items — closed with the 2026-11-09 roadmap full closure; dispositions below**:

| Item | Status | Source |
|------|--------|--------|
| Channel-B component **writing its own** `@click` | delivered (`is_interactive` + the three generic hooks; example gates ⑪–⑬ pinned); the on-device page walk was settled with the 2026-11-09 roadmap closure | |
| Pseudo-classes on non-built-in components | delivered (factory self-reads via `get_pseudo_color`; hooks maintain the states; gates ⑫/⑬) | — |
| Custom tags inside content slots (`ScrollView { MyThing {} }`) clickable/scrollable in integration | structurally covered; the on-device test was settled with the 2026-11-09 roadmap closure | |
| Designer consumption (toolbox reading `custom_entries()`, property panel driven by parameter tables) | data side ready; consumption side moved to the standing-entry list with the 2026-11-09 roadmap closure | |
| Cross-file template cascading, component libraries as crates, `signal`/method APIs, property inheritance and `required property` validation, namespace prefixes | explicitly out of scope this round | |

---

## 9. Packaging and distribution

### 9.1 Prerequisites

| Item | Notes |
|------|-------|
| Rust toolchain | edition 2024 → **Rust ≥ 1.85** |
| Release profile | the workspace root already sets `opt-level=3`, `lto="fat"`, `codegen-units=1`; `--fast` selects `release-fast` (thin LTO, `codegen-units=16`) |
| Dev profile | `opt-level=2`, so plain `cargo run` is demo-quality |
| UI resources | `.ui` (with `Include` expanded) is baked at compile time by `#[view]`; images and small assets are scanned from the **application crate's `assets/`** by `build.rs` and embedded with `include_bytes!`, so the app runs without a filesystem. **Web does not embed fonts** (they are shipped beside the artifact and prefetched before `init()`); **iOS matches neither embedding branch** (see the Chinese manual §10.4) |
| Pre-release checks | `cargo check --workspace`; plus per-target checks for `wasm32-unknown-unknown`, `aarch64-linux-android`, `aarch64-apple-ios` |

First-time toolchain installs: Web needs `rustup target add wasm32-unknown-unknown` and
`cargo install wasm-pack --locked`; Android needs `aarch64-linux-android`, an Android SDK
(`platform-tools`, `platforms;android-34`, `build-tools;34.0.0`, **NDK r27 installed under
`<sdk>\ndk\<version>`**) and JDK 17+; iOS: on a non-Mac machine `cargo hygui ios` runs the
type-check stage and produces a one-click Mac bundle under `target/ios-bundle/`, while linking,
signing and producing `.app`/`.ipa` need a Mac with Xcode. The iOS pipeline depends on the in-repo
`scripts/ios/` directory (absent in the current tree — restore with `git checkout 05bbec4 --
scripts/ios`). Android also needs one of `ANDROID_HOME=<SDK root>` or `sdk.dir` inside the shell
project.

### 9.2 Unified build entry: `cargo hygui`

`huiyu-gui-build` (binary `cargo-hygui`, zero external dependencies) collapses build, run and debug
across all platforms into one command; the Android orchestration script, the Gradle shell template,
the compile-time input templates (`build.rs`, `app.manifest`) and the Gradle Wrapper are embedded
into the binary, so it works standalone outside this repository.

```text
cargo hygui <action> [platform] [crate] [options]

action  : build (default) · run · debug
platform: desktop|host|native (= host OS, default when the action omits a platform) ·
          windows|win · linux · mac|macos|darwin · web|wasm · android · ios · all · init|setup
options : --release (default) · --fast · --debug
          --device <serial> (run/debug android) · --port <n> / --no-open (run/debug web)
          --aab (build android only) · --no-sign (android release)
          --orientation|--screen-orientation <v> · --permissions <list> (android|all)
          --features <list> · --no-default-features (desktop/web/android)
          --cargo "<args>"|--cargo-args · -- <raw cargo args> · -h
```

```bash
cargo hygui windows              # legacy form, == build windows: native desktop executable
cargo hygui run                  # host desktop: release-profile cargo run (--debug switches to dev profile)
cargo hygui run web --port 8081  # wasm-pack build, then built-in static server (default 127.0.0.1:8080) + browser
cargo hygui debug android        # debug APK → adb install → launch → adb logcat (Ctrl+C stops)
cargo hygui android              # release APK (auto dev signing when keystore.properties is absent)
cargo hygui android --aab        # Play Store format (build only; run/debug reject --aab)
cargo hygui ios                  # non-Mac type check + generate target/ios-bundle for a Mac one-click package
cargo hygui all                  # local desktop + web + android, failures summarised at the end (ios excluded)
cargo hygui build --cargo "-j 4 --offline"   # common cargo flags may also be written directly
```

Semantics worth knowing:

- The legacy form `cargo hygui <platform>` equals `build <platform>`; an action without a platform
  defaults to the host desktop, and giving neither an action nor a platform (and no crate) is an
  argument error. Common cargo flags (`-j/--jobs`, `-q/-v`, `--offline`, `--locked`, `--frozen`,
  `--timings`, `--keep-going`, `--all-features`, `--config`, `--color`, `--message-format`, `-Z`) are
  accepted directly; tool-managed flags (`--target`, `--profile`, `--target-dir`, `--manifest-path`,
  `-p`, `--bin`, `--lib`) are rejected.
- `run` / `debug` are single-platform only: `all`, `init` and `ios` are rejected (`ios` points at
  Mac + Xcode and `target/ios-bundle`); `debug` is pinned to the debug profile and cannot be
  combined with `--release`/`--fast`; `--device` is only for `run android` / `debug android`;
  `--port` / `--no-open` only for `run web` / `debug web`; `--orientation` / `--permissions` only
  for `android` (or the android leg of `all`). `run` builds desktop and runs `cargo run` in the
  release profile (`--debug` switches to dev; the `debug` action also injects `RUST_BACKTRACE=1`
  and `RUST_LOG=debug` when unset), builds web then serves it from the built-in static server, and
  on Android builds the APK, installs it via `adb` and launches it.
- `all` runs local desktop + web + android one by one and summarises failures; iOS is deliberately
  excluded (it needs `rustup target add aarch64-apple-ios` + Mac). `init` only fills in tool-managed
  generated files (`build.rs`, `app.manifest`, `target/android/<crate>/` shell + wrapper + signing
  config) without overwriting existing ones; a legacy `<crate>/android/` directory is preferred
  as-is.
- Environment variables: `HYGUI_ROOT` (explicit project root), `HYGUI_NO_PRECOMPRESS=1` (skip web
  brotli/gzip sidecars), `HYGUI_KEYSTORE_DIR` (release signing identity directory, default
  `~/.huiyu-android`), `ANDROID_NDK_HOME` / `JAVA_HOME`, `RUST_LOG` / `RUST_BACKTRACE`.

In-repo aliases (`cargo hygui-win`, `-linux`, `-mac`, `-web`, `-android`, `-ios`, `-init`, `-all`,
`-run`, `-run-web`, `-run-android`, `-debug`, `-debug-android`) pass `huiyu-gui-example` explicitly
and rebuild on the spot, so source changes take effect immediately; a `cargo install`ed
`cargo-hygui` must be reinstalled with `--force` after source changes. Exit codes: `0` success,
`1` build failure, `2` argument error.

### 9.3 Per-platform notes

- **Desktop**: `cargo build --release -p <crate> --bin <crate>` produces a single executable.
  `#![cfg_attr(windows, windows_subsystem = "windows")]` suppresses the console; `build.rs` embeds a
  Per-Monitor V2 DPI manifest for windows-msvc. On macOS `cargo hygui mac` additionally assembles
  `<profile>/<app_name>.app` (`Contents/MacOS/<pkg>` chmod 0755, `Info.plist`, `PkgInfo`, plus a
  best-effort ad-hoc `codesign --force --sign -` that never blocks the build); the app name / bundle
  id come from `[package.metadata.hygui]` `mac-app-name` / `mac-bundle-id` (defaults: crate name /
  `android-package`). Other platforms produce bare binaries — use `cargo-bundle` etc. for package
  formats.
- **Web**: `cargo hygui web` (or `run`/`debug web`) runs `wasm-pack build <crate> --target web
  --out-dir target/web/<crate>/assets/js`, writes the host page from the embedded template,
  externalises fonts (`assets/hygui-assets.json` + `assets/fonts/`) and drops the video player
  libraries into `assets/js/vendor/`. Serve over **HTTP(S)** (`file://` cannot load wasm), e.g.
  `npx --yes http-server target/web/<crate> -p 8080 -c-1` or `cargo hygui run web`. Three levers cut
  the wasm size (release profile, `-C target-feature=+simd128` in `.cargo/config.toml`, `wasm-opt`
  flags in `[package.metadata.wasm-pack.profile.release]`); SIMD raises the browser floor to
  Chrome 91+ / Firefox 89+ / Safari 16.4+. Serve precompressed brotli/gzip sidecars when possible —
  fonts and wasm compress well (first paint roughly 26.7 MB → 14.1 MB). `--features` and
  `--no-default-features` are forwarded through on desktop/web/android.
- **Android**: the entry is `android_main` (android-activity **native-activity**), the artifact is a
  `.so`; the Gradle shell project is generated into `target/android/<crate>/` (a legacy
  `<crate>/android/` directory is preferred and never overwritten). The tool auto-discovers NDK and
  JDK (version-aware, ≥17) and injects the pinned wrapper. Manifest keys: `HuiyuActivity` (a
  NativeActivity subclass carrying dex for SAF result delivery — the JNI symbol name is hardcoded, so
  the class FQN is fixed), `android.app.lib_name` = crate name with `-` → `_`, `abiFilters
  'arm64-v8a'`. `--orientation` and `--permissions` are driven by packaging parameters through
  placeholders and marker comments; `--no-sign` skips auto dev signing on release; `--device <serial>`
  targets a specific device for `run`/`debug`; `--features` / `--no-default-features` / `--cargo` /
  `-- ...` are forwarded to cargo.
- **iOS**: `cargo hygui ios` (or the `cargo hygui-ios` alias) runs the non-Mac type-check stage and
  generates a one-click Mac package under `target/ios-bundle/` by calling the in-repo
  `scripts/ios/build_ios_windows.ps1 -Crate <pkg> -LibName <underscore> [-Dev]`; linking, signing and
  producing `.app`/`.ipa` happen in Xcode on a Mac (see the Chinese manual §10.4). `run`/`debug` reject
  `ios` with a pointer to this flow; `all` deliberately excludes iOS. The current tree has no
  `scripts/ios/` directory — restore it with `git checkout 05bbec4 -- scripts/ios`.

---

## 10. Docs and resources

- Full manual (all attributes, defaults, events, every chapter): [handbook.md](../../../huiyu-gui/documents/zh/handbook.md) (Chinese)
- Runtime switches / environment variables: [environment_variables.md](../../../huiyu-gui/documents/zh/environment_variables.md) (Chinese; every `HYGUI_*` knob with value rules, defaults, read timing and diagrams) — the authoritative detail behind the `HYGUI_*` names mentioned in this guide
- Per-component docs: [`huiyu-gui/documents/`](../../../huiyu-gui/documents) — one file per component with
  overview / demo / Attributes / Events / related components, available in both Chinese
  (`documents/zh/`, index [SUMMARY.md](../../../huiyu-gui/documents/zh/SUMMARY.md)) and English
  (`documents/en/`, index [SUMMARY.md](../../../huiyu-gui/documents/en/SUMMARY.md))
- Custom components: [documents/en/custom_component.md](../../../huiyu-gui/documents/en/custom_component.md) ·
  sample page [custom_component.ui](../../../huiyu-gui-example/assets/ui/ac/custom_component.ui) +
  [custom_component.rs](../../../huiyu-gui-example/src/view/custom_component.rs)
- Example application: `huiyu-gui-example/` (`assets/ui/ac/*.ui` + `src/view/*.rs`)
- Authoritative sources: `widget_trait.rs` (`create_widget`), `event/event.rs` (`EventType`),
  `catalog.rs` (component metadata + gates), `ui/component_registry.rs` (channel A),
  `ui/custom_widget.rs` (channel B)

Baseline already measured on real targets: desktop / Web / Android all run (the iOS platform member
and the `cargo hygui ios` stage are ready once `scripts/ios/` is restored; device and packaging not
verified yet), 79 registered built-in DSL tags, per-platform backend members, and the four-platform
entry macro `app_main!`.
