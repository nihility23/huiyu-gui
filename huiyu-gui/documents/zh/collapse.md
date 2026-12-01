# Collapse 折叠面板

## 概述

折叠面板（Collapse）通过折叠/展开组织并列内容，节省空间。支持两种模式：`accordion`（手风琴，同时只展开一个）与 `multiple`（多选）。

## 代码演示

### 手风琴模式

```qml
Collapse {
    width: match_parent
    mode: accordion              # 同时只展开一个面板
    CollapseItem {
        title: "Panel 1 - Introduction"
        content: "This is the content of panel 1."
        expanded: true
    }
    CollapseItem {
        title: "Panel 2 - Features"
        content: "Features of panel 2."
    }
    CollapseItem {
        title: "Panel 3 - Disabled"
        content: "This panel cannot be toggled."
        disabled: true
    }
}
```

### 多开模式

```qml
Collapse {
    width: match_parent
    mode: multiple               # 可同时展开多个面板（缺省值）
    CollapseItem { title: "Panel 1" content: "First panel." expanded: true }
    CollapseItem { title: "Panel 2" content: "Second panel." expanded: true }
    CollapseItem { title: "Panel 3" content: "Third panel." }
}
```

### 运行期切换模式

`mode` 支持以 `{{}}` 绑定模型字段，切换后立即生效；切到手风琴模式时只会保留第一个已展开面板。

```qml
Collapse {
    width: match_parent
    mode: {{collapse_mode}}      # 模型字段取值 "accordion" / "multiple"
    CollapseItem { title: "Panel 1" content: "Content 1." }
    CollapseItem { title: "Panel 2" content: "Content 2." }
}
```

## Collapse Attributes

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| mode | 展开模式 | string | accordion / multiple | multiple |
| header-height | 面板头高度（每个标题格的高度） | number (px) | — | 40 |
| content-line-height | 展开内容行高 | number (px) | — | 22 |
| content-padding | 展开内容上下内边距 | number (px) | — | 16 |
| background-color | 整体底色（面板以外区域） | string | 颜色值 | rgb(38,38,46) |
| header-color | 面板头背景色 | string | 颜色值 | rgb(55,55,65) |
| header-text-color | 面板头文字色 | string | 颜色值 | rgb(220,220,230) |
| header-hover-color | 面板头悬停背景色 | string | 颜色值 | rgb(65,65,78) |
| header-hover-text-color | 面板头悬停文字色 | string | 颜色值 | rgb(240,240,250) |
| header-disabled-color | 禁用面板头背景色 | string | 颜色值 | rgb(45,45,52) |
| header-disabled-text-color | 禁用面板头文字色（箭头同步取该色） | string | 颜色值 | rgb(100,100,110) |
| content-color | 展开内容背景色 | string | 颜色值 | rgb(42,42,50) |
| text-color | 展开内容文字色 | string | 颜色值 | rgb(180,180,195) |
| border-color | 分割线与外边框颜色 | string | 颜色值 | rgb(70,70,82) |
| arrow-color | 展开箭头颜色 | string | 颜色值 | rgb(160,160,175) |

### 配色

共 11 处颜色各自独立，可只写其中几处（未写的仍走内置默认）。内置默认是**深色主题**一档，
放进白底页面会显成两块黑板，因此浅色场景至少要配套补齐悬停与禁用两态，否则鼠标一移到标题上就跳回内置深色。

```qml
# 浅色主题：11 处全配，悬停转品牌蓝、禁用转灰档
Collapse {
    width: match_parent
    mode: accordion
    background-color: #ffffff
    header-color: #f5f7fa
    header-text-color: #303133
    header-hover-color: #e9f2fd        # 悬停头底
    header-hover-text-color: #409eff   # 悬停标题文字
    header-disabled-color: #f3f3f3     # 禁用头底
    header-disabled-text-color: #c0c4cc # 禁用标题文字（箭头同取此色）
    content-color: #ffffff
    text-color: #606266
    border-color: #dcdfe6
    arrow-color: #909399
    CollapseItem { title: "面板一" content: "悬停标题可看到两态换色。" expanded: true }
    CollapseItem { title: "面板二" content: "未写的那处仍走内置默认。" }
    CollapseItem { title: "禁用面板" content: "点不动，走 disabled 两色。" disabled: true }
}
```

只想换标题强调色时，不必整套重写——其余色位保持内置深色档即可：

```qml
# 部分覆盖：深蓝标题 + 内置深色内容区
Collapse {
    width: match_parent
    header-color: #409eff
    header-text-color: #ffffff
    arrow-color: #ffffff
    border-color: #337ecc
    CollapseItem { title: "蓝档 · 标题色来自 header-color" content: "未写 content-color / text-color，仍为内置深色。" expanded: true }
}
```

::: tip 配色口径
- 头底三档互斥优先级为 `禁用 > 悬停 > 常态`：`disabled: true` 的格子不会因鼠标悬停改变颜色。
- 箭头常态取 `arrow-color`，禁用态取 `header-disabled-text-color`，无单独的禁用箭头色。
- 分割线与外框共用 `border-color` 一处；`background-color` 只在总高小于组件高度（如展开动画中）时露出。
- 11 处色位均支持 `{{}}` 绑定运行期下发（如随主题切换），与静态写法同一份字段。
:::

::: tip 高度与分割线
组件总高 = Σ(面板头高度 + 展开内容高度)，展开内容高度 = 内容行数 × `content-line-height` + 2 × `content-padding`。
所有面板收起时每个标题格等高，最后一条分割线与外边框底边重合，不会出现末格被压窄的情况。
`header-height` / `content-line-height` / `content-padding` 为正值，越界值会被钳制（前两者 ≥ 1，后者 ≥ 0）。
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

## CollapseItem Attributes（子节点）

| 参数 | 说明 | 类型 | 可选值 | 默认值 |
|------|------|------|--------|--------|
| title | 面板标题 | string | — | — |
| content | 面板内容（文本；缺失时回退 text） | string | — | — |
| expanded | 初始是否展开 | boolean | true / false | false |
| disabled | 是否禁用（不可展开/折叠） | boolean | true / false | false |

## Collapse Events

| 事件名 | 触发时机 | 回调参数 |
|--------|----------|----------|
| @click | 点击面板标题时触发 | `event.value.as_f64()` = 被点击面板的索引；`event.widget_id` 为组件 ID |
| @change | 点击面板标题展开/折叠时触发 | `event.value.as_f64()` = 被切换面板的索引；`event.widget_id` 为组件 ID |

::: warning 注意
`@click` 与 `@change` 均在**每次点击面板标题**时触发（不区分展开/折叠方向），回调里通过索引判断是哪个面板被切换。`@click` 语义为「被点击」，`@change` 语义为「展开/收起状态变化」，两者可择一使用。
:::

## 相关组件

- [Tree 树形控件](tree.md)
- [Dialog 对话框](dialog.md)
