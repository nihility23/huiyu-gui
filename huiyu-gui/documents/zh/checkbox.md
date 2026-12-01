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
