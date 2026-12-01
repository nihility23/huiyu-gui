# Dialog and overlay components (comparison and selection guide)

> This page summarises the modality, trigger, content form and positioning rules of every
> **dialog / overlay component** in the framework, for [ReadMe-en](../../../ReadMe-en.md) §4.1 /
> §4.5. The full attribute and event list for each component is in the component index at the end;
> this page does not repeat it.
>
> Authoritative source: `is_floating_component` in `huiyu-gui-ui/src/tree/locate.rs`. The ten
> overlay components listed here **do not participate in parent layout**; they are composited over
> the content through a two-stage overlay pass (see [ReadMe-en §3.6](../../../ReadMe-en.md)). They
> must be declared at the `Window` root to be hit by name-based APIs; if placed inside a
> ScrollView fragment in an `update_region` slot, name-based lookup will miss them.

## 1. Component comparison

Differences are in **modality, trigger and content form**:

| Component | Modal | Visibility control | Content form | Positioning | Typical use |
|-----------|-------|--------------------|--------------|-------------|-------------|
| `Dialog` | Yes, mask blocks lower layers | `visible` + `show/hide_dialog_by_ui_name` | **Real interactive children** (held internally, events forwarded down) plus built-in title bar and OK/Cancel buttons | `position` nine-grid (centred by default) | Form confirmation, dialogs requiring a user answer |
| `Drawer` | Yes, mask blocks lower layers | `show/hide_drawer_by_ui_name` | Real interactive children | `placement: left/right/top/bottom`, edge slide-in (left/right full height, top/bottom full width, not nine-grid) | Side filter panels, detail drawers |
| `FloatLayout` | No, clicking outside does **not** close it | `show/hide/toggle_float_layout_by_name` (matched by `name`) | Real interactive children plus blank-area dragging, handle resizing, edge snapping and collapse to a floating ball | `x/y` or `position` nine-grid | Persistent tool windows, draggable floating panels |
| `Popup` | No, closable on outside click (`close-on-click-outside`) | `show/hide_popup_by_ui_name` | Text / simple content panel, no built-in decoration | Explicit coordinates / nine-grid | Non-blocking hint cards, bubble panels |
| `ContextMenu` | No, outside click closes without dispatch | Any component `@contextmenu` → `show_context_menu(name, x, y)` | **Self-drawn from data items**: `ContextMenuItem` children with cascading, separators, disabled state and rich styling | Opens at the supplied window coordinates, flips automatically near edges | Right-click menus (leaf click dispatches menu-level `@select`) |
| `SpeedDial` | No, non-modal submenu | Persistent `visible` + `show/hide/toggle_speed_dial_by_name` (matched by `name`) | **Self-drawn from data items**: `SpeedDialItem` children (circle / pill, linear / grid) | FAB uses `position` nine-grid, draggable to reposition | Floating action button with a group of shortcuts |
| `MessageBox` | Yes | `show_message_box_by_ui_name` | Built-in icon + message text (`type: info/warning/error/success`), click to confirm | Centred | Light hints / confirmation messages |
| `ProgressDialog` | Yes, blocking | `show_progress_dialog_by_ui_name`, `set_progress`, or click overlay to cancel | Built-in progress bar (`min/max/progress`) | Centred | Long-running task progress |
| `FileDialog` | Yes | `show_file_dialog_by_ui_name` | Built-in file list (`mode: open/save/directory` + `filters`) | Centred | In-app file selection |
| `AnimalDialog` | Yes | `show_animal_dialog_by_ui_name` | Example wrapper: `AnimalOption` selection list | Centred | Reference template for custom business dialogs |

## 2. Two name-matching conventions

- **By view `ui_name`**: `Dialog`, `Drawer`, `Popup`, `MessageBox`, `ProgressDialog`, `FileDialog`,
  `AnimalDialog` (`*_by_ui_name`).
