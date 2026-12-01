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
