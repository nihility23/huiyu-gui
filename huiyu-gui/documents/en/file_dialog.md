# FileDialog

## Overview

`FileDialog` is a modal dialog for opening files, saving files or selecting a directory. It has a
title bar, path bar, file browser area and Open / Cancel buttons; results are returned through
`FileDialogResult`.

::: tip DSL support
`FileDialog` **is a DSL component** and can be declared with the `FileDialog` tag in `.ui` (default
size 480 x 360). The file list is currently example placeholder content (`..`, `example.txt`); real
browsing logic must be wired separately.
:::

### DSL usage

Declared hidden by default and shown by `global_api::show_file_dialog_by_ui_name` (registering a
modal overlay):

```qml
Window {
    # ... page content
    FileDialog {
        title: "Open file"
        mode: "open"
        filters: "*.txt,*.png"
    }
}
```

```rust
#[callback]
async fn pick_file(&mut self) {
    huiyu_gui_core::common::global_api::show_file_dialog_by_ui_name(&self.ui_name);
}
```

## FileDialog DSL attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `x` / `y` | Dialog position (relative to the window) | number (px) | — | — |
| `width` / `height` | Dialog size (falls back to default when ≤ 1) | number (px) | — | 480 x 360 |
| `title` | Title bar text | string | — | `"Select File"` |
| `mode` | Operation mode | string | open / save / directory | open |
| `filters` | Comma-separated file filters (each becomes `add_filter`) | string | e.g. `"*.txt,*.png"` | empty |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions.

## Code examples

### Constructing an open-file dialog

```rust
let mut dlg = FileDialog::new(100.0, 80.0, 500.0, 360.0)
    .with_mode(FileDialogMode::Open)
    .with_title("Open file");
dlg.add_filter("*.txt");
dlg.add_filter("*.png");
dlg.show();
```

### Directory selection / save

```rust
let mut dir_dlg = FileDialog::new(100.0, 80.0, 500.0, 360.0)
    .with_mode(FileDialogMode::Directory);
let mut save_dlg = FileDialog::new(100.0, 80.0, 500.0, 360.0)
    .with_mode(FileDialogMode::Save);
```

### Setting and reading the result

```rust
// after user confirmation
dlg.set_result_ok("/path/to/file.txt");
// or cancel
dlg.set_result_cancel();

match dlg.result.take() {
    Some(FileDialogResult::Ok(path)) => { /* use path */ }
    Some(FileDialogResult::Cancel) => { /* cancelled */ }
    None => {}
}
```

## FileDialog API

| Method | Description | Returns |
|--------|-------------|---------|
| `new(x, y, width, height)` | Create a dialog, default mode `Open`, title `"Select File"`, modal | `FileDialog` |
| `with_mode(mode)` | Set operation mode (chainable) | `Self` |
| `with_title(title)` | Set title (chainable) | `Self` |
| `add_filter(filter)` | Append a file filter such as `"*.txt"` | — |
| `show()` | Show and clear the previous result | — |
| `hide()` | Hide the dialog | — |
| `set_path(path)` | Set the current browsing path | — |
| `set_result_ok(path)` | Set a confirmed result and hide | — |
| `set_result_cancel()` | Set a cancelled result and hide | — |
| `render(render)` | Draw the dialog | — |

## Fields

| Field | Description | Type | Default |
|-------|-------------|------|---------|
| `mode` | Operation mode | `FileDialogMode` | `Open` |
| `title` | Title | `String` | `"Select File"` |
| `current_path` | Current browsing path | `String` | `"."` |
| `selected_path` | Selected path | `Option<String>` | `None` |
| `filters` | Filter list | `Vec<String>` | empty |
| `is_modal` | Whether modal | `bool` | `true` |
| `result` | Operation result | `Option<FileDialogResult>` | `None` |

## Enums

**FileDialogMode**: `Open` (open file) / `Save` (save file) / `Directory` (select directory).

**FileDialogResult**: `Ok(String)` (selected path) / `Cancel`.

::: warning
- In modal mode a translucent black mask is drawn beneath the dialog.
- The confirm button text varies by mode (the current render sample says "Open").
:::

## Native file picking (non-DSL, `global_api`)

In addition to the `.ui` `FileDialog` self-drawn overlay, all four targets expose native file panels
(desktop `rfd`, Web `<input type=file>`, Android / iOS system pickers) through a unified `global_api`
facade:

