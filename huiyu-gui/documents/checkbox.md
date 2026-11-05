# Checkbox 多选框

## 概述

多选框（CheckBox）在一组多选控件中，可对多个选项进行独立的勾选 / 取消操作。

## 代码演示

### 基础用法

`text` 定义勾选框右侧文字，`checked` 设置初始勾选状态，`@change` 监听状态变化。

```qml
CheckBox {
    text: "CheckBox"
    width: 120px
    height: 36px
    checked: true
    @change: "on_checkbox_change"
}
```

```rust
#[callback]
async fn on_checkbox_change(&mut self, event: &Event) {
    // event.value 为当前勾选状态
    info!("[zoo] CheckBox changed");
}
```

### 禁用状态

设置 `disabled: true` 后复选框不可交互，视觉上呈灰色。

```qml
CheckBox {
    text: "Disabled"
    disabled: true
}
```

### 尺寸与文字样式

`size` 控制勾选方框尺寸；文字外观完全由 `font-size` / `font-family` / `font-weight` / `color` 决定，
**与 `checked` 无关**：勾选、取消勾选、悬停都只改变方框（填充、边框、对勾），不会加粗文字，也不会改文字颜色。

```qml
CheckBox {
    text: "Large Checkbox"
    size: small                # small / medium / mini
    font-size: 16px
    font-family: "微软雅黑"
    font-weight: bold          # normal / medium / light / thin / bold
    color: #1f2329             # 文字颜色，缺省用主题 checkbox 文本色
}
```

::: tip 文字样式与勾选态解耦
需要「选中后文字更醒目」时，请显式声明 `font-weight` / `color`（两者本来就会一直生效），
不要依赖勾选态切换字重——框架不提供 `:checked` 文字样式，避免勾选前后文字忽粗忽细。
:::

## CheckBox Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| text | 复选框文字 | string | — | — |
| checked | 是否勾选 | boolean | true / false | false |
| disabled | 是否禁用 | boolean | true / false | false |
| size | 勾选方框尺寸 | string | small / medium / mini | medium |
| font-size | 文字字号 | number (px) | — | 16 |
| font-family | 字体族 | string | — | 微软雅黑 |
| font-weight | 字重（与勾选态无关） | string | normal / medium / light / thin / bold | normal |
| color | 文字颜色（与勾选态无关） | string | 颜色值 | 主题 checkbox 文本色 |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | 0 |

## CheckBox Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 点击复选框、勾选状态**发生改变**时触发 | `event.value.as_bool()` = 新状态（true/false）；`event.widget_id` |

::: warning 注意
- 仅当点击前后 `checked` 值不同才派发 `@change`；`disabled: true` 时点击不切换、不触发。
- CheckBox 无 `@click` / `@focus` / `@blur`，交互结果统一通过 `@change` 的布尔值反映。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_checked(bool)` | 运行期设置勾选态 |
| `toggle()` | 切换勾选（点击处理内部调用，会派发 `@change`） |
| `checked`（字段） | 直接读取当前勾选态 |
| `set_widget_attr(id, "text", ..)` | 动态改文字 |
| `set_widget_attr(id, "font-weight", ..)` | 动态改字重（`color` / `font-size` / `font-family` 同理） |

## 相关组件

- [Radio 单选框](radio.md)
- [Switch 开关](switch.md)
- [Tree 树形控件](tree.md)（`checkable` 节点复选）
