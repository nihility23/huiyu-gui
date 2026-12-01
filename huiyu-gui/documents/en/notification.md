# Notification

## Overview

A notification floats in a window corner and stays until it closes automatically; it is typically
used for system-level messages. Notifications are overlays and do not scroll with a ScrollView. The
Rust API is the recommended way to show one.

## Code examples

### Basic usage

```rust
use huiyu_gui_core::common::global_api;
use huiyu_gui_core::component::widget::common::MessageType;

#[callback]
async fn notify_info(&mut self) {
    global_api::notification(
        "Info",                                   // title
        "This is an info notification",           // message
        MessageType::Info,                        // type
        3000,                                     // duration in milliseconds
    );
}
```

### Four types

```rust
use huiyu_gui_core::component::widget::common::MessageType;

global_api::notification("Success", "Operation succeeded", MessageType::Success, 3000);
global_api::notification("Warning", "Please note",         MessageType::Warning, 3000);
global_api::notification("Error",   "Operation failed",    MessageType::Error,   3000);
global_api::notification("Info",    "Information",         MessageType::Info,    3000);
```

| MessageType | Meaning |
|-------------|---------|
| `Info` | General information |
| `Success` | Success feedback |
| `Warning` | Warning message |
| `Error` | Error feedback |

### Static `.ui` declaration

A Notification can also be declared in `.ui` (usually for a fixed debug hint).

```qml
Notification {
    x: 620
    y: 60
    width: 320
    height: 120
    title: "Notice"
    message: "This is a static notification."
    type: warning            # info / success / warning / error
    duration: 5000
    position: top-right      # top-right / bottom-right / top-left / bottom-left / top-center / bottom-center
    show-close: true
    visible: true
}
```

## Rust API

| Method | Description |
|--------|-------------|
| `global_api::notification(title, message, message_type, duration_ms)` | Shows a notification in the current window's overlay layer at the default position (top-right). |
| `global_api::notification_with_position(title, message, message_type, duration_ms, position)` | Same, with an explicit six-way position: `NotificationPosition::{TopRight, BottomRight, TopLeft, BottomLeft, TopCenter, BottomCenter}` (enum in `component::widget::notification`). |

```rust
use huiyu_gui_core::component::widget::notification::NotificationPosition;

global_api::notification_with_position(
    "Saved", "File written to disk", MessageType::Success, 2500, NotificationPosition::BottomRight,
);
```

## Notification attributes

| Attribute | Description | Type | Accepted values | Default |
|-----------|-------------|------|-----------------|---------|
| `title` | Notification title | string | — | — |
| `message` | Notification body | string | — | — |
| `type` | Notification type | string | info / success / warning / error | info |
| `duration` | Display duration in milliseconds | number | — | — |
| `position` | Anchor position | string | top-right / bottom-right / top-left / bottom-left / top-center / bottom-center | top-right |
| `show-close` | Whether to show a close button | boolean | true / false | true |
| `visible` | Whether visible | boolean | true / false | — |

> Universal attributes are listed in [universal_attributes.md](universal_attributes.md) and
> [layout.md](layout.md). Component-specific attributes win on name collisions. Events are listed
> in the `Events` section of each component document and in
> [ReadMe-en §6.1](../../../ReadMe-en.md).

## Related components

- [Dialog](dialog.md)
- [Popup](popup.md)
- [Loading](loading.md)
