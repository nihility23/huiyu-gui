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
    let ok = huiyu_gui_core::common::global_api::validate_form_by_ui_name(&self.ui_name);
    info!("表单校验结果: {}", ok);
}

#[callback]
async fn on_reset(&mut self) {
    // 所有字段还原为初始值并清除错误
    huiyu_gui_core::common::global_api::reset_form_fields_by_ui_name(&self.ui_name);
}

#[callback]
async fn on_clear(&mut self) {
    // 仅清除错误提示，保留字段值
    huiyu_gui_core::common::global_api::clear_form_validate_by_ui_name(&self.ui_name);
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

<!-- UNIVERSAL_ATTRS_BEGIN -->

### 通用属性（所有组件适用） / Universal attributes (all components)

> 速查表：中文说明 + English。完整口径见 [通用属性权威清单](universal_attributes.md) / [English reference](../en/universal_attributes.md)。组件专有属性同名时以组件口径为准；事件见 `Events` 章节与 [ReadMe §6.1](../../../ReadMe.md) / [ReadMe-en §6.1](../../../ReadMe-en.md)。
> Quick reference (Chinese + English). Full semantics: Chinese / English authoritative pages linked above. Component-specific attributes win on name collisions; events: see the `Events` section and ReadMe links above.

| 属性 / Attribute | 说明 | English | 类型 / Type | 默认值 / Default |
|------------------|------|---------|-------------|------------------|
| `id` | DSL 标识，供命令式定位 | DSL identifier for imperative lookup | string | — |
| `name` | 组件命名（层级/自动化定位） | Component name (hierarchy / automation lookup) | string | — |
| `x / y` | 绝对坐标（浮层可由 position 覆盖） | Absolute coordinates (overlays may override via position) | number (px) | 0 |
| `width / height` | 尺寸：px / % / match_parent / wrap_content | Size: px / % / match_parent / wrap_content | number / string | — |
| `weight` | 剩余空间相对权重；与 justify-content 互斥 | Relative share of leftover space; mutually exclusive with justify-content | number | — |
| `min-width / min-height` | 最小尺寸 | Minimum size | number (px) | 0 |
| `max-width / max-height` | 最大尺寸 | Maximum size | number (px) | — |
| `margin` | 外边距（1~4 值简写） | Outer margin (1-4 value shorthand) | number (px) | 0 |
| `padding` | 内边距（1~4 值简写；写了 padding-* 则整体不生效） | Inner padding (1-4 value shorthand; any padding-* disables it) | number (px) | 0 |
| `space / gap` | 相邻子组件间距（同义） | Gap between adjacent children (synonyms) | number (px) | 0 |
| `visible` | 可见性（保留实例） | Visibility (instance retained) | boolean | true |
| `hidden` | 不渲染/不占位/不交互，级联整棵子树 | No render / no layout space / no interaction; cascades to subtree | boolean | false |
| `enabled / disabled` | 启用/禁用交互（互为反向） | Enable / disable interaction (opposites) | boolean | true / false |
| `opacity` | 渲染层透明度，级联子树；0 仍占位仍可点 | Render opacity, cascades; 0 still occupies space and stays clickable | number / string | 1 |
| `if / else-if / else` | 连续兄弟互斥显隐，构建期折叠为 hidden | Mutually exclusive sibling visibility, folded into hidden at build time | expression | — |
| `background / background-color` | 背景色 / 渐变（渐变须加引号） | Background colour / gradient (quote gradient values) | string | theme |
| `color` | 前景 / 文字颜色 | Foreground / text colour | string | theme |
| `font-size` | 字号 | Font size | number (px) | theme |
| `font-family` | 字体族 | Font family | string | theme |
| `font-weight` | 字重 | Font weight | string | normal |
| `line-height` | 行高 | Line height | number | — |
| `border` | 边框简写：宽度 + 线型 + 颜色 | Border shorthand: width + style + colour | string | — |
| `border-width` | 边框宽度 | Border width | number (px) | — |
| `border-color` | 边框颜色（渐变须加引号） | Border colour (quote gradient values) | string | — |
| `border-radius` | 圆角半径 | Corner radius | number (px) | 0 |
| `box-shadow` | 阴影："X Y [模糊] [扩散] [颜色]" | Shadow: "X Y [blur] [spread] [colour]" | string | none |
| `align / gravity` | h-align + v-align 双轴复合简写（同义） | Two-axis shorthand for h-align + v-align (synonyms) | string | undeclared |
| `h-align / v-align` | 交叉轴对齐：left/center/right、top/center/bottom | Cross-axis alignment: left/center/right, top/center/bottom | string | left / top |
| `justify-content` | 主轴分布；与 weight 互斥 | Main-axis distribution; mutually exclusive with weight | string | start |
| `flex-wrap` | 主轴放不下时折行（触发退化条件见权威页） | Wrap when main axis overflows (fallback conditions in full reference) | boolean | false |
| `line-spacing` | 行间距，未写回落 space / gap | Line gap; falls back to space / gap | number (px) | fallback space |
| `draggable` | 是否可拖拽 | Whether draggable | boolean | false |
| `drop-target` | 是否作为放置目标 | Whether acts as a drop target | boolean | false |
| `elide` | 省略号方向：start / middle / end / none | Ellipsis direction: start / middle / end / none | string | none |
| `max-lines` | 最大行数，0 = 不限 | Maximum lines, 0 = unlimited | number | 0 |
| `focusable` | 是否进入 Tab 焦点链 | Whether in Tab focus chain | boolean | per component |
| `tab-index` | 覆盖树序的焦点次序 | Focus order overriding tree order | number | — |
| `accessible-name` | 无障碍名称 | Accessibility name | string | — |
| `accessible-role` | 无障碍角色 | Accessibility role | string | — |
| `accessible-hidden` | 从无障碍树隐藏 | Hide from accessibility tree | boolean | false |
| `action` | 声明式动作引用键（action id） | Declarative action reference key (action id) | string | — |
| `stop-propagation` | 冒泡阻断：true / all / 事件名列表 | Bubble blocking: true / all / event-name list | boolean / string | — |
| `layer-dock` | 常驻层把手（目标层 ui_name） | Persistent-layer handle (target layer ui_name) | string | — |
| `layer-strip` | 常驻层条带把手 | Persistent-layer strip handle | string | — |
| `padding-left / padding-top / padding-right / padding-bottom` | 单边内边距，优先于 padding 简写 | Per-side padding, overrides padding shorthand | number (px) | 0 |

<!-- UNIVERSAL_ATTRS_END -->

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
