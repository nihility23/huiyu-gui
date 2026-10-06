# Select 选择器

## 概述

选择器（Select）当选项过多时，使用下拉菜单展示并选择内容。下拉面板由 Overlay 浮层渲染，不随 ScrollView 滚动。

::: tip 说明
原 Picker 选择器已废弃，其下拉选择能力统一整合至 Select：颜色 / 日期 / 时间等"类型化选择"直接以带 `Option` 子节点（或绑定 `options`）的 Select 声明即可，日期选择改用 [DatePicker](date_picker.md)。
:::

## 代码演示

### 基础用法

适用广泛的基础单选，选项由 Rust 模型字段绑定。

```qml
Select {
    width: 180px
    height: 36px
    font-size: 14px
    options: {{options}}        # 绑定 Vec<ZooOption>
    @change: "on_select_change"
}
```

```rust
#[derive(SelectOption, Clone)]
pub struct ZooOption {
    #[label] pub label: String,
    #[value] pub value: String,
}

#[callback]
async fn on_select_change(&mut self, event: &Event) {
    let value = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] Select changed: {}", value);
}
```

### 内联静态选项

选项少时可直接在 `.ui` 里用 `Option` 子节点声明。

```qml
Select {
    width: 180px
    Option { label: "Option A" value: "a" }
    Option { label: "Option B" value: "b" }
    @change: "on_select_change"
}
```

### 可搜索（filterable / searchable）

开启 `filterable`（或等价别名 `searchable`）后，展开下拉时可通过输入过滤选项。

```qml
Select {
    width: 220px
    options: {{options}}
    filterable: true
    @change: "on_select_change"
}
```

### 可多选（multiple）

开启 `multiple` 后，点击选项不再收起下拉，而是切换该项的选中状态，可同时选中多个；主体区域以逗号拼接显示全部已选项的 label，`@change` 在每次切换后立即派发，`event.value` 为已选中 value 的逗号拼接串。可与 `filterable` 组合使用（搜索 + 多选）。

```qml
Select {
    width: 240px
    placeholder: "可多选"
    multiple: true
    options: {{options}}
    @change: "on_select_change"
}
```

## Select Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| options / data | 选项集合，绑定 `#[derive(SelectOption)]` 的 `Vec` 模型字段 | — | — | — |
| font-size | 文字字号 | number (px) | — | 14 |
| filterable | 是否可搜索过滤 | boolean | true / false | false |
| searchable | filterable 的别名，是否可搜索 | boolean | true / false | false |
| multiple | 是否可多选 | boolean | true / false | false |
| background-color | 背景色 | string | 颜色值 | 主题色 |
| border-width | 边框宽度 | number (px) | — | — |
| border-color | 边框颜色 | string | 颜色值 | — |
| border-radius | 圆角半径 | number (px) | — | — |
| :hover 块 | 悬停态样式（background-color） | — | 颜色值 | 主题色 |

## Option Attributes（子节点）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| label | 选项显示文字（缺失时回退 text / value） | string | — | — |
| value | 选项值（缺失时回退 key 或 label） | string | — | 同 label |

## Select Events

`Select` 实际派发以下事件（对照源码 `WidgetRegistry`）：

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @change | 单选：选中项改变且下拉收起时触发；多选：每次点击切换选项后立即触发 | `event.value` = 选中项 value（多选为逗号拼接串） |
| @input | `filterable` 模式下，过滤框文本改变（键入/编辑键）时触发 | `event.value` = 当前 `filter_text` |
| @filter | `filterable` 且设置了 `@filter-method` 时，随 @input 一并派发，用于自定义过滤 | `event.value` = 当前 `filter_text` |

```qml
Select {
    placeholder: "选择城市"
    filterable: true
    options: {{cities}}
    @change: "on_city_change"
    @input:  "on_city_input"
    @filter-method: "filter_city"
}
```

::: warning 注意
- `@change` 只在**下拉收起且选中索引相对展开前发生变化**时派发；单纯展开/收起、hover 选项不会触发。
- `@input` / `@filter` 仅在 `filterable` 为真时才会产生；非过滤模式下 Select 不接收键盘输入。
- Select 失焦（点击到别处）会静默清除焦点，**不派发** `@blur`。
:::

::: warning 注意
Select 位于 ScrollView 内部时，选项数据在视图重建（resize / reload）后仍会保持选中状态；模型字段更新后需重新推送 `options` 绑定数据。
:::

## 运行时方法（命令式）

经 `WidgetRegistry` 向下转型为 `Select` 后可调用：

| 方法 | 说明 |
|------|------|
| `set_options(Vec<SelectOption>)` | 整体替换选项集 |
| `add_option(label, value)` / `add_options(..)` | 追加选项 |
| `select_by_index(usize)` / `select_by_value(&str) -> bool` | 按索引 / 值选中（单选） |
| `set_selected_indices(Vec<usize>)` | 批量设置选中项（多选） |
| `toggle_option(orig_idx)` | 切换某项选中态（多选） |
| `get_selected_value()` / `get_selected_values()` / `get_selected_value_string()` | 读取当前选中值（单选/多选/逗号串） |
| `clear()` | 清空选中 |

## 相关组件

- [Radio 单选框](radio.md)
- [Cascader 级联选择](tree.md)（以 Tree 近似实现）
- [Input 输入框](input.md)
