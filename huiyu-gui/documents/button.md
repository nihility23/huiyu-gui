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

### 禁用无回调按钮

`@click` 未绑定有效回调时按钮仍可点击但无任何动作；可通过 `visible: false` 隐藏组件。运行期也可通过 `set_widget_attr` 动态修改文字与配色。

```rust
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

## Button Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @click | 按钮点击时触发 | 可无参，或接收 `&Event`（含 `widget_id`） |

## 相关组件

- [Switch 开关](switch.md)
- [Checkbox 多选框](checkbox.md)
- [Dialog 对话框](dialog.md)
