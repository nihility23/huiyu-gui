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

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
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
| `write_file(target, bytes)` | 把字节写到 `pick_save_path` / `open_native(Save)` 返回的目标。**失败返回带类别的原因串**（权限不足 / 路径不存在 / 磁盘满 / 被其它程序占用 / 句柄失效），而非一个 `bool` | `Result<(), String>` |
| `read_file(path)` | 读取 `pick_file` 返回路径的**字节**（与 `write_file` 对称） | `Result<Vec<u8>, String>` |
| `read_text(path)` | 同上并按 UTF-8 解码；非 UTF-8 的原因串自带处置建议（Excel 在中文 Windows 上「另存为 CSV」默认存 GBK） | `Result<String, String>` |

### 各端的路径形状与可用范围（`pick_*` / `read_*` / `write_file`）

| 平台 | `pick_file` 返回的路径 | 能否 `read_file` / `read_text` 该路径 | `write_file` 支持的目标 |
|---|---|---|---|
| 桌面（Win/mac/Linux） | 真实绝对路径 | 能（直读文件系统） | `pick_save_path` 返回的真实路径 |
| Web | `picked://<文件名>`（字节已注册进动态资源表） | 能（从动态资源表取回） | 仅 `pick_save_path` 回投的 `save://<token>` 句柄；无 File System Access API 的浏览器（Firefox/Safari）`pick_save_path` 直接返回 `None` |
| Android | `picked://<文件名>`（同上） | 能（SAF 已把字节读回并注册） | 仅 `save://<token>`（对应 SAF 的可写 URI） |
| iOS | `picked://<文件名>` | 能 | **无保存面板**：`IosPicker` 只实现 `pick_open`/`pick_directory`，故 `pick_save_path` 返回 `None`、`write_file` 恒 `Err`（不是写失败，是根本没有可写目标） |

::: warning 只能读「用户刚选过」的路径
Web / Android / iOS 上 `read_file` **读不了任意真实路径**（浏览器与移动沙箱根本不允许枚举/打开磁盘），
传入这类路径会得 `Err`，文案会如实说明「当前平台不支持」。要在这些端拿到字节，只能走 `pick_file`
让用户选一次，再读它返回的 `picked://...`。桌面是唯一「路径即字节」的端。
:::

::: warning 保存句柄是一次性的
`save://<token>`（Web 的 `FileSystemFileHandle`、Android 的 SAF URI）只在本次会话内有效：
应用重启、或用户在系统面板里取消后，对它调 `write_file` 会得到「保存目标句柄已失效」——
此时唯一处置是**重新调 `pick_save_path`**，重试写入没有意义。
:::

```rust
use huiyu_gui_core::common::global_api;

if global_api::pick_supported() {
    if let Some(path) = global_api::pick_file("选择图片", &[("图片", &["png", "jpg"])]).await {
        // 桌面为真实绝对路径；Web/Android/iOS 为 `picked://...` 虚拟路径，可直接交给 Image 的 src
        // 读内容也不必自己 std::fs（那在 wasm 根本不存在），四端同一入口
        match global_api::read_file(&path).await {
            Ok(bytes) => { /* … */ }
            Err(e) => tracing::error!("读文件失败：{e}"),   // 失败串自带类别，可直接上屏
        }
    }
}

// 导出：先选目标、再落字节。写失败时 `Err` 能区分「磁盘满 / 无权限 / 被占用 / 句柄失效」
if let Some(target) = global_api::pick_save_path("导出病例", "cases.csv", &[("CSV", &["csv"])]).await {
    if let Err(e) = global_api::write_file(&target, csv.as_bytes()).await {
        global_api::notification("导出失败", &e, MessageType::Error, 3000);
    }
}
```

> `open_native` / `save_bytes` 与 `FileDialogMode` 均随 `global_api` 门面重导出，无需再深入 `component::widget::file_dialog` 模块路径；
> 两个原生 API 为 `async`，须在异步回调（`#[callback] async fn`）中 `.await`。

## 相关组件

- [Dialog 对话框](dialog.md)
- [MessageBox 消息框](message_dialog.md)
