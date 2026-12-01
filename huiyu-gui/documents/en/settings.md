# Settings persistence

## Overview

Settings is a process-level key/value store for persisting a small number of application
preferences (counters, toggles, recent text, etc.) **across sessions**.

- Data layer: [`huiyu-gui-common/src/settings.rs`](../../../huiyu-gui-common/src/settings.rs) — in-memory table + atomic file write + throttling, pure std with zero dependencies.
- Facade: [`huiyu-gui-core/src/common/global_api.rs`](../../../huiyu-gui-core/src/common/global_api.rs) — the `settings_*` family (feature-gated).

**Cross-platform in one sentence**: desktop writes a file and genuinely persists across sessions;
Web / Android / iOS use an **in-memory fallback** (available within the process, not persisted
across sessions; `load` / `flush` are no-ops). The predicate `settings_persistent()` reports which
tier the current platform is on.

---

## 1. Facade API

| Function | Signature | Description |
|----------|-----------|-------------|
| `settings_init` | `pub fn settings_init(app_id: &str)` | Resolve the config directory from `app_id` and fix the target file; **desktop** tries to read an existing file. Call once during `configure`. |
| `settings_get` | `pub fn settings_get(key) -> Option<Value>` | Read a key (returns the exact `Value` written during the session). |
| `settings_set` | `pub fn settings_set(key, value: Value)` | Write a key, **marks dirty only** — the flush time is decided by throttling or `settings_flush`. |
| `settings_remove` | `pub fn settings_remove(key) -> Option<Value>` | Remove a key and return its old value (dirty only when something was really removed). |
| `settings_flush` | `pub fn settings_flush() -> bool` | Force a flush (desktop writes the file; other platforms are no-ops returning `false`). |
| `settings_persistent` | `pub fn settings_persistent() -> bool` | Whether the current platform genuinely persists across sessions (desktop `true`, Web/Android/iOS `false`). |
| `settings_keys` | `pub fn settings_keys() -> Vec<String>` | All keys, sorted (for diagnostics / iteration). |

`Value` is [`huiyu_gui_common::Value`](../../../huiyu-gui-common/src/value.rs) (Bool, integers of
various widths, F32/F64, Char, String, Array).

## 2. Config directory (derived from std env, pure Rust)

| Platform | Directory |
|----------|-----------|
| **Windows** | `%APPDATA%\<app_id>` |
| **macOS** | `$HOME/Library/Application Support/<app_id>` |
| **Linux** | `$XDG_CONFIG_HOME/<app_id>`, or `$HOME/.config/<app_id>` when unset |

The target file is `<config dir>/settings.toml`. If the environment variable cannot be resolved,
a relative `<app_id>` path is used. `settings_init` only fixes the path and does not create the
directory; the directory is created with `create_dir_all` on the **first flush**. Non-desktop
platforms never touch the filesystem; `config_dir` is diagnostic only.

## 3. File format: minimal typed flat-TOML (no third-party dependencies)

One `key = value` per line, parsed and written **by type** (shares the `scan_quoted` primitive with
the i18n catalog; deviation 2):

```toml
"count" = 7
"pi" = 3.14
"flag" = true
"name" = "hui yu"
```

- Write: integers are written bare; `F32`/`F64` include a decimal point (`{:?}` → `2.0`, not `2`);
  strings and chars are quoted with `\\`, `\"`, `\n`, `\t` escaped.
- Read (**normalised to four types**): quoted string ⇒ `String`, `true`/`false` ⇒ `Bool`, integer ⇒
  `I64`, decimal ⇒ `F64`, other bare text ⇒ lenient `String` (a hand-edited bad value does not
  block the whole table).
- Keys, bad lines, comments: lines without `=` are silently skipped; lines starting with `#` and
  blank lines are ignored; a trailing `#` is **not** a comment (source values may contain `#`).

> Within a session `get` returns the exact `Value` passed to `set`. **Read back across sessions** is
> normalised as above (e.g. writing `I32(7)` reads back as `I64(7)`).
> `Array` is not in this release's persistence surface: its string representation is written and
> reads back as a normalised `String` (a deliberate minimal-subset trade-off, deviation 1).

## 4. Atomic writes and throttling

- **Atomic write**: write `<name>.toml.tmp` first, then `fs::rename` atomically replaces the target
  (criterion: still parseable if killed mid-write, no leftover `.tmp`).
- **Throttling**: `set` only marks dirty and records; `maybe_flush()` flushes only when at least
  `800ms` have elapsed since the last flush; `flush()` forces a flush, refreshes the baseline and
  clears the dirty bit. `flush_if_needed(since)` lets tests bypass the threshold with `since=0`.
- On a clean store (not dirty), both `maybe_flush` and `flush_if_needed` **do not write and return
  `false`**.

## 5. Cross-platform behaviour (fixed: available / degraded / N/A)

| Platform | In-memory read/write | Cross-session persistence | `load` / `flush` |
|----------|----------------------|---------------------------|------------------|
| **Desktop** | ✅ available | ✅ `FILE_BACKEND=true`, writes `<config dir>/settings.toml` | ✅ real file IO |
| **Web / Android / iOS** | ✅ available (in-process) | ❌ **degraded**: not persisted across sessions | ⚠ `no-op` (`load` / `flush` return `false`) |

No `StorageOps` capability slot is added in this release (registered as optional follow-up); mobile
and Web are pure in-memory and lose state on exit. The demo page reports this honestly as
"not persisted across sessions on this platform".

## 6. Deviations

1. `.toml` uses a hand-written minimal flat subset, with no `toml` / `serde` dependency (shares the
   reader/writer with i18n to keep dependencies and wasm size minimal).
2. **Only desktop writes to disk**; Web / Android / iOS are registered as "in-memory degraded, not
   persisted across sessions" (no `StorageOps` slot in this release).

---

## See also

- [Internationalisation](i18n.md) (shares the minimal flat-TOML read/write primitive)
- [Application entry](application.md)
- Example: `huiyu-gui-example` → `ac/settings` (counter + text written, read back after restart;
  non-desktop platforms honestly show no persistence)
