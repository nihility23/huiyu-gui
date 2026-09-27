# Radio 单选框

## 概述

单选框（RadioGroup）用于在一组互斥的选项中只能选择其中一项。

> **结构关系**：真正的组件是 **`RadioGroup`**，它内部持有若干选项。在 `.ui` 中，选项通过子节点 **`Radio`**（或 `Option`）声明——这些子节点 **不是独立组件**，而是被父 `RadioGroup` 读取、转换为内部 `options` 列表的「选项模板」（构建时被跳过，不会单独实例化）。
>
> 另外，标签 **`Radio` 与 `RadioGroup` 等价**：源码中 `"Radio" | "RadioGroup"` 走同一分支，单独写一个 `Radio { ... }` 也会被创建成一个（选项为空的）`RadioGroup`。

选中项改变时触发 `@change` 事件，回调中通过 `event.value` 取得当前选中项的 `value`（字符串）。

## 代码演示

### 基础用法

```qml
RadioGroup {
    width: 200px
    height: 36px
    spacing: 20px
    Radio { label: "Option A" value: "a" }
    Radio { label: "Option B" value: "b" }
    Radio { label: "Option C" value: "c" }
    @change: "on_radio_change"
}
```

```rust
#[callback]
async fn on_radio_change(&mut self, event: &Event) {
    // event.value 为选中项的 value（字符串）
    let value = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Radio changed: {}", value);
}
```

默认情况下，**第一个选项即为选中项**（`selected_index` 初值为 0）。

### 垂直排列

```qml
RadioGroup {
    direction: vertical
    item-height: 24px
    radio-size: 7px
    Radio { label: "Male" value: "male" }
    Radio { label: "Female" value: "female" }
}
```

### 通过数据绑定选项

选项也可由 Rust 侧的 `Vec<SelectOption>` 通过 `options` / `data` 绑定提供（与 [Select 选择器](select.md) 共用同一套选项模型）。

```qml
RadioGroup {
    options: {{radio_options}}
    @change: "on_radio_change"
}
```

```rust
#[derive(SelectOption, Clone)]
pub struct ZooOption {
    #[label] pub label: String,
    #[value] pub value: String,
}
```

::: warning value 必须是字符串
`Radio` / `Option` 子节点的 `label`、`value` 均以 **字符串** 方式读取。若写成 `value: 1`（不带引号的数字字面量），会被解析成数值 token 而 **无法被读取**，此时 `value` 回退等于 `label`。`@change` 回传的正是这个 `value`，因此若希望回传 "1" 需写成 `value: "1"`。
:::

## RadioGroup Attributes

以下属性在 **组件创建（解析 `.ui`）时** 生效：

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| options / data | 选项集合，绑定 `Vec<SelectOption>` 模型字段 | 绑定 | — | — |
| direction | 排列方向 | string | horizontal / vertical（`v` 亦可） | horizontal |
| spacing | 水平模式下选项之间的间距 | number (px) | — | 12 |
| item-height | 垂直模式下单个选项的行高 | number (px) | — | 20 |
| radio-size | 单选圆圈的半径 | number (px) | — | 6 |
| font-size | 选项文字字号 | number (px) | — | 12 |
| border-color | 圆圈边框颜色（不设置时：未选中原色 / 选中取主题 `radio_selected_dot`） | string | 颜色值 | — |
| width / height | 组件尺寸（布局引擎计算） | — | px / match_parent | — |

::: tip 文本与选中色
选项文字颜色、选中圆点颜色等未开放为单独属性，统一取自当前主题（见 [Color 色彩](color.md) 的 `radio_*` 语义色）。
:::

## Radio / Option 子节点 Attributes

| 参数 | 说明 | 类型 | 缺省回退顺序 |
|------|------|------|--------------|
| label | 选项显示文字 | string | `label` → `text` → `value` |
| value | 选项值（`@change` 回传） | string | `value` → `key` → `label` |

## RadioGroup Events

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @change | **选中项索引发生变化时** 触发（点击已选中项不会触发） | `event.value` = 选中项的 `value`（字符串）；`event.widget_id` = 组件 ID |

> RadioGroup 只派发 `@change`。其 `@click` 未接入回调（源码中 `on_click` / `set_click_callback` 为空实现），点击行为统一以 `@change` 表达。

## RadioGroup Methods（Rust API）

在 `#[callback]` 中拿到组件的可变引用后，可调用以下公有方法（对应 `RadioGroup` 结构体）：

| 方法 | 说明 |
|------|------|
| `set_options(Vec<SelectOption>)` | 重设全部选项；若当前 `selected_index` 越界则归 0 |
| `add_option(label: &str, value: &str)` | 追加一个选项 |
| `get_selected() -> Option<&SelectOption>` | 取当前选中项 |
| `get_selected_value() -> Option<&str>` | 取当前选中项的 value |
| `get_selected_label() -> Option<&str>` | 取当前选中项的 label |
| `select_by_index(index: usize)` | 按索引选中（越界忽略） |
| `select_by_value(value: &str) -> bool` | 按 value 选中，命中返回 `true` |
| `clear()` | 清空选项并复位选中 |

## 运行期动态修改

通过 `set_widget_attr(widget_id, 属性, 值)` 修改属性时，**仅 `width` / `height` 对 RadioGroup 生效**（其未重写默认 `set_attr`）。其余外观属性（`font-size`、`direction`、`spacing` 等）只在 `.ui` 解析阶段读取；选项内容需通过 `options` / `data` 的数据绑定同步（走 `set_select_options`）。

```rust
// 仅尺寸可在运行期改变
reg.set_widget_attr(widget_id, "width", "260");
```

## 相关组件

- [Checkbox 多选框](checkbox.md)
- [Select 选择器](select.md)
- [Switch 开关](switch.md)
