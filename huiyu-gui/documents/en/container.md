# Container: Layout Containers

## Overview

Layout containers organize how components are arranged on a page. Huiyu GUI provides seven container types — `Window` (root container), `Layout` / `HLayout` / `VLayout` (linear flow; `Layout` has a switchable direction), `BoxLayout` / `FrameLayout` (stacking), `StackLayout` (stacking, rendering only the current page), and `GridLayout` (grid) — combined with the [ScrollView](scrollview.md) to build complete pages.

## Code Demo

### Window (Root Container)

The app's top-level container; it can hold layouts, components, and overlay-type components (`Popup` / `Dialog` are placed under `Window` and do not shift with scrolling).

```qml
Window {
    title: "Huiyu GUI Demo"
    width: 1000px
    height: 800px
    # ... children
}
```

#### Borderless Window (`borderless`)

Declaring `borderless: true` on the Window root (alias `frameless`, equivalent to `decorations: false`) removes the system title bar and border decorations **at window creation time**. After going borderless, moving and closing the window require a self-drawn title bar plus API calls:

```qml
Window {
    title: "无边框窗口"
    borderless: true            # alias frameless; equivalent to decorations: false
    width: 720px
    height: 460px

    BoxLayout {                 # self-drawn title bar: content layer + drag-capture layer stacked
        width: match_parent
        height: 48px
        HLayout {
            width: match_parent height: match_parent
            Label { text: "按住此条可拖动" width: 0 weight: 1 }
            Button { text: "✕" @click: "on_close_click" }
        }
        MouseArea {             # covers only the left part of the title bar, avoiding the ✕ button
            width: 420px height: 48px
            @mousedown: "on_titlebar_mousedown"
        }
    }
}
```

```rust
#[callback] async fn on_close_click(&mut self) {
    Application::close_current_window();  // destroys the window on the main thread; closing the last window exits the app
}
#[callback] async fn on_titlebar_mousedown(&mut self, _event: &Event) {
    Application::drag_current_window();   // system-level drag (works on Windows/macOS/X11)
}
```

Window operation APIs (`Application` associated functions; callable from any thread, internally re-posted to the winit main thread):

| API | Description |
|------|------|
| `close_window(window_id)` | Closes the window with the given ID; on desktop it runs the same destroy path as clicking the system close button, on the main thread |
| `close_current_window() -> bool` | Closes the currently active window (focused window first, falling back to the first window) |
| `drag_window(window_id)` | Starts a system-level drag on the given window; requires a mouse-pressed context |
| `drag_current_window() -> bool` | Drags the currently active window; pairs with `@mousedown` on a borderless self-drawn title bar |
| `set_window_icon(window_id, path)` | Replaces the title-bar / taskbar icon of the given window at runtime (`path` is an asset path; empty or failed load clears it back to default) |
| `set_current_window_icon(path) -> bool` | Replaces the icon of the currently active window |
| `set_default_window_icon(path)` | Sets the **global default icon** (usually called once in `configure`): every window created afterwards without a DSL `icon` reuses it; windows with `icon` keep their own |
| `get_default_window_icon() -> String` | Reads the current global default icon path; empty string means unset (via `global_api`) |

> 💡 The icon can also be declared **declaratively**: `Window { icon: "asset path" }` applies at window creation (replaces the default taskbar icon on Windows). `icon` is decoded to RGBA8 via `asset_image::load_rgba`, supporting PNG/JPG etc.; an empty path or decode failure keeps the system default icon without affecting window creation. Runtime replacement only takes effect on desktop (Web/Android have no system taskbar icon concept; silently ignored).


> ⚠ Borderless is a system window decoration and **only applies at window creation**: it requires `navigate_to_view` with a `Window`-root view to open a new window; in-place navigation (`navigate_to_view_in_place`) reuses the old window, so the border config is not applied. See the demo app `ac/borderless_window` ("Borderless Window" card in the launch center). **Android single window**: `Window`-root navigation also does in-place replacement (no new window), and Android has no system window decoration concept at all — `borderless` does not apply (the UI is always a fullscreen Activity).

#### Window Level and Display Form (`window-level` / `display-mode`)

Both attributes describe the window's shape **at creation time** (like `borderless`, applied only at the moment the window is created; in-place navigation reusing the old window makes them ineffective). Values are case-insensitive and accept underscores/hyphens (normalized internally to lowercase kebab); illegal values only warn and fall back to `normal`, never interrupting window creation.

```qml
Window {
    title: "置顶居中小窗"
    width: 480px
    height: 320px
    window-level: always-on-top    # level: normal / always-on-top / always-on-bottom
    display-mode: centered         # display: normal / centered / maximized / fullscreen / minimized
}
```

| Attribute | Value | Description |
|------|------|------|
| `window-level` | `normal` (default) | Normal level, raises/lowers with focus. |
| | `always-on-top` | Always on top (equivalent to the old boolean `always-on-top: true`). |
| | `always-on-bottom` | Always at the bottom. |
| `display-mode` | `normal` (default) | Regular window; position determined by `x`/`y` (system default placement if unset). |
| | `centered` | Centers the window within the **work area** (taskbar excluded, not the whole screen). After creation it reads the **outer frame** size (`outer_size()`) + the work area of the monitor under the cursor and corrects once via `set_outer_position` (applied while `with_visible(false)` ⇒ no placement flicker); on non-Windows / when the work area is unavailable, falls back to the monitor's full-screen rect approximation (taskbar not excluded). When declared together with `x`/`y`, **`centered` wins** (pre-creation explicit coordinates are overridden by post-creation correction). |
| | `maximized` | Maximized at creation (equivalent to the old boolean `maximized: true`). |
| | `fullscreen` | Fullscreen at creation (equivalent to the old boolean `fullscreen: true`, using the Borderless exclusive display mode). |
| | `minimized` | Minimized immediately after creation (a supplementary `set_minimized` after becoming visible). |

> Zero regression: both attributes are **new**; at default `normal` behavior is unchanged. The old standalone booleans `always-on-top` / `maximized` / `fullscreen` still work as before — with `window-level: normal` the level is backed by the `always-on-top` boolean, and with `display-mode: normal` the `maximized`/`fullscreen` booleans OR together; the two do not conflict.
>
> Platform boundaries: `window-level` / `display-mode` rely on winit's multi-window and level capabilities. **Desktop / iOS** fully support them; **Android** is a single-window Activity — `window-level` and `centered`/`minimized` have no system semantics and silently degrade (`fullscreen` still maps to a fullscreen Activity); **Web** is controlled by the browser — everything is a no-op (no errors). winit 0.30.13's `WindowLevel` has only `AlwaysOnBottom / Normal / AlwaysOnTop` — **no `floating` or custom numeric tiers**; writing `floating` or other unsupported values warns and falls back to `normal`.

#### Full-Screen Background Color (`background-color`)

`Window`'s `background-color` determines the **renderer clear color** — i.e. what color fills "pixels not covered by any component background this frame": transparent padding rings of a `match_parent` root container that draws nothing, leftover areas of a `wrap_content` root not filling the window, and newly exposed strips during maximize/drag-resize animations are all governed by it.

```qml
Window {
    title: "登录"
    width: 400px
    height: 300px
    background-color: #1e5eb8     # bare or quoted both fine; 3-digit shorthand expanded by the lexer (#1e5 → #11ee55)
}
```

Value contract (consistent with the repo's single color implementation `ui::builder::parse_color`):

| Form | Result |
|------|------|
| `#rrggbb` / `#rrggbbaa` | Clear with that color |
| Built-in English color names (`red` / `blue` / `gray` / `transparent` …, case-insensitive) | Clear with that color |
| **Unset** | Falls back to the current theme's `background_color` (old behavior, bit-for-bit unchanged) |
| Malformed, or `rgb(...)` / `linear-gradient(...)` | One deduplicated `warn` + fall back to theme background |

> ⚠ Three boundaries — do not guess by CSS intuition:
> - **The clear color must be a solid color**: gradients work in component backgrounds but not here — the clear is a numeric fill with no shader path.
>   A gradient value will not crash, but it warns and falls back to the theme color (one warning per identical message, same convention as image-path warnings).
> - **Outermost container declarations still win**: this attribute only covers "when not covered by anything". If the outermost `BoxLayout` / `VLayout` that fills the window (`match_parent`) declares its own `background-color`, what you see is the container color, not this.
>   The existing fact "the full-window background can also be painted on the outermost container" still holds; this attribute completes the other half: "no more black exposed when not filling".
> - **Alpha matters only for `transparent: true` windows**: non-transparent windows are composited opaquely by the OS; `#1e5eb800` and `#1e5eb8` look identical.

> Lifecycle: this attribute is parsed once during **window-assembly** (`WindowAttr::from_window_config`); at runtime each frame does only a single numeric branch, no repeated string parsing. Like `borderless` / `window-level`, it is a "window-creation-time" attribute — `navigate_to_view_in_place` reuses the old window and swaps content ⇒ the background does not change; to change it, open a new window with a `Window`-root view.
> In contrast, windows **without** this attribute re-read the theme color on every full draw and keep following runtime theme switches (light/dark/rose); windows with it do not follow the theme — which is exactly the intent of "pinning the whole background" (login / onboarding / fullscreen image pages).

> 🧪 Standing gates: `window::window::tests`' `dsl_window_background_color_reaches_clear_color` (both quoting forms +
> the underscore alias all flow to the clear color), `absent_background_color_keeps_theme_fallback` (undeclared must not invent a background),
> `clear_color_parsing_edges` (empty string / color names / 8-digit hex / gradient / illegal values, and asserts the warning dedup set registers only illegal values).

#### Persistent-Layer Switch (`persistent-layer`)

Once the persistent navigation layer (Rail) is registered, **the default overlay scope is "all windows × all screens"**: as soon as this `.ui` is loaded as a content screen, that top bar materializes and the content insets by one strip height along the docking axis. Dialog-type pages that do not want it previously had to list their names verbatim into the app-side process-level blacklist (a missing name produced no warning at all) — this attribute hands that statement back to **the page itself**.

```qml
Window {
    title: "新建心电记录"
    persistent-layer: none      # this page, as a content screen, overlays no persistent layer (dialog windows no longer grow a top bar)
    width: 520px
    height: 400px
}
```

| Value | Meaning |
|------|------|
| `none` (synonyms: `off` / `false`) | This screen **does not overlay** the persistent layer; content is positioned to the full window, fills it, and yields nothing |
| `all` (synonyms: `on` / `true`) | This screen **forces the overlay**, overriding the app-side list's exclusion for it |
| `auto` / `default` / **unset** | Undeclared ⇒ fully runtime-gated; behavior bit-for-bit identical to before the change (zero-regression contract) |
| `dialog: true` | **Alias** of `persistent-layer: none`; expresses only "no persistent layer" and does **not** change system borders / bottom-most / modal behavior (for window-level modal write `modal: true`, see next section) |

Priority short-circuit chain of four layers (evaluated in order by `ui::persistent_layer::is_retained_for`; first match wins; four layers as of the referenced change):

1. **Runtime per-page visibility** (`global_api::set_persistent_visible(window, view_id, visible).await`,
   plus the DSL binding `rail-visible` in the next section) — the only "instantly effective" layer, overriding the three below;
