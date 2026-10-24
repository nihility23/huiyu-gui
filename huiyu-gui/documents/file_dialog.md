# FileDialog 文件对话框

## 概述

文件对话框（FileDialog）是一个模态对话框，用于打开文件、保存文件或选择目录。它包含标题栏、路径栏、文件浏览区和"打开/取消"按钮，操作结果通过 `FileDialogResult` 返回。

::: tip DSL 支持
FileDialog **是 DSL 组件**，可在 `.ui` 中以 `FileDialog` 标签声明。缺省尺寸宽 480、高 360。文件列表内容当前为示例占位（`..`、`example.txt`），真实浏览逻辑需自行接入。
:::

### DSL 用法

声明后默认隐藏，由命令式 `global_api::show_file_dialog_by_ui_name` 触发显示（注册 Overlay 模态浮层）。

```qml
Window {
    # ... 页面内容
    FileDialog {
        title: "打开文件"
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

## FileDialog DSL Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹窗位置（相对窗口） | number (px) | — | — |
| width / height | 弹窗尺寸（≤1 时回退默认） | number (px) | — | 480 × 360 |
| title | 标题栏文字 | string | — | `"Select File"` |
| mode | 操作模式 | string | open / save / directory | open |
| filters | 逗号分隔的文件过滤器（逐个 `add_filter`） | string | 如 `"*.txt,*.png"` | 空 |

## 代码演示

### 构造一个打开文件的对话框

```rust
let mut dlg = FileDialog::new(100.0, 80.0, 500.0, 360.0)
    .with_mode(FileDialogMode::Open)
    .with_title("打开文件");
dlg.add_filter("*.txt");
dlg.add_filter("*.png");
dlg.show();
```

### 选择目录 / 保存文件

```rust
let mut dir_dlg = FileDialog::new(100.0, 80.0, 500.0, 360.0)
    .with_mode(FileDialogMode::Directory);
let mut save_dlg = FileDialog::new(100.0, 80.0, 500.0, 360.0)
    .with_mode(FileDialogMode::Save);
```

### 设置结果并读取

```rust
// 用户确认后
dlg.set_result_ok("/path/to/file.txt");
// 或取消
dlg.set_result_cancel();

match dlg.result.take() {
    Some(FileDialogResult::Ok(path)) => { /* 使用 path */ }
    Some(FileDialogResult::Cancel) => { /* 取消 */ }
    None => {}
}
```

## FileDialog API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建对话框，默认模式 `Open`、标题 `"Select File"`、模态 | `FileDialog` |
| `with_mode(mode)` | 设置操作模式（链式） | `Self` |
| `with_title(title)` | 设置标题（链式） | `Self` |
| `add_filter(filter)` | 追加一个文件过滤器（如 `"*.txt"`） | — |
| `show()` | 显示对话框并清空上次结果 | — |
| `hide()` | 隐藏对话框 | — |
| `set_path(path)` | 设置当前浏览路径 | — |
| `set_result_ok(path)` | 设置确认结果并隐藏 | — |
| `set_result_cancel()` | 设置取消结果并隐藏 | — |
| `render(render)` | 绘制对话框 | — |

## 字段

| 字段 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| mode | 操作模式 | `FileDialogMode` | `Open` |
| title | 标题 | `String` | `"Select File"` |
| current_path | 当前浏览路径 | `String` | `"."` |
| selected_path | 选中路径 | `Option<String>` | `None` |
| filters | 过滤器列表 | `Vec<String>` | 空 |
| is_modal | 是否模态 | `bool` | `true` |
| result | 操作结果 | `Option<FileDialogResult>` | `None` |

## 枚举

**FileDialogMode**：`Open`（打开文件）/ `Save`（保存文件）/ `Directory`（选择目录）。

**FileDialogResult**：`Ok(String)`（返回选中路径）/ `Cancel`（取消）。

::: warning 注意
- 模态时会在对话框下绘制半透明黑色遮罩。
- 确认按钮文本随模式可能不同（当前渲染示例为 "Open"）。
:::

## 原生文件选择（非 DSL，`global_api`）

除 `.ui` 的 `FileDialog` 自绘浮层外，四端还提供系统原生文件面板（桌面 rfd、Web `<input type=file>`、Android/iOS 系统选择器），统一在 `global_api` 门面：

| API | 说明 | 返回 |
|------|------|------|
| `pick_supported()` | 当前平台是否具备可用文件选择后端（桌面与已注入能力槽的三端均为 `true`） | `bool` |
| `pick_file(title, filters)` / `pick_files(title, filters)` | 选单个 / 多个文件；`filters` 为 `&[("图片", &["png", "jpg"])]`（扩展名不带点，空表不过滤） | `Option<String>` / `Vec<String>` |
| `pick_folder(title)` | 选择目录（平台不支持或取消返回 `None`） | `Option<String>` |
| `pick_save_path(title, default_name, filters)` | 选保存目标，返回的路径再交给 `write_file` 落字节 | `Option<String>` |
| `open_native(mode, title, filters)` / `open_native_multi(title, filters, multiple)` | 按 `FileDialogMode::{Open, Directory, Save}` 调起对应原生面板；`save_bytes(target, bytes)` 写回保存目标 | `Option<String>` / `Vec<String>` |

```rust
use huiyu_gui_core::common::global_api;

if global_api::pick_supported() {
    if let Some(path) = global_api::pick_file("选择图片", &[("图片", &["png", "jpg"])]).await {
        // 桌面为真实绝对路径；Web/Android/iOS 为 `picked://...` 虚拟路径，可直接交给 Image 的 src
    }
}
```

> `open_native` / `save_bytes` 与 `FileDialogMode` 均随 `global_api` 门面重导出，无需再深入 `component::widget::file_dialog` 模块路径；
> 两个原生 API 为 `async`，须在异步回调（`#[callback] async fn`）中 `.await`。

## 相关组件

- [Dialog 对话框](dialog.md)
- [MessageBox 消息框](message_dialog.md)
