# Progress 进度条

## 概述

进度条（Progress）展示操作的进度或者完成率，支持线性方向、状态色与不确定（indeterminate）动画。

## 代码演示

### 基础用法

```qml
Progress {
    width: 200px
    height: 20px
    value: 60
    min: 0
    max: 100
    show-percentage: true
}
```

### 状态类型

`status` 决定进度条配色语义。

```qml
Progress { value: 100 status: success }
Progress { value: 70  status: warning }
Progress { value: 40  status: error }
```

### 不确定进度

不知道总进度时，开启 `indeterminate` 显示循环动画。

```qml
Progress {
    width: 200px
    indeterminate: true
}
```

### 垂直方向与自定义色

```qml
Progress {
    width: 20px
    height: 160px
    orientation: vertical
    value: 45
    fill-color: #4c8bf5
    track-color: #33333a
    bar-thickness: 12
}
```

### 百分比文字位置

`show-percentage` 打开后，`text-position` 控制文字沿主轴的位置：`start`（头部）/ `center`（居中，默认）/ `end`（尾部）。主轴随 `orientation` 切换——水平沿宽度（start=左、end=右），垂直沿高度（因自底向上填充，start=底、end=顶）。

```qml
Progress { width: 200px show-percentage: true text-position: start }
Progress { width: 200px show-percentage: true text-position: center }
Progress { width: 200px show-percentage: true text-position: end }
```

## Progress Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| value | 当前进度值 | number | — | — |
| min / max | 取值范围 | number | — | 0 / 100 |
| show-percentage | 是否显示百分比文字 | boolean | true / false | false |
| text-position | 百分比文字位置（沿主轴，随方向切换） | string | start / center / end | center |
| indeterminate | 不确定进度动画 | boolean | true / false | false |
| orientation | 方向 | string | horizontal / vertical | horizontal |
| status | 进度状态 | string | normal / success / warning / error | normal |
| fill-color | 进度填充色 | string | 颜色值 | 按 status 取主题色 |
| track-color | 轨道底色 | string | 颜色值 | 主题色 |
| bar-thickness | 进度条粗细 | number (px) | — | — |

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

## 运行时方法（命令式）

| 方法 / 属性 | 说明 |
|------|------|
| `set_value(f32)` / `set_range(min, max)` | 运行期推进进度 / 改范围 |
| `set_widget_attr(id, "value", ..)` | 最常见：回调中推进进度 |
| `set_widget_attr(id, "status", ..)` | 切换 `normal`/`success`/`warning`/`error` 语义色 |
| `set_widget_attr(id, "indeterminate", ..)` | 开/关不确定动画 |

```rust
// 在回调中推进进度
reg.set_widget_attr(widget_id, "value", "80");
```

## 相关组件

- [Slider 滑块](slider.md)
- [Loading 加载中](loading.md)