2. **Window-level** (explicit runtime registration by window_id, `set_persistent_retained_for_window` etc.) — most specific, overriding the two below;
3. **Screen-level DSL declaration** (this section, `persistent-layer`) — deliberately overrides the process-level list: "this page wants no top bar" is the page's own statement, more specific than an app-side verbatim blacklist;
4. **Process-level list** (`retain_persistent_on` / `exclude_persistent_on`, default "overlay everything").

> ⚠ Three boundaries:
> - **Only participates when "this `.ui` is the content screen"**. Writing it inside the rail's own `.ui` (e.g. `assets/ui/rail.ui`) does not make the rail disappear — that `.ui` is the persistent layer itself; gating looks up the content screen's name.
> - **Multiple `Window` roots in the same `.ui`** take the **last explicit declaration**; roots without the switch do not erase a written one. With no explicit declaration anywhere in the content ⇒ the old entry is removed, so "delete the `persistent-layer` line + hot reload" returns to the default fallback chain.
> - **The declaration reports at parse time, not window-creation time**: the registration point is `ui::parse_cache::parse_layout_cached` (both the parse and cache-hit branches report), so there are zero per-platform changes and dialog windows newly created by `navigate_to_view` take effect automatically; the trade-off is that the key is the content `.ui` name, not the window_id (for the contract comparison see
>   [Application §2.2 Page-Declared Persistent-Layer Switch](application.md)).

> Business migration: once the line exists in the `.ui`, the app-assembly list entry `exclude_persistent_on(&["ui/apply_case", …])` can be deleted
> (the list still exists, it is just no longer the only exit). The list itself remains **process-level, verbatim matched by `.ui` name** (without the `.ui` suffix);
> extra or missing entries never error.

> 🧪 Standing gates: `huiyu-gui-ui`'s `tree::locate::tests::window_config_parses_persistent_layer_switch`
> (tri-state + aliases + illegal-value fallback + no perturbation of other window attributes); `huiyu-gui-core`'s
> `ui::persistent_layer::tests::dsl_persistent_layer_switch_beats_process_list`
> (DSL beats the process-level white/blacklist, window-level still beats DSL, deleting the line removes it, the cache-hit branch also reports, empty screen names are not stored).

#### Persistent-Layer Visibility Binding (`rail-visible`)

The switch in the previous section is **static**: declared once, fixed at window-assembly. But criteria like "show the rail only when there is data" / "yield the top bar only when the table has rows" are known only at **runtime** — previously you hand-wrote
[`set_persistent_visible`](application.md) in callbacks, repeating the inversion logic on every page, with criteria scattered on the Rust side. This attribute hands the same visibility gate to the `.ui` as a **binding**, with values from the model:

```qml
Window {
    title: "心电列表"
    width: 1280
    height: 800
    rail-visible: {{table_items}}        # overlay the persistent layer only when there are rows (row Vec judged by row count)
    # equivalent: rail-visible: {{table_items > 0}}
    # or bind a scalar field: rail-visible: {{has_data}}
}
```

| Attribute | Type | Description |
|--------|------|------|
| `rail-visible` | **Binding** | Accepts only `{{expression}}` / backtick templates; boolean literals or double-quoted strings ⇒ deduplicated `warn` then treated as **undeclared** |
| `rail_visible` / `persistent-layer-visible` / `persistent_layer_visible` | same | Three aliases, matching the framework's existing hyphen/underscore dual-spelling convention |

Effect chain (**one shared landing path**, not a fifth gating layer):

1. The declaration reports at parse time into `DSL_RAIL_BINDING` (same reporting moment and boundaries as `persistent-layer`);
2. **The inset re-layout on every navigation / resize** and **the end of every callback round** each re-evaluate once;
3. Only a **value flip** lands a runtime visibility override and runs "inset re-layout + full redraw"; same-value evaluations return idempotently, no redundant rebuilds;
4. Judgment reads **layer 1** of the four-layer short-circuit above (`RUNTIME_VISIBILITY`), so manual collapse and binding-driven control can coexist (last writer wins).

The truth criterion shares the expression's `truth` gradation (boolean as-is ⇒ numeric `!= 0` ⇒ text `true`/`false` ⇒ other non-empty text true).
The "numeric-convertible ⇒ judge numerically" tier is exactly why `{{rows}}` judges false on an **empty table** — without it, a row count of `"0"` would be "non-empty text = true" and materialize a phantom persistent layer.

> ⚠ Four boundaries — do not guess by feel:
> - **`Vec` fields work here, but nowhere else**. The derive macro's `get_field` always returns `None` for `Vec<T>` (expressions produce scalar text only, see [Binding Expression §8](binding_expression.md)); this attribute additionally takes a `View::collection_row_count` bypass (the macro-generated `__hyui_collection_len`) to read by **row count**. **This bypass currently serves only persistent-layer visibility**; ordinary attribute bindings like `text: {{rows}}` still treat `Vec` as unbindable — do not extrapolate.
> - **Evaluation failure ⇒ freeze the gate** (stricter than binding replay): a syntax error, or a field name that is neither scalar-readable nor in the collection registry ⇒ keep the previous visibility state and warn once (deduplicated), **never** collapse the rail as if the value were an empty string. A mistyped field name must not cost "a navigation bar mysteriously disappearing".
> - **Deleting the line + hot reload hands the three-layer strategy back**: when the binding entry is removed, that page's runtime overrides across all windows are reclaimed too (the static declaration never writes that table; without this step the rail would stay stuck at the last evaluated visibility forever).
> - Only participates when "this `.ui` is the content screen"; multiple `Window` roots in one `.ui` take the **last explicit declaration** (same contract as the switch).

> 🧪 Standing gates: `huiyu-gui-ui`'s `tree::locate::tests::window_config_parses_rail_visible_binding`
> (normalized form + aliases + illegal values + orthogonality with the switch), `tree::interp::tests::truth_of_text_shares_the_expression_gradation`
> (truth gradation); `huiyu-gui-core`'s `ui::persistent_layer::tests::rail_visible_binding_declaration_roundtrip_reclaims_runtime_override`
> (report / remove / reclaim), `ui::widget_factory::rail_visible_tests` (flip-driven, both spellings judged alike, failure freezes, undeclared has zero involvement).

#### Window-Level Modal (`modal` / `owner`)

The `Window` root now supports **window-level modality**: when this view is opened as a new top-level window, **the originating window's (parent's) input is blocked**
(mouse / keyboard / wheel / IME all swallowed; rendering continues, not grayed out) until this window closes; other independent top-level windows are unaffected.

```qml
Window {
    title: "新建心电记录"
    width: 520px
    height: 400px
    modal: true                 # blocks parent input while this window is alive
    # owner: "ui/ecg_list"      # optional: name the parent view (its window is looked up by ui_name)
    persistent-layer: none      # popup windows skip the persistent nav rail (orthogonal to modal; two separate things)
}
```

| Attribute | Type | Default | Description |
|------|------|------|------|
| `modal` | boolean | `false` | Read only from the **root** `Window` (a `Window` inside a nested fragment does not count); writing the string `modal: "true"` has no effect |
| `owner` | string | unset | Parent view `ui_name`; unset / blank / lookup miss ⇒ falls back to the window active **at the moment navigation was initiated** (a lookup miss warns) |

The equivalent imperative entry is `global_api::open_modal_view(ui_name)` (when both exist, **the API wins**); the child reports its result and closes via
`global_api::close_modal_view_with_result(value)`, and the parent view's `on_modal_result` receives `event.text()` = result string and `event.item_data` = child view `ui_name`. Closing via the ✕ button also throws back (with an empty result string).

