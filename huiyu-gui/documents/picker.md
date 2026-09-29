# Picker 选择器

## 概述

选择器（Picker）是一个下拉式选择组件，支持颜色、日期、时间、日期时间及自定义等多种选择类型。它以输入框形式显示当前值或标题，右侧带展开/收起箭头，通过展开状态控制下拉面板。

::: warning 注意
Picker **不是 DSL 组件**，需在 Rust 侧构造并调用 `render` 绘制；`PickerType` 仅描述选择类型，具体面板内容（颜色盘 / 日历等）需自行接入（可搭配 [DatePicker](date_picker.md) 等）。
:::

## 代码演示

### 构造一个颜色选择器

```rust
let mut picker = Picker::new(40.0, 80.0, 200.0, 32.0, PickerType::Color)
    .with_title("选择颜色");
picker.set_value("#409EFF");
```

### 展开 / 收起

```rust
picker.toggle();     // 切换展开状态
picker.expand();     // 展开
picker.collapse();   // 收起
```

### 读取当前值

```rust
if let Some(v) = picker.get_value() {
    // 使用 v
}
```

## Picker API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height, picker_type)` | 创建选择器，默认可见、收起、标题 `"Select"` | `Picker` |
| `with_title(title)` | 设置标题/占位文本（链式） | `Self` |
| `set_value(value)` | 设置当前选中值 | — |
| `get_value()` | 获取当前值 | `Option<&String>` |
| `expand()` / `collapse()` / `toggle()` | 展开 / 收起 / 切换下拉面板 | — |
| `render(render)` | 绘制选择框（有值显示值，否则显示标题；箭头 ▼/▲） | — |

## 字段

| 字段 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| picker_type | 选择类型 | `PickerType` | — |
| value | 当前选中值 | `Option<String>` | `None` |
| title | 标题 / 占位文本 | `String` | `"Select"` |
| is_expanded | 下拉面板是否展开 | `bool` | `false` |
| is_focused | 是否获得焦点（高亮边框） | `bool` | `false` |
| direction | 展开方向 | `LayoutDirection` | `Vertical` |

## PickerType

`Color`（颜色）/ `Date`（日期）/ `Time`（时间）/ `DateTime`（日期时间）/ `Custom(String)`（自定义，带标识字符串）。

::: warning 注意
- 聚焦时边框变为主题蓝色、背景略亮。
- 显示文本优先级：`value` > `title`。
:::

## 相关组件

- [Select 选择器](select.md)
- [DatePicker 日期选择器](date_picker.md)
