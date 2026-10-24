# InputNumber 数字输入框

## 概述

数字输入框（InputNumber）用于在给定范围 `[min, max]` 内输入整数或浮点数。它在 `Input` 的基础上叠加了数值约束：只允许键入合法数字字符，支持点击步进按钮增减，失焦时自动把输入归一化（钳制到范围并按精度格式化，非法输入清空）。

内置两种按钮样式：

- **两侧按钮（默认）**：`[−] [ 值 ] [+]`，减小按钮在左、增大按钮在右、数值居中。
- **右侧上下堆叠**：`[ 值 ][▲/▼]`，增大按钮在上、减小按钮在下，通过 `controls-position: "right"` 启用。

## 代码演示

### 基本用法（两侧按钮）

```qml
InputNumber {
    width: 180px
    height: 40px
    value: 1
    min: 0
    max: 10
    step: 1
    @change: "on_number_change"
}
```

```rust
#[callback]
async fn on_number_change(&mut self, event: &Event) {
    let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] InputNumber value = {}", text);
}
```

### 右侧上下堆叠按钮

`controls-position: "right"` 把两个按钮改为上下堆叠放在右侧，`step` 为小数时会自动按小数位数格式化（也可用 `precision` 显式指定）。

```qml
InputNumber {
    width: 180px
    height: 40px
    value: 1
    min: 0
    max: 10
    step: 0.5
    precision: 1
    controls-position: "right"
}
```

### 隐藏步进按钮（仅键盘输入）

`controls: false` 去掉两侧的增减按钮，仅保留数值过滤与失焦归一化。

```qml
InputNumber { value: 5 min: 0 max: 100 controls: false }
```

## InputNumber Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| value | 初始数值 | number | — | — |
| min | 允许的最小值 | number | — | 不限 |
| max | 允许的最大值 | number | — | 不限 |
| step | 步进增量 | number | > 0 | 1 |
| precision | 数值精度（小数位数）；不设置时按 `step` 的小数位数自动决定 | number | — | 自动 |
| controls | 是否显示增减按钮 | boolean | true / false | true |
| controls-position | 按钮布局位置；`"right"` 为右侧上下堆叠，其它值为两侧 | string | — / `"right"` | — |
| disabled | 是否禁用 | boolean | true / false | false |
| placeholder | 占位提示文本 | string | — | — |
| width / height | 组件尺寸 | number (px) | — | — |
| font-size | 文字字号 | number (px) | — | 14 |

> `InputNumber` 继承 `Input` 的通用外观属性（`background-color`、`color`、`border-width`、`border-color`、`border-radius` 等），详见 [输入框 input](input.md)。

## 行为说明

- **字符过滤**：聚焦后仅可键入数字 `0-9`；小数点 `.` 至多一个；负号 `-` 仅当 `min < 0` 且位于开头时可输入。
- **步进**：点击增大按钮 `+ / ▲` 使值 `+step`，点击减小按钮 `− / ▼` 使值 `−step`，结果钳制在 `[min, max]`；空值视为 `0` 起算。
- **失焦归一化**：失去焦点时，合法数字会被钳制到范围并按精度重新格式化；无法解析的输入（如仅 `-`、`.`）会被清空。
- **@change**：点击步进按钮改变值、或失焦时值发生变化，都会派发 `@change`（`event.value` 为当前文本）。

## InputNumber Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @input | 每次通过步进按钮改变数值时 | `event.value` = 当前文本 |
| @change | 步进改变值、或失焦归一化后值发生变化时 | `event.value` = 当前文本 |
| @focus | 点击文本区获得焦点时 | 无 value |
| @blur | 文本区失去焦点时 | 无 value |
| @confirm | 聚焦时按下回车键 | `event.value` = 当前文本 |

## 相关组件

- [Input 输入框](input.md)
- [Form 表单](form.md)
- [Slider 滑块](slider.md)
