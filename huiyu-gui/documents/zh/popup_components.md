# 弹框与浮层组件总览（对比与选型）

> 本文集中说明框架内所有**弹框 / 浮层类组件**的模态性、触发方式、内容承载形态与定位口径，供 [ReadMe](../../../ReadMe.md) §4.1 / §4.5 引用。每个组件的完整属性与事件清单见文末「组件文档索引」，本文不重复。
>
> 权威定义：`huiyu-gui-ui/src/tree/locate.rs` 的 `is_floating_component`。本文列出的 10 个浮层组件**不参与父容器排布**，经 Overlay 层两段合成绘制在内容之上（合成机制见 [ReadMe §3.6](../../../ReadMe.md#36-2d-图层模型与渲染管线)），均须声明在 `Window` 根部方能被按名 API 命中（放进 `update_region` 插槽的 ScrollView 片段内将无法命中）。

## 1. 组件对比表

差异体现在**模态性、触发方式与内容承载形态**：

| 组件 | 模态 | 显隐控制 | 内容形态 | 定位 | 典型用途 |
|------|------|----------|----------|------|----------|
| `Dialog` | ✅ 遮罩阻断底层 | `visible` + `show/hide_dialog_by_ui_name` | **真实交互子件**（内部持有，事件下钻转发）+ 内置标题栏 / 确认取消按钮 | `position` 九宫格（默认居中） | 表单确认、需要用户必答复的弹窗 |
| `Drawer` | ✅ 遮罩阻断底层 | `show/hide_drawer_by_ui_name` | 真实交互子件 | `placement: left/right/top/bottom` 贴边滑出（左右全高、上下全宽，不走九宫格） | 侧边筛选面板、详情滑栏 |
| `FloatLayout` | ❌ 点外**不关** | `show/hide/toggle_float_layout_by_name`（按 `name` 属性命中） | 真实交互子件 + 空白拖拽 / 手柄缩放 / 吸边 / 收起悬浮球 | `x/y` 或 `position` 九宫格 | 常驻工具小窗、可拖拽悬浮面板 |
| `Popup` | ❌ 点外可关（`close-on-click-outside`） | `show/hide_popup_by_ui_name` | 文本 / 简单内容面板，无内置装饰 | 显式坐标 / 九宫格 | 非阻断提示卡、气泡面板 |
| `ContextMenu` | ❌ 点外关闭不派发 | 任意组件 `@contextmenu` → `show_context_menu(name, x, y)` | **数据项自绘**：`ContextMenuItem` 子节点，支持级联 / 分割线 / 禁用 / 富样式 | 弹出在传入窗口坐标处，越界自动翻转 | 右键菜单（叶子点击派发菜单级 `@select`） |
| `SpeedDial` | ❌ 非模态子菜单 | 常驻 `visible` + `show/hide/toggle_speed_dial_by_name`（按 `name` 属性命中） | **数据项自绘**：`SpeedDialItem` 子项（circle/pill，linear/grid） | FAB 本体 `position` 九宫格，可拖动改位 | 悬浮按钮 + 一组快捷动作 |
| `MessageBox` | ✅ 模态 | `show_message_box_by_ui_name` | 内置图标 + 消息文本（`type: info/warning/error/success`），点即确认 | 居中 | 轻提示 / 确认消息 |
| `ProgressDialog` | ✅ 模态阻塞 | `show_progress_dialog_by_ui_name`，`set_progress` / 点 Overlay 即取消 | 内置进度条（`min/max/progress`） | 居中 | 耗时任务进度 |
| `FileDialog` | ✅ 模态 | `show_file_dialog_by_ui_name` | 内置文件列表（`mode: open/save/directory` + `filters`） | 居中 | 应用内文件选择 |
| `AnimalDialog` | ✅ 模态 | `show_animal_dialog_by_ui_name` | 示例封装：`AnimalOption` 选择列表 | 居中 | 业务自定义弹窗的参考样板 |

## 2. 命名命中两套口径

- **按视图 `ui_name` 命中**：`Dialog` / `Drawer` / `Popup` / `MessageBox` / `ProgressDialog` / `FileDialog` / `AnimalDialog`（`*_by_ui_name`）。
- **按组件 `name` 属性命中**：`FloatLayout` / `SpeedDial`（`*_by_name`）；`ContextMenu` 同样按 `name`（`show_context_menu(name, x, y)`，另有 `with_context_menu_by_name` / `set_context_menu_items` 动态改写菜单项）。

## 3. 选型一句话

要用户**必答复** → `Dialog` / `MessageBox`；从边缘**滑出大面板** → `Drawer`；常驻可拖的**工具小窗** → `FloatLayout`；就地**气泡提示** → `Popup`；**右键菜单** → `ContextMenu`；**快捷动作钮** → `SpeedDial`；选文件 / 报进度 → `FileDialog` / `ProgressDialog`。

## 4. 百分比尺寸与 `position` 定位

`Popup` / `Dialog` / `MessageBox` / `ProgressDialog` / `FileDialog` / `AnimalDialog` / `ContextMenu` 等**浮层组件**不参与父容器排布，其 `width` / `height` 同样支持百分比（基准为**窗口**尺寸）。此外浮层专属支持 `position` 九宫格定位，自动计算居中/贴边坐标（例外：`Drawer` 不走九宫格，由 `placement: left/right/top/bottom` 贴边定位，左右全高、上下全宽，见 [drawer.md](drawer.md)）：

```qml
Dialog {
    position: center          # 九宫格：使 x/y 自动按 (窗口 - 自身) 比例定位
    width: 40%                # 窗口宽度的 40%
    height: 35%               # 窗口高度的 35%
    title: "提示"
    modal: true
}
```

**默认落位**：除 `Drawer` 外，所有独立对话框 / 弹出框（`Dialog` / `Popup` / `FileDialog` / `MessageBox` / `ProgressDialog` / `AnimalDialog` / `FloatLayout`）在**未写 `position` 且未写 `x`/`y`** 时统一居中；显式 `x`/`y`（隐式 custom）、`position`、`offset-x`/`offset-y` 均可覆盖。`ContextMenu` 贴光标、`SpeedDial` 缺省右下角、`Notification` 贴边角，属锚定位不参与居中。

| `position` 取值 | 说明 |
|-----------------|------|
| `center` | 水平垂直居中（默认，未识别值亦退化为居中） |
| `top-left` / `top-center` / `top-right` | 顶部三档 |
| `center-left` / `center-right` | 垂直居中、左右贴边 |
| `bottom-left` / `bottom-center` / `bottom-right` | 底部三档 |

> 未设置 `position` 时，浮层沿用显式 `x` / `y` 属性定位；设置 `position` 则覆盖 `x` / `y` 自动计算。坐标公式 `x = x_frac × (窗口宽 − 自身宽)`（见 [`compute_floating_pos`](file:///E:/code/huiyu_workspace/huiyu-gui/huiyu-gui-ui/src/tree/locate.rs)）。

## 5. 两个相关但不在此列的浮层机制

- `Tooltip`：悬停自动弹出、跟随锚点，无需显式 show。
- `Notification`：`Application::notification` 弹出，窗口四角常驻、永远最顶层、自带超时淡出。

它们有独立的自动管理链路，不走 `is_floating_component` 排布豁免。

## 6. 组件文档索引

| 组件 | 文档 |
|------|------|
| `Mask`（半透明遮罩 / 聚光灯镂空） | [mask.md](mask.md) |
| `Dialog`（模态对话框） | [dialog.md](dialog.md) |
| `Drawer`（侧滑抽屉） | [drawer.md](drawer.md) |
| `Popup`（浮层弹出面板） | [popup.md](popup.md) |
| `FloatLayout`（非模态悬浮窗） | [float_layout.md](float_layout.md) |
| `SpeedDial`（悬浮按钮 FAB） | [speed_dial.md](speed_dial.md) |
| `ContextMenu`（右键菜单） | [context_menu.md](context_menu.md) |
| `Notification`（四角常驻通知） | [notification.md](notification.md) |
| `FileDialog`（文件选择） | [file_dialog.md](file_dialog.md) |
| `MessageBox`（模态消息） | [message_dialog.md](message_dialog.md) |
| `ProgressDialog`（阻塞式进度） | [progress_dialog.md](progress_dialog.md) |
| `AnimalDialog`（示例封装弹窗） | [animal_dialog.md](animal_dialog.md) |
| `Tooltip`（悬停提示） | [tooltip.md](tooltip.md) |
