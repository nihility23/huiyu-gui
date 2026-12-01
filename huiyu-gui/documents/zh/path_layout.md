# PathLayout 路径布局

## 概述

路径布局（PathLayout）是**容器组件**：声明一条路径（SVG path 或预设形状），把直接子控件按弧长**采样分布**到路径上——子件的**中心点**落在采样点，而非常见的左上角对齐。适合做弧形菜单带、环形刻度、曲线时间轴等非常规排布。

路径解析与 [PathAnimation](path_animation.md) 共用同一套几何模块（弧长参数化采样）。

## 代码演示

```qml
VLayout {
    # 半圆弧上均匀分布 5 个按钮
    PathLayout {
        width: 620px
        height: 240px
        path: "M 40,200 A 260,260 0 0 1 560,200"
        distribute: "uniform"
        offset: 0

        Button { text: "首页" width: 72px height: 32px }
        Button { text: "数据" width: 72px height: 32px }
        Button { text: "报表" width: 72px height: 32px }
        Button { text: "设置" width: 72px height: 32px }
        Button { text: "帮助" width: 72px height: 32px }
    }

    # 直线预设 + 固定间距分布（spacing 模式）
    PathLayout {
        width: match_parent
        height: 60px
        path-preset: "line(20,30,580,30)"
        distribute: "spacing"
        spacing: 90

        Label { text: "①" font-size: 20px }
        Label { text: "②" font-size: 20px }
        Label { text: "③" font-size: 20px }
        Label { text: "④" font-size: 20px }
        Label { text: "⑤" font-size: 20px }
        Label { text: "⑥" font-size: 20px }
    }
}
```

完整示例见 `huiyu-gui-example/assets/ui/ac/path_layout.ui`（启动中心「路径布局 PathLayout」分类页：半圆弧按钮组 + 直线 Label 序列）。

## PathLayout Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| path | SVG path 字符串（`M/L/C/Q/A/Z` 等命令），坐标为**容器左上角局部坐标** | string | — | — |
| path-preset | 预设形状（`path` 存在时忽略本属性） | string | `line(x1,y1,x2,y2)` / `arc(cx,cy,r,startDeg,endDeg)` / `ellipse(cx,cy,rx,ry,startDeg,endDeg)` | — |
| distribute | 分布模式 | string | `uniform`（按个数均匀）/ `spacing`（按固定间距） | uniform |
| spacing | `spacing` 模式下相邻采样点的间距（px）；≤0 时回退为 `总弧长/子件数` | number (px) | — | 0 |
| offset | 沿路径的起始偏移（px） | number | — | 0 |
| rotate-along | 子件朝向是否跟随切线 | boolean | true / false | false |

两个路径属性均缺失（或预设串非法）时回退为水平线段 `M 0,0 L 100,0`。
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

## 落位语义

- 子件**中心**置于采样点：`x = 采样点x - 子件宽/2`，`y = 采样点y - 子件高/2`；子件未声明 `width/height` 时按 **40×40** 参与计算。
- `uniform` 模式：开放路径第 0 个在起点、最后一个在终点均匀取样；封闭路径（圆/椭圆/闭合 Z）按 `i/n` 取样，**首尾不重叠**。
- `spacing` 模式：从 `offset` 起每 `spacing` 弧长取一点，超出弧长的子件落在路径末端附近。
- 子件为浮层组件（Popup / Dialog 等）时跳过路径分布，走浮层自身定位。

## PathLayout Events

容器自身无事件；子件事件（如 `@click`）按各自组件文档派发。

::: warning 注意
- **`rotate-along` 暂不生效**：属性已解析存储，但当前布局/渲染管线均未消费该角度，子件只做位置分布、不会沿切线旋转。
- 存在两处落位管线：PathLayout 位于**主注册表**时由 locate 阶段按均匀直线近似计算；位于 **ScrollView 内**时走真实弧长采样分布（但忽略角度）。复杂曲线路径建议放入 ScrollView 内容区以获得准确形状。
- 容器自身 `render` 为空实现——不绘制路径辅助线、不绘制自身背景之外的内容。
- `path` 局部坐标需与容器尺寸匹配，采样点超出容器可视范围时子件会被裁剪（ScrollView 内）或显示在容器外（主注册表）。
:::

## 相关组件

- [PathAnimation 路径动画](path_animation.md)
- [Container 布局容器](container.md)（HLayout / VLayout / BoxLayout / GridLayout / FrameLayout）
