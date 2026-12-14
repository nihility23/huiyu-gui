# Image

## Overview

`Image` loads and displays pictures with several scaling / fill modes (`fit`), aligned with CSS
`object-fit` semantics.

## Code examples

### Basic usage

```qml
Image {
    width: 160px
    height: 120px
    src: "assets/image/a.jpg"
    fit: fill
}
```

### Rounded corners and border

```qml
Image {
    src: "assets/image/b.png"
    width: 160px
    height: 120px
    fit: cover
    border-radius: 8px
    border-color: #888888
    background-color: #2a2a30    # background for letterbox areas; when omitted, nothing is painted once the bitmap is ready
}
```

### Fill modes

```qml
Image { src: "assets/image/a.jpg" fit: contain }
Image { src: "assets/image/a.jpg" fit: cover }
Image { src: "assets/image/a.jpg" fit: fit-width }
Image { src: "assets/image/a.jpg" fit: none }   # original size, centred, cropped outside the container
```

## Icon

`Icon` is the semantic tag for a "monochrome icon slot" and renders from the **same source** as
`Image` — at build time it reuses the very same `Image` instance and the whole decode / scale /
cache / render pipeline, without duplicating a second drawing path for icons. The only difference
is the default `fit`:

| Item | Image | Icon |
|------|-------|------|
| Default `fit` | `fill` | `contain` (`Icon { src, tint }` works out of the box) |
| Everything else | — | Exactly the same semantics as `Image` |

```qml
Icon { src: "assets/image/icons/star.svg" tint: "#FF7A29" width: 20px height: 20px }
Icon { src: "assets/image/add-2.png" tint: "#409EFF" rotate: 90 }
```

