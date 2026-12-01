# Html

## Overview

The Html component embeds a **system WebView** (a real web page) in the window. It implements the `Widget` trait, can be declared via the `Html` tag in `.ui` files, and occupies a rectangle in the layout; the actual page is positioned by each platform backend, placing a native webview / iframe over that rectangle's physical pixel area.

This framework is **software-rendered** (tiny-skia → softbuffer / wgpu), so [wry](https://docs.rs/wry) cannot draw web pages into our framebuffer. On desktop / iOS it creates a **native child-window webview** layered on top of the window client area; on Web (wasm) it stacks an absolutely positioned `<iframe>` over the fullscreen `<canvas>`.

Features are gated by the `sys-webview` feature (**off by default**):

- **Off**: `platform::webview_available()` returns false, Html degrades to a plain **placeholder background rectangle**, zero desktop regression;
- **On**: the core convenience entry points (`html_upsert` / `html_evaluate` …) drive a real overlay. Core only defines the [`WebviewOps`] abstraction slot; real implementations are injected by each platform backend at startup (same capability-slot pattern as clipboard / file dialogs).

::: warning Inherent limits of the overlay model
The webview is a native layer independent of the software canvas, therefore:

- **Always on top**: cannot be occluded by any HuiYu widget, unaffected by rounded corners / masks ([Mask](mask.md));
- **Follows scroll translation but is not clipped**: inside a [ScrollView](scrollview.md) the page position translates with scrolling in real time, but the native layer cannot be clipped by software; fully off-screen it hides automatically, partially visible it still shows as a full rectangle (overflow is not cut off);
- **Captures its own mouse/keyboard**: pointer / keys over the rectangle are consumed by the page and never enter the framework event chain (so `is_interactive()` is always false).

The first version implements "whole-rectangle overlay": treat the Html widget as an **embedded region that follows scroll translation**. Inside a ScrollView, scrolling automatically updates the overlay position; but the webview cannot be clipped by its parent container — partially off-viewport it still shows the full rectangle.
:::

## Code examples

### Declaring a web page in UI

```qml
# External URL
Html {
    id: "demo_web"
    url: "https://example.com"
    width: match_parent
    height: 0
    weight: 1
    background-color: #f5f5f5
}

# Local html file path (src is an alias of url, matching <iframe src> naming)
Html {
    id: "local_web"
    src: "assets/web/index.html"
    width: match_parent
    height: 0
    weight: 1
}

# Inline HTML (used when url/src are empty; content is usually multi-line markup, not {{}} bound)
Html {
    id: "inline_web"
    html: "<h1>Hello</h1><p>Inline fragment</p>"
    width: 480px
    height: 320px
}
```

> Choose **one** of `url` / `src` (synonyms) or inline `html`: a non-empty `url` (then `src`) wins over the URL/local path, otherwise `html` is used. Updates to the same `id` (handle) go through an **idempotent upsert**.
>
> `src`/`url` accept `http(s)://` links, `file://` paths, or **bare local html file paths** (e.g. `assets/web/index.html`). Bare local paths are resolved by the desktop backend into absolute `file:///` URLs (searching upward from the executable directory), so relative resources (css/js/images) inside the page load correctly with that file's directory as base.

### Driving the overlay by handle at runtime

When a page opens, the framework calls `sync_html_for_view` after building the tree to idempotently upsert the overlay; window resize / DPI changes correct bounds through the same sync. The host view can further drive the overlay **by handle** (= the DSL `id`) via the [`huiyu_gui_core::platform`] convenience entries:

```rust
use huiyu_gui_core::platform;

let window_id = /* target window id, e.g. global_api::get_current_window_id() */;
let handle = "demo_web";

// Run a piece of JS inside the page
platform::html_evaluate(handle, window_id, "document.body.style.background='#ffe9a8';");

// Show / hide the overlay
platform::html_set_visible(handle, window_id, false);
```

Without an injected backend (feature off, or platform without implementation) all of the above are **safe no-ops**, no panic.

A complete runnable example lives in `huiyu-gui-example` at `ac/html.ui` (launcher card "Html web embedding").

## Html Attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| id | webview handle; the platform side uses it to idempotently create / update / destroy the overlay | string | — | `html_<numeric id>` (auto-increment when unset) |
| url | Remote URL or local html file path (when non-empty, takes priority over html). Supports `{{}}` binding | string | — | empty |
| src | Alias of `url` (matching `<iframe src>` / Video naming), same semantics — external link or local html path. Not `{{}}` bound; when `url` is given, `url` wins | string | — | empty |
| html | Inline HTML fragment (used when url/src are empty). Not `{{}}` bound | string | — | empty |
| background-color | Placeholder background: covered by the native layer on success; visible on failure / when the feature is off | color | colour value | `#f5f5f5` |
| visible | Visibility: false hides the webview and skips the placeholder background. Supports `{{}}` binding | bool | true / false | true |
| new-window | Policy for in-page `target="_blank"` / `window.open`: `same` = navigate inside the current overlay; `deny` = ignore entirely (no new window, no navigation); `external` = open in the system default browser | string | same / deny / external | `same` |
| hosts | Comma-separated navigation host whitelist (e.g. `"baidu.com,wenku.baidu.com"`). When non-empty, out-of-whitelist navigation is intercepted via wry's `navigation_handler` (returning false blocks it); empty = unrestricted | string | — | empty |

Geometry attributes (`width` / `height` / `weight` etc.) match other widgets; the layout system resolves them to absolute coordinates, converts to physical pixels and hands them to the platform side.

### Events (`@event: "callback method"`)

The webview native side can **report** several page events back to host DSL callbacks (`#[callback] async fn(&mut self, param: String)`, param being the payload from `event.item_data`). Requires a native backend (desktop / iOS / Android, `sys-webview`); Web is not wired and never triggers:

| Event | When | Callback (String) |
|------|------|------|
| `@load` | Page load started / finished, or creation failed | `"started"` / `"finished"` / `"error"` |
| `@navigate` | Page is about to navigate to a new URL (fires before the `hosts` whitelist check, always reported) | target URL |
| `@titlechange` | Document title changed | new title text |
| `@message` | In-page JS calls `window.ipc.postMessage(msg)` (JS→Rust data bridge) | string payload |
| `@evalresult` | JS evaluation from `html_evaluate_result` finished and returned | JSON string of the result |
| `@historystate` | `html_query_history` finished querying navigation state | `"can_back=true,can_forward=false"` |

```qml
Html {
    id: "demo_web"
    url: "https://example.com"      # On Web this is an iframe; framing-blocked sites (e.g. Baidu) are rejected by CSP — see "Web framing restrictions"
    new-window: "same"
    @load: "on_web_load"          # fn on_web_load(&mut self, state: String)
    @message: "on_web_message"    # fn on_web_message(&mut self, msg: String)
    @evalresult: "on_eval_result" # fn on_eval_result(&mut self, result: String)
}
```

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

## Lifecycle and position sync

- **Create / update**: after view tree build (end of `build_widgets_for_view_sync`), after `update_region` partial refresh, and after `handle_window_resize` (resize / maximize / DPI) rebuild, the framework calls `sync_html_for_view(view_id)`, walking every Html widget registered in that view's registry (including inner Html inside ScrollViews, converted to screen coordinates by current scroll_offset) and idempotently `html_upsert`-ing each one (correcting bounds and visibility).
  During scrolling, `update_html_overlay_for_scroll` updates in real time (no need to wait for a full tree rebuild).
- **Destroy**: on view removal / navigation (`unregister_view`) and orphan-view recycling (`remove_orphan_view`), `close_html_for_view` is called (per-handle `HtmlCommand::Close` → main thread `webviews.remove(..)` → drop → native child window destroyed); on window `CloseRequested` the desktop backend directly runs `self.webviews.retain(|(wid, _), _| *wid != window_id)` **on the main thread** to drop all `WebView`s of that window; the iOS backend does the same main-thread `retain` to prevent leaks.

## Platform capability-slot API (`platform` module)

Core defines the [`WebviewOps`] trait (`Send + Sync`); each platform injects an implementation. Public convenience entries:

| Function | Description |
|------|------|
| `webview_available() -> bool` | Whether a usable backend has been injected |
| `html_upsert(handle, window_id, content, x, y, w, h, new_window, hosts)` | Idempotently create / update the overlay (content is `HtmlContent::Url` or `HtmlContent::Html`; coordinates in logical pixels; `new_window`/`hosts` as in the attribute table) |
| `html_set_bounds(handle, window_id, x, y, w, h)` | Update position/size only |
| `html_set_visible(handle, window_id, visible)` | Show / hide the overlay |
| `html_evaluate(handle, window_id, js)` | Run JS inside the page (write-only, no result returned) |
| `html_evaluate_result(handle, window_id, js)` | Run JS and asynchronously return the result via the `@evalresult` event (`evaluate_script_with_callback`) |
| `html_go_back(handle, window_id)` / `html_go_forward` / `html_reload` | Navigation history: back / forward / reload |
| `html_query_history(handle, window_id)` | Query navigation state (can_go_back/can_go_forward); result returned asynchronously via `@historystate` |
| `html_close(handle, window_id)` | Destroy the overlay |

`wry::WebView` is `!Send` and can only be touched on the thread that created it. Windows' WebView2 additionally **hard-requires the controller be created on the same UI thread as its parent window** (cross-thread `build_as_child` yields a blank child window), so desktop / iOS keep WebView creation and all operations in the **winit main thread**'s `user_event` callback; the parent is the winit `Window` itself (which implements `HasWindowHandle`) — same thread, same parent, legal.

> Historical correction: this component was once moved to a dedicated `huiyu-webview` worker thread on the theory that "`build_as_child`'s internal `wait_with_pump` would re-enter the still-on-stack winit `WndProc` → whole window freezes". Real-device evidence showed **that re-entry assumption was false** (winit's user_event is not re-dispatched by wry's message pump); the actual freeze culprit was different (a `.ui` lexer panic killing the UI thread), and the worker approach produced blank pages due to the cross-thread parent. Reverted to the main-thread model. If a real main-thread build re-entry hang ever reproduces, migrate to the re-entrant tao.

Dispatch is **single-hop (main-thread execution)**: desktop / iOS `DesktopWebview` / `IosWebview` (which contain no WebView themselves, only an `Arc<EventLoopProxy<UserEvent>>`, satisfying `Send + Sync`) package each convenience call into an owned `HtmlCommand` and post it via `event_loop_proxy` as `UserEvent::HtmlOp` (**back to the main thread**); the main thread's `user_event` `HtmlOp` arm calls `apply_html_command(..)` directly: converts logical coordinates to a physical `Rect` by window `scale_factor`, then truly `build_as_child` / `load_url` / `set_bounds` / `evaluate_script` / `remove` on the `WebView` (stored in `DesktopApp::webviews`, keyed by `(window_id, handle)`). On Web, wasm is single-threaded and manipulates the iframe DOM directly, no proxy.

## Host ⇄ page interaction

The Html overlay and the host framework relate as **one-way programmable, two-way clickable**: the host can command the page; the page keeps its own interactions, and only requests like "open a new tab" callback to the host. Two directions:

### Inbound (host Rust → page)

All via `platform` convenience entries, targeting the webview by **handle** (= DSL `id`) + `window_id`; safe no-ops without an injected backend:

| Goal | Entry | Effect on the webview |
|------|------|------|
| Change page / content | `html_upsert(handle, wid, HtmlContent::Url/Html, x, y, w, h)` | Existing → `load_url` / `load_html` (idempotent per handle, no new window) |
| Binding-driven navigation | `url: {{current_page}}` in `.ui`, callback mutates a model field | Binding replay → widget `url` → next `sync_html_for_view` idempotent upsert |
| Run JS | `html_evaluate(handle, wid, js)` | `evaluate_script(js)`: mutate DOM, call page functions, set styles, etc. (write-only) |
| Run JS and get the result | `html_evaluate_result(handle, wid, js)` | `evaluate_script_with_callback(js)`: result returned asynchronously to the host via `@evalresult` |
| Navigation history | `html_go_back` / `html_go_forward` / `html_reload` | `go_back` / `go_forward` / `reload` |
| Query navigation state | `html_query_history(handle, wid)` | `can_go_back()` + `can_go_forward()`, returned via `@historystate` |
| Show / hide | `html_set_visible(handle, wid, bool)` | `set_visible` |
| Move / resize | `html_set_bounds(handle, wid, x, y, w, h)` | `set_bounds` (logical → physical pixels) |
| Destroy | `html_close(handle, wid)` | `remove` → drop → native child window destroyed |

> ℹ️ `html_evaluate` is write-only (no return value); to **read data back** from the page use `html_evaluate_result` (result posted back asynchronously via `@evalresult`), or have the page call `window.ipc.postMessage` which returns via `@message` (see "outbound" below).

Typical host usage (example `huiyu-gui-example/src/view/html.rs`):

```rust
use huiyu_gui_core::platform;
let wid = huiyu_gui_core::common::global_api::get_current_window_id().unwrap();
platform::html_evaluate("demo_web", wid, "document.getElementById('title').textContent='Rewritten by Rust';");
platform::html_set_visible("demo_web", wid, false);
```

### Outbound (page → host)

- **Mouse / keyboard**: pointer and keys over the Html rectangle are **entirely consumed by the page**; the framework receives nothing and no HuiYu widget callback fires (`is_interactive()` is always false). Buttons, forms, `onclick` etc. inside the page work entirely within the page.
- **New-tab requests (`target="_blank"` / `window.open`) → handled per `new-window` policy**: these raise WebView2's `NewWindowRequested`. The single-webview overlay model has no separate new window; unhandled, wry swallows the request and links appear dead (most links on the Baidu homepage behave this way; only same-tab submits like the search button work). A `new_window_req_handler` is registered: with `new-window: "same"` (default) it `Deny`s the original request and posts `HtmlCommand::Navigate` through the event loop, loading that URL **inside the current webview** (degrades to same-window navigation); `new-window: "deny"` swallows it entirely; `new-window: "external"` opens the URL in the system default browser (desktop `cmd /C start` / `open` / `xdg-open`; iOS logs only).
- **JS → Rust data bridge (`@message`): wired.** Desktop / iOS backends attach `with_ipc_handler` on `WebViewBuilder` (wry injects `window.ipc` into the page). In-page `window.ipc.postMessage(msg)` posts back through `event_loop_proxy` as `UserEvent::HtmlEvent`; the main thread dispatches the DSL `@message` callback by handle.
- **Page event reporting (`@load` / `@navigate` / `@titlechange` / `@evalresult`)**: the backend attaches `with_on_page_load_handler` / `with_navigation_handler` (doubling as the `hosts` whitelist) / `with_document_title_changed_handler`, plus the `evaluate_script_with_callback` result callback; all post `UserEvent::HtmlEvent(HtmlEventMsg)` via `event_loop_proxy`; the main thread's `user_event` arm calls `WidgetFactory::dispatch_html_event(window_id, handle, kind)`: resolves `view_id` from `window_id`, locates the widget's numeric id in the top-level registry by `handle`, assembles an `Event` (payload written to both `item_data` and `value`) and dispatches to the matching `@event` callback.

> ⚠ **Web does not report events**: Web manipulates the iframe DOM directly (no wry event callbacks); the event channel works only on native ends (desktop / iOS / Android, `sys-webview`). On Web, `target=_blank` naturally opens a browser tab via the iframe sandbox's `allow-popups`, unlike the desktop same-window interception.
>
> Android's event channel mirrors desktop: the Java bridge `HuiyuWebview` calls `nEvent(key, kind, payload)` inside `WebViewClient` / `WebChromeClient` callbacks; `platform-android/src/webview.rs` exports the symbol, posts `UserEvent::HtmlEvent`, and flows through the same `dispatch_html_event`.

### Interaction capability matrix

| Direction | Capability | Status |
|------|------|:---:|
| Host → page | Change content/page, run JS, show/hide, move/resize, history (back/forward/reload), query history state, destroy | ✅ |
| Host → page | Run JS **and get the result** (`html_evaluate_result` → `@evalresult`) | ✅ |
| Layout → page | Overlay follows ScrollView scrolling (auto-hide when fully off-screen; not clipable) | ✅ |
| Page → host | New-tab links (`target=_blank`/`window.open`) intercepted per `new-window` policy (same / deny / external) | ✅ |
| Page → host | `@load`/`@navigate`/`@titlechange`/`@message`/`@historystate` reported to DSL callbacks | ✅ (desktop/iOS/Android) |
| Page → host | `window.ipc.postMessage` JS→Rust data bridge (`@message`) | ✅ (desktop/iOS/Android) |
| Page → host | Page mouse/keyboard interaction | Consumed by the page; no framework callbacks |

## Web framing restrictions (CSP / X-Frame-Options)

On Web (wasm) the Html widget becomes an `<iframe>`, so **the target site's anti-framing policy applies**:

- If the site responds with `X-Frame-Options: DENY` / `SAMEORIGIN`, or a `Content-Security-Policy: frame-ancestors …` whitelist (e.g. `https://www.baidu.com` allows only `'self'` and its own properties like `https://chat.baidu.com`), the browser **refuses to render**; the console reports `Framing 'https://www.baidu.com/' violates the following Content Security Policy directive: "frame-ancestors …"`. This is a **site-side security policy the framework cannot bypass**: use a framable URL (e.g. `https://example.com`) or run a server-side proxy that rewrites the headers.
- Desktop / iOS (wry child webview) and Android (`android.webkit.WebView`) are **native WebViews, not iframes**, unconstrained by that policy — the same `.ui` can display on native a site that Web refuses.
- Frame rejection is **not reliably detectable** on Web (a cross-origin iframe on an error page still fires `load`, and the content is unreadable), so there is no "load failed" event or placeholder; when the Html area is blank, check the console for the above error first.

The sandbox switches with content form (`desired_sandbox` in [`web_platform.rs`](../../../huiyu-gui-platform-web/src/web_platform.rs)): `url` content gets `allow-scripts allow-same-origin allow-forms allow-popups` (third-party sites need their own cookies / storage); `html` (`srcdoc`) content **omits `allow-same-origin`** — a srcdoc document's origin inherits the host page, and with both scripts and same-origin enabled the embedded script could read/write host DOM / cookies and remove its own sandbox (equivalent to no sandbox; Chrome warns), so it is tightened by least privilege.

> ℹ️ With `url` content, Chrome's console still prints `An iframe which has both allow-scripts and allow-same-origin … can escape its sandboxing` — the inevitable cost of keeping third-party cookies / storage working, and cross-origin pages do not have that escape path, so it is expected; `html` (srcdoc) content no longer has this combination and will not warn.

## Platform support matrix

| Platform | Backend | Really embedded? | Notes |
|------|------|:------:|------|
| Desktop (Windows / macOS / Linux-X11) | wry child webview | ✅ | Active with `sys-webview`; logical pixels converted to physical via window `scale_factor` |
| Web (wasm32) | Absolutely positioned `<iframe>` | ✅ | No feature needed; `url`→`src`, `html`→`srcdoc`; the canvas is fullscreen `fixed`, so logical coordinates are viewport CSS coordinates. ⚠ Subject to the target site's `X-Frame-Options` / CSP `frame-ancestors` (see previous section) |
| iOS | wry (WKWebView) | ⚠ | Mirrors desktop; active with `sys-webview`. wry's native child-window / bounds abilities are weaker on iOS; if the device doesn't support it, a warn is logged and it degrades to the placeholder block |
| Android | JNI direct `android.webkit.WebView` | ✅ | Active with `sys-webview`; the Java bridge `HuiyuWebview` (kept in sync in the shell template + example) attaches the WebView to the NativeActivity window's content parent (`android.R.id.content`), with a SurfaceView hole guaranteeing it sits above the software canvas; logical pixels converted via window `scale_factor` become the FrameLayout's size/margins. Requires `INTERNET` in the manifest |

::: warning Android notes
Android does not use wry (its Android backend requires `AppCompatActivity` with single-Activity single-WebView, conflicting with NativeActivity + software canvas + multi-handle overlays); instead it JNI-embeds the framework's own `android.webkit.WebView` with the same overlay semantics as desktop (always on top, positioned by rectangle, self-captures touches), subject to the overlay limits at the top of this chapter. Three implementation constraints:

1. **The bridge class must be loaded via ClassLoader**: JNI calls run on the winit event-loop thread (android_native_app_glue's native thread) where `FindClass` only sees the boot classloader and cannot find `HuiyuWebview` in the app dex; so Rust fetches the Activity's `ClassLoader.loadClass` first, then calls the static bridge method — **and the bridge class is not the Activity class** (misusing `GetObjectClass(activity)` yields `HuiyuActivity` and `NoSuchMethodError` on every call, visible as the Html area stuck on the placeholder background = blank screen).
2. **Local path support is weaker than desktop**: only absolute `file:///` paths (relative paths can't be resolved; Rust warns and passes them through as-is); plaintext `http://` is limited by the system's `usesCleartextTraffic` (blocked by default when targetSdk ≥ 28); use `https` for external links.
3. **Device acceptance**: see the Roadmap (Android native WebView embedding).
:::

## See also

- [Surface](surface.md)
- [Canvas](canvas.md)
- [Video](video.md)
