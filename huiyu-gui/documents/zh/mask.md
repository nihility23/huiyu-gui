# Mask 遮罩层

## 概述

遮罩（Mask）是一层覆盖在内容之上的**半透明蒙层（scrim）**，仿 Android 中常见的遮罩/引导层语义。典型用途：

- 模态 / 引导态下把底层界面整体压暗，聚焦用户注意力；
- **聚光灯 / 新手引导**：在蒙层中开一块透明**镂空区**（cutout），让目标区域透出并高亮；
- 点击蒙层关闭（`close-on-click`）。

它实现了 `Widget` trait，可通过 `.ui` 文件的 `Mask` 标签声明，是可直接放入布局树的独立组件（不同于 [Dialog](dialog.md) 内置的遮罩）。绘制时用 `Rectangle` 填充蒙层色，镂空区通过「上下左右四条带」铺满除孔以外的区域，孔内保持透明（透出下方内容）。

::: warning 布局与叠放
本框架为**单渲染通道**、布局容器按顺序排布（无 z 轴重叠层）。因此遮罩默认填充**其自身分配到的布局矩形**：要压暗某个区域，把 `Mask` 作为该区域容器（如 `BoxLayout`）的、铺满 `match_parent` 的子节点即可盖住容器背景。若需覆盖整屏内容，请让 `Mask` 占据覆盖范围（`width/height: match_parent`）并声明在其要压暗的内容**之后**，使其绘制在上方。
:::

## 代码演示

### 半透明压暗蒙层

```qml
BoxLayout {
    width: 320px
    height: 140px
    background-color: #409EFF
    border-radius: 8px
    Mask {
        width: match_parent
        height: match_parent
        color: #00000099     # 半透明黑（含 alpha）
        radius: 8px          # 遮罩自身圆角
    }
}
```

### 聚光灯镂空蒙层

```qml
Mask {
    width: match_parent
    height: match_parent
    color: #000000cc
    close-on-click: true      # 点击蒙层关闭
    @close: "on_mask_close"   # 关闭时派发的回调
    MaskCutout {
        x: 90px
        y: 50px
        width: 140px
        height: 80px
        radius: 6px
        border-color: #ffffff
        border-width: 2px
    }
}
```

`MaskCutout` 的 `x` / `y` 为**相对遮罩左上角**的偏移；镂空矩形内部不填充蒙层色，从而透出下方内容。`radius` 仅用于在镂空四周绘制圆角高亮描边（因渲染层只支持矩形裁剪，镂空本身为直角）。

### 运行时显示 / 隐藏

通过 `{{}}` 绑定 `visible`，或在 Rust 侧经注册表拿到 `Mask` 调用 `show()` / `hide()`：

```rust
mask.set_attr("visible", "false"); // 隐藏（不绘制也不拦截点击）
mask.show();                        // 显示
```

## Mask Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| id | 遮罩标识 | string | — | 空 |
| color / background-color | 蒙层颜色（含 alpha，`#RRGGBBAA`） | string | 颜色值 | `#0000008C`（rgba(0,0,0,140)） |
| radius | 遮罩自身圆角 | number (px) | — | 0 |
| close-on-click | 点击蒙层是否关闭（隐藏）自身 | bool | true / false | false |
| visible | 是否显示；false 时不绘制也不拦截点击 | bool | true / false | true |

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

## MaskCutout（子节点，可选，至多一个）

| 参数 | 说明 | 类型 | 默认值 |
|------|------|------|--------|
| x / y | 相对遮罩左上角的偏移 | number (px) | 0 |
| width / height | 镂空尺寸 | number (px) | 0 |
| radius | 镂空高亮描边圆角（仅装饰） | number (px) | 0 |
| border-color | 镂空高亮描边颜色 | string | 无（不描边） |
| border-width | 镂空高亮描边宽度 | number (px) | 0 |

## 事件

| 事件 | 触发时机 |
|------|----------|
| `@click` | 点击落在可见遮罩范围内时派发；同时拦截该点击，不再传播到遮罩下方的组件 |
| `@close` | 仅当 `close-on-click: true` 且被点击关闭时，在 `@click` 之后额外派发 |

## Mask API

| 方法 | 说明 |
|------|------|
| `new(x, y, width, height)` | 创建遮罩（默认半透明黑、可见、不点击关闭） |
| `show()` / `hide()` | 显示 / 隐藏 |

::: warning 注意
- 命中拦截优先于普通组件点击：点击被可见遮罩覆盖的区域时，`Mask` 会拦截该点击（底层组件收不到），并在 `close-on-click` 为真时隐藏自身。
- 事件顺序：`Mask` 的点击拦截发生在 Dialog / Popup 等 Overlay 命中之后、普通组件点击之前，因此位于遮罩之上的浮层仍优先响应。
- 镂空区为直角矩形（渲染层仅支持矩形裁剪）；`MaskCutout.radius` 只影响高亮描边的圆角外观。
- 位于 ScrollView 内部的 `Mask` 能正常渲染，但其点击拦截依赖 ScrollView 的内容点击转发，行为可能与顶层 `Mask` 不同。
:::

## 相关组件

- [Dialog 对话框](dialog.md)（内置遮罩 + 模态内容）
- [Popup 弹出面板](popup.md)
- [Surface 曲面](surface.md)