| API | Description | Returns |
|-----|-------------|---------|
| `pick_supported()` | Whether a usable file-picking backend exists (true on desktop and on targets with an injected capability slot) | `bool` |
| `pick_file(title, filters)` / `pick_files(title, filters)` | Pick one / several files; `filters` is `&[("Images", &["png", "jpg"])]` (extensions without dots, empty means no filter) | `Option<String>` / `Vec<String>` |
| `pick_folder(title)` | Select a directory (`None` when unsupported or cancelled) | `Option<String>` |
| `pick_save_path(title, default_name, filters)` | Pick a save target; pass the returned path to `write_file` | `Option<String>` |
| `open_native(mode, title, filters)` / `open_native_multi(title, filters, multiple)` | Invoke the corresponding native panel for `FileDialogMode::{Open, Directory, Save}`; `save_bytes(target, bytes)` writes the save target | `Option<String>` / `Vec<String>` |
| `write_file(target, bytes)` | Write bytes to a path returned by `pick_save_path` / `open_native(Save)`. **Returns a categorised reason string on failure** (permission denied / path missing / disk full / locked by another process / stale handle), not a bool | `Result<(), String>` |
| `read_file(path)` | Read **bytes** from a path returned by `pick_file` (symmetric to `write_file`) | `Result<Vec<u8>, String>` |
| `read_text(path)` | Same, decoded as UTF-8; non-UTF-8 reason strings include advice (Excel's "Save as CSV" on Chinese Windows defaults to GBK) | `Result<String, String>` |

### Path shapes and availability by target (`pick_*` / `read_*` / `write_file`)

| Platform | `pick_file` returns | Can `read_file` / `read_text` that path? | `write_file` targets |
|----------|---------------------|------------------------------------------|---------------------|
| desktop (Win/mac/Linux) | real absolute path | yes (direct filesystem) | real path from `pick_save_path` |
| Web | `picked://<filename>` (bytes registered in the dynamic asset table) | yes (retrieved from the dynamic table) | only the `save://<token>` handle returned by `pick_save_path`; browsers without File System Access API (Firefox / Safari) return `None` from `pick_save_path` |
| Android | `picked://<filename>` (same) | yes (SAF reads bytes back and registers them) | only `save://<token>` (writable SAF URI) |
| iOS | `picked://<filename>` | yes | **no save panel**: `IosPicker` only implements `pick_open` / `pick_directory`, so `pick_save_path` returns `None` and `write_file` always `Err` (not a write failure — there is no writable target) |

::: warning Only paths the user just selected can be read
On Web / Android / iOS, `read_file` **cannot read arbitrary real paths** (browser and mobile
sandboxes forbid enumerating / opening the disk); such paths return `Err` with an honest "not
supported on this platform" message. To obtain bytes there, call `pick_file` once and read its
returned `picked://...`. Desktop is the only target where "path is bytes".
:::

::: warning Save handles are one-shot
`save://<token>` (Web `FileSystemFileHandle`, Android SAF URI) is valid only within the current
session: after an app restart or the user cancelling in the system panel, `write_file` on it reports
"save target handle is stale" — the only remedy is to call `pick_save_path` again; retrying the
write is meaningless.
:::

```rust
use huiyu_gui_core::common::global_api;

if global_api::pick_supported() {
    if let Some(path) = global_api::pick_file("Select image", &[("Images", &["png", "jpg"])]).await {
        // desktop: real absolute path; Web/Android/iOS: virtual `picked://...`, usable directly as Image src
        // reading bytes needs no std::fs (which does not exist on wasm); one entry for all targets
        match global_api::read_file(&path).await {
            Ok(bytes) => { /* ... */ }
            Err(e) => tracing::error!("read failed: {e}"),   // categorised reason string, safe to display
        }
    }
}

// Export: pick a target first, then write bytes. Err distinguishes disk full / permission / locked / stale handle
if let Some(target) = global_api::pick_save_path("Export cases", "cases.csv", &[("CSV", &["csv"])]).await {
    if let Err(e) = global_api::write_file(&target, csv.as_bytes()).await {
        global_api::notification("Export failed", &e, MessageType::Error, 3000);
    }
}
```

> `open_native`, `save_bytes` and `FileDialogMode` are re-exported by the `global_api` facade; no
> deep path into `component::widget::file_dialog` is needed. The two native APIs are `async` and
> must be `.await`ed inside an async callback (`#[callback] async fn`).

## Related components

- [Dialog](dialog.md)
- [MessageBox](message_dialog.md)
