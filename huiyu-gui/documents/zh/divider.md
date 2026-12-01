# Divider 分割线

## 概述

分割线（Divider）用于区隔内容的线条，可水平或垂直放置，支持实线、虚线、点线三种线型。

## 代码演示

### 水平分割线

```qml
Divider {
    width: match_parent
    height: 20px
    orientation: horizontal
    style: solid
}
```

### 垂直分割线

```qml
HLayout {
    height: 40px
    Label { text: "Left" }
    Divider { width: 20px height: 20px orientation: vertical style: dashed }
    Label { text: "Right" }
}
```

### 带文字的分割线

文字的水平中线压在分割线上（字形上下各半压在线的两侧），文字两侧自动留 8px 间隔。文字字号用 `font-size`，文字颜色用 `text-color`（与线条 `color` 独立）。

```qml
Divider {
    width: match_parent
    height: 32px
    text: "Section Title"
    style: dotted
    color: #666670
    thickness: 1
    font-size: 16px
    text-color: #409eff
}
```

### 线型、粗细与颜色

`style` 取 `solid`（实线）/ `dashed`（虚线）/ `dotted`（点线），三者都受 `thickness` 与 `color` 控制。`thickness` 按整数像素绘制，不足 1px 时按 1px 画（否则取整为 0 会让整条线消失）。

```qml
Divider { width: match_parent height: 12px style: solid  thickness: 1px color: #c0c4cc }
Divider { width: match_parent height: 12px style: solid  thickness: 2px color: #909399 }
Divider { width: match_parent height: 16px style: solid  thickness: 4px color: #409eff }
Divider { width: match_parent height: 12px style: dashed thickness: 2px color: #e6a23c }
Divider { width: match_parent height: 16px style: dotted thickness: 3px color: #67c23a }
```

### 文字左 / 中 / 右定位

文字默认居中（`text-align: center`）。设为 `left` / `right` 时，`text-offset` 表示文字距分割线近端（左对齐距开头、右对齐距结尾）的距离；居中时 `text-offset` 无意义。

```qml
Divider { width: match_parent text: "左对齐" text-align: left  text-offset: 24px }
Divider { width: match_parent text: "居中"   text-align: center }
Divider { width: match_parent text: "右对齐" text-align: right text-offset: 24px }
```

## Divider Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| orientation | 方向 | string | horizontal / vertical | horizontal |
| style | 线型 | string | solid / dashed / dotted | solid |
| text | 分割线文字 | string | — | — |
| text-align | 文字水平位置 | string | left / center / right | center |
| text-offset | 文字距近端距离（左=距开头 / 右=距结尾，center 无效） | number (px) | — | 0 |
| font-size | 文字字号 | number (px) | — | 12 |
| text-color | 文字颜色（与线条 color 独立） | string | 颜色值 | #a0a0aa |
| color | 线条颜色 | string | 颜色值 | #50505a |
| thickness | 线宽（整数像素，不足 1px 按 1px 绘制） | number (px) | — | 1 |
| margin | 线外边距 | number (px) | — | 0 |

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

## 相关组件

- [Container 布局容器](container.md)
- [Label 文本标签](label.md)
