# Steps 步骤条

## 概述

步骤条（Steps）以横向节点展示多步骤流程的进度，每个步骤是一个带序号的圆点和下方标签。步骤状态随当前步自动推导：**已完成**（绿色）、**当前**（蓝色）、**未开始**（灰色），亦可单独标记为**错误**（红色）。已完成步骤之间的连接线呈绿色。

::: tip 用法
Steps 同时支持 **DSL 声明**（`.ui` 中以 `Steps` 标签 + `Step` 子节点）与 **Rust API** 手动构造两种方式。
:::

### DSL 声明（.ui）

```qml
Steps {
    width: 600px
    height: 80px
    current: 1                 # 当前步索引（从 0）
    Step { label: "填写信息" }
    Step { label: "确认订单" }
    Step { label: "支付" }
    Step { label: "完成" }
}
```

## 代码演示

### 构造步骤条

```rust
let mut steps = Steps::new(40.0, 30.0, 600.0, 90.0);
steps.add_step("填写信息");
steps.add_step("确认订单");
steps.add_step("支付");
steps.add_step("完成");
```

### 带图标 / 导航

```rust
steps.add_step_with_icon("上传", '📤');
steps.next_step();      // 前进一步
steps.prev_step();      // 后退一步
steps.go_to_step(2);    // 跳到第 3 步
```

### 标记某步出错

```rust
steps.set_step_error(1);
```

## Steps Attributes（DSL）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| current | 当前步骤索引（从 0） | number | 0 |
| width / height | 尺寸 | — | 宽至少 200 / 高 80 |

### Step（子节点）

| 参数 | 说明 | 类型 |
|------|------|------|
| label | 步骤标签文本 | string |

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

## Steps API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(x, y, width, height)` | 创建步骤条，当前步为 0 | `Steps` |
| `add_step(label)` | 追加一个步骤 | — |
| `add_step_with_icon(label, icon)` | 追加带图标的步骤 | — |
| `go_to_step(index)` | 跳转到指定步（更新各步状态） | — |
| `next_step()` / `prev_step()` | 前进 / 后退一步 | — |
| `set_step_error(index)` | 将指定步标记为错误 | — |
| `get_current_step()` | 获取当前步骤 | `Option<&Step>` |
| `render(render)` | 绘制步骤条 | — |

## Step API

| 方法 | 说明 | 返回 |
|------|------|------|
| `new(label)` | 创建步骤（默认 `Inactive`） | `Step` |
| `with_icon(icon)` | 设置图标字符（链式） | `Self` |
| `set_status(status)` | 手动设置状态 | — |

## StepStatus

`Inactive`（灰）/ `Active`（蓝，当前）/ `Completed`（绿，已完成）/ `Error`（红，错误）。

::: warning 注意
- 调用 `go_to_step / next_step / prev_step` 会按位置自动重算各步状态：`< current` 为已完成、`= current` 为当前、`> current` 为未开始。
- `set_step_error` 单独覆盖某步为错误态，直到下次状态重算被覆盖。
- 渲染时圆点始终显示步骤序号 `1..n`（图标字段目前不参与绘制，仅记录）。
:::

## 相关组件

- [Progress 进度条](progress.md)
- [Badge 徽标](badge.md)