- **By component `name` attribute**: `FloatLayout`, `SpeedDial` (`*_by_name`); `ContextMenu` also
  uses `name` (`show_context_menu(name, x, y)`, plus `with_context_menu_by_name` /
  `set_context_menu_items` to rewrite items dynamically).

## 3. One-line selection guide

Need a **required answer** → `Dialog` / `MessageBox`; slide a **large panel from the edge** →
`Drawer`; a persistent draggable **tool window** → `FloatLayout`; an in-place **bubble hint** →
`Popup`; a **right-click menu** → `ContextMenu`; a **shortcut action button** → `SpeedDial`; file
selection or progress → `FileDialog` / `ProgressDialog`.

## 4. Percentage sizes and `position`

Overlay components such as `Popup`, `Dialog`, `MessageBox`, `ProgressDialog`, `FileDialog`,
`AnimalDialog` and `ContextMenu` do not participate in parent layout; their `width` / `height` also
support percentages, based on the **window** size. Overlays additionally support nine-grid
`position` placement, automatically computing centred or edge-aligned coordinates (exception:
`Drawer` does not use the nine-grid; it is placed by `placement: left/right/top/bottom`, see
[drawer.md](drawer.md)):

```qml
Dialog {
    position: center          # nine-grid: x/y are derived from (window - self) ratios
    width: 40%                # 40% of window width
    height: 35%               # 35% of window height
    title: "Notice"
    modal: true
}
```

**Default placement**: except for `Drawer`, all standalone dialogs / popups (`Dialog`, `Popup`,
`FileDialog`, `MessageBox`, `ProgressDialog`, `AnimalDialog`, `FloatLayout`) are centred when
**neither `position` nor `x`/`y` is written**. Explicit `x`/`y` (implicit custom), `position` and
`offset-x`/`offset-y` all override this. `ContextMenu` anchors to the cursor, `SpeedDial` defaults
to the bottom-right corner and `Notification` anchors to a window corner — these are anchored
components and do not centre.

| `position` value | Meaning |
|------------------|---------|
| `center` | Horizontally and vertically centred (default; unrecognised values also fall back to centre) |
| `top-left` / `top-center` / `top-right` | Three top positions |
| `center-left` / `center-right` | Vertically centred, left / right edge |
| `bottom-left` / `bottom-center` / `bottom-right` | Three bottom positions |

> When `position` is unset, the overlay uses explicit `x` / `y`. Setting `position` overrides
> `x` / `y` with computed coordinates. Formula:
> `x = x_frac * (window width - self width)` (see [`compute_floating_pos`](../../../huiyu-gui-ui/src/tree/locate.rs)).

## 5. Two related overlay mechanisms not in the table

- `Tooltip`: appears automatically on hover and follows its anchor; no explicit show call.
- `Notification`: popped by `Application::notification`, anchored at a window corner, always
  topmost, with timed fade-out.

They have separate automatic management chains and do not use the `is_floating_component` layout
exemption.

## 6. Component document index

| Component | Document |
|-----------|----------|
| `Mask` (translucent mask / spotlight cut-out) | [mask.md](mask.md) |
| `Dialog` (modal dialog) | [dialog.md](dialog.md) |
| `Drawer` (side drawer) | [drawer.md](drawer.md) |
| `Popup` (floating panel) | [popup.md](popup.md) |
| `FloatLayout` (non-modal floating window) | [float_layout.md](float_layout.md) |
| `SpeedDial` (floating action button) | [speed_dial.md](speed_dial.md) |
| `ContextMenu` (right-click menu) | [context_menu.md](context_menu.md) |
| `Notification` (corner notification) | [notification.md](notification.md) |
| `FileDialog` (file selection) | [file_dialog.md](file_dialog.md) |
| `MessageBox` (modal message) | [message_dialog.md](message_dialog.md) |
| `ProgressDialog` (blocking progress) | [progress_dialog.md](progress_dialog.md) |
| `AnimalDialog` (example wrapper dialog) | [animal_dialog.md](animal_dialog.md) |
| `Tooltip` (hover hint) | [tooltip.md](tooltip.md) |
