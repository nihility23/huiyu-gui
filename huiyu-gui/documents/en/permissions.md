# Runtime permissions

## Overview

Runtime permission queries and requests use the platform capability slot `platform::PermissionOps`
on Android; other platforms have no query API and let the OS handle prompts.

| Platform | Backend | Notes |
|----------|---------|-------|
| Android | Core capability slot `platform::PermissionOps`, injected by `huiyu-gui-platform-android` | Query via JNI `Context.checkSelfPermission`; prompt via the shell Activity's static bridge `requestRuntimePermissions` (`runOnUiThread`) |
| Desktop (Windows / macOS / Linux) | Not injected | Effective at install time; macOS TCC prompts are raised by the OS on first access, with no query API |
| iOS | Not injected | Handled by `*UsageDescription` in the shell project's `Info.plist`; the OS prompts on use |
| Web | Not injected | The browser prompts on `getUserMedia` etc. (requires a HTTPS secure context) |

## Packaging options (manifest declarations)

```bash
# configured through the packaging tool / build script
```

| Group | Manifest declaration | Permission type |
|-------|----------------------|-----------------|
| `network` (alias `internet`) | `<uses-permission android:name="android.permission.INTERNET" />` | Normal: granted at install |
| `camera` (alias `cam`) | `CAMERA` + `<uses-feature android.hardware.camera required="false">` | Dangerous: runtime prompt |
| `microphone` (alias `mic`) | `RECORD_AUDIO` + `<uses-feature android.hardware.microphone required="false">` | Dangerous: runtime prompt |

## See also

- [Camera](camera.md)
- [Microphone](microphone.md)
