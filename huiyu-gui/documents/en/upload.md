# Upload

## Overview

`UploadComponent` provides a drag-and-drop / click upload area, shows a status hint, draws a
progress bar and percentage while uploading, and shows a red error message on failure. It tracks
`Idle / Uploading / Success / Error / Canceled` through `UploadStatus` and maintains the uploaded
file list plus limits (maximum file count, per-file size, allowed extensions).

::: warning
Upload **is a DSL component**: it can be declared directly in `.ui` files and can also be built
and driven through the Rust API. DSL attributes: `width` / `height` (when omitted, width is at
least 200 and height at least 120), `max-files`, and `accept` (comma-separated extensions, for
example `"png,jpg,jpeg"`). File reading and network transfer must still be implemented by the
caller; the component only manages state and presentation.
:::

## DSL usage

```
Upload { width: 280px height: 100px accept: "png,jpg,jpeg" max-files: 1 }
```

## Rust example

```rust
use huiyu_gui_core::component::widget::upload::{UploadComponent, UploadStatus};

let mut up = UploadComponent::new(20.0, 20.0, 320.0, 180.0);
up.max_files = 5;
up.max_file_size = 5_000_000;
up.set_allowed_extensions(vec!["png", "jpg", "pdf"]);

// Add a file (exceeding max_files writes error_message and returns false)
if up.add_file("report.pdf") {
    up.start_upload();          // Uploading, progress reset
    up.set_progress(45.0);      // Update progress (clamped to 0..100)
    up.complete();              // Success, progress set to 100
}

// You can also set error / cancel / clear explicitly
// up.error("network failed");
// up.cancel();
// up.clear();

up.render(render);
```

## UploadComponent fields

| Field | Description | Type | Default |
|-------|-------------|------|---------|
| `x` / `y` | Top-left corner | f32 | passed to `new` |
| `width` / `height` | Component size | f32 | passed to `new` |
| `status` | Current upload state | `UploadStatus` | `Idle` |
| `is_focused` | Whether focused (blue border) | bool | `false` |
| `is_dragging` | Whether a drag is hovering (highlighted background / border) | bool | `false` |
| `is_hovered` | Whether the mouse is over the component | bool | `false` |
| `upload_progress` | Upload progress (0..100) | f32 | `0.0` |
| `uploaded_files` | Added file names | `Vec<String>` | `[]` |
| `max_files` | Maximum number of files | usize | `10` |
| `max_file_size` | Per-file size limit in bytes | u64 | `10_000_000` |
| `allowed_extensions` | Allowed file extensions | `Vec<String>` | `[]` (unrestricted) |
| `error_message` | Error text | `Option<String>` | `None` |

## UploadStatus variants

| Variant | Hint text |
|---------|-----------|
| `Idle` | Drop files here or click to upload |
| `Uploading` | Uploading... |
| `Success` | Upload complete! |
| `Error` | Upload failed |
| `Canceled` | Upload canceled |

## UploadComponent API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(x, y, width, height)` | Create the component | `UploadComponent` |
| `set_allowed_extensions(extensions)` | Set allowed extensions, e.g. `["png","jpg"]` | — |
| `add_file(filename)` | Add a file; writes an error and returns `false` if over `max_files` | bool |
| `remove_file(index)` | Remove a file by index | — |
| `clear()` | Clear the file list, reset to Idle with 0 progress and no error | — |
| `start_upload()` | Enter Uploading and reset progress to 0 | — |
| `set_progress(progress)` | Set progress (clamped to 0..100) | — |
| `complete()` | Set Success and progress 100 | — |
| `error(message)` | Set Error and record the message | — |
| `cancel()` | Set Canceled | — |
| `render(render)` | Render background, border, status text, progress bar and error | — |

::: warning
- `max_file_size` and `allowed_extensions` are only stored as fields; `add_file` does **not**
  validate size or extension. Implement validation in the caller.
- The progress bar and percentage text are drawn only when `status == Uploading`.
- Background changes with interaction state: dragging `rgb(70,100,150)`, hover
  `rgb(60,60,70)`, normal `rgb(50,50,55)`; the border is blue `rgb(100,150,250)` when focused or
  dragging. Colours can be overridden via attributes: `bg-color` / `bg-hover-color` (backgrounds), `border-color` / `border-active-color` (borders), `icon-color` / `icon-hover-color` (icons), `hint-color` (hint text). Undeclared attributes keep their built-in defaults.
:::

## Related components

- [FileDialog](file_dialog.md)
- [Progress](progress.md)
- [Button](button.md)