Supported attributes: `src`, `fit` (contain / cover / fill / fit-width / fit-height / scale-down /
none, unknown values fall back to `contain`), `tint`, `rotate` (degrees), `border-radius`,
`background-color`, `border-color`, `box-shadow`; background painting, remote sources, caching and
invalidation exits are shared with [Image](#image-attributes) (see below). Direct SVG rendering
(resvg) and `tint` recolouring apply here as well.

## Image attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `src` | Image path; a plain `http://` URL is fetched by the built-in native HTTP client (see "Remote http sources") | string | — | — |
| `fit` | Scaling / fill mode | string | see below | fill |
| `border-radius` | Corner radius | number (px) | — | — |
| `border-color` | Border colour | string | colour value | — |
| `background-color` | Background for letterbox areas; **when the bitmap is ready, omitting it paints nothing**, see "When the background is painted" | string | colour value | — |

### `fit` values

| Value | Description |
|-------|-------------|
| `fill` | stretch to fill (may distort) |
| `contain` | scale proportionally, show the whole image (letterbox) |
| `cover` | scale proportionally, crop to fill |
| `fit-width` | fit by width |
| `fit-height` | fit by height |
| `scale-down` | smaller of `contain` and the original size |
| `none` | original size, no scaling, centred; out-of-bounds parts are clipped |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## When the background is painted

`Image` paints a background rectangle only when **necessary**, in three states:

| Bitmap state | `background-color` | What is painted |
|--------------|--------------------|-----------------|
| ready | omitted | **no background at all**, only the bitmap (letterbox shows the parent container's background) |
| ready | explicitly declared | declared background first, then the bitmap (visible in `contain` / `none` letterbox areas) |
| not ready / load failed | any | one default placeholder background (dark grey) plus `Loading...` / `Load failed` text |

Before this change a built-in dark grey background was always painted, so icon cut-outs (PNG
transparent regions and 1px transparent edge bands) showed a grey ring and business code had to add
`background-color: transparent` everywhere. Now "omitted" and "declared transparent" are
equivalent once the bitmap is ready, but the placeholder is still painted **before the first frame
decodes**, so large-image swaps do not flash the parent background. If a permanent background is
wanted (for example a framed container), declare `background-color` explicitly.

Gate test: `decoded_image_does_not_paint_default_backdrop` in `image.rs` (five shape-count cases).

## Remote http sources

`src` accepts a remote `http://` URL in addition to a local / embedded resource path. The framework
fetches the bytes with its own minimal pure-Rust HTTP/1.1 GET client (`common::http_fetch`, no
dependencies) and then runs the exact same SVG / bitmap decode pipeline as a local file; the decoded
bitmap is cached in the process-level decode cache keyed by the URL string.

Limits (deliberate, to keep the framework C-free):

- **Plain `http://` only.** `https://` has no TLS backend here (rustls' default crypto implies C),
  so it is honestly reported as a load failure. Serve remote images over `http://`, or embed them.
- **Native targets only** (desktop / Android / iOS). On Web (wasm32) there is no usable `std::net`,
  so a remote URL degrades to a load error there — ship remote images through the host page instead.
- The fetch runs on the `Image` widget's background decode thread, so a slow server never blocks the
  UI; the widget shows `Loading...` until bytes arrive, then swaps in.

```qml
Image { src: "http://192.168.1.10:8099/uploads/avatar.png" fit: cover }
```

## Image cache and hot replacement

The framework maintains two **process-level** caches keyed by `src` path, both **path-string only**
(no mtime / file size check):

| Cache | Key | Budget | Purpose |
|-------|-----|--------|---------|
| decode cache | source path | 64 MB (FIFO eviction over budget) | decode an image only once even if many widgets reference it or a whole-tree rebuild occurs |
| scale cache | (source path, target physical width/height) | 48 MB (same policy) | reuse resampled + premultiplied bitmaps across whole-tree rebuilds, making second page entry nearly free |

This creates an unavoidable constraint: **overwriting a file in place still shows the old picture**.
Decoding a large image to RGBA8 can be tens of times larger than the file (a 2346x1911 PNG: 210 KB
file → 17.9 MB bitmap), so do not try to dodge this with temporary filenames either — that merely
pins old images in the cache at full RGBA cost until FIFO eviction, and the old path can never be hit
again.

### Invalidation exits

```rust
// 1. Single image: call immediately after writing, with exactly the same string as in `src`
let removed = global_api::invalidate_image_cache("assets/image/avatar.png");

// 2. Whole directory: batch export / resource pack swap (`\` equals `/`, trailing slash optional)
global_api::invalidate_image_cache_prefix("assets/image");

// 3. Everything: one-shot action such as a full theme switch
global_api::clear_image_cache();
```

| Exit | Returns | Notes |
|------|---------|-------|
| `invalidate_image_cache(path)` | number of removed entries (decode 0/1 plus scale entries for each size) | 0 is normal: the path was never successfully loaded |
| `invalidate_image_cache_prefix(dir)` | same | **empty prefix is a safe no-op** (returns 0 and warns); use 3 to clear everything |
| `clear_image_cache()` | same | also clears the "warn only once on load failure" dedup registry |
| `image_cache_paths()` / `image_cache_bytes()` | cached path list / decode cache byte usage | diagnostics: find which image still holds an old decode |

::: warning Invalidation clears global tables but does not replace widgets already on screen
Each `Image` also holds a per-widget decode / scale cache (cleared only on `set_src`). For a same-name
overwrite, the full pattern is "**invalidate first, then push `src` once more**" (re-call `set_src`,
or assign a new value to the bound field):

```rust
global_api::save_bytes(&path, &png).await?;
global_api::invalidate_image_cache(&path);
self.avatar_path = path.clone();          // binding replay ⇒ the screen really swaps the picture
```

If the path is **currently decoding in the background** (`image_is_decoding(&path) == true`), no
manual trigger is needed: the decode thread notices its result was invalidated, decodes again and
wakes a redraw. Invalidation also increments a generation number, so any in-flight result that
"decoded across an invalidation" is returned to the caller but not written back to the cache,
preventing bytes read **before** the overwrite from being treated as the new picture.
:::

### Bypassing the path cache: feed bytes

Images whose content changes every time (QR codes, CAPTCHAs, live frames) should not use the path
cache; feed bytes directly:

```rust
// Automatically marks the host widget dirty when hit; returns whether the widget was found (no manual update_region)
global_api::with_widget_by_id::<Image, _>("qr", |img| img.load_from_bytes(png_bytes));
```

`load_from_bytes` is a **public exit** (not an internal trick): it bypasses both global tables and
changes only this widget's pixels, but decodes synchronously on the UI thread, so it suits only
small images. For large images, decode on your own background thread first and push the bytes, or
write to disk and use `src` + invalidation.

Gate tests: `same_path_stays_stale_until_invalidate`, `invalidate_prefix_clears_only_that_directory`,
`decode_cache_evicts_fifo_over_budget`, `invalidate_resets_failure_dedup` in `asset_image.rs`, and
`scaled_cache_invalidation_targets_by_path` in `image.rs`.

## Related components

- [Label](label.md)
- [Loading](loading.md)
