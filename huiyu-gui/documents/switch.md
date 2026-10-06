

# Switch 开关

## 概述

开关（Switch）用于在两种状态（开 / 关）之间切换，视觉上比复选框更强调"当前状态"。

## 代码演示

### 基础用法

```qml
Switch {
    width: 60px
    height: 36px
    checked: true
    @change: "on_switch_change"
}
```

```rust
#[callback]
async fn on_switch_change(&mut self, event: &Event) {
    info!("[zoo] Switch toggled");
}
```

### 自定义开启色

```qml
Switch {
    width: 60px
    height: 36px
    color: #4caf7d        # 开启态轨道颜色
}
```

## Switch Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| checked | 初始是否开启 | boolean | true / false | false |
| color | 开启态颜色 | string | 颜色值 | 主题色 |
| width / height | 开关尺寸 | number (px) | — | — |

## Switch Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 点击开关、开/关状态**发生改变**时触发 | `event.value.as_bool()` = 新状态（true/false）；`event.widget_id` |

::: warning 注意
- 仅当切换前后 `checked` 不同才派发 `@change`。Switch 无 `@click` / `@focus` / `@blur`。
- 与 CheckBox 不同：源码中 Switch 的点击处理**未做 disabled 拦截**，若需禁用请自行在回调中判断。
:::

## 运行时方法（命令式）

| 方法 | 说明 |
|------|------|
| `set_checked(bool)` | 运行期设置开关态 |
| `toggle()` | 切换开关 |
| `checked`（字段） | 直接读取当前状态 |
| `set_widget_attr(id, "color", ..)` | 动态改开启态颜色 |

## 相关组件

- [Checkbox 多选框](checkbox.md)
- [Radio 单选框](radio.md)