> ⚠ **Only holds for genuinely new windows**: in-place navigation (`navigate_to_view_in_place`), Android's single window, and Web's new tab all have no parent window to block ⇒ the declaration is ignored with one deduplicated warning by `ui_name`. For these scenarios use the in-page
> [`Dialog { modal: true }`](dialog.md) (for the choice comparison see that doc's "two levels of modality").
> Interception happens at the **framework input chain** level, not as a system-level `EnableWindow` / GTK modal hint; the parent title bar's system buttons are unrestricted.
> For the full contract, payload table, and gate test names see [Application §3.1 Window-Level Modal](application.md).

### Layout / HLayout / VLayout (Linear Layouts)

`Layout` is the linear container whose direction is switchable via `direction` (`vertical` by default,
equivalent to `VLayout`; `horizontal` equivalent to `HLayout`). Switch it at runtime with
`global_api::set_layout_direction(id, dir)` or the `direction: {{expr}}` binding; `HLayout` / `VLayout`
have a fixed direction and are unchanged. All three share one direction decision and the same layout
rules — see [layout.md §0](layout.md#0-layout-one-container-two-directions).

```qml
HLayout {                 # horizontal; VLayout is vertical; Layout follows direction
    width: match_parent
    height: wrap_content
    space: 8px
    Button { text: "A" width: 100px }
    Button { text: "B" weight: 1 }   # fills the remaining horizontal space
}
```

- `HLayout`: children laid out left to right; `VLayout`: top to bottom.
- `space`: gap between children (participates in layout offset calculations).
- `weight`: distributes remaining space among siblings proportionally (`N / ΣN`, identical on both axes). The horizontal idiom is
  `width: 0` + `weight: N`; since the referenced change this combination is **bit-for-bit identical** to the vertical `height: 0` + `weight: N`:
  three columns with `weight: 25 / 50 / 25` receive 25% / 50% / 25% of the row width. Before the change, the horizontal formula did not multiply by the child's own
  `weight` (only divided by `ΣN`), so the same declaration gave each column 1% of the row width — neither equal nor proportional.
  `width: 0` children **without** a `weight` attribute still use the old equal-split formula (zero-regression guard), but that amounts to
  "declaring a 0 width" — either add `weight` or give a real width.
- `justify-content`: how **main-axis** leftover space is distributed (`space` only governs adjacent gaps, not end padding). Values:
  `start` / `end` / `center` / `space-between` / `space-around` / `space-evenly` (default `start`
  = historical behavior). Horizontal shifts the whole subtree left→right; vertical top→bottom.

```qml
VLayout {
    width: 200px
    height: 400px
    justify-content: "space-between"   # hyphenated values may be bare; `|`-combined values (like gravity) also work bare
    Label { text: "置顶" width: 200px height: 100px }
    Label { text: "居中" width: 200px height: 100px }
    Label { text: "置底" width: 200px height: 100px }
}
```

> ⚠ Three boundaries — do not guess by feel:
> - **Mutually exclusive with `weight`**: when a `weight` child exists along the main axis, the leftover is fully consumed by weights and `justify-content` no longer distributes.
>   They are two uses of the same space; do not mix them.
> - **The container must be fixed-size**: in a `wrap_content` container, available ≈ used, leftover = 0, and any value degrades to `start`.
>   When content overflows the container (negative leftover) it clamps to 0 and never pushes children back into overlap.
> - **Self-drawn containers consume it too**: `Tab` page templates, `Dialog` / `Drawer` / `FloatLayout` content areas,
>   `Splitter` panel content, `List` / `Tree` / `Table` row templates, and `ScrollView` content templates are all wired to the same outlet in
>   `locate.rs`, with formulas bit-identical to top-level containers. The only three non-consumers, all listed in the "N/A list" below:
>   `Table`'s column cell templates, `ScrollView`'s inner `GridLayout` / `PathLayout` tiers, and `Splitter`'s **panel itself** ratio allocation.

#### Line Wrapping with flex-wrap

`HLayout` / `VLayout` are **single-line** by default (one horizontal row / one vertical column), overflowing even when children do not fit. With `flex-wrap: true`,
children that no longer fit along the main axis **start a new line** (visually a new column inside `VLayout`). Gaps between adjacent items within a line are still governed by `space`;
gaps between lines are governed by `line-spacing` (falling back to `space`/`gap` if unset; 0 if neither is set).

```qml
HLayout {
    width: 400px
    height: wrap_content     # cross-axis wrap_content ⇒ box height expands with line count (see below)
    flex-wrap: true
    space: 10px              # gap between two items in a line
    # line-spacing: 20px     # gap between lines; falls back to space if unset
    Label { width: 100px height: 40px }   # line 1 (0,0)
    Label { width: 100px height: 40px }   #       (110,0)
    Label { width: 100px height: 40px }   #       (220,0)
    Label { width: 100px height: 40px }   # line 2 (0,50)
    Label { width: 100px height: 40px }   #       (110,50)
}
```

At 400 wide, three 100px items plus two 10px gaps = 320; the fourth (330+100 > 400) does not fit ⇒ wrap; line 2's y = line height 40 + inter-line `space` 10 = 50;
container `wrap_content` height = 40 + 10 + 40 = **90**. This ruler and `locate.rs`'s golden test
`flex_wrap_rows_line_offsets_and_wrap_content_height_agree` are **the same problem**.

- **Wrapping and size estimation share one source** (the root cause of this change): once `flex-wrap` is active, the placement loop and the `wrap_content` size estimation must share the same line-break formula (`flow_wrap_plan`), otherwise "the box height counts 2 lines while content lays out 3" — the box is shorter than content and extra rows overflow onto the next sibling. Hence the container's **cross-axis** `wrap_content` size expands automatically with line count (column count for `VLayout`).
- **`justify-content` applies per line** (CSS semantics): each line distributes with **its own** leftover; item order restarts at 0 per line, not per container.
- **A single oversized item is never split**: a line with only one item keeps it whole no matter how wide (CSS `min-content` semantics).

Under four conditions `flex-wrap` **silently falls back to single-line** (no error, no wrap); watch for:
1. `flex-wrap: true` not written (default ⇒ bit-for-bit identical to before);
2. Fewer than 2 visible flow-positioned children;
3. Container **main axis** unbounded (`width` for horizontal / `height` for vertical is `wrap_content` or unset ⇒ no "doesn't fit" reference frame);
4. Any child uses `weight` or `match_parent` on either axis (v1 judges mutual exclusion for the whole container, no per-line secondary weight pool).

> Wrapping is consumed only by the flow branch of `HLayout` / `VLayout`; on `BoxLayout` (stacking has no main axis) / `GridLayout` (equal cells) it is unrecognized and ineffective. `flex-wrap` / `line-spacing` are consumed generically by `locate.rs`, and like `justify-content` are **not** in
> catalog `ATTRS` / `UNIVERSAL_ATTRS` (per the G3 precedent: gate ③ only scans the factory, and gate ⑭'s whitelist not containing them does not turn red).

> 🧪 The numbers are pinned by five standing golden tests in `locate.rs`: `flex_wrap_rows_line_offsets_and_wrap_content_height_agree`
> (joint assertion of line count + per-line y + `wrap_content` height), `flex_wrap_degrades_to_single_row_on_every_conflict`
> (one case per degradation), `flex_wrap_line_spacing_is_independent_and_justify_is_per_line` (`line-spacing` independent,
> per-line distribution), `flex_wrap_in_vlayout_flows_into_columns` (vertical flow splits columns; `wrap_content` width expands with column count),
> `flow_wrap_plan_keeps_oversized_item_on_its_own_line` (oversized items not split).

### gravity / align (Two-Axis Alignment Shorthand)

`gravity` and `align` are synonyms (`gravity` recommended); one line sets both `h-align` + `v-align`, without introducing a third alignment semantics.

| Form | Equivalent | Description |
|------|--------|------|
| `gravity: center` | `h-align: center` + `v-align: center` | Both axes set |
| `gravity: bottom` | Only `v-align: bottom` | **Vertical axis only**; the horizontal axis keeps falling back to the container default (never drags the other axis back to left) |
| `gravity: center_horizontal` | Only `h-align: center` | The hyphenated `center-horizontal` is equally valid |
| `gravity: "left\|bottom"` or bare `gravity: left\|bottom` | `h-align: left` + `v-align: bottom` | Bare form is now allowed: `\|`-combined values **work both bare and quoted** (the lexer's `PipeIdent` recognizes the bare form as one token, same shape as the quoted form). When bare, **no spaces** may surround `\|`; for spaces use the quoted form (see "FAQ") |

Fallback priority (judged per axis independently): **child's explicit `h-align`/`v-align` > child's `gravity` > container's explicit `h-align`/`v-align` > container's `gravity` > `left` / `top`**.
The vocabulary is `left` / `right` / `top` / `bottom` / `center` / `center_horizontal` / `center_vertical`;
unrecognizable words fall back level by level as "axis undeclared"; no guessing.

The same fallback chain and vocabulary apply to **self-drawn containers**: row templates of `List` / `Tree` / `Table`, `Tab` page templates,
`Dialog` / `Drawer` / `FloatLayout` content areas, `Splitter` panel content, and `ScrollView` content templates all call the same lookup outlet and formula in `locate.rs`; container-side code never keeps a second vocabulary. Only three exceptions where cross-axis semantics do not exist at all — see the "N/A list" below.

> 🧪 **On-site verification**: Showcase center → "Component Examples" (`ac/all_components`) → "Distribution & Alignment justify/gravity" category; the snippet is
> `huiyu-gui-example/assets/ui/ac/ac_layout_justify.ui`. The upper half puts the six `justify-content` values on **one ruler**
> (each row: a 400px container + three 100px children, no `space` ⇒ leftover constant 100px — the same problem as `locate.rs`'s headless golden tests),
> with on-device adjacent-gap readings `100 / 100 / 100 / 150 / 133.333 / 125` and leading gaps `0 / 100 / 50 / 0 / 16.667 / 25`;
> the lower half demonstrates each shorthand form and the per-axis fallback chain with six 200×40 `BoxLayout` hosts. Reading scripts:
> `scripts/m29_g1c_log.ps1` (takes `Label::render`'s layout box, precise decimals) and `scripts/m29_g1c_census.ps1`
> (pixel census, covering host absolute boxes absent from logs); both are historical scripts not present in the repo.


### BoxLayout (Stacking Layout)

`BoxLayout` is a **stacking** container, not a linear flow: all non-overlay children occupy the same usable area, each positioned by `h-align` / `v-align` (container-level values act as defaults, overridable per child; or both axes via one `gravity` line), painted in `.ui` declaration order, **later declarations on top**. It does **not** consume `space` / `weight` / `justify-content` and does not advance by rows/columns.

```qml
BoxLayout {
    width: match_parent
    height: 200px
    h-align: center          # container-level default; children may override
    v-align: center

    Image { src: "assets/image/b.png" width: 120px height: 90px }
    Label { text: "居中叠放" font-size: 16px }   # drawn on top of the Image
}
```

### FrameLayout (Stacking, Equivalent to BoxLayout)

`FrameLayout` is synonymous with `BoxLayout` (the source directly delegates to box layout): children all stack inside the container, aligned by `h-align` / `v-align` (default top-left), later declarations on top. The tag is kept only for legacy `.ui` compatibility; new pages should use `BoxLayout` directly.

### StackLayout (Stacking, Renders Only the Current Page)

`StackLayout` is a stacking container like `BoxLayout` (children share one area, positioned by `h-align` / `v-align`), but uses `current` to designate the **current page index** and **lays out and renders only that page**: non-current pages build no widgets, occupy no layout space, and never render (lazy rendering). This is exactly how it differs from `BoxLayout` (all children laid out and painted) and `Tab` (with its own tab-strip decoration) — use `StackLayout` when you need "multiple stacked pages, only one visible, no tab strip, non-current pages cost nothing to render".

```qml
StackLayout {
    width: match_parent
    height: 200px
    current: {{page}}          # binding: only the page with index `page` shows
    h-align: center
    v-align: center

    Label { text: "第 0 页" }        # only visible when page=0
    Label { text: "第 1 页" }        # only visible when page=1
    Label { text: "第 2 页" }        # only visible when page=2
}
```

Two tiers of `current`:
- **Binding tier** `current: {{page}}` (or a `{{...}}` expression): when the `page` field changes, it automatically switches to the target page via the same reactive channel as `hidden` / `if` branches (at build time non-current pages are folded into `hidden: {{(page) != index}}`).
- **Static tier** `current: 1` (numeric literal, or default = 0): fixedly shows that page; non-current pages are truncated at first widget build, no binding overhead.

Overlay children (`Popup` / `Dialog` / `Drawer` etc.) are not constrained by `current`: they present as overlays anyway, occupy no stacking slot, and always display normally.

> ⚠ **Switched-away pages are rebuilt** (consistent with lazy-render semantics): non-current pages build no widgets; they are created when `current` switches to them and destroyed when switched away. Therefore transient state like a `TextField`'s input state or a `ScrollView`'s scroll position **is lost on switch-away**. To keep such state, either host it in View model fields (bindings refill on switch-back) or use a full-retention scheme (`BoxLayout` + `hidden` under your control, or `Tab`).
>
> 🧪 On the layout side, "folded non-current pages do not enter layout" is pinned by the `locate.rs` golden test `stack_layout_routes_to_box_with_hidden_pages` (`StackLayout` routes to `calculate_box_layout`, `hidden` pages collapse to zero-size empty placeholders); fold correctness and "non-current pages build no widgets" are pinned by the `stack_layout_tests` module in `widget_factory.rs` — `judged_lazy_render_only_current_page_builds_widget` walks the end-to-end chain fold→register→parse→substitute→`is_hidden_component`→rebuild, asserting the registry contains only current-page widgets after rebuild (lazy-render criterion 5).

#### Runtime Page-Switch Contract (advice §6.1)

The binding tier `current: {{page}}` is a **reactive channel**, not "one-shot resolution at first build": `fold_stack_layouts` writes each page as `hidden: AttrValue::Expression("(page) != index")` during folding; the expression is wrapped by `wrap_expr_binding` into `{{(page) != index}}` before being registered into `layout_bindings` — **the same channel** as other layout bindings for `width` / `height` / `text`. From then on, every `#[state] page` change triggers `apply_layout_bindings` to re-resolve this batch of hidden values; `substitute_layout_attrs` bakes `"true"` / `"false"` strings via `parse_layout_value` into `AttrValue::String` on the component tree, and `is_hidden_component` then truncates the non-current pages in the rebuild leg. The whole flow **does not require** rebuilding the StackLayout itself and **does not require** any manual `set_attr` — write `current: {{page}}` once, and mutating the state switches the page.

Contrast with the other tier: the constant `current: 1` goes through `fold_stack_layouts`' `constant` branch — non-current pages are written **directly** as `hidden: AttrValue::Bool(true)`, with no Expression, and never enter `layout_bindings`. Runtime mutations of `page` have zero effect on page switching (a deliberate contract, so the constant branch is never accidentally wired into the reactive channel to introduce hidden cost).

Finer-grained elaboration of "switched-away pages are rebuilt" (an expansion of the ⚠ note above):

| State kind | On switch-away | Recovery path |
|------------|----------------|---------------|
| `TextField` / `Input` cursor and selection | Lost (widget removed from the registry, new widget on rebuild) | Bind text back via `text: {{field}}`; cursor/selection has no framework-level retention |
| `ScrollView` scroll offset | Lost | `scroll_to` in `on_show`, or route through the M41 view-level restore hook |
| `Canvas` / `Surface` buffer | Lost (`on_update` reruns) | Keep primitive data in the view model; just repaint |
| Animation progress (`PropertyAnimation`) | Lost (rebuild = reset) | Externalize animation state into model fields |
| Video / camera frame buffer | Lost **and expensive** (decoder rebuild) | Put the stream-layer host **outside** the StackLayout, or use `Repeater` to keep ids stable so lazy-render truncation cannot reach it |

**Rule of thumb**: **stateful, heavy resources** such as video, audio-visualization, and WebGL do not belong inside a StackLayout page — not because they will not switch, but because switching away and back rebuilds the entire pipeline (wasted on GPU texture pools and decoder threads). Place such widgets as **siblings outside** the StackLayout (with `hidden: {{page != k}}` managed by the caller), or lift the StackLayout's parent to a `Repeater` for stable ids.

> 🧪 **Standing golden tests for the runtime-switch contract**: the `stack_layout_runtime_switch_tests` module in `widget_factory.rs`, four cases:
> - `runtime_switch_flips_target_page_only`: after folding the bound `current: {{page}}`, exactly the target page passes truncation for each `page=0/1/2`;
> - `constant_current_does_not_respond_to_state_change`: constant `current: 1` produces no binding, and changing state fields keeps the visible set locked at `[1]` (negative lock, guarding against misrouting the constant into the `binding_base` branch);
> - `nested_bound_stacks_fold_independently`: outer `{{a}}` + inner `{{b}}` fold independently — each hidden expression only mentions its own binding base name;
> - `switching_page_rebuilds_only_target_widget`: with real recursive building at `page=2`, the registry only contains the page-2 ids and the previous two ids are absent — the technical basis for "switched-away pages are rebuilt" above.
>
> Demo page: `ui/ac/m106_stack_layout_pages` in `huiyu-gui-example` (three layouts + `Input` state-loss visual comparison).

### GridLayout (Grid Layout)

Fills non-overlay children into equal-width, equal-height cells **row-first**; when cell sizes are unspecified, they are derived by equal division of the container:

```qml
GridLayout {
    width: match_parent
    height: 240px
    columns: 3          # alias cols; if unset and rows unset = child count (single row)
    space: 8px          # aliases gap / spacing
    # column-width / col-width, row-height can fix cell sizes (default: equal division)

    Button { text: "1" }
    Button { text: "2" }
    Button { text: "3" }
    Button { text: "4" }
}
```

- Cell width = `(available width - space×(columns-1)) / columns`, same for height; when `column-width` / `row-height` > 0, fixed values are used instead.
- With only `rows`, columns = `ceil(children / rows)`; with both, `columns` decides the column count and `rows` takes effect directly (children beyond `rows` keep flowing down).
- Overlay children (`Popup` / `Dialog` etc.) **do not participate in the grid**; they position by their own `x` / `y`.

#### Spanning / Flow Direction / Responsive Columns / In-Cell Alignment

All four capabilities apply only on `GridLayout`; on other containers they are "unrecognized ⇒ ineffective" (no error).

```qml
GridLayout {
    width: 320px
    height: 220px
    columns: 3          # cells 100 × 66.67 (space 10 included)
    space: 10px
    # flow: column      # column-first: fill one column top-down before moving to the next
    # auto-fit: true    # columns derived from width; higher priority than columns
    # min-cell-width: 100px

    Label { text: "横幅" col-span: 2 }        # width = 2×100 + 1×10 = 210
    Label { text: "常规" }
    Label { text: "竖块" row-span: 2 }        # height = 2×66.67 + 1×10 = 143.33
    Label { text: "格内居中" h-align: center v-align: center }
}
```

| Form | Level | Semantics |
|------|------|------|
| `col-span` / `row-span` | Child | Horizontal / vertical merged cell count; the span includes intervening `space`; clamped to `[1, track count]` — `col-span: 99` on a 3-column grid means "fill the whole row" |
| `flow` | Container | `row` (default) / `column`. `column` only changes the **fill direction** (fill one column top-down first), not row/column derivation; with no spanning children both directions occupy the same cell set; with `col-span` / `row-span`, placement changes with direction |
| `auto-fit` + `min-cell-width` | Container | Columns = `floor((available width + space) / (min-cell-width + space))`, **higher priority than `columns`**; empty tracks collapse to the child count and cells widen accordingly |
| `h-align` / `v-align` / `gravity` | Child + Container | Alignment **within** a cell. Container declarations act as defaults for all cells, children override; undeclared = top-left; shares the same fallback chain and vocabulary as `BoxLayout` |

Placement is **dense first-fit** (same semantics as CSS Grid's `dense`): spanning children that do not fit are deferred to the next accommodating position, and holes they leave behind are backfilled by later children.

Three `auto-fit` degradations to watch (all measured behavior, not theoretical): `min-cell-width` unset or 0 ⇒ the whole `auto-fit` is treated as undeclared (falls back to `columns`); container width undefined (`wrap_content` or unset) ⇒ single column; `auto-fit: false` ⇒ only `min-cell-width` matters, no derivation. None of these can divide by zero.

> 🧪 The numbers above are pinned by five standing golden tests in `locate.rs`: `grid_equal_cell_placement_is_pinned_as_g3_baseline` (legacy behavior bit-for-bit unchanged when the new attributes are unused), `grid_col_span_merges_cells_by_two_tracks_plus_one_space`, `grid_flow_column_fills_one_lane_before_the_next`, `grid_auto_fit_derives_column_count_without_zero_division`, `grid_cell_alignment_shares_the_box_fallback_and_defaults_to_top_left`.

### Sizes and Units

| Form | Meaning |
|------|------|
| `100px` / `100` | Fixed pixels (the `px` unit may be omitted) |
| `match_parent` | Fill the parent container (horizontally or vertically) |
| `wrap_content` | Size to content (common in layout containers) |
| `0` + `weight` | Distribute leftover space proportionally via `weight` (same `N / ΣN` on both axes) |

#### Percentages Resolve Only Once

Percentage declarations like `width: 50%` used to be solved twice in **flow / stacking containers** (`HLayout` / `VLayout` / `BoxLayout`): the parent's placement loop first resolved `50%` of the parent's available width into slot pixels (800 ⇒ 400), then the child's own draw stage took that slot as the base and resolved `50%` again (400 ⇒ 200) — the parent granted a half-row position, but the control painted only a quarter-row width, leaving the right half mysteriously blank.

Now the placement loop sets `LayoutContext::slot_resolved` to tell the child "the delivered `parent_width/height` is exactly the size you should occupy"; the percentage tier takes the slot directly, becoming a **single resolution** like pixel declarations:

| Declaration (parent width 800 / row height 200) | Before | Now |
|------|--------|------|
| `HLayout{ width: match_parent }` + `Label{ width: 50% height: 25% }` | 200 × 12.5 | **400 × 50** |
| `BoxLayout{ width: match_parent }` + `Label{ width: 25% }` | 100 | **200** |
| Fixed / `wrap_content` / `match_parent` / `weight` declarations | Original contract | **Bit-for-bit unchanged** |

Only the placement loop and `calculate_box_layout` set the flag true; all other entries (root / `Window` / `Form` /
`GridLayout` / `PathLayout` / `List` row templates etc.) keep the old path, unaffected.

> 🧪 Golden tests: `locate.rs`'s `percent_slot_is_resolved_once` (both flow and stacking tiers), together with the existing
> `percent_dimension_resolves_against_parent` (top-level percentages still resolve against the parent content area), pin "resolved once, but still against the parent".

#### `wrap_content` Meets Bound Text

`Label { text: {{name}} width: wrap_content }` and `Button { text: {{action}} width: wrap_content }` now **measure against the post-parse string**: the binding expression is registered into `layout_bindings` (the same channel as `hidden` / `width` bindings), and each callback round `apply_layout_bindings` bakes the final value via `parse_layout_value` into an [`AttrValue::String`] written back to the component tree; locate then measures the real character width via `estimate_text_width`.
The criterion (`WidgetFactory::is_wrap_bound_text_candidate`) is a deliberately **narrow** conjunction of three conditions:

| Dimension | Enters this channel | Does not (keeps the old constant fallback) |
|------|----------------|--------------------------|
| Attribute name | `text` | Everything else (`title` is coerced to String only inside `parse_layout_value`; the registration point is not yet extended) |
| Tag | `Label` / `Button` | `Input` / `Select` / `Tab` etc. (locate's measuring arm never uses `estimate_text_width` for them; wiring would be useless) |
| Axis declaration | `width: wrap_content` | Fixed / percentage / `match_parent` / `weight` (not content-dependent) |

Text value forms (`parse_layout_value` always yields `AttrValue::String` for `text`/`title`):

| Runtime final value | Baked as | Description |
|-----------|------|------|
| `"张三"` / `"提交"` / `"Hello world"` | `AttrValue::String` | Measured via `estimate_text_width` |
| `"123"` / `"0"` / `"3.14"` | `AttrValue::String` (**not** Number) | Numeric strings treated as text, avoiding the wrong measuring arm |
| `"true"` / `"false"` | `AttrValue::String` (**not** Bool) | Boolean strings treated as text, consistent with `substitute_layout_attrs` |
| Empty / whitespace | `AttrValue::String` | `estimate_text_width` yields near 0, same contract as "literal text is empty" |

Two boundaries still not wired (`warn_bound_wrap_once` warns only for this tier):

- Non-`Label` / `Button` (e.g. `Input { text: {{v}} width: wrap_content }`) — locate never truly measures those;
- `Label` / `Button` but **the axis is not `wrap_content`** (fixed width, percentage, `match_parent`, `weight`).

Three alternatives for a deterministic width: hard-code `width` / `max-width` on the control; let the parent allocate via `weight` or percentage; or put text-length information into the binding and convert it business-side.

> ⚠ Two costs to register honestly:
> ① At first-frame locate, `text` is still an unresolved `Interpolation` / `Expression` ⇒ the initial value still falls back (same rhythm as `hidden` / `width` bindings); the first `sync_view_data` or any callback triggers a re-layout that measures accurately. This is not a regression introduced here; it is the common timing of the "layout binding channel".
> ② Every `text` change matching the criterion triggers `apply_layout_bindings`' **whole-tree re-layout + rebuild** (previously only `set_widget_attr`). The gated set is extremely narrow (all three conditions), so cards with explicit widths / `weight` are unaffected; for extreme screens with many `wrap_content` bound Labels, use fixed width or `max-width` to avoid re-laying-out a whole subtree every callback round.

> 🧪 Golden tests:
> - Criterion (predicate, headless): the `wrap_bound_text_candidate_tests` module in `widget_factory.rs`, 8 cases —
>   three candidate forms (Interpolation / Expression / Template) + four non-candidate zero-regression cases (literal text, fixed width, non-Label·Button tag,
>   non-text attr) + `parse_layout_value_text_stays_string` (`"123"` stays String, `width:"120"` stays Number).
> - Once in the tree, values are truly measured: `locate.rs`'s `substitute_text_bakes_string_and_measures` (with `AttrValue::String` long strings,
>   `calculate_content_size_with_context` grows with character count and > 100 fallback).
> - Fallback numbers unchanged (zero regression): `locate.rs`'s `bound_text_wrap_content_falls_back_and_is_recognized`
>   still pins "non-candidate binding forms fall to the 100/80 constant fallback + `is_bound_text_declared` recognizes binding forms; literals and no-`text` are not named".

#### `wrap_content` Containers Containing `match_parent` / `weight` Children

"The parent is sized by the child, but the child fills the parent" is a circular definition; one side must yield. The framework chooses **measurement yields, placement still fills**:

- When **measuring how much the child contributes to the parent's box**, `match_parent` / `weight` on that axis degrade to the child's **own content size** (same direction as CSS intrinsic sizing treating percentages as `auto`); the parent box is sized by content;
- At **placement**, `match_parent` children still fill the parent box's final size (already determined by content); semantics unchanged;
- All other values (fixed / percentage / default) solve against the **real available width/height** context — `width: 50%` resolves against the parent's actual available width, not a hard-coded base.

| Form | Result |
|------|------|
| `HLayout{ height: wrap_content }` + `Label{ height: match_parent }` | Row box height = content height of children in the row (max, plus a 50px floor); the Label fills that row box at placement. **No longer** pushes subsequent rows out of the window |
| `HLayout{ height: 100px }` + `Label{ height: match_parent }` | Fixed-height container fills as before ⇒ Label height 100 (zero regression) |
| `HLayout{ width: wrap_content }` + `Label{ width: 50% }` | Resolved against the parent's real available width; if `flex-wrap: true` is also set, the whole wrap tier is judged mutually exclusive by `flow_wrap_conflicts` and falls back to single line |
| Child `weight: N` inside a `wrap_content` parent | That axis participates in measurement by content size (a weight pool needs a bounded parent box), with a warning |

This combination emits a **process-level deduplicated** `warn` (each "child + axis" kind reports once): "this axis participated in measurement by the child's content size" — not an error, but usually a twisted declaration; consider a fixed-size child or a fixed-size container.

> 🧪 Golden tests: `huiyu-gui-ui/src/tree/locate.rs`'s `wrap_content_box_is_not_blown_up_by_match_parent_child`
> (the 520x430 detail-window symptom: measured value does not drift with available height + the whole column stays inside the window after placement) and
> `wrap_content_measurement_uses_real_available_context` (fixed-height container fills unchanged + percentages resolve against the real context).

### opacity (Universal Opacity)

`opacity` is **not a field of any control**; it is a **render-layer scope**: the declared value is converted into a 0..255 coefficient
written into the process-level single source of truth (the `ALPHA_OWN` table in `widget_trait.rs`, keyed by DSL node id), and the backend **bakes it into shape colors** in `draw_shape`. No control object has an `alpha` field, and `set_attr("opacity", …)` is a no-op on any component — deliberate: wiring it on the control side would **multiply twice** with the render-layer coefficient (double darkening).

```qml
VLayout {
    width: 320px height: 200px background: #2b2b30

    Label { text: "父级半透 ⇒ 整棵子树一同变淡" opacity: 0.5 }
    Dialog {
        opacity: 30%                     # the overlay as a whole fades; its content area shares the coefficient with the Overlay
        Button { text: "我还可以更淡" opacity: 0.4 }   # the inner item takes effect independently, multiplied with the host
    }
}
```

#### Value Forms (single conversion outlet `locate::normalize_alpha`)

| Form | Coefficient | Description |
|------|------|------|
| `opacity: 0.5` | 128 | `≤ 1` interpreted as a fraction (CSS convention) |
| `opacity: 1` / unset | 255 | Opaque = default state, **not registered into the table** (table length stays on the order of "truly transparent items") |
| `opacity: 0` | 0 | Fully transparent: **still occupies layout, still interactive** (the fundamental difference from `hidden`; akin to CSS `opacity:0`, not `display:none`) |
| `opacity: 128` | 128 | `> 1` interpreted as a 0..255 byte |
| `opacity: 50%` / `opacity: "50%"` | 128 | Bare form lexed into a number with a `%` unit, quoted form into a string; both paths share one ruler |
| `opacity: "0.35"` | 89 | Fractional strings accepted too (rounded) |
| `opacity: 300` | 255 | Out-of-range clamped to opaque, no modulo wrap |
| `opacity: -1` | 0 | Negatives clamp to fully transparent |
| `opacity: {{app.dim}}` / backtick templates / expressions | see below | Binding final values are baked back into the component tree via `substitute_layout_attrs` before conversion |
| `opacity: "abc"` (static declaration) | 255 | **Unparsable = treated as unset**, identical to missing |

Static declarations and runtime writes handle "unparsable" **deliberately differently**: the former converts to 255 (a wrong value is treated as unset, identical to missing),
the latter (`{{}}` binding replay / inner penetration writes / tween frames) **keeps the current value** — a transient bad expression value must not wipe an already-effective opacity.

#### Cascading and Coverage (Complete)

- **Cascade**: multiplied along the parent chain (`blend_alpha`, with `255` an identity short-circuit in both directions), matching CSS `opacity`. Parent `0.8` × child `0.5` ⇒ child's effective coefficient `0.4`.
- **Top-level items**: the main render recursion pushes by tree; after this item's declared value is pushed, its self-drawing and the whole subtree fall within that scope.
- **Hosted inner items take effect independently**: children that **do not enter the main registry** — `ScrollView` content / `Tab` pages / `Splitter` panels / `Dialog` / `Drawer` /
  `FloatLayout` content areas / `Badge` wrapped items — are pushed one by one by the host through the unified entry
  `render_child_in_alpha(child, render, child_id)` — each inner item takes **its own** declared value, then multiplies with the coefficient the host already pushed. So "faded host + one inner item even fainter" holds simultaneously; there is no half-semantic of "only top-level items can fade".
- **Overlays** (dialogs / drawers / dropdowns / menus) frame separately from the whole-tree recursion, so the effective value is computed fresh by `source_id` to supply the scope,
  guaranteeing "faded host ⇒ the overlay fades as a whole" without drifting from the main frame.
- **Incremental frames equal whole frames**: the dirty-render path has no render stack, so it computes along the parent chain (`widget_alpha_effective`),
  with readings bit-equal to whole-tree rendering — otherwise opacity would jump after a mouse pass.

#### How to Drive It at Runtime

All four paths write the same table, so effects are exactly the same contract — no second conversion exists:

| Path | DSL form | Landing point |
|------|----------|------|
| Static declaration | `opacity: 0.5` | The `create_widget` seed at the build point (the sole creation outlet for all widgets, including hosted inner items) |
| `{{}}` binding | `opacity: {{app.dim}}` | The `opacity` interception arm of `set_widget_attr` / the penetration outlet; `opacity` is already in the `is_layout_attr` table, so final values bake back into the component tree |
| VisualState overrides / transitions / implicit animations | `VisualState { name: "dim" opacity: 0.3 }` + `VisualStateTransition` | V2 transitions tween, V3 assigns immediately, V4 implicit animation — all three wired (`reconcile_states` → the two write entries above) |
| Animation items | `PropertyAnimation { property: "opacity" }`, `BehaviorAnimation { target-property: "opacity" }` | The `AnimatableProperty::Opacity` arm of `prop_changes` (both animation legs normalize here) |

> 📌 Tag names in the table above must be written **verbatim by their primary name** (PascalCase). The framework **has no** camelCase / kebab tag aliasing
> (`visualState`, `propertyAnimation` etc. are unrecognized; decided as "will not do"); only the dozen-plus explicit aliases of component primary names in
> [`catalog::ALIASES`] exist. Attribute names are the ones normalized for case and kebab/snake (`opacity` as-is is fine).

> ⚠ Opacity changes always trigger a **full-frame redraw** (`needs_full_render`), not just dirty marking. Reason: an incremental frame repaints only that item,
> neither `clear`ing nor repainting the parent background, so on fade-out the previous frame's opaque pixels would remain on screen and overprint the new translucency — observed as "it won't fade". Same-value replays (bindings re-push every callback round) are still deduplicated via `attr_value_memo`, so no per-frame fullscreen recomposition.

> 🧪 Golden tests (three batches, standing):
> - Conversion ruler — `huiyu-gui-ui/src/tree/locate.rs`'s `opacity_value_forms_share_one_ruler`,
>   `unparsable_opacity_degrades_to_opaque_not_transparent`,
>   `bound_opacity_defers_until_substituted_into_the_tree`;
> - Render-layer scope — `huiyu-gui-graphics/src/render.rs`'s `nested_push_multiplies_against_the_parent_chain`,
>   `zero_sticks_down_the_chain_and_reset_bounds_the_scope`;
> - Runtime four paths — `huiyu-gui-core/src/component/widget/widget_trait.rs`'s
>   `static_write_lands_on_global_table_and_forces_full_frame`,
>   `inner_widget_opacity_penetrates_without_touching_the_host`,
>   `tween_leg_writes_alpha_on_both_main_and_inner_targets`,
>   `dirty_path_and_render_stack_agree_on_the_coefficient`.

> 🧪 **On-site verification**: Showcase center → "Universal Opacity opacity →" (`huiyu-gui-example/assets/ui/ac/opacity.ui`
> + `huiyu-gui-example/src/view/opacity.rs`); six sections lay every table above on one page: ① the eight value forms of one ruler on the same background (depth ordered by coefficient proves the ruler); ② parent `0.8` × child `0.5` side by side with "parent unset × child `0.5`";
> ③ `opacity: {{dim}}` driven by a Slider, with the target inside a ScrollView content subtree (⇒ via the penetration outlet, host untouched);
> ④ `VisualState` override + `VisualStateTransition` 400ms tween (the host deliberately placed **outside** the ScrollView,
> a naked-eye contrast with ③ of "top-level item vs inner item"); ⑤ inner items in a `Tab` page / a `Badge` wrap / a `Splitter` panel;
> ⑥ an `opacity: 0` button's click counter vs `hidden: true` taking no space. The page test `g_page_actually_parses_with_every_opacity_attr`
> does not check strings; it feeds the whole page into the framework's own `parse_layout`, pinning "18 declarations that really take effect" and three value forms
> (Number with `%` unit / Interpolation / String) each in place.

#### Known Boundaries (Registered Honestly)

- **`opacity` in pseudo-class blocks does not work**: `:hover` / `:pressed` / `:active` have no general runtime delivery channel —
  those three tables are read directly by each control during self-drawing **for the fields it knows** (`pseudo_color`-style, mainly colors),
  and do not know `opacity`. For "fade on hover", use a `VisualState` override block (has a general delivery chain), or set a model field in an
  `@mouseenter` / `@mouseleave` callback paired with an `opacity: {{app.hover_dim}}` binding.
- **The animation-item leg for host-held items is not wired**: `PropertyAnimation` / `BehaviorAnimation` written **inside** a `ScrollView` content subtree have their ticks driven by the host's own `tick_animations` (`scrollview.rs`'s
  `AP::Opacity` / `TP::Opacity` branches only maintain dirty rects); this batch did not write values into the global table. Top-level (registry-driven) PropertyAnimation / BehaviorAnimation already work.
- **Not done**: `opacity` does not participate in hit testing or focus determination (transparent items remain clickable and focusable, unlike `hidden`);
  and there is no "skip drawing if fully transparent" optimization short-circuit.
- **No attribute-system integration**: `opacity` does not enter component fields, so read outlets like `get_attr("opacity")` return nothing;
  to read effective coefficients call `widget_alpha_own(id)` / `WidgetRegistry::widget_alpha_effective(id)`.

#### Implementation Locations

- Single source of truth and the four paths: `huiyu-gui-core/src/component/widget/widget_trait.rs`
  (`ALPHA_OWN` / `set_widget_alpha_own` / `widget_alpha_own` / `render_child_in_alpha` /
  `widget_alpha_effective`, plus the `create_widget` seed point and the three `opacity` interception arms)
- Render layer: `huiyu-gui-graphics/src/render.rs` (`Render::push_alpha` / `pop_alpha` / `current_alpha`,
  `AlphaStack`, `blend_alpha`, `with_alpha`, `Shape::with_alpha`, `ImageData::with_alpha`)
- Backend baking: `huiyu-gui-render-tiny-skia` / `huiyu-gui-render-vello-cpu` / `huiyu-gui-render-wgpu`
  in `draw_shape` and the image draw entries
- Parsing and conversion: `huiyu-gui-ui/src/tree/locate.rs` (`component_alpha` / `alpha_from_text` / `normalize_alpha`)
- Main recursion push/pop: `huiyu-gui-core/src/ui/widget_factory.rs` (`render_widgets_recursive`)

## Container Attributes (Common)

| Attribute | Description | Type | Options | Default |
|------|------|------|--------|--------|
| width / height | Size | — | px / match_parent / wrap_content | — |
| space | Gap between children (`HLayout` / `VLayout` / `GridLayout`; not consumed by `BoxLayout`; template containers also consume it — see "Unified Layout Contract" below) | number (px) | — | 0 |
| columns / cols | `GridLayout` column count | number | — | 0 (= child count, single row) |
| rows | `GridLayout` row count | number | — | 0 (derived from columns) |
| column-width / col-width | `GridLayout` fixed column width | number (px) | — | 0 (equal division of container width) |
| row-height | `GridLayout` fixed row height | number (px) | — | 0 (equal division of container height) |
| flow | `GridLayout` fill direction (see "Spanning / Flow / Responsive Columns" above) | string | row / column | row |
| auto-fit | `GridLayout` columns derived from width, **higher priority than `columns`**; must be written together with `min-cell-width`, else treated as undeclared | bool | true / false | false |
| min-cell-width | Minimum width per cell for `auto-fit` (denominator in the column formula) | number (px) | — | 0 |
| col-span / row-span | **Child**'s horizontal / vertical merged cell count in `GridLayout`; the span includes intervening `space` | number | ≥ 1 | 1 |
| margin | Outer margin | number (px) | — | 0 |
| padding | Inner padding (1-4 value shorthand; writing any side `padding-*` disables it entirely). The numeric tier's 1-4 values also work **inside self-drawn containers** (shared outlet with top-level containers, next section) | number (px) | 1 / 2 / 3 / 4 values | 0 |
| padding-left / padding-top / padding-right / padding-bottom | Per-side padding (overrides the `padding` shorthand) | number (px) | — | 0 |
| hidden | Universal visibility: no render, no layout space, no widget built, no interaction; **cascades** to the whole subtree | bool | true / false | false |
| opacity | Universal opacity (see "opacity" above): render-layer coefficient, **cascades** to the subtree, hosted inner items each effective independently; unlike `hidden`, `0` still occupies layout and stays interactive | number / string | `0..1` fraction / `0..255` / `"50%"` / `{{...}}` | 1 (opaque) |
| background / background-color | Background color | string | colors | — |
| border | Border | string | `"1px solid #888888"` | — |
| border-radius | Corner radius | number (px) | — | — |
| box-shadow | Shadow (soft shadow of stacked rounded rectangles, drawn beneath the background; only the outer offset/blur halo remains visible) | string | `"offsetX offsetY [blur] [spread] [color]"`; `px` suffixes optional; color supports `#rrggbb` / `rgba(...)` etc.; defaults to translucent black | — (no shadow) |
| h-align / v-align | Child alignment: stacking position for `BoxLayout` / `FrameLayout`; cross-axis alignment for `HLayout` / `VLayout`; **in-cell** alignment for `GridLayout` (container declarations act as defaults, children override); templates and content areas of the 9 self-drawn containers consume the cross-axis the same way (N/A list below) | string | h: left / center / right; v: top / center / bottom | h: left, v: top |
| gravity / align | Two-axis compound shorthand of `h-align` + `v-align` (synonyms), per-axis independent fallback; see "gravity / align" above | string | left / right / top / bottom / center / center_horizontal / center_vertical; combined `a\|b` (bare or quoted) | undeclared (equivalent to per-axis fallback) |
| justify-content | **Main-axis** leftover distribution; consumed by `HLayout` / `VLayout` and self-drawn containers' flow content; mutually exclusive with `weight`; degrades automatically when the container is `wrap_content` or has `match_parent` children | string | start / end / center / space-between / space-around / space-evenly | start |
| flex-wrap | Whether `HLayout` / `VLayout` wrap when the main axis overflows; single-line by default; four degradations (unset / fewer than 2 items / unbounded main axis / children with weight or match_parent) silently fall back to single line | bool | true / false | false |
| line-spacing | Gap between lines (columns for `VLayout`); falls back to `space` / `gap` if unset, 0 if neither (space governs only adjacent items within a line; the two govern separate things) | number (px) | — | fallback space/gap |
| current | `StackLayout` current page index: lays out and renders only that page; non-current pages build no widgets, take no space, never render. Bind `{{field}}` (reactive page switching) or write a numeric literal (static); overlay children are unconstrained | number / `{{...}}` | integer ≥ 0 | 0 |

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
| `Case / When / Else` | Component-form conditional branches, desugared into hidden at parse time | expression | — |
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

## Unified Layout Contract of Self-Drawn Containers

The children of these 9 containers — `Table` / `ScrollView` / `List` / `Tree` / `Tab` / `Dialog` / `Drawer` / `FloatLayout` / `Splitter` — are built and positioned **by the containers themselves** (bypassing the main layout engine), yet they read the same `.ui` declarations and must produce the same geometry as top-level containers. They therefore share one implementation (`huiyu-gui-core/src/component/widget/layout_util.rs`), with six rules identical in origin to the main engine (`huiyu-gui-ui/src/tree/locate.rs`); the last two rules (alignment, distribution) were wired by the referenced change.

### Six Rules

| Rule | Description |
|------|------|
| Padding | `padding-left/top/right/bottom` win; only **when all four sides are 0** does the `padding` shorthand fall back (1-4 values, e.g. `padding: 10px 20px`). Once any side is written, the shorthand is excluded entirely. This reading has **exactly one outlet** (`layout_util::padding` → `locate::get_padding`); container-side code must not keep a second copy — self-drawn containers once each kept their own, giving one declaration two answers |
| Gaps | `space` inserts only between **adjacent visible** children: total gaps = `space × (visible children − 1)`, none before the first or after the last |
| Hidden | `hidden: true` children **build no widget, take no space, consume no gap**, and cascade — hiding one container skips its whole subtree |
| Weight | `weight: N` consumes the leftover of "available size − sum of fixed sizes − total gaps", allocated by `N / ΣN` (the main engine's `HLayout` main-axis `width: 0 + weight: N` shares this contract since the referenced change; no more axis divergence) |
| Alignment | **Cross-axis** placement falls back through five levels: child's explicit `h-align`/`v-align` > child's `gravity` > container's explicit > container's `gravity` > flush left/top. Vertical flows govern horizontal placement, horizontal flows govern vertical; a child no narrower (shorter) than the available size never moves |
| Distribution | The **main axis** consumes the six `justify-content` values, mutually exclusive with `weight`; with a `match_parent` child on the container side the leftover is already consumed and no second distribution happens. Undeclared / `start` ⇒ `(0, 0)`, placement bit-for-bit unchanged |

Two allocation formulas (vertical / horizontal isomorphic):

```text
content box width = container width − padding-left − padding-right
content box height = container height − padding-top  − padding-bottom
distributable = content box (width|height) − Σ fixed (width|height) − total gaps
weight child = distributable × weight / Σweight
match_parent child (horizontal) = distributable / count of match_parent children
```

- Fixed sizes count only **explicitly declared** `width` / `height`; `weight` children and `match_parent` children are excluded from the fixed sum.
- `weight` reads only the `weight:` key, regardless of `width` / `height` values; `width: 0 weight: 1` (horizontal) / `height: 0 weight: 1` (vertical) are both idioms for "yield sizing to the weight".

### Example: One Declaration, Identical Geometry in Every Container

```qml
VLayout {
    width: match_parent
    height: match_parent
    space: 12px
    padding-left: 16px
    padding-top: 12px
    padding-right: 4px
    padding-bottom: 8px

    Label { text: "标题" width: match_parent height: 24px }        # y = 12
    Label { text: "第二行" width: match_parent height: 20px }      # y = 12 + 24 + 12 = 48
    BoxLayout { width: match_parent weight: 1 }                    # takes the remaining height
    Label { text: "备用行" width: match_parent height: 20px hidden: true }   # no widget, no space, no gap
}
```

Put into a `Tab` page template, a `Dialog` / `Drawer` / `FloatLayout` content area, a `Splitter` panel, or a `ScrollView` content template, the children's x / y / sizes come out identical (`ScrollView`'s content width additionally subtracts the scrollbar — see the table below).

> 🧪 **On-site verification**: Showcase center → "Layout Parity →" (`huiyu-gui-example/assets/ui/ac/layout_parity.ui`) instantiates the same `ParityPane` declaration into a Tab page template, Dialog content area, Drawer content area, and Splitter panel; `scripts/verify_layout_parity.ps1` (historical script, not present in the repo) automatically builds, enters the page, and screenshots three views (Tab+Splitter / Drawer / Dialog) to `target/layout-parity-shots/`, checking A/B row gap 12px, left/right padding 16 / 4, and the green `weight` row flush against the 8px bottom margin.

### Per-Container Landing Points

| Container | Where attributes are read | Effective attributes | Notes |
|------|----------------|-----------|------|
| `Table` | Row template `HLayout` | `space`, `padding-left/right`, `weight`, `hidden`, `justify-content`, `gravity` / `v-align` | Rows arrange **horizontally** only; `padding-top/bottom` does not participate (row height is set by `row-height`, or by the template's declared `height`); cells shorter than the row height fall back along the cross axis, **with drawing and hit testing on the same contract** |
| `Table` (column template) | Inside cells | `hidden`, child `width` / `weight` | Cell side padding fixed at 8px; child gap takes the **first visible child**'s `space` (default 6px); the column template has no container node to read `space` from ⇒ cross-axis/main-axis alignment **N/A** (list below) |
| `ScrollView` | Content template's `VLayout` / `Form` | `space`, `padding-*` (four sides), `weight`, `hidden`; the `VLayout` tier adds `justify-content`, `gravity` / `h-align` | Content width = container width − 10px scrollbar-exclusive column; children without declared height position by natural content height. `Form` has only a vertical flow; field horizontal position is set by `label-width`, no cross-axis semantics |
| `ScrollView` | Content template's `HLayout` / `BoxLayout` | `space`, `padding-left/right`, `weight`, `hidden`; the `HLayout` tier adds `justify-content`, `gravity` / `v-align` | Same as above; height direction comes from the children or natural heights; `BoxLayout` is a stacking container with no main axis and does not consume `space` / `justify-content` |
| `List` | Row template `HLayout` (may nest `HLayout` / `VLayout` / `BoxLayout`) | `space`, `padding-left/right`, `weight`, `hidden`, `justify-content`, `gravity` / `v-align` | Children without declared width estimated by text/children; five-level cross-axis fallback within rows; the `gravity` shorthand equals per-axis `v-align` |
| `Tree` | Row template `HLayout` | `space`, `padding-left/right`, `weight`, `hidden`, `justify-content`, `gravity` / `v-align` | The indent column adds `indent-width × depth` separately; otherwise same as `List` |
| `Tab` | Page template `VLayout` | `space`, `padding-*` (four sides), `weight`, `hidden`, `justify-content`, `gravity` / `h-align` | Children without declared height **fill** the page content area (no cross-axis leftover to move; `gravity` has no effect) |
| `Tab` | Page template `HLayout` | `space`, `padding-left/right`, `weight`, `hidden`, `justify-content`, `gravity` / `v-align` | Children without declared height fill the page content area |
| `Dialog` / `Drawer` / `FloatLayout` | Content area | Single child container → the container's own `space` / `padding-*` / two-axis alignment distribution; multiple children → implicit vertical flow, container-level declarations read from the **host node** | The content area itself carries **no** padding; the implicit vertical flow's `space` is fixed at 8px; children without declared height fall back to 32px |
| `Splitter` | Panel content | Single child container → the container's own `space` / `padding-*` / two-axis alignment distribution; multiple children → implicit vertical flow, container-level declarations read from `SplitterPanel` (implicit panels take the child itself) | The implicit vertical flow's `space` is fixed at 0; `hidden` containers/children build no widget. The **panel itself** is sized by divider ratios and `min-width` / `min-height`; that segment is **N/A** for alignment/distribution |

> 💡 Rule of thumb for "where to write it": attributes take effect when written on the **container node**. Write `padding-*` / `space` on `VLayout`, `HLayout`, `BoxLayout`, `Form`-style nodes, not on `Dialog` / `Splitter` / `Tab` themselves.
> The exception is the **multi-child implicit vertical flow** of `Dialog` / `Drawer` / `FloatLayout` / `Splitter`: that flow is itself a container, so `gravity` / `justify-content`
> written on the host node (`Dialog { … }` / `SplitterPanel { … }`) take effect, while `padding-*` / `space` should still be wrapped in an outer `VLayout`.
> `ScrollView` is stricter — `padding` on the **tag itself** has no fallback at all (the component has no such attribute, and the synthetic `VLayout` wrapping the children does not inherit it);
> it must go on the inner container child — see "FAQ".

### N/A List

The following three places **have** no cross-axis leftover or distributable main axis, so `gravity` / `h-align` / `v-align` / `justify-content` have no effect.
These are deliberately registered as **not applicable**, not pending defects — listed here rather than left silent.

| Location | Why it does not apply | What to write instead |
|------|--------------|----------------------|
| `Table`'s **column cell templates** (custom templates assigned to a column) | That path lays out cell by cell horizontally by column width; the host only hands over child slices with no node carrying container-level declarations; vertically always centered (`cy = y + (row height − child height)/2`), horizontally the row fills completely with no leftover to distribute | For row-level alignment use the row template `TableRowLayout` (that flow has cross-axis semantics); column cell templates render only `Label` / `Text` / `Button` / `Image` direct children — wrapping an `HLayout` does nothing |
| `Splitter`'s **panel itself** allocation (`panel_rect`) | The main axis is split by `ratio` and `min-width`/`min-height` floors, fully consumed once split; the cross axis is always full-width — no leftover exists in either place | Panel proportions go through dividers and `ratio`; for alignment, apply to the panel's **content** |
| `GridLayout` / `PathLayout` tiers inside a `ScrollView` content template | `GridLayout` stretches children to fill cells (equal division leaves no leftover), and is not the same tier of capability as the main engine's `GridLayout` **in-cell** alignment; `PathLayout` children are absolutely positioned along a path with no cross-axis concept | In-grid alignment currently works only on top-level `GridLayout`; for free placement use `x` / `y` or `BoxLayout` |

### FAQ

- **No padding in the content area**: `Dialog` / `Drawer` / `FloatLayout` and `Splitter` with multiple children use the implicit vertical flow, which has no container node to carry `padding`. Wrap an outer `VLayout` with `padding-*`:
  ```qml
  Dialog {
      VLayout { width: match_parent height: match_parent padding: 16px space: 8px
          Label { text: "内容" }
      }
  }
  ```
- **Children squeezed to 32px in dialogs/panels**: in the implicit vertical flow, children without declared `height` fall back to 32px (only a single child fills). Write `height` explicitly or use `weight: 1`.
- **`padding` and `padding-left` do not stack**: once any side `padding-*` is written, the `padding` shorthand is ignored entirely (not merged per side). For equal four sides write only `padding`; for side differences write all four sides.
- **`padding-top/bottom` in row templates has no effect**: `Table` / `List` / `Tree` rows flow horizontally only; vertically rely on row height and the child's own `height` / `v-align`.
- **`padding: 24px 12px 12px 12px` or four-side `padding-*` in a `ScrollView` did nothing** (fixed): the same declaration worked in top-level containers but was silently dropped to 0 inside scroll containers, no error, no warning. The culprit was the second private reading in `ScrollView::get_container_padding` — four sides accepted only hyphenated forms and the shorthand only a single number, while the tokenizer stores `padding: 8px 12px` as `AttrValue::Values`, which `get_attr_px` rejects with `None`. Two similar forks existed: `Table` cell label side padding (the old implementation accepted only a single number, everything else fell to the default 10), and the `Popup` factory arm (it matched only `AttrValue::String`, so the catalog-registered `padding` never responded no matter how written). All three now delegate to the unified outlet `layout_util::padding` (→ `locate::get_padding`). Golden tests: `every_padding_spelling_resolves_identically_to_main_engine` (nine spellings each diffed against the main engine), `hlayout_in_scrollview_consumes_multi_value_padding`, `grid_in_scrollview_consumes_multi_value_padding`, `tag_hpad_reads_every_padding_spelling_like_the_main_engine`, `popup_padding_accepts_number_and_shorthand`. **Three boundaries**: ① horizontal flows (`Table` / `List` / `Tree` row templates, `ScrollView`'s `HLayout` tier) consume only left/right, not top/bottom — existing design semantics, not a defect of this batch (see the previous item); ② negative shorthand like `padding: -4px` is accepted by the unified outlet only when `> 0` ⇒ falls back to 0 (the old private reading folded it into four negative sides) — the **only** behavior difference of this batch; to shrink, use `margin`; ③ `Popup` holds a single `f32` (content top-left offset, shared by both axes), so only the horizontal tier is taken ⇒ the vertical difference of asymmetric declarations remains ineffective due to the field shape, registered as a leftover.
- **`padding` on the `ScrollView` tag itself has no effect at all (including single values) — unresolved, registered as a leftover**: the previous item concerns **template containers inside a scroll container**; this one is a different matter. The `ScrollView` component has no padding field, `catalog`'s `ScrollView` row does **not** register `padding` (only `background-color` / `border-*` / `grid-*` / `scroll-*` / `space`), and the factory arm reads none of it; moreover its direct children are auto-wrapped in a synthetic `VLayout` that carries only `space` and **does not inherit `padding`** ⇒ padding written on `ScrollView { … }` has no landing point, single value included. For spacing, write `padding` on the **inner container child** of the ScrollView (previous item and the "where to write it" rule). Completing it requires first deciding the field shape (inset the content box vs inset only the first template layer) and making the synthetic template inherit — not done in this batch.
- **Hidden subtrees are still hit by id**: no. Hidden subtrees build no widgets; `find_widget_by_id` and DSL `id:` lookups cannot reach them; for "keep the instance, only change visibility" use a `visible` binding — `hidden` is for "this block is not wanted this time".
- **To mutually exclusively show one group of siblings by condition**: no need to hand-write `hidden: {{...}}` for each — mark consecutive siblings with `if` / `else-if` / `else`; the framework folds them into per-branch `hidden` expressions at window build, reusing the hidden-subtree semantics above (whole subtree builds nothing, takes no space). See [conditional branch directive conditionalBranch](conditional_branch.md). Note v-if does not work on a `Badge` root (`hidden` has its own semantics for Badge).
- **`ScrollView` content narrower than the container**: content width = container width − 10px scrollbar-exclusive column; `width: match_parent` children flush against the content area's right edge, not onto the scrollbar.
- **Where does `weight`'s leftover come from in scroll containers**: the **root container** of `ScrollView` content participates in allocation by viewport height, so `weight` children on the root can fill the visible area; nested containers further in receive natural heights computed from content, and their `weight` only splits within that natural height (usually near-ineffective). For "footer stuck to the bottom" layouts, put `weight` at the root container level.
- **`justify-content` written but no reaction**: check four cases in order — ① written in one of the three N/A places (`Table` column cell templates, `Splitter` panel allocation, `GridLayout` / `PathLayout` inside a `ScrollView`); ② written on `BoxLayout` / `GridLayout` (no main axis); ③ the container is `wrap_content` (leftover is 0 anyway); ④ the main axis still has a `weight` child or a `match_parent` child (both count as "leftover already claimed"; mutually exclusive). Self-drawn containers' templates and content areas **have consumed** this attribute since the referenced change and are no longer a checklist item.
- **`gravity` on a self-drawn container still does not move**: first confirm the cross axis **really has leftover**. In `Tab` page `VLayout` templates and `Dialog` / `Splitter` implicit vertical flows, children **without `width`** fill the content box by default, `(available width − child width) = 0` ⇒ any value always returns a shift of 0. For placement, give the child a `width` narrower than the content box.
- **`gravity: left|bottom` written but silent** (fixed): the lexer gained a `PipeIdent` rule that takes the longest match of a bare `ident|ident` as one token ⇒ producing the same `AttrValue::String` as the quoted form; `gravity` / `justify` consumers need zero changes. **The only still-silent form** is spaces around `|` (e.g. `left | bottom`) — spaces are separators and break the whole-match, degrading `left` and `bottom` into ineffective multi-values. Either write bare without spaces `left|bottom`, or use the quoted `gravity: "left | bottom"` (quoted values may contain spaces; `gravity_pair` splits on both `|` and space). The equivalence is pinned by the standing test `composite_gravity_value_bare_form_takes_effect`.
- **A `wrap_content` container pushes subsequent rows out of the window** (fixed): the parent box measurement used to hard-code 800×600 instead of real available sizes, so a single `height: match_parent` child could push the row box to 600 high. Now handled per "measurement yields, placement still fills" with a deduplicated warning; if you truly want "row height fills the window", set the container `height` to a fixed value or `match_parent`.
- **Three columns with `weight: 25 / 50 / 25` came out neither equal nor proportional** (fixed): in `HLayout`, the main-axis placement of `width: 0` + `weight: N` used "leftover ÷ ΣN" instead of "leftover × N ÷ ΣN" (the vertical axis already had the multiplier), diverging the two axes' semantics ⇒ each column got 1% of the row width. Now both axes share the same formula: `25/50/25` yields `200/400/200` (parent width 800). Golden test `flow_main_axis_weight_is_proportional`. **One tier remains unchanged**: children with only `width: 0` and **no** `weight` attribute still use the equal-split formula (`locate_component`'s weighted-reclaim condition is `has_weight && is_width_zero`; without `weight` it does not take over), typically resulting in near-0 width — a deliberately kept zero-regression guard; fix the authoring by adding `weight`.
- **A `width: 50%` child leaves half a row blank on the right** (fixed): percentages on children of flow / stacking containers were solved twice (the parent first folded `50%` into a slot, then the child's draw stage folded again against the slot), painting a quarter-row width while occupying a half-row slot. Now solved once via `LayoutContext::slot_resolved`, isomorphic to pixel declarations. Golden test `percent_slot_is_resolved_once`.
- **A bound-text `Label` / `Button` with `width: wrap_content` does not resize with text** (short-term tier): the layout layer cannot reach runtime model values, so that axis always uses the constant fallback (Label 100 / Button 80), geometrically identical before and after. It now also emits a process-level deduplicated named `warn` (with a `:` prefix, keyed by "tag name + `id`/`name` + axis"). For a deterministic width, hard-code `width`/`max-width` or allocate via `weight` / percentage from the parent; **the full fix is not done** (it needs an architectural channel to deliver binding values into the layout phase).
- **`flex-wrap` written but no reaction**: check four cases in order (all silently fall back to single line, no error) — ① `flex-wrap: true` not written (default is single line); ② fewer than 2 visible flow-positioned children; ③ the container's **main axis** is unbounded (horizontal `width` / vertical `height` is `wrap_content` or unset ⇒ no "doesn't fit" reference frame); ④ any child uses `weight` or `match_parent` on either axis (v1 judges mutual exclusion for the whole container, no per-line secondary weight pool). Also: `flex-wrap` works only on `HLayout` / `VLayout`; on `BoxLayout` / `GridLayout` it is completely unrecognized.
- **Children accumulating past the container's main axis used to be visible only in a screenshot** (fixed, `advice §4.5`): when the accumulated main-axis length of the children of a fixed-size `HLayout` / `VLayout` exceeds the container's available length, the framework **neither clips nor errors** (clipping is the application's job, via `ScrollView` / container clipping), so a page merely appeared to have "the last cell cut off". The placement loop now emits one `warn` at its end, keyed by widget identity: the container's `Tag(id)`, the overflowing pixel amount, **the first child that falls entirely outside the box**, plus a note when the main axis carries `weight` ("fixed-size children have already squeezed the weighted ones, which are then solved against 0 leftover"). Five noise gates — ① only `HLayout` / `VLayout`; ② the container's axis must be **bounded** (`wrap_content` / unset means the container itself grows with content, so nothing overflows); ③ no report when `flex-wrap` is active (the overflow is already absorbed by line breaking, while the cursor still accumulates to the single-line total — without this gate, correctly wrapping pages would be misreported); ④ overflow ≤ `max(1px, 2% of the axis)` is silent (`wrap_content` text-width estimation error and the trailing `space` both land in this band); ⑤ the dedup key is "container tag + `id`/`name` + axis", so a site reports once per process (**never** the parse-time counter `Component::id`, which would make the table unbounded and spam every frame). Standing tests: `flow_overflow_names_the_container_that_overflows` and six more.
- **`col-span` / `auto-fit` / `flow` written but no reaction**: these three groups are consumed only by `GridLayout`'s layout branch; check in order — ① the parent is not a `GridLayout` (on `HLayout` / `VLayout` / `BoxLayout` completely unrecognized, no error); ② `auto-fit: true` without `min-cell-width` (or set to `0px`) ⇒ the whole `auto-fit` is treated as undeclared and columns still come from `columns`; ③ container width undefined (`wrap_content` or unset) ⇒ derivation degrades to a single column, looking like "`auto-fit` did nothing"; ④ `rows` explicitly written ⇒ it remains a hard rule, overflowing children keep flowing down (consistent with old behavior, not a defect). Also: a spanning child's size is "cells × cell size + (cells−1) × `space`"; with `column-width` / `row-height` fixed values, spans accumulate by the fixed values rather than the equal-division result.

### Implementation Locations

- Shared contract: `huiyu-gui-core/src/component/widget/layout_util.rs` (`attr_px` / `attr_weight` / `is_match_parent` / `is_hidden` / `padding` / `visible_children` / `visible_slice` / `gap_total` / `size_or`)
- Main-engine same source: `huiyu-gui-ui/src/tree/locate.rs` (`get_padding` / `is_hidden_component`)
- **Single outlet** for alignment and distribution: `huiyu-gui-ui/src/tree/locate.rs` (`gravity_pair` / `effective_h_align` / `effective_v_align` / `child_h_align` / `child_v_align` / `h_align_shift` / `v_align_shift` / `justify_mode` / `justify_lead_gap` / `translate_result`); the vocabulary source is the `Gravity` enum in `huiyu-gui-ui/src/style/gravity.rs`
- Wrapping: `huiyu-gui-ui/src/tree/locate.rs` (`flex_wrap_enabled` / `line_spacing` / `flow_wrap_plan` / `flow_wrap_active` / `flow_children` / `flow_line_uses`) — the placement loop (`calculate_children_layout`) and `wrap_content` size estimation (`content_size_with_context`) **share the same `flow_wrap_plan`**; the two paths must agree on line breaks, otherwise box height and content diverge and overflow
- Main-axis overflow observability (`advice §4.5`): `flow_overflow_over_main` (pure threshold judgement), `note_flow_straggler` (names the first child that lies entirely outside) and `warn_flow_overflow_once` + `FLOW_OVERFLOW_WARNED` (dedup table, same key convention as `warn_wrap_pool_once`), all in `huiyu-gui-ui/src/tree/locate.rs`. There is exactly **one** call site, at the end of the `calculate_children_layout` placement loop, and it **only diagnoses — it changes no geometry**: the framework will not clip page content on the page's behalf; use `ScrollView` when scrolling is wanted
- `wrap_content` child contribution to measurement: `huiyu-gui-ui/src/tree/locate.rs`'s `wrap_child_extent` (the sole data entry, containing the `warn_wrap_pool_once` deduplicated warning) — all four child-measurement sites in the container arms go through it; **never** pass a hard-coded available size into them
- Single percentage resolution: `LayoutContext::slot_resolved` (set true only in the flow placement loop and `calculate_box_layout`) + `is_percent_declared` + the slot branch of `calculate_position_and_size`; all other entries keep `false` ⇒ bit-for-bit unchanged
- Main-axis `weight` proportionalization: the `width` → `Some(AttrValue::Number)` zero-value branch of `flow_child_size` (reads `child.attributes.get("weight")` to decide whether to multiply by `w / ΣN`), same formula as the vertical `height` branch
- Bound-text fallback warning (short-term tier): `is_bound_text_declared` + `warn_bound_wrap_once` + `BOUND_WRAP_WARNED` (dedup key same as `warn_wrap_pool_once`, excluding the parse-time counter `Component::id`)
- Padding read-point consolidation: `scrollview.rs`'s `get_container_padding` (:5960) and `calc_grid_child_positions` (:6143), `table.rs`'s `cell_tag_hpad` (:2614), `widget_trait.rs`'s `Popup` factory arm (:18211) — all four delegate to `layout_util::padding`; **never write a second** `attributes.get("padding")`. New self-drawn containers reading padding must call the same outlet; when vertical differences need a multi-value field (e.g. `Popup.padding`), extend the field before consuming four values
- Container-side call surface: `layout_util.rs`'s `h_shift` / `v_shift` / `self_h_align` / `justify` — these four are **thin forwards adapting parameter shapes only**, never parsing attribute values. New containers needing alignment or distribution must call here, **not** write another `attributes.get("h-align")`
- Wired: `List` / `Tree` / `Table` row templates, `Tab` page templates, `ScrollView`'s `HLayout` / `VLayout` content templates, `Dialog` / `Drawer` / `FloatLayout` content areas (including implicit-flow host nodes), `Splitter` panel content flows. Each category has a "container `gravity` takes effect" golden test pinning it (`row_gravity_shorthand_shifts_child_cross_axis`, `page_template_gravity_shifts_child_cross_axis`, `host_gravity_shifts_implicit_flow_children`, `host_and_container_gravity_shift_content_children`, `content_template_gravity_shifts_child_cross_axis` etc.); main-axis distribution is additionally pinned by two golden tests for "same problem as the main engine" and "mutually exclusive with `weight`" (`List` row template `row_justify_content_distributes_main_axis_slack`, `Drawer` implicit flow `host_justify_content_distributes_implicit_flow_slack`). The N/A list's coverage is back-traced by `catalog.rs` gate ⑭ `every_universal_attr_has_a_consumption_point`

## Related Components

- [ScrollView](scrollview.md)
- [Table](table.md)
- [List](list.md)
- [Tree](tree.md)
- [Tab](tab.md)
- [Dialog](dialog.md)
- [Drawer](drawer.md)
- [FloatLayout](float_layout.md)
- [Splitter](splitter.md)
- [PathLayout](path_layout.md)
- [Divider](divider.md)
- [Conditional Branch Directive conditionalBranch](conditional_branch.md) (`if` / `else-if` / `else` folded into mutually exclusive sibling visibility via `hidden`)

## StackLayout in data rows

List/Tree/Table row templates and Table cell templates may contain StackLayout. current is resolved per row before the shared layout engine expands it; rendering and child hit testing share geometry. Internal widget layout changes are collected and reflowed after releasing widget locks, with runtime state restored.
