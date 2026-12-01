# Popup 弹出面板（Popover）

## 概述

弹出面板（Popup）是一个轻量级的浮动内容面板，通过 **Overlay 层**渲染，因此可以覆盖在其兄弟组件之上。它带阴影、边框与内边距，支持"点击外部自动关闭"。可在 `.ui` 文件中通过 `Popup` 标签声明。

::: tip 命名说明
`Popover` 只是 Element UI 的叫法；本框架中它**不是独立的 DSL 标签**——对应的组件与标签统一为 `Popup`（同一实现）。本文即 Popup / Popover 的合并说明。
:::

## 代码演示

### 基础用法

```qml
Popup {
    x: 120px
    y: 80px
    width: 220px
    height: 100px
    content: "这是一段弹出内容"
    visible: true
    shadow: true
    padding: 12
    close-on-click-outside: true
}
```

## Popup Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| x / y | 弹出位置（相对窗口） | number (px) | — | 布局定位 |
| width / height | 面板尺寸 | number (px) | — | 布局定位 |
| content | 面板内容文本 | string | — | `""` |
| visible | 是否可见 | boolean | true / false | `false` |
| close-on-click-outside | 点击面板外部是否自动关闭 | boolean | true / false | `true` |
| shadow | 是否显示阴影 | boolean | true / false | `true` |
| padding | 内容内边距 | number (px) | — | `12` |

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

## Popup API

| 方法 | 说明 | 返回 |
|------|------|------|
| `set_content(content)` | 设置面板文本 | — |
| `show()` | 显示面板 | — |
| `show_at(x, y)` | 在指定位置显示 | — |
| `hide()` | 隐藏面板 | — |
| `handle_mouse_click(mx, my)` | 处理点击：命中内部返回 `true`；点击外部且开启关闭开关时自动 `hide()` | `bool` |
| `handle_mouse_move(mx, my)` | 更新悬停状态 | — |
| `create_overlay_entry(source_id)` | 生成 Overlay 渲染/点击条目（由框架收集） | `OverlayEntry` |

## Popup Events

::: warning 当前无事件
`Popup` 目前**不派发任何可绑定事件**：点击外部关闭、显示 / 隐藏均只改变内部 `is_visible` 状态，不产生 `@change` / `@close`。显隐请通过 `visible` 字段双向绑定控制；需要"点击外部关闭后做某事"时，可在触发按钮的 `@click` 里自行切换 `visible`。
:::

::: warning 注意
- Popup 主体 `render` 为空，全部内容经 Overlay 层绘制，可盖在兄弟组件之上。
- 属 Overlay 浮层，应放在 `Window` 下而非 ScrollView 内，以免随滚动偏移。
- 背景/边框颜色取自主题（`surface_color` / `border_color`），当前 DSL 不解析自定义颜色属性。
- 内容仅支持纯文本，字号固定 14，靠 `padding` 定位在左上内边距处。
:::

## 触发显示（命令式）

除 `visible` 绑定外，可由 View 主动弹出：

| 方法 | 说明 |
|------|------|
| `global_api::show_popup_by_ui_name(ui_name)` | 按视图名找到其 Popup 并显示 |
| `registry.show_popup(widget_id)` | 按组件 ID 显示（回调中常用） |

## 键盘 / 无障碍

- **无障碍**：`accessible-name`/`accessible-role`/`accessible-hidden` 三属性对 Popup 及其子件生效
  （`accessible-hidden: true` 的装饰子件整节点退出无障碍树）。见 [无障碍 accessibility](accessibility.md)。
- **模态焦点域**： 的封闭/归还只面向 `Dialog`/`Drawer`/`FloatLayout` 三类宿主；`Popup` 当前**不是**
  模态焦点域宿主（其 `focusable_inner_ids` 默认空），Tab 行为不变（诚实边界）。

## 相关组件

- [Tooltip 文字提示](tooltip.md)
- [Dialog 对话框](dialog.md)
