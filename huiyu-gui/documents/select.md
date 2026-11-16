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

开启 `filterable`（或等价别名 `searchable`）后，展开下拉时可通过输入过滤选项。**展开即获得焦点**：主体变为搜索框并直接显示输入光标，不必先点一下输入区，键入字符（含输入法提交）立即过滤。

```qml
Select {
    width: 220px
    options: {{options}}
    filterable: true
    @change: "on_select_change"
}
```

### 可多选（multiple）

开启 `multiple` 后，点击选项不再收起下拉，而是切换该项的选中状态，可同时选中多个；`@change` 在每次切换后立即派发，`event.value` 为已选中 value 的逗号拼接串。可与 `filterable` 组合使用（搜索 + 多选）。

已选项在主体里渲染为 chip（灰底圆角标签）；开启 `clearable` 后，每个 chip 右侧出现删除 ×，chip 行最右侧还会出现整体清除按钮（悬停 / 聚焦 / 展开时可见）。未开启 `clearable` 时既不绘制 × 也不响应清除点击。删除单个 chip 或整体清除都只改选中值，不会翻转下拉展开态，`@change` 同步派发（清空后 `event.value` 为空串）。

chip 文字默认比正文小一号（`font-size - 2`，下限 10px），与 Element 的 tag 观感一致；需要更大或更小时用 `chip-font-size` 显式指定。chip 高度随 chip 字号自适应（字号 + 8px），并在行内垂直居中，× 对准文字行盒中心。

```qml
Select {
    width: 240px
    placeholder: "可多选"
    multiple: true
    clearable: true
    chip-font-size: 12px     # 可选，缺省为 font-size - 2
    options: {{options}}
    @change: "on_select_change"
}
```

::: tip chip 宽度
chip 按可用宽度左起排布，放不下的 chip 直接不绘制（不与箭头/清除按钮重叠），建议多选 Select 给足 `width`。
:::

### 禁用选项（逐项指定可用 / 不可用）

每个选项都可单独声明「是否可用」。不可用项**仍显示在下拉里**，只是灰显、点不动、键盘方向键自动跳过——点击禁用项时下拉保持展开，用户可直接改选别的项。

内联写法：在 `Option` 子节点上写 `disabled: true`。

```qml
Select {
    width: 220px
    placeholder: "仅一等/三等可选"
    Option { label: "一等座" value: "1" }
    Option { label: "二等座（售罄）" value: "2" disabled: true }
    Option { label: "三等座" value: "3" }
    @change: "on_select_change"
}
```

绑定写法：给选项模型的可用性字段加 `#[disabled]` 标记（字段类型 `bool` 或 `Option<bool>`），随 `options` 绑定一并推送即可。

```rust
#[derive(SelectOption, Clone)]
pub struct ZooOption {
    #[label] pub label: String,
    #[value] pub value: String,
    #[disabled] pub disabled: bool,   // true 即该项不可选；不标该字段则全部可选
}
```

运行期也可逐项改写：`select.set_option_disabled(idx, true)`（见下「运行时方法」）。

::: warning 注意
- 禁用只拦「用户交互」，不改已选中的值：先选中再把该项置为禁用，主体仍照常回显该项，也仍可从多选 chip 的 × 或整体清除按钮把它移除。
- 程序化赋值（`select_by_index` / `select_by_value` / `set_selected_indices`）**不受**禁用限制，便于表单回显历史值。
- `disabled` 与 Radio / CheckBox 的可用性无关；`Radio` 组件共用 `SelectOption`，但不消费该标记。
- 整个控件级别的禁用另用 `disabled: true`（写在 `Select` 上），此时点了不开下拉、不聚焦、不显示清除按钮。
:::

## Select Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| options / data | 选项集合，绑定 `#[derive(SelectOption)]` 的 `Vec` 模型字段 | — | — | — |
| font-size | 文字字号 | number (px) | — | 14 |
| chip-font-size | 多选 chip 的文字字号（同时决定 chip 高度） | number (px) | — | font-size - 2（下限 10） |
| filterable | 是否可搜索过滤 | boolean | true / false | false |
| searchable | filterable 的别名，是否可搜索 | boolean | true / false | false |
| multiple | 是否可多选 | boolean | true / false | false |
| clearable | 多选是否可清除（chip 上的单个 × 与整体清除按钮）；仅 `multiple` 生效 | boolean | true / false | false |
| disabled | 整个控件禁用：点了不开下拉、不聚焦、不响应清除，主体灰显 | boolean | true / false | false |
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
| disabled | 该项是否不可选（灰显、点不动、键盘跳过；仍留在列表里） | boolean | true / false | false |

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
| `toggle_option(orig_idx)` | 切换某项选中态（多选）；禁用项直接忽略 |
| `set_option_disabled(orig_idx, bool) -> bool` | 逐项指定可用性（越界返回 false） |
| `is_option_disabled(orig_idx) -> bool` | 读取某项可用性（越界视为不可用） |
| `get_selected_value()` / `get_selected_values()` / `get_selected_value_string()` | 读取当前选中值（单选/多选/逗号串） |
| `clear_selection()` | 清空多选已选项，`@change` 同步派发空串 |
| `remove_selected(orig_idx)` | 移除多选中的单个已选项 |
| `clear()` | 清空**选项集**（并重置选中），非「清空选中」 |

## 相关组件

- [Radio 单选框](radio.md)
- [Cascader 级联选择](tree.md)（以 Tree 近似实现）
- [Input 输入框](input.md)
- [Dropdown 下拉菜单](dropdown.md)
