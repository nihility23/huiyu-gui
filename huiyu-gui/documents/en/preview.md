# Preview (document preview)

## Overview

The Preview component renders the document pointed to by `src` (`pdf` / `word` / `excel` / `markdown`) into **real visual page bitmaps** and draws them into the component's own rectangle — **exactly the same software-rendering model as** [Image](image.md) / [Video](video.md): a background thread rasterises a page into an RGBA bitmap, and the UI thread blits it via `render.draw_shape(Shape::Image)` into the software framebuffer. **No platform-native view is involved.**

It implements the `Widget` trait, can be declared through the `Preview` tag in a `.ui` file, occupies a rectangle in the layout, and ships with **built-in pagination** (mouse wheel / toolbar ‹ › / keyboard PageUp·PageDown·Home·End).

The component **body is always compiled** (the DSL parses and layout participates regardless of platform or feature combination); all variation lives in `preview_backend`:

- **`preview` feature off, or a non-desktop platform (Web / Android / iOS)**: the backend is `preview_backend_stub`, `render_page` always returns `None`, so Preview degrades to a **placeholder colour block + a hint line**, with zero regression;
- **Desktop (Windows / macOS / Linux) with the `preview` feature on**: it dispatches by `src` extension (or an explicit `type`) to the matching pure-Rust backend and renders real pages.

::: tip Why software-rendered rather than a native view
Unlike [Html](html.md), which overlays a native system WebView layer, Preview rasterises each page into a bitmap and **draws it into the framework's own canvas**. It therefore naturally participates in software clipping, rounded corners, masks and ScrollView translation, without the "always on top, cannot be occluded" limitations of an overlay layer. The trade-off is that all layout/rendition happens on the CPU, so fidelity depends on each backend.
:::

## Example

### Declaring a preview in the UI

```qml
# Preview a PDF (real rendition only on desktop + preview feature)
Preview {
    id: "doc"
    src: "assets/docs/demo.pdf"
    width: match_parent
    height: 0
    weight: 1
    show-toolbar: true
    @change: "on_page_change"   # fn on_page_change(&mut self, event: &Event)  fired on page change, value = current page
    @load: "on_doc_load"        # fn on_doc_load(&mut self, event: &Event)     flushed once after the first page is fetched
}

# Binding-driven source swap: change the doc_src field to re-render
Preview {
    src: {{doc_src}}
    fit: contain
    width: match_parent
    height: 360px
}

# Use `type` to override dispatch when the extension is unreliable
Preview {
    src: "assets/files/report"   # no extension
    type: "word"                 # force the Word (docboss) backend
    width: match_parent
    height: 360px
}
```

### Driving it at runtime

`src` supports `{{}}` bindings: when the host view changes the bound model field to a new document path, the framework pushes it through `set_attr("src")` → `set_src`, which detects the kind, clears the held page, and starts a background render on the next `render`. The `type` field can explicitly override the backend dispatch.

A complete runnable example lives in `huiyu-gui-example` under `ac/preview` (the "Preview" card in the launcher, with a bundled Markdown sample and a "Pick file…" button that opens any local document).

## Preview attributes

| Attribute | Description | Type | Values | Default |
|------|------|------|--------|--------|
| src | Document source: a bundled resource relative path (`assets/docs/x.pdf`) or a local absolute path. Supports `{{}}` binding; empty = unspecified (nothing rendered) | string | — | empty |
| type | Explicitly overrides backend dispatch (use when the `src` extension is unreliable). Case-insensitive; an unknown string keeps the extension-detected kind | string | `pdf` / `word`(`doc`/`docx`) / `excel`(`xls`/`xlsx`/`xlsm`) / `markdown`(`md`) | detected from `src` extension |
| fit | How the page bitmap is scaled inside the rectangle | string | `contain` / `cover` / `fill` / `fit-width` / `fit-height` / `none` | `contain` |
| page | Initial / current page (**0-based**, clamped to `[0, total-1]`). Supports `{{}}` binding; the component writes it back and reports it via `@change` on page turn | number | ≥ 0 | 0 |
| show-toolbar | Whether to show the bottom pagination bar (28 logical px tall, `‹ current / total ›`, tap left/right third to page) | bool | true / false | false |
| background-color | Placeholder background: shown when the document is empty / loading / failed / feature off | color | colour value | `#eef1f6` |

