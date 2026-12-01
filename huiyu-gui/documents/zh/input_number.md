# InputNumber 数字输入框

## 概述

数字输入框（InputNumber）用于在给定范围 `[min, max]` 内输入整数或浮点数。它在 `Input` 的基础上叠加了数值约束：只允许键入合法数字字符，支持点击步进按钮增减，失焦时自动把输入归一化（钳制到范围并按精度格式化，非法输入清空）。

内置两种按钮样式：

- **两侧按钮（默认）**：`[−] [ 值 ] [+]`，减小按钮在左、增大按钮在右、数值居中。
- **右侧上下堆叠**：`[ 值 ][▲/▼]`，增大按钮在上、减小按钮在下，通过 `controls-position: "right"` 启用。

## 代码演示

### 基本用法（两侧按钮）

```qml
InputNumber {
    width: 180px
    height: 40px
    value: 1
    min: 0
    max: 10
    step: 1
    @change: "on_number_change"
}
```

```rust
#[callback]
async fn on_number_change(&mut self, event: &Event) {
    let text = event.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    info!("[zoo] InputNumber value = {}", text);
}
```

### 右侧上下堆叠按钮

`controls-position: "right"` 把两个按钮改为上下堆叠放在右侧，`step` 为小数时会自动按小数位数格式化（也可用 `precision` 显式指定）。

```qml
InputNumber {
    width: 180px
    height: 40px
    value: 1
    min: 0
    max: 10
    step: 0.5
    precision: 1
    controls-position: "right"
}
```

### 隐藏步进按钮（仅键盘输入）

`controls: false` 去掉两侧的增减按钮，仅保留数值过滤与失焦归一化。

```qml
InputNumber { value: 5 min: 0 max: 100 controls: false }
```

## InputNumber Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| value | 初始数值 | number | — | — |
| min | 允许的最小值 | number | — | 不限 |
| max | 允许的最大值 | number | — | 不限 |
| step | 步进增量 | number | > 0 | 1 |
| precision | 数值精度（小数位数）；不设置时按 `step` 的小数位数自动决定 | number | — | 自动 |
| controls | 是否显示增减按钮 | boolean | true / false | true |
| controls-position | 按钮布局位置；`"right"` 为右侧上下堆叠，其它值为两侧 | string | — / `"right"` | — |
| disabled | 是否禁用 | boolean | true / false | false |
| placeholder | 占位提示文本 | string | — | — |
| width / height | 组件尺寸 | number (px) | — | — |
| font-size | 文字字号 | number (px) | — | 14 |

> `InputNumber` 继承 `Input` 的通用外观属性（`background-color`、`color`、`border-width`、`border-color`、`border-radius` 等），详见 [输入框 input](input.md)。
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

## 行为说明

- **字符过滤**：聚焦后仅可键入数字 `0-9`；小数点 `.` 至多一个；负号 `-` 仅当 `min < 0` 且位于开头时可输入。
- **步进**：点击增大按钮 `+ / ▲` 使值 `+step`，点击减小按钮 `− / ▼` 使值 `−step`，结果钳制在 `[min, max]`；空值视为 `0` 起算。
- **失焦归一化**：失去焦点时，合法数字会被钳制到范围并按精度重新格式化；无法解析的输入（如仅 `-`、`.`）会被清空。
- **@change**：点击步进按钮改变值、或失焦时值发生变化，都会派发 `@change`（`event.value` 为当前文本）。

## InputNumber Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @input | 每次通过步进按钮改变数值时 | `event.value` = 当前文本 |
| @change | 步进改变值、或失焦归一化后值发生变化时 | `event.value` = 当前文本 |
| @focus | 点击文本区获得焦点时 | 无 value |
| @blur | 文本区失去焦点时 | 无 value |
| @confirm | 聚焦时按下回车键 | `event.value` = 当前文本 |

## 相关组件

- [Input 输入框](input.md)
- [Form 表单](form.md)
- [Slider 滑块](slider.md)
