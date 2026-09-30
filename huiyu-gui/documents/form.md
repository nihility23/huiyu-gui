# Form 表单

## 概述

表单（Form）用于在数据页中收集、验证和提交信息。它由一个 `Form` 容器与若干 `FormItem` 表单项组成：`Form` 负责整体布局（标签宽度 / 标签位置 / 行内排列），`FormItem` 负责渲染单个字段的标签、必填星号与校验错误提示，并包裹一个输入控件（`Input` / `TextArea` / `Select` / `CheckBox` / `Switch` 等）。

框架内置了基于规则的自动校验：字段 **失焦（@blur）** 或 **值改变（@change）** 时按规则校验并在字段下方显示红字错误；同时提供命令式的 `validate` / `resetFields` / `clearValidate` 供提交按钮调用。

## 代码演示

### 基础用法

`Form` 内放多个 `FormItem`，每个 `FormItem` 用 `label` 声明标签、内含一个输入控件。`label-width` 统一划定标签区宽度。

```qml
Form {
    width: 400px
    height: wrap_content
    label-width: 90px

    FormItem {
        label: "名称"
        prop: "name"
        required: true
        Input { width: match_parent height: 36px placeholder: "请输入名称" }
    }
    FormItem {
        label: "邮箱"
        prop: "email"
        type: "email"
        Input { width: match_parent height: 36px placeholder: "请输入邮箱" }
    }
}
```

### 校验规则

在 `FormItem` 上声明规则属性，字段失焦 / 改变时自动校验：

| 规则属性 | 说明 |
|----------|------|
| `required` | 必填，空值时报错（默认消息「请填写{label}」） |
| `type` | 类型校验：`number` / `email` / `url` / `phone` / `date` |
| `pattern` | 正则表达式校验 |
| `min` / `max` | `type: number` 或可解析为数字时按数值比较，否则按字符长度 |
| `min-length` / `max-length` | 字符长度上下限 |
| `message` | 自定义错误消息（覆盖上述任一规则的默认文案） |

```qml
FormItem {
    label: "年龄"
    prop: "age"
    type: "number"
    min: 0
    max: 150
    message: "年龄需在 0~150 之间"
    Input { width: match_parent height: 36px }
}
```

### 标签位置与行内布局

`label-position` 支持 `left` / `right` / `top`；`inline: true` 让表单项横向排列。这些属性写在 `Form` 上会下发给所有 `FormItem`，也可在单个 `FormItem` 上单独覆盖。

```qml
Form {
    width: match_parent
    label-width: 80px
    label-position: right
    inline: true

    FormItem { label: "用户名" Input { width: 160px height: 32px } }
    FormItem { label: "密码"   Input { width: 160px height: 32px } }
}
```

### 提交、重置与清除校验

在按钮回调中调用命令式 API（参数为视图的 ui_name，可传 `&self.ui_name`）：

```rust
#[callback]
async fn on_submit(&mut self) {
    let ok = huiyu_gui_core::ui::widget_factory::WidgetFactory::validate_form_by_ui_name(&self.ui_name);
    info!("表单校验结果: {}", ok);
}

#[callback]
async fn on_reset(&mut self) {
    // 所有字段还原为初始值并清除错误
    huiyu_gui_core::ui::widget_factory::WidgetFactory::reset_form_fields_by_ui_name(&self.ui_name);
}

#[callback]
async fn on_clear(&mut self) {
    // 仅清除错误提示，保留字段值
    huiyu_gui_core::ui::widget_factory::WidgetFactory::clear_form_validate_by_ui_name(&self.ui_name);
}
```

## Form Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| label-width | 所有表单项标签区宽度（下发给 FormItem） | number (px) | — | 80 |
| label-position | 标签位置（下发给 FormItem） | string | left / right / top | right |
| inline | 表单项是否横向排列 | boolean | true / false | false |
| show-message | 是否显示错误提示（下发） | boolean | true / false | true |
| hide-required-asterisk | 是否隐藏必填星号（下发） | boolean | true / false | false |
| space | 表单项之间的间距 | number (px) | — | — |

## FormItem Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| label | 字段标签文本 | string | — | — |
| prop | 字段绑定名（用于校验事件语义） | string | — | — |
| label-width | 本项标签区宽度（覆盖 Form） | number (px) | — | 继承 Form |
| label-position | 本项标签位置（覆盖 Form） | string | left / right / top | 继承 Form |
| required | 是否必填 | boolean | true / false | false |
| show-message | 是否显示错误提示 | boolean | true / false | 继承 Form |
| hide-required-asterisk | 是否隐藏必填星号 | boolean | true / false | 继承 Form |
| font-size | 标签字号 | number (px) | — | 14 |
| type | 类型校验规则 | string | number / email / url / phone / date | — |
| pattern | 正则校验规则 | string | — | — |
| min / max | 数值或长度范围 | number | — | — |
| min-length / max-length | 字符长度范围 | number | — | — |
| message | 自定义错误消息 | string | — | — |

> `FormItem` 应只包含一个作为输入字段的子控件（`Popup` / `Dialog` 等浮层子节点除外）；该子控件的当前值会作为校验对象，并纳入 `resetFields` 的初始值快照。

## 事件

| 事件名 | 说明 | 回调参数 |
|--------|------|----------|
| @validate | 字段失焦 / 改变触发自动校验后，在对应 `FormItem` 上派发 | `event.value`（bool，是否通过）、`event.item_data`（prop）、`event.old_value`（错误消息） |

字段的 `@change` / `@blur` 仍会按输入控件本身的约定正常派发。

## 相关组件

- [Input 输入框](input.md)
- [Select 选择器](select.md)
- [Button 按钮](button.md)