Geometry `width` / `height` / `weight` behave as with other components. Pages are rasterised at **physical pixels** (converted by the window `scale_factor`) to avoid blurry upsampling.

### Events (`@event: "callback"`)

| Event | When | Payload (`event.value`) |
|------|------|------|
| `@change` | After each successful page turn (wheel / toolbar / keyboard) | Current page (0-based, string) |
| `@load` | Flushed once after a source's **first** page is fetched (reset on `src` change, not re-fired on paging) | Current page string |

```qml
Preview {
    src: {{doc_src}}
    show-toolbar: true
    @change: "on_page_change"   # fn on_page_change(&mut self, event: &Event)
    @load: "on_doc_load"        # fn on_doc_load(&mut self, event: &Event)
}
```

> ⚠ `@load` is **best-effort**: only a `RenderRequest` can wake the UI, and the request posted after a background render lets `render` pick up the page and set `pending_load`; the `@load` event itself is flushed on the **next interaction** (wheel / click / key). This matches Video semantics — report once when the first screen is ready, no pure background push.

## Pagination and interaction

Preview has three paging methods, hit-tested against the component's absolute rectangle:

- **Mouse wheel**: scrolling over the preview rectangle pages up/down; clamped at the ends.
- **Toolbar** (`show-toolbar: true`): a bottom `‹ current / total ›` bar; tap the left third for the previous page, the right third for the next.
- **Keyboard** (when focused): `PageUp` / `PageLeft` previous, `PageDown` / `PageRight` next, `Home` first, `End` last, `↑` / `←` previous, `↓` / `→` next.

`total_pages` is reported by the backend on the first page fetch (exact for PDF/Word, virtual pagination by display height for Markdown). Page content is rendered lazily: only the visible page is rasterised, not the whole document, so memory stays bounded for very long documents.

## Rendering and caching model

- **Background thread**: `ensure_page_ready` backfills on a global page-cache hit; on a miss and (desktop + `PREVIEW_ENABLED`) it spawns a background `render_page`, which on completion fills the cache and posts a `RenderRequest` to wake a redraw.
- **Global page cache**: keyed by `(path, kind code, page, target width, target height)`, evicted FIFO under a **byte budget** (~64MB) to avoid unbounded growth.
- **In-flight dedup + failure guard**: only one background task per key process-wide; failed keys are recorded in `FAILED` and never re-spawned frame after frame.

## Backends and platform support matrix

| Platform | Backend | Real rendition | Notes |
|------|------|:------:|------|
| Desktop (Windows / macOS / Linux) | see type table | ✅ | Effective once `preview` (or sub-flags `preview-pdf` / `preview-office` / `preview-markdown`) is on |
| Web (wasm32) | stub | ❌ | No background thread + stub backend, `render_page` always `None` → placeholder + hint |
| Android / iOS | stub | ❌ | Non-desktop targets don't pull the heavy layout/font deps; degrades to placeholder |

When a given sub-feature is off, that kind's backend isn't compiled and Preview degrades to a placeholder for that kind (other enabled kinds are unaffected).

| Document kind | Extensions | Desktop backend | Fidelity | Sub-feature |
|------|------|------|------|------|
| PDF | `.pdf` | zpdf (CPU tiny-skia rendition) | pixel-exact | `preview-pdf` |
| Word | `.doc` / `.docx` | docboss (core read → layout → render_page to RGBA) | high, complex layouts may drift | `preview-office` |
| Excel | `.xls` / `.xlsx` / `.xlsm` | betteroffice-xlsx (raster) | table reconstruction | `preview-office` |
| Markdown | `.md` / `.markdown` | pulldown-cmark parse + custom pagination | full | `preview-markdown` |

> All backends are **pure Rust, no C/FFI**, rasterising via tiny-skia — same lineage as this project's software-rendering stack; no platform-native view is used.

## Related components

- [Image](image.md)
- [Video](video.md)
- [Rich text](richtext.md)
- [HTML web view](html.md)
- [Canvas](canvas.md)

<!-- UNIVERSAL_ATTRS_BEGIN -->

### Universal attributes (all components)

> Quick reference (Chinese + English). Full semantics: [Chinese reference](../zh/universal_attributes.md) / [English reference](universal_attributes.md). Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| Attribute | 说明 | English | Type | Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->
