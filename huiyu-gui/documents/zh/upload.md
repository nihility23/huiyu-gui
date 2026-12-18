# Upload 上传

## 概述

上传组件（UploadComponent）提供一个拖放/点击上传区域，显示当前上传状态提示文本，上传中时绘制进度条与百分比，出错时显示红色错误信息。组件通过 `UploadStatus` 枚举跟踪 Idle / Uploading / Success / Error / Canceled 五种状态，并维护已上传文件列表与各类限制（最大文件数、单文件大小、允许扩展名）。

::: warning 注意
Upload **是 DSL 组件**，可直接在 `.ui` 文件中声明，也支持通过 Rust API 构建与驱动。DSL 支持的属性：`width` / `height`（缺省时宽不小于 200、高不小于 120）、`max-files`（最大文件数）、`accept`（逗号分隔的允许扩展名，如 `"png,jpg,jpeg"`）。文件读取、网络传输等真实上传逻辑仍需由调用方实现，组件本身仅负责状态管理与视觉呈现。
:::

## DSL 用法

```
Upload { width: 280px height: 100px accept: "png,jpg,jpeg" max-files: 1 }
```

## 代码演示

```rust
use huiyu_gui_core::component::widget::upload::{UploadComponent, UploadStatus};

let mut up = UploadComponent::new(20.0, 20.0, 320.0, 180.0);
up.max_files = 5;
up.max_file_size = 5_000_000;
up.set_allowed_extensions(vec!["png", "jpg", "pdf"]);

// 添加文件（超出 max_files 会写入 error_message 并返回 false）
if up.add_file("report.pdf") {
    up.start_upload();          // 进入 Uploading，进度归零
    up.set_progress(45.0);      // 更新进度（自动 clamp 到 0~100）
    up.complete();              // 成功，进度置 100
}

// 也可主动置错误 / 取消 / 清空
// up.error("network failed");
// up.cancel();
// up.clear();

up.render(render);
```

## UploadComponent 字段

| 字段 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| `x` / `y` | 组件左上角坐标 | f32 | 由 `new` 传入 |
| `width` / `height` | 组件宽高 | f32 | 由 `new` 传入 |
| `status` | 当前上传状态 | `UploadStatus` | `Idle` |
| `is_focused` | 是否获得焦点（蓝色边框） | bool | `false` |
| `is_dragging` | 是否处于拖放悬停态（高亮背景/边框） | bool | `false` |
| `is_hovered` | 是否鼠标悬停 | bool | `false` |
| `upload_progress` | 上传进度（0~100） | f32 | `0.0` |
| `uploaded_files` | 已添加文件名列表 | `Vec<String>` | `[]` |
| `max_files` | 最大文件数 | usize | `10` |
| `max_file_size` | 单文件大小上限（字节） | u64 | `10_000_000` |
| `allowed_extensions` | 允许的文件扩展名 | `Vec<String>` | `[]`（不限制） |
| `error_message` | 错误信息文本 | `Option<String>` | `None` |

## UploadStatus 枚举

| 变体 | 提示文本 |
|------|----------|
| `Idle` | Drop files here or click to upload |
| `Uploading` | Uploading... |
| `Success` | Upload complete! |
| `Error` | Upload failed |
| `Canceled` | Upload canceled |

## UploadComponent API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建组件 | `UploadComponent` |
| `set_allowed_extensions(extensions)` | 设置允许扩展名（如 `["png","jpg"]`） | — |
| `add_file(filename)` | 添加文件；超 `max_files` 时写入错误并返回 `false` | bool |
| `remove_file(index)` | 按索引移除文件 | — |
| `clear()` | 清空文件列表并复位为 Idle、进度 0、无错误 | — |
| `start_upload()` | 进入 Uploading，进度归零 | — |
| `set_progress(progress)` | 设置进度（自动 clamp 0~100） | — |
| `complete()` | 置为 Success，进度 100 | — |
| `error(message)` | 置为 Error 并记录错误信息 | — |
| `cancel()` | 置为 Canceled | — |
| `render(render)` | 渲染背景/边框/状态文本/进度条/错误 | — |

::: warning 注意
- `max_file_size` 与 `allowed_extensions` 仅作为字段存储，`add_file` **不会**校验大小或扩展名，校验逻辑需调用方自行实现。
- 仅当 `status == Uploading` 时才绘制进度条与百分比文本。
- 背景随交互态变化：悬停/拖放 `rgb(60,60,70)`、常态 `rgb(50,50,55)`；已选图边框蓝色 `rgb(100,150,250)`。配色可覆写：`bg-color` / `bg-hover-color`（背景两态）、`border-color` / `border-active-color`（边框两态）、`icon-color` / `icon-hover-color`（图标两态）、`hint-color`（提示文字）。未声明的属性保持内置默认值。
:::

## 相关组件

- [FileDialog 文件对话框](file_dialog.md)
- [Progress 进度条](progress.md)
- [Button 按钮](button.md)
