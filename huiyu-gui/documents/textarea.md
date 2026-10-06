# Textarea 文本域

## 概述

文本域（TextArea）用于多行文本输入场景，可通过 `rows` 自动计算高度，支持占位提示、只读与自动换行。

## 代码演示

### 基础用法

```qml
TextArea {
    width: 300px
    rows: 3
    font-size: 14px
    placeholder: "TextArea placeholder"
    @change: "on_textarea_change"
}
```

### 指定初始内容与行高

```qml
TextArea {
    width: 300px
    height: 120px
    value: "Line 1\nLine 2"
    line-height: 22px
    wrap: true            # 超长行自动换行（默认开启）
    readonly: true
}
```

## TextArea Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| placeholder | 占位提示文本 | string | — | — |
| value | 初始内容 | string | — | — |
| rows | 显示行数（设置后按行高自动计算总高度） | number | — | — |
| line-height | 行高 | number (px) | — | — |
| wrap | 是否自动换行 | boolean | true / false | true |
| readonly | 是否只读 | boolean | true / false | false |
| font-size | 文字字号 | number (px) | — | 14 |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |

## TextArea Events

`TextArea` 实际派发以下 4 种事件（对照源码 `WidgetRegistry`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @focus | 点击文本域获得焦点，且此前**未**聚焦时 | 无 value |
| @blur | 失去焦点时 | 无 value |
| @input | 每次文本改变时（键入字符、回车换行、退格/删除/方向键等、IME 上屏） | `event.value` = 当前文本 |
| @change | **失去焦点时**，若内容相对聚焦时发生变化才触发（Element 语义） | `event.value` = 当前文本 |

```qml
TextArea {
    placeholder: "留言…"
    @focus:  "on_ta_focus"
    @blur:   "on_ta_blur"
    @input:  "on_ta_input"
    @change: "on_ta_change"
}
```

::: tip @input 与 @change 的分工（与 Element 一致）
- `@input`：每次文本改变都触发（含回车换行）。
- `@change`：只在**失焦**且内容相对聚焦时发生变化时触发一次；框架在聚焦瞬间快照文本，失焦时比较决定是否派发。
:::

::: warning 注意
- 与单行 `Input` 不同：`TextArea` 的**回车键会插入换行**（不派发提交事件），且**不派发** `@clear` / `@select`。
:::

::: tip 选区与删除
- `Ctrl+A` 全选、`Shift+方向键` / 拖拽选中后，按 `Backspace` / `Delete` 会优先删除**整个选区**（即使光标处于文本首/尾边界）。
- 空选区（起点==终点）不算选中，仍按普通删字符处理。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_text(&str)` | 运行期设置内容（DSL 中字面 `\n` 会还原为真实换行） |
| `select_all()` | 全选（光标置文本末尾） |
| `insert_char(c)` / `backspace()` / `delete()` | 文本编辑；有非空选区时先删选区，再走边界守卫 |
| `is_readonly` | 只读：拦截键盘输入，不产生 `@input` / `@change` |

## 相关组件

- [Input 输入框](input.md)
- [Label 文本标签](label.md)
