# Button 按钮

## 概述

按钮（Button）是最常见的操作交互组件，用于触发一个命令或动作。支持自定义文字、配色、边框圆角，以及悬停（hover）态样式。

## 代码演示

### 基础用法

`text` 属性定义按钮文字，`@click` 绑定点击回调。

```qml
Button {
    text: "Button"
    width: 100px
    height: 36px
    @click: "on_button_click"
}
```

```rust
#[callback]
async fn on_button_click(&mut self) {
    info!("[zoo] Button clicked!");
}
```

### 自定义配色

通过 `background-color`、`color` 等通用样式属性定制外观；`:hover { ... }` 块内声明悬停态样式。

```qml
Button {
    text: "Primary"
    width: 100px
    height: 36px
    background-color: #4c8bf5
    color: #ffffff
    border-radius: 6px
    border: 1px solid #4c8bf5
    :hover {
        background-color: #6ba1ff
        border-color: #6ba1ff
    }
    @click: "on_submit"
}
```

### 选中态（:clicked 伪类）

与 `:hover` 对称的 `:clicked` 块声明「点击后锁定的选中态」样式，适合做工具栏高亮、可切换按钮等。点击后按钮保持 `:clicked` 配色，再次点击（`toggle_clicked`）恢复常规态。

```qml
Button {
    text: "平行尺"
    width: 72px
    height: 30px
    background-color: #ffffff
    color: #303133
    border: 0
    border-radius: 6px
    :hover    { background-color: #ecf5ff; }
    :clicked  { background-color: #409eff; color: #ffffff; border-color: #409eff; }
    @click: "tool_ruler"
}
```

`:clicked` 块支持 `background-color` / `border-color` / `color` 三个属性，语义与 `:hover` 一致。

### 禁用态

按钮可禁用（`set_enabled(false)`），禁用时不响应点击与悬停。运行期也可通过 `set_widget_attr` 动态修改文字与配色（绑定 `{{}}` 重放即走此路径）。

```rust
// 关闭交互
button.set_enabled(false);
// 运行期改文案 / 配色（触发增量重绘）
reg.set_widget_attr(widget_id, "text", "Submitted");
reg.set_widget_attr(widget_id, "background-color", "#4caf7d");
```

## Button Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 按钮文字 | string | — | — |
| font-size | 文字字号 | number (px) | — | 14 |
| width / height | 按钮尺寸 | number (px) | — | — |
| background-color | 背景色 | string | 颜色值 | 主题色 |
| color | 文字颜色 | string | 颜色值 | 主题色 |
| border | 边框（宽 / 线型 / 色） | string | `"1px solid #888888"` | — |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | 0 |
| visible | 是否可见 | boolean | true / false | true |
| :hover 块 | 悬停态样式块，支持 `background-color` / `border-color` / `color` | — | 颜色值 | 主题色 |
| :clicked 块 | 点击后锁定的选中态样式块，支持同上三属性 | — | 颜色值 | 同常规态 |

## Button Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @click | 按钮点击时触发 | 可无参，或接收 `&Event`（含 `widget_id`） |

## 运行时方法（命令式）

除声明式属性外，`Button` 提供以下命令式接口（经 `WidgetRegistry` 拿到 `Box<dyn Widget>` 后向下转型，或通过 `set_widget_attr` 触发）：

| 方法 | 说明 |
|------|------|
| `set_enabled(bool)` / `is_enabled()` | 启用 / 禁用交互，禁用时不派发 `@click`、不响应悬停 |
| `toggle_clicked()` | 手动切换 `:clicked` 锁定选中态（配合外部状态管理） |
| `set_font_size(f32)` | 运行期调整字号 |
| `set_widget_attr(id, "text", ..)` | 动态改文案 |
| `set_widget_attr(id, "background-color"/"color", ..)` | 动态改配色 |

## 相关组件

- [Switch 开关](switch.md)
- [Checkbox 多选框](checkbox.md)
- [Dialog 对话框](dialog.md)
